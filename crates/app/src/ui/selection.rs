use gpui_kit::base::selection_rects::{SelectionRect, take};
use gpui_kit::*;

use crate::theme;

const PAD: Pixels = px(4.);
const RADIUS: Pixels = px(8.);
const JOINT: Pixels = px(3.);
const QUOTE: Pixels = px(34.);
const BEYOND: Pixels = px(24.);
const VEIL: f32 = 0.13;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    top: Pixels,
    bottom: Pixels,
    left: Pixels,
    right: Pixels,
}

pub fn selection() -> impl IntoElement {
    canvas(|_, _, _| {}, |_, (), window, cx| paint(&take(), window, cx))
        .absolute()
        .size_0()
}

fn paint(rects: &[SelectionRect], window: &mut Window, cx: &mut App) {
    let Some(mask) = rects.first().map(|rect| rect.mask) else {
        return;
    };
    let mask = rects.iter().fold(mask, |mask, rect| mask.union(&rect.mask));
    let mut rows = rows(rects);
    let (Some(first), Some(last)) = (rows.first().copied(), rows.last().copied()) else {
        return;
    };
    let (opened, closed) = (
        first.top > mask.top() + px(1.),
        last.bottom < mask.bottom() - px(1.),
    );
    let count = rows.len();
    if !opened {
        rows[0].top -= BEYOND;
    }
    if !closed {
        rows[count - 1].bottom += BEYOND;
    }
    let ink = rgb(theme::PENCIL);
    window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
        for block in blocks(&rows) {
            if let Some(path) = outline(&corners(block)) {
                window.paint_path(path, ink.opacity(VEIL));
            }
        }
        if opened {
            quote("\u{201c}", window, cx, |width| {
                point(first.left - width * 0.7, first.top - QUOTE * 0.36)
            });
        }
        if closed {
            quote("\u{201d}", window, cx, |width| {
                point(last.right - width * 0.62, last.bottom - QUOTE * 0.2)
            });
        }
    });
}

fn quote(
    mark: &'static str,
    window: &mut Window,
    cx: &mut App,
    place: impl FnOnce(Pixels) -> Point<Pixels>,
) {
    let run = TextRun {
        len: mark.len(),
        font: theme::font(theme::AGENT, FontWeight::SEMIBOLD),
        color: rgb(theme::PENCIL).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(mark.into(), QUOTE, &[run], None);
    let origin = place(line.width);
    line.paint(origin, QUOTE, TextAlign::Left, None, window, cx)
        .ok();
}

fn rows(rects: &[SelectionRect]) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut rects = rects.iter().map(|rect| rect.bounds).collect::<Vec<_>>();
    rects.sort_by(|one, other| f32::from(one.center().y).total_cmp(&f32::from(other.center().y)));
    for rect in rects {
        let (left, right) = (rect.left() - PAD, rect.right() + PAD);
        let middle = rect.center().y;
        match rows.last_mut() {
            Some(row) if middle < row.bottom => {
                row.top = row.top.min(rect.top());
                row.bottom = row.bottom.max(rect.bottom());
                row.left = row.left.min(left);
                row.right = row.right.max(right);
            }
            _ => rows.push(Row {
                top: rect.top(),
                bottom: rect.bottom(),
                left,
                right,
            }),
        }
    }
    for index in 1..rows.len() {
        if touch(&rows[index - 1], &rows[index]) {
            let seam = (rows[index - 1].bottom + rows[index].top) / 2.;
            rows[index - 1].bottom = seam;
            rows[index].top = seam;
        }
    }
    rows
}

fn touch(above: &Row, below: &Row) -> bool {
    below.top - above.bottom <= JOINT
}

fn blocks(rows: &[Row]) -> impl Iterator<Item = &[Row]> {
    rows.chunk_by(|above, below| {
        let shared = above.right.min(below.right) - above.left.max(below.left);
        touch(above, below) && shared > RADIUS
    })
}

fn corners(rows: &[Row]) -> Vec<Point<Pixels>> {
    let right = rows
        .iter()
        .flat_map(|row| [point(row.right, row.top), point(row.right, row.bottom)]);
    let left = rows
        .iter()
        .rev()
        .flat_map(|row| [point(row.left, row.bottom), point(row.left, row.top)]);
    let mut corners = right.chain(left).collect::<Vec<_>>();
    corners.dedup();
    let straight = |index: usize| {
        let count = corners.len();
        let (before, after) = (
            corners[(index + count - 1) % count],
            corners[(index + 1) % count],
        );
        before.x == corners[index].x && corners[index].x == after.x
    };
    let bends = (0..corners.len()).filter(|index| !straight(*index));
    bends.map(|index| corners[index]).collect()
}

fn outline(corners: &[Point<Pixels>]) -> Option<Path> {
    let mut path = PathBuilder::fill();
    let count = corners.len();
    for (index, corner) in corners.iter().enumerate() {
        let before = corners[(index + count - 1) % count];
        let after = corners[(index + 1) % count];
        let bend = RADIUS
            .min(reach(before, *corner) / 2.)
            .min(reach(after, *corner) / 2.);
        let (start, end) = (toward(*corner, before, bend), toward(*corner, after, bend));
        if index == 0 {
            path.move_to(start);
        } else {
            path.line_to(start);
        }
        path.curve_to(end, *corner);
    }
    path.close();
    path.build().ok()
}

fn reach(one: Point<Pixels>, other: Point<Pixels>) -> Pixels {
    (one.x - other.x).abs() + (one.y - other.y).abs()
}

fn toward(from: Point<Pixels>, to: Point<Pixels>, by: Pixels) -> Point<Pixels> {
    let whole = reach(from, to);
    if whole <= px(0.) {
        return from;
    }
    from + (to - from) * (by / whole)
}

#[cfg(test)]
mod tests {
    use gpui_kit::base::selection_rects::SelectionRect;
    use gpui_kit::{Bounds, point, px, size};

    use super::{blocks, corners, rows};

    fn rect(left: f32, top: f32, width: f32) -> SelectionRect {
        let bounds = Bounds::new(point(px(left), px(top)), size(px(width), px(27.)));
        SelectionRect {
            bounds,
            mask: bounds,
        }
    }

    #[test]
    fn pieces_of_a_line_become_one_row() {
        let rects = [rect(100., 0., 50.), rect(156., 1., 40.), rect(0., 27., 90.)];
        let rows = rows(&rects);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].left, rows[0].right), (px(96.), px(200.)));
        assert_eq!(rows[0].bottom, rows[1].top);
    }

    #[test]
    fn lines_that_do_not_meet_are_apart() {
        let joined = rows(&[rect(0., 0., 100.), rect(0., 27., 60.)]);
        assert_eq!(blocks(&joined).count(), 1);
        assert_eq!(corners(&joined).len(), 6);
        let apart = rows(&[rect(200., 0., 100.), rect(0., 27., 60.)]);
        assert_eq!(blocks(&apart).count(), 2);
        let paragraphs = rows(&[rect(0., 0., 100.), rect(0., 40., 100.)]);
        assert_eq!(blocks(&paragraphs).count(), 2);
    }
}
