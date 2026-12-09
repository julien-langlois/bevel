//! A drop-down list: one choice among many, drawn like a text field.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Frame, Key, Margin, Popup, PopupCloseBehavior, Rect, Response, Role, Sense, Shadow, Stroke, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};

use super::paint::Crisp as _;
use super::{Kit, focus_ring, glyph};

/// One choice among many options, shown as a field holding the chosen one and a chevron; a click
/// (or Space/Enter) opens the list under it, in the kit's colors, the chosen option ticked.
/// Picking an option sets `selected` and marks the response changed; a click outside or Escape
/// closes the list. While the field has focus and the list is closed, the up and down arrows
/// step through the options without opening it, as a native select does.
///
/// Out of range, `selected` shows the [`Select::placeholder`] until a choice. Screen readers hear
/// a combo box named by [`Select::name`], holding the chosen option.
///
/// ```ignore
/// Select::new(&mut activity, &["Design", "Development", "Review"]).name("Activity").width(220.0).show(ui);
/// ```
pub struct Select<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
    name: &'a str,
    placeholder: &'a str,
    width: Option<f32>,
    error: bool,
    id_salt: Option<egui::IdSalt>,
}

impl<'a> Select<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options, name: "", placeholder: "", width: None, error: false, id_salt: None }
    }

    /// The accessible name: what is chosen ("Activity"). A [`super::FormField`] around the
    /// select names it by its label instead.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// Shown, muted, while nothing is chosen (`selected` out of range).
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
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

    /// Draws the field and, while open, its list. The response is the field's.
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.auto_id_with("bevel-kit-select"),
        };
        let popup_id = id.with("list");
        let (rect, _) = ui.allocate_exact_size(vec2(width, kit.control_height + 2.0), Sense::hover());
        let mut response = ui.interact(rect, id, Sense::click());
        let open = Popup::is_id_open(ui.ctx(), popup_id);
        let count = self.options.len();

        // Closed and focused: the arrows step through the options.
        let mut chosen = *self.selected;
        if response.has_focus() && !open && count > 0 {
            let filter = egui::EventFilter { vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
            let (up, down) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
            if down {
                chosen = if chosen >= count { 0 } else { (chosen + 1).min(count - 1) };
            } else if up {
                chosen = if chosen >= count { count - 1 } else { chosen.saturating_sub(1) };
            }
        }

        let current = self.options.get(*self.selected).copied();
        let name = self.name;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), name);
            info.current_text_value = current.map(str::to_owned);
            info
        });
        ui.ctx().accesskit_node_builder(id, |node| node.set_expanded(open));

        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(kit.radii.medium);
            let fill = if response.hovered() && !open { kit.raised } else { kit.input };
            ui.painter().crisp_fill(rect, radius, fill);
            let (text, color) = match current {
                Some(option) => (option, if ui.is_enabled() { kit.text } else { kit.text_muted }),
                None => (self.placeholder, kit.text_muted),
            };
            let chevron = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(12.0));
            let text_rect = Rect::from_min_max(pos2(rect.left() + 10.0, rect.top()), pos2(chevron.left() - 6.0, rect.bottom()));
            let galley = ui.painter().layout(text.to_owned(), kit.font(0.0), color, f32::INFINITY);
            ui.painter().with_clip_rect(text_rect).galley(pos2(text_rect.left(), rect.center().y - galley.size().y / 2.0), galley, color);
            glyph::chevron(ui.painter(), chevron, true, kit.text_secondary);
            let border = if self.error {
                kit.tones.danger.fg
            } else if open || response.has_focus() {
                kit.accent
            } else {
                kit.border
            };
            ui.painter().crisp_frame(rect, radius, Color32::TRANSPARENT, border);
            focus_ring(ui, &kit, &response, kit.radii.medium);
        }

        let frame = Frame::new()
            .fill(kit.raised)
            .stroke(Stroke::new(1.0, kit.border))
            .corner_radius(CornerRadius::same(kit.radii.medium + 2))
            .inner_margin(Margin::same(4))
            .shadow(Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(90) });
        let shown = *self.selected;
        let escape = open && ui.input(|i| i.key_pressed(Key::Escape));
        let mut picked = false;
        // The list opens on this click: the chosen option takes the focus, for the arrows.
        let opening = response.clicked() && !open;
        Popup::menu(&response).id(popup_id).width(width).gap(4.0).frame(frame).close_behavior(PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for (index, option) in self.options.iter().enumerate() {
                    let (row, row_response) = ui.allocate_exact_size(vec2(ui.available_width(), kit.control_height), Sense::click());
                    let is_chosen = index == shown;
                    row_response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, true, is_chosen, *option));
                    if is_chosen && opening {
                        row_response.request_focus();
                    }
                    let radius = CornerRadius::same(kit.radii.small + 1);
                    if is_chosen {
                        ui.painter().crisp_fill(row, radius, kit.selection);
                    } else if row_response.hovered() || row_response.has_focus() {
                        ui.painter().crisp_fill(row, radius, kit.input);
                    }
                    let color = if is_chosen { kit.text } else { kit.text_secondary };
                    ui.painter().text(pos2(row.left() + 10.0, row.center().y), Align2::LEFT_CENTER, *option, kit.font(0.0), color);
                    if is_chosen {
                        glyph::tick(ui.painter(), Rect::from_center_size(pos2(row.right() - 16.0, row.center().y), Vec2::splat(12.0)), kit.accent);
                    }
                    focus_ring(ui, &kit, &row_response, kit.radii.small + 1);
                    if row_response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        chosen = index;
                        picked = true;
                        Popup::close_id(ui.ctx(), popup_id);
                    }
                }
            });
        });
        if Popup::is_id_open(ui.ctx(), popup_id) {
            // The open list is a list box to screen readers, as egui's own combo box's is.
            ui.ctx().accesskit_node_builder(popup_id, |node| node.set_role(Role::ListBox));
        }
        // Closed by a pick or Escape: the field gets the focus back. A click outside keeps the
        // focus where it went.
        if open && !Popup::is_id_open(ui.ctx(), popup_id) && (picked || escape) {
            response.request_focus();
        }
        if chosen != *self.selected && chosen < count {
            *self.selected = chosen;
            response.mark_changed();
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
