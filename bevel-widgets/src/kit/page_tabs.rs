//! Tabs that switch the view of a page or a panel.

use egui::{Color32, CornerRadius, CursorIcon, Galley, Key, Rangef, Rect, Response, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};
use std::sync::Arc;

use super::paint::Crisp as _;
use super::{Kit, focus_ring};

/// Tabs over the views of a page ("Overview · Changes 12 · Pipelines"), or of a narrow panel as a
/// grid of pills ([`Tabs::pills`]). `selected` is the index of the view shown; a click (or
/// Enter/Space on a focused tab) sets it and marks the response changed, and the left and right
/// arrows move it while a tab has focus.
///
/// [`Tabs::counts`] puts a small count after a tab's name. Screen readers hear a tab list named
/// by [`Tabs::name`], each tab selected or not.
///
/// ```ignore
/// ui.add(Tabs::new(&mut view, &["Overview", "Changes", "Pipelines"]).counts(&[None, Some(12), None]));
/// ```
pub struct Tabs<'a> {
    selected: &'a mut usize,
    labels: &'a [&'a str],
    counts: &'a [Option<u64>],
    name: &'a str,
    columns: Option<usize>,
    id_salt: Option<egui::IdSalt>,
}

impl<'a> Tabs<'a> {
    pub fn new(selected: &'a mut usize, labels: &'a [&'a str]) -> Self {
        Self { selected, labels, counts: &[], name: "Tabs", columns: None, id_salt: None }
    }

    /// A count after each tab's name, by index; `None` (or past the end) shows none.
    pub fn counts(mut self, counts: &'a [Option<u64>]) -> Self {
        self.counts = counts;
        self
    }

    /// The tab list's accessible name ("Merge request").
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// Pills in a grid of `columns` equal columns across the width, in a framed track, for a
    /// narrow panel; underlined tabs in a row otherwise.
    pub fn pills(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }
}

/// A tab's laid-out name and count.
struct Laid {
    name: Arc<Galley>,
    count: Option<Arc<Galley>>,
}

impl Laid {
    fn width(&self) -> f32 {
        self.name.size().x + self.count.as_ref().map_or(0.0, |c| c.size().x + 12.0 + 6.0)
    }
}

impl Widget for Tabs<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let count = self.labels.len();
        let laid: Vec<Laid> = self
            .labels
            .iter()
            .enumerate()
            .map(|(i, label)| Laid {
                name: ui.painter().layout_no_wrap((*label).to_owned(), kit.medium_font(-0.5), Color32::PLACEHOLDER),
                count: self
                    .counts
                    .get(i)
                    .copied()
                    .flatten()
                    .map(|n| ui.painter().layout_no_wrap(super::Counter::new(n).text(), kit.strong_font(-3.0), Color32::PLACEHOLDER)),
            })
            .collect();

        // Every tab's rect, in the group's.
        let (rect, rects) = match self.columns {
            None => {
                let pad = 10.0;
                let height = kit.control_height + 8.0;
                let width = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let mut x = rect.left();
                let rects: Vec<Rect> = laid
                    .iter()
                    .map(|l| {
                        let w = l.width() + pad * 2.0;
                        let r = Rect::from_min_size(pos2(x, rect.top()), vec2(w, height));
                        x += w + 4.0;
                        r
                    })
                    .collect();
                (rect, rects)
            }
            Some(columns) => {
                let inset = 4.0;
                let gap = 4.0;
                let row = kit.control_height;
                let rows = count.div_ceil(columns).max(1);
                let width = ui.available_width();
                let height = rows as f32 * row + (rows - 1) as f32 * gap + inset * 2.0;
                let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
                let cell = (width - inset * 2.0 - gap * (columns - 1) as f32) / columns as f32;
                let rects = (0..count)
                    .map(|i| {
                        let (r, c) = (i / columns, i % columns);
                        Rect::from_min_size(
                            pos2(rect.left() + inset + c as f32 * (cell + gap), rect.top() + inset + r as f32 * (row + gap)),
                            vec2(cell, row),
                        )
                    })
                    .collect();
                (rect, rects)
            }
        };
        let mut group = ui.interact(rect, ui.auto_id_with("bevel-kit-tabs-group"), Sense::hover());
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => group.id,
        };
        let name = self.name;
        group.widget_info(|| WidgetInfo::labeled(Role::TabList, ui.is_enabled(), name));

        if ui.is_rect_visible(rect) {
            match self.columns {
                None => ui.painter().hairline_h(rect.x_range(), rect.bottom() - 0.5, kit.border_soft),
                Some(_) => ui.painter().crisp_frame(rect, CornerRadius::same(kit.radii.large.saturating_sub(2)), kit.input, kit.border_soft),
            }
        }

        let current = *self.selected;
        let mut chosen = current;
        let mut moved = false;
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).accessibility_parent(group.id));
        {
            let ui = &mut child;
            for (index, (l, tab)) in laid.into_iter().zip(rects).enumerate() {
                let response = ui.interact(tab, id.with(index), Sense::click());
                let is_selected = index == current;
                let label = self.labels[index];
                response.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), is_selected, label));
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_selected(is_selected));
                if response.clicked() {
                    chosen = index;
                }
                if response.has_focus() && count > 1 && !moved {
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
                        moved = true;
                        ui.memory_mut(|m| m.request_focus(id.with(target)));
                    }
                }
                if ui.is_rect_visible(tab) {
                    let hovered = response.hovered();
                    let color = if is_selected || hovered { kit.text } else { kit.text_secondary };
                    let radius = CornerRadius::same(kit.radii.medium);
                    match self.columns {
                        None => {
                            if hovered && !is_selected {
                                ui.painter().crisp_fill(tab.shrink2(vec2(0.0, 4.0)), radius, kit.raised);
                            }
                            if is_selected {
                                let bar = Rect::from_x_y_ranges(
                                    Rangef::new(tab.left() + 2.0, tab.right() - 2.0),
                                    Rangef::new(tab.bottom() - 2.0, tab.bottom()),
                                );
                                ui.painter().crisp_fill(bar, CornerRadius::same(1), kit.accent);
                            }
                        }
                        Some(_) => {
                            if is_selected {
                                ui.painter().crisp_fill(tab, radius, kit.selection);
                            } else if hovered {
                                ui.painter().crisp_fill(tab, radius, kit.raised);
                            }
                        }
                    }
                    let total = l.width();
                    let mut x = tab.center().x - total / 2.0;
                    let name_size = l.name.size();
                    ui.painter().galley(pos2(x, tab.center().y - name_size.y / 2.0), l.name, color);
                    x += name_size.x + 6.0;
                    if let Some(c) = l.count {
                        let pill = Rect::from_min_size(pos2(x, tab.center().y - 8.0), vec2(c.size().x + 12.0, 16.0));
                        ui.painter().crisp_fill(pill, CornerRadius::same(8), kit.raised);
                        ui.painter().galley(pill.center() - c.size() / 2.0, c, kit.text_secondary);
                    }
                    focus_ring(ui, &kit, &response, kit.radii.medium);
                }
                group = group.union(response.on_hover_cursor(CursorIcon::PointingHand));
            }
        }
        if chosen != current && chosen < count {
            *self.selected = chosen;
            group.mark_changed();
        }
        group
    }
}
