//! The form controls: check boxes, radio groups, selects, text areas, number fields, form fields.

use super::*;
use egui::accesskit::{Role as AkRole, Toggled};
use egui::{Key, Ui, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};

fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    let mut h = Harness::builder().with_size(vec2(480.0, 420.0)).build_ui_state(ui, state);
    h.ctx.global_style_mut(|s| s.animation_time = 0.0);
    h.run();
    h
}

#[test]
fn a_check_box_toggles_by_click_and_space_and_says_its_state() {
    let mut h = harness((false, 0usize), |ui, (on, changes)| {
        *changes += usize::from(ui.add(Checkbox::new(on, "Also delete the token")).changed());
    });
    assert_eq!(h.get_by_label("Also delete the token").accesskit_node().toggled(), Some(Toggled::False));
    h.get_by_label("Also delete the token").click();
    h.run();
    assert_eq!(*h.state(), (true, 1));
    assert_eq!(h.get_by_label("Also delete the token").accesskit_node().role(), AkRole::CheckBox);
    assert_eq!(h.get_by_label("Also delete the token").accesskit_node().toggled(), Some(Toggled::True));
    h.get_by_label("Also delete the token").focus();
    h.run();
    h.key_press(Key::Space);
    h.run();
    assert_eq!(*h.state(), (false, 2));
}

#[test]
fn a_check_box_detail_is_its_description_and_a_mixed_one_checks_on_click() {
    let mut h = harness((false, true), |ui, (on, mixed)| {
        if ui.add(Checkbox::new(on, "All projects").detail("2 of 5 are shown").indeterminate(*mixed)).changed() {
            *mixed = false;
        }
        let mut alone = true;
        ui.add(Checkbox::new(&mut alone, "Hidden label").hide_label());
    });
    let node = h.get_by_label("All projects");
    assert_eq!(node.accesskit_node().toggled(), Some(Toggled::Mixed));
    assert_eq!(node.accesskit_node().description().as_deref(), Some("2 of 5 are shown"));
    node.click();
    h.run();
    assert_eq!(*h.state(), (true, false));
    assert!(h.query_by_label("Hidden label").is_some());
}

#[test]
fn a_radio_group_picks_by_click_and_arrows_and_is_named() {
    for cards in [false, true] {
        let mut h = harness(0usize, move |ui, chosen| {
            let group = RadioGroup::new(chosen, &["System", "Light", "Dark"]).details(&["Follows the desktop"]).name("Theme");
            ui.add(if cards { group.cards() } else { group });
        });
        assert_eq!(h.get_by_label("Theme").accesskit_node().role(), AkRole::RadioGroup);
        assert_eq!(h.get_by_label("System").accesskit_node().description().as_deref(), Some("Follows the desktop"));
        h.get_by_label("Dark").click();
        h.run();
        assert_eq!(*h.state(), 2);
        assert_eq!(h.get_by_label("Dark").accesskit_node().toggled(), Some(Toggled::True));
        h.get_by_label("Dark").focus();
        h.run();
        h.key_press(Key::ArrowDown);
        h.run();
        assert_eq!(*h.state(), 0, "wraps around");
        h.key_press(Key::ArrowUp);
        h.run();
        assert_eq!(*h.state(), 2);
    }
}

#[test]
fn a_select_opens_its_list_and_takes_the_option_picked() {
    let mut h = harness((1usize, 0usize), |ui, (chosen, changes)| {
        *changes += usize::from(Select::new(chosen, &["Design", "Development", "Review"]).name("Activity").show(ui).changed());
    });
    let field = h.get_by_label("Activity");
    assert_eq!(field.accesskit_node().role(), AkRole::ComboBox);
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Development"));
    assert!(h.query_by_label("Review").is_none(), "closed at first");
    h.get_by_label("Activity").click();
    h.run();
    h.get_by_label("Review").click();
    h.run();
    h.run();
    assert_eq!(*h.state(), (2, 1));
    assert!(h.query_by_label("Design").is_none(), "closed after the pick");
}

#[test]
fn a_select_list_is_as_wide_as_its_longest_option_within_the_window() {
    // The state: the chosen option, and the option's width as the kit draws it.
    let list = |option: &'static str| {
        let mut h = harness((1usize, 0.0f32), move |ui, (chosen, text)| {
            *text = ui.painter().layout_no_wrap(option.to_owned(), Kit::for_ui(ui).font(0.0), egui::Color32::WHITE).size().x;
            Select::new(chosen, &["None", option]).name("Compared with").width(60.0).show(ui);
        });
        let field = h.get_by_label("Compared with").rect();
        assert_eq!(h.get_by_label("Compared with").accesskit_node().value().as_deref(), Some(option), "the whole option, though cut on screen");
        h.get_by_label("Compared with").click();
        h.run();
        (field, h.get_by_label("None").rect(), h.state().1)
    };
    let (field, row, text) = list("Sleek Signal - 3.6.0");
    assert!(row.width() > field.width(), "{row:?} wider than the field {field:?}");
    assert!(row.width() >= text + 36.0, "{row:?} holds {text} and the tick");
    let (_, row, _) = list("Very long option Very long option Very long option Very long option Very long option");
    assert!(row.right() <= 480.0, "{row:?} stays in the window");
}

#[test]
fn a_select_list_stays_in_the_window_when_its_field_does_not() {
    // The list's frame as painted, with a field of this width in a window of 480 points.
    let list = |width: f32| {
        let mut h = harness(0usize, move |ui, chosen| {
            Select::new(chosen, &["None", "v2.4.0"]).name("Compared with").width(width).show(ui);
        });
        h.get_by_label("Compared with").click();
        h.run();
        let raised = Kit::get(&h.ctx).raised;
        let frame = h.output().shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == raised => Some(r.rect),
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| match s {
                egui::Shape::Rect(r) if r.fill == raised => Some(r.rect),
                _ => None,
            }),
            _ => None,
        });
        frame.unwrap()
    };
    for width in [470.0, 480.0, 900.0] {
        let list = list(width);
        assert!(list.left() >= 0.0 && list.right() <= 480.0, "{width}: {list:?} stays in the window");
        assert!(list.width() >= width.min(464.0), "{width}: {list:?} as wide as what shows of the field");
    }
}

#[test]
fn a_closed_select_steps_with_the_arrows_and_escape_closes_it() {
    let mut h = harness(usize::MAX, |ui, chosen| {
        Select::new(chosen, &["Design", "Development"]).name("Activity").placeholder("Pick one").show(ui);
    });
    h.get_by_label("Activity").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(*h.state(), 0, "from nothing to the first");
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(*h.state(), 1, "stops at the last");
    h.get_by_label("Activity").click();
    h.run();
    assert!(h.query_by_label("Design").is_some());
    h.key_press(Key::Escape);
    h.run();
    h.run();
    assert!(h.query_by_label("Design").is_none());
    assert_eq!(*h.state(), 1);
}

#[test]
fn a_text_area_takes_lines_up_to_its_limit() {
    let mut h = harness(String::new(), |ui, text| {
        TextArea::new(text).hint("Comment").char_limit(8).show(ui);
    });
    assert_eq!(h.get_by_label("Comment").accesskit_node().role(), AkRole::MultilineTextInput);
    h.get_by_label("Comment").focus();
    h.run();
    h.get_by_label("Comment").type_text("Reviewed the migration");
    h.run();
    assert_eq!(h.state(), "Reviewed");
}

#[test]
fn a_number_field_steps_within_its_range() {
    let mut h = harness((14.0f64, 0usize), |ui, (value, changes)| {
        *changes += usize::from(NumberField::new(value).range(1.0..=15.0).unit("minutes").name("Refresh every").show(ui).changed());
    });
    let node = h.get_by_label("Refresh every");
    assert_eq!(node.accesskit_node().role(), AkRole::SpinButton);
    assert_eq!(node.accesskit_node().numeric_value(), Some(14.0));
    assert_eq!(node.accesskit_node().max_numeric_value(), Some(15.0));
    h.get_by_label("Increase").click();
    h.run();
    assert_eq!(*h.state(), (15.0, 1));
    h.get_by_label("Increase").click();
    h.run();
    assert_eq!(*h.state(), (15.0, 1), "the top stops it");
    h.get_by_label("Refresh every").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(h.state().0, 13.0);
}

#[test]
fn a_number_field_reads_typed_text_and_keeps_its_value_on_nonsense() {
    let mut h = harness(2.5f64, |ui, value| {
        NumberField::new(value)
            .decimals(1)
            .range(0.0..=100.0)
            .name("Ratio")
            .format(|v| format!("{v:.1}").replace('.', ","))
            .parse(|s| s.trim().replace(',', ".").parse().ok())
            .show(ui);
    });
    assert_eq!(h.get_by_label("Ratio").accesskit_node().value().as_deref(), Some("2,5"), "spoken as written");
    h.get_by_label("Ratio").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.get_by_label("Ratio").type_text("7,26");
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 7.3, "rounded to one decimal");
    h.get_by_label("Ratio").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.get_by_label("Ratio").type_text("lots");
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 7.3);
    assert_eq!(h.get_by_label("Ratio").accesskit_node().numeric_value(), Some(7.3));
}

#[test]
fn a_form_field_names_its_control_and_describes_it_by_the_help_or_the_error() {
    let mut h = harness((String::new(), false), |ui, (text, wrong)| {
        let error = wrong.then_some("Branch names have no spaces");
        FormField::new("Tracked branches")
            .optional("optional")
            .help("Comma-separated")
            .error(error)
            .aside("2 / 5")
            .show(ui, |ui| Field::new(text).error(*wrong).show(ui));
    });
    let field = h.get_by_label("Tracked branches");
    assert_eq!(field.accesskit_node().role(), AkRole::TextInput);
    assert_eq!(field.accesskit_node().description().as_deref(), Some("Comma-separated"));
    h.state_mut().1 = true;
    h.run();
    assert_eq!(h.get_by_label("Tracked branches").accesskit_node().description().as_deref(), Some("Branch names have no spaces"));
    assert!(h.query_by_label("Comma-separated").is_none(), "the error takes the help's place");
}

/// The form controls stay `Send` and `Sync` (and unwind-safe when they hold no `&mut`), like the
/// rest of the kit.
#[test]
fn form_controls_keep_their_auto_traits() {
    fn auto<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    fn shared<T: Send + Sync>() {}
    auto::<FormField<'static>>();
    shared::<Checkbox<'static>>();
    shared::<RadioGroup<'static>>();
    shared::<Select<'static>>();
    shared::<Combobox<'static>>();
    shared::<TextArea<'static>>();
    shared::<NumberField<'static>>();
}

#[test]
fn a_number_field_writes_and_reads_the_regions_numbers() {
    let mut h = harness(1234.5f64, |ui, value| {
        let numbers = crate::localized::LocaleNumbers::from_tag("de");
        NumberField::new(value)
            .decimals(1)
            .width(90.0)
            .name("Budget")
            .format(move |v| numbers.format(v, 1..=1))
            .parse(|text| crate::localized::LocaleNumbers::from_tag("de").parse(text).ok())
            .show(ui);
    });
    assert_eq!(h.get_by_label("Budget").accesskit_node().value().as_deref(), Some("1.234,5"));
    h.get_by_label("Budget").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.get_by_label("Budget").type_text("2.000,25");
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 2000.3);
}

/// The number field, field by field: `(value, other text)`.
fn number_and_field(value: f64, decimals: usize) -> Harness<'static, (f64, String)> {
    harness((value, String::new()), move |ui, (value, other)| {
        Field::new(other).hint("Name").id_salt("other").show(ui);
        NumberField::new(value).decimals(decimals).range(0.0..=100.0).name("Count").show(ui);
    })
}

fn retype(h: &mut Harness<'static, (f64, String)>, text: &str) {
    h.get_by_label("Count").focus();
    h.run();
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.get_by_label("Count").type_text(text);
    h.run();
}

#[test]
fn a_number_field_refuses_nan() {
    let mut h = number_and_field(5.0, 0);
    retype(&mut h, "NaN");
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 5.0);
}

#[test]
fn a_number_fields_arrows_step_from_the_text_being_typed() {
    let mut h = number_and_field(2.0, 0);
    retype(&mut h, "20");
    h.key_press(Key::ArrowUp);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().0, 21.0);
}

#[test]
fn a_number_field_keeps_what_was_typed_when_a_field_above_takes_the_focus() {
    let mut h = number_and_field(2.0, 0);
    retype(&mut h, "42");
    h.get_by_label("Name").click();
    h.run();
    h.run();
    assert_eq!(h.state().0, 42.0);
}

#[test]
fn leaving_an_untouched_number_field_keeps_its_exact_value() {
    let mut h = number_and_field(1.234_567_89, 1);
    h.get_by_label("Count").focus();
    h.run();
    h.get_by_label("Name").click();
    h.run();
    h.run();
    assert_eq!(h.state().0, 1.234_567_89);
}

#[test]
fn radio_options_are_children_of_their_named_group() {
    let h = harness(0usize, |ui, chosen| {
        ui.add(RadioGroup::new(chosen, &["Light", "Dark"]).name("Theme"));
    });
    let option = h.get_by_label("Dark");
    // Up through the child `Ui`'s container, to the group.
    let mut node = option.accesskit_node().parent();
    while let Some(n) = node.as_ref().filter(|n| n.role() != AkRole::RadioGroup) {
        node = n.parent();
    }
    let group = node.expect("the option sits under a radio group");
    assert_eq!(group.label().as_deref(), Some("Theme"));
}

#[test]
fn a_click_outside_a_select_leaves_the_focus_where_it_went() {
    let mut h = harness((0usize, String::new()), |ui, (chosen, other)| {
        Field::new(other).hint("Name").id_salt("other").show(ui);
        Select::new(chosen, &["Design", "Development"]).name("Activity").show(ui);
    });
    h.get_by_label("Activity").click();
    h.run();
    assert!(h.query_by_label("Development").is_some());
    h.get_by_label("Name").click();
    h.run();
    h.run();
    assert!(h.query_by_label("Development").is_none(), "closed");
    assert!(h.get_by_label("Name").accesskit_node().is_focused(), "the field clicked keeps the focus");
}

#[test]
fn what_follows_a_radio_group_is_laid_out_below_it() {
    let h = harness((0usize, egui::Rect::NOTHING, egui::Rect::NOTHING), |ui, (chosen, group, next)| {
        *group = ui.add(RadioGroup::new(chosen, &["Light", "Dark"]).name("Theme")).rect;
        *next = ui.label("After").rect;
    });
    let (_, group, next) = *h.state();
    assert!(next.top() >= group.bottom(), "{next:?} overlaps {group:?}");
}

#[test]
fn a_selects_open_list_is_a_list_box_holding_its_options() {
    let mut h = harness(0usize, |ui, chosen| {
        Select::new(chosen, &["Design", "Development"]).name("Activity").show(ui);
    });
    h.get_by_label("Activity").click();
    h.run();
    let mut node = h.get_by_label("Development").accesskit_node().parent();
    while let Some(n) = node.as_ref().filter(|n| n.role() != AkRole::ListBox) {
        node = n.parent();
    }
    assert!(node.is_some(), "the options sit in a list box");
}

const COUNTRIES: &[&str] = &["Côte d’Ivoire", "Eswatini", "France", "Sweden", "Switzerland"];

#[test]
fn a_combobox_keeps_the_options_holding_what_is_typed_those_starting_with_it_first() {
    let folder = bevel_i18n::Folder::new("en");
    let folded: Vec<_> = COUNTRIES.iter().map(|c| folder.fold(c)).collect();
    let names = |query: &str| combobox::filter(&folded, query, &folder).into_iter().map(|(i, _)| COUNTRIES[i]).collect::<Vec<_>>();
    assert_eq!(names("sw"), ["Sweden", "Switzerland", "Eswatini"]);
    assert_eq!(names("COTE"), ["Côte d’Ivoire"], "accents and case aside");
    assert_eq!(names(""), COUNTRIES);
    assert!(names("atlantis").is_empty());
    let (_, matched) = &combobox::filter(&folded, "wat", &folder)[0];
    assert_eq!(&COUNTRIES[1][matched.clone().unwrap()], "wat");
}

#[test]
fn a_combobox_is_found_by_typing_and_picked_with_enter() {
    let mut h = harness((4usize, 0usize), |ui, (chosen, changes)| {
        *changes += usize::from(Combobox::new(chosen, COUNTRIES).name("Country").show(ui).changed());
    });
    let field = h.get_by_label("Country");
    assert_eq!(field.accesskit_node().role(), AkRole::ComboBox);
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Switzerland"));
    assert!(h.query_by_label("France").is_none(), "closed at first");
    h.get_by_label("Country").click();
    h.run();
    assert!(h.query_by_label("France").is_some(), "every option, open");
    h.get_by_label("Type to search").type_text("fra");
    h.run();
    assert!(h.query_by_label("Sweden").is_none(), "filtered");
    h.key_press(Key::Enter);
    h.run();
    h.run();
    assert_eq!(*h.state(), (2, 1));
    assert!(h.query_by_label("Type to search").is_none(), "closed after the pick");
    assert!(h.get_by_label("Country").accesskit_node().is_focused(), "the field has the focus back");
}

#[test]
fn a_combobox_moves_with_the_arrows_and_escape_keeps_the_choice() {
    let mut h = harness(0usize, |ui, chosen| {
        Combobox::new(chosen, COUNTRIES).name("Country").show(ui);
    });
    h.get_by_label("Country").click();
    h.run();
    h.get_by_label("Type to search").type_text("sw");
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    h.run();
    assert_eq!(*h.state(), 0, "Escape picks nothing");
    assert!(h.query_by_label("Sweden").is_none());
    h.get_by_label("Country").click();
    h.run();
    h.get_by_label("Type to search").type_text("sw");
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(COUNTRIES[*h.state()], "Switzerland", "the second of the starting ones");
}

#[test]
fn a_combobox_picks_by_click_says_when_nothing_matches_and_closes_on_a_click_outside() {
    let mut h = harness((usize::MAX, String::new()), |ui, (chosen, other)| {
        Field::new(other).hint("Name").id_salt("other").show(ui);
        Combobox::new(chosen, COUNTRIES).name("Country").placeholder("Pick a country").show(ui);
    });
    h.get_by_label("Country").click();
    h.run();
    h.get_by_label("Type to search").type_text("atlantis");
    h.run();
    assert!(h.query_by_label("No match for “atlantis”").is_some());
    h.get_by_label("Name").click();
    h.run();
    h.run();
    assert!(h.query_by_label("No match for “atlantis”").is_none(), "closed");
    assert_eq!(h.state().0, usize::MAX);
    h.get_by_label("Country").click();
    h.run();
    h.get_by_label("Eswatini").click();
    h.run();
    h.run();
    assert_eq!(h.state().0, 1);
}

#[test]
fn a_closed_combobox_steps_with_the_arrows_and_a_letter_opens_it_searching() {
    let mut h = harness(0usize, |ui, chosen| {
        Combobox::new(chosen, COUNTRIES).name("Country").show(ui);
    });
    h.get_by_label("Country").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(*h.state(), 1);
    h.get_by_label("Country").type_text("f");
    h.run();
    h.run();
    assert!(h.query_by_label("France").is_some());
    assert!(h.query_by_label("Sweden").is_none(), "the letter typed is the search");
}
