//! The colour schemes' themes, headless.
//!
//! `scheme_sheets_run` runs in CI. `scheme_screenshots` writes the guide's images
//! (`book/src/images/schemes/<slug>.png`) and its table (`book/src/schemes-table.md`: each
//! palette as published, the theme's roles, the contrasts before and after); run it by hand
//! after a change to a scheme or to `Theme::from_scheme`:
//!
//! ```sh
//! cargo test -p bevel-examples --test scheme_screenshots -- --ignored
//! ```

use std::fmt::Write as _;
use std::path::PathBuf;

use bevel_examples::kit::{KitSheet, Section};
use bevel_schemes::{Rgb, Scheme, Variant};
use bevel_theme::contrast::{over, ratio};
use bevel_theme::{Mode, Theme};
use egui::Color32;
use egui_kittest::Harness;

const WIDTH: f32 = 760.0;

fn harness(scheme: &'static Scheme, scale: f32) -> Harness<'static, KitSheet> {
    let theme = Theme::from_scheme(scheme);
    let mode = if scheme.variant == Variant::Dark { Mode::Dark } else { Mode::Light };
    Harness::builder().with_size([WIDTH + 40.0, 1200.0]).with_pixels_per_point(scale).with_context_setup(bevel_theme::fonts::install).build_ui_state(
        move |ui, sheet: &mut KitSheet| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let rect = ui.ctx().content_rect();
            sheet.apply(ui.ctx());
            // Over the sheet's own dark or light theme: the scheme's.
            theme.apply(ui.ctx());
            ui.painter().rect_filled(rect, 0, theme.palette.content);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                sheet.section_panel(ui, Section::Dashboard, WIDTH);
            });
        },
        KitSheet::new(mode),
    )
}

#[test]
fn scheme_sheets_run() {
    for scheme in bevel_schemes::ALL {
        harness(scheme, 1.0).run();
    }
}

fn color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

fn chip(c: Color32, title: &str) -> String {
    format!(
        "<span title=\"{title} {}\" style=\"display:inline-block;width:14px;height:14px;margin:0 2px 2px 0;\
         border-radius:3px;outline:1px solid rgba(128,128,128,.35);background:{}\"></span>",
        hex(c),
        hex(c)
    )
}

/// The worst contrast of `fg` over the surfaces text lies on.
fn worst(theme: &Theme, fg: Color32) -> f32 {
    let p = theme.palette;
    let mut grounds = vec![p.chrome, p.rail, p.panel, p.content, p.raised, p.input, p.rail_active];
    grounds.extend([p.content, p.panel, p.raised].map(|s| over(p.selection, s)));
    grounds.into_iter().map(|bg| ratio(fg, bg)).fold(f32::MAX, f32::min)
}

/// One scheme's rows of the table: its palette, its theme, and what moved.
fn rows(scheme: &Scheme) -> String {
    let theme = Theme::from_scheme(scheme);
    let p = theme.palette;
    let t = theme.tones;
    let mut out = String::new();
    let published: String = scheme.base.iter().enumerate().map(|(i, &c)| chip(color(c), &format!("base0{i:X}"))).collect();
    let roles: String = [
        ("content", p.content),
        ("panel", p.panel),
        ("text", p.text),
        ("secondary", p.text_secondary),
        ("muted", p.text_muted),
        ("accent", p.accent),
        ("accent fill", p.accent_fill),
        ("green", t.green.fg),
        ("amber", t.amber.fg),
        ("red", t.red.fg),
        ("purple", t.purple.fg),
        ("teal", t.teal.fg),
        ("orange", t.orange.fg),
    ]
    .iter()
    .map(|&(n, c)| chip(c, n))
    .collect();
    let moved = [
        ("Text", scheme.foreground(), p.text),
        ("Secondary", scheme.foreground_alt(), p.text_secondary),
        ("Muted", scheme.comment(), p.text_muted),
        ("Accent", scheme.blue(), p.accent),
    ]
    .iter()
    .map(|&(n, raw, now)| format!("{n} {:.1} → {:.1}", worst(&theme, color(raw)), worst(&theme, now)))
    .collect::<Vec<_>>()
    .join("<br>");
    let _ = writeln!(out, "| **{}**<br><small>{}</small> | {published} | {roles} | {moved} |", scheme.name, scheme.author.replace('|', "/"));
    out
}

#[test]
#[ignore = "writes book/src/images/schemes and book/src/schemes-table.md; run by hand after a change"]
fn scheme_screenshots() {
    let book = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../book/src");
    let dir = book.join("images/schemes");
    std::fs::create_dir_all(&dir).expect("create book/src/images/schemes");
    let mut table = String::from(
        "<!-- Written by bevel-examples/tests/scheme_screenshots.rs: do not edit by hand. -->\n\n\
         | Scheme | As published (base00–base0F) | The theme's roles | Lowest contrast on the theme's surfaces: as published → adjusted |\n\
         | --- | --- | --- | --- |\n",
    );
    for scheme in bevel_schemes::ALL {
        table.push_str(&rows(scheme));
        let mut h = harness(scheme, 1.0);
        h.run();
        let height = h.state().height;
        h.set_size(egui::vec2(WIDTH + 40.0, height));
        h.run();
        let image = h.render().expect("render (needs a GPU adapter or a software Vulkan driver)");
        image.save(dir.join(format!("{}.png", scheme.slug))).expect("save the screenshot");
    }
    std::fs::write(book.join("schemes-table.md"), table).expect("write the table");
}
