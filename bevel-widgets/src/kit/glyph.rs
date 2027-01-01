//! The few icons the controls draw themselves (a callout's sign, a field's magnifier, a trend
//! arrow, a dismiss cross), as vector strokes: no font has to carry them, and they stay sharp at
//! any scale. Each paints into a square `rect` in `color`.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use super::Status;

fn stroke(rect: Rect, color: Color32) -> Stroke {
    Stroke::new((rect.width() / 9.0).clamp(1.2, 2.0), color)
}

/// A point at `(x, y)` in the unit square mapped onto `rect`.
fn at(rect: Rect, x: f32, y: f32) -> Pos2 {
    rect.min + vec2(x * rect.width(), y * rect.height())
}

/// A ringed "i": information.
pub fn info(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(rect.center(), rect.width() * 0.44, s);
    painter.line_segment([at(rect, 0.5, 0.46), at(rect, 0.5, 0.72)], s);
    painter.circle_filled(at(rect, 0.5, 0.31), s.width * 0.7, color);
}

/// A ringed tick: success.
pub fn check(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(rect.center(), rect.width() * 0.44, s);
    painter.add(Shape::line(vec![at(rect, 0.3, 0.52), at(rect, 0.44, 0.66), at(rect, 0.7, 0.38)], s));
}

/// A triangle with "!": warning.
pub fn warning(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.add(Shape::closed_line(vec![at(rect, 0.5, 0.1), at(rect, 0.94, 0.88), at(rect, 0.06, 0.88)], s));
    painter.line_segment([at(rect, 0.5, 0.38), at(rect, 0.5, 0.62)], s);
    painter.circle_filled(at(rect, 0.5, 0.75), s.width * 0.7, color);
}

/// A ringed cross: failure, danger.
pub fn danger(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(rect.center(), rect.width() * 0.44, s);
    painter.line_segment([at(rect, 0.35, 0.35), at(rect, 0.65, 0.65)], s);
    painter.line_segment([at(rect, 0.65, 0.35), at(rect, 0.35, 0.65)], s);
}

/// A dash in a ring: nothing to report.
pub fn neutral(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(rect.center(), rect.width() * 0.44, s);
    painter.line_segment([at(rect, 0.32, 0.5), at(rect, 0.68, 0.5)], s);
}

/// The sign of `status`.
pub fn status(painter: &Painter, rect: Rect, status: Status, color: Color32) {
    match status {
        Status::Neutral => neutral(painter, rect, color),
        Status::Info => info(painter, rect, color),
        Status::Success => check(painter, rect, color),
        Status::Warning => warning(painter, rect, color),
        Status::Danger => danger(painter, rect, color),
    }
}

/// A plain cross: close, dismiss, clear.
pub fn close(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.line_segment([at(rect, 0.25, 0.25), at(rect, 0.75, 0.75)], s);
    painter.line_segment([at(rect, 0.75, 0.25), at(rect, 0.25, 0.75)], s);
}

/// A magnifier: search.
pub fn search(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(at(rect, 0.43, 0.43), rect.width() * 0.29, s);
    painter.line_segment([at(rect, 0.65, 0.65), at(rect, 0.9, 0.9)], s);
}

/// A filled triangle pointing up (`up`) or down: a trend.
pub fn trend(painter: &Painter, rect: Rect, up: bool, color: Color32) {
    let (tip, base) = if up { (0.2, 0.8) } else { (0.8, 0.2) };
    painter.add(Shape::convex_polygon(vec![at(rect, 0.5, tip), at(rect, 0.9, base), at(rect, 0.1, base)], color, Stroke::NONE));
}

/// A chevron pointing right, or down when `open`: a fold.
pub fn chevron(painter: &Painter, rect: Rect, open: bool, color: Color32) {
    let s = stroke(rect, color);
    let points = if open {
        vec![at(rect, 0.25, 0.38), at(rect, 0.5, 0.63), at(rect, 0.75, 0.38)]
    } else {
        vec![at(rect, 0.38, 0.25), at(rect, 0.63, 0.5), at(rect, 0.38, 0.75)]
    };
    painter.add(Shape::line(points, s));
}

/// A chevron pointing up: what a chevron down opened is open.
pub fn chevron_up(painter: &Painter, rect: Rect, color: Color32) {
    painter.add(Shape::line(vec![at(rect, 0.25, 0.63), at(rect, 0.5, 0.38), at(rect, 0.75, 0.63)], stroke(rect, color)));
}

/// A filled dot in the middle of `rect`, `diameter` wide.
pub fn dot(painter: &Painter, rect: Rect, diameter: f32, color: Color32) {
    painter.circle_filled(pos2(rect.center().x, rect.center().y), diameter / 2.0, color);
}

/// A clock face showing ten past ten: a time, a figure from the history.
pub fn clock(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.circle_stroke(rect.center(), rect.width() * 0.44, s);
    painter.add(Shape::line(vec![at(rect, 0.5, 0.26), at(rect, 0.5, 0.52), at(rect, 0.68, 0.62)], s));
}

/// A plain tick: a box that is checked, the chosen item of a list.
pub fn tick(painter: &Painter, rect: Rect, color: Color32) {
    let s = Stroke::new((rect.width() / 6.0).clamp(1.5, 2.4), color);
    painter.add(Shape::line(vec![at(rect, 0.18, 0.52), at(rect, 0.42, 0.75), at(rect, 0.84, 0.28)], s));
}

/// A horizontal dash: less, a box that is partly checked.
pub fn minus(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.line_segment([at(rect, 0.22, 0.5), at(rect, 0.78, 0.5)], s);
}

/// A cross of two strokes: more, add.
pub fn plus(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.line_segment([at(rect, 0.22, 0.5), at(rect, 0.78, 0.5)], s);
    painter.line_segment([at(rect, 0.5, 0.22), at(rect, 0.5, 0.78)], s);
}

/// Two overlapping rounded squares: copy.
pub fn copy(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    let front = Rect::from_min_max(at(rect, 0.36, 0.36), at(rect, 0.92, 0.92));
    painter.rect_stroke(front, egui::CornerRadius::same(2), s, egui::StrokeKind::Middle);
    // The square behind shows only where the front one leaves it: its top and left edges.
    painter.add(Shape::line(vec![at(rect, 0.08, 0.64), at(rect, 0.08, 0.08), at(rect, 0.64, 0.08)], s));
}

/// An arrow leaving a box: opens elsewhere (another app, the browser).
pub fn external(painter: &Painter, rect: Rect, color: Color32) {
    let s = stroke(rect, color);
    painter.add(Shape::line(vec![at(rect, 0.58, 0.14), at(rect, 0.86, 0.14), at(rect, 0.86, 0.42)], s));
    painter.line_segment([at(rect, 0.86, 0.14), at(rect, 0.46, 0.54)], s);
    painter.add(Shape::line(vec![at(rect, 0.72, 0.6), at(rect, 0.72, 0.86), at(rect, 0.14, 0.86), at(rect, 0.14, 0.28), at(rect, 0.4, 0.28)], s));
}
