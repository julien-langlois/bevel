//! A ready-to-use set of everyday controls drawn from one set of design roles: buttons, a
//! switch, a segmented control, chips and badges, status dots, avatars, progress bars, figure
//! tiles, callouts, section headers, dividers, key/value rows, keycaps, an empty state, cards,
//! choice and legend chips, and the controls of a form: text fields of one or several lines, check
//! boxes, radio groups, drop-down lists, number fields, and the frame that labels each one. Then
//! what organizes and overlays a window: tabs, list rows, sections that fold, links, removable
//! chips, sunken wells and commands to copy, split buttons, menus and popovers, tooltips, dialogs
//! and toasts.
//!
//! Every control reads its colors, radii and sizes from a [`Kit`]: the app installs one once
//! ([`Kit::install`], or `bevel_theme::Theme::apply`, which derives it from the theme's tokens)
//! and the controls pick it up from the context. Without one they fall back to
//! [`Kit::from_visuals`], so they also look at home in a stock egui app.
//!
//! The controls keep to the physical pixel grid ([`paint`]): rules, borders and bars stay one
//! crisp device pixel wide at fractional scales (125 %, 150 %), never smeared over two. They
//! report themselves to screen readers (AccessKit) and work with the keyboard; they never run a
//! command: the app reads the response.
//!
//! ```ignore
//! use bevel_widgets::kit::{Button, Switch, Tone};
//!
//! if ui.add(Button::primary("Save")).clicked() { /* … */ }
//! ui.add(Switch::new(&mut hide_zeros, "Hide zeros"));
//! ```

use egui::{Color32, Context, FontFamily, FontId, Id, Stroke, Visuals};

mod bars;
mod button;
mod callout;
mod checkbox;
mod chips;
mod collapsible;
mod combobox;
mod dialog;
mod field;
mod form_field;
pub mod glyph;
mod link;
mod list_row;
mod menu;
mod number_field;
mod page_tabs;
pub mod paint;
mod radio;
mod removable_chip;
mod segmented;
mod select;
mod split_button;
mod stat;
mod status;
mod structure;
mod switch;
mod text_area;
mod tooltip;
mod well;

pub use bars::{ProgressBar, StackedBar};
pub use button::{Button, ButtonSize, Variant};
pub use callout::{Callout, CalloutResponse, EmptyState};
pub use checkbox::Checkbox;
pub use chips::{Badge, ChoiceChip, Counter, FilterChip, LegendChip};
pub use collapsible::{Collapsible, CollapsibleResponse};
pub use combobox::Combobox;
pub use dialog::{Dialog, DialogFooter, DialogResponse, DialogSections, Toast, ToastResponse};
pub use field::Field;
pub use form_field::FormField;
pub use link::Link;
pub use list_row::ListRow;
pub use menu::{Menu, MenuHeading, MenuItem, MenuSeparator, Popover};
pub use number_field::NumberField;
pub use page_tabs::Tabs;
pub use radio::RadioGroup;
pub use removable_chip::{RemovableChip, RemovableChipResponse};
pub use segmented::Segmented;
pub use select::Select;
pub use split_button::{SplitButton, SplitButtonResponse};
pub use stat::{MetricRow, Stat, Trend};
pub use status::{Avatar, LegendItem, Spinner, StatusDot};
pub use structure::{Card, Divider, KeyValueRows, KeyValues, Keycap, SectionHeader, Shortcut};
pub use switch::Switch;
pub use text_area::TextArea;
pub use tooltip::{Figure, Tooltip, TooltipExt};
pub use well::{CommandBox, Well};

/// A status color as a pair: a tinted background and a foreground readable on it (and on the
/// surfaces around it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tone {
    pub bg: Color32,
    pub fg: Color32,
}

impl Tone {
    pub const fn new(bg: Color32, fg: Color32) -> Self {
        Self { bg, fg }
    }
}

/// What a status-colored control means; [`Kit::tone`] gives its colors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Status {
    #[default]
    Neutral,
    Info,
    Success,
    Warning,
    Danger,
}

/// The tones by meaning. Apps with more hues (labels, people) pass any [`Tone`] to the
/// controls that take one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tones {
    /// Nothing to report: idle, unknown, archived.
    pub neutral: Tone,
    /// Information, links, the current item.
    pub info: Tone,
    /// Done, passing, healthy.
    pub success: Tone,
    /// Needs attention soon: slowing, close to a limit.
    pub warning: Tone,
    /// Broken, failing, late.
    pub danger: Tone,
}

/// Corner radii, smallest to largest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitRadii {
    /// Badges, keycaps and small tags.
    pub small: u8,
    /// Buttons, inputs and segments.
    pub medium: u8,
    /// Cards and callouts.
    pub large: u8,
}

/// The design roles every control of this module draws from.
///
/// Build one from an app's own tokens (or let `bevel_theme::Theme::apply` do it), then
/// [`Kit::install`] it in the context.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    /// Primary text.
    pub text: Color32,
    /// Secondary text: labels, idle items.
    pub text_secondary: Color32,
    /// Captions, hints and counts.
    pub text_muted: Color32,
    /// Cards and tiles.
    pub surface: Color32,
    /// Hovered controls, popups.
    pub raised: Color32,
    /// Text fields.
    pub input: Color32,
    /// Outlines of controls and cards.
    pub border: Color32,
    /// Rules inside a region, empty tracks of bars.
    pub border_soft: Color32,
    /// Links, focus, the selected segment's outline.
    pub accent: Color32,
    /// Fill of primary buttons and of a switch that is on.
    pub accent_fill: Color32,
    /// Fill of buttons that destroy or discard.
    pub danger_fill: Color32,
    /// Text and icons on `accent_fill` and `danger_fill`.
    pub on_accent: Color32,
    /// Fill of the selected segment.
    pub selection: Color32,
    pub tones: Tones,
    pub radii: KitRadii,
    /// Height of buttons, fields and segmented controls, in points.
    pub control_height: f32,
    /// Base text size, in points; captions and figures scale from it.
    pub text_size: f32,
    /// The family for emphasis: button labels, active items.
    pub medium: FontFamily,
    /// The family for headings, figures and badges.
    pub strong: FontFamily,
    /// The ring drawn around the control that has keyboard focus.
    pub focus: Stroke,
}

impl Kit {
    fn key() -> Id {
        Id::NULL.with("bevel-widgets-kit")
    }

    /// Makes `self` the kit every control of this module reads in `ctx`.
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Self::key(), self));
    }

    /// The kit installed in `ctx`, if one was.
    pub fn installed(ctx: &Context) -> Option<Self> {
        ctx.data(|d| d.get_temp(Self::key()))
    }

    /// The kit to draw with in `ui`: [`Kit::get`], with its text families checked against the
    /// fonts `ui` has now. A family the fonts no longer define (another font stack installed
    /// since) falls back to the proportional one: egui panics on a family it does not know.
    /// The controls of this module use it; an app laying out text with the kit's fonts should too.
    pub fn for_ui(ui: &egui::Ui) -> Self {
        let mut kit = Self::get(ui.ctx());
        let (medium, strong) = ui.fonts(|f| {
            let families = &f.definitions().families;
            (families.contains_key(&kit.medium), families.contains_key(&kit.strong))
        });
        if !medium {
            kit.medium = FontFamily::Proportional;
        }
        if !strong {
            kit.strong = FontFamily::Proportional;
        }
        kit
    }

    /// The kit installed in `ctx`, or one derived from its visuals when none was.
    pub fn get(ctx: &Context) -> Self {
        Self::installed(ctx).unwrap_or_else(|| Self::from_visuals(&ctx.global_style().visuals))
    }

    /// A kit from egui's own visuals: the controls of this module in a stock egui app.
    pub fn from_visuals(v: &Visuals) -> Self {
        let tone = |fg: Color32| Tone { bg: fg.gamma_multiply(if v.dark_mode { 0.18 } else { 0.14 }), fg };
        let (success, warning, danger, info) = if v.dark_mode {
            (
                Color32::from_rgb(0x6f, 0xdc, 0x8c),
                Color32::from_rgb(0xf5, 0xc0, 0x60),
                Color32::from_rgb(0xff, 0x8f, 0x86),
                Color32::from_rgb(0x7c, 0xc0, 0xff),
            )
        } else {
            (
                Color32::from_rgb(0x1b, 0x6e, 0x35),
                Color32::from_rgb(0x7a, 0x50, 0x00),
                Color32::from_rgb(0xa3, 0x26, 0x1c),
                Color32::from_rgb(0x0a, 0x5e, 0xa8),
            )
        };
        let text = v.override_text_color.unwrap_or(v.widgets.noninteractive.fg_stroke.color);
        Self {
            text,
            text_secondary: v.widgets.inactive.fg_stroke.color,
            text_muted: v.weak_text_color(),
            surface: v.panel_fill,
            raised: v.widgets.hovered.weak_bg_fill,
            input: v.extreme_bg_color,
            border: v.widgets.inactive.bg_stroke.color,
            border_soft: v.widgets.noninteractive.bg_stroke.color,
            accent: v.hyperlink_color,
            accent_fill: v.selection.bg_fill,
            danger_fill: Color32::from_rgb(0xb4, 0x23, 0x18),
            on_accent: Color32::WHITE,
            selection: v.selection.bg_fill.gamma_multiply(0.4),
            tones: Tones {
                neutral: tone(v.weak_text_color()),
                info: tone(info),
                success: tone(success),
                warning: tone(warning),
                danger: tone(danger),
            },
            radii: KitRadii { small: 4, medium: 6, large: 10 },
            control_height: 28.0,
            text_size: 13.0,
            medium: FontFamily::Proportional,
            strong: FontFamily::Proportional,
            focus: Stroke::new(2.0, v.selection.stroke.color),
        }
    }

    /// Text at the base size, offset by `delta` points.
    pub fn font(&self, delta: f32) -> FontId {
        FontId::new(self.text_size + delta, FontFamily::Proportional)
    }

    /// Medium text at the base size, offset by `delta` points.
    pub fn medium_font(&self, delta: f32) -> FontId {
        FontId::new(self.text_size + delta, self.medium.clone())
    }

    /// Strong text at the base size, offset by `delta` points.
    pub fn strong_font(&self, delta: f32) -> FontId {
        FontId::new(self.text_size + delta, self.strong.clone())
    }

    /// The tone of `status`.
    pub fn tone(&self, status: Status) -> Tone {
        match status {
            Status::Neutral => self.tones.neutral,
            Status::Info => self.tones.info,
            Status::Success => self.tones.success,
            Status::Warning => self.tones.warning,
            Status::Danger => self.tones.danger,
        }
    }
}

/// Paints the focus ring around `response` when it has keyboard focus.
pub(crate) fn focus_ring(ui: &egui::Ui, kit: &Kit, response: &egui::Response, radius: u8) {
    focus_ring_at(ui, kit, response.has_focus(), response.rect, radius);
}

/// Paints the focus ring around `rect` when `focused`.
pub(crate) fn focus_ring_at(ui: &egui::Ui, kit: &Kit, focused: bool, rect: egui::Rect, radius: u8) {
    if focused && !kit.focus.is_empty() {
        ui.painter().rect_stroke(rect.expand(2.0), egui::CornerRadius::same(radius.saturating_add(2)), kit.focus, egui::StrokeKind::Outside);
    }
}

#[cfg(test)]
mod form_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod overlay_tests;
#[cfg(test)]
mod popover_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod toast_tests;
