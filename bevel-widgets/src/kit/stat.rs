//! Figures: a tile with one large value, and a row naming a value.

use egui::{Color32, CornerRadius, CursorIcon, Margin, Painter, Rangef, Rect, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Kit, Tone, focus_ring_at, glyph};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing): the widget
/// keeps the auto traits of its other fields.
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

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

    /// How a screen reader says the trend: its direction before its text ("up 2"), unless the
    /// app named it.
    fn spoken(self, text: &str, named: Option<&str>) -> String {
        match (named, self.up()) {
            (Some(name), _) => name.to_owned(),
            (None, Some(true)) => format!("up {text}"),
            (None, Some(false)) => format!("down {text}"),
            (None, None) => text.to_owned(),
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
    caption_color: Option<Color32>,
    value_color: Option<Color32>,
    trend: Option<(Trend, &'a str)>,
    trend_name: Option<&'a str>,
    trend_tone: Option<Tone>,
    highlight: Option<Tone>,
    bars: Option<&'a [Option<f64>]>,
}

impl<'a> Stat<'a> {
    pub fn new(label: &'a str, value: &'a str) -> Self {
        Self {
            label,
            value,
            caption: None,
            caption_color: None,
            value_color: None,
            trend: None,
            trend_name: None,
            trend_tone: None,
            highlight: None,
            bars: None,
        }
    }

    pub fn caption(mut self, caption: &'a str) -> Self {
        self.caption = Some(caption);
        self
    }

    /// The caption's color (muted otherwise): a caption that is itself the news ("7 days late").
    pub fn caption_color(mut self, color: Color32) -> Self {
        self.caption_color = Some(color);
        self
    }

    /// A small bar per period under the value, oldest first, the last (current) one in the
    /// accent; `None` is a period without data, drawn as a rule.
    pub fn bars(mut self, bars: &'a [Option<f64>]) -> Self {
        self.bars = Some(bars);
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

    /// How a screen reader says the trend, in the app's words ("2 more than last week"); "up
    /// 2" or "down 2" otherwise.
    pub fn trend_name(mut self, name: &'a str) -> Self {
        self.trend_name = Some(name);
        self
    }

    /// The trend's tone instead of success or danger: a change to watch rather than an alarm
    /// (the warning tone), or an app hue.
    pub fn trend_tone(mut self, tone: impl Into<Tone>) -> Self {
        self.trend_tone = Some(tone.into());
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
                        let tone = self.trend_tone.unwrap_or_else(|| trend.tone(&kit));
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
                if let Some(bars) = self.bars {
                    week_bars(ui, &kit, bars);
                }
                if let Some(caption) = self.caption {
                    ui.label(egui::RichText::new(caption).font(kit.font(-1.5)).color(self.caption_color.unwrap_or(kit.text_muted)));
                }
            })
            .response;
        let name = match self.trend {
            Some((trend, text)) => format!("{}: {} ({})", self.label, self.value, trend.spoken(text, self.trend_name)),
            None => format!("{}: {}", self.label, self.value),
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Group, true, &name));
        response
    }
}

/// [`Stat::bars`]: a bar per period across the width, 30 points high.
fn week_bars(ui: &mut Ui, kit: &Kit, bars: &[Option<f64>]) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let n = bars.len();
    if n == 0 || !ui.is_rect_visible(rect) {
        return;
    }
    let max = bars.iter().flatten().fold(0.0_f64, |a, b| a.max(*b));
    let (width, gap) = bar_layout(rect.width(), n);
    for (i, value) in bars.iter().enumerate() {
        let x = rect.left() + i as f32 * (width + gap);
        let color = if i + 1 == n { kit.accent } else { kit.accent.gamma_multiply(0.35) };
        match value {
            Some(v) => {
                let h = if max > 0.0 { ((v / max) as f32 * rect.height()).max(3.0) } else { 3.0 };
                ui.painter().rect_filled(
                    Rect::from_min_max(pos2(x, rect.bottom() - h), pos2(x + width, rect.bottom())),
                    CornerRadius::same(2),
                    color,
                );
            }
            None => ui.painter().hairline_h(Rangef::new(x, x + width), rect.bottom() - 0.5, kit.border_soft),
        }
    }
}

/// The width of each of `n` bars and the gap between them, to fill `width`: a 4-point gap,
/// narrowed so that bars stay at least as wide as gaps; every bar fits, however many.
pub(super) fn bar_layout(width: f32, n: usize) -> (f32, f32) {
    let n = n.max(1) as f32;
    let gap = 4.0_f32.min(width / (2.0 * n - 1.0));
    ((width - gap * (n - 1.0)) / n, gap)
}

/// A row naming a value: the name on the left, the value on the right, in its color
/// ("Conflicts ……… 1"). Rows one under the other make a figure list. A
/// [`MetricRow::clickable`] row highlights on hover and reports clicks (to list what it
/// counts).
pub struct MetricRow<'a> {
    label: &'a str,
    value: &'a str,
    color: Option<Color32>,
    trend: Option<(Trend, &'a str)>,
    trend_name: Option<&'a str>,
    trend_tone: Option<Tone>,
    indent: f32,
    clickable: bool,
    dimmed: bool,
    icon: Option<PaintIcon<'a>>,
}

impl<'a> MetricRow<'a> {
    pub fn new(label: &'a str, value: &'a str) -> Self {
        Self { label, value, color: None, trend: None, trend_name: None, trend_tone: None, indent: 0.0, clickable: false, dimmed: false, icon: None }
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// How the value moved, before it ("▲ 2"), in the trend's tone.
    pub fn trend(mut self, trend: Trend, text: &'a str) -> Self {
        self.trend = Some((trend, text));
        self
    }

    /// How a screen reader says the trend, in the app's words ("2 more than last week"); "up
    /// 2" or "down 2" otherwise.
    pub fn trend_name(mut self, name: &'a str) -> Self {
        self.trend_name = Some(name);
        self
    }

    /// The trend's tone instead of success or danger: a change to watch rather than an alarm
    /// (the warning tone), or an app hue.
    pub fn trend_tone(mut self, tone: impl Into<Tone>) -> Self {
        self.trend_tone = Some(tone.into());
        self
    }

    /// Room before the name, in points: a row that details the one above.
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent;
        self
    }

    /// Senses clicks, highlights on hover, and reads as a button.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// Name and value muted: a zero, nothing to see.
    pub fn dimmed(mut self, dimmed: bool) -> Self {
        self.dimmed = dimmed;
        self
    }

    /// A small mark before the name, painted by the app in an 11-point square in the muted
    /// text color (where the figure comes from).
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }
}

impl egui::Widget for MetricRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let label_color = if self.dimmed { kit.text_muted } else { kit.text_secondary };
        let label = ui.painter().layout_no_wrap(self.label.to_owned(), kit.font(0.0), label_color);
        let color = if self.dimmed { kit.text_muted } else { self.color.unwrap_or(kit.text) };
        let value = ui.painter().layout_no_wrap(self.value.to_owned(), kit.medium_font(0.0), color);
        let trend = self.trend.map(|(trend, text)| {
            let tone = self.trend_tone.unwrap_or_else(|| trend.tone(&kit));
            (trend, ui.painter().layout_no_wrap(text.to_owned(), kit.medium_font(-1.5), tone.fg), tone.fg)
        });
        let height = label.size().y.max(value.size().y) + 6.0;
        let sense = if self.clickable { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), sense);
        if ui.is_rect_visible(rect) {
            if self.clickable && response.hovered() {
                ui.painter().rect_filled(rect.expand2(vec2(6.0, 0.0)), CornerRadius::same(kit.radii.small), kit.raised);
            }
            let mut x = rect.left() + self.indent;
            if let Some(AssertUnwindSafe(icon)) = self.icon {
                icon(ui.painter(), Rect::from_center_size(pos2(x + 5.5, rect.center().y), egui::Vec2::splat(11.0)), kit.text_muted);
                x += 11.0 + 5.0;
            }
            ui.painter().galley(pos2(x, rect.center().y - label.size().y / 2.0), label, label_color);
            let mut right = rect.right() - value.size().x;
            ui.painter().galley(pos2(right, rect.center().y - value.size().y / 2.0), value, color);
            if let Some((trend, galley, fg)) = trend {
                right -= 6.0 + galley.size().x;
                ui.painter().galley(pos2(right, rect.center().y - galley.size().y / 2.0), galley, fg);
                if let Some(up) = trend.up() {
                    right -= 10.0;
                    glyph::trend(ui.painter(), Rect::from_center_size(pos2(right + 4.0, rect.center().y), egui::Vec2::splat(8.0)), up, fg);
                }
            }
        }
        let name = match self.trend {
            Some((trend, text)) => format!("{}: {} ({})", self.label, self.value, trend.spoken(text, self.trend_name)),
            None => format!("{}: {}", self.label, self.value),
        };
        if self.clickable {
            focus_ring_at(ui, &kit, response.has_focus(), rect.expand2(vec2(6.0, 0.0)), kit.radii.small);
        }
        let role = if self.clickable { Role::Button } else { Role::Label };
        response.widget_info(|| WidgetInfo::labeled(role, ui.is_enabled(), &name));
        if self.clickable { response.on_hover_cursor(CursorIcon::PointingHand) } else { response }
    }
}
