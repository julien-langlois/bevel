//! Themes made from well-known colour schemes (feature `schemes`, crate `bevel-schemes`).
//!
//! A scheme's background and its foreground give the surfaces (a little darker for the
//! chrome, a little lighter for raised panels, on a dark scheme; the reverse on a light one),
//! so the theme keeps the scheme's ground. Its blue (`base0D`) is the accent. Each status
//! tone takes the scheme's accent nearest in hue (a red slot is not always red: Tokyo
//! Night's is lavender), or a colour of that hue in the scheme's lightness and
//! colourfulness when it has none.
//!
//! Then every colour drawn as text (the three text colours, the accent, each tone's text)
//! is made lighter or darker, its hue and colourfulness kept, until it reads at WCAG AA on
//! every surface it may lie on, the selection included; white text on the accent fill too.
//! Most published palettes need it somewhere: comments and some accents are made for code,
//! not for small text on panels. The scheme's own colours are never changed:
//! `bevel-schemes` keeps them as published.

use bevel_schemes::{Rgb, Scheme, Variant};
use egui::Color32;

use crate::contrast::{AA, from_oklch, mix, oklch, over, readable_hue};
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
        // Each colour keeps its hue and its colourfulness, made lighter or darker until it
        // reads: a comment stays the scheme's blue-grey, a green stays green.
        let text = readable_hue(fg, &grounds, AA);
        let text_secondary = readable_hue(color(scheme.foreground_alt()), &grounds, AA);
        let text_muted = readable_hue(color(scheme.comment()), &grounds, AA);
        let accent = readable_hue(hue, &grounds, AA);
        // White button text on it.
        let accent_fill = readable_hue(hue, &[Color32::WHITE], AA);

        let palette = Palette {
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
        };
        let mode = if dark { Mode::Dark } else { Mode::Light };
        // The tones are made by `Theme::tone`, from the scheme's accents chosen by hue: a
        // scheme's red slot is not always red (Tokyo Night's is lavender).
        let shell = Theme { mode, palette, ..base };
        let accents = &scheme.base[8..];
        let tone = |target: f32| shell.tone(by_hue(accents, target));
        let gray = {
            let hue = color(scheme.foreground_alt());
            let bg = if dark { tint(fg, 15) } else { mix(panel, fg, 0.08) };
            let mut on: Vec<Color32> = lists.iter().map(|&s| over(bg, s)).collect();
            on.extend(lists);
            Tone { bg, fg: readable_hue(hue, &on, AA) }
        };
        let tones = Tones {
            green: tone(GREEN),
            purple: tone(PURPLE),
            red: tone(RED),
            amber: tone(AMBER),
            teal: tone(TEAL),
            gray,
            blue: tone(BLUE),
            orange: tone(ORANGE),
        };

        Theme { tones, ..shell }
    }
}

// Where each tone sits on the OKLCH hue wheel, in degrees.
const RED: f32 = 25.0;
const ORANGE: f32 = 55.0;
const AMBER: f32 = 85.0;
const GREEN: f32 = 140.0;
const TEAL: f32 = 190.0;
const BLUE: f32 = 250.0;
const PURPLE: f32 = 305.0;

/// How far from a tone's hue an accent may be and still stand for it.
const NEAR: f32 = 30.0;

/// The accent of `accents` closest in hue to `target` (greys left out); when none is near
/// enough, a colour of that hue as light and as colourful as the scheme's accents.
fn by_hue(accents: &[Rgb], target: f32) -> Color32 {
    let distance = |h: f32| {
        let d = (h - target).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    let colours: Vec<(Color32, f32, f32, f32)> = accents
        .iter()
        .map(|&rgb| {
            let c = color(rgb);
            let (l, chroma, h) = oklch(c);
            (c, l, chroma, h)
        })
        .filter(|&(_, _, chroma, _)| chroma >= 0.04)
        .collect();
    let nearest = colours.iter().min_by(|a, b| distance(a.3).total_cmp(&distance(b.3)));
    match nearest {
        Some(&(c, _, _, h)) if distance(h) <= NEAR => c,
        _ => {
            let n = colours.len().max(1) as f32;
            let l = colours.iter().map(|c| c.1).sum::<f32>() / n;
            let chroma = colours.iter().map(|c| c.2).sum::<f32>() / n;
            from_oklch(if colours.is_empty() { 0.7 } else { l }, if colours.is_empty() { 0.12 } else { chroma }, target)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::hue;

    #[test]
    fn every_tone_has_its_hue_and_stays_a_colour() {
        for scheme in bevel_schemes::ALL {
            let t = Theme::from_scheme(scheme).tones;
            for (name, tone, target) in [
                ("red", t.red, RED),
                ("orange", t.orange, ORANGE),
                ("amber", t.amber, AMBER),
                ("green", t.green, GREEN),
                ("teal", t.teal, TEAL),
                ("blue", t.blue, BLUE),
                ("purple", t.purple, PURPLE),
            ] {
                let (h, chroma) = hue(tone.fg);
                let d = (h - target).rem_euclid(360.0);
                assert!(d.min(360.0 - d) <= NEAR + 8.0, "{} {name}: hue {h:.0}, wants {target}", scheme.name);
                assert!(chroma >= 0.04, "{} {name}: chroma {chroma:.3}, greyed", scheme.name);
            }
        }
    }
}
