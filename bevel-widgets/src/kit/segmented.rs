//! A segmented control: one choice among a few, side by side.

use egui::{CornerRadius, CursorIcon, Key, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring};

/// One choice among a few options ("4 weeks" | "Quarter"), each a segment of one outlined group.
///
/// `selected` is the index of the chosen option; a click (or Enter/Space on a focused segment)
/// sets it and marks the returned response changed. The left and right arrows move the choice
/// while a segment has focus. Screen readers hear a radio group.
pub struct Segmented<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    id_salt: Option<egui::IdSalt>,
}

impl<'a> Segmented<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, id_salt: None }
    }

    /// Tells two segmented controls apart in one `Ui` scope.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }
}

impl Widget for Segmented<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let font = kit.medium_font(-0.5);
        let pad = 12.0;
        let inset = 3.0;
        let galleys: Vec<_> =
            self.options.iter().map(|o| ui.painter().layout_no_wrap((*o).to_owned(), font.clone(), egui::Color32::PLACEHOLDER)).collect();
        let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + pad * 2.0).collect();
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
                group = group.union(response.on_hover_cursor(CursorIcon::PointingHand));
            }
        }
        if changed {
            *self.selected = chosen;
            group.mark_changed();
        }
        group
    }
}
