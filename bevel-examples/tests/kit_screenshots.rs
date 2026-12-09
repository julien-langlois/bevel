//! The kit sheet, headless.
//!
//! `kit_sheet_runs` runs in CI. `kit_screenshots` writes the guide's images
//! (`book/src/images/kit/<section>-{dark,light}.png`, at twice the scale); run it by hand after a
//! visual change:
//!
//! ```sh
//! cargo test -p bevel-examples --test kit_screenshots -- --ignored
//! ```

use std::path::PathBuf;

use bevel_examples::kit::{KitSheet, Section};
use bevel_theme::Mode;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

const WIDTH: f32 = 760.0;

fn harness(mode: Mode, section: Section, scale: f32) -> Harness<'static, KitSheet> {
    Harness::builder().with_size([WIDTH + 40.0, 1200.0]).with_pixels_per_point(scale).with_context_setup(bevel_theme::fonts::install).build_ui_state(
        move |ui, sheet: &mut KitSheet| {
            // No kittest margin: the section's own surface fills the image.
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let rect = ui.ctx().content_rect();
            sheet.apply(ui.ctx());
            ui.painter().rect_filled(rect, 0, bevel_theme::Theme::get(ui.ctx()).palette.content);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                sheet.section_panel(ui, section, WIDTH);
            });
        },
        KitSheet::new(mode),
    )
}

#[test]
fn kit_sheet_runs() {
    for mode in [Mode::Dark, Mode::Light] {
        for section in Section::ALL {
            let mut h = harness(mode, section, 1.0);
            h.run();
        }
    }
    let mut h = harness(Mode::Dark, Section::Choices, 1.0);
    h.run();
    h.get_by_label("Quarter").click();
    h.run();
    assert!(h.query_by_label("Hide zeros").is_some());
}

#[test]
#[ignore = "writes book/src/images/kit; run by hand after a visual change"]
fn kit_screenshots() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../book/src/images/kit");
    std::fs::create_dir_all(&dir).expect("create book/src/images/kit");
    for (mode, suffix) in [(Mode::Dark, "dark"), (Mode::Light, "light")] {
        for section in Section::ALL {
            let mut h = harness(mode, section, 2.0);
            h.run();
            // The height the section took in a normal frame: `fit_contents` measures egui's
            // sizing pass, where wrapped text (a form's help, a text area) lies on one line.
            let height = h.state().height;
            h.set_size(egui::vec2(WIDTH + 40.0, height));
            h.run();
            let image = h.render().expect("render (needs a GPU adapter or a software Vulkan driver)");
            image.save(dir.join(format!("{}-{suffix}.png", section.name().0))).expect("save the screenshot");
        }
    }
}
