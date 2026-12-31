//! A segmented control: one choice among a few, side by side.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{CornerRadius, CursorIcon, Key, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring};

/// One choice among a few options ("4 weeks" | "Quarter"), each a segment of one outlined group.
///
/// `selected` is the index of the chosen option; a click (or Enter/Space on a focused segment)
/// sets it and marks the returned response changed. The left and right arrows move the choice
/// while a segment has focus. Screen readers hear a radio group.
///
/// Each segment is as wide as its text; [`Segmented::fill_width`] shares the width available
/// among them equally. [`Segmented::show_each`] hands each segment's response to the app, to say
/// what an option means in a tooltip of its own.
///
/// ```ignore
/// ui.add(Segmented::new(&mut range, &["4 weeks", "Quarter"]));
/// Segmented::new(&mut by, &["Week", "Month"]).fill_width().show_each(ui, |i, r| r.on_hover_text(HELP[i]));
/// ```
pub struct Segmented<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    id_salt: Option<egui::IdSalt>,
    fill_width: bool,
}

impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, id_salt: None, fill_width: false }
    }

    /// Tells two segmented controls apart in one `Ui` scope.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    /// Takes the width available, shared equally among the segments; a text too long for its
    /// share ends in "…".
    pub fn fill_width(mut self) -> Self {
        self.fill_width = true;
        self
    }

    /// Draws it and hands each segment's response to `each` with its index, and takes it back:
    /// the place for a tooltip per option. The response returned is the group's, as `ui.add`'s.
    pub fn show_each(self, ui: &mut Ui, mut each: impl FnMut(usize, Response) -> Response) -> Response {
        self.draw(ui, &mut each)
    }

    fn draw(self, ui: &mut Ui, each: &mut dyn FnMut(usize, Response) -> Response) -> Response {
        let kit = Kit::for_ui(ui);
        let font = kit.medium_font(-0.5);
        let pad = 12.0;
        let inset = 3.0;
        let share = self.fill_width.then(|| (ui.available_width() - inset * 2.0).max(0.0) / self.options.len().max(1) as f32);
        let galleys: Vec<_> = self
            .options
            .iter()
            .map(|o| {
                let mut job = LayoutJob::single_section((*o).to_owned(), TextFormat::simple(font.clone(), egui::Color32::PLACEHOLDER));
                // 4 points clear at each end of a share: less than the usual padding, before cutting.
                let max_width = share.map_or(f32::INFINITY, |share| (share - 8.0).max(0.0));
                job.wrap = TextWrapping { max_width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
                ui.painter().layout_job(job)
            })
            .collect();
        let widths: Vec<f32> = galleys.iter().map(|g| share.unwrap_or(g.size().x + pad * 2.0)).collect();
        let height = kit.control_height + 2.0;
        let total = widths.iter().sum::<f32>() + inset * 2.0;
        let (rect, mut group) = ui.allocate_exact_size(vec2(total, height), Sense::hover());
        // The group's own position-based id tells identical controls apart; a salt makes it stable.
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => group.id,
        };
        group.widget_info(|| WidgetInfo::labeled(Role::RadioGroup, ui.is_enabled(), self.options.join(", ")));
        let outer_radius = CornerRadius::same(kit.radii.medium + 2);
        ui.painter().crisp_frame(rect, outer_radius, kit.input, kit.border);

        let count = self.options.len();
        let mut x = rect.left() + inset;
        // The caller's index as is: out of range, no segment shows as chosen and any click repairs it.
        let current = *self.selected;
        let mut chosen = current;
        let mut changed = false;
        let mut moved = false;
        // The segments in a child `Ui` whose accessibility parent is the group: a screen reader
        // hears a focused segment as part of the group. `new_child`, not `scope_builder`: the
        // group's space is already allocated.
        let parent = group.id;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).accessibility_parent(parent));
        {
            let ui = &mut child;
            for (index, (galley, width)) in galleys.into_iter().zip(widths).enumerate() {
                let segment = Rect::from_min_size(pos2(x, rect.top() + inset), vec2(width, height - inset * 2.0));
                x += width;
                let response = ui.interact(segment, id.with(index), Sense::click());
                let is_selected = index == current;
                response.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), is_selected, self.options[index]));
                if response.clicked() && !is_selected {
                    chosen = index;
                    changed = true;
                }
                // One move per key press: the newly focused segment comes later in this loop.
                if response.has_focus() && count > 1 && !moved {
                    // The arrows move the choice, not egui's focus to a neighbouring widget.
                    let filter = egui::EventFilter { horizontal_arrows: true, ..Default::default() };
                    ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
                    let (left, right) = ui.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight)));
                    let target = if right {
                        Some((index + 1) % count)
                    } else if left {
                        Some((index + count - 1) % count)
                    } else {
                        None
                    };
                    if let Some(target) = target {
                        chosen = target;
                        changed = true;
                        moved = true;
                        ui.memory_mut(|m| m.request_focus(id.with(target)));
                    }
                }
                let radius = CornerRadius::same(kit.radii.medium);
                let color = if is_selected {
                    kit.text
                } else if response.hovered() {
                    ui.painter().crisp_fill(segment, radius, kit.raised);
                    kit.text
                } else {
                    kit.text_secondary
                };
                if is_selected {
                    ui.painter().crisp_fill(segment, radius, kit.selection);
                }
                ui.painter().galley(segment.center() - galley.size() / 2.0, galley, color);
                focus_ring(ui, &kit, &response, kit.radii.medium);
                group = group.union(each(index, response.on_hover_cursor(CursorIcon::PointingHand)));
            }
        }
        if changed {
            *self.selected = chosen;
            group.mark_changed();
        }
        group
    }
}

impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.draw(ui, &mut |_, response| response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};

    const PERIODS: &[&str] = &["Week", "Month", "Since the last release"];

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(520.0, 200.0)).build_ui_state(ui, state);
        h.run();
        h
    }

    #[test]
    fn segments_share_the_width_available_equally() {
        let mut h = harness((0usize, Rect::NOTHING), |ui, (selected, rect)| {
            ui.allocate_ui(vec2(300.0, 0.0), |ui| *rect = ui.add(Segmented::new(selected, PERIODS).fill_width()).rect);
        });
        assert_eq!(h.state().1.width(), 300.0);
        let widths: Vec<f32> = PERIODS.iter().map(|name| h.get_by_label(name).rect().width()).collect();
        assert!(widths.iter().all(|w| (w - 98.0).abs() < 0.1), "{widths:?}");
        h.get_by_label("Since the last release").click();
        h.run();
        assert_eq!(h.state().0, 2, "a cut option keeps its name and its click");
    }

    #[test]
    fn segments_stay_as_wide_as_their_text_otherwise() {
        let h = harness(0usize, |ui, selected| {
            ui.add(Segmented::new(selected, PERIODS));
        });
        assert!(h.get_by_label("Month").rect().width() < h.get_by_label("Since the last release").rect().width());
    }

    #[test]
    fn each_segment_goes_through_the_app_and_the_choice_still_changes() {
        let mut h = harness((0usize, Vec::new(), 0usize), |ui, (selected, seen, changes)| {
            seen.clear();
            let group = Segmented::new(selected, PERIODS).show_each(ui, |index, response| {
                seen.push(index);
                response.on_hover_text("What it covers")
            });
            *changes += usize::from(group.changed());
        });
        assert_eq!(h.state().1, vec![0, 1, 2]);
        h.get_by_label("Month").click();
        h.run();
        assert_eq!((h.state().0, h.state().2), (1, 1));
    }

    #[test]
    fn no_option_at_all_draws_an_empty_group() {
        let h = harness(0usize, |ui, selected| {
            ui.add(Segmented::new(selected, &[]).fill_width());
        });
        assert_eq!(*h.state(), 0);
    }
}
