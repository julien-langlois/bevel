//! A row of a list that can be picked.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, Color32, CornerRadius, CursorIcon, Painter, Rangef, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Keycap, Kit, focus_ring};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// A row of a list that can be picked: a view in a side bar, a result of a search, a file of a
/// tree. A sign at the left ([`ListRow::leading`]), the text and an optional muted line under it
/// ([`ListRow::detail`]), a count ([`ListRow::trailing`]) or a key ([`ListRow::keycap`]) at the
/// right. Hovered it lights up; [`ListRow::selected`] fills it with the selection and marks its
/// left edge with the accent.
///
/// It sets nothing: the app picks on `clicked()`. Screen readers hear an option of a list box,
/// selected or not; put the rows in a `Ui` whose accessibility parent is the list.
///
/// ```ignore
/// if ui.add(ListRow::new("Waiting on me").trailing("4").selected(view == 1)).clicked() { view = 1; }
/// ```
pub struct ListRow<'a> {
    text: &'a str,
    detail: Option<&'a str>,
    trailing: Option<&'a str>,
    keycap: Option<&'a str>,
    leading: Option<PaintIcon<'a>>,
    selected: bool,
    indent: f32,
}

impl<'a> ListRow<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, detail: None, trailing: None, keycap: None, leading: None, selected: false, indent: 0.0 }
    }

    /// A muted second line under the text (who, when, where).
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Muted text at the right: a count, a date.
    pub fn trailing(mut self, text: &'a str) -> Self {
        self.trailing = Some(text);
        self
    }

    /// A key at the right, as a keycap: what picks the row from the keyboard.
    pub fn keycap(mut self, key: &'a str) -> Self {
        self.keycap = Some(key);
        self
    }

    /// A sign at the left, painted in a 16-point square in a muted color (the accent when
    /// selected).
    pub fn leading(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.leading = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Points before the sign: the depth of a row in a tree.
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }
}

impl Widget for ListRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let height = if self.detail.is_some() { 44.0 } else { 32.0 };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let selected = self.selected;
        let text = self.text;
        response.widget_info(|| WidgetInfo::selected(Role::ListBoxOption, ui.is_enabled(), selected, text));
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_selected(selected));
        if let Some(detail) = self.detail {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(detail));
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let radius = CornerRadius::same(kit.radii.medium);
        if selected {
            ui.painter().crisp_fill(rect, radius, kit.selection);
            let bar = Rect::from_x_y_ranges(Rangef::new(rect.left(), rect.left() + 3.0), Rangef::new(rect.top() + 8.0, rect.bottom() - 8.0));
            ui.painter().crisp_fill(bar, CornerRadius::same(2), kit.accent);
        } else if response.hovered() {
            ui.painter().crisp_fill(rect, radius, kit.raised);
        }

        let mut left = rect.left() + 10.0 + self.indent;
        if let Some(AssertUnwindSafe(paint)) = self.leading {
            let sign = Rect::from_center_size(pos2(left + 8.0, rect.center().y), Vec2::splat(16.0));
            paint(ui.painter(), sign, if selected { kit.accent } else { kit.text_muted });
            left = sign.right() + 10.0;
        }
        let mut right = rect.right() - 10.0;
        if let Some(key) = self.keycap {
            let (galley, size) = Keycap::layout(ui, &kit, key);
            let cap = Rect::from_min_size(pos2(right - size.x, rect.center().y - size.y / 2.0), size);
            Keycap::paint(ui, &kit, cap, galley);
            right = cap.left() - 8.0;
        }
        if let Some(trailing) = self.trailing {
            let galley = ui.painter().text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, trailing, kit.font(-1.5), kit.text_muted);
            right = galley.left() - 8.0;
        }
        let width = (right - left).max(0.0);
        let line = |text: &str, font, color| {
            let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
            job.wrap = TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
            ui.painter().layout_job(job)
        };
        let font = if selected { kit.medium_font(0.0) } else { kit.font(0.0) };
        let title = line(text, font, kit.text);
        match self.detail {
            None => {
                ui.painter().galley(pos2(left, rect.center().y - title.size().y / 2.0), title, kit.text);
            }
            Some(detail) => {
                let under = line(detail, kit.font(-1.5), kit.text_muted);
                let total = title.size().y + 2.0 + under.size().y;
                let top = rect.center().y - total / 2.0;
                let title_height = title.size().y;
                ui.painter().galley(pos2(left, top), title, kit.text);
                ui.painter().galley(pos2(left, top + title_height + 2.0), under, kit.text_muted);
            }
        }
        focus_ring(ui, &kit, &response, kit.radii.medium);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}
