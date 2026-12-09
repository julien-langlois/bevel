//! One choice among a few, as a column (or a row) of radio buttons, plain or as cards.

use egui::{CornerRadius, CursorIcon, Key, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2};

use super::checkbox::{BOX, MarkText};
use super::paint::Crisp as _;
use super::{Kit, focus_ring_at};

/// Padding inside a card, in points.
const CARD_PAD: f32 = 12.0;

/// One choice among a few options, each a radio button with its label and an optional detail
/// under it ([`RadioGroup::details`]). `selected` is the chosen option's index; a click (or
/// Space/Enter on a focused option) sets it and marks the returned response changed, and the arrow
/// keys move the choice while an option has focus. Screen readers hear a radio group, named by
/// [`RadioGroup::name`].
///
/// [`RadioGroup::cards`] draws each option as an outlined card, the chosen one in the accent:
/// for a few choices that each need a sentence. [`RadioGroup::horizontal`] lays the options out
/// in a row (cards share the width).
///
/// ```ignore
/// ui.add(RadioGroup::new(&mut mode, &["Every new MR", "Only those I add"])
///     .details(&["Tracked as soon as it is opened.", "By number, link or the palette."])
///     .cards()
///     .name("How merge requests come in"));
/// ```
pub struct RadioGroup<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    details: &'a [&'a str],
    name: Option<&'a str>,
    cards: bool,
    horizontal: bool,
    id_salt: Option<egui::IdSalt>,
}

impl<'a> RadioGroup<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, details: &[], name: None, cards: false, horizontal: false, id_salt: None }
    }

    /// A muted line under each option, by index (missing ones: none).
    pub fn details(mut self, details: &'a [&'a str]) -> Self {
        self.details = details;
        self
    }

    /// The group's accessible name (the question it answers). Without one, the options joined.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// Each option in an outlined card.
    pub fn cards(mut self) -> Self {
        self.cards = true;
        self
    }

    /// The options side by side instead of one under the other.
    pub fn horizontal(mut self) -> Self {
        self.horizontal = true;
        self
    }

    /// Tells two groups apart in one `Ui` scope.
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }
}

impl Widget for RadioGroup<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let count = self.options.len();
        let available = ui.available_width();
        let gap = if self.cards {
            8.0
        } else if self.horizontal {
            20.0
        } else {
            4.0
        };
        let pad = if self.cards { CARD_PAD } else { 0.0 };
        let column = if self.horizontal && self.cards && count > 0 { (available - gap * (count - 1) as f32) / count as f32 } else { available };
        let texts: Vec<MarkText> = self
            .options
            .iter()
            .enumerate()
            .map(|(i, label)| MarkText::layout(ui, &kit, Some(label), self.details.get(i).copied(), column - pad * 2.0))
            .collect();
        // Each option's size, cards stretched to their column.
        let sizes: Vec<egui::Vec2> = texts.iter().map(|t| if self.cards { vec2(column, t.size.y + pad * 2.0) } else { t.size }).collect();
        let tallest = sizes.iter().map(|s| s.y).fold(0.0, f32::max);
        let total = if self.horizontal {
            vec2(sizes.iter().map(|s| s.x).sum::<f32>() + gap * count.saturating_sub(1) as f32, tallest)
        } else {
            vec2(
                if self.cards { available } else { sizes.iter().map(|s| s.x).fold(0.0, f32::max) },
                sizes.iter().map(|s| s.y).sum::<f32>() + gap * count.saturating_sub(1) as f32,
            )
        };
        let (rect, mut group) = ui.allocate_exact_size(total, Sense::hover());
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => group.id,
        };
        let name = self.name.map_or_else(|| self.options.join(", "), str::to_owned);
        group.widget_info(|| WidgetInfo::labeled(Role::RadioGroup, ui.is_enabled(), &name));

        let current = *self.selected;
        let mut chosen = current;
        let mut changed = false;
        let mut moved = false;
        // The options in a child `Ui` whose accessibility parent is the group: a screen reader
        // hears a focused option as part of the named group, not as its sibling.
        let parent = group.id;
        // `new_child`, not `scope_builder`: the group's space is already allocated, and a scope would
        // move the cursor back to where its (empty) content ends.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).accessibility_parent(parent));
        {
            let ui = &mut child;
            let mut at = rect.min;
            for (index, (text, size)) in texts.into_iter().zip(sizes).enumerate() {
                let size = if self.horizontal && self.cards { vec2(size.x, tallest) } else { size };
                let option = Rect::from_min_size(at, size);
                if self.horizontal {
                    at.x += size.x + gap;
                } else {
                    at.y += size.y + gap;
                }
                let response = ui.interact(option, id.with(index), Sense::click());
                let is_selected = index == current;
                response.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), is_selected, self.options[index]));
                if let Some(detail) = self.details.get(index) {
                    ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(*detail));
                }
                if response.clicked() && !is_selected {
                    chosen = index;
                    changed = true;
                }
                if response.has_focus() && count > 1 && !moved {
                    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
                    ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
                    let (back, forward) = ui.input(|i| {
                        (
                            i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowUp),
                            i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowDown),
                        )
                    });
                    let target = if forward {
                        Some((index + 1) % count)
                    } else if back {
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
                if ui.is_rect_visible(option) {
                    let hovered = response.hovered();
                    let content = option.shrink(pad);
                    if self.cards {
                        let radius = CornerRadius::same(kit.radii.medium + 2);
                        if is_selected {
                            ui.painter().crisp_fill(option, radius, kit.selection);
                            ui.painter().rect_stroke(option.shrink(0.75), radius, Stroke::new(1.5, kit.accent), StrokeKind::Middle);
                        } else {
                            ui.painter().crisp_frame(option, radius, if hovered { kit.raised } else { kit.input }, kit.border);
                        }
                    }
                    let mark = text.mark_rect(content);
                    let ring = if is_selected {
                        kit.accent
                    } else if hovered {
                        kit.text_secondary
                    } else {
                        kit.text_muted
                    };
                    let center = mark.center();
                    ui.painter().circle_filled(center, BOX / 2.0, if hovered && !is_selected { kit.raised } else { kit.input });
                    ui.painter().circle_stroke(center, BOX / 2.0 - 0.75, Stroke::new(1.5, ring));
                    if is_selected {
                        ui.painter().circle_filled(center, BOX / 2.0 - 4.0, kit.accent);
                    }
                    let color = if ui.is_enabled() { kit.text } else { kit.text_muted };
                    text.paint(ui, &kit, content, color);
                    if self.cards {
                        focus_ring_at(ui, &kit, response.has_focus(), option, kit.radii.medium + 2);
                    } else {
                        focus_ring_at(ui, &kit, response.has_focus(), mark, (BOX / 2.0) as u8);
                    }
                }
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
