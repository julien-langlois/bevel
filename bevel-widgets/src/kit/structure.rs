//! What organizes a page: cards, section headers, dividers, key/value rows and keycaps.

use egui::{CornerRadius, Frame, InnerResponse, Margin, Response, RichText, Role, Sense, Stroke, Ui, Widget, WidgetInfo, pos2, vec2};

use super::paint::{Crisp as _, hairline_width};
use super::{Kit, Tone};

/// A card on the content area: a surface, a soft outline, a large radius, and optionally a
/// title. With a [`Card::tone`] it is tinted and outlined in that tone (the item that needs
/// attention).
pub struct Card<'a> {
    title: Option<&'a str>,
    tone: Option<Tone>,
    margin: Margin,
}

impl<'a> Card<'a> {
    pub fn new() -> Self {
        Self { title: None, tone: None, margin: Margin::same(16) }
    }

    /// A strong title above the body.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    pub fn inner_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.margin = margin.into();
        self
    }

    /// The card's frame, to show it with egui's own `Frame` API. Its outline is one point
    /// wide: [`Card::frame_for`] makes it one device pixel, as [`Card::show`] draws it.
    pub fn frame(&self, kit: &Kit) -> Frame {
        self.frame_with(kit, 1.0)
    }

    /// The card's frame as [`Card::show`] draws it in `ui`: the installed kit, and an outline
    /// one crisp device pixel wide at the current scale.
    pub fn frame_for(&self, ui: &Ui) -> Frame {
        self.frame_with(&Kit::for_ui(ui), hairline_width(ui.ctx().pixels_per_point()))
    }

    fn frame_with(&self, kit: &Kit, stroke: f32) -> Frame {
        let (fill, border) = match self.tone {
            Some(tone) => (tone.bg, tone.fg.gamma_multiply(0.7)),
            None => (kit.surface, kit.border_soft),
        };
        Frame::new().fill(fill).stroke(Stroke::new(stroke, border)).corner_radius(CornerRadius::same(kit.radii.large)).inner_margin(self.margin)
    }

    /// Draws the card across the available width, `body` inside it.
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let kit = Kit::for_ui(ui);
        let title = self.title;
        self.frame_for(ui).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical(|ui| {
                if let Some(title) = title {
                    ui.label(RichText::new(title).font(kit.strong_font(0.0)).color(kit.text));
                    ui.add_space(8.0);
                }
                body(ui)
            })
            .inner
        })
    }
}

impl Default for Card<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// A section's heading in small spaced capitals ("DELIVERY FLOW"), with an optional muted hint
/// at the right ("Count now · median time in stage"). The text is drawn as written: pass it in
/// capitals for the capital look (case is the language's business, not the widget's).
pub struct SectionHeader<'a> {
    title: &'a str,
    hint: Option<&'a str>,
}

impl<'a> SectionHeader<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title, hint: None }
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }
}

impl Widget for SectionHeader<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let mut job = egui::text::LayoutJob::simple_singleline(self.title.to_owned(), kit.strong_font(-2.0), kit.text_secondary);
        if let Some(section) = job.sections.first_mut() {
            section.format.extra_letter_spacing = 0.6;
        }
        let title = ui.painter().layout_job(job);
        let hint = self.hint.map(|h| ui.painter().layout_no_wrap(h.to_owned(), kit.font(-1.5), kit.text_muted));
        let height = title.size().y.max(hint.as_ref().map_or(0.0, |h| h.size().y)) + 4.0;
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().galley(pos2(rect.left(), rect.center().y - title.size().y / 2.0), title, kit.text_secondary);
            if let Some(hint) = hint {
                ui.painter().galley(pos2(rect.right() - hint.size().x, rect.center().y - hint.size().y / 2.0), hint, kit.text_muted);
            }
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Heading, true, self.title));
        response
    }
}

/// A one-device-pixel rule across the available width (or height, [`Divider::vertical`]), in
/// the soft border color, with some room on each side.
pub struct Divider {
    vertical: bool,
    spacing: f32,
    strong: bool,
}

impl Divider {
    pub fn new() -> Self {
        Self { vertical: false, spacing: 8.0, strong: false }
    }

    pub fn vertical() -> Self {
        Self { vertical: true, ..Self::new() }
    }

    /// Room on each side of the rule, in points.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// The border color instead of the soft one: between regions rather than inside one.
    pub fn strong(mut self) -> Self {
        self.strong = true;
        self
    }
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Divider {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let color = if self.strong { kit.border } else { kit.border_soft };
        let room = self.spacing * 2.0 + 1.0;
        if self.vertical {
            let (rect, response) = ui.allocate_exact_size(vec2(room, ui.available_height().max(ui.spacing().interact_size.y)), Sense::hover());
            ui.painter().hairline_v(rect.center().x, rect.y_range(), color);
            response
        } else {
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), room), Sense::hover());
            ui.painter().hairline_h(rect.x_range(), rect.center().y, color);
            response
        }
    }
}

/// Caption / value rows, the captions in a column of their own ("Author   Jane Doe"); a long
/// value wraps within its column.
///
/// ```ignore
/// KeyValues::new().show(ui, |rows| {
///     rows.row("Author", |ui| { ui.label("Jane Doe"); });
///     rows.text("Branch", "feat/kit");
/// });
/// ```
pub struct KeyValues {
    caption_width: f32,
}

impl KeyValues {
    pub fn new() -> Self {
        Self { caption_width: 96.0 }
    }

    pub fn caption_width(mut self, width: f32) -> Self {
        self.caption_width = width;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, rows: impl FnOnce(&mut KeyValueRows<'_>) -> R) -> R {
        let kit = Kit::for_ui(ui);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            rows(&mut KeyValueRows { ui, kit, caption_width: self.caption_width })
        })
        .inner
    }
}

impl Default for KeyValues {
    fn default() -> Self {
        Self::new()
    }
}

/// The rows of one [`KeyValues`].
pub struct KeyValueRows<'a> {
    ui: &'a mut Ui,
    kit: Kit,
    caption_width: f32,
}

impl KeyValueRows<'_> {
    /// A row whose value `value` draws.
    pub fn row(&mut self, caption: &str, value: impl FnOnce(&mut Ui)) {
        let (kit, width) = (&self.kit, self.caption_width);
        self.ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(vec2(width, 18.0), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.set_width(width);
                ui.label(RichText::new(caption).font(kit.font(0.0)).color(kit.text_muted));
            });
            let rest = ui.available_width();
            ui.allocate_ui_with_layout(vec2(rest, 0.0), egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true), |ui| {
                ui.set_max_width(rest);
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                value(ui);
            });
        });
    }

    /// A row whose value is plain text.
    pub fn text(&mut self, caption: &str, value: &str) {
        let color = self.kit.text;
        self.row(caption, |ui| {
            ui.label(RichText::new(value).color(color));
        });
    }
}

/// A key as printed on a keyboard ("Ctrl", "K", "?"): in shortcut hints and help sheets.
pub struct Keycap<'a> {
    key: &'a str,
}

impl<'a> Keycap<'a> {
    pub fn new(key: &'a str) -> Self {
        Self { key }
    }
}

impl Keycap<'_> {
    /// The key's text laid out, and the cap's size around it.
    pub(crate) fn layout(ui: &Ui, kit: &Kit, key: &str) -> (std::sync::Arc<egui::Galley>, egui::Vec2) {
        let galley = ui.painter().layout_no_wrap(key.to_owned(), kit.medium_font(-2.0), kit.text_secondary);
        let height = galley.size().y + 4.0;
        let size = vec2((galley.size().x + 10.0).max(height + 2.0), height + 1.0);
        (galley, size)
    }

    /// Paints the cap in `rect`, as [`Keycap::layout`] sized it.
    pub(crate) fn paint(ui: &Ui, kit: &Kit, rect: egui::Rect, galley: std::sync::Arc<egui::Galley>) {
        let radius = CornerRadius::same(kit.radii.small);
        // The key's lower edge: a second, darker outline one pixel below.
        let body = egui::Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 1.0));
        ui.painter().crisp_frame(rect, radius, kit.border, kit.border);
        ui.painter().crisp_frame(body, radius, kit.raised, kit.border);
        ui.painter().galley(body.center() - galley.size() / 2.0, galley, kit.text_secondary);
    }
}

impl Widget for Keycap<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let (galley, size) = Keycap::layout(ui, &kit, self.key);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        if ui.is_rect_visible(rect) {
            Keycap::paint(ui, &kit, rect, galley);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, self.key));
        response
    }
}

/// A key combination as keycaps joined by "+" ("Ctrl + K"), with an optional description after
/// it.
pub struct Shortcut<'a> {
    keys: &'a [&'a str],
    description: Option<&'a str>,
}

impl<'a> Shortcut<'a> {
    pub fn new(keys: &'a [&'a str]) -> Self {
        Self { keys, description: None }
    }

    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
}

impl Widget for Shortcut<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let response = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (index, key) in self.keys.iter().enumerate() {
                    if index > 0 {
                        ui.label(RichText::new("+").font(kit.font(-2.0)).color(kit.text_muted));
                    }
                    ui.add(Keycap::new(key));
                }
                if let Some(description) = self.description {
                    ui.add_space(6.0);
                    ui.label(RichText::new(description).font(kit.font(-1.0)).color(kit.text_secondary));
                }
            })
            .response;
        let name = match self.description {
            Some(d) => format!("{}: {d}", self.keys.join("+")),
            None => self.keys.join("+"),
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
        response
    }
}
