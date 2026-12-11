//! A drop-down list you can type into: one choice among many, found by its name.

use std::hash::{Hash as _, Hasher as _};
use std::ops::Range;
use std::sync::Arc;

use bevel_i18n::{Folded, Folder};
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Id, Key, Margin, Modifiers, Popup, PopupAnchor, PopupCloseBehavior, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use super::menu::popup_frame;
use super::paint::Crisp as _;
use super::{Kit, focus_ring, glyph};

/// A [`super::Select`] you can type into, for long lists (countries, people, time zones). Closed,
/// it is a select: the chosen option and a chevron, the up and down arrows step through the
/// options. A click, Enter, Space or a typed letter opens it: the field becomes a search box,
/// and typing keeps the options whose name holds what is typed, accents and case aside (folded
/// for [`Combobox::locale`]), those starting with it first, the matched letters in the accent.
/// The arrows move through what remains, Enter or a click picks, Escape or a click outside
/// closes it and keeps the choice.
///
/// Out of range, `selected` shows the [`Combobox::placeholder`] until a choice. Screen readers
/// hear a combo box named by [`Combobox::name`], holding the chosen option, and the list box of
/// the options left.
///
/// ```ignore
/// Combobox::new(&mut country, &names).name("Country").placeholder("Pick a country").width(220.0).show(ui);
/// ```
pub struct Combobox<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    name: &'a str,
    placeholder: &'a str,
    search_hint: &'a str,
    no_match: &'a str,
    count: &'a str,
    locale: &'a str,
    width: Option<f32>,
    max_height: f32,
    error: bool,
    id_salt: Option<egui::IdSalt>,
}

/// What lives between frames: open or not, the search, the option under the keyboard, and the
/// options folded once.
#[derive(Clone, Default)]
struct State {
    open: bool,
    query: String,
    /// An index into the options left.
    highlight: usize,
    /// Moved by the keyboard this frame: scroll it into view.
    moved: bool,
    /// Closed by a pick or Escape: the field takes the focus back on the next frame.
    refocus: bool,
    folded: Option<(u64, Arc<Vec<Folded>>)>,
}

impl<'a> Combobox<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            selected,
            options,
            name: "",
            placeholder: "",
            search_hint: "Type to search",
            no_match: "No match for “{query}”",
            count: "{n} of {total}",
            locale: "",
            width: None,
            max_height: 280.0,
            error: false,
            id_salt: None,
        }
    }

    /// The accessible name: what is chosen ("Country"). A [`super::FormField`] around it names
    /// it by its label instead.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// Shown, muted, while nothing is chosen (`selected` out of range).
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// The open field's hint while nothing is typed and nothing chosen ("Type to search").
    pub fn search_hint(mut self, hint: &'a str) -> Self {
        self.search_hint = hint;
        self
    }

    /// Said when no option is left, `{query}` standing for what was typed
    /// ("No match for “{query}”").
    pub fn no_match(mut self, text: &'a str) -> Self {
        self.no_match = text;
        self
    }

    /// How many options are left, at the field's end: `{n}` of `{total}` ("{n} of {total}").
    pub fn count(mut self, text: &'a str) -> Self {
        self.count = text;
        self
    }

    /// The language the options are written in (`tr`, `pt-br`), for folding: in Turkish `I`
    /// matches `ı`, not `i`.
    pub fn locale(mut self, locale: &'a str) -> Self {
        self.locale = locale;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The open list's height at most, before it scrolls (280 points).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// Outlines the field in the danger tone: the choice is wrong or missing (the app says why).
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    /// Draws the field and, while open, its list. The response is the field's, changed when a
    /// pick (or an arrow, closed) changes `selected`.
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.auto_id_with("bevel-kit-combobox"),
        };
        let (rect, _) = ui.allocate_exact_size(vec2(width, kit.control_height + 2.0), Sense::hover());
        let mut state: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        let folder = Folder::new(self.locale);
        let folded = folded_options(&mut state, self.options, &folder);
        let mut chosen = *self.selected;
        let count = self.options.len();
        let current = self.options.get(*self.selected).copied();

        let response = if state.open {
            self.show_open(ui, &kit, rect, id, &mut state, &folder, &folded, &mut chosen)
        } else {
            self.show_closed(ui, &kit, rect, id, &mut state, &mut chosen)
        };
        let name = self.name;
        let open = state.open;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), name);
            info.current_text_value = current.map(str::to_owned);
            info
        });
        ui.ctx().accesskit_node_builder(id, |node| node.set_expanded(open));
        ui.data_mut(|d| d.insert_temp(id, state));
        let mut response = response;
        if chosen != *self.selected && chosen < count {
            *self.selected = chosen;
            response.mark_changed();
        }
        response
    }

    fn show_closed(&self, ui: &mut Ui, kit: &Kit, rect: Rect, id: Id, state: &mut State, chosen: &mut usize) -> Response {
        let response = ui.interact(rect, id, Sense::click());
        if std::mem::take(&mut state.refocus) {
            response.request_focus();
        }
        let count = self.options.len();
        let mut open = response.clicked();
        if response.has_focus() {
            let filter = egui::EventFilter { vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
            let (up, down, enter, typed) = ui.input(|i| {
                let typed: String = i
                    .events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Text(t) if !t.trim().is_empty() => Some(t.as_str()),
                        _ => None,
                    })
                    .collect();
                (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter) || i.key_pressed(Key::Space), typed)
            });
            if count > 0 && down {
                *chosen = if *chosen >= count { 0 } else { (*chosen + 1).min(count - 1) };
            } else if count > 0 && up {
                *chosen = if *chosen >= count { count - 1 } else { chosen.saturating_sub(1) };
            }
            if enter {
                open = true;
            } else if !typed.is_empty() {
                open = true;
                state.query = typed;
            }
        }
        if open {
            state.open = true;
            // The chosen option under the keyboard, until something is typed.
            state.highlight = if state.query.is_empty() && *chosen < count { *chosen } else { 0 };
            state.moved = true;
            ui.memory_mut(|m| m.request_focus(id.with("query")));
            ui.ctx().request_repaint();
        }

        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(kit.radii.medium);
            let fill = if response.hovered() { kit.raised } else { kit.input };
            ui.painter().crisp_fill(rect, radius, fill);
            let (text, color) = match self.options.get(*chosen) {
                Some(option) => (*option, if ui.is_enabled() { kit.text } else { kit.text_muted }),
                None => (self.placeholder, kit.text_muted),
            };
            let chevron = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(12.0));
            let text_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top()), pos2(chevron.left() - 6.0, rect.bottom()));
            let galley = ui.painter().layout(text.to_owned(), kit.font(0.0), color, f32::INFINITY);
            ui.painter().with_clip_rect(text_rect).galley(pos2(text_rect.left(), rect.center().y - galley.size().y / 2.0), galley, color);
            glyph::chevron(ui.painter(), chevron, true, kit.text_secondary);
            let border = if self.error {
                kit.tones.danger.fg
            } else if response.has_focus() {
                kit.accent
            } else {
                kit.border
            };
            ui.painter().crisp_frame(rect, radius, Color32::TRANSPARENT, border);
            focus_ring(ui, kit, &response, kit.radii.medium);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }

    #[allow(clippy::too_many_arguments)]
    fn show_open(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        rect: Rect,
        id: Id,
        state: &mut State,
        folder: &Folder,
        folded: &[Folded],
        chosen: &mut usize,
    ) -> Response {
        let edit_id = id.with("query");
        let popup_id = id.with("list");
        // The keys the list answers, taken before the text edit sees them.
        let (down, up, enter, escape) = ui.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let left = filter(folded, &state.query, folder);

        let radius = CornerRadius::same(kit.radii.medium);
        ui.painter().crisp_fill(rect, radius, kit.input);
        let icon = Rect::from_center_size(pos2(rect.left() + 17.0, rect.center().y), Vec2::splat(14.0));
        glyph::search(ui.painter(), icon, kit.text_muted);
        let count_text = self.count.replace("{n}", &left.len().to_string()).replace("{total}", &self.options.len().to_string());
        let count_galley = ui.painter().layout_no_wrap(count_text, kit.font(-1.5), kit.text_muted);
        let count_left = rect.right() - 10.0 - count_galley.size().x;
        ui.painter().galley(pos2(count_left, rect.center().y - count_galley.size().y / 2.0), count_galley, kit.text_muted);
        let inner = Rect::from_min_max(pos2(icon.right() + 8.0, rect.top()), pos2(count_left - 8.0, rect.bottom()));
        let hint = self.options.get(*chosen).copied().unwrap_or(self.search_hint);
        let edit = TextEdit::singleline(&mut state.query)
            .id(edit_id)
            .frame(egui::Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(RichText::new(hint).color(kit.text_muted))
            .text_color(kit.text)
            .font(kit.font(0.0))
            .align(Align2::LEFT_CENTER);
        let edit = ui.put(inner, edit);
        let search = self.search_hint;
        edit.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, search));
        ui.painter().crisp_frame(rect, radius, Color32::TRANSPARENT, if self.error { kit.tones.danger.fg } else { kit.accent });

        let left = if edit.changed() {
            state.highlight = 0;
            state.moved = true;
            filter(folded, &state.query, folder)
        } else {
            left
        };
        if !left.is_empty() {
            if down {
                state.highlight = (state.highlight + 1).min(left.len() - 1);
                state.moved = true;
            } else if up {
                state.highlight = state.highlight.saturating_sub(1);
                state.moved = true;
            }
        }
        state.highlight = state.highlight.min(left.len().saturating_sub(1));
        let mut picked = None;
        if enter {
            picked = left.get(state.highlight).map(|(index, _)| *index);
        }

        let moved = std::mem::take(&mut state.moved);
        let highlight = state.highlight;
        let shown = *chosen;
        let no_match = self.no_match.replace("{query}", state.query.trim());
        let popup = Popup::new(popup_id, ui.ctx().clone(), PopupAnchor::from(rect), ui.layer_id())
            .open(true)
            .width(rect.width())
            .gap(4.0)
            .frame(popup_frame(kit, Margin::same(4)))
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .show(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.set_min_width(ui.available_width());
                if left.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(RichText::new(&no_match).color(kit.text_muted).font(kit.font(-0.5)));
                    });
                    ui.add_space(4.0);
                    return;
                }
                egui::ScrollArea::vertical().max_height(self.max_height).show(ui, |ui| {
                    for (row_index, (index, matched)) in left.iter().enumerate() {
                        let option = self.options[*index];
                        let (row, row_response) = ui.allocate_exact_size(vec2(ui.available_width(), kit.control_height), Sense::click());
                        let is_chosen = *index == shown;
                        row_response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, is_chosen, option));
                        let radius = CornerRadius::same(kit.radii.small + 1);
                        if is_chosen {
                            ui.painter().crisp_fill(row, radius, kit.selection);
                        } else if row_index == highlight || row_response.hovered() {
                            ui.painter().crisp_fill(row, radius, kit.input);
                        }
                        if row_index == highlight {
                            ui.painter().rect_stroke(row.shrink(0.75), radius, Stroke::new(1.5, kit.accent), StrokeKind::Inside);
                            if moved {
                                row_response.scroll_to_me(None);
                            }
                        }
                        let color = if is_chosen || row_index == highlight { kit.text } else { kit.text_secondary };
                        let galley = ui.painter().layout_job(highlighted(option, matched.clone(), kit, color));
                        let text_rect = Rect::from_min_max(pos2(row.left() + 10.0, row.top()), pos2(row.right() - 26.0, row.bottom()));
                        ui.painter().with_clip_rect(text_rect).galley(pos2(text_rect.left(), row.center().y - galley.size().y / 2.0), galley, color);
                        if is_chosen {
                            glyph::tick(
                                ui.painter(),
                                Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), Vec2::splat(12.0)),
                                kit.accent,
                            );
                        }
                        if row_response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            picked = Some(*index);
                        }
                    }
                });
            });
        if popup.is_some() {
            ui.ctx().accesskit_node_builder(popup_id, |node| node.set_role(Role::ListBox));
        }
        let popup_rect = popup.map(|p| p.response.rect);

        // A click outside the field and the list closes it, the choice kept.
        let outside = ui.input(|i| {
            i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|pos| !rect.contains(pos) && !popup_rect.is_some_and(|r| r.contains(pos)))
        });
        // Tab moved the focus on.
        let tabbed = edit.lost_focus() && !enter && !escape && !ui.input(|i| i.pointer.any_down());
        if let Some(index) = picked {
            *chosen = index;
        }
        if picked.is_some() || escape || outside || tabbed {
            state.open = false;
            state.query.clear();
            state.highlight = 0;
            state.refocus = picked.is_some() || escape;
            ui.ctx().request_repaint();
        }
        ui.interact(rect, id, Sense::hover())
    }
}

/// The options folded, kept while they stay the same.
fn folded_options(state: &mut State, options: &[&str], folder: &Folder) -> Arc<Vec<Folded>> {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    options.hash(&mut hasher);
    format!("{folder:?}").hash(&mut hasher);
    let key = hasher.finish();
    match &state.folded {
        Some((k, folded)) if *k == key => folded.clone(),
        _ => {
            let folded = Arc::new(options.iter().map(|o| folder.fold(o)).collect::<Vec<_>>());
            state.folded = Some((key, folded.clone()));
            folded
        }
    }
}

/// The options whose folded name holds `query` folded: (index, matched range of the name),
/// those starting with it first, each group in the options' order. All of them, unmatched,
/// for an empty query.
pub(crate) fn filter(folded: &[Folded], query: &str, folder: &Folder) -> Vec<(usize, Option<Range<usize>>)> {
    let query = query.trim();
    if query.is_empty() {
        return (0..folded.len()).map(|i| (i, None)).collect();
    }
    let needle = folder.fold(query);
    let (mut starting, mut inside) = (Vec::new(), Vec::new());
    for (index, option) in folded.iter().enumerate() {
        if let Some(range) = option.find(&needle) {
            if range.start == 0 { starting.push((index, Some(range))) } else { inside.push((index, Some(range))) }
        }
    }
    starting.extend(inside);
    starting
}

/// An option's name with its matched letters in the accent.
fn highlighted(option: &str, matched: Option<Range<usize>>, kit: &Kit, color: Color32) -> LayoutJob {
    let plain = TextFormat { font_id: kit.font(0.0), color, ..Default::default() };
    let mut job = LayoutJob::default();
    match matched.filter(|r| option.get(r.clone()).is_some()) {
        Some(range) => {
            job.append(&option[..range.start], 0.0, plain.clone());
            job.append(&option[range.clone()], 0.0, TextFormat { color: kit.accent, ..plain.clone() });
            job.append(&option[range.end..], 0.0, plain);
        }
        None => job.append(option, 0.0, plain),
    }
    job
}
