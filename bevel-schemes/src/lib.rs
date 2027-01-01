//! Well-known colour schemes (Tokyo Night, Catppuccin, Nord, Dracula, Gruvbox, Rosé Pine,
//! One Dark, Solarized…) as their published [base16] palettes, verbatim.
//!
//! The crate holds data only: no dependency, no drawing. Each [`Scheme`] keeps the sixteen
//! colours its authors published, unchanged, so they can be checked against the source; it
//! is up to the app to map them onto its own roles. `bevel-theme` does so with
//! `Theme::from_scheme` (feature `schemes`), which also moves text and badge colours until
//! they read at WCAG AA, as several of these palettes don't as published.
//!
//! The palettes come from [tinted-theming/schemes] (MIT); each scheme names its author and
//! the project it follows.
//!
//! ```
//! let nord = bevel_schemes::by_slug("nord").unwrap();
//! assert_eq!(nord.background(), bevel_schemes::Rgb::hex(0x2e3440));
//! assert_eq!(nord.variant, bevel_schemes::Variant::Dark);
//! ```
//!
//! [base16]: https://github.com/tinted-theming/home/blob/main/styling.md
//! [tinted-theming/schemes]: https://github.com/tinted-theming/schemes

#![no_std]

mod data;

pub use data::*;

/// Whether a scheme is drawn on a dark or a light background.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    Dark,
    Light,
}

/// An opaque sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// The colour written `0xRRGGBB`.
    pub const fn hex(hex: u32) -> Self {
        Self { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8 }
    }
}

/// One colour scheme: its names and its sixteen base16 colours.
///
/// `base[0x0]`–`base[0x7]` run from the background to the brightest foreground (the
/// reverse on a light scheme), `base[0x8]`–`base[0xF]` are the accents; the named accessors
/// follow the base16 styling guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Scheme {
    /// What an app saves to remember it: never changed once released.
    pub slug: &'static str,
    /// The name to show.
    pub name: &'static str,
    /// The family its dark and light schemes share (`catppuccin`, `gruvbox`…).
    pub family: &'static str,
    /// Who made the base16 palette, as the source file says.
    pub author: &'static str,
    /// The project it follows, and that project's license.
    pub upstream: &'static str,
    /// Its file in tinted-theming/schemes' `base16/` folder, without `.yaml`.
    pub file: &'static str,
    pub variant: Variant,
    /// `base00` to `base0F`, as published.
    pub base: [Rgb; 16],
}

impl Scheme {
    /// `base00`: the default background.
    pub const fn background(&self) -> Rgb {
        self.base[0x0]
    }

    /// `base01`: a lighter (or darker) background, for status bars and gutters.
    pub const fn background_alt(&self) -> Rgb {
        self.base[0x1]
    }

    /// `base02`: the selection background.
    pub const fn selection(&self) -> Rgb {
        self.base[0x2]
    }

    /// `base03`: comments and invisibles, the quietest text.
    pub const fn comment(&self) -> Rgb {
        self.base[0x3]
    }

    /// `base04`: the foreground of status bars, a secondary text.
    pub const fn foreground_alt(&self) -> Rgb {
        self.base[0x4]
    }

    /// `base05`: the default foreground.
    pub const fn foreground(&self) -> Rgb {
        self.base[0x5]
    }

    /// `base08`: red.
    pub const fn red(&self) -> Rgb {
        self.base[0x8]
    }

    /// `base09`: orange.
    pub const fn orange(&self) -> Rgb {
        self.base[0x9]
    }

    /// `base0A`: yellow.
    pub const fn yellow(&self) -> Rgb {
        self.base[0xA]
    }

    /// `base0B`: green.
    pub const fn green(&self) -> Rgb {
        self.base[0xB]
    }

    /// `base0C`: cyan.
    pub const fn cyan(&self) -> Rgb {
        self.base[0xC]
    }

    /// `base0D`: blue, the usual accent (Dracula's purple, Gruvbox's teal…).
    pub const fn blue(&self) -> Rgb {
        self.base[0xD]
    }

    /// `base0E`: purple or magenta.
    pub const fn purple(&self) -> Rgb {
        self.base[0xE]
    }

    /// `base0F`: brown or dark red.
    pub const fn brown(&self) -> Rgb {
        self.base[0xF]
    }

    /// The scheme of the same family with the other variant, if there is one
    /// (Catppuccin Mocha ↔ Latte, Gruvbox Dark ↔ Light).
    pub fn counterpart(&self) -> Option<&'static Scheme> {
        ALL.iter().find(|s| s.family == self.family && s.variant != self.variant)
    }
}

/// The scheme saved as `slug`, if this version knows it.
pub fn by_slug(slug: &str) -> Option<&'static Scheme> {
    ALL.iter().find(|s| s.slug == slug)
}

/// The schemes of one variant, in the order they are offered.
pub fn of_variant(variant: Variant) -> impl Iterator<Item = &'static Scheme> {
    ALL.iter().filter(move |s| s.variant == variant)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    /// Each data file as `(file, text)`, read where the crate's tests run.
    fn sources() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        ALL.iter()
            .map(|s| {
                let path = dir.join(std::format!("{}.yaml", s.file));
                (String::from(s.file), std::fs::read_to_string(&path).unwrap_or_default())
            })
            .collect()
    }

    #[test]
    fn every_scheme_holds_the_colours_of_its_source_file_verbatim() {
        for ((file, text), scheme) in sources().into_iter().zip(ALL) {
            assert!(!text.is_empty(), "data/{file}.yaml is missing");
            for (i, rgb) in scheme.base.iter().enumerate() {
                let key = std::format!("base0{i:X}:");
                let line = text.lines().find(|l| l.trim_start().starts_with(&key)).unwrap_or("");
                let hex = line.split('"').nth(1).unwrap_or("").trim_start_matches('#').to_lowercase();
                let want = std::format!("{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b);
                assert_eq!(hex, want, "{file} {key}: run generate.py");
            }
            let variant = if scheme.variant == Variant::Dark { "\"dark\"" } else { "\"light\"" };
            assert!(text.contains(&std::format!("variant: {variant}")), "{file}: variant");
        }
    }

    #[test]
    fn slugs_are_unique_and_found_back() {
        for scheme in ALL {
            assert_eq!(by_slug(scheme.slug), Some(scheme));
        }
        assert_eq!(by_slug("a-scheme-from-a-newer-version"), None);
    }

    #[test]
    fn a_family_leads_to_its_other_variant_and_back() {
        assert_eq!(CATPPUCCIN_MOCHA.counterpart(), Some(&CATPPUCCIN_LATTE));
        assert_eq!(GRUVBOX_LIGHT.counterpart(), Some(&GRUVBOX_DARK));
        assert_eq!(NORD.counterpart(), None);
        for scheme in ALL {
            if let Some(other) = scheme.counterpart() {
                assert_eq!(other.counterpart(), Some(scheme));
            }
        }
    }

    #[test]
    fn dark_schemes_come_first() {
        let dark = of_variant(Variant::Dark).count();
        assert!(ALL[..dark].iter().all(|s| s.variant == Variant::Dark));
        assert!(ALL[dark..].iter().all(|s| s.variant == Variant::Light));
    }
}
