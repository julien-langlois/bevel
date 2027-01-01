//! Tooltips: a word on a button, or a small card that explains a figure.

use std::borrow::Cow;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{
    Align2, Color32, CornerRadius, FontId, Frame, Galley, Id, Label, Margin, Rect, Response, RichText, Role, Sense, Shadow, Stroke, TextWrapMode, Ui,
    Vec2, pos2, vec2,
};

use super::paint::{Crisp as _, hairline_width};
use super::{Avatar, Badge, Keycap, Kit, Tone};

/// Widest a tooltip grows before its text wraps, in points.
const MAX_WIDTH: f32 = 320.0;
/// Narrowest one with figures is: their values line up on its right edge.
const FIGURES_MIN_WIDTH: f32 = 220.0;
/// The height of a figure's row, and the room a rule over a total adds.
const FIGURE_HEIGHT: f32 = 20.0;
const RULE_HEIGHT: f32 = 7.0;

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type Content<'a> = AssertUnwindSafe<Box<dyn FnOnce(&mut Ui) + Send + Sync + 'a>>;

/// How a [`Figure`] is marked, as its chart draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Swatch {
    Square(Color32),
    Dot(Color32),
    Dash(Color32),
}

/// A figure of a [`Tooltip`]: its name at the left, its value lined up with the others' at the
/// right, with an optional muted note after it (what it stands on) and a mark in its chart's
/// color before its name.
///
/// ```ignore
/// Figure::new("Merged", "11").square(green).note("of 20")
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Figure<'a> {
    label: Cow<'a, str>,
    value: Cow<'a, str>,
    note: Option<Cow<'a, str>>,
    color: Option<Color32>,
    swatch: Option<Swatch>,
    strong: bool,
}

impl<'a> Figure<'a> {
    pub fn new(label: impl Into<Cow<'a, str>>, value: impl Into<Cow<'a, str>>) -> Self {
        Self { label: label.into(), value: value.into(), note: None, color: None, swatch: None, strong: false }
    }

    /// A square in `color` before its name: a bar or a band of the chart.
    pub fn square(mut self, color: Color32) -> Self {
        self.swatch = Some(Swatch::Square(color));
        self
    }

    /// A dot in `color` before its name: a point or a line of the chart.
    pub fn dot(mut self, color: Color32) -> Self {
        self.swatch = Some(Swatch::Dot(color));
        self
    }

    /// A dash in `color` before its name: a dashed line of the chart (a target, a median).
    pub fn dash(mut self, color: Color32) -> Self {
        self.swatch = Some(Swatch::Dash(color));
        self
    }

    /// The value in `color` instead of the text's: a good or a bad sign.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// A muted note after the value ("of 20"); an empty one is left out.
    pub fn note(mut self, note: impl Into<Cow<'a, str>>) -> Self {
        self.note = Some(note.into()).filter(|note| !note.is_empty());
        self
    }

    /// A total or a result: its name in the text's color, under a rule when others precede it.
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }
}

enum Part<'a> {
    Title(Cow<'a, str>),
    Subtitle(Cow<'a, str>),
    Text(Cow<'a, str>),
    Note(Cow<'a, str>),
    Item(Cow<'a, str>, Cow<'a, str>),
    Person(Cow<'a, str>, Cow<'a, str>),
    Dot(Color32, Cow<'a, str>),
    Mono(Cow<'a, str>),
    Figures(Vec<Figure<'a>>),
    Bar(Vec<(f32, Color32)>),
    Badges(Vec<(Cow<'a, str>, Tone)>),
    Content(Content<'a>),
}

/// What shows when the pointer rests on a control, or when the keyboard focus does: a few words
/// (`"Refresh".into()`), or a small card laid out from its parts, added in order.
///
/// - What it is about: [`Tooltip::title`] with a [`Tooltip::subtitle`], an [`Tooltip::item`] with
///   its number, a [`Tooltip::person`].
/// - What there is to know: [`Tooltip::text`], [`Tooltip::figure`]s in a table, their shares as a
///   [`Tooltip::bar`], [`Tooltip::badge`]s, a [`Tooltip::dot`] and its line, a path or a command
///   ([`Tooltip::mono`]), a caveat ([`Tooltip::note`]), or anything else ([`Tooltip::content`]).
/// - What can be done: the [`Tooltip::key`] that does it, and a [`Tooltip::hint`] on what a click
///   does.
///
/// It attaches to a response through [`TooltipExt::tooltip`], after egui's own delay, enabled or
/// not (a disabled button can say why). Tab onto a control shows it after the same delay, until
/// the control is used, the pointer moves, or Escape. Screen readers hear its words as the
/// control's description, or as its name when it has none, and its key as the control's shortcut.
///
/// ```ignore
/// use bevel_widgets::kit::TooltipExt as _;
///
/// ui.add(Button::new("Refresh")).tooltip(Tooltip::from("Read everything again").key("F5"));
/// chart.tooltip(
///     Tooltip::new()
///         .title("Week of 14 December")
///         .figure(Figure::new("Merged", "11").square(green).note("of 20"))
///         .figure(Figure::new("Closed", "2").square(grey))
///         .figure(Figure::new("Total", "13").strong())
///         .at_pointer(),
/// );
/// ```
#[derive(Default)]
#[must_use]
pub struct Tooltip<'a> {
    parts: Vec<Part<'a>>,
    key: Option<Cow<'a, str>>,
    hint: Option<Cow<'a, str>>,
    at_pointer: bool,
}

impl<'a> Tooltip<'a> {
    /// An empty one, to add parts to; empty, it does not show.
    pub fn new() -> Self {
        Self::default()
    }

    fn part(mut self, part: Part<'a>) -> Self {
        self.parts.push(part);
        self
    }

    /// A strong line: what it is about.
    pub fn title(self, text: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Title(text.into()))
    }

    /// A muted line close under the title: a period, a scope, a unit.
    pub fn subtitle(self, text: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Subtitle(text.into()))
    }

    /// A line of explanation, wrapped; an empty one is left out.
    pub fn text(self, text: impl Into<Cow<'a, str>>) -> Self {
        let text = text.into();
        if text.is_empty() { self } else { self.part(Part::Text(text)) }
    }

    /// A caveat in small muted text: too few to tell, how it is counted. An empty one is left out.
    pub fn note(self, text: impl Into<Cow<'a, str>>) -> Self {
        let text = text.into();
        if text.is_empty() { self } else { self.part(Part::Note(text)) }
    }

    /// An item by its number, on a small ground, and its title whole ("!482", "feat(api): …").
    pub fn item(self, id: impl Into<Cow<'a, str>>, title: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Item(id.into(), title.into()))
    }

    /// Someone: their [`Avatar`], their name, and a muted line under it (a login, a role), or
    /// none when empty.
    pub fn person(self, name: impl Into<Cow<'a, str>>, detail: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Person(name.into(), detail.into()))
    }

    /// A line led by a dot in `color`: a state and what it means.
    pub fn dot(self, color: Color32, text: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Dot(color, text.into()))
    }

    /// Code-like text on a small ground: a path, a branch, an address, a command.
    pub fn mono(self, text: impl Into<Cow<'a, str>>) -> Self {
        self.part(Part::Mono(text.into()))
    }

    /// A figure; those added one after another share a table, their values lined up.
    pub fn figure(mut self, figure: Figure<'a>) -> Self {
        if let Some(Part::Figures(rows)) = self.parts.last_mut() {
            rows.push(figure);
            return self;
        }
        self.part(Part::Figures(vec![figure]))
    }

    /// Shares side by side as one bar, each in its color; they need not add up to one, and those
    /// that are zero, negative or not a number are left out.
    pub fn bar(self, shares: impl IntoIterator<Item = (f32, Color32)>) -> Self {
        let shares: Vec<_> = shares.into_iter().filter(|(share, _)| share.is_finite() && *share > 0.0).collect();
        if shares.is_empty() { self } else { self.part(Part::Bar(shares)) }
    }

    /// A [`Badge`]; those added one after another share a row.
    pub fn badge(mut self, text: impl Into<Cow<'a, str>>, tone: impl Into<Tone>) -> Self {
        let badge = (text.into(), tone.into());
        if let Some(Part::Badges(row)) = self.parts.last_mut() {
            row.push(badge);
            return self;
        }
        self.part(Part::Badges(vec![badge]))
    }

    /// Anything else, drawn by the app within the tooltip's width. Screen readers do not hear it:
    /// say it in the control's own name or description.
    pub fn content(self, add: impl FnOnce(&mut Ui) + Send + Sync + 'a) -> Self {
        self.part(Part::Content(AssertUnwindSafe(Box::new(add))))
    }

    /// The key that does the same, as a keycap at the end of the first line.
    pub fn key(mut self, key: impl Into<Cow<'a, str>>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// What a click does, muted under a rule at the bottom.
    pub fn hint(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.hint = Some(text.into());
        self
    }

    /// Beside the pointer, at once and as it moves, rather than under the control after a delay:
    /// for a chart read by sweeping across it.
    pub fn at_pointer(mut self) -> Self {
        self.at_pointer = true;
        self
    }

    /// What it says, its parts one after another: what screen readers hear, and what an app's
    /// tests can read. What [`Tooltip::content`] draws is not in it.
    pub fn plain_text(&self) -> String {
        let mut out: Vec<String> = Vec::new();
        for part in &self.parts {
            match part {
                Part::Title(text) | Part::Subtitle(text) | Part::Text(text) | Part::Note(text) | Part::Dot(_, text) | Part::Mono(text) => {
                    out.push(text.to_string());
                }
                Part::Item(a, b) | Part::Person(a, b) => out.push(format!("{a} {b}").trim().to_owned()),
                Part::Figures(rows) => out.extend(rows.iter().map(|row| match &row.note {
                    Some(note) => format!("{}: {} ({note})", row.label, row.value),
                    None => format!("{}: {}", row.label, row.value),
                })),
                Part::Badges(row) => out.extend(row.iter().map(|(text, _)| text.to_string())),
                Part::Bar(_) | Part::Content(_) => {}
            }
        }
        out.extend(self.hint.iter().map(|hint| hint.to_string()));
        out.join(", ")
    }

    /// Attaches it to `response`, as [`TooltipExt::tooltip`] does.
    pub fn show(self, response: Response) -> Response {
        if self.parts.is_empty() && self.key.is_none() && self.hint.is_none() {
            return response;
        }
        self.describe(&response);
        let open =
            if self.at_pointer { response.hovered() } else { egui::Tooltip::should_show_tooltip(&response, true) || focused_long_enough(&response) };
        if open {
            let kit = Kit::get(&response.ctx);
            let mut tooltip = egui::Tooltip::for_widget(&response).gap(6.0);
            if self.at_pointer {
                tooltip = tooltip.at_pointer().gap(12.0);
            }
            tooltip.popup = tooltip.popup.frame(frame(&kit, response.ctx.pixels_per_point()));
            tooltip.show(move |ui| self.ui(ui));
        }
        response
    }

    /// The control's description for screen readers, or its name when it has none, as egui does
    /// with its own text tooltips.
    fn describe(&self, response: &Response) {
        // Only a control that reports itself: an area that is only hovered has nothing to name.
        if !response.ctx.has_accesskit_node(response.id) {
            return;
        }
        response.ctx.accesskit_node_builder(response.id, |node| {
            if let Some(key) = &self.key
                && node.keyboard_shortcut().is_none()
            {
                node.set_keyboard_shortcut(key.as_ref());
            }
            let nameless = node.role() != Role::Label && node.labelled_by().is_empty() && node.label().is_none_or(str::is_empty);
            if node.description().is_some() && !nameless {
                return;
            }
            let text = self.plain_text();
            if text.is_empty() {
                return;
            }
            if nameless {
                node.set_label(text.as_str());
            }
            if node.description().is_none() {
                node.set_description(text);
            }
        });
    }

    /// The width of one with figures or a bar: its table's, within bounds, for its text to wrap to
    /// and its values to line up on. None for words alone, which take what they need.
    fn table_width(&self, ui: &Ui, kit: &Kit) -> Option<f32> {
        let tables = self.parts.iter().filter_map(|part| match part {
            Part::Figures(rows) => Some(Table::layout(ui, kit, rows).width()),
            Part::Bar(_) => Some(0.0),
            _ => None,
        });
        tables.reduce(f32::max).map(|width| width.clamp(FIGURES_MIN_WIDTH, MAX_WIDTH))
    }

    fn ui(self, ui: &mut Ui) {
        let kit = Kit::for_ui(ui);
        let width = self.table_width(ui, &kit);
        if let Some(width) = width {
            ui.set_min_width(width);
        }
        ui.set_max_width(width.unwrap_or(MAX_WIDTH));
        ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
        let mut key = self.key;
        let empty = self.parts.is_empty();
        let control = ui.spacing().interact_size.y;
        for (index, part) in self.parts.into_iter().enumerate() {
            // A row of words is as tall as what it holds, where egui makes it as tall as a control;
            // the app's own content keeps the controls' height.
            ui.spacing_mut().interact_size.y = if matches!(part, Part::Content(_)) { control } else { 0.0 };
            let lead = index == 0;
            // The keycap ends a first line of words; under a table or a bar it takes its own.
            let beside = matches!(part, Part::Title(_) | Part::Text(_) | Part::Item(..) | Part::Person(..));
            match key.take_if(|_| lead && beside) {
                Some(key) => {
                    let size = Keycap::layout(ui, &kit, &key).1;
                    let cap = size.x + 12.0;
                    ui.spacing_mut().interact_size.y = size.y;
                    ui.horizontal(|ui| {
                        ui.scope(|ui| {
                            ui.set_max_width((ui.available_width() - cap).max(0.0));
                            part.ui(ui, &kit, lead);
                        });
                        ui.add_space(4.0);
                        ui.add(Keycap::new(&key));
                    });
                }
                None => part.ui(ui, &kit, lead),
            }
        }
        if let Some(key) = key {
            ui.add(Keycap::new(&key));
        }
        if let Some(hint) = self.hint {
            if !empty {
                let (rule, _) = ui.allocate_exact_size(vec2(ui.min_rect().width().max(120.0), 1.0), Sense::hover());
                ui.painter().hairline_h(rule.x_range(), rule.center().y, kit.border);
            }
            words(ui, &hint, kit.font(-2.0), kit.text_muted);
        }
    }
}

impl<'a> From<&'a str> for Tooltip<'a> {
    fn from(text: &'a str) -> Self {
        Self::new().text(text)
    }
}

impl<'a> From<&'a String> for Tooltip<'a> {
    fn from(text: &'a String) -> Self {
        Self::new().text(text.as_str())
    }
}

impl From<String> for Tooltip<'_> {
    fn from(text: String) -> Self {
        Self::new().text(text)
    }
}

/// Adds the kit's tooltips to egui's [`Response`].
pub trait TooltipExt {
    /// Shows `tooltip` when the pointer or the keyboard focus rests on the control: a few words
    /// (a `&str`, a `String`) or a [`Tooltip`] made of parts. An empty text shows nothing.
    fn tooltip<'a>(self, tooltip: impl Into<Tooltip<'a>>) -> Response;
}

impl TooltipExt for Response {
    fn tooltip<'a>(self, tooltip: impl Into<Tooltip<'a>>) -> Response {
        tooltip.into().show(self)
    }
}

/// The surface of a tooltip: the popups' own, tighter, its shadow lighter.
fn frame(kit: &Kit, pixels_per_point: f32) -> Frame {
    Frame::new()
        .fill(kit.raised)
        .stroke(Stroke::new(hairline_width(pixels_per_point), kit.border))
        .corner_radius(CornerRadius::same(kit.radii.medium.saturating_add(2)))
        .inner_margin(Margin::symmetric(12, 10))
        .shadow(Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(70) })
}

/// How long after a Tab or an arrow a control that gains the focus is said to get it from the
/// keyboard, in seconds: egui moves it in that frame or in the next one.
const FROM_KEYBOARD: f64 = 0.25;

/// Whether Tab or an arrow brought the focus to the control and left it there for a tooltip's
/// delay. The pointer moving or a click that uses the control ends it, as does Escape, which takes
/// the focus away. A focus given by the app (back to a menu's button) shows nothing.
fn focused_long_enough(response: &Response) -> bool {
    use egui::Key;
    let ctx = &response.ctx;
    let (now, moved, still) = ctx.input(|i| {
        let keys = [Key::Tab, Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight];
        (i.time, keys.into_iter().any(|key| i.key_pressed(key)), f64::from(i.pointer.time_since_last_movement()))
    });
    let last_move = Id::NULL.with("bevel-kit-tooltip-focus-moved");
    if moved {
        ctx.data_mut(|d| d.insert_temp(last_move, now));
    }
    if !response.has_focus() {
        return false;
    }
    let since = response.id.with("bevel-kit-tooltip-focused");
    if response.gained_focus() {
        let from_keyboard = ctx.data(|d| d.get_temp::<f64>(last_move)).is_some_and(|at| now - at <= FROM_KEYBOARD);
        ctx.data_mut(|d| {
            d.remove::<f64>(since);
            if from_keyboard {
                d.insert_temp(since, now);
            }
        });
    }
    let Some(at) = ctx.data(|d| d.get_temp::<f64>(since)) else { return false };
    if response.clicked() || now - at > still {
        ctx.data_mut(|d| d.remove::<f64>(since));
        return false;
    }
    let left = ctx.global_style().interaction.tooltip_delay - (now - at) as f32;
    if left > 0.0 {
        ctx.request_repaint_after_secs(left);
    }
    left <= 0.0
}

/// A line of wrapped text.
fn words(ui: &mut Ui, text: &str, font: FontId, color: Color32) {
    ui.add(Label::new(RichText::new(text).font(font).color(color)).wrap());
}

/// The height of one line in a font.
fn line_height(ui: &Ui, font: &FontId) -> f32 {
    ui.painter().layout_no_wrap(" ".to_owned(), font.clone(), Color32::PLACEHOLDER).size().y
}

impl Part<'_> {
    fn ui(self, ui: &mut Ui, kit: &Kit, lead: bool) {
        // Alone or first, a text is what there is to read; under a title it explains it.
        let quiet = if lead { kit.text } else { kit.text_secondary };
        match self {
            Part::Title(text) => words(ui, &text, kit.strong_font(-0.5), kit.text),
            Part::Subtitle(text) => {
                ui.add_space(-5.0);
                words(ui, &text, kit.font(-2.0), kit.text_muted);
            }
            Part::Text(text) => words(ui, &text, kit.font(-1.0), quiet),
            Part::Note(text) => words(ui, &text, kit.font(-2.0), kit.text_muted),
            Part::Item(id, title) => {
                ui.horizontal_top(|ui| {
                    // On the input's ground: the tooltip is itself raised.
                    let badge = ui.add(Badge::new(&id, Tone::new(kit.input, kit.text)).mono()).rect.height();
                    if !title.is_empty() {
                        // The title's first line is level with the badge, whatever it wraps to.
                        let font = kit.strong_font(-0.5);
                        let line = line_height(ui, &font);
                        ui.vertical(|ui| {
                            ui.add_space(((badge - line) / 2.0).max(0.0));
                            words(ui, &title, font, kit.text);
                        });
                    }
                });
            }
            Part::Person(name, detail) => {
                let lines = line_height(ui, &kit.strong_font(-0.5)) + 1.0 + line_height(ui, &kit.font(-2.0));
                ui.spacing_mut().interact_size.y = if detail.is_empty() { 26.0 } else { lines.max(26.0) };
                ui.horizontal(|ui| {
                    ui.add(Avatar::new(&name).diameter(26.0));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        words(ui, &name, kit.strong_font(-0.5), kit.text);
                        if !detail.is_empty() {
                            words(ui, &detail, kit.font(-2.0), kit.text_muted);
                        }
                    });
                });
            }
            Part::Dot(color, text) => {
                ui.horizontal_top(|ui| {
                    let line = line_height(ui, &kit.font(-1.0));
                    let (rect, _) = ui.allocate_exact_size(vec2(7.0, line), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, color);
                    words(ui, &text, kit.font(-1.0), quiet);
                });
            }
            Part::Mono(text) => {
                let ground = Frame::new().fill(kit.input).corner_radius(CornerRadius::same(kit.radii.small)).inner_margin(Margin::symmetric(7, 4));
                ground.show(ui, |ui| {
                    let text = RichText::new(text).font(FontId::monospace(kit.text_size - 2.0)).color(kit.text);
                    ui.add(Label::new(text).wrap_mode(TextWrapMode::Wrap));
                });
            }
            Part::Figures(rows) => Table::layout(ui, kit, &rows).ui(ui, kit, &rows),
            Part::Bar(shares) => bar(ui, kit, &shares),
            Part::Badges(row) => {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (text, tone) in row {
                        ui.add(Badge::new(&text, tone));
                    }
                });
            }
            Part::Content(AssertUnwindSafe(add)) => add(ui),
        }
    }
}

/// The figures of a table laid out: the widths of its columns (marks, names, values, notes).
struct Table {
    marks: f32,
    names: f32,
    values: f32,
    notes: f32,
}

impl Table {
    const GAP: f32 = 24.0;
    const NOTE_GAP: f32 = 6.0;

    fn name_font(kit: &Kit, row: &Figure<'_>) -> FontId {
        if row.strong { kit.strong_font(-1.0) } else { kit.font(-1.0) }
    }

    fn layout(ui: &Ui, kit: &Kit, rows: &[Figure<'_>]) -> Self {
        let width = |text: &str, font: FontId| ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER).size().x.ceil();
        let mut table = Self { marks: 0.0, names: 0.0, values: 0.0, notes: 0.0 };
        for row in rows {
            if row.swatch.is_some() {
                table.marks = 16.0;
            }
            table.names = table.names.max(width(&row.label, Self::name_font(kit, row)));
            table.values = table.values.max(width(&row.value, kit.strong_font(-1.0)));
            if let Some(note) = &row.note {
                table.notes = table.notes.max(width(note, kit.font(-2.0)) + Self::NOTE_GAP);
            }
        }
        table
    }

    fn width(&self) -> f32 {
        self.marks + self.names + Self::GAP + self.values + self.notes
    }

    fn ui(&self, ui: &mut Ui, kit: &Kit, rows: &[Figure<'_>]) {
        let ruled = |index: usize, row: &Figure<'_>| row.strong && index > 0;
        let height = rows.iter().enumerate().map(|(i, row)| FIGURE_HEIGHT + if ruled(i, row) { RULE_HEIGHT } else { 0.0 }).sum();
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let values = rect.right() - self.notes;
        let mut top = rect.top();
        for (index, row) in rows.iter().enumerate() {
            if ruled(index, row) {
                ui.painter().hairline_h(rect.x_range(), top + RULE_HEIGHT / 2.0, kit.border);
                top += RULE_HEIGHT;
            }
            let y = top + FIGURE_HEIGHT / 2.0;
            if let Some(swatch) = row.swatch {
                swatch.paint(ui, pos2(rect.left() + 4.0, y));
            }
            // A name too long for the tooltip ends in "…" before the values.
            let left = rect.left() + self.marks;
            let name = one_line(ui, &row.label, Self::name_font(kit, row), values - self.values - Self::GAP / 2.0 - left);
            let color = if row.strong { kit.text } else { kit.text_secondary };
            ui.painter().galley(pos2(left, y - name.size().y / 2.0), name, color);
            ui.painter().text(pos2(values, y), Align2::RIGHT_CENTER, &row.value, kit.strong_font(-1.0), row.color.unwrap_or(kit.text));
            if let Some(note) = &row.note {
                ui.painter().text(pos2(values + Self::NOTE_GAP, y), Align2::LEFT_CENTER, note, kit.font(-2.0), kit.text_muted);
            }
            top += FIGURE_HEIGHT;
        }
    }
}

impl Swatch {
    fn paint(self, ui: &Ui, center: egui::Pos2) {
        match self {
            Swatch::Square(color) => ui.painter().crisp_fill(Rect::from_center_size(center, Vec2::splat(8.0)), CornerRadius::same(2), color),
            Swatch::Dot(color) => {
                ui.painter().circle_filled(center, 4.0, color);
            }
            Swatch::Dash(color) => {
                for x in [-4.0, 1.0] {
                    ui.painter().crisp_fill(Rect::from_min_size(center + vec2(x, -1.0), vec2(3.0, 2.0)), 0, color);
                }
            }
        }
    }
}

fn one_line(ui: &Ui, text: &str, font: FontId, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, Color32::PLACEHOLDER));
    job.wrap = TextWrapping { max_width: width.max(0.0), max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
    ui.painter().layout_job(job)
}

/// Shares side by side across the tooltip, a hair of its ground between them.
fn bar(ui: &mut Ui, kit: &Kit, shares: &[(f32, Color32)]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    // In f64, as the stacked bar: finite f32 shares near f32::MAX still sum without overflowing.
    let total: f64 = shares.iter().map(|&(share, _)| f64::from(share)).sum();
    let gap = 2.0;
    let room = (rect.width() - gap * shares.len().saturating_sub(1) as f32).max(0.0);
    let end = kit.radii.small.min(3);
    let mut x = rect.left();
    for (index, (share, color)) in shares.iter().enumerate() {
        let last = index + 1 == shares.len();
        let right = if last { rect.right() } else { x + room * (f64::from(*share) / total) as f32 };
        let (left_end, right_end) = (if index == 0 { end } else { 0 }, if last { end } else { 0 });
        let radius = CornerRadius { nw: left_end, sw: left_end, ne: right_end, se: right_end };
        ui.painter().crisp_fill(Rect::from_min_max(pos2(x, rect.top()), pos2(right, rect.bottom())), radius, *color);
        x = right + gap;
    }
}

#[cfg(test)]
mod tests {
    use super::super::Button;
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton};
    use egui_kittest::{
        Harness,
        kittest::{NodeT as _, Queryable as _},
    };

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(640.0, 440.0)).build_ui_state(ui, state);
        h.ctx.all_styles_mut(|s| {
            s.animation_time = 0.0;
            s.interaction.tooltip_delay = 0.0;
            s.interaction.show_tooltips_only_when_still = false;
        });
        h.run();
        h
    }

    fn two_buttons() -> Harness<'static, usize> {
        harness(0usize, |ui, clicks| {
            *clicks += usize::from(ui.add(Button::new("Refresh")).tooltip(Tooltip::from("Read everything again").key("F5")).clicked());
            ui.add_enabled(false, Button::new("Merge")).tooltip("Two threads are open".to_owned());
        })
    }

    #[test]
    fn it_shows_under_the_pointer_enabled_or_not_and_leaves_with_it() {
        let mut h = two_buttons();
        assert!(h.query_by_label("Read everything again").is_none());
        h.get_by_label("Refresh").hover();
        h.run();
        assert!(h.query_by_label("Read everything again").is_some() && h.query_by_label("F5").is_some());
        h.get_by_label("Merge").hover();
        h.run();
        h.run();
        assert!(h.query_by_label("Two threads are open").is_some(), "a disabled button says why");
        h.event(Event::PointerMoved(pos2(600.0, 400.0)));
        h.run();
        h.run();
        assert!(h.query_by_label("Two threads are open").is_none());
    }

    #[test]
    fn tab_shows_it_and_escape_or_a_press_takes_it_away() {
        for key in [Key::Escape, Key::Enter] {
            let mut h = two_buttons();
            h.key_press(Key::Tab);
            h.run();
            h.run();
            assert!(h.get_by_label("Refresh").is_focused());
            assert!(h.query_by_label("Read everything again").is_some(), "on the keyboard focus");
            h.key_press(key);
            h.run();
            h.run();
            assert!(h.query_by_label("Read everything again").is_none(), "{key:?}");
        }
    }

    #[test]
    fn a_focus_the_app_gives_shows_nothing() {
        let mut h = two_buttons();
        h.get_by_label("Refresh").focus();
        h.run();
        h.run();
        assert!(h.get_by_label("Refresh").is_focused() && h.query_by_label("Read everything again").is_none());
    }

    #[test]
    fn screen_readers_hear_it_as_a_description_or_as_the_missing_name() {
        let h = harness((), |ui, _| {
            ui.add(Button::new("Refresh")).tooltip(Tooltip::from("Read everything again").key("F5"));
            ui.add(Button::new("")).tooltip("Settings");
        });
        let node = h.get_by_label("Refresh");
        assert_eq!(node.accesskit_node().description().as_deref(), Some("Read everything again"));
        assert_eq!(node.accesskit_node().data().keyboard_shortcut(), Some("F5"));
        assert!(h.query_by_label("Settings").is_some(), "a button without a name takes its tooltip's");
    }

    #[test]
    fn its_rows_are_as_tall_as_their_words_however_tall_the_apps_controls_are() {
        let heights = |control: f32| {
            let mut h = harness(Vec::new(), move |ui, heights: &mut Vec<f32>| {
                ui.spacing_mut().interact_size.y = control;
                let tone = Kit::for_ui(ui).tones.success;
                let tooltips = [
                    Tooltip::from("Read everything again").key("F5"),
                    Tooltip::new().item("!482", "Expose shipments").text("Open"),
                    Tooltip::new().person("Ada Lovelace", "@ada").text("Author"),
                    Tooltip::new().person("Ada Lovelace", "").text("Author"),
                    Tooltip::new().badge("APPROVED", tone).text("By two people"),
                    Tooltip::new().dot(Color32::RED, "Its last pipeline failed").text("Twice"),
                ];
                *heights = tooltips.into_iter().map(|t| ui.scope(|ui| t.ui(ui)).response.rect.height()).collect();
            });
            h.run();
            h.state().clone()
        };
        assert_eq!(heights(18.0), heights(40.0));
    }

    #[test]
    fn figures_added_in_a_row_share_a_table_and_empty_parts_are_left_out() {
        let tooltip = Tooltip::new()
            .title("Week of 14 December")
            .figure(Figure::new("Draft", "1").square(Color32::RED).note(""))
            .figure(Figure::new("Merged", "11").note("of 20"))
            .text("")
            .note("")
            .bar([(0.0, Color32::RED), (f32::NAN, Color32::BLUE), (1.0, Color32::GREEN)])
            .bar([(0.0, Color32::RED)])
            .figure(Figure::new("Still open", "8").strong())
            .hint("Click to list them");
        let tables: Vec<usize> = tooltip.parts.iter().filter_map(|p| if let Part::Figures(rows) = p { Some(rows.len()) } else { None }).collect();
        assert_eq!(tables, vec![2, 1], "the bar between them starts another");
        assert_eq!(tooltip.parts.iter().filter(|p| matches!(p, Part::Bar(shares) if shares.len() == 1)).count(), 1);
        assert_eq!(tooltip.plain_text(), "Week of 14 December, Draft: 1, Merged: 11 (of 20), Still open: 8, Click to list them");
    }

    #[test]
    fn a_bar_keeps_its_proportions_however_large_its_shares_are() {
        let ctx = egui::Context::default();
        let widths = |a: f32, b: f32| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let kit = Kit::for_ui(ui);
                ui.set_width(202.0);
                bar(ui, &kit, &[(a, Color32::RED), (b, Color32::BLUE)]);
            });
            output.textures_delta.clear();
            let width = |color| {
                let painted = output.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.fill == color => Some(r.rect.width()),
                    _ => None,
                });
                painted.unwrap()
            };
            (width(Color32::RED), width(Color32::BLUE))
        };
        assert_eq!(widths(1.0, 1.0), (100.0, 100.0));
        assert_eq!(widths(f32::MAX, f32::MAX), (100.0, 100.0));
        assert_eq!(widths(f32::MAX, f32::MAX / 3.0), widths(3.0, 1.0));
    }

    #[test]
    fn a_chart_shows_every_part_beside_the_pointer_at_once() {
        let mut h = harness(Rect::NOTHING, |ui, rect| {
            let response = ui.allocate_response(vec2(400.0, 100.0), Sense::hover());
            *rect = response.rect;
            let (green, grey) = (Color32::GREEN, Color32::GRAY);
            response.tooltip(
                Tooltip::new()
                    .item("!482", "feat(api): expose the shipments of a partner over GraphQL, with their whole history")
                    .subtitle("Week 51")
                    .person("Ada Lovelace", "@ada")
                    .dot(green, "Approved")
                    .mono("feat/shipments-over-graphql")
                    .figure(Figure::new("A figure whose name is far too long to fit in the room a tooltip has", "11").dot(green))
                    .figure(Figure::new("Median", "2 d").dash(grey).color(green))
                    .figure(Figure::new("Total", "13").strong())
                    .bar([(3.0, green), (1.0, grey)])
                    .badge("MERGED", Tone::new(grey, green))
                    .badge("backend", Tone::new(grey, green))
                    .content(|ui| drop(ui.label("Drawn by the app")))
                    .note("Too few to tell")
                    .key("Enter")
                    .hint("Click to list them")
                    .at_pointer(),
            );
        });
        let at = h.state().center();
        h.event(Event::PointerMoved(at));
        h.run();
        for label in ["!482", "Week 51", "Ada Lovelace", "@ada", "Approved", "MERGED", "backend", "Drawn by the app", "Too few to tell", "Enter"] {
            assert!(h.query_all_by_label(label).count() > 0, "{label}");
        }
        let hint = h.get_by_label("Click to list them").rect();
        assert!(hint.left() >= at.x && hint.width() <= MAX_WIDTH, "{hint:?} from {at:?}");
        // Nothing sticks out of the width it wraps to.
        assert!(h.get_by_label("Too few to tell").rect().right() <= at.x + 24.0 + 12.0 + MAX_WIDTH);
    }

    #[test]
    fn an_empty_text_shows_nothing_and_a_click_hides_it() {
        let mut h = harness((), |ui, _| {
            assert!(!ui.add(Button::new("Plain")).tooltip("").is_tooltip_open());
        });
        h.get_by_label("Plain").hover();
        h.run();
        let mut h = two_buttons();
        h.get_by_label("Refresh").hover();
        h.run();
        let pos = h.get_by_label("Refresh").rect().center();
        for pressed in [true, false] {
            h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        }
        h.run();
        assert_eq!(*h.state(), 1);
        assert!(h.query_by_label("Read everything again").is_none());
    }

    #[test]
    fn it_keeps_its_auto_traits() {
        fn shared<T: Send + Sync>() {}
        shared::<Tooltip<'static>>();
        shared::<Figure<'static>>();
    }
}
