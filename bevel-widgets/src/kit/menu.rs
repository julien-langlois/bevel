//! What opens over the page from a button: a menu of actions, or a popover holding anything.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FocusDirection, Frame, Id, Key, Margin, Painter, Popup, PopupCloseBehavior, Rect, Response, Role,
    Sense, Shadow, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Keycap, Kit};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// The surface every popup of the kit is drawn on: raised, outlined, rounded, with a shadow.
pub(crate) fn popup_frame(kit: &Kit, margin: Margin) -> Frame {
    Frame::new()
        .fill(kit.raised)
        .stroke(Stroke::new(1.0, kit.border))
        .corner_radius(CornerRadius::same(kit.radii.large))
        .inner_margin(margin)
        .shadow(Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(90) })
}

/// Anything over the page, opened by a click on `anchor` and closed by a click outside or
/// Escape: a date picker, a preview, a short form. Drawn on the kit's popup surface under the
/// anchor, its left edge on the anchor's; [`Popover::align`] places it elsewhere, and egui moves
/// it to where it fits when the window is too small there.
///
/// ```ignore
/// let button = ui.add(Button::new("Due date"));
/// Popover::new(&button).show(|ui| { /* a calendar */ });
/// // From a button at the right of a tool bar, its content to the edges:
/// Popover::new(&bell).align(egui::RectAlign::BOTTOM_END).margin(0).width(360.0).show(|ui| { /* a list */ });
/// ```
pub struct Popover<'a> {
    anchor: &'a Response,
    width: Option<f32>,
    id: Option<Id>,
    margin: Margin,
    align: egui::RectAlign,
    gap: f32,
    open: Option<&'a mut bool>,
}

impl<'a> Popover<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self { anchor, width: None, id: None, margin: Margin::same(12), align: egui::RectAlign::BOTTOM_START, gap: 4.0, open: None }
    }

    /// Its width (its content's otherwise).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The id it is opened and closed by ([`Popup::open_id`], [`Popup::close_id`]); the
    /// anchor's otherwise.
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// The room around its content, 12 points otherwise; none for a list or a header that reaches
    /// its edges.
    pub fn margin(mut self, margin: impl Into<Margin>) -> Self {
        self.margin = margin.into();
        self
    }

    /// Which side of the anchor it opens on, and which edges line up:
    /// [`egui::RectAlign::BOTTOM_START`] otherwise, `BOTTOM_END` for a button at the right of a bar.
    pub fn align(mut self, align: egui::RectAlign) -> Self {
        self.align = align;
        self
    }

    /// Points between the anchor and it, 4 otherwise.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Keeps whether it is open in the app's flag rather than in egui's memory: the app can open
    /// and close it (a shortcut, a link elsewhere, a step of a tour). A click on the anchor still
    /// flips it; Escape and a click outside clear it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Draws it while open; what `body` returned.
    pub fn show<R>(self, body: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let kit = Kit::get(&self.anchor.ctx);
        let mut popup = Popup::menu(self.anchor)
            .align(self.align)
            .gap(self.gap)
            .frame(popup_frame(&kit, self.margin))
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        if let Some(width) = self.width {
            popup = popup.width(width);
        }
        if let Some(id) = self.id {
            popup = popup.id(id);
        }
        if let Some(open) = self.open {
            if self.anchor.clicked() {
                *open = !*open;
            }
            popup = popup.open_bool(open);
        }
        popup.show(body).map(|r| r.inner)
    }
}

/// A menu of actions opened by a click on `anchor` ("Snooze ▾"): [`MenuItem`]s, with
/// [`MenuSeparator`]s between groups. A pick closes it, as do a click outside and Escape. Opened,
/// its first item takes the keyboard focus; the up and down arrows move it. Screen readers hear a
/// menu.
///
/// ```ignore
/// let button = ui.add(Button::new("Snooze"));
/// Menu::new(&button).show(|ui| {
///     if ui.add(MenuItem::new("For 1 hour").keycap("1")).clicked() { snooze(1); }
///     ui.add(MenuSeparator);
///     if ui.add(MenuItem::new("Stop tracking").danger()).clicked() { stop(); }
/// });
/// ```
pub struct Menu<'a> {
    anchor: &'a Response,
    width: Option<f32>,
    id: Option<Id>,
}

impl<'a> Menu<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self { anchor, width: None, id: None }
    }

    /// Its width (at least 180 points otherwise, wider when an item needs it).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The id it is opened and closed by; the anchor's otherwise.
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Draws it while open; what `items` returned.
    pub fn show<R>(self, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let ctx = self.anchor.ctx.clone();
        let kit = Kit::get(&ctx);
        let id = self.id.unwrap_or_else(|| Popup::default_response_id(self.anchor));
        let was_open = Popup::is_id_open(&ctx, id);
        let popup = Popup::menu(self.anchor)
            .id(id)
            .gap(4.0)
            .width(self.width.unwrap_or(180.0))
            .frame(popup_frame(&kit, Margin::same(5)))
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let shown = popup.show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if !was_open {
                ui.data_mut(|d| d.insert_temp(focus_first_key(), true));
            }
            items(ui)
        });
        if Popup::is_id_open(&ctx, id) {
            ctx.accesskit_node_builder(id, |node| node.set_role(Role::Menu));
        }
        let picked = ctx.data_mut(|d| d.remove_temp::<bool>(picked_key())).unwrap_or(false);
        if was_open && !Popup::is_id_open(&ctx, id) && (picked || ctx.input(|i| i.key_pressed(Key::Escape))) {
            // A pick or Escape gives the focus back to the anchor; a click outside leaves it
            // where the click put it.
            ctx.memory_mut(|m| m.request_focus(self.anchor.id));
        }
        shown.map(|r| r.inner)
    }
}

/// Set by an item's pick, for its menu to give the focus back to its anchor.
fn picked_key() -> Id {
    Id::NULL.with("bevel-kit-menu-picked")
}

/// Set while a menu opens: its first item takes the focus.
fn focus_first_key() -> Id {
    Id::NULL.with("bevel-kit-menu-focus-first")
}

/// An action of a [`Menu`]: its text, an optional sign at the left and a key at the right. A
/// click (or Enter/Space) closes the menu; the app runs the action on `clicked()`.
/// [`MenuItem::danger`] sets it in the danger tone (stop, delete).
pub struct MenuItem<'a> {
    text: &'a str,
    keycap: Option<&'a str>,
    icon: Option<PaintIcon<'a>>,
    danger: bool,
}

impl<'a> MenuItem<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, keycap: None, icon: None, danger: false }
    }

    /// The key that picks it, as a keycap at the right.
    pub fn keycap(mut self, key: &'a str) -> Self {
        self.keycap = Some(key);
        self
    }

    /// A sign at the left, in a 14-point square, in the item's text color (muted unless danger).
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// The danger tone: an action that destroys or stops.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}

impl Widget for MenuItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let text = self.text;
        // What the item needs: the menu grows to its widest item rather than cut it.
        let mut needed = 18.0 + ui.painter().layout_no_wrap(text.to_owned(), kit.font(0.0), kit.text).size().x;
        if self.icon.is_some() {
            needed += 22.0;
        }
        if let Some(key) = self.keycap {
            needed += Keycap::layout(ui, &kit, key).1.x + 8.0;
        }
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(needed), kit.control_height + 2.0), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), text));
        if ui.data_mut(|d| d.remove_temp::<bool>(focus_first_key())).unwrap_or(false) {
            response.request_focus();
        }
        if response.has_focus() {
            let filter = egui::EventFilter { vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
            let (up, down) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
            if down {
                ui.memory_mut(|m| m.move_focus(FocusDirection::Down));
            } else if up {
                ui.memory_mut(|m| m.move_focus(FocusDirection::Up));
            }
        }
        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(kit.radii.medium);
            if response.hovered() || response.has_focus() {
                ui.painter().crisp_fill(rect, radius, kit.selection);
            }
            let color = if self.danger { kit.tones.danger.fg } else { kit.text };
            let mut left = rect.left() + 9.0;
            if let Some(AssertUnwindSafe(paint)) = self.icon {
                let sign = Rect::from_center_size(pos2(left + 7.0, rect.center().y), Vec2::splat(14.0));
                paint(ui.painter(), sign, if self.danger { color } else { kit.text_muted });
                left = sign.right() + 8.0;
            }
            let mut right = rect.right() - 9.0;
            if let Some(key) = self.keycap {
                let (galley, size) = Keycap::layout(ui, &kit, key);
                let cap = Rect::from_min_size(pos2(right - size.x, rect.center().y - size.y / 2.0), size);
                Keycap::paint(ui, &kit, cap, galley);
                right = cap.left() - 8.0;
            }
            let clip = Rect::from_min_max(pos2(left, rect.top()), pos2(right.max(left), rect.bottom()));
            ui.painter().with_clip_rect(clip).text(pos2(left, rect.center().y), Align2::LEFT_CENTER, text, kit.font(0.0), color);
        }
        if response.clicked() {
            ui.data_mut(|d| d.insert_temp(picked_key(), true));
            ui.close();
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// A rule between groups of a [`Menu`].
pub struct MenuSeparator;

impl Widget for MenuSeparator {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 11.0), Sense::hover());
        ui.painter().hairline_h(rect.x_range().shrink(4.0), rect.center().y, kit.border);
        response
    }
}
