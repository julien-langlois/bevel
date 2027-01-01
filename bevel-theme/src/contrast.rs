//! WCAG contrast between colours, and how far to move a colour so it reads.
//!
//! What `Theme::from_scheme` uses to make a palette read at AA. For an app's own colours
//! (a configured label colour, a chart's series), [`Theme::readable`](crate::Theme::readable),
//! [`Theme::mark`](crate::Theme::mark), [`Theme::tone`](crate::Theme::tone) and
//! [`Theme::text_on`](crate::Theme::text_on) do it against the theme's own surfaces.

use egui::Color32;

/// WCAG AA for normal-size text: 4.5:1.
pub const AA: f32 = 4.5;

/// WCAG AA for what is not text but must be seen (a chart's bar, a status dot, a focus
/// ring): 3:1.
pub const NON_TEXT: f32 = 3.0;

/// The WCAG relative luminance of an opaque colour (its alpha is ignored).
pub fn luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

/// The contrast ratio between two opaque colours, from 1 (same) to 21 (black on white).
pub fn ratio(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `over`, a colour that may be translucent, composited on the opaque `under`.
pub fn over(over: Color32, under: Color32) -> Color32 {
    let [r, g, b, a] = over.to_srgba_unmultiplied();
    let a = f32::from(a) / 255.0;
    let mix = |o: u8, u: u8| (f32::from(o) * a + f32::from(u) * (1.0 - a)).round() as u8;
    Color32::from_rgb(mix(r, under.r()), mix(g, under.g()), mix(b, under.b()))
}

/// `t` of the way from `a` to `b` (0: `a`, 1: `b`), both opaque.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// `fg`, moved toward `toward` in 5 % steps until it reads at `min` on every one of
/// `backgrounds`: as close to its own hue as legibility allows. `toward` itself when no
/// step reads, so pick one that does (the text colour, white or black).
pub fn readable(fg: Color32, backgrounds: &[Color32], toward: Color32, min: f32) -> Color32 {
    let reads = |c: Color32| backgrounds.iter().all(|&bg| ratio(c, bg) >= min);
    (0..=20).map(|step| mix(fg, toward, step as f32 * 0.05)).find(|&c| reads(c)).unwrap_or(toward)
}

/// `fg` with its hue and as much of its colourfulness as the screen can show, made lighter
/// or darker until it reads at `min` on every one of `backgrounds`: of the two, the one
/// that changes it least. Unlike [`readable`], which mixes in another colour and so greys
/// it, a green stays a clear green. `fg` itself when it already reads; when nothing reads
/// on all of them, white or black, whichever reads best on the worst of them.
pub fn readable_hue(fg: Color32, backgrounds: &[Color32], min: f32) -> Color32 {
    let fg = Color32::from_rgb(fg.r(), fg.g(), fg.b());
    let worst = |c: Color32| backgrounds.iter().map(|&bg| ratio(c, bg)).fold(f32::MAX, f32::min);
    if backgrounds.is_empty() || worst(fg) >= min {
        return fg;
    }
    let (l, c, h) = oklch(fg);
    // The first step that reads, going one way: how far it went, and the colour.
    let search = |delta: f32| {
        (1..=200).map(|k| l + delta * k as f32).take_while(|step| (0.0..=1.0).contains(step)).find_map(|step| {
            let candidate = from_oklch(step, c, h);
            (worst(candidate) >= min).then_some(((step - l).abs(), candidate))
        })
    };
    match (search(0.005), search(-0.005)) {
        (Some(up), Some(down)) => {
            if up.0 <= down.0 {
                up.1
            } else {
                down.1
            }
        }
        (Some((_, found)), None) | (None, Some((_, found))) => found,
        (None, None) => {
            if worst(Color32::WHITE) >= worst(Color32::BLACK) {
                Color32::WHITE
            } else {
                Color32::BLACK
            }
        }
    }
}

/// How far apart two colours look, in OKLab: 0 for the same, about 0.02 for the least
/// difference an eye catches; 0.04 tells two series of a chart apart.
pub fn apart(a: Color32, b: Color32) -> f32 {
    let (la, ca, ha) = oklch(a);
    let (lb, cb, hb) = oklch(b);
    let (a1, b1) = (ca * ha.to_radians().cos(), ca * ha.to_radians().sin());
    let (a2, b2) = (cb * hb.to_radians().cos(), cb * hb.to_radians().sin());
    ((la - lb).powi(2) + (a1 - a2).powi(2) + (b1 - b2).powi(2)).sqrt()
}

/// The OKLCH hue of `c` in degrees (0–360), and its chroma (0 for a grey).
pub fn hue(c: Color32) -> (f32, f32) {
    let (_, chroma, h) = oklch(c);
    (h, chroma)
}

fn linear(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encode(v: f32) -> u8 {
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Lightness (0–1), chroma and hue (degrees) of an sRGB colour, in Björn Ottosson's OKLCH.
pub(crate) fn oklch(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (linear(c.r()), linear(c.g()), linear(c.b()));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let lightness = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    (lightness, a.hypot(bb), bb.atan2(a).to_degrees().rem_euclid(360.0))
}

/// Linear sRGB of an OKLCH colour, possibly outside 0–1 (out of the screen's gamut).
fn linear_of(l: f32, c: f32, h: f32) -> [f32; 3] {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_,
        -1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_,
        -0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_,
    ]
}

/// The OKLCH colour as sRGB, its chroma reduced just enough to fit on screen (the hue and
/// the lightness are kept).
pub(crate) fn from_oklch(l: f32, c: f32, h: f32) -> Color32 {
    let fits = |c: f32| linear_of(l, c, h).iter().all(|v| (-0.0005..=1.0005).contains(v));
    let chroma = if fits(c) {
        c
    } else {
        let (mut lo, mut hi) = (0.0, c);
        for _ in 0..16 {
            let mid = (lo + hi) / 2.0;
            if fits(mid) { lo = mid } else { hi = mid }
        }
        lo
    };
    let [r, g, b] = linear_of(l, chroma, h);
    Color32::from_rgb(encode(r), encode(g), encode(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_twenty_one_to_one() {
        assert!((ratio(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((ratio(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_colour_that_reads_is_kept_and_one_that_doesn_t_is_moved_just_enough() {
        let bg = Color32::from_rgb(0x28, 0x2a, 0x36);
        let fine = Color32::from_rgb(0xf8, 0xf8, 0xf2);
        assert_eq!(readable(fine, &[bg], Color32::WHITE, AA), fine);
        let comment = Color32::from_rgb(0x62, 0x72, 0xa4);
        let moved = readable(comment, &[bg], fine, AA);
        assert!(ratio(moved, bg) >= AA);
        assert!(ratio(mix(comment, fine, 0.0), bg) < AA);
        assert_ne!(moved, fine, "moved part of the way, not all");
    }

    #[test]
    fn oklch_goes_there_and_back() {
        for c in [0x859900, 0x268bd2, 0xdc322f, 0xffffff, 0x000000, 0x7f7f7f, 0xbd93f9] {
            let c = Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
            let (l, chroma, h) = oklch(c);
            let back = from_oklch(l, chroma, h);
            let close = |a: u8, b: u8| a.abs_diff(b) <= 1;
            assert!(close(c.r(), back.r()) && close(c.g(), back.g()) && close(c.b(), back.b()), "{c:?} → {back:?}");
        }
    }

    #[test]
    fn readable_hue_keeps_a_green_green() {
        // Solarized's green on its cream: 2.9:1 as published.
        let cream = Color32::from_rgb(0xfd, 0xf6, 0xe3);
        let green = Color32::from_rgb(0x85, 0x99, 0x00);
        let made = readable_hue(green, &[cream], AA);
        assert!(ratio(made, cream) >= AA);
        let (h0, c0) = hue(green);
        let (h1, c1) = hue(made);
        assert!((h0 - h1).abs() < 4.0, "hue {h0} → {h1}");
        assert!(c1 > c0 * 0.6, "chroma {c0} → {c1}: still a colour, not a grey");
        // Mixing toward a dark text, the old way, greys it far more.
        let mixed = readable(green, &[cream], Color32::from_rgb(0x07, 0x36, 0x42), AA);
        assert!(hue(mixed).1 < c1);
    }

    #[test]
    fn readable_hue_goes_lighter_on_dark_grounds() {
        let ground = Color32::from_rgb(0x28, 0x2a, 0x36);
        let comment = Color32::from_rgb(0x62, 0x72, 0xa4);
        let made = readable_hue(comment, &[ground], AA);
        assert!(ratio(made, ground) >= AA);
        assert!(luminance(made) > luminance(comment));
    }

    #[test]
    fn readable_hue_finds_the_way_that_reads_on_every_ground() {
        // Mostly just below mid-grey, one just above: black reads on all four, white fails
        // on the brighter one. Their mean alone would have sent the search toward white.
        let grey = |v: u8| Color32::from_gray(v);
        let grounds = [grey(0x75), grey(0x75), grey(0x75), grey(0x77)];
        let made = readable_hue(grey(0x60), &grounds, AA);
        for g in grounds {
            assert!(ratio(made, g) >= AA, "{made:?} on {g:?}: {:.2}", ratio(made, g));
        }
    }

    #[test]
    fn readable_hue_falls_back_to_the_extreme_that_reads_best() {
        // Nothing reads at 7:1 on both black and white (a mid grey peaks at 4.58:1).
        let made = readable_hue(Color32::from_rgb(0x80, 0x40, 0x40), &[Color32::BLACK, Color32::WHITE], 7.0);
        assert!(made == Color32::WHITE || made == Color32::BLACK);
    }

    #[test]
    fn a_tint_over_a_surface_is_composited() {
        let tint = Color32::from_rgba_unmultiplied(255, 255, 255, 128);
        assert_eq!(over(tint, Color32::BLACK), Color32::from_rgb(128, 128, 128));
    }
}
