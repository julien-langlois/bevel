//! Messages in the page: a callout (banner) and an empty state.

use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Painter, Rect, Response, RichText, Role, Sense, Stroke, Ui, Vec2, WidgetInfo,
    vec2,
};

use std::panic::AssertUnwindSafe;

use super::paint::hairline_width;
use super::{Button, Kit, Status, Tone, Variant, focus_ring, glyph};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing): the widget
/// keeps the auto traits of its other fields.
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// A message across the page, in the tone of its [`Status`], led by its sign: "Since last
/// session: 1 merged · 1 closed". Calm by design: it sits in the flow, never over it.
///
/// ```ignore
/// if Callout::new("Since last session: 1 merged").status(Status::Info).dismissible().show(ui).dismissed {
///     hide_banner = true;
/// }
/// ```
pub struct Callout<'a> {
    text: &'a str,
    title: Option<&'a str>,
    status: Status,
    tone: Option<Tone>,
    icon: Option<PaintIcon<'a>>,
    dismissible: Option<&'a str>,
}

/// What happened to a [`Callout`] this frame.
pub struct CalloutResponse {
    pub response: Response,
    /// Its dismiss button was pressed.
    pub dismissed: bool,
}

impl<'a> Callout<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, title: None, status: Status::Info, tone: None, icon: None, dismissible: None }
    }

    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// Any tone instead of the status's one (an app hue: a freeze in blue, a quiet notice in
    /// grey). The status still names the default sign.
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// The app's own sign instead of the status's, painted in a 16-point square in the tone's
    /// foreground (a snowflake for a freeze, a key for a token).
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// A strong first line above the text.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// A dismiss button at the right; its accessible name is "Dismiss" (see
    /// [`Callout::dismissible_named`] for another language).
    pub fn dismissible(self) -> Self {
        self.dismissible_named("Dismiss")
    }

    /// A dismiss button whose accessible name (and the app's tooltip) is `name`.
    pub fn dismissible_named(mut self, name: &'a str) -> Self {
        self.dismissible = Some(name);
        self
    }

    pub fn show(self, ui: &mut Ui) -> CalloutResponse {
        self.show_with(ui, |_| {})
    }

    /// Draws the callout with `body` under its text: more lines, a link, the actions that
    /// resolve it. An empty text leaves the room to `body` (after the title, if any).
    pub fn show_with(self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) -> CalloutResponse {
        self.draw(ui, body, None::<fn(&mut Ui)>)
    }

    /// Draws the callout with `trailing` at its right, before the dismiss button: the action
    /// that resolves it ("Retry", "Open the last run"), on the callout's line rather than
    /// under it. The text takes the room left. `trailing` lays its widgets out right to left:
    /// the first one added is the rightmost.
    pub fn show_trailing(self, ui: &mut Ui, trailing: impl FnOnce(&mut Ui)) -> CalloutResponse {
        self.draw(ui, |_| {}, Some(trailing))
    }

    fn draw(self, ui: &mut Ui, body: impl FnOnce(&mut Ui), trailing: Option<impl FnOnce(&mut Ui)>) -> CalloutResponse {
        let kit = Kit::for_ui(ui);
        let tone = self.tone.unwrap_or_else(|| kit.tone(self.status));
        let mut dismissed = false;
        let response = Frame::new()
            .fill(tone.bg)
            .stroke(Stroke::new(hairline_width(ui.ctx().pixels_per_point()), tone.fg.gamma_multiply(0.35)))
            .corner_radius(CornerRadius::same(kit.radii.large))
            .inner_margin(Margin::symmetric(14, 11))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (icon, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    let icon = icon.translate(vec2(0.0, 1.0));
                    match self.icon {
                        Some(AssertUnwindSafe(paint)) => paint(ui.painter(), icon, tone.fg),
                        None => glyph::status(ui.painter(), icon, self.status, tone.fg),
                    }
                    // Right to left: the dismiss button, the trailing content, then the
                    // text in the room left (laid out left to right again).
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if let Some(name) = self.dismissible {
                            let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                            response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
                            if response.hovered() {
                                ui.painter().rect_filled(rect, CornerRadius::same(kit.radii.small), tone.fg.gamma_multiply(0.15));
                            }
                            glyph::close(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(12.0)), kit.text_secondary);
                            focus_ring(ui, &kit, &response, kit.radii.small);
                            dismissed = response.on_hover_cursor(CursorIcon::PointingHand).clicked();
                        }
                        if let Some(trailing) = trailing {
                            trailing(ui);
                        }
                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                            ui.set_width(ui.available_width().max(40.0));
                            ui.spacing_mut().item_spacing.y = 3.0;
                            if let Some(title) = self.title {
                                ui.label(RichText::new(title).font(kit.strong_font(0.0)).color(kit.text));
                            }
                            if !self.text.is_empty() {
                                ui.label(RichText::new(self.text).color(kit.text));
                            }
                            body(ui);
                        });
                    });
                });
            })
            .response;
        // The text is its own label inside: the region only says it is an alert.
        response.widget_info(|| WidgetInfo::new(Role::Alert));
        CalloutResponse { response, dismissed }
    }
}

/// What a page shows when it has nothing to list: a sign, a title, a sentence, and optionally
/// the action that would fill it.
pub struct EmptyState<'a> {
    title: &'a str,
    text: Option<&'a str>,
    action: Option<&'a str>,
    status: Status,
    icon: Option<PaintIcon<'a>>,
}

impl<'a> EmptyState<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title, text: None, action: None, status: Status::Neutral, icon: None }
    }

    pub fn text(mut self, text: &'a str) -> Self {
        self.text = Some(text);
        self
    }

    /// A primary button under the text; [`EmptyState::show`] returns its response.
    pub fn action(mut self, action: &'a str) -> Self {
        self.action = Some(action);
        self
    }

    /// The sign's meaning: neutral (nothing yet), success (all done), …
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// The app's own sign instead of the status's (what the page lists: merge requests, a
    /// bell), painted in a 22-point square in the tone's foreground.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// Draws the empty state centred in the available width; returns the action's response.
    pub fn show(self, ui: &mut Ui) -> Option<Response> {
        let kit = Kit::for_ui(ui);
        let tone = kit.tone(self.status);
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 22.0, tone.bg);
            let sign = Rect::from_center_size(rect.center(), Vec2::splat(22.0));
            match self.icon {
                Some(AssertUnwindSafe(paint)) => paint(ui.painter(), sign, tone.fg),
                None => glyph::status(ui.painter(), sign, self.status, tone.fg),
            }
            ui.add_space(2.0);
            ui.label(RichText::new(self.title).font(kit.strong_font(1.0)).color(kit.text));
            if let Some(text) = self.text {
                ui.label(RichText::new(text).color(kit.text_secondary));
            }
            self.action.map(|action| {
                ui.add_space(4.0);
                ui.add(Button::new(action).variant(Variant::Primary))
            })
        })
        .inner
    }
}
