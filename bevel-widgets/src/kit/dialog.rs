//! A modal dialog, and a toast.

use egui::accesskit::Live;
use egui::{
    Align, Color32, Context, CornerRadius, CursorIcon, Frame, Id, Layout, Margin, Modal, Painter, Rect, Response, RichText, Role, Sense, Stroke, Ui,
    Vec2, WidgetInfo, vec2,
};

use std::panic::AssertUnwindSafe;

use super::menu::popup_frame;
use super::paint::{Crisp as _, hairline_width};
use super::{Keycap, Kit, Link, Status, Tone, focus_ring, glyph};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// A window over the page that waits for an answer: a heading (a sign on a tile, the title, a
/// muted subtitle, a close button), the body, and a footer holding a hint at the left ("Esc to
/// cancel") and the buttons at the right. The page behind is dimmed and takes no input.
///
/// The app owns whether it is open: it calls [`Dialog::show`] each frame while it is, and closes
/// it when [`DialogResponse::close`] says so (the close button, Escape, a click on the dimmed
/// page) or when a footer button does. The footer lays its buttons from right to left: add the
/// main one first. Screen readers hear a dialog named by its title.
///
/// ```ignore
/// let shown = Dialog::new("log-time", "Log time").subtitle("#4271").hint("Esc", "to cancel").show(
///     ctx,
///     |ui| { /* fields */ },
///     |ui| (ui.add(Button::primary("Log time")).clicked(), ui.add(Button::new("Cancel")).clicked()),
/// );
/// ```
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    subtitle: Option<&'a str>,
    icon: Option<PaintIcon<'a>>,
    tone: Option<Tone>,
    width: f32,
    hint: Option<(&'a str, &'a str)>,
    close_name: &'a str,
}

/// What a [`Dialog`] did this frame.
pub struct DialogResponse<R, F> {
    /// What the body returned.
    pub body: R,
    /// What the footer returned.
    pub footer: F,
    /// The close button, Escape or a click outside asked to close it.
    pub close: bool,
}

impl<'a> Dialog<'a> {
    /// `id` tells it apart from other dialogs; `title` heads it and names it.
    pub fn new(id: impl egui::AsIdSalt, title: &'a str) -> Self {
        Self { id: Id::NULL.with(id), title, subtitle: None, icon: None, tone: None, width: 440.0, hint: None, close_name: "Close" }
    }

    /// A muted line under the title: what it is about.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// A sign on a tile before the title, painted in an 18-point square in the tile's tone.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// The tile's tone (the info tone otherwise): danger for a dialog that deletes.
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// Its width, 440 points otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// A key and what it does, at the footer's left: ("Esc", "to cancel").
    pub fn hint(mut self, key: &'a str, text: &'a str) -> Self {
        self.hint = Some((key, text));
        self
    }

    /// The close button's accessible name, "Close" otherwise.
    pub fn close_name(mut self, name: &'a str) -> Self {
        self.close_name = name;
        self
    }

    pub fn show<R, F>(self, ctx: &Context, body: impl FnOnce(&mut Ui) -> R, footer: impl FnOnce(&mut Ui) -> F) -> DialogResponse<R, F> {
        let kit = Kit::get(ctx);
        let radius = kit.radii.large;
        let frame = popup_frame(&kit, Margin::ZERO).stroke(Stroke::new(hairline_width(ctx.pixels_per_point()), kit.border));
        let mut closed = false;
        let modal = Modal::new(self.id).frame(frame).show(ctx, |ui| {
            let kit = Kit::for_ui(ui);
            ui.set_width(self.width);
            ui.spacing_mut().item_spacing.y = 0.0;
            let title = self.title;

            // The heading.
            Frame::new().inner_margin(Margin { left: 18, right: 14, top: 18, bottom: 14 }).show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if let Some(AssertUnwindSafe(paint)) = self.icon {
                        let tone = self.tone.unwrap_or(kit.tones.info);
                        let (tile, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                        ui.painter().crisp_frame(tile, CornerRadius::same(kit.radii.large.saturating_sub(2)), tone.bg, kit.border);
                        paint(ui.painter(), Rect::from_center_size(tile.center(), Vec2::splat(18.0)), tone.fg);
                    }
                    let close_width = 24.0;
                    let text_width = (ui.available_width() - close_width - 12.0).max(0.0);
                    ui.allocate_ui_with_layout(vec2(text_width, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(RichText::new(title).font(kit.strong_font(4.0)).color(kit.text)).wrap());
                        if let Some(subtitle) = self.subtitle {
                            ui.add(egui::Label::new(RichText::new(subtitle).font(kit.font(-1.0)).color(kit.text_secondary)).wrap());
                        }
                    });
                    // The text took what it needed: the close button goes to the right edge.
                    ui.add_space((ui.available_width() - close_width).max(0.0));
                    let (rect, response) = ui.allocate_exact_size(Vec2::splat(close_width), Sense::click());
                    let name = self.close_name;
                    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
                    if response.hovered() {
                        ui.painter().crisp_fill(rect, CornerRadius::same(kit.radii.medium), kit.border_soft);
                    }
                    glyph::close(ui.painter(), rect.shrink(5.0), if response.hovered() { kit.text } else { kit.text_muted });
                    focus_ring(ui, &kit, &response, kit.radii.medium);
                    if response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        closed = true;
                    }
                });
            });

            // The body.
            let body = Frame::new().inner_margin(Margin { left: 18, right: 18, top: 4, bottom: 18 }).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                body(ui)
            });

            // The footer, on the surface, its bottom corners following the dialog's.
            let footer_frame = Frame::new()
                .fill(kit.surface)
                .corner_radius(CornerRadius { nw: 0, ne: 0, sw: radius, se: radius })
                .inner_margin(Margin::symmetric(18, 12));
            let footer = footer_frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                let top = ui.max_rect().top() - 12.0;
                ui.painter().hairline_h(ui.max_rect().x_range().expand(18.0), top, kit.border_soft);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if let Some((key, text)) = self.hint {
                        ui.add(Keycap::new(key));
                        ui.label(RichText::new(text).font(kit.font(-1.0)).color(kit.text_muted));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), footer).inner
                })
                .inner
            });
            (body.inner, footer.inner)
        });
        // egui's modal is the dialog to screen readers: it takes the title as its name.
        let title = self.title;
        ctx.accesskit_node_builder(self.id, |node| node.set_label(title));
        let close = closed || modal.should_close();
        let (body, footer) = modal.inner;
        DialogResponse { body, footer, close }
    }
}

/// A short note that something happened ("Pipeline passed on !200"), on the kit's popup surface:
/// a sign in its tone, the title, a muted detail with an optional action link after it, and a
/// dismiss button. Screen readers hear it as it shows, politely.
///
/// The action link follows the detail on its line, or takes the next one when the two do not fit;
/// [`Toast::truncate_detail`] keeps both on one line and cuts the detail instead.
///
/// The app keeps the stack, places it (an `egui::Area` at a corner) and decides how long it stays;
/// the kit draws one.
///
/// ```ignore
/// let toast = Toast::new("Pipeline passed on !200").status(Status::Success).detail("feat(api): GraphQL").action("Open").show(ui);
/// if toast.action { open(); } else if toast.dismissed { forget(); }
/// ```
pub struct Toast<'a> {
    title: &'a str,
    detail: Option<&'a str>,
    status: Status,
    tone: Option<Tone>,
    action: Option<&'a str>,
    dismiss_name: &'a str,
    width: f32,
    truncate_detail: bool,
}

/// What a [`Toast`] did this frame.
pub struct ToastResponse {
    pub response: Response,
    /// Its action link was clicked.
    pub action: bool,
    /// Its dismiss button was clicked.
    pub dismissed: bool,
}

impl<'a> Toast<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title, detail: None, status: Status::Info, tone: None, action: None, dismiss_name: "Dismiss", width: 340.0, truncate_detail: false }
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Keeps the detail on one line, ending in "…" when it is too long (a title from elsewhere):
    /// every toast of a stack takes the same height, its action always beside the detail.
    pub fn truncate_detail(mut self) -> Self {
        self.truncate_detail = true;
        self
    }

    /// Its meaning, which picks the sign and the tone (info otherwise).
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// Any tone instead of the status's.
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// A link after the detail ("Open", "Undo").
    pub fn action(mut self, text: &'a str) -> Self {
        self.action = Some(text);
        self
    }

    /// The dismiss button's accessible name, "Dismiss" otherwise.
    pub fn dismiss_name(mut self, name: &'a str) -> Self {
        self.dismiss_name = name;
        self
    }

    /// Its width, 340 points otherwise.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ToastResponse {
        let kit = Kit::for_ui(ui);
        let tone = self.tone.unwrap_or_else(|| kit.tone(self.status));
        let mut action = false;
        let mut dismissed = false;
        let inner = popup_frame(&kit, Margin { left: 14, right: 10, top: 12, bottom: 12 })
            .stroke(Stroke::new(hairline_width(ui.ctx().pixels_per_point()), kit.border))
            .show(ui, |ui| {
                ui.set_width(self.width - 24.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (sign, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    ui.painter().circle_filled(sign.center(), 10.0, tone.bg);
                    glyph::status(ui.painter(), sign.shrink(4.0), self.status, tone.fg);
                    let text_width = (ui.available_width() - 20.0 - 10.0).max(0.0);
                    ui.allocate_ui_with_layout(vec2(text_width, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(RichText::new(self.title).font(kit.medium_font(0.0)).color(kit.text)).wrap());
                        let detail = self.detail.map(|detail| RichText::new(detail).font(kit.font(-1.0)).color(kit.text_secondary));
                        match (detail, self.action) {
                            (None, None) => {}
                            (Some(detail), None) => {
                                let label = egui::Label::new(detail);
                                ui.add(if self.truncate_detail { label.truncate() } else { label.wrap() });
                            }
                            (None, Some(text)) => action = ui.add(Link::new(text).small()).clicked(),
                            (Some(detail), Some(text)) => {
                                let gap = 4.0;
                                let width = |text: &str, delta: f32| {
                                    ui.painter().layout_no_wrap(text.to_owned(), kit.font(delta), Color32::PLACEHOLDER).size().x
                                };
                                let link = gap + width("·", -1.0) + gap + width(text, -1.5);
                                let room = (ui.available_width() - link).max(0.0);
                                let fits = self.detail.is_none_or(|detail| width(detail, -1.0) <= room);
                                if fits || self.truncate_detail {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = gap;
                                        ui.scope(|ui| {
                                            ui.set_max_width(room);
                                            ui.add(egui::Label::new(detail).truncate());
                                        });
                                        ui.label(RichText::new("·").font(kit.font(-1.0)).color(kit.text_muted));
                                        action = ui.add(Link::new(text).small()).clicked();
                                    });
                                } else {
                                    // No room beside the detail: the link on its own line, with no
                                    // dot left hanging between them.
                                    ui.add(egui::Label::new(detail).wrap());
                                    action = ui.add(Link::new(text).small()).clicked();
                                }
                            }
                        }
                    });
                    ui.add_space((ui.available_width() - 20.0).max(0.0));
                    let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                    let name = self.dismiss_name;
                    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
                    if response.hovered() {
                        ui.painter().crisp_fill(rect, CornerRadius::same(kit.radii.small), kit.border_soft);
                    }
                    glyph::close(ui.painter(), rect.shrink(4.0), if response.hovered() { kit.text } else { kit.text_muted });
                    focus_ring(ui, &kit, &response, kit.radii.small);
                    dismissed = response.on_hover_cursor(CursorIcon::PointingHand).clicked();
                });
            });
        let title = self.title;
        ui.ctx().accesskit_node_builder(inner.response.id, |node| {
            node.set_role(Role::Status);
            node.set_label(title);
            node.set_live(Live::Polite);
        });
        ToastResponse { response: inner.response, action, dismissed }
    }
}
