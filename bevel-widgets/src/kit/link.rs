//! A link: text in the accent that runs an action.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, CursorIcon, Painter, Rangef, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{Kit, Tone, focus_ring};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// Text in the accent that reads as a link ("Show in the table", "Open in GitLab"): underlined
/// on hover, a focus ring from the keyboard, a pointing hand. Like every control of the kit it
/// runs nothing: the app reads `clicked()`. Screen readers hear a link.
///
/// [`Link::icon`] paints a small sign after the text (an arrow leaving the window);
/// [`Link::small`] sets it in the caption size, beside muted text, and [`Link::medium`] in the
/// medium weight, for one that heads a row. [`Link::tone`] colors it by meaning instead of the
/// accent (a count that is too high). [`Link::truncate`] ends it in "…" at the width available.
///
/// ```ignore
/// if ui.add(Link::new("Show in the table")).clicked() { /* … */ }
/// if ui.add(Link::new("14 behind").tone(kit.tones.danger)).clicked() { /* … */ }
/// ```
pub struct Link<'a> {
    text: &'a str,
    icon: Option<PaintIcon<'a>>,
    small: bool,
    medium: bool,
    tone: Option<Tone>,
    truncate: bool,
}

impl<'a> Link<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, icon: None, small: false, medium: false, tone: None, truncate: false }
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

    /// The kit's medium weight: a link that heads a row or a card.
    pub fn medium(mut self) -> Self {
        self.medium = true;
        self
    }

    /// The tone's foreground instead of the accent: a link whose text is a warning or a state.
    pub fn tone(mut self, tone: impl Into<Tone>) -> Self {
        self.tone = Some(tone.into());
        self
    }

    /// Keeps it on one line within the width available, ending in "…" when the text is longer.
    /// Its accessible name stays whole, and the response's `intrinsic_size` is the size it would
    /// take uncut: wider than its `rect`, the app knows to show the rest in a tooltip.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }
}

impl Widget for Link<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let delta = if self.small { -1.5 } else { 0.0 };
        let font = if self.medium { kit.medium_font(delta) } else { kit.font(delta) };
        let mut galley = ui.painter().layout_no_wrap(self.text.to_owned(), font.clone(), Color32::PLACEHOLDER);
        let whole = galley.size();
        let icon_side = (whole.y * 0.75).round();
        let icon_width = if self.icon.is_some() { icon_side + 4.0 } else { 0.0 };
        let room = (ui.available_width() - icon_width).max(0.0);
        if self.truncate && whole.x > room {
            let mut job = LayoutJob::single_section(self.text.to_owned(), TextFormat::simple(font, Color32::PLACEHOLDER));
            job.wrap = TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
            galley = ui.painter().layout_job(job);
        }
        let text_size = galley.size();
        let (rect, mut response) = ui.allocate_exact_size(vec2(text_size.x + icon_width, text_size.y), Sense::click());
        response.set_intrinsic_size(vec2(whole.x + icon_width, whole.y));
        response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), self.text));
        if ui.is_rect_visible(rect) {
            let color = if ui.is_enabled() { self.tone.map_or(kit.accent, |tone| tone.fg) } else { kit.text_muted };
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

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable as _};

    const LONG: &str = "feat(api): expose the shipments of a partner over GraphQL, with their history";

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(520.0, 200.0)).build_ui_state(ui, state);
        h.run();
        h
    }

    #[test]
    fn a_truncated_link_keeps_to_the_width_and_its_whole_name() {
        let mut h = harness((Rect::NOTHING, Vec2::ZERO, 0usize), |ui, (rect, whole, clicks)| {
            ui.set_max_width(160.0);
            let response = ui.add(Link::new(LONG).icon(super::super::glyph::external).truncate());
            (*rect, *whole) = (response.rect, response.intrinsic_size().unwrap());
            *clicks += usize::from(response.clicked());
        });
        h.get_by_label(LONG).click();
        h.run();
        let (rect, whole, clicks) = *h.state();
        assert!(rect.width() <= 160.0, "{} points wide", rect.width());
        assert!(whole.x > 300.0, "the uncut width is told: {}", whole.x);
        assert_eq!(clicks, 1);
    }

    #[test]
    fn a_short_link_takes_its_text_truncated_or_not() {
        let h = harness([0.0f32; 2], |ui, widths| {
            widths[0] = ui.add(Link::new("Open")).rect.width();
            widths[1] = ui.add(Link::new("Open").truncate()).rect.width();
        });
        assert_eq!(h.state()[0], h.state()[1]);
    }

    #[test]
    fn a_link_takes_a_tone_and_greys_out_disabled() {
        let ctx = egui::Context::default();
        let kit = Kit::get(&ctx);
        let mut output = egui::FullOutput::default();
        for _ in 0..2 {
            output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.add(Link::new("Open"));
                ui.add(Link::new("14 behind").tone(kit.tones.danger));
                ui.add_enabled(false, Link::new("Off").tone(kit.tones.danger));
            });
            output.textures_delta.clear();
        }
        let colors: Vec<Color32> = output
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(text) => Some(text.fallback_color),
                _ => None,
            })
            .collect();
        assert_eq!(colors[..2], [kit.accent, kit.tones.danger.fg]);
        assert_ne!(colors[2], kit.tones.danger.fg);
    }
}
