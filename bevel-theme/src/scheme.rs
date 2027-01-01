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

use crate::contrast::{AA, apart, from_oklch, mix, oklch, over, readable_hue};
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
        let targets = [RED, ORANGE, AMBER, GREEN, TEAL, BLUE, PURPLE];
        let mut hues = by_hue(&scheme.base[8..], targets);
        // Two accents close in hue may meet once made readable (Nord's frost blues, for
        // teal and blue): the one farther from its own hue is then made at that hue.
        for _ in 0..targets.len() {
            let made = hues.map(|h| shell.tone(h).fg);
            let close = (0..hues.len()).flat_map(|i| (i + 1..hues.len()).map(move |j| (i, j))).find(|&(i, j)| apart(made[i], made[j]) < DISTINCT);
            let Some((i, j)) = close else { break };
            let off = |k: usize| off_hue(hues[k], targets[k]);
            let k = if off(i) >= off(j) { i } else { j };
            let (l, chroma, _) = oklch(hues[k]);
            hues[k] = from_oklch(l, chroma, targets[k]);
        }
        let [red, orange, amber, green, teal, blue, purple] = hues;
        let tone = |hue: Color32| shell.tone(hue);
        let gray = {
            let hue = color(scheme.foreground_alt());
            let bg = if dark { tint(fg, 15) } else { mix(panel, fg, 0.08) };
            let mut on: Vec<Color32> = lists.iter().map(|&s| over(bg, s)).collect();
            on.extend(lists);
            Tone { bg, fg: readable_hue(hue, &on, AA) }
        };
        let tones = Tones {
            green: tone(green),
            purple: tone(purple),
            red: tone(red),
            amber: tone(amber),
            teal: tone(teal),
            gray,
            blue: tone(blue),
            orange: tone(orange),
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

/// How far apart (OKLab) two tones' texts must be to tell them apart in a chart.
const DISTINCT: f32 = 0.04;

/// How far `colour` is from the hue `target`, in degrees.
fn off_hue(colour: Color32, target: f32) -> f32 {
    let d = (oklch(colour).2 - target).rem_euclid(360.0);
    d.min(360.0 - d)
}

/// How far from a tone's hue an accent may be and still stand for it.
const NEAR: f32 = 30.0;

/// For each of `targets` (hues in degrees), an accent of `accents` near it in hue (greys
/// left out), each accent standing for one tone at most: the closest pairs are matched
/// first, so two tones never share a colour (Dracula's orange is near both amber and
/// orange: it goes to orange). A tone left without one gets a colour of its hue, as light
/// and as colourful as the scheme's accents.
fn by_hue<const N: usize>(accents: &[Rgb], targets: [f32; N]) -> [Color32; N] {
    let colours: Vec<(Color32, f32, f32, f32)> = accents
        .iter()
        .map(|&rgb| {
            let c = color(rgb);
            let (l, chroma, h) = oklch(c);
            (c, l, chroma, h)
        })
        .filter(|&(_, _, chroma, _)| chroma >= 0.04)
        .collect();
    let mut pairs: Vec<(f32, usize, usize)> = targets
        .iter()
        .enumerate()
        .flat_map(|(t, &target)| colours.iter().enumerate().map(move |(c, colour)| (off_hue(colour.0, target), t, c)))
        .filter(|&(d, _, _)| d <= NEAR)
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut chosen: [Option<Color32>; N] = [None; N];
    let mut used = vec![false; colours.len()];
    for (_, t, c) in pairs {
        if chosen[t].is_none() && !used[c] {
            chosen[t] = Some(colours[c].0);
            used[c] = true;
        }
    }
    let n = colours.len().max(1) as f32;
    let (l, chroma) =
        if colours.is_empty() { (0.7, 0.12) } else { (colours.iter().map(|c| c.1).sum::<f32>() / n, colours.iter().map(|c| c.2).sum::<f32>() / n) };
    std::array::from_fn(|t| chosen[t].unwrap_or_else(|| from_oklch(l, chroma, targets[t])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::{apart, hue};

    #[test]
    fn no_two_tones_share_a_colour() {
        let mut themes = vec![("Dark", Theme::dark()), ("Light", Theme::light())];
        themes.extend(bevel_schemes::ALL.iter().map(|s| (s.name, Theme::from_scheme(s))));
        for (name, theme) in themes {
            let t = theme.tones;
            let tones = [
                ("red", t.red),
                ("orange", t.orange),
                ("amber", t.amber),
                ("green", t.green),
                ("teal", t.teal),
                ("blue", t.blue),
                ("purple", t.purple),
                ("gray", t.gray),
            ];
            for (i, (a, ta)) in tones.iter().enumerate() {
                for (b, tb) in &tones[i + 1..] {
                    let d = apart(ta.fg, tb.fg);
                    assert!(d >= DISTINCT, "{name}: {a} and {b} are {d:.3} apart");
                }
            }
        }
    }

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
