//! Context menus, the head of a menu, its groups and what it ticks.

use super::*;
use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Role, Ui, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};

fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    let mut h = Harness::builder().with_size(vec2(520.0, 440.0)).build_ui_state(ui, state);
    h.ctx.global_style_mut(|s| s.animation_time = 0.0);
    h.run();
    h
}

fn right_click<S>(h: &mut Harness<'_, S>, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.run();
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        h.run();
    }
    h.run();
}

/// A row with a context menu; the items picked.
fn row_menu() -> Harness<'static, Vec<&'static str>> {
    harness(Vec::new(), |ui, picked| {
        let row = ui.add(ListRow::new("feat(api): GraphQL endpoint"));
        if row.clicked() {
            picked.push("row");
        }
        Menu::context(&row).title("!482").subtitle("feat(api): GraphQL endpoint for the partners").show(|ui| {
            for item in ["Open its page", "Copy the link"] {
                if ui.add(MenuItem::new(item)).clicked() {
                    picked.push(item);
                }
            }
        });
    })
}

#[test]
fn a_right_click_opens_a_menu_at_the_pointer_and_a_pick_runs() {
    let mut h = row_menu();
    let row = h.get_by_label("feat(api): GraphQL endpoint").rect();
    let at = row.left_center() + vec2(150.0, 3.0);
    right_click(&mut h, at);
    let item = h.get_by_label("Open its page").rect();
    assert!(item.left() >= at.x && item.left() < at.x + 10.0 && item.top() > at.y, "{item:?} from {at:?}");
    let menu = h.get_by_role(Role::Menu);
    assert_eq!(menu.accesskit_node().label().as_deref(), Some("!482"), "named by its title");
    h.get_by_label("Copy the link").click();
    h.run();
    h.run();
    assert_eq!(*h.state(), vec!["Copy the link"]);
    assert!(h.query_by_label("Open its page").is_none());
    assert!(!h.get_by_label("feat(api): GraphQL endpoint").is_focused(), "a right click leaves the focus alone");
}

#[test]
fn a_second_right_click_moves_the_menu() {
    let mut h = row_menu();
    let row = h.get_by_label("feat(api): GraphQL endpoint").rect();
    right_click(&mut h, row.left_center() + vec2(250.0, 0.0));
    let first = h.get_by_label("Open its page").rect();
    right_click(&mut h, row.left_center() + vec2(40.0, 0.0));
    let second = h.get_by_label("Open its page").rect();
    assert!((first.left() - second.left() - 210.0).abs() < 1.0, "{first:?} then {second:?}");
}

#[test]
fn the_menu_key_opens_a_context_menu_under_its_row_and_escape_goes_back_to_it() {
    for (modifiers, key) in [(Modifiers::NONE, Key::Menu), (Modifiers::SHIFT, Key::F10)] {
        let mut h = row_menu();
        h.get_by_label("feat(api): GraphQL endpoint").focus();
        h.run();
        h.key_press_modifiers(modifiers, key);
        h.run();
        h.run();
        let row = h.get_by_label("feat(api): GraphQL endpoint").rect();
        let item = h.get_by_label("Open its page");
        assert!(item.rect().top() > row.bottom() && item.rect().left() < row.left() + 10.0, "{:?}", item.rect());
        assert!(item.is_focused());
        h.key_press(Key::Escape);
        h.run();
        h.run();
        assert!(h.query_by_label("Open its page").is_none());
        assert!(h.get_by_label("feat(api): GraphQL endpoint").is_focused());
    }
}

#[test]
fn items_tick_what_is_on_and_can_leave_the_menu_open() {
    let mut h = harness((0usize, false, false), |ui, (sort, drafts, merged)| {
        let button = ui.add(Button::new("Display"));
        Menu::new(&button).show(|ui| {
            ui.add(MenuHeading::new("Sort by"));
            for (i, name) in ["Age", "Title"].into_iter().enumerate() {
                if ui.add(MenuItem::new(name).radio(*sort == i)).clicked() {
                    *sort = i;
                }
            }
            ui.add(MenuSeparator);
            for (name, on) in [("Drafts", drafts), ("Merged", merged)] {
                if ui.add(MenuItem::new(name).checked(*on).keep_open()).clicked() {
                    *on = !*on;
                }
            }
        });
    });
    h.get_by_label("Display").click();
    h.run();
    assert!(h.get_by_label("Age").is_focused(), "the heading takes no focus");
    let (age, title) = (h.get_by_label("Age"), h.get_by_label("Title"));
    assert_eq!((age.accesskit_node().role(), age.accesskit_node().toggled()), (Role::MenuItemRadio, Some(Toggled::True)));
    assert_eq!(title.accesskit_node().toggled(), Some(Toggled::False));
    assert_eq!(h.get_by_label("Drafts").accesskit_node().role(), Role::MenuItemCheckBox);
    for name in ["Drafts", "Merged"] {
        h.get_by_label(name).click();
        h.run();
    }
    assert_eq!(*h.state(), (0, true, true), "both in one go");
    assert_eq!(h.get_by_label("Drafts").accesskit_node().toggled(), Some(Toggled::True));
    h.get_by_label("Title").click();
    h.run();
    h.run();
    assert_eq!(h.state().0, 1);
    assert!(h.query_by_label("Title").is_none(), "a choice closes it");
}

/// The first item takes the focus when the menu opens, never again while it is open: whoever
/// opened it, the arrows go on from where they are.
#[test]
fn the_focus_stays_where_the_arrows_put_it_while_a_menu_is_open() {
    for by_the_app in [false, true] {
        let mut h = harness(by_the_app, move |ui, open| {
            let button = ui.add(Button::new("Snooze"));
            let menu = Menu::new(&button);
            let menu = if by_the_app { menu.open(open) } else { menu };
            menu.show(|ui| {
                for item in ["For 1 hour", "Until tomorrow", "Until Monday"] {
                    ui.add(MenuItem::new(item));
                }
            });
        });
        if !by_the_app {
            h.get_by_label("Snooze").click();
            h.run();
        }
        assert!(h.get_by_label("For 1 hour").is_focused());
        for item in ["Until tomorrow", "Until Monday"] {
            h.key_press(Key::ArrowDown);
            h.run();
            for _ in 0..5 {
                h.step();
                assert!(h.get_by_label(item).is_focused(), "{item}, opened by the app: {by_the_app}");
            }
        }
    }
}

#[test]
fn the_apps_flag_opens_a_menu_and_hears_it_close() {
    let mut h = harness((true, 0usize), |ui, (open, picks)| {
        let button = ui.add(Button::new("Snooze"));
        Menu::new(&button).align(egui::RectAlign::RIGHT_START).gap(12.0).open(open).show(|ui| {
            *picks += usize::from(ui.add(MenuItem::new("For 1 hour")).clicked());
        });
    });
    h.run();
    let (button, item) = (h.get_by_label("Snooze").rect(), h.get_by_label("For 1 hour"));
    assert!((item.rect().left() - button.right() - 18.0).abs() <= 1.0, "beside it: {:?} {button:?}", item.rect());
    assert!(item.is_focused(), "opened by the app, its first item takes the focus too");
    h.key_press(Key::Enter);
    h.run();
    h.run();
    assert_eq!(*h.state(), (false, 1));
    h.get_by_label("Snooze").click();
    h.run();
    assert!(h.state().0);
}
