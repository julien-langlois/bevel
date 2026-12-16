//! WCAG contrast between colours, and how far to move a colour so it reads.
//!
//! What `Theme::from_scheme` uses to make a palette read at AA; apps use it for colours of
//! their own (a configured label colour, a chart's series) drawn on the theme's surfaces.

use egui::Color32;

/// WCAG AA for normal-size text: 4.5:1.
pub const AA: f32 = 4.5;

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
    fn a_tint_over_a_surface_is_composited() {
        let tint = Color32::from_rgba_unmultiplied(255, 255, 255, 128);
        assert_eq!(over(tint, Color32::BLACK), Color32::from_rgb(128, 128, 128));
    }
}
