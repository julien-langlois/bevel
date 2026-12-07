//! Status marks: dots, legend items, avatars and a spinner.

use std::time::Duration;

use egui::{Color32, Response, Role, Sense, Shape, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use super::{Kit, Tone};

/// A filled dot: a state beside a name, an unread mark.
pub struct StatusDot {
    color: Color32,
    diameter: f32,
    label: Option<String>,
}

impl StatusDot {
    pub fn new(color: Color32) -> Self {
        Self { color, diameter: 8.0, label: None }
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// What the dot means, for screen readers (a dot alone says nothing to them).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Widget for StatusDot {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.diameter), Sense::hover());
        ui.painter().circle_filled(rect.center(), self.diameter / 2.0, self.color);
        if let Some(label) = self.label {
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &label));
        }
        response
    }
}

/// A chart legend entry: a dot, its name, and optionally its value ("● Merged 3").
pub struct LegendItem<'a> {
    color: Color32,
    label: &'a str,
    value: Option<&'a str>,
}

impl<'a> LegendItem<'a> {
    pub fn new(color: Color32, label: &'a str) -> Self {
        Self { color, label, value: None }
    }

    pub fn value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }
}

impl Widget for LegendItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let label = ui.painter().layout_no_wrap(self.label.to_owned(), kit.font(-1.0), kit.text_secondary);
        let value = self.value.map(|v| ui.painter().layout_no_wrap(v.to_owned(), kit.medium_font(-1.0), self.color));
        let dot = 7.0;
        let width = dot + 6.0 + label.size().x + value.as_ref().map_or(0.0, |v| 5.0 + v.size().x);
        let (rect, response) = ui.allocate_exact_size(vec2(width, label.size().y.max(dot)), Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().circle_filled(pos2(rect.left() + dot / 2.0, rect.center().y), dot / 2.0, self.color);
            let x = rect.left() + dot + 6.0;
            let label_width = label.size().x;
            ui.painter().galley(pos2(x, rect.center().y - label.size().y / 2.0), label, kit.text_secondary);
            if let Some(value) = value {
                ui.painter().galley(pos2(x + label_width + 5.0, rect.center().y - value.size().y / 2.0), value, self.color);
            }
        }
        let name = match self.value {
            Some(value) => format!("{} {value}", self.label),
            None => self.label.to_owned(),
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
        response
    }
}

/// A round avatar with a person's initials, in a tone picked from the name: each person keeps
/// theirs from one run to the next.
pub struct Avatar<'a> {
    name: &'a str,
    diameter: f32,
    tones: Option<&'a [Tone]>,
}

impl<'a> Avatar<'a> {
    pub fn new(name: &'a str) -> Self {
        Self { name, diameter: 24.0, tones: None }
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// The tones to pick from (the kit's info, success and warning tones otherwise).
    pub fn tones(mut self, tones: &'a [Tone]) -> Self {
        self.tones = Some(tones);
        self
    }

    /// Up to two initials, from the first letters of the name's first two words.
    pub fn initials(name: &str) -> String {
        name.split_whitespace().filter_map(|word| word.chars().find(|c| c.is_alphanumeric())).take(2).flat_map(char::to_uppercase).collect()
    }
}

impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let fallback = [kit.tones.info, kit.tones.success, kit.tones.warning, kit.tones.danger, kit.tones.neutral];
        let tones = self.tones.filter(|t| !t.is_empty()).unwrap_or(&fallback);
        let hash = self.name.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
        let tone = tones[hash as usize % tones.len()];
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.diameter), Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().circle_filled(rect.center(), self.diameter / 2.0, tone.bg);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                Self::initials(self.name),
                egui::FontId::new(self.diameter * 0.42, kit.strong.clone()),
                tone.fg,
            );
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, self.name));
        response
    }
}

/// Frames per second of a [`Spinner`]: enough to read as motion, without repainting the whole
/// window at the display's rate for as long as it shows.
const SPINNER_FPS: f64 = 12.0;

/// A turning arc: work in progress. It repaints at a modest, steady rate.
pub struct Spinner {
    size: f32,
    color: Option<Color32>,
}

impl Spinner {
    pub fn new() -> Self {
        Self { size: 16.0, color: None }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The arc's color (the accent otherwise).
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        response.widget_info(|| WidgetInfo::new(Role::ProgressIndicator));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let time = ui.input(|i| i.time);
        let step = (time * SPINNER_FPS).floor();
        ui.ctx().request_repaint_after(Duration::from_secs_f64(((step + 1.0) / SPINNER_FPS - time).max(0.0)));
        let time = step / SPINNER_FPS;
        let radius = self.size * 0.5 - 2.0;
        let count = (radius.round() as u32).clamp(8, 64);
        let start = time * std::f64::consts::TAU;
        let end = start + 240f64.to_radians() * time.sin();
        let points: Vec<_> = (0..count)
            .map(|i| {
                let angle = egui::emath::lerp(start..=end, f64::from(i) / f64::from(count));
                let (sin, cos) = angle.sin_cos();
                rect.center() + radius * vec2(cos as f32, sin as f32)
            })
            .collect();
        ui.painter().add(Shape::line(points, Stroke::new((self.size / 8.0).clamp(1.5, 3.0), self.color.unwrap_or(kit.accent))));
        response
    }
}
