//! A text field of several lines.

use egui::{Color32, CornerRadius, Frame, Margin, Response, RichText, Role, TextEdit, Ui, WidgetInfo};

use super::Kit;
use super::paint::Crisp as _;

/// A multi-line text field drawn like [`super::Field`]: the input fill, a border that turns to the
/// accent while focused (the danger tone in [`TextArea::error`]), a muted hint while empty. It
/// starts [`TextArea::rows`] lines high and grows with its text; [`TextArea::char_limit`] stops
/// typing at a length (an app shows the count in a [`super::FormField`]'s aside).
///
/// ```ignore
/// TextArea::new(&mut comment).hint("What was done").rows(4).char_limit(255).show(ui);
/// ```
pub struct TextArea<'a> {
    text: &'a mut String,
    hint: &'a str,
    rows: usize,
    width: Option<f32>,
    char_limit: Option<usize>,
    error: bool,
    mono: bool,
    id_salt: Option<egui::IdSalt>,
}

impl<'a> TextArea<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self { text, hint: "", rows: 3, width: None, char_limit: None, error: false, mono: false, id_salt: None }
    }

    /// Shown, muted, while the field is empty; also its accessible name when no
    /// [`super::FormField`] names it.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    /// The lines it shows before it grows (3 by default).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The most characters it takes.
    pub fn char_limit(mut self, limit: usize) -> Self {
        self.char_limit = Some(limit);
        self
    }

    /// Outlines the field in the danger tone: what it holds is wrong (the app says why).
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Monospace text: a list of ids, a log excerpt.
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    /// Draws the field; the response is the text edit's (`changed`, `lost_focus`…).
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.auto_id_with("bevel-kit-text-area"),
        };
        let radius = CornerRadius::same(kit.radii.medium);
        let margin = Margin::symmetric(10, 7);
        let font = if self.mono { egui::FontId::monospace(kit.text_size - 0.5) } else { kit.font(0.0) };
        let mut edit = TextEdit::multiline(self.text)
            .id(id)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .hint_text(RichText::new(self.hint).color(kit.text_muted))
            .text_color(kit.text)
            .font(font)
            .desired_rows(self.rows)
            .desired_width(width - margin.leftf() - margin.rightf());
        if let Some(limit) = self.char_limit {
            edit = edit.char_limit(limit);
        }
        let inner = Frame::new().fill(kit.input).corner_radius(radius).inner_margin(margin).show(ui, |ui| ui.add(edit));
        let response = inner.inner;
        let hint = self.hint;
        if !hint.is_empty() {
            response.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, ui.is_enabled(), hint));
        }
        let border = if self.error {
            kit.tones.danger.fg
        } else if response.has_focus() {
            kit.accent
        } else {
            kit.border
        };
        ui.painter().crisp_frame(inner.response.rect, radius, Color32::TRANSPARENT, border);
        response
    }
}
