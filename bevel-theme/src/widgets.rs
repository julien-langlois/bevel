//! Adapters from the theme tokens to bevel-widgets styles.

use bevel_widgets::buttons::{ButtonVisuals, IconButtonStyle};
use bevel_widgets::kit::{self, Kit, KitRadii};
use egui::{Color32, CornerRadius, FontFamily, Stroke};

use crate::{Mode, Theme, Tone};

impl From<Tone> for kit::Tone {
    fn from(tone: Tone) -> Self {
        Self { bg: tone.bg, fg: tone.fg }
    }
}

impl Theme {
    /// The roles of bevel-widgets' [`bevel_widgets::kit`] controls, from this theme's
    /// tokens. [`Theme::apply`] installs it; call this to adjust it first.
    ///
    /// The kit names its text families only when [`fonts::install`](crate::fonts) put them in
    /// the context (with the `fonts` feature): egui panics on a family it does not know. If
    /// another font stack replaces them later, the kit's controls fall back to the proportional
    /// family ([`Kit::for_ui`]).
    pub fn kit(&self, ctx: &egui::Context) -> Kit {
        let p = &self.palette;
        let t = &self.tones;
        let (medium, strong) = crate::installed_families(ctx).unwrap_or((FontFamily::Proportional, FontFamily::Proportional));
        Kit {
            text: p.text,
            text_secondary: p.text_secondary,
            text_muted: p.text_muted,
            surface: p.panel,
            raised: p.raised,
            input: p.input,
            border: p.border,
            border_soft: p.border_soft,
            accent: p.accent,
            accent_fill: p.accent_fill,
            danger_fill: match self.mode {
                Mode::Dark => Color32::from_rgb(0xc4, 0x2b, 0x1c),
                Mode::Light => Color32::from_rgb(0xb4, 0x23, 0x18),
            },
            on_accent: Color32::WHITE,
            selection: p.selection,
            tones: kit::Tones { neutral: t.gray.into(), info: t.blue.into(), success: t.green.into(), warning: t.amber.into(), danger: t.red.into() },
            radii: KitRadii { small: self.radii.small, medium: self.radii.medium, large: self.radii.large },
            control_height: self.spacing.control_height,
            text_size: self.text_size,
            medium,
            strong,
            focus: Stroke::new(2.0, p.accent),
        }
    }

    /// A borderless icon button: rail items, toolbar icons, window buttons.
    /// Selected uses the rail's active background and the accent.
    pub fn icon_button(&self) -> IconButtonStyle {
        let p = &self.palette;
        let normal = ButtonVisuals { fill: Color32::TRANSPARENT, stroke: Stroke::NONE, icon: p.text_secondary };
        IconButtonStyle {
            normal,
            hovered: ButtonVisuals { fill: p.raised, icon: p.text, ..normal },
            pressed: None,
            selected: ButtonVisuals { fill: p.rail_active, icon: p.accent, ..normal },
            corner_radius: CornerRadius::same(self.radii.medium),
            focus_stroke: Stroke::new(1.0, p.accent),
        }
    }

    /// An outlined icon button, as next to a search field.
    pub fn outlined_icon_button(&self) -> IconButtonStyle {
        let p = &self.palette;
        let normal = ButtonVisuals { fill: Color32::TRANSPARENT, stroke: Stroke::new(1.0, p.border), icon: p.text_secondary };
        IconButtonStyle {
            normal,
            hovered: ButtonVisuals { fill: p.raised, icon: p.text, ..normal },
            pressed: None,
            selected: ButtonVisuals { fill: p.selection, stroke: Stroke::new(1.0, p.accent), icon: p.accent },
            corner_radius: CornerRadius::same(self.radii.medium),
            focus_stroke: Stroke::new(1.0, p.accent),
        }
    }
}
