//! Themes made from well-known colour schemes (feature `schemes`, crate `bevel-schemes`).
//!
//! A scheme's background and its foreground give the surfaces (a little darker for the
//! chrome, a little lighter for raised panels, on a dark scheme; the reverse on a light one),
//! so the theme keeps the scheme's ground. Its blue is the accent and its accents the status
//! tones. Then every colour drawn as text (the three text colours, the accent, each tone's
//! text) is moved toward the text colour, in small steps, until it reads at WCAG AA on every
//! surface it may lie on, the selection included; white text on the accent fill too. Most
//! published palettes need it somewhere: comments and some accents are made for code, not
//! for small text on panels. The scheme's own colours are never changed: `bevel-schemes`
//! keeps them as published.

use bevel_schemes::{Rgb, Scheme, Variant};
use egui::Color32;

use crate::contrast::{AA, mix, over, readable};
use crate::{Mode, Palette, Theme, Tone, Tones};

fn color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

fn tint(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

impl Theme {
    /// The theme of `scheme`: its ground and hues, with every text and badge colour moved
    /// until it reads at WCAG AA (4.5:1). Radii, spacing and text size are bevel's own.
    ///
    /// ```
    /// let theme = bevel_theme::Theme::from_scheme(&bevel_schemes::DRACULA);
    /// assert_eq!(theme.mode, bevel_theme::Mode::Dark);
    /// assert_eq!(theme.palette.content, egui::Color32::from_rgb(0x28, 0x2a, 0x36));
    /// ```
    pub fn from_scheme(scheme: &Scheme) -> Self {
        let dark = scheme.variant == Variant::Dark;
        let base = if dark { Theme::dark() } else { Theme::light() };
        let bg = color(scheme.background());
        let fg = color(scheme.foreground());
        let hue = color(scheme.blue());

        // The surfaces, from the ground toward the text (lighter on a dark scheme), or
        // toward black (the chrome, the fields) and white (panels on a light one).
        let (chrome, rail, panel, raised, input, border, border_soft) = if dark {
            (
                mix(bg, Color32::BLACK, 0.2),
                mix(bg, fg, 0.015),
                mix(bg, fg, 0.04),
                mix(bg, fg, 0.08),
                mix(bg, Color32::BLACK, 0.1),
                mix(bg, fg, 0.12),
                mix(bg, fg, 0.08),
            )
        } else {
            let white = mix(bg, Color32::WHITE, 0.6);
            (mix(bg, fg, 0.06), mix(bg, fg, 0.015), white, white, mix(bg, fg, 0.01), mix(bg, fg, 0.12), mix(bg, fg, 0.05))
        };
        let content = bg;
        let selection = tint(hue, if dark { 28 } else { 23 });
        let rail_active = if dark { mix(raised, hue, 0.18) } else { mix(bg, hue, 0.12) };

        // Text is drawn on every surface, and on the selection over the ones lists lie on.
        let surfaces = [chrome, rail, panel, content, raised, input, rail_active];
        let lists = [content, panel, raised];
        let mut grounds = surfaces.to_vec();
        grounds.extend(lists.iter().map(|&s| over(selection, s)));
        let extreme = if dark { Color32::WHITE } else { Color32::BLACK };
        let text = readable(fg, &grounds, extreme, AA);
        let text_secondary = readable(color(scheme.foreground_alt()), &grounds, text, AA);
        let text_muted = readable(color(scheme.comment()), &grounds, text, AA);
        let accent = readable(hue, &grounds, text, AA);
        // White button text on it.
        let accent_fill = readable(hue, &[Color32::WHITE], Color32::BLACK, AA);

        // A tone: a tint of its hue under its text (opaque and pale on a light scheme), the
        // text readable on the tint over each surface and on the bare surfaces.
        let tone = |hue: Color32, alpha: u8| {
            let tone_bg = if dark { tint(hue, alpha) } else { mix(panel, hue, 0.14) };
            let mut on: Vec<Color32> = lists.iter().map(|&s| over(tone_bg, s)).collect();
            on.extend(lists);
            Tone { bg: tone_bg, fg: readable(hue, &on, text, AA) }
        };
        let gray = if dark {
            let bg = tint(fg, 15);
            let mut on: Vec<Color32> = lists.iter().map(|&s| over(bg, s)).collect();
            on.extend(lists);
            Tone { bg, fg: readable(color(scheme.foreground_alt()), &on, text, AA) }
        } else {
            tone(color(scheme.foreground_alt()), 0)
        };

        Theme {
            mode: if dark { Mode::Dark } else { Mode::Light },
            palette: Palette {
                chrome,
                rail,
                panel,
                content,
                raised,
                input,
                border,
                border_soft,
                text,
                text_secondary,
                text_muted,
                accent,
                accent_fill,
                selection,
                rail_active,
            },
            tones: Tones {
                green: tone(color(scheme.green()), 41),
                purple: tone(color(scheme.purple()), 46),
                red: tone(color(scheme.red()), 41),
                amber: tone(color(scheme.yellow()), 41),
                teal: tone(color(scheme.cyan()), 38),
                gray,
                blue: tone(hue, 41),
                orange: tone(color(scheme.orange()), 41),
            },
            ..base
        }
    }
}
