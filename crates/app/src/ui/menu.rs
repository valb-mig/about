use std::rc::Rc;

use gpui_kit::base::input::{
    Copy, Cut, InputBaseState, InputContextMenuCapabilities, InputModeKind, Paste, SelectAll,
    TextareaState,
};
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::caret::{Place, caret};
use super::{Key, keys};

const CUT: [Key; 2] = [Key::Ctrl, Key::Letter("X")];
const COPY: [Key; 2] = [Key::Ctrl, Key::Letter("C")];
const PASTE: [Key; 2] = [Key::Ctrl, Key::Letter("V")];
const ALL: [Key; 2] = [Key::Ctrl, Key::Letter("A")];

pub trait Writing: Focusable + EventEmitter<InputEvent> + 'static {
    fn able(&self) -> InputContextMenuCapabilities;
    fn caret(&self) -> Option<Place>;
}

impl<M: InputModeKind> Writing for InputBaseState<M> {
    fn able(&self) -> InputContextMenuCapabilities {
        self.context_menu_capabilities()
    }

    fn caret(&self) -> Option<Place> {
        self.prepaint_caret_geometry().map(|geometry| Place {
            caret: geometry.cursor_bounds(),
            field: geometry.input_bounds(),
        })
    }
}

pub fn copy(able: bool) -> PopupMenuItem {
    item("Copiar", &COPY, Box::new(Copy), able)
}

pub fn field<W: Writing, E: IntoElement>(
    state: &Entity<W>,
    field: E,
) -> impl IntoElement + use<W, E> {
    let id = ("field", state.entity_id());
    let caret = caret(state);
    let state = state.clone();
    div()
        .id(id)
        .w_full()
        .child(field)
        .child(caret)
        .context_menu(move |menu, _, cx| {
            let able = state.read(cx).able();
            let copies = able.is_copyable();
            let edits = !able.is_disabled() && !able.is_readonly();
            menu.item(item("Recortar", &CUT, Box::new(Cut), edits && copies))
                .item(copy(copies))
                .item(item("Colar", &PASTE, Box::new(Paste), edits))
                .separator()
                .item(item("Selecionar tudo", &ALL, Box::new(SelectAll), true))
        })
}

pub fn silence(state: &mut TextareaState) {
    state.on_context_menu(Rc::new(|_, _, _, _, _| {}));
}

fn item(
    label: &'static str,
    shortcut: &'static [Key],
    action: Box<dyn Action>,
    able: bool,
) -> PopupMenuItem {
    PopupMenuItem::element(move |_, _| {
        div()
            .flex()
            .flex_1()
            .items_center()
            .justify_between()
            .gap_6()
            .child(label)
            .child(keys(shortcut).when(!able, |this| this.opacity(0.5)))
    })
    .accessibility_label(label)
    .disabled(!able)
    .on_click(move |_, window, cx| {
        let action = action.boxed_clone();
        window.defer(cx, move |window, cx| window.dispatch_action(action, cx));
    })
}
