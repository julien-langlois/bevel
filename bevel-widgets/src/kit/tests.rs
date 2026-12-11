use super::*;
use egui::{Context, FullOutput, Key, Pos2, RawInput, Rect, Shape, Ui, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT as _, Queryable as _},
};
use paint::Crisp as _;

/// A harness showing `ui` on a stock-egui context, animations off.
fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    let mut h = Harness::builder().with_size(vec2(480.0, 420.0)).build_ui_state(ui, state);
    h.ctx.global_style_mut(|s| s.animation_time = 0.0);
    h.run();
    h
}

#[test]
fn a_kit_falls_back_on_the_visuals_then_round_trips_once_installed() {
    let ctx = Context::default();
    let fallback = Kit::get(&ctx);
    assert_eq!(fallback, Kit::from_visuals(&ctx.global_style().visuals));
    let mut kit = fallback.clone();
    kit.accent = Color32::from_rgb(1, 2, 3);
    kit.clone().install(&ctx);
    assert_eq!(Kit::get(&ctx), kit);
}

#[test]
fn the_kit_tone_follows_the_status() {
    let kit = Kit::from_visuals(&egui::Visuals::dark());
    assert_eq!(kit.tone(Status::Danger), kit.tones.danger);
    assert_eq!(kit.tone(Status::Success), kit.tones.success);
    assert_eq!(kit.tone(Status::default()), kit.tones.neutral);
}

#[test]
fn a_button_is_named_by_its_text_and_reports_clicks() {
    let mut h = harness(0usize, |ui, clicks| {
        *clicks += usize::from(ui.add(Button::primary("Save")).clicked());
        ui.add(Button::new("Export").icon(glyph::search));
    });
    h.get_by_label("Save").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert!(h.query_by_label("Export").is_some());
}

#[test]
fn a_button_presses_with_the_keyboard() {
    let mut h = harness(0usize, |ui, clicks| {
        *clicks += usize::from(ui.add(Button::new("Refresh")).clicked());
    });
    h.get_by_label("Refresh").focus();
    h.run();
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn the_width_a_button_announces_is_the_one_it_takes() {
    let mut h = harness((0.0f32, 0.0f32), |ui, (planned, taken)| {
        let button = Button::new("Copy the weekly digest").icon(glyph::check);
        *planned = button.width(ui);
        *taken = ui.add(button).rect.width();
    });
    h.run();
    let (planned, taken) = *h.state();
    assert!((planned - taken).abs() < 0.01, "{planned} vs {taken}");
}

#[test]
fn a_switch_flips_on_click_and_on_space_and_says_so() {
    let mut h = harness((false, 0usize), |ui, (on, changes)| {
        *changes += usize::from(ui.add(Switch::new(on, "Hide zeros")).changed());
    });
    h.get_by_label("Hide zeros").click();
    h.run();
    assert_eq!(*h.state(), (true, 1));
    h.get_by_label("Hide zeros").focus();
    h.run();
    h.key_press(Key::Space);
    h.run();
    assert_eq!(*h.state(), (false, 2));
}

#[test]
fn a_switch_without_its_label_keeps_the_accessible_name() {
    let mut h = harness(false, |ui, on| {
        ui.add(Switch::new(on, "Notifications").hide_label());
    });
    h.get_by_label("Notifications").click();
    h.run();
    assert!(*h.state());
}

#[test]
fn a_segmented_control_picks_by_click_and_by_arrow_keys() {
    const OPTIONS: &[&str] = &["Day", "Week", "Month"];
    let mut h = harness((0usize, 0usize), |ui, (selected, changes)| {
        *changes += usize::from(ui.add(Segmented::new(selected, OPTIONS)).changed());
    });
    h.get_by_label("Month").click();
    h.run();
    assert_eq!(*h.state(), (2, 1));
    h.get_by_label("Month").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().0, 0, "wraps to the first option");
    h.key_press(Key::ArrowLeft);
    h.run();
    assert_eq!(h.state().0, 2, "and back to the last");
    // Clicking the chosen option changes nothing.
    let before = h.state().1;
    h.get_by_label("Month").click();
    h.run();
    assert_eq!(h.state().1, before);
}

#[test]
fn a_segmented_control_leaves_an_index_out_of_range_until_a_choice() {
    let mut h = harness(9usize, |ui, selected| {
        ui.add(Segmented::new(selected, &["A", "B"]));
    });
    h.run();
    assert_eq!(*h.state(), 9);
    // The last option is not shown as chosen, so a click on it repairs the index too.
    h.get_by_label("B").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn a_filter_chip_toggles() {
    let mut h = harness(false, |ui, on| {
        ui.add(FilterChip::new(on, "Has conflicts"));
    });
    h.get_by_label("Has conflicts").click();
    h.run();
    assert!(*h.state());
}

#[test]
fn a_counter_caps_at_99_plus() {
    assert_eq!(Counter::new(4).text(), "4");
    assert_eq!(Counter::new(99).text(), "99");
    assert_eq!(Counter::new(100).text(), "99+");
}

#[test]
fn contrasting_text_is_dark_on_light_fills_and_white_on_dark_ones() {
    assert_eq!(chips::contrasting(Color32::from_rgb(0xf5, 0xc0, 0x60)), Color32::from_rgb(0x16, 0x16, 0x16));
    assert_eq!(chips::contrasting(Color32::from_rgb(0x0b, 0x6f, 0xc6)), Color32::WHITE);
    // Around mid grey the dark text is not pure black: the choice follows the real ratios.
    let grey = Color32::from_rgb(0x76, 0x76, 0x76);
    let chosen = chips::contrasting(grey);
    assert_eq!(chosen, Color32::WHITE);
    assert!(chips::contrast(chosen, grey) >= 4.5);
}

#[test]
fn avatars_take_two_initials_whatever_the_script() {
    assert_eq!(Avatar::initials("Jane Doe"), "JD");
    assert_eq!(Avatar::initials("élodie   martin-roux extra"), "ÉM");
    assert_eq!(Avatar::initials("(bot) deploy"), "BD");
    assert_eq!(Avatar::initials(""), "");
}

#[test]
fn a_callout_reports_its_dismissal() {
    let mut h = harness(0usize, |ui, dismissed| {
        let out = Callout::new("Since last session: 1 merged").status(Status::Info).dismissible().show(ui);
        *dismissed += usize::from(out.dismissed);
    });
    assert!(h.query_by_label("Since last session: 1 merged").is_some());
    h.get_by_label("Dismiss").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn an_empty_state_returns_its_action() {
    let mut h = harness(0usize, |ui, clicks| {
        if let Some(r) = EmptyState::new("No merge requests").text("Nothing waits on you.").action("Add a project").show(ui) {
            *clicks += usize::from(r.clicked());
        }
    });
    h.get_by_label("Add a project").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

#[test]
fn a_field_clears_with_its_button_and_says_it_changed() {
    let mut h = harness((String::from("rebase"), 0usize), |ui, (text, changes)| {
        *changes += usize::from(Field::new(text).hint("Search").search_icon().show(ui).changed());
    });
    assert!(h.query_by_label("Search").is_some());
    h.get_by_label("Clear").click();
    h.run();
    assert_eq!(h.state().0, "");
    assert!(h.state().1 >= 1);
    assert!(h.query_by_label("Clear").is_none(), "no clear button on an empty field");
}

#[test]
fn bars_survive_odd_values() {
    let mut h = harness((), |ui, _| {
        ui.add(ProgressBar::new(f32::NAN));
        ui.add(ProgressBar::new(7.0).label("Quota"));
        ui.add(StackedBar::new(&[]));
        ui.add(StackedBar::new(&[(0.0, Color32::RED), (f32::INFINITY, Color32::BLUE), (-3.0, Color32::GREEN)]));
        ui.add(StackedBar::new(&[(3.0, Color32::RED), (1.0, Color32::BLUE)]));
    });
    h.run();
    assert!(h.query_by_label("Quota").is_some());
}

#[test]
fn figures_and_structure_name_themselves() {
    let h = harness((), |ui, _| {
        Stat::new("Blocked", "4").caption("of 16 open MRs").trend(Trend::UpBad, "+2").show(ui);
        ui.add(MetricRow::new("Conflicts", "1"));
        ui.add(SectionHeader::new("DELIVERY FLOW").hint("Count now"));
        ui.add(Divider::new());
        ui.add(LegendItem::new(Color32::RED, "Merged").value("3"));
        ui.add(Shortcut::new(&["Ctrl", "K"]).description("Search"));
        ui.add(StatusDot::new(Color32::GREEN).label("Pipeline passed"));
        ui.add(Avatar::new("Jane Doe"));
        ui.add(Badge::new("MERGED", Tone::new(Color32::DARK_GREEN, Color32::LIGHT_GREEN)).strong());
        ui.add(Counter::new(12));
        KeyValues::new().show(ui, |rows| rows.text("Author", "Ada Lovelace"));
        Card::new().title("Attention").show(ui, |ui| ui.label("body"));
    });
    for label in
        ["Blocked: 4 (up +2)", "Conflicts: 1", "DELIVERY FLOW", "Merged 3", "Ctrl+K: Search", "Pipeline passed", "Jane Doe", "MERGED", "12", "Author"]
    {
        assert!(h.query_by_label(label).is_some(), "{label}");
    }
}

/// For each non-text shape `paint` draws at `ppp`: the coverage (0–1) of each device pixel row
/// its mesh crosses, sampled at the rows' centres as a rasterizer does, from the mesh's vertical
/// alpha profile. Only for shapes whose vertices share their x extents (rules, bars, frames).
fn row_coverage(ppp: f32, paint: impl Fn(&mut Ui)) -> Vec<Vec<f32>> {
    let ctx = Context::default();
    ctx.set_pixels_per_point(ppp);
    let mut output = FullOutput::default();
    for _ in 0..2 {
        output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0))), ..Default::default() }, |ui| {
            paint(ui);
        });
        output.textures_delta.clear();
    }
    output
        .shapes
        .into_iter()
        .filter(|s| !matches!(s.shape, Shape::Text(_)))
        .map(|shape| {
            let mut profile: Vec<(f32, f32)> = ctx
                .tessellate(vec![shape], ppp)
                .into_iter()
                .filter_map(|p| match p.primitive {
                    egui::epaint::Primitive::Mesh(mesh) => Some(mesh),
                    egui::epaint::Primitive::Callback(_) => None,
                })
                .flat_map(|mesh| mesh.vertices)
                .map(|v| (v.pos.y * ppp, f32::from(v.color.a()) / 255.0))
                .collect();
            profile.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)));
            let (top, bottom) = (profile.first().map_or(0.0, |p| p.0), profile.last().map_or(0.0, |p| p.0));
            let alpha_at = |y: f32| {
                let mut best: f32 = 0.0;
                for pair in profile.windows(2) {
                    let ((y0, a0), (y1, a1)) = (pair[0], pair[1]);
                    if y0 <= y && y <= y1 {
                        let t = if y1 > y0 { (y - y0) / (y1 - y0) } else { 0.0 };
                        best = best.max(a0 + (a1 - a0) * t);
                    }
                }
                best
            };
            ((top.floor() as i32)..=(bottom.ceil() as i32)).map(|row| alpha_at(row as f32 + 0.5)).collect()
        })
        .collect()
}

fn assert_crisp(ppp: f32, what: &str, coverage: &[f32]) {
    for (row, alpha) in coverage.iter().enumerate() {
        assert!(*alpha < 0.02 || *alpha > 0.98, "{what} at {ppp}: row {row} is {alpha:.2} covered, a smeared edge ({coverage:?})");
    }
}

#[test]
fn a_hairline_fills_exactly_one_device_pixel_row_at_fractional_scales() {
    for ppp in [1.0, 1.25, 1.5, 1.75, 2.0] {
        for y in [10.0, 10.3, 10.5, 10.9] {
            let shapes = row_coverage(ppp, |ui| ui.painter().hairline_h(egui::Rangef::new(5.0, 50.0), y, Color32::WHITE));
            assert_eq!(shapes.len(), 1);
            assert_crisp(ppp, "hairline", &shapes[0]);
            assert_eq!(shapes[0].iter().filter(|a| **a > 0.98).count(), 1, "one full row at {ppp} {y}: {:?}", shapes[0]);
        }
    }
}

#[test]
fn bars_and_dividers_keep_their_edges_on_device_pixels() {
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        let shapes = row_coverage(ppp, |ui| {
            ui.add_space(3.3);
            ui.add(Divider::new());
            let rect = ui.allocate_exact_size(vec2(120.0, 7.3), egui::Sense::hover()).0;
            ui.painter().crisp_fill(rect, 0, Color32::WHITE);
            let rect = ui.allocate_exact_size(vec2(120.0, 9.6), egui::Sense::hover()).0;
            ui.painter().crisp_frame(rect, 0, Color32::TRANSPARENT, Color32::WHITE);
        });
        assert_eq!(shapes.len(), 3);
        for coverage in &shapes {
            assert_crisp(ppp, "bar or rule", coverage);
        }
    }
}

/// The text shapes `paint` emits, as (galley section colors, paint-time fallback color).
fn text_colors(kit: Kit, paint: impl Fn(&mut Ui)) -> Vec<(Vec<Color32>, Color32)> {
    let ctx = Context::default();
    kit.install(&ctx);
    let mut output = FullOutput::default();
    for _ in 0..2 {
        output =
            ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))), ..Default::default() }, |ui| paint(ui));
        output.textures_delta.clear();
    }
    output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            Shape::Text(text) => Some((text.galley.job.sections.iter().map(|s| s.format.color).collect(), text.fallback_color)),
            _ => None,
        })
        .collect()
}

#[test]
fn state_colored_labels_take_their_color_when_painted() {
    let kit = Kit::from_visuals(&egui::Visuals::light());
    let shapes = text_colors(kit.clone(), |ui| {
        ui.add(Button::new("Export"));
        ui.add(Button::new("Refresh").variant(Variant::Ghost));
        ui.add(Segmented::new(&mut 0, &["Day", "Week"]));
        ui.add(FilterChip::new(&mut false, "Mine"));
        ui.add(Switch::new(&mut false, "Hide zeros"));
    });
    assert_eq!(shapes.len(), 6);
    for (sections, fallback) in shapes {
        assert!(sections.iter().all(|c| *c == Color32::PLACEHOLDER), "laid out in a fixed color: {sections:?}");
        assert_ne!(fallback, Color32::WHITE, "white text on a light surface");
    }
}

#[test]
fn medium_buttons_follow_the_kit_control_height() {
    let mut kit = Kit::from_visuals(&egui::Visuals::dark());
    kit.control_height = 36.0;
    let mut h = harness(0.0f32, |ui, height| *height = ui.add(Button::new("Save")).rect.height());
    kit.install(&h.ctx);
    h.run();
    assert_eq!(*h.state(), 38.0);
}

#[test]
fn a_missing_text_family_falls_back_instead_of_panicking() {
    let mut kit = Kit::from_visuals(&egui::Visuals::dark());
    kit.strong = egui::FontFamily::Name("removed-by-another-font-stack".into());
    kit.medium = kit.strong.clone();
    let shapes = text_colors(kit, |ui| {
        assert_eq!(Kit::for_ui(ui).strong, egui::FontFamily::Proportional);
        ui.add(Button::primary("Save"));
        ui.add(Badge::new("MERGED", Tone::new(Color32::DARK_GREEN, Color32::LIGHT_GREEN)).strong());
    });
    assert_eq!(shapes.len(), 2);
}

#[test]
fn unsalted_fields_keep_their_own_identity() {
    let mut h = harness((String::from("one"), String::from("two")), |ui, (a, b)| {
        Field::new(a).hint("First").show(ui);
        Field::new(b).hint("Second").show(ui);
    });
    assert_eq!(h.query_all_by_label("Clear").count(), 2);
    h.query_all_by_label("Clear").last().unwrap().click();
    h.run();
    assert_eq!((h.state().0.as_str(), h.state().1.as_str()), ("one", ""));
}

#[test]
fn identical_unsalted_segmented_controls_do_not_collide() {
    const OPTIONS: &[&str] = &["Day", "Week"];
    let mut h = harness((0usize, 0usize), |ui, (a, b)| {
        ui.add(Segmented::new(a, OPTIONS));
        ui.add(Segmented::new(b, OPTIONS));
    });
    assert_eq!(h.query_all_by_label("Week").count(), 2);
    h.query_all_by_label("Week").last().unwrap().click();
    h.run();
    assert_eq!(*h.state(), (0, 1));
}

#[test]
fn the_clear_button_shows_when_it_has_focus() {
    let focused = |focus: bool| {
        let mut h = harness(String::from("rebase"), |ui, text| {
            Field::new(text).hint("Search").show(ui);
        });
        if focus {
            h.get_by_label("Clear").focus();
        }
        h.run();
        h.run();
        h.output().shapes.len()
    };
    assert!(focused(true) > focused(false), "no focus ring on the clear button");
}

/// The right-most x, in device pixels, of the opaque vertices `paint` draws at `ppp`.
fn opaque_right(ppp: f32, paint: impl Fn(&mut Ui)) -> f32 {
    let ctx = Context::default();
    ctx.set_pixels_per_point(ppp);
    let mut output = FullOutput::default();
    for _ in 0..2 {
        output =
            ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 100.0))), ..Default::default() }, |ui| paint(ui));
        output.textures_delta.clear();
    }
    ctx.tessellate(output.shapes, ppp)
        .into_iter()
        .filter_map(|p| match p.primitive {
            egui::epaint::Primitive::Mesh(mesh) => Some(mesh),
            egui::epaint::Primitive::Callback(_) => None,
        })
        .flat_map(|mesh| mesh.vertices)
        .filter(|v| v.color.a() == 255)
        .map(|v| v.pos.x * ppp)
        .fold(f32::NEG_INFINITY, f32::max)
}

#[test]
fn a_tiny_last_share_stays_inside_the_track() {
    // A 100-point bar whose last share is far under a pixel: its forced one-pixel sliver used to
    // be drawn from the track's right edge outward, one pixel past it.
    for ppp in [1.0, 1.25, 2.0] {
        let right = opaque_right(ppp, |ui| {
            ui.scope(|ui| {
                ui.set_max_width(100.0);
                ui.add(StackedBar::new(&[(9999.0, Color32::RED), (1.0, Color32::BLUE)]));
            });
        });
        let track_edge = (ui_left(ppp) + 100.0) * ppp;
        assert!(right <= track_edge + 1e-3, "{ppp}: a segment ends at {right} device px, past the track's edge at {track_edge}");
    }
}

/// Where a `Ui`'s content starts on a fresh context at `ppp` (the central panel's margin).
fn ui_left(ppp: f32) -> f32 {
    let ctx = Context::default();
    ctx.set_pixels_per_point(ppp);
    let mut left = 0.0;
    let mut output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 100.0))), ..Default::default() }, |ui| {
        left = ui.max_rect().left();
    });
    output.textures_delta.clear();
    left
}

#[test]
fn huge_finite_shares_still_split_the_bar() {
    let colors = |parts: &'static [(f32, Color32)]| {
        let ctx = Context::default();
        let mut output = FullOutput::default();
        for _ in 0..2 {
            output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 100.0))), ..Default::default() }, |ui| {
                ui.add(StackedBar::new(parts));
            });
            output.textures_delta.clear();
        }
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                Shape::Rect(r) => Some(r.fill),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let fills = colors(&[(3e38, Color32::RED), (3e38, Color32::BLUE)]);
    assert!(fills.contains(&Color32::RED) && fills.contains(&Color32::BLUE), "{fills:?}");
}

#[test]
fn an_icon_only_button_takes_the_name_it_is_given() {
    let mut h = harness(0usize, |ui, clicks| {
        *clicks += usize::from(ui.add(Button::new("").icon(glyph::search).name("Search")).clicked());
        ui.add(Button::new("Copy").name("Copy the checklist"));
    });
    h.get_by_label("Search").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert!(h.query_by_label("Copy the checklist").is_some());
    assert!(h.query_by_label("Copy").is_none());
}

#[test]
fn a_choice_chip_reads_as_a_radio_button_and_reports_clicks() {
    let mut h = harness(0usize, |ui, picked| {
        for (i, name) in ["Reviewer", "Release manager"].into_iter().enumerate() {
            if ui.add(ChoiceChip::new(*picked == i, name)).clicked() {
                *picked = i;
            }
        }
        ui.add(ChoiceChip::new(true, "Today").solid());
    });
    h.get_by_label("Release manager").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert_eq!(h.get_by_label("Release manager").accesskit_node().role(), egui::accesskit::Role::RadioButton);
    assert_eq!(h.get_by_label("Release manager").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_eq!(h.get_by_label("Reviewer").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
}

#[test]
fn a_legend_chip_is_named_with_its_count_and_reports_clicks() {
    let mut h = harness(0usize, |ui, clicks| {
        let tone = Kit::get(ui.ctx()).tones.danger;
        *clicks += usize::from(ui.add(LegendChip::new("Conflict", "1", tone).selected(true)).clicked());
        ui.add(LegendChip::new("Draft", "0", tone).dimmed(true).outlined().count_in_tone());
    });
    h.get_by_label("Conflict 1").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert_eq!(h.get_by_label("Conflict 1").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert!(h.query_by_label("Draft 0").is_some());
}

#[test]
fn a_metric_row_reports_clicks_only_when_clickable() {
    let mut h = harness(0usize, |ui, clicks| {
        *clicks += usize::from(ui.add(MetricRow::new("Blocked", "4").clickable(true).trend(Trend::UpBad, "2")).clicked());
        let warning = Kit::get(ui.ctx()).tones.warning;
        ui.add(MetricRow::new("Conflicts", "0").dimmed(true).indent(12.0).icon(glyph::check).trend(Trend::UpBad, "1").trend_tone(warning));
    });
    h.get_by_label("Blocked: 4 (up 2)").click();
    h.run();
    assert_eq!(*h.state(), 1);
    assert_eq!(h.get_by_label("Blocked: 4 (up 2)").accesskit_node().role(), egui::accesskit::Role::Button);
    assert_eq!(h.get_by_label("Conflicts: 0 (up 1)").accesskit_node().role(), egui::accesskit::Role::Label);
}

#[test]
fn a_callout_paints_its_own_sign_in_its_tone_and_shows_its_body() {
    let tone = Tone::new(Color32::from_rgb(10, 20, 30), Color32::from_rgb(200, 100, 50));
    let mut h = harness(Vec::<Color32>::new(), move |ui, painted| {
        painted.clear();
        Callout::new("").title("Freeze from Friday").tone(tone).icon(|_, _, color| painted.push(color)).show_with(ui, |ui| {
            ui.label("Deployments to production wait until Monday");
        });
        EmptyState::new("No merge request").icon(|_, _, color| painted.push(color)).show(ui);
    });
    h.run();
    assert_eq!(h.state().first(), Some(&tone.fg));
    assert_eq!(h.state().len(), 2, "the empty state's own icon is painted too");
    assert!(h.query_by_label("Deployments to production wait until Monday").is_some());
}

#[test]
fn a_badge_with_a_lead_is_wider_than_without() {
    let mut h = harness((0.0f32, 0.0f32, 0.0f32), |ui, (plain, dot, icon)| {
        let tone = Kit::get(ui.ctx()).tones.success;
        *plain = ui.add(Badge::new("Running", tone)).rect.width();
        *dot = ui.add(Badge::new("Running", tone).dot()).rect.width();
        *icon = ui.add(Badge::new("Running", tone).icon(glyph::check)).rect.width();
    });
    h.run();
    let (plain, dot, icon) = *h.state();
    assert!(dot > plain + 10.0 && icon > plain + 10.0, "{plain} {dot} {icon}");
}

#[test]
fn a_password_field_has_no_clear_button() {
    let mut h = harness(String::from("glpat-secret"), |ui, text| {
        Field::new(text).hint("Token").password(true).error(true).mono().show(ui);
    });
    h.run();
    assert!(h.query_by_label("Clear").is_none());
    assert!(h.query_by_label("Token").is_some());
}

#[test]
fn card_frames_outline_one_device_pixel_at_the_current_scale() {
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        let ctx = Context::default();
        ctx.set_pixels_per_point(ppp);
        let mut stroke = 0.0;
        let mut output =
            ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0))), ..Default::default() }, |ui| {
                stroke = Card::new().frame_for(ui).stroke.width;
            });
        output.textures_delta.clear();
        assert!((stroke * ppp - 1.0).abs() < 1e-4, "{ppp}: {stroke}");
        assert_eq!(Card::new().frame(&Kit::get(&ctx)).stroke.width, 1.0);
    }
}

#[test]
fn stat_bars_mark_the_current_period_in_the_accent() {
    let ctx = Context::default();
    let kit = Kit::get(&ctx);
    let mut output = FullOutput::default();
    for _ in 0..2 {
        output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 300.0))), ..Default::default() }, |ui| {
            Stat::new("Merged", "12").bars(&[Some(3.0), None, Some(8.0), Some(12.0)]).caption("this week").caption_color(Color32::RED).show(ui);
        });
        output.textures_delta.clear();
    }
    let fills: Vec<Color32> = output
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            Shape::Rect(r) => Some(r.fill),
            _ => None,
        })
        .collect();
    assert_eq!(fills.iter().filter(|c| **c == kit.accent).count(), 1, "{fills:?}");
    assert_eq!(fills.iter().filter(|c| **c == kit.accent.gamma_multiply(0.35)).count(), 2, "{fills:?}");
}

#[test]
fn a_callout_puts_its_trailing_action_at_its_right_and_keeps_the_dismiss_last() {
    let mut h = harness(0usize, |ui, clicks| {
        let shown = Callout::new("GitLab API returned 502 Bad Gateway")
            .title("1 MR could not be refreshed")
            .status(Status::Danger)
            .dismissible()
            .show_trailing(ui, |ui| {
                *clicks += usize::from(ui.add(Button::new("Retry")).clicked());
            });
        assert!(!shown.dismissed);
    });
    let text = h.get_by_label("GitLab API returned 502 Bad Gateway").rect();
    let retry = h.get_by_label("Retry").rect();
    let dismiss = h.get_by_label("Dismiss").rect();
    assert!(retry.left() > text.right(), "{text:?} {retry:?}");
    assert!(dismiss.left() > retry.right(), "{retry:?} {dismiss:?}");
    h.get_by_label("Retry").click();
    h.run();
    assert_eq!(*h.state(), 1);
}

/// Kit widgets stay `Send`, `Sync` and unwind-safe: losing one breaks downstream code (semver).
#[test]
fn widgets_keep_their_auto_traits() {
    fn auto<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    auto::<Badge<'static>>();
    auto::<Callout<'static>>();
    auto::<EmptyState<'static>>();
    auto::<MetricRow<'static>>();
    auto::<Stat<'static>>();
    auto::<ChoiceChip<'static>>();
    auto::<LegendChip<'static>>();
}

#[test]
fn a_trend_is_spoken_with_its_direction_or_the_apps_words() {
    let h = harness((), |ui, ()| {
        ui.add(MetricRow::new("Blocked", "4").trend(Trend::UpBad, "2"));
        ui.add(MetricRow::new("Waiting", "3").trend(Trend::DownGood, "2"));
        ui.add(MetricRow::new("Merged", "9").trend(Trend::Flat, "0").trend_name("same as last week"));
        Stat::new("Lead time", "2d").trend(Trend::DownGood, "1d").show(ui);
    });
    assert!(h.query_by_label("Blocked: 4 (up 2)").is_some());
    assert!(h.query_by_label("Waiting: 3 (down 2)").is_some());
    assert!(h.query_by_label("Merged: 9 (same as last week)").is_some());
    assert!(h.query_by_label("Lead time: 2d (down 1d)").is_some());
}

#[test]
fn a_focused_clickable_metric_row_shows_the_focus_ring() {
    let mut h = harness((), |ui, ()| {
        ui.add(MetricRow::new("Blocked", "4").clickable(true));
    });
    let focus = Kit::get(&h.ctx).focus;
    let rings = |h: &Harness<'_, ()>| h.output().shapes.iter().filter(|s| matches!(&s.shape, Shape::Rect(r) if r.stroke == focus)).count();
    assert_eq!(rings(&h), 0);
    h.get_by_label("Blocked: 4").focus();
    h.run();
    assert_eq!(rings(&h), 1);
}

#[test]
fn a_password_field_reads_as_a_password_input() {
    let h = harness((String::new(), String::new()), |ui, (token, name)| {
        Field::new(token).hint("Token").password(true).show(ui);
        Field::new(name).hint("Name").show(ui);
    });
    assert_eq!(h.get_by_label("Token").accesskit_node().role(), egui::accesskit::Role::PasswordInput);
    assert_eq!(h.get_by_label("Name").accesskit_node().role(), egui::accesskit::Role::TextInput);
}

#[test]
fn every_bar_fits_however_many_periods() {
    for (width, n) in [(100.0, 31), (100.0, 1), (300.0, 12), (10.0, 52)] {
        let (bar, gap) = stat::bar_layout(width, n);
        assert!(bar >= gap && gap >= 0.0, "{width} {n}: {bar} {gap}");
        assert!((bar * n as f32 + gap * (n as f32 - 1.0) - width).abs() < 0.01, "{width} {n}: {bar} {gap}");
    }
    assert_eq!(stat::bar_layout(300.0, 12).1, 4.0);
}

#[test]
fn segments_are_children_of_their_group_and_what_follows_sits_below() {
    let h = harness((0usize, Rect::NOTHING, Rect::NOTHING), |ui, (chosen, group, next)| {
        *group = ui.add(Segmented::new(chosen, &["4 weeks", "Quarter"])).rect;
        *next = ui.label("After").rect;
    });
    let mut node = h.get_by_label("Quarter").accesskit_node().parent();
    while let Some(n) = node.as_ref().filter(|n| n.role() != egui::accesskit::Role::RadioGroup) {
        node = n.parent();
    }
    assert_eq!(node.expect("the segment sits under its radio group").label().as_deref(), Some("4 weeks, Quarter"));
    let (_, group, next) = *h.state();
    assert!(next.top() >= group.bottom(), "{next:?} overlaps {group:?}");
}

#[test]
fn text_centred_by_its_capitals_keeps_their_middle_on_the_line() {
    let ctx = Context::default();
    let mut output = ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 100.0))), ..Default::default() }, |ui| {
        let painter = ui.painter();
        let font = egui::FontId::proportional(14.0);
        let cap = paint::cap_height(painter, &font);
        assert!((0.55 * 14.0..0.85 * 14.0).contains(&cap), "{cap}");
        let galley = painter.layout_no_wrap("Milestones due".to_owned(), font, Color32::WHITE);
        let center = 50.0;
        let top = paint::cap_centred_top(painter, &galley, center);
        // The capitals' middle is on the line.
        let row = &galley.rows[0];
        let baseline = top + row.pos.y + row.glyphs[0].pos.y;
        assert!((baseline - cap / 2.0 - center).abs() < 0.01);
    });
    output.textures_delta.clear();
}

/// `cap_height` is in points: the same at 100 % and 200 % (within a device pixel of rounding),
/// as egui gives a glyph's ink size in points, its atlas pixels divided by the scale.
#[test]
fn a_font_s_cap_height_is_in_points_at_every_scale() {
    let cap_at = |ppp: f32| {
        let ctx = Context::default();
        ctx.set_pixels_per_point(ppp);
        let mut cap = 0.0;
        let mut output =
            ctx.run_ui(RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(300.0, 100.0))), ..Default::default() }, |ui| {
                cap = paint::cap_height(ui.painter(), &egui::FontId::proportional(14.0));
            });
        output.textures_delta.clear();
        cap
    };
    let (one, two) = (cap_at(1.0), cap_at(2.0));
    assert!((one - two).abs() <= 1.0, "{one} at 100 %, {two} at 200 %");
    assert!((0.55 * 14.0..0.85 * 14.0).contains(&two), "{two}");
}
