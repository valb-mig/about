use std::time::{Duration, Instant};

use gpui_kit::{Pixels, Point, px};

use super::motion::Slide;
use super::selection::Row;

const SPAN: Duration = Duration::from_millis(120);
const NEAR: Pixels = px(3.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    pub opening: Option<Point<Pixels>>,
    pub closing: Option<Point<Pixels>>,
}

#[derive(Default)]
pub struct Follow {
    shape: Option<Shape>,
    touched: Option<Instant>,
}

impl Follow {
    pub fn touch(&mut self, now: Instant) {
        self.touched = Some(now);
    }

    pub fn clear(&mut self) {
        self.shape = None;
    }

    pub fn aim(&mut self, rows: &[Row], marks: Marks, now: Instant) -> &Shape {
        let led = self.touched.is_some_and(|touched| now - touched < SPAN);
        let shape = match self.shape.take() {
            Some(shape) if shape.fits(rows) => shape,
            Some(shape) if led && shape.near(rows) => shape.aim(rows, marks, now),
            None if led => Shape {
                light: Slide::new(0., 1., SPAN, now),
                ..Shape::still(rows, marks, now)
            },
            _ => Shape::still(rows, marks, now),
        };
        self.shape.insert(shape)
    }
}

pub struct Shape {
    lines: Vec<Line>,
    opening: Option<Slide<Point<Pixels>>>,
    closing: Option<Slide<Point<Pixels>>>,
    light: Slide<f32>,
}

impl Shape {
    fn still(rows: &[Row], marks: Marks, now: Instant) -> Self {
        let mark = |spot: Option<Point<Pixels>>| spot.map(|spot| Slide::still(spot, SPAN, now));
        Self {
            lines: rows.iter().map(|row| Line::still(*row, now)).collect(),
            opening: mark(marks.opening),
            closing: mark(marks.closing),
            light: Slide::still(1., SPAN, now),
        }
    }

    fn fits(&self, rows: &[Row]) -> bool {
        self.lines.iter().map(|line| &line.row).eq(rows)
    }

    fn near(&self, rows: &[Row]) -> bool {
        rows.iter().any(|row| self.line(row).is_some())
    }

    fn line(&self, row: &Row) -> Option<&Line> {
        let near = |line: &&Line| (line.row.top - row.top).abs() <= NEAR;
        self.lines.iter().find(near)
    }

    fn aim(self, rows: &[Row], marks: Marks, now: Instant) -> Self {
        let end = self.lines.last().map(|line| line.row.top);
        let line = |row: &Row| match self.line(row) {
            Some(line) => line.aim(*row, now),
            None if Some(row.top) > end => Line::new(*row, row.left, now),
            None => Line::new(*row, row.right, now),
        };
        Self {
            lines: rows.iter().map(line).collect(),
            opening: guide(self.opening, marks.opening, now),
            closing: guide(self.closing, marks.closing, now),
            light: self.light,
        }
    }

    pub fn rows(&self, now: Instant) -> Vec<Row> {
        let row = |line: &Line| Row {
            left: line.left.at(now),
            right: line.right.at(now),
            ..line.row
        };
        self.lines.iter().map(row).collect()
    }

    pub fn marks(&self, now: Instant) -> Marks {
        Marks {
            opening: self.opening.map(|mark| mark.at(now)),
            closing: self.closing.map(|mark| mark.at(now)),
        }
    }

    pub fn light(&self, now: Instant) -> f32 {
        self.light.at(now)
    }

    pub fn moving(&self, now: Instant) -> bool {
        let mut lines = self.lines.iter().flat_map(|line| [line.left, line.right]);
        let mut marks = [self.opening, self.closing].into_iter().flatten();
        self.light.moving(now)
            || lines.any(|edge| edge.moving(now))
            || marks.any(|mark| mark.moving(now))
    }
}

struct Line {
    row: Row,
    left: Slide<Pixels>,
    right: Slide<Pixels>,
}

impl Line {
    fn new(row: Row, from: Pixels, now: Instant) -> Self {
        Self {
            row,
            left: Slide::new(from, row.left, SPAN, now),
            right: Slide::new(from, row.right, SPAN, now),
        }
    }

    fn still(row: Row, now: Instant) -> Self {
        Self {
            row,
            left: Slide::still(row.left, SPAN, now),
            right: Slide::still(row.right, SPAN, now),
        }
    }

    fn aim(&self, row: Row, now: Instant) -> Self {
        let (mut left, mut right) = (self.left, self.right);
        left.aim(row.left, now);
        right.aim(row.right, now);
        Self { row, left, right }
    }
}

fn guide(
    mark: Option<Slide<Point<Pixels>>>,
    spot: Option<Point<Pixels>>,
    now: Instant,
) -> Option<Slide<Point<Pixels>>> {
    let spot = spot?;
    let mut mark = mark.unwrap_or_else(|| Slide::still(spot, SPAN, now));
    mark.aim(spot, now);
    Some(mark)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use gpui_kit::{point, px};

    use super::{Follow, Marks, SPAN};
    use crate::ui::selection::Row;

    fn row(line: f32, left: f32, right: f32) -> Row {
        Row {
            top: px(line * 27.),
            bottom: px(line * 27. + 27.),
            left: px(left),
            right: px(right),
        }
    }

    fn marks(rows: &[Row]) -> Marks {
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        Marks {
            opening: Some(point(first.left, first.top)),
            closing: Some(point(last.right, last.bottom)),
        }
    }

    fn drag(before: &[Row], after: &[Row]) -> (Follow, Instant) {
        let start = Instant::now();
        let now = start + SPAN * 2;
        let mut follow = Follow::default();
        follow.aim(before, marks(before), start);
        follow.touch(now);
        follow.aim(after, marks(after), now);
        (follow, now)
    }

    #[test]
    fn the_edge_slides_to_the_mouse() {
        let (follow, now) = drag(&[row(0., 100., 200.)], &[row(0., 100., 260.)]);
        let shape = follow.shape.unwrap();
        assert_eq!(shape.rows(now), [row(0., 100., 200.)]);
        let half = shape.rows(now + SPAN / 2)[0];
        assert!(half.left == px(100.) && half.right > px(230.) && half.right < px(260.));
        assert_eq!(shape.rows(now + SPAN), [row(0., 100., 260.)]);
        assert!(shape.moving(now) && !shape.moving(now + SPAN));
    }

    #[test]
    fn a_new_line_grows_away_from_the_text_before_it() {
        let start = [row(1., 100., 200.)];
        let (below, now) = drag(&start, &[row(1., 100., 600.), row(2., 0., 200.)]);
        assert_eq!(below.shape.unwrap().rows(now)[1], row(2., 0., 0.));
        let (above, now) = drag(&start, &[row(0., 300., 600.), row(1., 0., 200.)]);
        assert_eq!(above.shape.unwrap().rows(now)[0], row(0., 600., 600.));
    }

    #[test]
    fn the_quote_goes_straight_to_the_next_line() {
        let down = [row(0., 100., 600.), row(1., 0., 210.)];
        let (follow, now) = drag(&[row(0., 100., 200.)], &down);
        let half = follow.shape.unwrap().marks(now + SPAN / 2).closing.unwrap();
        assert!(half.x > px(200.) && half.x < px(210.));
        assert!(half.y > px(27.) && half.y < px(54.));
    }

    #[test]
    fn a_selection_appears_under_the_mouse_but_not_on_its_own() {
        let (rows, now) = ([row(0., 100., 200.)], Instant::now());
        let mut follow = Follow::default();
        assert_eq!(follow.aim(&rows, marks(&rows), now).light(now), 1.);
        follow.clear();
        follow.touch(now);
        let shape = follow.aim(&rows, marks(&rows), now);
        assert_eq!((shape.light(now), shape.light(now + SPAN)), (0., 1.));
    }

    #[test]
    fn scrolling_carries_it_without_delay() {
        let (rows, after) = ([row(0., 100., 600.)], [row(0., 0., 600.), row(1., 0., 80.)]);
        let (mut follow, now) = drag(&rows, &[row(0., 100., 580.)]);
        let later = now + SPAN;
        let shape = follow.aim(&after, marks(&after), later);
        assert!(shape.rows(later) == after && shape.marks(later) == marks(&after));
        let (follow, now) = drag(&rows, &[row(5., 100., 600.)]);
        assert!(!follow.shape.unwrap().moving(now));
    }
}
