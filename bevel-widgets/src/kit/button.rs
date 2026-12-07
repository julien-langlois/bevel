//! Text buttons, with an optional leading icon.

use egui::{Color32, CornerRadius, CursorIcon, Painter, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring};

/// How much a button stands out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Variant {
    /// The one main action of a view: filled with the accent.
    Primary,
    /// Any other action: outlined.
    #[default]
    Secondary,
    /// A quiet action in a toolbar or a row: no outline until hovered.
    Ghost,
    /// An action that destroys or discards: filled with the danger tone.
    Danger,
}

/// A button's height and padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    /// Rows, toolbars and dense panels.
    Small,
    /// The kit's control height.
    #[default]
    Medium,
}

type PaintIcon<'a> = Box<dyn FnOnce(&Painter, Rect, Color32) + 'a>;

/// A text button. Its text is its accessible name (or [`Button::name`]); Enter and Space
/// press it when focused.
///
/// ```ignore
/// if ui.add(Button::primary("Save")).clicked() { save(); }
/// ui.add(Button::new("Export").icon(|p, rect, color| glyph::search(p, rect, color)));
/// ```
pub struct Button<'a> {
    text: &'a str,
    variant: Variant,
    size: ButtonSize,
    icon: Option<PaintIcon<'a>>,
    min_width: f32,
    name: Option<&'a str>,
}

impl<'a> Button<'a> {
    /// A [`Variant::Secondary`] button.
    pub fn new(text: &'a str) -> Self {
        Self { text, variant: Variant::Secondary, size: ButtonSize::Medium, icon: None, min_width: 0.0, name: None }
    }

    /// A [`Variant::Primary`] button.
    pub fn primary(text: &'a str) -> Self {
        Self::new(text).variant(Variant::Primary)
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the text, painted by the app in a 14-point square in the text's color.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + 'a) -> Self {
        self.icon = Some(Box::new(paint));
        self
    }

    /// At least this wide, the content centred (buttons side by side of one width).
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// What screen readers call it, when the text alone does not say it: an icon-only
    /// button ("Refresh"), a short text that needs its object ("Copy" → "Copy the checklist").
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// The width this button takes in `ui`, to plan a row before drawing it.
    pub fn width(&self, ui: &Ui) -> f32 {
        let kit = Kit::for_ui(ui);
        let text = ui.painter().layout_no_wrap(self.text.to_owned(), kit.medium_font(-0.5), Color32::PLACEHOLDER).size().x;
        self.metrics(&kit, text).0
    }

    /// (width, height, padding, icon room) for a text `text_width` wide.
    fn metrics(&self, kit: &Kit, text_width: f32) -> (f32, f32, f32, f32) {
        let padding = match self.size {
            ButtonSize::Small => 8.0,
            ButtonSize::Medium => 12.0,
        };
        let height = match self.size {
            ButtonSize::Small => (kit.control_height - 4.0).max(16.0),
            ButtonSize::Medium => kit.control_height + 2.0,
        };
        let icon_room = match (self.icon.is_some(), self.text.is_empty()) {
            (false, _) => 0.0,
            (true, true) => 14.0,
            (true, false) => 20.0,
        };
        ((text_width + icon_room + padding * 2.0).max(self.min_width), height, padding, icon_room)
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        // A placeholder color: the state's color applies when the galley is painted.
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), kit.medium_font(-0.5), Color32::PLACEHOLDER);
        let (width, height, padding, icon_room) = self.metrics(&kit, galley.size().x);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let name = self.name.unwrap_or(self.text);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));
        if ui.is_rect_visible(rect) {
            let hovered = response.hovered() && ui.is_enabled();
            let pressed = response.is_pointer_button_down_on();
            let (fill, border, color) = match self.variant {
                Variant::Primary => (kit.accent_fill, Color32::TRANSPARENT, kit.on_accent),
                Variant::Danger => (kit.danger_fill, Color32::TRANSPARENT, kit.on_accent),
                Variant::Secondary => (Color32::TRANSPARENT, kit.border, if hovered { kit.text } else { kit.text_secondary }),
                Variant::Ghost => (Color32::TRANSPARENT, Color32::TRANSPARENT, if hovered { kit.text } else { kit.text_secondary }),
            };
            let fill = match (self.variant, hovered || pressed) {
                (Variant::Primary | Variant::Danger, true) => fill.gamma_multiply(if pressed { 0.85 } else { 1.12 }),
                (Variant::Secondary | Variant::Ghost, true) => kit.raised,
                _ => fill,
            };
            let color = if ui.is_enabled() { color } else { color.gamma_multiply(0.5) };
            let radius = CornerRadius::same(kit.radii.medium);
            ui.painter().crisp_frame(rect, radius, fill, border);
            let content = galley.size().x + icon_room;
            let mut x = rect.center().x - content / 2.0;
            x = x.max(rect.left() + padding);
            if let Some(icon) = self.icon {
                let side = 14.0;
                let icon_rect = Rect::from_min_size(pos2(x, rect.center().y - side / 2.0), Vec2::splat(side));
                icon(ui.painter(), icon_rect, color);
                x += icon_room;
            }
            ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
        }
        focus_ring(ui, &kit, &response, kit.radii.medium);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
