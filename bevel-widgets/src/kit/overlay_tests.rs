//! What organizes and overlays a window: links, removable chips, wells and command boxes,
//! sections that fold, tabs, list rows, menus and popovers, dialogs and toasts.

use super::*;
use egui::accesskit::Role as AkRole;
use egui::{Key, Ui, vec2};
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

#[test]
fn a_link_is_a_link_and_reports_its_click() {
    let mut h = harness(0usize, |ui, clicks| {
        *clicks += usize::from(ui.add(Link::new("Show in the table").icon(glyph::external)).clicked());
    });
    assert_eq!(h.get_by_label("Show in the table").accesskit_node().role(), AkRole::Link);
    h.get_by_label("Show in the table").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn a_removable_chip_goes_on_click_and_on_backspace() {
    let mut h = harness(0usize, |ui, removed| {
        *removed += usize::from(RemovableChip::new("label: backend").show(ui).removed);
        *removed += 10 * usize::from(RemovableChip::new("author: Marina").remove_name("Retirer author: Marina").show(ui).removed);
    });
    assert_eq!(h.get_by_label("Remove label: backend").accesskit_node().role(), AkRole::Button);
    h.get_by_label("Remove label: backend").click();
    h.run();
    assert_eq!(*h.state(), 1);
    h.get_by_label("Retirer author: Marina").focus();
    h.run();
    h.key_press(Key::Backspace);
    h.run();
    assert_eq!(*h.state(), 11);
}

#[test]
fn a_command_box_copies_its_text_whole() {
    let mut h = harness(0usize, |ui, copies| {
        ui.set_width(160.0);
        *copies += usize::from(ui.add(CommandBox::new("git cherry-pick -x a23fed53ec9dbf3e4aad09365ea823").copy_name("Copy the command")).clicked());
        Well::new().show(ui, |ui| ui.label("In a well"));
    });
    let node = h.get_by_label("Copy the command");
    assert_eq!(node.accesskit_node().role(), AkRole::Button);
    assert_eq!(node.accesskit_node().description().as_deref(), Some("git cherry-pick -x a23fed53ec9dbf3e4aad09365ea823"));
    h.get_by_label("Copy the command").click();
    h.step();
    let copied = h.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(t) if t.ends_with("ea823")));
    assert!(copied, "the whole text, not the shortened one");
    h.run();
    assert_eq!(*h.state(), 1);
    assert!(h.query_by_label("In a well").is_some());
}

#[test]
fn a_collapsible_folds_and_says_so_and_can_keep_its_state_in_the_app() {
    let mut h = harness(true, |ui, planning| {
        Collapsible::new("PEOPLE").summary("3").show(ui, |ui| ui.label("Renovate Bot"));
        Collapsible::new("PLANNING").open(planning).show(ui, |ui| ui.label("v2.4.0"));
    });
    assert_eq!(h.get_by_label("PEOPLE").accesskit_node().data().is_expanded(), Some(true));
    assert!(h.query_by_label("Renovate Bot").is_some());
    h.get_by_label("PEOPLE").click();
    h.run();
    assert!(h.query_by_label("Renovate Bot").is_none());
    assert_eq!(h.get_by_label("PEOPLE").accesskit_node().data().is_expanded(), Some(false));
    h.get_by_label("PLANNING").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert!(!*h.state(), "the app's flag flipped");
    assert!(h.query_by_label("v2.4.0").is_none());
}

#[test]
fn tabs_pick_by_click_and_arrows_in_both_forms() {
    for pills in [false, true] {
        let mut h = harness((0usize, 0usize), move |ui, (view, changes)| {
            let tabs = Tabs::new(view, &["Overview", "Changes", "Pipelines"]).counts(&[None, Some(12)]).name("Merge request");
            *changes += usize::from(ui.add(if pills { tabs.pills(3) } else { tabs }).changed());
        });
        assert_eq!(h.get_by_label("Merge request").accesskit_node().role(), AkRole::TabList);
        assert_eq!(h.get_by_label("Overview").accesskit_node().role(), AkRole::Tab);
        assert_eq!(h.get_by_label("Overview").accesskit_node().is_selected(), Some(true));
        h.get_by_label("Pipelines").click();
        h.run();
        assert_eq!(*h.state(), (2, 1));
        h.get_by_label("Pipelines").focus();
        h.run();
        h.key_press(Key::ArrowRight);
        h.run();
        assert_eq!(h.state().0, 0, "wraps around");
        assert_eq!(h.get_by_label("Overview").accesskit_node().is_selected(), Some(true));
    }
}

#[test]
fn a_list_row_is_an_option_selected_or_not_described_by_its_detail() {
    let mut h = harness(0usize, |ui, view| {
        for (i, (name, count)) in [("All", "46"), ("Waiting on me", "4")].into_iter().enumerate() {
            if ui.add(ListRow::new(name).trailing(count).selected(*view == i).leading(|p, r, c| glyph::dot(p, r, 6.0, c))).clicked() {
                *view = i;
            }
        }
        ui.add(ListRow::new("!200 feat(api): GraphQL endpoint").detail("Marina Graphetti · 21 min ago").keycap("Enter"));
    });
    assert_eq!(h.get_by_label("All").accesskit_node().role(), AkRole::ListBoxOption);
    assert_eq!(h.get_by_label("All").accesskit_node().is_selected(), Some(true));
    h.get_by_label("Waiting on me").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert_eq!(h.get_by_label("Waiting on me").accesskit_node().is_selected(), Some(true));
    let row = h.get_by_label("!200 feat(api): GraphQL endpoint");
    assert_eq!(row.accesskit_node().description().as_deref(), Some("Marina Graphetti · 21 min ago"));
}

#[test]
fn a_menu_opens_runs_the_item_picked_and_closes() {
    let mut h = harness(Vec::<&'static str>::new(), |ui, picked| {
        let button = ui.add(Button::new("Snooze"));
        Menu::new(&button).show(|ui| {
            for item in ["For 1 hour", "Until Monday"] {
                if ui.add(MenuItem::new(item).keycap("1")).clicked() {
                    picked.push(item);
                }
            }
            ui.add(MenuSeparator);
            if ui.add(MenuItem::new("Stop tracking").danger()).clicked() {
                picked.push("stop");
            }
        });
    });
    assert!(h.query_by_label("For 1 hour").is_none(), "closed at first");
    h.get_by_label("Snooze").click();
    h.run();
    assert_eq!(h.get_by_label("Until Monday").accesskit_node().role(), AkRole::MenuItem);
    h.get_by_label("Until Monday").click();
    h.run();
    h.run();
    assert_eq!(*h.state(), vec!["Until Monday"]);
    assert!(h.query_by_label("For 1 hour").is_none(), "closed after the pick");
    h.get_by_label("Snooze").click();
    h.run();
    h.key_press(Key::Escape);
    h.run();
    h.run();
    assert!(h.query_by_label("For 1 hour").is_none(), "Escape closes it");
}

#[test]
fn a_popover_shows_its_content_while_open() {
    let mut h = harness((), |ui, _| {
        let button = ui.add(Button::new("Due date"));
        Popover::new(&button).width(220.0).show(|ui| ui.label("December 2026"));
    });
    assert!(h.query_by_label("December 2026").is_none());
    h.get_by_label("Due date").click();
    h.run();
    assert!(h.query_by_label("December 2026").is_some());
}

#[test]
fn a_dialog_is_named_by_its_title_and_reports_its_close_and_buttons() {
    let mut h = harness((0usize, 0usize), |ui, (closes, saves)| {
        let shown = Dialog::new("log-time", "Log time").subtitle("#4271").icon(glyph::clock).hint("Esc", "to cancel").show(
            ui.ctx(),
            |ui| ui.label("Duration"),
            |ui| ui.add(Button::primary("Log time")).clicked(),
        );
        *closes += usize::from(shown.close);
        *saves += usize::from(shown.footer);
    });
    let dialog = h.get_by_role(AkRole::Dialog);
    assert_eq!(dialog.accesskit_node().label().as_deref(), Some("Log time"));
    assert!(h.query_by_label("Duration").is_some());
    h.get_by_label("Close").click();
    h.run();
    assert_eq!(h.state().0, 1);
    h.get_by_role_and_label(AkRole::Button, "Log time").click();
    h.run();
    assert_eq!(h.state().1, 1);
}

#[test]
fn a_toast_reports_its_action_and_its_dismissal() {
    let mut h = harness((0usize, 0usize), |ui, (actions, dismissals)| {
        let toast = Toast::new("Pipeline passed on !200").status(Status::Success).detail("feat(api)").action("Open").show(ui);
        *actions += usize::from(toast.action);
        *dismissals += usize::from(toast.dismissed);
    });
    assert_eq!(h.get_by_role(AkRole::Status).accesskit_node().label().as_deref(), Some("Pipeline passed on !200"));
    h.get_by_label("Open").click();
    h.run();
    h.get_by_label("Dismiss").click();
    h.run();
    assert_eq!(*h.state(), (1, 1));
}

/// The new controls stay `Send` and `Sync` like the rest of the kit.
#[test]
fn overlay_controls_keep_their_auto_traits() {
    fn shared<T: Send + Sync>() {}
    shared::<Link<'static>>();
    shared::<RemovableChip<'static>>();
    shared::<Well>();
    shared::<CommandBox<'static>>();
    shared::<Collapsible<'static>>();
    shared::<Tabs<'static>>();
    shared::<ListRow<'static>>();
    shared::<Menu<'static>>();
    shared::<MenuItem<'static>>();
    shared::<Popover<'static>>();
    shared::<Dialog<'static>>();
    shared::<Toast<'static>>();
}

#[test]
fn an_open_menu_focuses_its_first_item_and_moves_with_the_arrows() {
    let mut h = harness(Vec::<&'static str>::new(), |ui, picked| {
        let button = ui.add(Button::new("Snooze"));
        Menu::new(&button).show(|ui| {
            for item in ["For 1 hour", "Until Monday"] {
                if ui.add(MenuItem::new(item)).clicked() {
                    picked.push(item);
                }
            }
        });
    });
    h.get_by_label("Snooze").click();
    h.run();
    assert!(h.get_by_label("For 1 hour").is_focused(), "the first item takes the focus");
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Until Monday").is_focused());
    h.key_press(Key::Enter);
    h.run();
    h.run();
    assert_eq!(*h.state(), vec!["Until Monday"]);
}

#[test]
fn a_popover_closes_on_escape() {
    let mut h = harness((), |ui, _| {
        let button = ui.add(Button::new("Due date"));
        Popover::new(&button).show(|ui| ui.label("December 2026"));
    });
    h.get_by_label("Due date").click();
    h.run();
    assert!(h.query_by_label("December 2026").is_some());
    h.key_press(Key::Escape);
    h.run();
    h.run();
    assert!(h.query_by_label("December 2026").is_none());
}

#[test]
fn a_collapsible_keeps_its_state_from_frame_to_frame() {
    let mut h = harness((), |ui, _| {
        Collapsible::new("PEOPLE").show(ui, |ui| ui.label("Renovate Bot"));
    });
    h.get_by_label("PEOPLE").click();
    for _ in 0..5 {
        h.run();
    }
    assert!(h.query_by_label("Renovate Bot").is_none(), "still closed five frames later");
    h.get_by_label("PEOPLE").click();
    for _ in 0..5 {
        h.run();
    }
    assert!(h.query_by_label("Renovate Bot").is_some(), "still open five frames later");
}

#[test]
fn a_menu_grows_to_its_widest_item() {
    let long = "Until the end of the next release freeze window";
    let mut h = harness((), move |ui, _| {
        let button = ui.add(Button::new("Snooze"));
        Menu::new(&button).show(|ui| {
            ui.add(MenuItem::new("For 1 hour"));
            ui.add(MenuItem::new(long).keycap("4"));
        });
    });
    h.get_by_label("Snooze").click();
    for _ in 0..3 {
        h.run();
    }
    let item = h.get_by_label(long).rect();
    let text = h.ctx.fonts_mut(|f| f.layout_no_wrap(long.to_owned(), egui::FontId::proportional(13.0), egui::Color32::WHITE).size().x);
    assert!(item.width() > 180.0 && item.width() >= text, "{} wide for {text} of text", item.width());
    assert_eq!(h.get_by_label("For 1 hour").rect().width(), item.width(), "every item takes the menu's width");
}

#[test]
fn a_pick_gives_the_focus_back_to_the_menus_button() {
    let mut h = harness((), |ui, _| {
        let button = ui.add(Button::new("Snooze"));
        Menu::new(&button).show(|ui| ui.add(MenuItem::new("For 1 hour")));
    });
    h.get_by_label("Snooze").click();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    h.run();
    assert!(h.query_by_label("For 1 hour").is_none(), "closed");
    assert!(h.get_by_label("Snooze").is_focused(), "the focus is back on the button");
}

#[test]
fn tabs_have_a_name_without_one_given() {
    let mut h = harness(0usize, |ui, view| {
        ui.add(Tabs::new(view, &["Overview", "Changes"]));
    });
    h.run();
    assert!(h.query_by_label("Tabs").is_some());
}
