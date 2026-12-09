//! A number with a step down and a step up button, and an optional unit after it.

use std::ops::RangeInclusive;
use std::panic::AssertUnwindSafe;

use egui::{Color32, CornerRadius, CursorIcon, Key, Margin, Modifiers, Rect, Response, Role, Sense, TextEdit, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring, glyph};

type Format<'a> = AssertUnwindSafe<Box<dyn Fn(f64) -> String + Send + Sync + 'a>>;
type Parse<'a> = AssertUnwindSafe<Box<dyn Fn(&str) -> Option<f64> + Send + Sync + 'a>>;

/// The width of each step button, in points.
const STEP: f32 = 28.0;

/// A number field: `−`, the value, `+`, then an optional unit ("minutes"). The buttons and the
/// up and down arrows (while the value has focus) move it by [`NumberField::step`], within
/// [`NumberField::range`]; typed text is read when the field loses focus or on Enter, clamped and
/// rounded to [`NumberField::decimals`] (text that does not read as a finite number keeps the old
/// value, and leaving the field untouched never rounds it).
/// Every change marks the response changed.
///
/// The value is written and read with `{:.N}` and a `.` or `,` decimal mark by default;
/// [`NumberField::format`] and [`NumberField::parse`] take the region's own, for instance from
/// [`crate::localized::LocaleNumbers`]. Screen readers hear a spin button with its value, bounds
/// and step, named by [`NumberField::name`]; the buttons' names come from the app
/// ([`NumberField::button_names`]).
///
/// ```ignore
/// NumberField::new(&mut minutes).range(1.0..=120.0).unit("minutes").name("Refresh every").show(ui);
/// ```
pub struct NumberField<'a> {
    value: &'a mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    unit: Option<&'a str>,
    name: &'a str,
    names: (&'a str, &'a str),
    width: f32,
    error: bool,
    format: Option<Format<'a>>,
    parse: Option<Parse<'a>>,
    id_salt: Option<egui::IdSalt>,
}

impl<'a> NumberField<'a> {
    pub fn new(value: &'a mut f64) -> Self {
        Self {
            value,
            range: f64::NEG_INFINITY..=f64::INFINITY,
            step: 1.0,
            decimals: 0,
            unit: None,
            name: "",
            names: ("Decrease", "Increase"),
            width: 56.0,
            error: false,
            format: None,
            parse: None,
            id_salt: None,
        }
    }

    /// The lowest and highest values it takes.
    pub fn range(mut self, range: RangeInclusive<f64>) -> Self {
        self.range = range;
        self
    }

    /// What the buttons and arrows add or take away (1 by default).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// The decimals kept and shown (none by default).
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// A word after the field, muted: "minutes", "%".
    pub fn unit(mut self, unit: &'a str) -> Self {
        self.unit = Some(unit);
        self
    }

    /// The accessible name ("Refresh every"). A [`super::FormField`] around the field names it
    /// by its label instead.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = name;
        self
    }

    /// The step buttons' accessible names ("Decrease", "Increase" by default), translated by
    /// the app.
    pub fn button_names(mut self, less: &'a str, more: &'a str) -> Self {
        self.names = (less, more);
        self
    }

    /// The width of the value's box, in points (56 by default).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Outlines the field in the danger tone: the value is wrong (the app says why).
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// Writes the value: the region's digits and separators.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'a) -> Self {
        self.format = Some(AssertUnwindSafe(Box::new(format)));
        self
    }

    /// Reads typed text; `None` keeps the old value.
    pub fn parse(mut self, parse: impl Fn(&str) -> Option<f64> + Send + Sync + 'a) -> Self {
        self.parse = Some(AssertUnwindSafe(Box::new(parse)));
        self
    }

    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    fn write(&self, value: f64) -> String {
        match &self.format {
            Some(AssertUnwindSafe(format)) => format(value),
            None => format!("{value:.*}", self.decimals),
        }
    }

    fn read(&self, text: &str) -> Option<f64> {
        match &self.parse {
            Some(AssertUnwindSafe(parse)) => parse(text),
            None => text.trim().replace(',', ".").parse().ok(),
        }
    }

    /// `value` clamped to the range and rounded to the decimals.
    fn settle(&self, value: f64) -> f64 {
        let scale = 10f64.powi(self.decimals.min(15) as i32);
        let rounded = (value * scale).round() / scale;
        rounded.clamp(*self.range.start(), *self.range.end())
    }

    /// Draws the field; the response is the value's text edit, marked changed on every change.
    pub fn show(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.auto_id_with("bevel-kit-number"),
        };
        let edit_id = id.with("value");
        let text_id = id.with("text");
        let height = kit.control_height + 2.0;
        let unit = self.unit.map(|u| ui.painter().layout_no_wrap(u.to_owned(), kit.font(0.0), kit.text_muted));
        let unit_width = unit.as_ref().map_or(0.0, |g| g.size().x + 8.0);
        let (rect, _) = ui.allocate_exact_size(vec2(STEP * 2.0 + self.width + unit_width, height), Sense::hover());
        let field = Rect::from_min_size(rect.min, vec2(STEP * 2.0 + self.width, height));
        let less = Rect::from_min_size(field.min, vec2(STEP, height));
        let more = Rect::from_min_size(pos2(field.right() - STEP, field.top()), vec2(STEP, height));
        let value_rect = Rect::from_min_max(pos2(less.right(), field.top()), pos2(more.left(), field.bottom()));

        let old = *self.value;
        let shown = self.write(old);
        // The text being typed, kept until it is read: still there on the frame after another
        // widget took the focus, when egui reports `lost_focus`.
        let pending = ui.data(|d| d.get_temp::<String>(text_id));
        // Typed text as a value: the shown text stands for `old` itself (reading it back would round
        // it to the shown decimals), and text that is no finite number gives none.
        let read = |text: &str| if text == shown { Some(old) } else { self.read(text).filter(|v| v.is_finite()).map(|v| self.settle(v)) };
        let mut value = old;
        // The arrows step from what is typed; consumed before the text edit moves its cursor.
        if ui.memory(|m| m.has_focus(edit_id)) {
            let (up, down) = ui.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::ArrowUp), i.consume_key(Modifiers::NONE, Key::ArrowDown)));
            if up || down {
                let base = pending.as_deref().and_then(read).unwrap_or(old);
                value = self.settle(base + if up { self.step } else { -self.step });
                ui.data_mut(|d| d.insert_temp(text_id, self.write(value)));
            }
        }

        let radius = CornerRadius::same(kit.radii.medium);
        ui.painter().crisp_fill(field, radius, kit.input);
        let mut text = ui.data(|d| d.get_temp::<String>(text_id)).unwrap_or_else(|| self.write(value));
        let edit = TextEdit::singleline(&mut text)
            .id(edit_id)
            .frame(egui::Frame::NONE)
            .margin(Margin::ZERO)
            .text_color(kit.text)
            .font(egui::FontId::monospace(kit.text_size - 0.5))
            .align(egui::Align2::CENTER_CENTER);
        let mut response = ui.put(value_rect.shrink2(vec2(6.0, 0.0)), edit);
        let editing = response.has_focus();
        if editing {
            ui.data_mut(|d| d.insert_temp(text_id, text.clone()));
        }
        // Read on Enter, or once the field no longer has the focus (however it lost it).
        let held = ui.data(|d| d.get_temp::<String>(text_id)).is_some();
        if (editing && ui.input(|i| i.key_pressed(Key::Enter))) || (!editing && held) {
            if let Some(typed) = read(&text) {
                value = typed;
            }
            ui.data_mut(|d| d.remove::<String>(text_id));
        }

        let (low, high) = (*self.range.start(), *self.range.end());
        for (rect, name, sign, enabled) in [(less, self.names.0, -1.0, value > low), (more, self.names.1, 1.0, value < high)] {
            let button = ui.interact(rect, id.with(name), if enabled { Sense::click() } else { Sense::hover() });
            button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled() && enabled, name));
            if enabled && button.hovered() {
                ui.painter().crisp_fill(rect.shrink(2.0), CornerRadius::same(kit.radii.small), kit.raised);
            }
            let color = if enabled && ui.is_enabled() { kit.text } else { kit.text_muted };
            let icon = Rect::from_center_size(rect.center(), Vec2::splat(12.0));
            if sign < 0.0 {
                glyph::minus(ui.painter(), icon, color);
            } else {
                glyph::plus(ui.painter(), icon, color);
            }
            focus_ring(ui, &kit, &button, kit.radii.small);
            if button.on_hover_cursor(if enabled { CursorIcon::PointingHand } else { CursorIcon::Default }).clicked() {
                value = self.settle(value + sign * self.step);
                ui.data_mut(|d| d.remove::<String>(text_id));
            }
        }
        // The buttons' edges against the value.
        ui.painter().hairline_v(less.right(), field.y_range().shrink(5.0), kit.border_soft);
        ui.painter().hairline_v(more.left(), field.y_range().shrink(5.0), kit.border_soft);
        let border = if self.error {
            kit.tones.danger.fg
        } else if response.has_focus() {
            kit.accent
        } else {
            kit.border
        };
        ui.painter().crisp_frame(field, radius, Color32::TRANSPARENT, border);
        if let Some(unit) = unit {
            ui.painter().galley(pos2(field.right() + 8.0, rect.center().y - unit.size().y / 2.0), unit, kit.text_muted);
        }

        let name = self.name;
        let step = self.step;
        response.widget_info(|| {
            let mut info = WidgetInfo::drag_value(ui.is_enabled(), value);
            info.label = (!name.is_empty()).then(|| name.to_owned());
            info
        });
        ui.ctx().accesskit_node_builder(edit_id, |node| {
            if low.is_finite() {
                node.set_min_numeric_value(low);
            }
            if high.is_finite() {
                node.set_max_numeric_value(high);
            }
            node.set_numeric_value_step(step);
        });
        // By bits: a NaN the app passed in is not a change on every frame.
        if value.to_bits() != old.to_bits() {
            *self.value = value;
            response.mark_changed();
        }
        response
    }
}
