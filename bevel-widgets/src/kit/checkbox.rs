//! A check box with its label, and an optional detail under the label.

use egui::accesskit::Toggled;
use egui::{Color32, CornerRadius, CursorIcon, Galley, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};
use std::sync::Arc;

use super::paint::Crisp as _;
use super::{Kit, focus_ring_at, glyph};

/// The box's side, in points.
pub(crate) const BOX: f32 = 16.0;
/// Between the box (or a radio button's ring) and its label.
pub(crate) const GAP: f32 = 8.0;

/// A check box that flips `checked` when clicked (or on Space/Enter while focused), then marks the
/// response changed. The whole row toggles: box, label and detail.
///
/// [`Checkbox::detail`] adds a muted line under the label (what the choice does, where it
/// applies); [`Checkbox::indeterminate`] shows a dash for "some of a list" and reports a mixed
/// state to screen readers, and a click then checks it. [`Checkbox::hide_label`] draws the box
/// alone, the label kept as its accessible name.
///
/// ```ignore
/// ui.add(Checkbox::new(&mut forget, "Also delete the token").detail("https://gitlab.example.com"));
/// ```
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: &'a str,
    detail: Option<&'a str>,
    indeterminate: bool,
    show_label: bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, label: &'a str) -> Self {
        Self { checked, label, detail: None, indeterminate: false, show_label: true }
    }

    /// A muted line under the label, wrapped to the width available; screen readers hear it as
    /// the box's description.
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Shows a dash, neither checked nor not: some of the items it stands for are checked. A
    /// click checks it (`checked` becomes `true`); the app clears the mixed state.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Draws the box alone; the label stays the accessible name.
    pub fn hide_label(mut self) -> Self {
        self.show_label = false;
        self
    }
}

/// What a box shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Off,
    On,
    Mixed,
}

/// Paints a check box in `rect`: filled with a tick or a dash, an outline otherwise. In `tone`'s
/// foreground when there is one, the accent otherwise.
pub(crate) fn paint_box(ui: &Ui, kit: &Kit, rect: Rect, mark: Mark, hovered: bool, tone: Option<super::Tone>) {
    let radius = CornerRadius::same(kit.radii.small);
    if mark == Mark::Off {
        let border = match tone {
            Some(tone) => tone.fg.gamma_multiply(if hovered { 1.0 } else { 0.8 }),
            None if hovered => kit.text_secondary,
            None => kit.text_muted,
        };
        let fill = if hovered { kit.raised } else { kit.input };
        // 1.5 points: a box reads as a control, not as a card's outline.
        ui.painter().crisp_fill(rect, radius, fill);
        ui.painter().rect_stroke(rect.shrink(0.75), radius, egui::Stroke::new(1.5, border), egui::StrokeKind::Middle);
        return;
    }
    let (fill, sign) = tone.map_or((kit.accent_fill, kit.on_accent), |tone| (tone.fg, super::chips::contrasting(tone.fg)));
    ui.painter().crisp_fill(rect, radius, fill);
    let inner = rect.shrink(3.0);
    if mark == Mark::Mixed {
        glyph::minus(ui.painter(), inner, sign);
    } else {
        glyph::tick(ui.painter(), inner, sign);
    }
}

/// The label and detail laid out beside a 16-point mark (a box or a ring), and the row's size.
pub(crate) struct MarkText {
    pub label: Option<Arc<Galley>>,
    pub detail: Option<Arc<Galley>>,
    pub size: Vec2,
}

impl MarkText {
    pub fn layout(ui: &Ui, kit: &Kit, label: Option<&str>, detail: Option<&str>, width: f32) -> Self {
        let wrap = (width - BOX - GAP).max(40.0);
        let label = label.map(|l| ui.painter().layout(l.to_owned(), kit.font(0.0), Color32::PLACEHOLDER, wrap));
        let detail = label.as_ref().and(detail).map(|d| ui.painter().layout(d.to_owned(), kit.font(-1.5), Color32::PLACEHOLDER, wrap));
        let text_width = label.iter().chain(detail.iter()).map(|g| g.size().x).fold(0.0, f32::max);
        let text_height = label.as_ref().map_or(0.0, |g| g.size().y) + detail.as_ref().map_or(0.0, |g| g.size().y + 2.0);
        let width = if label.is_some() { BOX + GAP + text_width } else { BOX };
        Self { label, detail, size: vec2(width, text_height.max(kit.control_height - 6.0).max(BOX)) }
    }

    /// The 16-point square of the mark in `rect`: level with the label's first line.
    pub fn mark_rect(&self, rect: Rect) -> Rect {
        let center_y = match &self.label {
            Some(label) if self.detail.is_some() || label.rows.len() > 1 => {
                let first = label.rows.first().map_or(label.size().y, |r| r.rect().height());
                rect.top() + (self.size.y - self.text_height()) / 2.0 + first / 2.0
            }
            _ => rect.center().y,
        };
        Rect::from_center_size(pos2(rect.left() + BOX / 2.0, center_y), Vec2::splat(BOX))
    }

    fn text_height(&self) -> f32 {
        self.label.as_ref().map_or(0.0, |g| g.size().y) + self.detail.as_ref().map_or(0.0, |g| g.size().y + 2.0)
    }

    /// Paints the label (in `color`) and the muted detail under it.
    pub fn paint(self, ui: &Ui, kit: &Kit, rect: Rect, color: Color32) {
        let text_height = self.text_height();
        let x = rect.left() + BOX + GAP;
        let mut y = rect.top() + (self.size.y - text_height) / 2.0;
        if let Some(label) = self.label {
            let height = label.size().y;
            ui.painter().galley(pos2(x, y), label, color);
            y += height + 2.0;
        }
        if let Some(detail) = self.detail {
            ui.painter().galley(pos2(x, y), detail, kit.text_muted);
        }
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let text = MarkText::layout(ui, &kit, self.show_label.then_some(self.label), self.detail, ui.available_width());
        let (rect, mut response) = ui.allocate_exact_size(text.size, Sense::click());
        if response.clicked() {
            *self.checked = self.indeterminate || !*self.checked;
            response.mark_changed();
        }
        let (checked, mixed) = (*self.checked, self.indeterminate);
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), checked && !mixed, self.label));
        if mixed || self.detail.is_some() {
            let detail = self.detail;
            ui.ctx().accesskit_node_builder(response.id, |node| {
                if mixed {
                    node.set_toggled(Toggled::Mixed);
                }
                if let Some(detail) = detail {
                    node.set_description(detail);
                }
            });
        }
        if ui.is_rect_visible(rect) {
            let mark = text.mark_rect(rect);
            let sign = match (mixed, checked) {
                (true, _) => Mark::Mixed,
                (false, true) => Mark::On,
                (false, false) => Mark::Off,
            };
            paint_box(ui, &kit, mark, sign, response.hovered(), None);
            let color = if ui.is_enabled() { kit.text } else { kit.text_muted };
            text.paint(ui, &kit, rect, color);
            focus_ring_at(ui, &kit, response.has_focus(), mark, kit.radii.small);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
