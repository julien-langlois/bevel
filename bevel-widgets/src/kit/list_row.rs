//! A row of a list that can be picked.

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, Color32, CornerRadius, CursorIcon, Painter, Rangef, Rect, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::checkbox::{BOX, Mark, paint_box};
use super::paint::Crisp as _;
use super::switch::{TRACK, paint_track};
use super::{Keycap, Kit, Tone, focus_ring};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// What a row turns on and off, drawn before its text.
enum Control<'a> {
    Checkbox(Flag<'a>, Option<Tone>),
    Switch(Flag<'a>),
}

/// The app's flag, asserted unwind-safe (a `bool` is never half-written): the row keeps the auto
/// traits it had without a control.
type Flag<'a> = AssertUnwindSafe<&'a mut bool>;

/// A row of a list that can be picked: a view in a side bar, a result of a search, a file of a
/// tree. A sign at the left ([`ListRow::leading`]), the text and an optional muted line under it
/// ([`ListRow::detail`]), a count ([`ListRow::trailing`]) or a key ([`ListRow::keycap`]) at the
/// right. Hovered it lights up; [`ListRow::selected`] fills it with the selection and marks its
/// left edge with the accent.
///
/// It sets nothing: the app picks on `clicked()`. Screen readers hear an option of a list box,
/// selected or not; put the rows in a `Ui` whose accessibility parent is the list, or give a row
/// that stands on its own the role it has ([`ListRow::role`]).
///
/// A row can also turn something on and off among others that are picked (a layer of a chart, a
/// filter in a side bar): [`ListRow::checkbox`] and [`ListRow::switch`] draw the control before
/// the text, the whole row flips it, and the response is marked changed.
///
/// ```ignore
/// if ui.add(ListRow::new("Waiting on me").trailing("4").selected(view == 1)).clicked() { view = 1; }
/// ui.add(ListRow::new("To check").trailing("2").trailing_tone(kit.tones.warning));
/// if ui.add(ListRow::new("Drafts").switch(&mut drafts).trailing("3")).changed() { refresh(); }
/// ```
pub struct ListRow<'a> {
    text: &'a str,
    detail: Option<&'a str>,
    trailing: Option<&'a str>,
    trailing_tone: Option<Tone>,
    keycap: Option<&'a str>,
    leading: Option<PaintIcon<'a>>,
    selected: bool,
    indent: f32,
    control: Option<Control<'a>>,
    role: Option<Role>,
}

impl<'a> ListRow<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            detail: None,
            trailing: None,
            trailing_tone: None,
            keycap: None,
            leading: None,
            selected: false,
            indent: 0.0,
            control: None,
            role: None,
        }
    }

    /// A muted second line under the text (who, when, where).
    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Muted text at the right: a count, a date.
    pub fn trailing(mut self, text: &'a str) -> Self {
        self.trailing = Some(text);
        self
    }

    /// The text at the right in this tone's foreground and in strong: a count that asks for
    /// something.
    pub fn trailing_tone(mut self, tone: impl Into<Tone>) -> Self {
        self.trailing_tone = Some(tone.into());
        self
    }

    /// A key at the right, as a keycap: what picks the row from the keyboard.
    pub fn keycap(mut self, key: &'a str) -> Self {
        self.keycap = Some(key);
        self
    }

    /// A sign at the left, painted in a 16-point square in a muted color (the accent when
    /// selected).
    pub fn leading(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.leading = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Points before the sign: the depth of a row in a tree.
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }

    /// A check box before the sign and the text: a click anywhere on the row (or Enter/Space)
    /// flips `checked`. Unchecked, its text is quieter. Screen readers hear a check box.
    pub fn checkbox(mut self, checked: &'a mut bool) -> Self {
        self.control = Some(Control::Checkbox(AssertUnwindSafe(checked), None));
        self
    }

    /// [`ListRow::checkbox`] with its box in a tone instead of the accent: the color of what it
    /// shows or hides (a series of a chart, a calendar).
    pub fn checkbox_in(mut self, checked: &'a mut bool, tone: impl Into<Tone>) -> Self {
        self.control = Some(Control::Checkbox(AssertUnwindSafe(checked), Some(tone.into())));
        self
    }

    /// A switch before the sign and the text: a click anywhere on the row (or Enter/Space) flips
    /// `on`. Screen readers hear a switch.
    pub fn switch(mut self, on: &'a mut bool) -> Self {
        self.control = Some(Control::Switch(AssertUnwindSafe(on)));
        self
    }

    /// What it is to screen readers when it is not an option of a list box: [`Role::Button`] for
    /// a row that runs an action or stands alone, [`Role::Link`] for one that goes elsewhere.
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
}

impl Widget for ListRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let kit = Kit::for_ui(ui);
        let height = if self.detail.is_some() { 44.0 } else { 32.0 };
        let (rect, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let selected = self.selected;
        let text = self.text;
        let mut control = self.control;
        if let Some(Control::Checkbox(on, _) | Control::Switch(on)) = &mut control
            && response.clicked()
        {
            ***on = !***on;
            response.mark_changed();
        }
        let (control_role, on) = match &control {
            Some(Control::Checkbox(on, _)) => (Some(Role::CheckBox), ***on),
            Some(Control::Switch(on)) => (Some(Role::Switch), ***on),
            None => (None, selected),
        };
        let role = self.role.or(control_role).unwrap_or(Role::ListBoxOption);
        response.widget_info(|| match role {
            // Pressed or current, not on or off: a button reads its selection as such.
            Role::Button | Role::Link if control_role.is_none() => WidgetInfo::labeled(role, ui.is_enabled(), text),
            _ => WidgetInfo::selected(role, ui.is_enabled(), on, text),
        });
        if control_role.is_none() {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_selected(selected));
        }
        if let Some(detail) = self.detail {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(detail));
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let radius = CornerRadius::same(kit.radii.medium);
        if selected {
            ui.painter().crisp_fill(rect, radius, kit.selection);
            let bar = Rect::from_x_y_ranges(Rangef::new(rect.left(), rect.left() + 3.0), Rangef::new(rect.top() + 8.0, rect.bottom() - 8.0));
            ui.painter().crisp_fill(bar, CornerRadius::same(2), kit.accent);
        } else if response.hovered() {
            ui.painter().crisp_fill(rect, radius, kit.raised);
        }

        let mut left = rect.left() + 10.0 + self.indent;
        let mut color = kit.text;
        match control {
            None => {}
            Some(Control::Checkbox(on, tone)) => {
                let square = Rect::from_center_size(pos2(left + BOX / 2.0, rect.center().y), Vec2::splat(BOX));
                paint_box(ui, &kit, square, if **on { Mark::On } else { Mark::Off }, response.hovered(), tone);
                if !**on {
                    color = kit.text_secondary;
                }
                left = square.right() + 10.0;
            }
            Some(Control::Switch(on)) => {
                let track = Rect::from_min_size(pos2(left, rect.center().y - TRACK.y / 2.0), TRACK);
                paint_track(ui, &kit, track, ui.ctx().animate_bool_responsive(response.id, **on));
                left = track.right() + 10.0;
            }
        }
        if !ui.is_enabled() {
            color = kit.text_muted;
        }
        if let Some(AssertUnwindSafe(paint)) = self.leading {
            let sign = Rect::from_center_size(pos2(left + 8.0, rect.center().y), Vec2::splat(16.0));
            paint(ui.painter(), sign, if selected { kit.accent } else { kit.text_muted });
            left = sign.right() + 10.0;
        }
        let mut right = rect.right() - 10.0;
        if let Some(key) = self.keycap {
            let (galley, size) = Keycap::layout(ui, &kit, key);
            let cap = Rect::from_min_size(pos2(right - size.x, rect.center().y - size.y / 2.0), size);
            Keycap::paint(ui, &kit, cap, galley);
            right = cap.left() - 8.0;
        }
        if let Some(trailing) = self.trailing {
            let (font, color) = self.trailing_tone.map_or((kit.font(-1.5), kit.text_muted), |tone| (kit.strong_font(-1.5), tone.fg));
            let galley = ui.painter().text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, trailing, font, color);
            right = galley.left() - 8.0;
        }
        let width = (right - left).max(0.0);
        let line = |text: &str, font, color| {
            let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
            job.wrap = TextWrapping { max_width: width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') };
            ui.painter().layout_job(job)
        };
        let font = if selected { kit.medium_font(0.0) } else { kit.font(0.0) };
        let title = line(text, font, color);
        match self.detail {
            None => {
                ui.painter().galley(pos2(left, rect.center().y - title.size().y / 2.0), title, color);
            }
            Some(detail) => {
                let under = line(detail, kit.font(-1.5), kit.text_muted);
                let total = title.size().y + 2.0 + under.size().y;
                let top = rect.center().y - total / 2.0;
                let title_height = title.size().y;
                ui.painter().galley(pos2(left, top), title, color);
                ui.painter().galley(pos2(left, top + title_height + 2.0), under, kit.text_muted);
            }
        }
        focus_ring(ui, &kit, &response, kit.radii.medium);
        response.on_hover_cursor(CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Key;
    use egui::accesskit::Toggled;
    use egui_kittest::{
        Harness,
        kittest::{NodeT as _, Queryable as _},
    };

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(320.0, 260.0)).build_ui_state(ui, state);
        h.ctx.global_style_mut(|s| s.animation_time = 0.0);
        h.run();
        h
    }

    #[test]
    fn a_row_with_a_control_flips_it_from_anywhere_and_from_the_keyboard() {
        let mut h = harness((true, false, 0usize), |ui, (series, drafts, changes)| {
            let tone = Kit::for_ui(ui).tones.success;
            *changes += usize::from(ui.add(ListRow::new("Merged").checkbox_in(series, tone).trailing("14")).changed());
            *changes += usize::from(ui.add(ListRow::new("Drafts").switch(drafts).trailing("3")).changed());
        });
        let merged = h.get_by_label("Merged");
        assert_eq!(merged.accesskit_node().role(), Role::CheckBox);
        assert_eq!(merged.accesskit_node().toggled(), Some(Toggled::True));
        assert_eq!(h.get_by_label("Drafts").accesskit_node().role(), Role::Switch);
        h.get_by_label("Merged").click();
        h.run();
        assert_eq!(*h.state(), (false, false, 1));
        assert_eq!(h.get_by_label("Merged").accesskit_node().toggled(), Some(Toggled::False));
        h.get_by_label("Drafts").focus();
        h.run();
        h.key_press(Key::Space);
        h.run();
        assert_eq!(*h.state(), (false, true, 2));
    }

    #[test]
    fn a_row_takes_the_role_it_stands_in() {
        let mut h = harness(0usize, |ui, clicks| {
            *clicks += usize::from(ui.add(ListRow::new("Waiting on me").selected(true).role(Role::Button)).clicked());
            ui.add(ListRow::new("All"));
        });
        let row = h.get_by_label("Waiting on me");
        assert_eq!(row.accesskit_node().role(), Role::Button);
        assert_eq!(row.accesskit_node().is_selected(), Some(true));
        assert_eq!(row.accesskit_node().toggled(), None, "picked, not switched on");
        assert_eq!(h.get_by_label("All").accesskit_node().role(), Role::ListBoxOption);
        h.get_by_label("Waiting on me").click();
        h.run();
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_count_that_asks_for_something_shows_in_its_tone() {
        let ctx = egui::Context::default();
        let kit = Kit::get(&ctx);
        let mut output = egui::FullOutput::default();
        for _ in 0..2 {
            output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.add(ListRow::new("To check").trailing("2").trailing_tone(kit.tones.warning));
                ui.add(ListRow::new("All").trailing("46"));
            });
            output.textures_delta.clear();
        }
        let color_of = |wanted: &str| {
            output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == wanted => t.galley.job.sections.first().map(|s| match s.format.color {
                    Color32::PLACEHOLDER => t.fallback_color,
                    color => color,
                }),
                _ => None,
            })
        };
        assert_eq!(color_of("2"), Some(kit.tones.warning.fg));
        assert_eq!(color_of("46"), Some(kit.text_muted));
    }

    /// The kit's controls are `UnwindSafe` since 0.1: losing it breaks the apps that count on it.
    #[test]
    fn a_row_keeps_its_auto_traits_with_a_control_in_it() {
        fn kept<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
        kept::<ListRow<'static>>();
    }
}
