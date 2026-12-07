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
use egui::{Color32, CornerRadius, Painter, Rangef, Rect, Stroke, StrokeKind};

/// One device pixel, in points, at `pixels_per_point`.
pub fn hairline_width(pixels_per_point: f32) -> f32 {
    1.0 / pixels_per_point.max(f32::EPSILON)
}

/// `rect` with its edges moved to the nearest device pixel edges.
pub fn snap_rect(rect: Rect, pixels_per_point: f32) -> Rect {
    rect.round_to_pixels(pixels_per_point)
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
