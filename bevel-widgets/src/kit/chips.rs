//! Small rounded labels: state badges, count bubbles and filter chips.

use egui::{Color32, CornerRadius, CursorIcon, FontId, Painter, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Kit, Tone, focus_ring};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing): the widget
/// keeps the auto traits of its other fields.
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// What a [`Badge`] shows before its text.
enum Lead<'a> {
    Dot,
    Icon(PaintIcon<'a>),
}

/// A tone-colored label: a state (`MERGED`, `Active`), a tag, a label from a tracker.
///
/// ```ignore
/// ui.add(Badge::new("MERGED", kit.tones.success).strong());
/// ui.add(Badge::new("backend", tone).mono());
/// if ui.add(Badge::new("!482", kit.tones.neutral).mono().clickable(true)).clicked() { open(482); }
/// ```
pub struct Badge<'a> {
    text: &'a str,
    tone: Tone,
    strong: bool,
    mono: bool,
    pill: bool,
    outlined: bool,
    lead: Option<Lead<'a>>,
    clickable: bool,
    name: Option<&'a str>,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str, tone: impl Into<Tone>) -> Self {
        Self { text, tone: tone.into(), strong: false, mono: false, pill: false, outlined: false, lead: None, clickable: false, name: None }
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

    /// A dot in the tone before the text: a live state ("● Running").
    pub fn dot(mut self) -> Self {
        self.lead = Some(Lead::Dot);
        self
    }

    /// A mark before the text, painted by the app in a square four fifths of the text's height,
    /// in the tone's foreground (a check, a branch glyph).
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.lead = Some(Lead::Icon(AssertUnwindSafe(Box::new(paint))));
        self
    }

    /// Makes it a button (the number of an item that opens it, a role that can be changed): an
    /// outline in its tone on hover, a pointing hand, the keyboard focus and its ring, Enter and
    /// Space. The app reads `clicked()`.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// What screen readers call it, when its text alone does not say it ("!482" → "Open !482").
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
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
        let side = galley.size().y;
        let lead = match self.lead {
            None => 0.0,
            Some(Lead::Dot) => 6.0 + 5.0,
            Some(Lead::Icon(_)) => side + 3.0,
        };
        let (rect, response) =
            ui.allocate_exact_size(galley.size() + padding * 2.0 + vec2(lead, 0.0), if self.clickable { Sense::click() } else { Sense::hover() });
        if ui.is_rect_visible(rect) {
            let radius = if self.pill { CornerRadius::same((rect.height() / 2.0).ceil() as u8) } else { CornerRadius::same(kit.radii.small) };
            let lit = self.clickable && ui.is_enabled() && (response.hovered() || response.has_focus());
            if self.outlined {
                let fill = if lit { self.tone.bg } else { Color32::TRANSPARENT };
                ui.painter().crisp_frame(rect, radius, fill, self.tone.fg.gamma_multiply(if lit { 1.0 } else { 0.6 }));
            } else if lit {
                ui.painter().crisp_frame(rect, radius, self.tone.bg, self.tone.fg.gamma_multiply(0.6));
            } else {
                ui.painter().rect_filled(rect, radius, self.tone.bg);
            }
            if self.clickable {
                focus_ring(ui, &kit, &response, radius.nw);
            }
            let left = rect.left() + padding.x;
            match self.lead {
                None => {}
                Some(Lead::Dot) => {
                    ui.painter().circle_filled(pos2(left + 3.0, rect.center().y), 3.0, self.tone.fg);
                }
                Some(Lead::Icon(AssertUnwindSafe(paint))) => {
                    paint(ui.painter(), Rect::from_center_size(pos2(left + side / 2.0, rect.center().y), Vec2::splat(side * 0.8)), self.tone.fg)
                }
            }
            ui.painter().galley(pos2(left + lead, rect.top() + padding.y), galley, self.tone.fg);
        }
        let name = self.name.unwrap_or(self.text);
        if self.clickable {
            response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
            response
        }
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
            ui.painter().crisp_frame(rect, radius, fill, border);
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
        }
        focus_ring(ui, &kit, &response, (height / 2.0) as u8);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// One choice of a small set, as a chip: a persona, a start page. Clicking it picks it (the app
/// sets `selected` from the response); screen readers hear a radio button. Picked, it is
/// outlined in the accent on the selection fill, or filled with the accent when
/// [`ChoiceChip::solid`].
pub struct ChoiceChip<'a> {
    selected: bool,
    text: &'a str,
    solid: bool,
}

impl<'a> ChoiceChip<'a> {
    pub fn new(selected: bool, text: &'a str) -> Self {
        Self { selected, text, solid: false }
    }

    /// A fully rounded pill filled with the accent once picked: the louder look, for a choice
    /// that stands alone in its row.
    pub fn solid(mut self) -> Self {
        self.solid = true;
        self
    }
}

impl Widget for ChoiceChip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let on = self.selected;
        let font = if on && !self.solid { kit.strong_font(-0.5) } else { kit.medium_font(if self.solid { -1.0 } else { -0.5 }) };
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), font, Color32::PLACEHOLDER);
        let height = if self.solid { 30.0 } else { 32.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + if self.solid { 24.0 } else { 26.0 }, height), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), on, self.text));
        let radius = if self.solid { (height / 2.0) as u8 } else { kit.radii.medium };
        if ui.is_rect_visible(rect) {
            let (fill, border, color) = match (on, self.solid, response.hovered()) {
                (true, true, _) => (kit.accent_fill, kit.accent_fill, kit.on_accent),
                (true, false, _) => (kit.selection, kit.accent, kit.text),
                (false, _, true) => (kit.raised, kit.text_muted, kit.text),
                (false, _, false) => (Color32::TRANSPARENT, kit.border, kit.text_secondary),
            };
            ui.painter().crisp_frame(rect, CornerRadius::same(radius), fill, border);
            ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
        }
        focus_ring(ui, &kit, &response, radius);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// A clickable legend entry that filters by what it names: a dot, the name and a count
/// ("● Conflict 1"). [`LegendChip::selected`] fills it with its tone (the filter in use);
/// [`LegendChip::dimmed`] fades it (another one is in use). The app acts on the click.
pub struct LegendChip<'a> {
    text: &'a str,
    count: &'a str,
    tone: Tone,
    dot: Option<Color32>,
    selected: bool,
    dimmed: bool,
    outlined: bool,
    count_in_tone: bool,
}

impl<'a> LegendChip<'a> {
    pub fn new(text: &'a str, count: &'a str, tone: impl Into<Tone>) -> Self {
        Self { text, count, tone: tone.into(), dot: None, selected: false, dimmed: false, outlined: false, count_in_tone: false }
    }

    /// The dot's color, when it differs from the tone's foreground (a chart's swatch).
    pub fn dot_color(mut self, color: Color32) -> Self {
        self.dot = Some(color);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }

    /// A soft outline while idle: chips standing on their own rather than under a chart.
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }

    /// The count in the tone's foreground (when it is not "0"): counts that call for action.
    pub fn count_in_tone(mut self) -> Self {
        self.count_in_tone = true;
        self
    }
}

impl Widget for LegendChip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let text_color = if self.dimmed { kit.text_muted } else { kit.text_secondary };
        let count_color = if self.dimmed {
            kit.text_muted
        } else if self.count_in_tone && self.count != "0" {
            self.tone.fg
        } else {
            kit.text
        };
        let name = ui.painter().layout_no_wrap(self.text.to_owned(), kit.medium_font(-1.5), text_color);
        let count = ui.painter().layout_no_wrap(self.count.to_owned(), kit.strong_font(-1.5), count_color);
        let height = 24.0;
        let (rect, response) = ui.allocate_exact_size(vec2(10.0 + 13.0 + name.size().x + 6.0 + count.size().x + 10.0, height), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), self.selected, format!("{} {}", self.text, self.count)));
        let radius = CornerRadius::same((height / 2.0) as u8);
        if ui.is_rect_visible(rect) {
            if self.selected {
                ui.painter().crisp_frame(rect, radius, self.tone.bg, self.tone.fg);
            } else if response.hovered() {
                ui.painter().rect_filled(rect, radius, kit.raised);
            } else if self.outlined {
                ui.painter().crisp_frame(rect, radius, Color32::TRANSPARENT, kit.border_soft);
            }
            let dot = self.dot.unwrap_or(self.tone.fg);
            let dot = if self.dimmed { dot.gamma_multiply(0.35) } else { dot };
            let mut x = rect.left() + 10.0;
            ui.painter().circle_filled(pos2(x + 3.5, rect.center().y), 3.5, dot);
            x += 13.0;
            let name_width = name.size().x;
            ui.painter().galley(pos2(x, rect.center().y - name.size().y / 2.0), name, text_color);
            x += name_width + 6.0;
            ui.painter().galley(pos2(x, rect.center().y - count.size().y / 2.0), count, count_color);
        }
        focus_ring(ui, &kit, &response, (height / 2.0) as u8);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Key;
    use egui_kittest::{
        Harness,
        kittest::{NodeT as _, Queryable as _},
    };

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(320.0, 200.0)).build_ui_state(ui, state);
        h.run();
        h
    }

    #[test]
    fn a_clickable_badge_is_a_button_for_the_pointer_and_the_keyboard() {
        let mut h = harness(0usize, |ui, clicks| {
            let tone = Kit::for_ui(ui).tones.info;
            *clicks += usize::from(ui.add(Badge::new("!482", tone).mono().clickable(true).name("Open !482")).clicked());
        });
        assert_eq!(h.get_by_label("Open !482").accesskit_node().role(), Role::Button);
        h.get_by_label("Open !482").click();
        h.run();
        assert_eq!(*h.state(), 1);
        h.get_by_label("Open !482").focus();
        h.run();
        for (key, clicks) in [(Key::Enter, 2), (Key::Space, 3)] {
            h.key_press(key);
            h.run();
            assert_eq!(*h.state(), clicks, "{key:?}");
        }
    }

    #[test]
    fn a_badge_stays_a_label_and_the_same_size_unless_clickable() {
        let mut h = harness([Vec2::ZERO; 2], |ui, sizes| {
            let tone = Kit::for_ui(ui).tones.success;
            let plain = ui.add(Badge::new("MERGED", tone).strong());
            assert!(!plain.sense.senses_click() && !plain.clicked());
            sizes[0] = plain.rect.size();
            sizes[1] = ui.add(Badge::new("OPEN IT", tone).strong().clickable(false)).rect.size();
        });
        h.run();
        assert_eq!(h.get_by_label("MERGED").accesskit_node().role(), Role::Label);
        assert_eq!(h.state()[0].y, h.state()[1].y);
    }
}
