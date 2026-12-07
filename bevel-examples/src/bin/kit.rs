//! Every control of `bevel_widgets::kit` in a window: `cargo run -p bevel-examples --bin kit`.
//!
//! `BEVEL_KIT_LIGHT=1` starts in the light theme.

use bevel_examples::kit::KitSheet;
use bevel_theme::Mode;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("bevel kit").with_inner_size([880.0, 900.0]),
        ..Default::default()
    };
    let mode = if std::env::var_os("BEVEL_KIT_LIGHT").is_some() { Mode::Light } else { Mode::Dark };
    eframe::run_native(
        "bevel-kit",
        options,
        Box::new(move |cc| {
            bevel_theme::fonts::install(&cc.egui_ctx);
            Ok(Box::new(App { sheet: KitSheet::new(mode) }))
        }),
    )
}

struct App {
    sheet: KitSheet,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| self.sheet.ui(ui));
    }
}
