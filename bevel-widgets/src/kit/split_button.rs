//! A button with a second half that opens its options.

use egui::accesskit::HasPopup;
use egui::{Color32, CornerRadius, CursorIcon, Painter, Popup, Rangef, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use std::panic::AssertUnwindSafe;

use super::paint::Crisp as _;
use super::{ButtonSize, Kit, Variant, focus_ring, glyph};

/// `Send` and `Sync` closures, asserted unwind-safe (called once, while drawing).
type PaintIcon<'a> = AssertUnwindSafe<Box<dyn FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a>>;

/// The room the chevron's half takes.
const CHEVRON: f32 = 28.0;

/// A button that runs its usual action, and a chevron beside it, in the same outline, that opens
/// the other ways to do it ("Merge ▾", "Copy the report ▾"). The two halves light up, take the
/// focus and are clicked apart.
///
/// The app reads [`SplitButtonResponse::main`] and opens a [`super::Menu`] or a
/// [`super::Popover`] from [`SplitButtonResponse::menu`]: while it is open the chevron points up
/// and the outline takes the accent. Screen readers hear two buttons, the second named by
/// [`SplitButton::menu_name`] and said to open a menu.
///
/// ```ignore
/// let copy = SplitButton::new("Copy the report").icon(glyph::copy).menu_name("Choose what it holds").show(ui);
/// if copy.main.clicked() { copy_report(); }
/// Menu::new(&copy.menu).show(|ui| {
///     if ui.add(MenuItem::new("As Markdown")).clicked() { copy_markdown(); }
/// });
/// ```
pub struct SplitButton<'a> {
    text: &'a str,
    menu_name: &'a str,
    variant: Variant,
    size: ButtonSize,
    icon: Option<PaintIcon<'a>>,
    open: Option<bool>,
}

/// The two halves of a [`SplitButton`].
pub struct SplitButtonResponse {
    /// The half that runs the action.
    pub main: Response,
    /// The chevron: the anchor of the menu or the popover it opens.
    pub menu: Response,
}

impl<'a> SplitButton<'a> {
    /// A [`Variant::Secondary`] one.
    pub fn new(text: &'a str) -> Self {
        Self { text, menu_name: "More options", variant: Variant::Secondary, size: ButtonSize::Medium, icon: None, open: None }
    }

    /// The chevron's accessible name, "More options" otherwise. It is not drawn: an app that wants
    /// it in a tooltip puts one on [`SplitButtonResponse::menu`].
    pub fn menu_name(mut self, name: &'a str) -> Self {
        self.menu_name = name;
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the text, painted in a 14-point square in the text's color.
    pub fn icon(mut self, paint: impl FnOnce(&Painter, Rect, Color32) + Send + Sync + 'a) -> Self {
        self.icon = Some(AssertUnwindSafe(Box::new(paint)));
        self
    }

    /// Whether what the chevron opens is open, when the app keeps it itself or under an id of its
    /// own; read from egui's popup of the chevron otherwise.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The width it takes in `ui`, both halves, to plan a row before drawing it.
    pub fn width(&self, ui: &Ui) -> f32 {
        let kit = Kit::for_ui(ui);
        let text = ui.painter().layout_no_wrap(self.text.to_owned(), kit.medium_font(-0.5), Color32::PLACEHOLDER).size().x;
        self.main_width(text) + CHEVRON
    }

    fn padding(&self) -> f32 {
        match self.size {
            ButtonSize::Small => 8.0,
            ButtonSize::Medium => 12.0,
        }
    }

    fn main_width(&self, text: f32) -> f32 {
        text + self.padding() * 2.0 + if self.icon.is_some() { 20.0 } else { 0.0 }
    }

    pub fn show(self, ui: &mut Ui) -> SplitButtonResponse {
        let kit = Kit::for_ui(ui);
        let galley = ui.painter().layout_no_wrap(self.text.to_owned(), kit.medium_font(-0.5), Color32::PLACEHOLDER);
        let height = match self.size {
            ButtonSize::Small => (kit.control_height - 4.0).max(16.0),
            ButtonSize::Medium => kit.control_height + 2.0,
        };
        let main_width = self.main_width(galley.size().x);
        let (rect, whole) = ui.allocate_exact_size(vec2(main_width + CHEVRON, height), Sense::hover());
        let (main_rect, menu_rect) = rect.split_left_right_at_x(rect.left() + main_width);
        let main = ui.interact(main_rect, whole.id.with("main"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let menu = ui.interact(menu_rect, whole.id.with("menu"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let open = self.open.unwrap_or_else(|| Popup::is_id_open(ui.ctx(), Popup::default_response_id(&menu)));
        let (text, menu_name, enabled) = (self.text, self.menu_name, ui.is_enabled());
        main.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
        menu.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, menu_name));
        ui.ctx().accesskit_node_builder(menu.id, |node| {
            node.set_has_popup(HasPopup::Menu);
            node.set_expanded(open);
        });

        if ui.is_rect_visible(rect) {
            let radius = kit.radii.medium;
            let filled = match self.variant {
                Variant::Primary => Some(kit.accent_fill),
                Variant::Danger => Some(kit.danger_fill),
                Variant::Secondary | Variant::Ghost => None,
            };
            // Each half on its own ground, rounded at its outer end.
            let ground = |half: Rect, corners: CornerRadius, lit: bool, pressed: bool| match filled {
                Some(fill) => ui.painter().crisp_fill(half, corners, if lit { fill.gamma_multiply(if pressed { 0.85 } else { 1.12 }) } else { fill }),
                None if lit => ui.painter().crisp_fill(half, corners, kit.raised),
                None => {}
            };
            let lit = |half: &Response| enabled && (half.hovered() || half.is_pointer_button_down_on());
            ground(main_rect, CornerRadius { nw: radius, sw: radius, ne: 0, se: 0 }, lit(&main), main.is_pointer_button_down_on());
            ground(menu_rect, CornerRadius { nw: 0, sw: 0, ne: radius, se: radius }, lit(&menu) || open, menu.is_pointer_button_down_on());
            // A ghost shows its outline once it is in use, for its two halves to read as one.
            let outline = match self.variant {
                Variant::Primary | Variant::Danger => None,
                _ if open => Some(kit.accent),
                Variant::Secondary => Some(kit.border),
                Variant::Ghost => (lit(&main) || lit(&menu)).then_some(kit.border),
            };
            if let Some(outline) = outline {
                ui.painter().crisp_frame(rect, CornerRadius::same(radius), Color32::TRANSPARENT, outline);
            }
            let rule = if filled.is_some() { Some(kit.on_accent.gamma_multiply(0.35)) } else { outline.map(|_| kit.border) };
            if let Some(rule) = rule {
                ui.painter().hairline_v(menu_rect.left(), Rangef::new(rect.top() + 6.0, rect.bottom() - 6.0), rule);
            }

            let color = |lit: bool| {
                let color = match filled {
                    Some(_) => kit.on_accent,
                    None if lit => kit.text,
                    None => kit.text_secondary,
                };
                if enabled { color } else { color.gamma_multiply(0.5) }
            };
            let mut x = main_rect.left() + self.padding();
            let main_color = color(lit(&main));
            if let Some(AssertUnwindSafe(paint)) = self.icon {
                paint(ui.painter(), Rect::from_min_size(pos2(x, rect.center().y - 7.0), Vec2::splat(14.0)), main_color);
                x += 20.0;
            }
            ui.painter().galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, main_color);
            let chevron = Rect::from_center_size(menu_rect.center(), Vec2::splat(12.0));
            let chevron_color = if open && filled.is_none() { kit.accent } else { color(lit(&menu)) };
            if open {
                glyph::chevron_up(ui.painter(), chevron, chevron_color);
            } else {
                glyph::chevron(ui.painter(), chevron, true, chevron_color);
            }
            focus_ring(ui, &kit, &main, radius);
            focus_ring(ui, &kit, &menu, radius);
        }
        SplitButtonResponse { main, menu }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Menu, MenuItem};
    use super::*;
    use egui::Key;
    use egui_kittest::{
        Harness,
        kittest::{NodeT as _, Queryable as _},
    };

    fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
        let mut h = Harness::builder().with_size(vec2(520.0, 300.0)).build_ui_state(ui, state);
        h.ctx.global_style_mut(|s| s.animation_time = 0.0);
        h.run();
        h
    }

    #[test]
    fn its_halves_are_clicked_apart_and_the_chevron_opens_a_menu() {
        let mut h = harness(Vec::<&'static str>::new(), |ui, log| {
            let copy = SplitButton::new("Copy the report").icon(glyph::copy).menu_name("Choose a format").show(ui);
            if copy.main.clicked() {
                log.push("copy");
            }
            Menu::new(&copy.menu).show(|ui| {
                if ui.add(MenuItem::new("As Markdown")).clicked() {
                    log.push("markdown");
                }
            });
        });
        h.get_by_label("Copy the report").click();
        h.run();
        assert_eq!(*h.state(), vec!["copy"]);
        assert!(h.query_by_label("As Markdown").is_none(), "the action opens nothing");
        let chevron = h.get_by_label("Choose a format");
        assert_eq!(chevron.accesskit_node().role(), Role::Button);
        assert_eq!(chevron.accesskit_node().data().is_expanded(), Some(false));
        chevron.focus();
        h.run();
        h.key_press(Key::Enter);
        h.run();
        h.run();
        assert_eq!(h.get_by_label("Choose a format").accesskit_node().data().is_expanded(), Some(true));
        h.get_by_label("As Markdown").click();
        h.run();
        assert_eq!(*h.state(), vec!["copy", "markdown"]);
    }

    #[test]
    fn it_is_as_tall_as_a_button_and_as_wide_as_it_says() {
        for (variant, size) in [
            (Variant::Primary, ButtonSize::Medium),
            (Variant::Secondary, ButtonSize::Small),
            (Variant::Ghost, ButtonSize::Medium),
            (Variant::Danger, ButtonSize::Small),
        ] {
            let h = harness((0.0f32, 0.0f32, 0.0f32, 0.0f32), move |ui, state| {
                let split = SplitButton::new("Merge").variant(variant).size(size);
                state.0 = split.width(ui);
                let shown = split.show(ui);
                state.1 = shown.main.rect.union(shown.menu.rect).width();
                state.2 = shown.main.rect.height();
                state.3 = ui.add(super::super::Button::new("Merge").size(size)).rect.height();
            });
            let (planned, taken, height, button) = *h.state();
            assert!((planned - taken).abs() < 0.01, "{planned} against {taken}");
            assert_eq!(height, button);
        }
    }

    #[test]
    fn it_keeps_its_auto_traits() {
        fn shared<T: Send + Sync>() {}
        shared::<SplitButton<'static>>();
    }
}
