//! A form field's frame: its label, the control, then its help or its error.

use egui::{Align, Layout, Response, RichText, Ui};

use super::Kit;

/// What goes around one control of a form: a label above it (with an optional "optional" tag),
/// then a help line under it, or the error in the danger tone in its place, and an aside at the
/// right of that line (a count, a unit, a limit).
///
/// The control is the app's (a [`super::Field`], [`super::Select`], [`super::TextArea`],
/// [`super::NumberField`], a [`super::Checkbox`]…): the closure draws it and returns its
/// response, which the frame ties to the label (screen readers name the control by it) and to
/// the help or error (its description). Outlining the control itself stays the control's job:
/// pass it `.error(true)` along with [`FormField::error`].
///
/// The frame draws the words it is given and translates nothing.
///
/// ```ignore
/// FormField::new("Tracked branches")
///     .help("Comma-separated, in the table's order")
///     .error(problem.as_deref())
///     .show(ui, |ui| Field::new(&mut branches).mono().error(problem.is_some()).show(ui));
/// ```
pub struct FormField<'a> {
    label: &'a str,
    optional: Option<&'a str>,
    help: Option<&'a str>,
    error: Option<&'a str>,
    aside: Option<&'a str>,
}

impl<'a> FormField<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label, optional: None, help: None, error: None, aside: None }
    }

    /// A muted tag after the label: the app's word for "optional".
    pub fn optional(mut self, tag: &'a str) -> Self {
        self.optional = Some(tag);
        self
    }

    /// A muted line under the control: what to enter, where it shows.
    pub fn help(mut self, help: &'a str) -> Self {
        self.help = Some(help);
        self
    }

    /// What is wrong with the value, in the danger tone in place of the help (`None`: nothing).
    pub fn error(mut self, error: Option<&'a str>) -> Self {
        self.error = error;
        self
    }

    /// Muted text at the right of the help line: "71 / 255".
    pub fn aside(mut self, aside: &'a str) -> Self {
        self.aside = Some(aside);
        self
    }

    /// Draws the label, the control `add` draws, and the line under it; returns the control's
    /// response.
    pub fn show(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> Response) -> Response {
        let kit = Kit::for_ui(ui);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let label = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let label = ui.label(RichText::new(self.label).font(kit.medium_font(0.0)).color(kit.text));
                    if let Some(tag) = self.optional {
                        ui.label(RichText::new(tag).font(kit.font(-1.5)).color(kit.text_muted));
                    }
                    label
                })
                .inner;
            let response = add(ui).labelled_by(label.id);
            let line = self.error.or(self.help);
            if line.is_some() || self.aside.is_some() {
                ui.horizontal_top(|ui| {
                    let aside = self.aside.map(|a| RichText::new(a).font(kit.font(-1.5)).color(kit.text_muted));
                    let aside_width =
                        self.aside.map_or(0.0, |a| ui.painter().layout_no_wrap(a.to_owned(), kit.font(-1.5), kit.text_muted).size().x + 12.0);
                    if let Some(line) = line {
                        ui.scope(|ui| {
                            ui.set_max_width(ui.available_width() - aside_width);
                            ui.add(egui::Label::new(self.line_text(&kit, line)).wrap());
                        });
                    }
                    if let Some(aside) = aside {
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| ui.label(aside));
                    }
                });
            }
            if let Some(line) = line {
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(line));
            }
            response
        })
        .inner
    }

    fn line_text(&self, kit: &Kit, line: &str) -> RichText {
        let color = if self.error.is_some() { kit.tones.danger.fg } else { kit.text_muted };
        RichText::new(line).font(kit.font(-1.5)).color(color)
    }
}
