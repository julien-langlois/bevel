//! A chip that stands for something applied (a filter, a label) and takes it away.

use egui::{Color32, CornerRadius, CursorIcon, Key, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, Tone, focus_ring, glyph};

/// Something applied, as a chip in its tone with a cross: "label: backend ✕". A click anywhere on
/// it, or Delete/Backspace while it has focus, removes it: the app reads
/// [`RemovableChipResponse::removed`] and drops the filter.
///
/// Screen readers hear a button named "Remove label: backend"; [`RemovableChip::remove_name`]
/// names it in another language.
///
/// ```ignore
/// if RemovableChip::new("label: backend").show(ui).removed { filters.remove(i); }
/// ```
pub struct RemovableChip<'a> {
    text: &'a str,
    tone: Option<Tone>,
    remove_name: Option<&'a str>,
}

/// What happened to a [`RemovableChip`] this frame.
pub struct RemovableChipResponse {
    pub response: Response,
    /// Clicked, or Delete/Backspace while focused: take it away.
    pub removed: bool,
}

impl<'a> RemovableChip<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, tone: None, remove_name: None }
    }

    /// Its tone (the info tone otherwise).
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// The accessible name of the chip ("Retirer label: backend"); "Remove" and the text otherwise.
    pub fn remove_name(mut self, name: &'a str) -> Self {
        self.remove_name = Some(name);
        self
    }

    pub fn show(self, ui: &mut Ui) -> RemovableChipResponse {
        let kit = Kit::for_ui(ui);
        let tone = self.tone.unwrap_or(kit.tones.info);
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), kit.font(-1.0), Color32::PLACEHOLDER);
        let height = 26.0;
        let cross = 10.0;
        let (rect, response) = ui.allocate_exact_size(vec2(10.0 + galley.size().x + 6.0 + cross + 8.0, height), Sense::click());
        let name = match self.remove_name {
            Some(name) => name.to_owned(),
            None => format!("Remove {}", self.text),
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &name));
        let key = response.has_focus() && ui.input(|i| i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace));
        let removed = response.clicked() || key;
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same((height / 2.0) as u8);
            let fill = if response.hovered() { tone.bg.gamma_multiply(1.6) } else { tone.bg };
            ui.painter().crisp_frame(rect, radius, fill, tone.fg.gamma_multiply(0.5));
            ui.painter().galley(pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0), galley, tone.fg);
            let mark = Rect::from_center_size(pos2(rect.right() - 8.0 - cross / 2.0, rect.center().y), Vec2::splat(cross));
            if response.hovered() {
                ui.painter().circle_filled(mark.center(), cross / 2.0 + 3.0, tone.fg.gamma_multiply(0.18));
            }
            glyph::close(ui.painter(), mark.expand(2.0), tone.fg);
        }
        focus_ring(ui, &kit, &response, (height / 2.0) as u8);
        RemovableChipResponse { response: response.on_hover_cursor(CursorIcon::PointingHand), removed }
    }
}
