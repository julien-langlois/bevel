//! Small rounded labels: state badges, count bubbles and filter chips.

use egui::{Color32, CornerRadius, CursorIcon, FontId, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, Widget, WidgetInfo, vec2};

use super::{Kit, Tone, focus_ring};

/// A tone-colored label: a state (`MERGED`, `Active`), a tag, a label from a tracker.
///
/// ```ignore
/// ui.add(Badge::new("MERGED", kit.tones.success).strong());
/// ui.add(Badge::new("backend", tone).mono());
/// ```
pub struct Badge<'a> {
    text: &'a str,
    tone: Tone,
    strong: bool,
    mono: bool,
    pill: bool,
    outlined: bool,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str, tone: impl Into<Tone>) -> Self {
        Self { text, tone: tone.into(), strong: false, mono: false, pill: false, outlined: false }
    }

    /// Strong, slightly spaced capitals: for states.
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }

    /// Monospace text: for code-like tags (labels, branch names).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Fully rounded ends.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// The tone's foreground as an outline, on no fill: a quieter badge.
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
}

impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let font = if self.mono {
            FontId::monospace(kit.text_size - 2.5)
        } else if self.strong {
            kit.strong_font(-2.5)
        } else {
            kit.font(-1.5)
        };
        let mut job = egui::text::LayoutJob::simple_singleline(self.text.to_owned(), font, self.tone.fg);
        if self.strong
            && let Some(section) = job.sections.first_mut()
        {
            section.format.extra_letter_spacing = 0.3;
        }
        let galley = ui.painter().layout_job(job);
        let padding = vec2(7.0, 2.0);
        let (rect, response) = ui.allocate_exact_size(galley.size() + padding * 2.0, Sense::hover());
        if ui.is_rect_visible(rect) {
            let radius = if self.pill { CornerRadius::same((rect.height() / 2.0).ceil() as u8) } else { CornerRadius::same(kit.radii.small) };
            if self.outlined {
                ui.painter().rect_stroke(rect, radius, Stroke::new(1.0, self.tone.fg.gamma_multiply(0.6)), StrokeKind::Inside);
            } else {
                ui.painter().rect_filled(rect, radius, self.tone.bg);
            }
            ui.painter().galley(rect.min + padding, galley, self.tone.fg);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, self.text));
        response
    }
}

/// A small round count: unread items on a rail icon, a tab's total. Counts over 99 read "99+".
pub struct Counter {
    count: u64,
    tone: Option<Tone>,
    solid: bool,
}

impl Counter {
    pub fn new(count: u64) -> Self {
        Self { count, tone: None, solid: true }
    }

    /// The tone (the warning tone otherwise).
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// The tone's tint behind its foreground, instead of the foreground as a solid fill: a quiet
    /// count beside a label.
    pub fn subtle(mut self) -> Self {
        self.solid = false;
        self
    }

    /// The text the counter shows.
    pub fn text(&self) -> String {
        if self.count > 99 { "99+".to_owned() } else { self.count.to_string() }
    }
}

impl Widget for Counter {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let tone = self.tone.unwrap_or(kit.tones.warning);
        let (fill, text_color) = if self.solid { (tone.fg, contrasting(tone.fg)) } else { (tone.bg, tone.fg) };
        let text = self.text();
        let galley = ui.painter().layout_no_wrap(text.clone(), kit.strong_font(-3.0), text_color);
        let height = (galley.size().y + 2.0).max(16.0);
        let size = Vec2::new((galley.size().x + 9.0).max(height), height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, CornerRadius::same((height / 2.0).ceil() as u8), fill);
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, text_color);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
        response
    }
}

/// The dark text color [`contrasting`] may pick.
const DARK_TEXT: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);

/// WCAG relative luminance of an opaque color.
fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// WCAG contrast ratio between two opaque colors.
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// White or the dark text color, whichever contrasts more with `fill`.
pub(crate) fn contrasting(fill: Color32) -> Color32 {
    if contrast(DARK_TEXT, fill) > contrast(Color32::WHITE, fill) { DARK_TEXT } else { Color32::WHITE }
}

/// A rounded toggle for filters ("Small", "Has conflicts"): flips `on` when clicked and marks
/// the response changed. On, it takes its tone.
pub struct FilterChip<'a> {
    on: &'a mut bool,
    text: &'a str,
    tone: Option<Tone>,
}

impl<'a> FilterChip<'a> {
    pub fn new(on: &'a mut bool, text: &'a str) -> Self {
        Self { on, text, tone: None }
    }

    /// The tone it takes when on (the info tone otherwise).
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }
}

impl Widget for FilterChip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let tone = self.tone.unwrap_or(kit.tones.info);
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), kit.font(-1.0), Color32::PLACEHOLDER);
        let height = 26.0;
        let (rect, mut response) = ui.allocate_exact_size(vec2(galley.size().x + 20.0, height), Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let on = *self.on;
        response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), on, self.text));
        if ui.is_rect_visible(rect) {
            let (fill, border, color) = if on {
                (tone.bg, tone.fg, tone.fg)
            } else if response.hovered() {
                (kit.raised, kit.text_muted, kit.text)
            } else {
                (Color32::TRANSPARENT, kit.border, kit.text_secondary)
            };
            let radius = CornerRadius::same((height / 2.0) as u8);
            ui.painter().rect(rect, radius, fill, Stroke::new(1.0, border), StrokeKind::Inside);
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
        }
        focus_ring(ui, &kit, &response, (height / 2.0) as u8);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
