use std::ffi::c_void;
use std::slice;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, CreateBitmap,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_NOCLIP, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, FW_BOLD, GdiFlush,
    HBITMAP, OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    ITaskbarList3, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_PAUSED, TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, HICON, ICONINFO, SM_CXSMICON,
};
use windows::core::{HSTRING, Result, w};

use super::{Bar, Flag, Seal};

const FILL: u32 = 0x3561D8;
const WHITE: COLORREF = COLORREF(0x00FF_FFFF);
const MOST: usize = 9;
const DOT: f32 = 0.3;
const GRAIN: usize = 4;

pub fn flag(window: &impl HasWindowHandle, flag: Flag) {
    static LINE: OnceLock<Sender<(isize, Flag)>> = OnceLock::new();
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|held| held.as_raw())
    else {
        return;
    };
    let line = LINE.get_or_init(|| {
        let (sender, flags) = channel();
        thread::spawn(move || serve(&flags));
        sender
    });
    line.send((handle.hwnd.get(), flag)).ok();
}

fn serve(flags: &Receiver<(isize, Flag)>) {
    let Ok(list) = list() else { return };
    for (window, flag) in flags {
        let window = HWND(window as *mut c_void);
        show(&list, window, flag).ok();
    }
}

fn list() -> Result<ITaskbarList3> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let list: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
        list.HrInit()?;
        Ok(list)
    }
}

fn show(list: &ITaskbarList3, window: HWND, flag: Flag) -> Result<()> {
    unsafe {
        match flag.bar {
            Bar::Empty => list.SetProgressState(window, TBPF_NOPROGRESS)?,
            Bar::Working => list.SetProgressState(window, TBPF_INDETERMINATE)?,
            Bar::Paused => {
                list.SetProgressValue(window, 1, 1)?;
                list.SetProgressState(window, TBPF_PAUSED)?;
            }
        }
        let (text, told) = match flag.seal {
            Seal::Bare => return list.SetOverlayIcon(window, HICON::default(), None),
            Seal::Fresh => (String::new(), "Resposta nova".to_owned()),
            Seal::Asks(1) => ("?".to_owned(), "1 pedido esperando você".to_owned()),
            Seal::Asks(count) => {
                let text = match count > MOST {
                    true => format!("{MOST}+"),
                    false => count.to_string(),
                };
                (text, format!("{count} pedidos esperando você"))
            }
        };
        let side = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(window).max(96));
        let icon = icon(&text, side)?;
        let shown = list.SetOverlayIcon(window, icon, &HSTRING::from(told));
        DestroyIcon(icon).ok();
        shown
    }
}

fn icon(text: &str, side: i32) -> Result<HICON> {
    unsafe {
        let color = paint(text, side)?;
        let mask = CreateBitmap(side, side, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            hbmMask: mask,
            hbmColor: color,
            ..Default::default()
        };
        let icon = CreateIconIndirect(&info);
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        icon
    }
}

fn paint(text: &str, side: i32) -> Result<HBITMAP> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let width = side as usize;
    unsafe {
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let pixels = slice::from_raw_parts_mut(bits.cast::<u32>(), width * width);
        pixels.fill(FILL);
        if !text.is_empty() {
            write(text, side, bitmap);
        }
        let radius = match text.is_empty() {
            true => side as f32 * DOT,
            false => side as f32 / 2.,
        };
        for (index, pixel) in pixels.iter_mut().enumerate() {
            let alpha = cover(index % width, index / width, side as f32 / 2., radius);
            *pixel = (*pixel & 0x00FF_FFFF) | (alpha << 24);
        }
        Ok(bitmap)
    }
}

unsafe fn write(text: &str, side: i32, bitmap: HBITMAP) {
    let tall = match text.len() {
        1 => side * 7 / 8,
        _ => side * 5 / 8,
    };
    unsafe {
        let canvas = CreateCompatibleDC(None);
        let font = CreateFontW(
            -tall * 7 / 8,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            w!("Segoe UI"),
        );
        let old = SelectObject(canvas, bitmap.into());
        let plain = SelectObject(canvas, font.into());
        SetBkMode(canvas, TRANSPARENT);
        SetTextColor(canvas, WHITE);
        let mut area = RECT {
            left: 0,
            top: 0,
            right: side,
            bottom: side,
        };
        let mut letters = text.encode_utf16().collect::<Vec<_>>();
        let place = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP;
        DrawTextW(canvas, &mut letters, &mut area, place);
        let _ = GdiFlush();
        SelectObject(canvas, plain);
        SelectObject(canvas, old);
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(canvas);
    }
}

fn cover(x: usize, y: usize, center: f32, radius: f32) -> u32 {
    let step = |at: usize, part: usize| at as f32 + (part as f32 + 0.5) / GRAIN as f32 - center;
    let spots = (0..GRAIN).flat_map(|down| (0..GRAIN).map(move |across| (across, down)));
    let inside = spots.filter(|(across, down)| step(x, *across).hypot(step(y, *down)) <= radius);
    (inside.count() * 255 / (GRAIN * GRAIN)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seal_becomes_an_icon() {
        for side in [16, 20, 24, 32] {
            for text in ["", "?", "2", "9+"] {
                let icon = icon(text, side).unwrap();
                unsafe { DestroyIcon(icon).unwrap() };
            }
        }
    }
}
