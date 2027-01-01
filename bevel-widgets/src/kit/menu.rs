//! What opens over the page from a button: a menu of actions, or a popover holding anything.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FocusDirection, Frame, Id, Key, Margin, Painter, Popup, PopupCloseBehavior, Pos2, Rect, Response,
    Role, Sense, Shadow, Stroke, Ui, Vec2, Widget, WidgetInfo, pos2, vec2,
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
/// [`Menu::context`] opens it from a right click instead, at the pointer. [`Menu::title`] heads it
/// with what it acts on, a [`MenuHeading`] names a group of items, and [`MenuItem::checked`] and
/// [`MenuItem::radio`] tick what is on.
///
/// ```ignore
/// let button = ui.add(Button::new("Snooze"));
/// Menu::new(&button).show(|ui| {
///     if ui.add(MenuItem::new("For 1 hour").keycap("1")).clicked() { snooze(1); }
///     ui.add(MenuSeparator);
///     if ui.add(MenuItem::new("Stop tracking").danger()).clicked() { stop(); }
/// });
///
/// let row = ui.add(ListRow::new("feat(api): GraphQL endpoint"));
/// Menu::context(&row).title("!482").subtitle("feat(api): GraphQL endpoint").show(|ui| { /* items */ });
/// ```
pub struct Menu<'a> {
    anchor: &'a Response,
    width: Option<f32>,
    id: Option<Id>,
    context: bool,
    align: egui::RectAlign,
    gap: f32,
    open: Option<&'a mut bool>,
    title: Option<&'a str>,
    subtitle: Option<&'a str>,
}

impl<'a> Menu<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self {
            anchor,
            width: None,
            id: None,
            context: false,
            align: egui::RectAlign::BOTTOM_START,
            gap: 4.0,
            open: None,
            title: None,
            subtitle: None,
        }
    }

    /// The menu of what `anchor` shows (a row, a card), opened at the pointer by a right click on
    /// it, or a long press on a touch screen. With the keyboard focus on `anchor`, the menu key or
    /// Shift+F10 opens it under it. `anchor` must sense clicks.
    pub fn context(anchor: &'a Response) -> Self {
        Self { context: true, ..Self::new(anchor) }
    }

    /// What the menu acts on, at its head over a rule; it names the menu for screen readers too.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// A muted line under the title.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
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
    /// and close it (a shortcut, a step of a tour). A click on the anchor still opens it; a pick,
    /// Escape and a click outside clear it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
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

    /// What this frame's input asks of a context menu: to open (at the pointer, or under the
    /// anchor from the keyboard) or to close.
    fn context_command(&self, at: Id) -> Option<bool> {
        let (anchor, ctx) = (self.anchor, &self.anchor.ctx);
        if anchor.secondary_clicked() {
            if let Some(pos) = anchor.interact_pointer_pos().or_else(|| ctx.pointer_latest_pos()) {
                ctx.data_mut(|d| d.insert_temp(at, pos));
            }
            return Some(true);
        }
        let menu_key = |i: &egui::InputState| i.key_pressed(Key::Menu) || (i.modifiers.shift && i.key_pressed(Key::F10));
        if anchor.has_focus() && ctx.input(menu_key) {
            ctx.data_mut(|d| d.remove_temp::<Pos2>(at));
            return Some(true);
        }
        anchor.clicked().then_some(false)
    }

    /// Draws it while open; what `items` returned.
    pub fn show<R>(mut self, items: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let ctx = self.anchor.ctx.clone();
        let kit = Kit::get(&ctx);
        let id = self.id.unwrap_or_else(|| Popup::default_response_id(self.anchor));
        // Where a right click opened it; none when the keyboard or the app did.
        let at = id.with("bevel-kit-context-menu-at");
        let is_open = |flag: &Option<&mut bool>| flag.as_ref().map_or_else(|| Popup::is_id_open(&ctx, id), |open| **open);
        let was_open = is_open(&self.open);
        let was_shown = ctx.read_response(id).is_some();
        let command = if self.context { self.context_command(at) } else { self.anchor.clicked().then_some(!was_open) };
        let pointer = if self.context { ctx.data(|d| d.get_temp::<Pos2>(at)) } else { None };

        let mut popup = Popup::menu(self.anchor)
            .id(id)
            .align(self.align)
            .gap(self.gap)
            .width(self.width.unwrap_or(180.0))
            .frame(popup_frame(&kit, Margin::same(5)))
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        if let Some(pos) = pointer {
            popup = popup.at_position(pos).gap(0.0);
        }
        if let Some(title) = self.title {
            popup = popup.accessible_name(title);
        }
        popup = match self.open.as_deref_mut() {
            Some(open) => {
                *open = command.unwrap_or(*open);
                popup.open_bool(open)
            }
            None => popup.open_memory(command.map(egui::SetOpenCommand::Bool)),
        };
        let (title, subtitle) = (self.title, self.subtitle);
        let shown = popup.show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if !was_shown {
                ui.data_mut(|d| d.insert_temp(focus_first_key(), true));
            }
            if let Some(title) = title {
                menu_title(ui, title, subtitle);
            }
            items(ui)
        });
        if self.context && command == Some(true) && was_open && !is_open(&self.open) {
            // A right click elsewhere on the anchor is a click outside the menu, which closes it:
            // it moves there instead.
            match self.open.as_deref_mut() {
                Some(open) => *open = true,
                None => Popup::open_id(&ctx, id),
            }
        }
        let open = is_open(&self.open);
        if open {
            ctx.accesskit_node_builder(id, |node| node.set_role(Role::Menu));
        } else if self.context {
            ctx.data_mut(|d| d.remove_temp::<Pos2>(at));
        }
        let picked = ctx.data_mut(|d| d.remove_temp::<bool>(picked_key())).unwrap_or(false);
        if was_open && !open && pointer.is_none() && (picked || ctx.input(|i| i.key_pressed(Key::Escape))) {
            // A pick or Escape gives the focus back to the anchor; a click outside leaves it
            // where the click put it, and a right click never gave it to the anchor.
            ctx.memory_mut(|m| m.request_focus(self.anchor.id));
        }
        shown.map(|r| r.inner)
    }
}

/// The head of a menu: what it acts on, over a rule.
fn menu_title(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    let kit = Kit::for_ui(ui);
    // Not justified, as the items are: a justified text spreads its words.
    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
        Frame::new().inner_margin(Margin { left: 9, right: 9, top: 6, bottom: 4 }).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add(egui::Label::new(egui::RichText::new(title).font(kit.strong_font(0.0)).color(kit.text)).truncate().selectable(false));
            if let Some(subtitle) = subtitle {
                let text = egui::RichText::new(subtitle).font(kit.font(-1.5)).color(kit.text_muted);
                ui.add(egui::Label::new(text).truncate().selectable(false));
            }
        });
    });
    ui.add(MenuSeparator);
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
///
/// [`MenuItem::checked`] makes it something to turn on or off, [`MenuItem::radio`] one choice of a
/// group: a tick at its left when on, the others in line with it. The app changes the state on
/// `clicked()`; [`MenuItem::keep_open`] leaves the menu open for several.
///
/// ```ignore
/// ui.add(MenuHeading::new("Sort by"));
/// for (i, name) in ["Age", "Title"].into_iter().enumerate() {
///     if ui.add(MenuItem::new(name).radio(sort == i)).clicked() { sort = i; }
/// }
/// ```
pub struct MenuItem<'a> {
    text: &'a str,
    keycap: Option<&'a str>,
    icon: Option<PaintIcon<'a>>,
    danger: bool,
    check: Option<(bool, Role)>,
    keep_open: bool,
}

impl<'a> MenuItem<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, keycap: None, icon: None, danger: false, check: None, keep_open: false }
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

    /// Something to turn on or off, ticked when it is on. Screen readers hear a check box.
    pub fn checked(mut self, on: bool) -> Self {
        self.check = Some((on, Role::MenuItemCheckBox));
        self
    }

    /// One choice of a group, ticked when it is the current one. Screen readers hear a radio
    /// button.
    pub fn radio(mut self, on: bool) -> Self {
        self.check = Some((on, Role::MenuItemRadio));
        self
    }

    /// Leaves the menu open on a pick: to turn several things on and off in one go.
    pub fn keep_open(mut self) -> Self {
        self.keep_open = true;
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
        if self.check.is_some() {
            needed += 22.0;
        }
        if let Some(key) = self.keycap {
            needed += Keycap::layout(ui, &kit, key).1.x + 8.0;
        }
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width().max(needed), kit.control_height + 2.0), Sense::click());
        match self.check {
            None => response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, ui.is_enabled(), text)),
            Some((on, role)) => {
                response.widget_info(|| WidgetInfo::selected(role, ui.is_enabled(), on, text));
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_toggled(on.into()));
            }
        }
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
            if let Some((on, _)) = self.check {
                let sign = Rect::from_center_size(pos2(left + 7.0, rect.center().y), Vec2::splat(14.0));
                if on {
                    super::glyph::tick(ui.painter(), sign.shrink(1.0), kit.accent);
                }
                left = sign.right() + 8.0;
            }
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
        if response.clicked() && !self.keep_open {
            ui.data_mut(|d| d.insert_temp(picked_key(), true));
            ui.close();
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// The name of a group of items of a [`Menu`] ("Sort by"), muted over them.
pub struct MenuHeading<'a> {
    text: &'a str,
}

impl<'a> MenuHeading<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text }
    }
}

impl Widget for MenuHeading<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), kit.font(-1.5), kit.text_muted);
        let size = vec2(ui.available_width().max(galley.size().x + 18.0), galley.size().y + 10.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, self.text));
        ui.painter().galley(pos2(rect.left() + 9.0, rect.top() + 6.0), galley, kit.text_muted);
        response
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
