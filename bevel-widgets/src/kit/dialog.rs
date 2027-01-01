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
///
/// [`Dialog::show_sections`] draws the same from one closure, for a body and a footer that both
/// change the app's state, a footer with more than a hint at its left, or a dialog without one.
/// With [`Dialog::body_margin`] at zero the body reaches the dialog's edges: tabs down its left
/// side, a list, a table.
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    subtitle: Option<&'a str>,
    icon: Option<PaintIcon<'a>>,
    tone: Option<Tone>,
    width: f32,
    hint: Option<(&'a str, &'a str)>,
    close_name: &'a str,
    body_margin: Margin,
    heading_rule: bool,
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
        Self {
            id: Id::NULL.with(id),
            title,
            subtitle: None,
            icon: None,
            tone: None,
            width: 440.0,
            hint: None,
            close_name: "Close",
            body_margin: Margin { left: 18, right: 18, top: 4, bottom: 18 },
            heading_rule: false,
        }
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

    /// The room around the body, in place of the heading's own margins at the sides:
    /// [`Margin::ZERO`] for a body that reaches the dialog's edges.
    pub fn body_margin(mut self, margin: impl Into<Margin>) -> Self {
        self.body_margin = margin.into();
        self
    }

    /// A rule under the heading, as over the footer: for a body that scrolls or that reaches the
    /// edges.
    pub fn heading_rule(mut self) -> Self {
        self.heading_rule = true;
        self
    }

    /// Draws it, `body` between the heading and the footer; `footer` adds its buttons from right
    /// to left.
    pub fn show<R, F>(self, ctx: &Context, body: impl FnOnce(&mut Ui) -> R, footer: impl FnOnce(&mut Ui) -> F) -> DialogResponse<R, F> {
        let shown = self.show_sections(ctx, |dialog| (dialog.body(body), dialog.footer(footer)));
        let (body, footer) = shown.body;
        DialogResponse { body, footer, close: shown.close }
    }

    /// Draws it from one closure, which adds the body then the footer: the two can borrow the same
    /// state in turn. What it returns is in [`DialogResponse::body`].
    ///
    /// ```ignore
    /// Dialog::new("settings", "Settings").width(720.0).body_margin(Margin::ZERO).heading_rule().show_sections(ctx, |dialog| {
    ///     dialog.body(|ui| settings.tabs(ui));
    ///     dialog.footer_row(|row| {
    ///         row.aside(|ui| ui.label(settings.saved_at()));
    ///         row.buttons(|ui| if ui.add(Button::primary("Done")).clicked() { settings.close() });
    ///     });
    /// });
    /// ```
    pub fn show_sections<R>(self, ctx: &Context, sections: impl FnOnce(&mut DialogSections<'_>) -> R) -> DialogResponse<R, ()> {
        let kit = Kit::get(ctx);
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

            if self.heading_rule {
                let (rule, _) = ui.allocate_exact_size(vec2(self.width, hairline_width(ui.ctx().pixels_per_point())), Sense::hover());
                ui.painter().hairline_h(rule.x_range(), rule.top(), kit.border_soft);
            }

            sections(&mut DialogSections { ui, kit, margin: self.body_margin, hint: self.hint })
        });
        // egui's modal is the dialog to screen readers: it takes the title as its name.
        let title = self.title;
        ctx.accesskit_node_builder(self.id, |node| node.set_label(title));
        let close = closed || modal.should_close();
        DialogResponse { body: modal.inner, footer: (), close }
    }
}

/// The parts of a [`Dialog`] under its heading, to add in order: the body, then the footer if it
/// has one. [`Dialog::show_sections`] hands it over.
pub struct DialogSections<'u> {
    ui: &'u mut Ui,
    kit: Kit,
    margin: Margin,
    hint: Option<(&'u str, &'u str)>,
}

impl DialogSections<'_> {
    /// The body, within [`Dialog::body_margin`].
    pub fn body<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> R {
        let body = Frame::new().inner_margin(self.margin).show(self.ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui)
        });
        body.inner
    }

    /// The footer: the dialog's hint at the left, the buttons `add` draws from right to left, the
    /// main one first.
    pub fn footer<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> R {
        self.footer_row(|row| row.buttons(add))
    }

    /// The footer with anything at its left: `add` draws [`DialogFooter::aside`], then
    /// [`DialogFooter::buttons`]. The dialog's hint, if it has one, comes first.
    pub fn footer_row<R>(&mut self, add: impl FnOnce(&mut DialogFooter<'_>) -> R) -> R {
        let (kit, hint) = (&self.kit, self.hint);
        // On the surface, its bottom corners following the dialog's.
        let radius = kit.radii.large;
        let frame = Frame::new()
            .fill(kit.surface)
            .corner_radius(CornerRadius { nw: 0, ne: 0, sw: radius, se: radius })
            .inner_margin(Margin::symmetric(18, 12));
        let footer = frame.show(self.ui, |ui| {
            ui.set_width(ui.available_width());
            let top = ui.max_rect().top() - 12.0;
            ui.painter().hairline_h(ui.max_rect().x_range().expand(18.0), top, kit.border_soft);
            ui.horizontal(|ui| {
                // The buttons' height from the start: what comes before them is centred on them.
                ui.set_min_height(kit.control_height + 2.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                if let Some((key, text)) = hint {
                    ui.add(Keycap::new(key));
                    ui.label(RichText::new(text).font(kit.font(-1.0)).color(kit.text_muted));
                }
                add(&mut DialogFooter { ui })
            })
            .inner
        });
        footer.inner
    }
}

/// The line of a [`Dialog`]'s footer: something at its left, the buttons at its right.
pub struct DialogFooter<'u> {
    ui: &'u mut Ui,
}

impl DialogFooter<'_> {
    /// At the left, from left to right: a note, a link, a check box, a "Back" button. Add it
    /// before the buttons, which take the room it leaves.
    pub fn aside<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> R {
        add(self.ui)
    }

    /// At the right, from right to left: the main button first.
    pub fn buttons<R>(&mut self, add: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui.with_layout(Layout::right_to_left(Align::Center), add).inner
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
                                    // As tall as its text, not as a control: with or without an
                                    // action or a detail, the line sits as close under the title.
                                    ui.spacing_mut().interact_size.y = 0.0;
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

#[cfg(test)]
mod dialog_tests {
    use super::super::Button;
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(640.0, 480.0)).build_ui_state(ui, state);
        h.ctx.global_style_mut(|s| s.animation_time = 0.0);
        h.run();
        h
    }

    #[test]
    fn a_body_and_a_footer_change_the_same_state_from_one_closure() {
        let mut h = harness(Vec::<&'static str>::new(), |ui, log| {
            let shown = Dialog::new("settings", "Settings").show_sections(ui.ctx(), |dialog| {
                dialog.body(|ui| {
                    if ui.add(Button::new("Reset")).clicked() {
                        log.push("reset");
                    }
                });
                dialog.footer_row(|row| {
                    row.aside(|ui| {
                        if ui.add(Link::new("Export")).clicked() {
                            log.push("export");
                        }
                    });
                    row.buttons(|ui| {
                        if ui.add(Button::primary("Done")).clicked() {
                            log.push("done");
                        }
                    });
                });
                log.len()
            });
            assert_eq!(shown.body, log.len());
            if shown.close {
                log.push("close");
            }
        });
        for name in ["Reset", "Export", "Done", "Close"] {
            h.get_by_label(name).click();
            h.run();
        }
        assert_eq!(*h.state(), vec!["reset", "export", "done", "close"]);
        let (aside, main) = (h.get_by_label("Export").rect(), h.get_by_label("Done").rect());
        assert!(aside.right() < main.left() && (aside.center().y - main.center().y).abs() < 1.0, "{aside:?} {main:?}");
    }

    #[test]
    fn a_body_without_margin_reaches_the_dialogs_edges() {
        let h = harness([Rect::NOTHING; 2], |ui, rects| {
            for (i, bleed) in [false, true].into_iter().enumerate() {
                let mut dialog = Dialog::new(("d", i), "Settings").width(400.0);
                if bleed {
                    dialog = dialog.body_margin(Margin::ZERO).heading_rule();
                }
                rects[i] = dialog.show_sections(ui.ctx(), |dialog| dialog.body(|ui| ui.allocate_space(vec2(ui.available_width(), 60.0)).1)).body;
            }
        });
        let [inset, bleed] = *h.state();
        assert_eq!((inset.width(), bleed.width()), (364.0, 400.0));
    }

    #[test]
    fn a_dialog_keeps_its_hint_before_an_aside() {
        let h = harness((), |ui, _| {
            Dialog::new("d", "Settings").hint("Esc", "to cancel").show_sections(ui.ctx(), |dialog| {
                dialog.footer_row(|row| {
                    row.aside(|ui| ui.label("Saved"));
                    row.buttons(|ui| ui.add(Button::primary("Done")))
                });
            });
        });
        let (hint, note, button) = (h.get_by_label("to cancel").rect(), h.get_by_label("Saved").rect(), h.get_by_label("Done").rect());
        assert!(hint.right() < note.left());
        assert!((hint.center().y - button.center().y).abs() < 1.0, "the hint is level with the buttons: {hint:?} {button:?}");
    }
}
