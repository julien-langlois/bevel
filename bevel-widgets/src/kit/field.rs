//! A single-line text field with a leading icon, a hint and a clear button.

use egui::{Color32, CornerRadius, CursorIcon, Margin, Painter, Rect, Response, RichText, Role, Sense, TextEdit, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring, glyph};

type PaintIcon<'a> = Box<dyn FnOnce(&Painter, Rect, Color32) + 'a>;

/// A single-line text field drawn like the other controls: the input fill, a border that turns
/// to the accent while focused (or while [`Field::active`], a filter in use), an optional
/// leading icon, a muted hint, and a clear button once it holds text.
///
/// ```ignore
/// Field::new(&mut query).hint("Search merge requests").search_icon().width(260.0).show(ui);
/// ```
pub struct Field<'a> {
    text: &'a mut String,
    hint: &'a str,
    icon: Option<PaintIcon<'a>>,
    width: Option<f32>,
    active: bool,
    clear: Option<&'a str>,
    id_salt: Option<egui::IdSalt>,
    password: bool,
    error: bool,
    mono: bool,
}

impl<'a> Field<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: "",
            icon: None,
            width: None,
            active: false,
            clear: Some("Clear"),
            id_salt: None,
            password: false,
            error: false,
            mono: false,
        }
    }

    /// Shown, muted, while the field is empty; also its accessible name.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    /// An icon before the text, painted by the app in a 14-point square.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + 'a) -> Self {
        self.icon = Some(Box::new(paint));
        self
    }

    /// The magnifier before the text.
    pub fn search_icon(self) -> Self {
        self.icon(glyph::search)
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Keeps the accent border without focus: the field filters what is shown.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The clear button's accessible name (`None`: no clear button).
    pub fn clear_button(mut self, name: Option<&'a str>) -> Self {
        self.clear = name;
        self
    }

    /// Hides what is typed (a token, a password). A hidden field has no clear button.
    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// Outlines the field in the danger tone: what it holds is wrong (the app says why).
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Monospace text: a URL, an id, a branch pattern.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    /// Draws the field; the response is the text edit's (`changed`, `lost_focus`…). A press on
    /// the clear button empties the text and marks it changed.
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let height = kit.control_height + 2.0;
        // By position unless salted: two fields in one `Ui` never share focus or cursor.
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.auto_id_with("bevel-kit-field"),
        };
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let radius = CornerRadius::same(kit.radii.medium);
        ui.painter().crisp_fill(rect, radius, kit.input);
        let mut inner = rect.shrink2(vec2(10.0, 0.0));
        if let Some(icon) = self.icon {
            icon(ui.painter(), Rect::from_center_size(pos2(inner.left() + 7.0, rect.center().y), Vec2::splat(14.0)), kit.text_muted);
            inner.min.x += 22.0;
        }
        let show_clear = self.clear.is_some() && !self.password && !self.text.is_empty();
        if show_clear {
            inner.max.x -= 22.0;
        }
        let edit = TextEdit::singleline(self.text)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(RichText::new(self.hint).color(kit.text_muted))
            .text_color(kit.text)
            .password(self.password)
            .font(if self.mono { egui::FontId::monospace(kit.text_size - 0.5) } else { kit.font(0.0) })
            .align(egui::Align2::LEFT_CENTER);
        let mut response = ui.put(inner, edit);
        let hint = self.hint;
        // The role egui gives a password edit, kept: a screen reader says the input is protected.
        let role = if self.password { Role::PasswordInput } else { Role::TextInput };
        response.widget_info(|| WidgetInfo::labeled(role, true, hint));
        if let (true, Some(name)) = (show_clear, self.clear) {
            let button = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(18.0));
            let clear = ui.interact(button, id.with("clear"), Sense::click());
            clear.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
            if clear.hovered() {
                ui.painter().rect_filled(button, CornerRadius::same(kit.radii.small), kit.raised);
            }
            glyph::close(ui.painter(), Rect::from_center_size(button.center(), Vec2::splat(10.0)), kit.text_muted);
            focus_ring(ui, &kit, &clear, kit.radii.small);
            if clear.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.text.clear();
                response.mark_changed();
                ui.memory_mut(|m| m.request_focus(id));
            }
        }
        let border = if self.error {
            kit.tones.danger.fg
        } else if self.active || response.has_focus() {
            kit.accent
        } else {
            kit.border
        };
        ui.painter().crisp_frame(rect, radius, Color32::TRANSPARENT, border);
        response
    }
}
