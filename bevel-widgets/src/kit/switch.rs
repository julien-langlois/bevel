//! An on/off switch with its label.

use egui::{Color32, CornerRadius, CursorIcon, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;

use super::{Kit, focus_ring_at};

/// The track's size, in points.
pub(crate) const TRACK: egui::Vec2 = vec2(30.0, 17.0);

/// Paints the track and its knob in `track`, `how_on` of the way from off (0) to on (1).
pub(crate) fn paint_track(ui: &Ui, kit: &Kit, track: egui::Rect, how_on: f32) {
    let radius = CornerRadius::same((TRACK.y / 2.0).ceil() as u8);
    ui.painter().rect_filled(track, radius, kit.border.lerp_to_gamma(kit.accent_fill, how_on));
    // Off, an outline: the track reads on any surface, not only its knob.
    if how_on < 1.0 {
        let outline = kit.text_muted.gamma_multiply(0.55 * (1.0 - how_on));
        ui.painter().crisp_frame(track, radius, Color32::TRANSPARENT, outline);
    }
    let knob = TRACK.y / 2.0 - 2.0;
    let x = egui::lerp(track.left() + TRACK.y / 2.0..=track.right() - TRACK.y / 2.0, how_on);
    ui.painter().circle_filled(pos2(x, track.center().y), knob, Color32::WHITE);
}

/// An on/off switch that flips `on` when clicked (or on Enter/Space), then marks the response
/// changed. An empty label draws the track alone (beside a caption of its own); the label is
/// still needed as the accessible name, so pass it and use [`Switch::hide_label`].
pub struct Switch<'a> {
    on: &'a mut bool,
    label: &'a str,
    show_label: bool,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool, label: &'a str) -> Self {
        Self { on, label, show_label: true }
    }

    /// Draws the track alone; the label stays the accessible name.
    pub fn hide_label(mut self) -> Self {
        self.show_label = false;
        self
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let galley = self.show_label.then(|| ui.painter().layout_no_wrap(self.label.to_owned(), kit.font(0.0), Color32::PLACEHOLDER));
        let text_width = galley.as_ref().map_or(0.0, |g| g.size().x + 10.0);
        let (rect, mut response) = ui.allocate_exact_size(vec2(TRACK.x + text_width, kit.control_height), Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let on = *self.on;
        response.widget_info(|| WidgetInfo::selected(Role::Switch, ui.is_enabled(), on, self.label));
        if ui.is_rect_visible(rect) {
            let how_on = ui.ctx().animate_bool_responsive(response.id, on);
            let track = egui::Rect::from_min_size(pos2(rect.left(), rect.center().y - TRACK.y / 2.0), TRACK);
            let radius = CornerRadius::same((TRACK.y / 2.0).ceil() as u8);
            paint_track(ui, &kit, track, how_on);
            if let Some(galley) = galley {
                let color = if ui.is_enabled() { kit.text } else { kit.text_muted };
                ui.painter().galley(pos2(track.right() + 10.0, rect.center().y - galley.size().y / 2.0), galley, color);
            }
            focus_ring_at(ui, &kit, response.has_focus(), track, radius.nw);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
