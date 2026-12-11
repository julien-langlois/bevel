//! Painting on the physical pixel grid.
//!
//! egui already rounds rectangles, text and axis-aligned segments to pixels; what it cannot know
//! is that a "1-point" rule or border is meant as a *hairline*. At 125 % a 1-point line is 1.25
//! device pixels wide and lands across two pixel rows, half-tinted. The helpers here size such
//! lines in device pixels and snap them, so a rule is one solid pixel row at any scale.
//!
//! ```ignore
//! use bevel_widgets::kit::paint::Crisp as _;
//!
//! ui.painter().hairline_h(rect.x_range(), rect.bottom(), kit.border_soft);
//! ```

use egui::emath::GuiRounding as _;
use egui::{Color32, CornerRadius, FontId, Galley, Painter, Rangef, Rect, Stroke, StrokeKind};

/// One device pixel, in points, at `pixels_per_point`.
pub fn hairline_width(pixels_per_point: f32) -> f32 {
    1.0 / pixels_per_point.max(f32::EPSILON)
}

/// `rect` with its edges moved to the nearest device pixel edges.
pub fn snap_rect(rect: Rect, pixels_per_point: f32) -> Rect {
    rect.round_to_pixels(pixels_per_point)
}

/// The height of `font`'s capitals in points: an `H`'s ink, measured once per size by egui's
/// layout cache; 0.7 of the size if the font draws no `H`.
pub fn cap_height(painter: &Painter, font: &FontId) -> f32 {
    let galley = painter.layout_no_wrap("H".to_owned(), font.clone(), Color32::WHITE);
    let ink = galley.rows.first().and_then(|row| row.glyphs.first()).map_or(0.0, |glyph| glyph.uv_rect.size.y);
    if ink > 0.0 { ink } else { 0.7 * font.size }
}

/// The top at which to paint a one-line `galley` so that its capitals sit centred on
/// `center_y`. Centring the galley's box puts the letters a little high, since the box keeps
/// room for descenders: next to an icon, a dot or in a bar, text centred by its capitals reads
/// as centred.
///
/// ```ignore
/// let galley = painter.layout_no_wrap(name.into(), font, color);
/// let top = bevel_widgets::kit::paint::cap_centred_top(painter, &galley, row.center().y);
/// painter.galley(pos2(row.left() + 8.0, top), galley, color);
/// ```
pub fn cap_centred_top(painter: &Painter, galley: &Galley, center_y: f32) -> f32 {
    let baseline = galley.rows.first().and_then(|row| row.glyphs.first().map(|glyph| row.pos.y + glyph.pos.y));
    let font = galley.job.sections.first().map(|section| section.format.font_id.clone());
    match (baseline, font) {
        (Some(baseline), Some(font)) => center_y - (baseline - cap_height(painter, &font) / 2.0),
        _ => center_y - galley.size().y / 2.0,
    }
}

/// Grid-aligned drawing on an egui [`Painter`].
pub trait Crisp {
    /// A one-device-pixel horizontal line across `x` at `y` (snapped to a pixel row).
    fn hairline_h(&self, x: Rangef, y: f32, color: Color32);
    /// A one-device-pixel vertical line across `y` at `x` (snapped to a pixel column).
    fn hairline_v(&self, x: f32, y: Rangef, color: Color32);
    /// A filled rectangle with its edges on device pixel edges.
    fn crisp_fill(&self, rect: Rect, radius: impl Into<CornerRadius>, color: Color32);
    /// A rectangle outlined one device pixel wide inside its (snapped) edges, optionally filled.
    fn crisp_frame(&self, rect: Rect, radius: impl Into<CornerRadius>, fill: Color32, border: Color32);
}

impl Crisp for Painter {
    fn hairline_h(&self, x: Rangef, y: f32, color: Color32) {
        let ppp = self.pixels_per_point();
        let px = hairline_width(ppp);
        // The pixel row the line's top falls in.
        let top = (y * ppp).floor() / ppp;
        let rect = Rect::from_x_y_ranges(x, Rangef::new(top, top + px));
        self.rect_filled(snap_rect(rect, ppp), 0, color);
    }

    fn hairline_v(&self, x: f32, y: Rangef, color: Color32) {
        let ppp = self.pixels_per_point();
        let px = hairline_width(ppp);
        let left = (x * ppp).floor() / ppp;
        let rect = Rect::from_x_y_ranges(Rangef::new(left, left + px), y);
        self.rect_filled(snap_rect(rect, ppp), 0, color);
    }

    fn crisp_fill(&self, rect: Rect, radius: impl Into<CornerRadius>, color: Color32) {
        if color != Color32::TRANSPARENT {
            self.rect_filled(snap_rect(rect, self.pixels_per_point()), radius, color);
        }
    }

    fn crisp_frame(&self, rect: Rect, radius: impl Into<CornerRadius>, fill: Color32, border: Color32) {
        let ppp = self.pixels_per_point();
        let stroke = if border == Color32::TRANSPARENT { Stroke::NONE } else { Stroke::new(hairline_width(ppp), border) };
        self.rect(snap_rect(rect, ppp), radius, fill, stroke, StrokeKind::Inside);
    }
}
