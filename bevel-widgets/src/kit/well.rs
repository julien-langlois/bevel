//! Sunken surfaces inside a panel: a well, and a command to copy.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    CornerRadius, CursorIcon, FontId, Frame, Id, InnerResponse, Margin, Rect, Response, Role, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::paint::{Crisp as _, hairline_width};
use super::{Kit, focus_ring, glyph};

/// A sunken box inside a panel or a card: a ticket's summary in a side panel, a preview, a list
/// set apart. The [`super::Card`] sits on the content area; the well sits in what is already a
/// surface, one step down (the input fill, a soft outline, the medium radius).
///
/// ```ignore
/// Well::new().show(ui, |ui| { ui.label("#4271 · In progress"); });
/// ```
pub struct Well {
    margin: Margin,
}

impl Well {
    pub fn new() -> Self {
        Self { margin: Margin::symmetric(14, 12) }
    }

    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.margin = margin.into();
        self
    }

    /// The well's frame as [`Well::show`] draws it in `ui`, to show with egui's own `Frame`
    /// API; its outline is one crisp device pixel.
    pub fn frame_for(&self, ui: &Ui) -> Frame {
        let kit = Kit::for_ui(ui);
        Frame::new()
            .fill(kit.input)
            .stroke(Stroke::new(hairline_width(ui.ctx().pixels_per_point()), kit.border_soft))
            .corner_radius(CornerRadius::same(kit.radii.large.saturating_sub(2)))
            .inner_margin(self.margin)
    }

    /// Draws the well across the available width, `body` inside it.
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        self.frame_for(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            body(ui)
        })
    }
}

impl Default for Well {
    fn default() -> Self {
        Self::new()
    }
}

/// How long "Copied" shows after a copy, in seconds.
const COPIED_FOR: f64 = 1.5;

/// A command or a value to copy, in monospace on one line in a sunken box, a copy sign at its
/// right: a click (or Space/Enter) puts it on the clipboard and shows "Copied" there for a
/// moment. Too long for the width, it ends in an ellipsis and copies whole;
/// [`CommandBox::multiline`] wraps it instead and keeps its line breaks, for several commands to
/// run in turn.
///
/// `clicked()` on the response says it was copied. Screen readers hear a button named "Copy"
/// ([`CommandBox::copy_name`]), described by the text.
///
/// ```ignore
/// ui.add(CommandBox::new("git cherry-pick -x a23fed5"));
/// ui.add(CommandBox::new("git fetch origin\ngit rebase origin/main").multiline());
/// ```
pub struct CommandBox<'a> {
    text: &'a str,
    copy_name: &'a str,
    copied: &'a str,
    multiline: bool,
}

impl<'a> CommandBox<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, copy_name: "Copy", copied: "Copied", multiline: false }
    }

    /// The accessible name of the box (and the app's tooltip): "Copy" otherwise.
    pub fn copy_name(mut self, name: &'a str) -> Self {
        self.copy_name = name;
        self
    }

    /// What shows after a copy: "Copied" otherwise.
    pub fn copied_text(mut self, text: &'a str) -> Self {
        self.copied = text;
        self
    }

    /// Shows the whole text, wrapped to the width and on its own lines, the box as tall as it
    /// needs and the copy sign level with the first line.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
}

impl egui::Widget for CommandBox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let font = FontId::monospace(kit.text_size - 1.0);
        let icon = 14.0;
        let width = ui.available_width();
        // Wrapped to the room beside the copy sign, so a copy does not move the text.
        let wrapped = self.multiline.then(|| {
            let room = (width - 8.0 - icon - 16.0).max(0.0);
            ui.painter().layout(self.text.to_owned(), font.clone(), kit.text, room)
        });
        let height = wrapped.as_ref().map_or(kit.control_height, |galley| (galley.size().y + 12.0).max(kit.control_height));
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        // The line the copy sign is level with.
        let first_line = match &wrapped {
            Some(galley) if galley.rows.len() > 1 => {
                let row = galley.rows.first().map_or(0.0, |row| row.rect().height());
                Rect::from_min_size(rect.min + vec2(0.0, 6.0), vec2(rect.width(), row))
            }
            _ => rect,
        };
        let name = self.copy_name;
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(self.text));
        let key = Id::NULL.with("bevel-kit-copied").with(response.id);
        let now = ui.input(|i| i.time);
        if response.clicked() {
            ui.ctx().copy_text(self.text.to_owned());
            ui.data_mut(|d| d.insert_temp(key, now));
        }
        let copied = ui.data(|d| d.get_temp::<f64>(key)).is_some_and(|at| now - at < COPIED_FOR);
        if copied {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(kit.radii.small);
            let fill = if response.hovered() { kit.raised } else { kit.input };
            ui.painter().crisp_frame(rect, radius, fill, kit.border_soft);
            if let Some(galley) = wrapped.clone() {
                ui.painter().galley(pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, kit.text);
            }
            let middle = first_line.center().y;
            let right = if copied {
                // The tick drawn, not a "✓" glyph: the app's fonts may not have one.
                let galley = ui.painter().layout_no_wrap(self.copied.to_owned(), kit.font(-1.0), kit.tones.success.fg);
                let at = pos2(rect.right() - 8.0 - galley.size().x, middle - galley.size().y / 2.0);
                let width = galley.size().x + 16.0;
                if wrapped.is_some() {
                    // The message lies over the end of the first line: the box's fill behind it.
                    let behind = Rect::from_min_size(at, galley.size()).with_min_x(at.x - 16.0).expand2(vec2(4.0, 1.0));
                    ui.painter().crisp_fill(behind, radius, fill);
                }
                glyph::tick(ui.painter(), Rect::from_center_size(pos2(at.x - 8.0, middle), Vec2::splat(12.0)), kit.tones.success.fg);
                ui.painter().galley(at, galley, kit.tones.success.fg);
                width
            } else {
                glyph::copy(ui.painter(), Rect::from_center_size(pos2(rect.right() - 8.0 - icon / 2.0, middle), Vec2::splat(icon)), kit.text_muted);
                icon
            };
            if wrapped.is_none() {
                let mut job = LayoutJob::single_section(self.text.to_owned(), TextFormat::simple(font, kit.text));
                job.wrap = TextWrapping {
                    max_width: (rect.width() - 8.0 - right - 16.0).max(0.0),
                    max_rows: 1,
                    break_anywhere: true,
                    overflow_character: Some('…'),
                };
                let galley = ui.painter().layout_job(job);
                ui.painter().galley(pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, kit.text);
            }
        }
        focus_ring(ui, &kit, &response, kit.radii.small);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};

    const STEPS: &str = "git fetch origin\ngit switch feat/shipments-over-graphql\ngit rebase origin/main";

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(520.0, 300.0)).build_ui_state(ui, state);
        h.run();
        h
    }

    #[test]
    fn a_multiline_box_shows_every_line_and_copies_them_all() {
        let mut h = harness([Rect::NOTHING; 2], |ui, rects| {
            rects[0] = ui.add(CommandBox::new("git fetch origin").copy_name("Copy the first")).rect;
            rects[1] = ui.add(CommandBox::new(STEPS).multiline().copy_name("Copy the steps")).rect;
        });
        let [one, all] = *h.state();
        assert!(all.height() > one.height() * 1.4, "{} against {}", all.height(), one.height());
        assert_eq!(all.width(), one.width());
        h.get_by_label("Copy the steps").click();
        h.step();
        let copied = h.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t == STEPS));
        assert!(copied);
        h.run();
        assert_eq!(h.state()[1], all, "saying it was copied moves nothing");
    }

    #[test]
    fn a_multiline_box_wraps_to_a_narrow_width_and_keeps_a_controls_height_for_one_line() {
        let h = harness([Rect::NOTHING; 3], |ui, rects| {
            rects[0] = ui.add(CommandBox::new("git status")).rect;
            rects[1] = ui.add(CommandBox::new("git status").multiline()).rect;
            ui.allocate_ui(vec2(140.0, 0.0), |ui| {
                rects[2] = ui.add(CommandBox::new("git cherry-pick -x a23fed53ec9dbf3e4aad09365ea823").multiline()).rect;
            });
        });
        let [plain, short, narrow] = *h.state();
        assert_eq!(plain.height(), short.height());
        assert!(narrow.width() <= 140.0 && narrow.height() > short.height());
    }

    #[test]
    fn a_multiline_box_breaks_a_word_longer_than_its_width() {
        let ctx = egui::Context::default();
        let mut output = egui::FullOutput::default();
        let mut boxed = Rect::NOTHING;
        for _ in 0..2 {
            output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.allocate_ui(vec2(140.0, 0.0), |ui| {
                    boxed = ui.add(CommandBox::new("a23fed53ec9dbf3e4aad09365ea823affc726e4da23fed53ec9dbf3e").multiline()).rect;
                });
            });
            output.textures_delta.clear();
        }
        let text = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(Rect::from_min_size(t.pos, t.galley.size())),
            _ => None,
        });
        let text = text.unwrap();
        assert!(boxed.contains_rect(text), "{text:?} out of {boxed:?}");
    }
}
