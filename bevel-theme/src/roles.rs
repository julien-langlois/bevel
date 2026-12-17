//! An app's own colours on the theme: as text, as marks, as badges, and what text goes on
//! a fill. Each keeps the colour's hue and reads at WCAG AA on the theme's surfaces, so an
//! app never needs a contrast check of its own.

use egui::Color32;

use crate::contrast::{AA, NON_TEXT, mix, over, readable_hue};
use crate::{Mode, Theme, Tone};

/// How opaque a tone's tint is on a dark theme, as the theme's own tones.
const TINT: u8 = 41;

impl Theme {
    /// Every ground text may lie on: the surfaces, the selected rail item, and the
    /// selection over the surfaces lists and tables lie on.
    pub fn text_grounds(&self) -> [Color32; 10] {
        let p = &self.palette;
        [
            p.chrome,
            p.rail,
            p.panel,
            p.content,
            p.raised,
            p.input,
            p.rail_active,
            over(p.selection, p.content),
            over(p.selection, p.panel),
            over(p.selection, p.raised),
        ]
    }

    /// `color` as text (a configured label colour, a link of its own): its hue, made lighter
    /// or darker until it reads at AA (4.5:1) on every one of [`Theme::text_grounds`].
    ///
    /// ```
    /// use bevel_theme::{Theme, contrast};
    /// let theme = Theme::light();
    /// let yellow = theme.readable(egui::Color32::from_rgb(0xff, 0xd7, 0x00));
    /// assert!(contrast::ratio(yellow, theme.palette.content) >= contrast::AA);
    /// ```
    pub fn readable(&self, color: Color32) -> Color32 {
        readable_hue(color, &self.text_grounds(), AA)
    }

    /// `color` as a mark that must be seen, not read (a chart's bar or line, a status dot,
    /// a progress fill): its hue at 3:1 on the content, panel and raised surfaces.
    pub fn mark(&self, color: Color32) -> Color32 {
        let p = &self.palette;
        readable_hue(color, &[p.content, p.panel, p.raised], NON_TEXT)
    }

    /// A badge in `hue`, made as the theme's own [`Tones`](crate::Tones): a tint of it
    /// under it on a dark theme, a pale opaque wash on a light one; the text reads at AA on
    /// the badge over the content, panel and raised surfaces, and on those surfaces bare.
    pub fn tone(&self, hue: Color32) -> Tone {
        let p = &self.palette;
        let hue = Color32::from_rgb(hue.r(), hue.g(), hue.b());
        let bg = match self.mode {
            Mode::Dark => Color32::from_rgba_unmultiplied(hue.r(), hue.g(), hue.b(), TINT),
            Mode::Light => mix(p.panel, hue, 0.14),
        };
        let lists = [p.content, p.panel, p.raised];
        let mut grounds: Vec<Color32> = lists.iter().map(|&s| over(bg, s)).collect();
        grounds.extend(lists);
        Tone { bg, fg: readable_hue(hue, &grounds, AA) }
    }

    /// The text to write on an opaque `fill` the theme did not choose (a GitLab label's
    /// colour, a user's avatar colour): the theme's text colour when it reads at AA, else
    /// white or black, whichever reads better.
    pub fn text_on(&self, fill: Color32) -> Color32 {
        let fill = Color32::from_rgb(fill.r(), fill.g(), fill.b());
        let text = self.palette.text;
        if crate::contrast::ratio(text, fill) >= AA {
            return text;
        }
        let (white, black) = (Color32::WHITE, Color32::BLACK);
        if crate::contrast::ratio(white, fill) >= crate::contrast::ratio(black, fill) { white } else { black }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::ratio;

    /// Twelve hues round the wheel, bright and dark, and greys.
    fn samples() -> Vec<Color32> {
        let mut out = Vec::new();
        for h in (0..360).step_by(30) {
            let c = egui::ecolor::Hsva::new(h as f32 / 360.0, 0.75, 0.95, 1.0);
            out.push(Color32::from(c));
            let d = egui::ecolor::Hsva::new(h as f32 / 360.0, 0.9, 0.35, 1.0);
            out.push(Color32::from(d));
        }
        out.extend([Color32::WHITE, Color32::BLACK, Color32::from_gray(128)]);
        out
    }

    fn themes() -> Vec<Theme> {
        #[allow(unused_mut)]
        let mut all = vec![Theme::dark(), Theme::light()];
        #[cfg(feature = "schemes")]
        all.extend(bevel_schemes::ALL.iter().map(Theme::from_scheme));
        all
    }

    #[test]
    fn any_colour_reads_as_text_as_a_mark_and_as_a_badge_on_every_theme() {
        for theme in themes() {
            let p = theme.palette;
            for c in samples() {
                let text = theme.readable(c);
                for g in theme.text_grounds() {
                    assert!(ratio(text, g) >= AA, "{c:?} as text: {:.2}", ratio(text, g));
                }
                let mark = theme.mark(c);
                for g in [p.content, p.panel, p.raised] {
                    assert!(ratio(mark, g) >= NON_TEXT, "{c:?} as a mark: {:.2}", ratio(mark, g));
                }
                let tone = theme.tone(c);
                for g in [p.content, p.panel, p.raised] {
                    assert!(ratio(tone.fg, over(tone.bg, g)) >= AA, "{c:?} as a badge");
                    assert!(ratio(tone.fg, g) >= AA, "{c:?} as a badge's text bare");
                }
                let on = theme.text_on(c);
                assert!(ratio(on, c) >= 4.5 || ratio(on, c) >= ratio(Color32::WHITE, c).max(ratio(Color32::BLACK, c)) - 0.01);
            }
        }
    }

    #[test]
    fn a_colour_that_already_reads_is_kept() {
        let theme = Theme::dark();
        assert_eq!(theme.readable(theme.palette.text), theme.palette.text);
        assert_eq!(theme.tone(Color32::from_rgb(0x6f, 0xdc, 0x8c)).fg, Color32::from_rgb(0x6f, 0xdc, 0x8c));
    }
}
