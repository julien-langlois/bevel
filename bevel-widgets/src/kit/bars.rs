//! Thin horizontal bars: a share of a whole, or several shares side by side.

use egui::{Color32, CornerRadius, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, vec2};

use super::Kit;
use super::paint::{Crisp as _, snap_rect};

/// A bar filled to a fraction (0–1) of its width: progress, a quota, a share.
pub struct ProgressBar {
    fraction: f32,
    color: Option<Color32>,
    height: f32,
    width: Option<f32>,
    label: Option<String>,
}

impl ProgressBar {
    pub fn new(fraction: f32) -> Self {
        Self { fraction: if fraction.is_finite() { fraction.clamp(0.0, 1.0) } else { 0.0 }, color: None, height: 6.0, width: None, label: None }
    }

    /// The fill (the accent otherwise).
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The bar's width (the available width otherwise).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// What the bar measures, for screen readers.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Widget for ProgressBar {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let (rect, response) = ui.allocate_exact_size(vec2(width, self.height), Sense::hover());
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same((self.height / 2.0).ceil() as u8);
            ui.painter().crisp_fill(rect, radius, kit.border_soft);
            paint_segment(ui, rect, 0.0, self.fraction, radius, self.color.unwrap_or(kit.accent));
        }
        let label = self.label.unwrap_or_default();
        let fraction = self.fraction;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ProgressIndicator, true, &label);
            info.value = Some(f64::from(fraction) * 100.0);
            info
        });
        response
    }
}

/// Paints `rect`'s span from `from` to `to` (fractions of its width), on whole device pixels.
fn paint_segment(ui: &Ui, rect: Rect, from: f32, to: f32, radius: CornerRadius, color: Color32) {
    if to <= from {
        return;
    }
    let ppp = ui.painter().pixels_per_point();
    let track = snap_rect(rect, ppp);
    let segment = snap_rect(Rect::from_x_y_ranges(rect.left() + rect.width() * from..=rect.left() + rect.width() * to, rect.y_range()), ppp);
    // A sliver under one device pixel would round away: keep one pixel of it, inside the track.
    let segment = if segment.width() <= 0.0 {
        let px = 1.0 / ppp;
        let left = segment.min.x.min(track.max.x - px).max(track.min.x);
        Rect::from_min_max(egui::pos2(left, segment.min.y), egui::pos2((left + px).min(track.max.x), segment.max.y))
    } else {
        segment.intersect(track)
    };
    ui.painter().rect_filled(segment, radius, color);
}

/// Several shares of one whole, side by side in one bar ("merged 3 · open 1 · blocked 0").
/// Zero shares take no room; the rest fill the width in proportion.
pub struct StackedBar<'a> {
    parts: &'a [(f32, Color32)],
    height: f32,
    gap: bool,
}

impl<'a> StackedBar<'a> {
    pub fn new(parts: &'a [(f32, Color32)]) -> Self {
        Self { parts, height: 6.0, gap: true }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// Butts the parts against each other, without the one-pixel gap between them.
    pub fn no_gap(mut self) -> Self {
        self.gap = false;
        self
    }
}

impl Widget for StackedBar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        // In f64: finite f32 shares near f32::MAX still sum without overflowing.
        let usable = |v: f32| if v.is_finite() { f64::from(v.max(0.0)) } else { 0.0 };
        let total: f64 = self.parts.iter().map(|&(v, _)| usable(v)).sum();
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same((self.height / 2.0).ceil() as u8);
            ui.painter().crisp_fill(rect, radius, kit.border_soft);
            if total > 0.0 {
                let gap = if self.gap { 1.0 / ui.painter().pixels_per_point() / rect.width() } else { 0.0 };
                let mut from = 0.0;
                for &(value, color) in self.parts {
                    let share = (usable(value) / total) as f32;
                    if share > 0.0 {
                        let to = (from + share).min(1.0);
                        paint_segment(ui, rect, from, if to < 1.0 { to - gap } else { to }, radius, color);
                        from = to;
                    }
                }
            }
        }
        response
    }
}
