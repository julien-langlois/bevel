//! A link: text in the accent that runs an action.

use egui::{Color32, CursorIcon, Painter, Rangef, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Kit, focus_ring};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// Text in the accent that reads as a link ("Show in the table", "Open in GitLab"): underlined
/// on hover, a focus ring from the keyboard, a pointing hand. Like every control of the kit it
/// runs nothing: the app reads `clicked()`. Screen readers hear a link.
///
/// [`Link::icon`] paints a small sign after the text (an arrow leaving the window);
/// [`Link::small`] sets it in the caption size, beside muted text.
///
/// ```ignore
/// if ui.add(Link::new("Show in the table")).clicked() { /* … */ }
/// ```
pub struct Link<'a> {
    text: &'a str,
    icon: Option<PaintIcon<'a>>,
    small: bool,
}

impl<'a> Link<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, icon: None, small: false }
    }

    /// A sign painted after the text, in a square of the text's height, in the link's color.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// The caption size (1.5 points under the text's), for a link among captions.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

impl Widget for Link<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let font = kit.font(if self.small { -1.5 } else { 0.0 });
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), font, Color32::PLACEHOLDER);
        let text_size = galley.size();
        let icon_side = (text_size.y * 0.75).round();
        let icon_width = if self.icon.is_some() { icon_side + 4.0 } else { 0.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(text_size.x + icon_width, text_size.y), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), self.text));
        if ui.is_rect_visible(rect) {
            let color = if ui.is_enabled() { kit.accent } else { kit.text_muted };
            ui.painter().galley(rect.min, galley, color);
            if response.hovered() && ui.is_enabled() {
                // Under the baseline, one pixel: the text's own underline would sit on descenders.
                let y = rect.min.y + text_size.y - 1.5;
                ui.painter().hairline_h(Rangef::new(rect.left(), rect.left() + text_size.x), y, color);
            }
            if let Some(AssertUnwindSafe(paint)) = self.icon {
                let icon = Rect::from_center_size(pos2(rect.left() + text_size.x + 4.0 + icon_side / 2.0, rect.center().y), Vec2::splat(icon_side));
                paint(ui.painter(), icon, color);
            }
            focus_ring(ui, &kit, &response, kit.radii.small);
        }
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
