//! Figures: a tile with one large value, and a row naming a value.

use egui::{Color32, Margin, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use super::{Kit, Tone, glyph};

/// Which way a figure moved, and whether that is good news.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trend {
    /// Up, and up is good (more merged).
    UpGood,
    /// Up, and up is bad (more waiting).
    UpBad,
    /// Down, and down is good.
    DownGood,
    /// Down, and down is bad.
    DownBad,
    /// No change.
    Flat,
}

impl Trend {
    fn up(self) -> Option<bool> {
        match self {
            Self::UpGood | Self::UpBad => Some(true),
            Self::DownGood | Self::DownBad => Some(false),
            Self::Flat => None,
        }
    }

    fn tone(self, kit: &Kit) -> Tone {
        match self {
            Self::UpGood | Self::DownGood => kit.tones.success,
            Self::UpBad | Self::DownBad => kit.tones.danger,
            Self::Flat => kit.tones.neutral,
        }
    }
}

/// A figure in a card: its name, the value in large, a caption, and optionally how it moved.
///
/// ```ignore
/// Stat::new("Blocked", "4").value_color(kit.tones.danger.fg).caption("of 16 open MRs").show(ui);
/// ```
pub struct Stat<'a> {
    label: &'a str,
    value: &'a str,
    caption: Option<&'a str>,
    value_color: Option<Color32>,
    trend: Option<(Trend, &'a str)>,
    highlight: Option<Tone>,
}

impl<'a> Stat<'a> {
    pub fn new(label: &'a str, value: &'a str) -> Self {
        Self { label, value, caption: None, value_color: None, trend: None, highlight: None }
    }

    pub fn caption(mut self, caption: &'a str) -> Self {
        self.caption = Some(caption);
        self
    }

    pub fn value_color(mut self, color: Color32) -> Self {
        self.value_color = Some(color);
        self
    }

    /// How the figure moved, with a short text ("+2 vs last week").
    pub fn trend(mut self, trend: Trend, text: &'a str) -> Self {
        self.trend = Some((trend, text));
        self
    }

    /// Tints the tile and outlines it in `tone`: the one figure that needs attention.
    pub fn highlight(mut self, tone: impl Into<Tone>) -> Self {
        self.highlight = Some(tone.into());
        self
    }

    /// Draws the tile across the available width.
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let mut card = super::Card::new().inner_margin(Margin::symmetric(16, 14));
        if let Some(tone) = self.highlight {
            card = card.tone(tone);
        }
        let response = card
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.label(egui::RichText::new(self.label).font(kit.font(-1.0)).color(kit.text_secondary));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.label(
                        egui::RichText::new(self.value)
                            .font(egui::FontId::new(kit.text_size + 11.0, kit.strong.clone()))
                            .color(self.value_color.unwrap_or(kit.text)),
                    );
                    if let Some((trend, text)) = self.trend {
                        let tone = trend.tone(&kit);
                        let galley = ui.painter().layout_no_wrap(text.to_owned(), kit.medium_font(-1.5), tone.fg);
                        let icon = if trend.up().is_some() { 12.0 } else { 0.0 };
                        let (rect, _) = ui.allocate_exact_size(vec2(icon + galley.size().x + 12.0, galley.size().y + 4.0), Sense::hover());
                        ui.painter().rect_filled(rect, egui::CornerRadius::same(kit.radii.small), tone.bg);
                        let mut x = rect.left() + 5.0;
                        if let Some(up) = trend.up() {
                            glyph::trend(
                                ui.painter(),
                                egui::Rect::from_center_size(pos2(x + 4.0, rect.center().y), egui::Vec2::splat(9.0)),
                                up,
                                tone.fg,
                            );
                            x += icon;
                        }
                        ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, tone.fg);
                    }
                });
                if let Some(caption) = self.caption {
                    ui.label(egui::RichText::new(caption).font(kit.font(-1.5)).color(kit.text_muted));
                }
            })
            .response;
        let name = format!("{}: {}", self.label, self.value);
        response.widget_info(|| WidgetInfo::labeled(Role::Group, true, &name));
        response
    }
}

/// A row naming a value: the name on the left, the value on the right, in its color
/// ("Conflicts ……… 1"). Rows one under the other make a figure list.
pub struct MetricRow<'a> {
    label: &'a str,
    value: &'a str,
    color: Option<Color32>,
}

impl<'a> MetricRow<'a> {
    pub fn new(label: &'a str, value: &'a str) -> Self {
        Self { label, value, color: None }
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl egui::Widget for MetricRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let label = ui.painter().layout_no_wrap(self.label.to_owned(), kit.font(0.0), kit.text_secondary);
        let color = self.color.unwrap_or(kit.text);
        let value = ui.painter().layout_no_wrap(self.value.to_owned(), kit.medium_font(0.0), color);
        let height = label.size().y.max(value.size().y) + 6.0;
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        if ui.is_rect_visible(rect) {
            ui.painter().galley(pos2(rect.left(), rect.center().y - label.size().y / 2.0), label, kit.text_secondary);
            ui.painter().galley(pos2(rect.right() - value.size().x, rect.center().y - value.size().y / 2.0), value, color);
        }
        let name = format!("{}: {}", self.label, self.value);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
        response
    }
}
