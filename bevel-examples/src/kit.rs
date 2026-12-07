//! Every control of `bevel_widgets::kit`, section by section: the guide's kit page shows one
//! screenshot per [`Section`] (`tests/kit_screenshots.rs`), and `src/bin/kit.rs` runs the whole
//! sheet in a window.

use bevel_theme::{Mode, Theme};
use bevel_widgets::kit::{
    Avatar, Badge, Button, ButtonSize, Callout, Card, ChoiceChip, Counter, Divider, EmptyState, Field, FilterChip, KeyValues, Kit, LegendChip,
    LegendItem, MetricRow, ProgressBar, SectionHeader, Segmented, Shortcut, Spinner, StackedBar, Stat, Status, StatusDot, Switch, Trend, Variant,
    glyph,
};
use egui::{Margin, RichText, Ui, vec2};

/// The parts of the sheet, each a screenshot of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Buttons,
    Choices,
    Badges,
    Bars,
    Figures,
    Messages,
    Structure,
    Fields,
    Dashboard,
}

impl Section {
    pub const ALL: [Section; 9] = [
        Section::Buttons,
        Section::Choices,
        Section::Badges,
        Section::Bars,
        Section::Figures,
        Section::Messages,
        Section::Structure,
        Section::Fields,
        Section::Dashboard,
    ];

    /// The section's file name stem and title.
    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            Section::Buttons => ("buttons", "Buttons"),
            Section::Choices => ("choices", "Switch, segmented control, filter chips"),
            Section::Badges => ("badges", "Badges, counters, dots, avatars"),
            Section::Bars => ("bars", "Progress and stacked bars"),
            Section::Figures => ("figures", "Figure tiles and rows"),
            Section::Messages => ("messages", "Callouts and empty state"),
            Section::Structure => ("structure", "Cards, headers, dividers, key/values, keycaps"),
            Section::Fields => ("fields", "Text fields"),
            Section::Dashboard => ("dashboard", "Put together: a dashboard"),
        }
    }
}

/// The sheet's state: what the controls change.
pub struct KitSheet {
    pub mode: Mode,
    applied: Option<Mode>,
    hide_zeros: bool,
    notify: bool,
    range: usize,
    view: usize,
    small: bool,
    conflicts: bool,
    mine: bool,
    query: String,
    filter: String,
    empty: String,
    banner: bool,
    persona: usize,
    token: String,
}

impl KitSheet {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            applied: None,
            hide_zeros: true,
            notify: false,
            range: 0,
            view: 1,
            small: true,
            conflicts: false,
            mine: false,
            query: String::new(),
            filter: "rebase".to_owned(),
            empty: String::new(),
            banner: true,
            persona: 0,
            token: "glpat-example".to_owned(),
        }
    }

    /// Applies the theme (and so the kit) when the mode changed.
    pub fn apply(&mut self, ctx: &egui::Context) {
        if self.applied != Some(self.mode) {
            Theme::for_mode(self.mode).apply(ctx);
            self.applied = Some(self.mode);
        }
    }

    /// The whole sheet, sections one under the other.
    pub fn ui(&mut self, ui: &mut Ui) {
        self.apply(ui.ctx());
        egui::ScrollArea::vertical().show(ui, |ui| {
            for section in Section::ALL {
                ui.label(RichText::new(section.name().1).strong().size(15.0));
                ui.add_space(8.0);
                self.section(ui, section);
                ui.add_space(24.0);
            }
        });
    }

    /// One section on the content surface, `width` points wide.
    pub fn section_panel(&mut self, ui: &mut Ui, section: Section, width: f32) {
        self.apply(ui.ctx());
        let theme = Theme::get(ui.ctx());
        theme.content_frame().inner_margin(Margin::same(20)).show(ui, |ui| {
            ui.set_width(width);
            self.section(ui, section);
        });
    }

    fn section(&mut self, ui: &mut Ui, section: Section) {
        let kit = Kit::get(ui.ctx());
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        match section {
            Section::Buttons => buttons(ui),
            Section::Choices => self.choices(ui, &kit),
            Section::Badges => badges(ui, &kit),
            Section::Bars => bars(ui, &kit),
            Section::Figures => figures(ui, &kit),
            Section::Messages => self.messages(ui),
            Section::Structure => structure(ui, &kit),
            Section::Fields => self.fields(ui),
            Section::Dashboard => self.dashboard(ui, &kit),
        }
    }

    fn choices(&mut self, ui: &mut Ui, kit: &Kit) {
        ui.horizontal(|ui| {
            ui.add(Switch::new(&mut self.hide_zeros, "Hide zeros"));
            ui.add_space(16.0);
            ui.add(Switch::new(&mut self.notify, "Desktop notifications"));
        });
        ui.horizontal(|ui| {
            ui.add(Segmented::new(&mut self.range, &["4 weeks", "Quarter"]).id_salt("range"));
            ui.add_space(16.0);
            ui.add(Segmented::new(&mut self.view, &["List", "Board", "Timeline"]).id_salt("view"));
        });
        ui.horizontal(|ui| {
            ui.add(FilterChip::new(&mut self.small, "Small").tone(kit.tones.success));
            ui.add(FilterChip::new(&mut self.conflicts, "Has conflicts").tone(kit.tones.danger));
            ui.add(FilterChip::new(&mut self.mine, "Mine"));
        });
        ui.horizontal(|ui| {
            for (i, name) in ["Reviewer", "Developer", "Release manager"].into_iter().enumerate() {
                if ui.add(ChoiceChip::new(self.persona == i, name)).clicked() {
                    self.persona = i;
                }
            }
            ui.add_space(16.0);
            ui.add(ChoiceChip::new(true, "Today").solid());
            ui.add(ChoiceChip::new(false, "Cockpit").solid());
        });
        ui.horizontal(|ui| {
            ui.add(LegendChip::new("Mergeable", "3", kit.tones.success));
            ui.add(LegendChip::new("Conflict", "1", kit.tones.danger).selected(true));
            ui.add(LegendChip::new("Draft", "2", kit.tones.neutral).dimmed(true));
            ui.add_space(16.0);
            ui.add(LegendChip::new("On me", "4", kit.tones.warning).outlined().count_in_tone());
        });
    }

    fn messages(&mut self, ui: &mut Ui) {
        if self.banner {
            self.banner =
                !Callout::new("Since last session: 1 merged · 1 closed · 5 new on a branch · 1 CI failing").dismissible().show(ui).dismissed;
        }
        Callout::new("Every pipeline on main passed today.").status(Status::Success).show(ui);
        Callout::new("The review of !482 has waited 5 days; the median is 1.2 days.").title("Review waiting").status(Status::Warning).show(ui);
        Callout::new("The GitLab token expires in 3 days: create a new one before Friday.").status(Status::Danger).show_trailing(ui, |ui| {
            ui.add(Button::new("Create a token").size(ButtonSize::Small));
        });
        Callout::new("Ticket tracker not configured: the ticket columns stay empty.").status(Status::Neutral).show(ui);
        Callout::new("").title("Deployment freeze from Friday 18:00").icon(glyph::clock).show_with(ui, |ui| {
            ui.label("Merges to production wait until Monday 08:00.");
            ui.add(Button::new("See the environments").size(ButtonSize::Small));
        });
        ui.add_space(6.0);
        ui.columns(2, |cols| {
            EmptyState::new("Nothing waits on you").text("No review asked, no thread to answer.").status(Status::Success).show(&mut cols[0]);
            EmptyState::new("No merge request").text("Track one by its number or a link.").icon(glyph::search).show(&mut cols[1]);
        });
    }

    fn fields(&mut self, ui: &mut Ui) {
        Field::new(&mut self.query).hint("Search merge requests").search_icon().width(320.0).id_salt("query").show(ui);
        Field::new(&mut self.filter).hint("Filter").search_icon().width(320.0).active(true).id_salt("filter").show(ui);
        Field::new(&mut self.empty).hint("Branch name").width(320.0).id_salt("plain").show(ui);
        Field::new(&mut self.token).hint("Access token").password(true).mono().error(true).width(320.0).id_salt("token").show(ui);
    }

    fn dashboard(&mut self, ui: &mut Ui, kit: &Kit) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new("Cockpit").font(kit.strong_font(5.0)).color(kit.text));
                ui.label(RichText::new("46 tracked merge requests · trends against the 4 previous weeks").font(kit.font(-1.0)).color(kit.text_muted));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add(Switch::new(&mut self.hide_zeros, "Hide zeros"));
                ui.add(Segmented::new(&mut self.range, &["4 weeks", "Quarter"]).id_salt("dash-range"));
            });
        });
        Callout::new("Since last session: 1 merged · 1 closed · 5 new on a branch").dismissible().show(ui);
        ui.columns(4, |cols| {
            Stat::new("Blocked", "4").value_color(kit.tones.danger.fg).caption("of 16 open MRs").show(&mut cols[0]);
            Stat::new("To review (me)", "3").value_color(kit.tones.warning.fg).caption("the oldest waits for 14 d").show(&mut cols[1]);
            Stat::new("Merged", "12").trend(Trend::UpGood, "+4").caption("vs the previous 4 weeks").show(&mut cols[2]);
            Stat::new("Approved, not merged", "5.2 d").highlight(kit.tones.warning).caption("median wait").show(&mut cols[3]);
        });
        ui.columns(2, |cols| {
            Card::new().title("Attention").show(&mut cols[0], |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(MetricRow::new("Blocked", "4").color(kit.tones.danger.fg).trend(Trend::UpBad, "2").clickable(true));
                ui.add(MetricRow::new("Conflicts", "1").color(kit.tones.danger.fg).clickable(true));
                ui.add(MetricRow::new("Needs review", "5").color(kit.tones.warning.fg).clickable(true));
                ui.add(MetricRow::new("No reviewer", "3").color(kit.tones.warning.fg).indent(12.0).clickable(true));
                ui.add(MetricRow::new("Flagged", "0").dimmed(true));
            });
            Card::new().title("Releases").show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("v2.4.0").font(kit.medium_font(0.0)).color(kit.accent));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(Badge::new("in 9 days", kit.tones.success));
                    });
                });
                ui.add(StackedBar::new(&[
                    (8.0, kit.tones.info.fg),
                    (2.0, kit.tones.success.fg),
                    (3.0, kit.tones.warning.fg),
                    (1.0, kit.tones.danger.fg),
                ]));
                ui.horizontal_wrapped(|ui| {
                    ui.add(LegendItem::new(kit.tones.info.fg, "Merged").value("8"));
                    ui.add(LegendItem::new(kit.tones.success.fg, "WIP").value("2"));
                    ui.add(LegendItem::new(kit.tones.warning.fg, "Review").value("3"));
                    ui.add(LegendItem::new(kit.tones.danger.fg, "Blocked").value("1"));
                });
            });
        });
    }
}

fn buttons(ui: &mut Ui) {
    ui.horizontal(|ui| {
        ui.add(Button::primary("Save changes"));
        ui.add(Button::new("Export").icon(glyph::search));
        ui.add(Button::new("Refresh").variant(Variant::Ghost));
        ui.add(Button::new("Discard draft").variant(Variant::Danger));
    });
    ui.horizontal(|ui| {
        ui.add(Button::primary("Open").size(ButtonSize::Small));
        ui.add(Button::new("Copy link").size(ButtonSize::Small));
        ui.add(Button::new("Snooze").variant(Variant::Ghost).size(ButtonSize::Small));
        ui.add_enabled(false, Button::new("Disabled").size(ButtonSize::Small));
    });
}

fn badges(ui: &mut Ui, kit: &Kit) {
    let t = &kit.tones;
    ui.horizontal(|ui| {
        ui.add(Badge::new("OPEN", t.info).strong());
        ui.add(Badge::new("MERGED", t.success).strong());
        ui.add(Badge::new("DRAFT", t.neutral).strong());
        ui.add(Badge::new("CONFLICT", t.danger).strong());
        ui.add(Badge::new("Slowing", t.warning).pill());
        ui.add(Badge::new("backend", t.info).mono());
        ui.add(Badge::new("needs-qa", t.warning).mono().outlined());
    });
    ui.horizontal(|ui| {
        ui.add(Badge::new("Running", t.info).dot().pill());
        ui.add(Badge::new("on main", t.success).icon(glyph::check));
        ui.add(Badge::new("not on production", t.neutral).dot());
    });
    ui.horizontal(|ui| {
        ui.add(Counter::new(4));
        ui.add(Counter::new(12).tone(t.danger));
        ui.add(Counter::new(120).tone(t.info));
        ui.add(Counter::new(3).tone(t.info).subtle());
        ui.add_space(12.0);
        ui.add(StatusDot::new(t.success.fg).label("Passed"));
        ui.add(StatusDot::new(t.warning.fg).label("Running"));
        ui.add(StatusDot::new(t.danger.fg).label("Failed"));
        ui.add_space(12.0);
        ui.add(Avatar::new("Ada Lovelace"));
        ui.add(Avatar::new("Grace Hopper"));
        ui.add(Avatar::new("Linus Torvalds"));
        ui.add(Avatar::new("Margaret Hamilton").diameter(32.0));
        ui.add_space(12.0);
        ui.add(Spinner::new());
    });
    ui.horizontal(|ui| {
        ui.add(LegendItem::new(t.info.fg, "Merged").value("3"));
        ui.add(LegendItem::new(t.success.fg, "WIP").value("1"));
        ui.add(LegendItem::new(t.warning.fg, "Review").value("0"));
        ui.add(LegendItem::new(t.danger.fg, "Blocked").value("0"));
    });
}

fn bars(ui: &mut Ui, kit: &Kit) {
    let t = &kit.tones;
    ui.add(ProgressBar::new(0.68).label("Sprint progress"));
    ui.add(ProgressBar::new(0.25).color(t.warning.fg).height(4.0));
    ui.add(ProgressBar::new(0.92).color(t.danger.fg).height(8.0));
    ui.add(StackedBar::new(&[(3.0, t.info.fg), (1.0, t.success.fg), (0.0, t.warning.fg), (1.0, t.danger.fg)]));
    ui.add(StackedBar::new(&[(8.0, t.info.fg), (2.0, t.success.fg), (3.0, t.warning.fg), (1.0, t.danger.fg)]).height(10.0));
}

fn figures(ui: &mut Ui, kit: &Kit) {
    let t = &kit.tones;
    ui.columns(3, |cols| {
        Stat::new("Blocked", "4").value_color(t.danger.fg).caption("of 16 open MRs").show(&mut cols[0]);
        Stat::new("Lead time", "2.7 d")
            .trend(Trend::DownGood, "−0.4 d")
            .bars(&[Some(3.4), Some(3.1), None, Some(3.0), Some(2.7)])
            .caption("median, a bar per week")
            .show(&mut cols[1]);
        Stat::new("Approved, not merged", "5.2 d").highlight(t.warning).caption("the bottleneck").show(&mut cols[2]);
    });
    Card::new().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add(MetricRow::new("Stale > 7 d", "1").color(t.warning.fg));
        ui.add(MetricRow::new("Oldest open", "18 d").color(t.danger.fg));
        ui.add(MetricRow::new("With ticket", "14").color(t.info.fg));
        ui.add(MetricRow::new("No milestone", "2"));
        ui.add(MetricRow::new("Merged since recording began", "214").icon(glyph::clock).indent(12.0));
    });
}

fn structure(ui: &mut Ui, kit: &Kit) {
    ui.add(SectionHeader::new("DELIVERY FLOW · WHERE MRS WAIT").hint("Count now · median time spent in the stage"));
    ui.columns(2, |cols| {
        Card::new().title("Review").show(&mut cols[0], |ui| {
            KeyValues::new().show(ui, |rows| {
                rows.text("Author", "Ada Lovelace");
                rows.row("Reviewers", |ui| {
                    ui.add(Avatar::new("Grace Hopper").diameter(18.0));
                    ui.add(Avatar::new("Linus Torvalds").diameter(18.0));
                });
                rows.row("State", |ui| {
                    ui.add(Badge::new("APPROVED", kit.tones.success).strong());
                });
            });
        });
        Card::new().title("Shortcuts").show(&mut cols[1], |ui| {
            ui.add(Shortcut::new(&["Ctrl", "K"]).description("Search everywhere"));
            ui.add(Divider::new().spacing(2.0));
            ui.add(Shortcut::new(&["G", "T"]).description("Go to Today"));
            ui.add(Divider::new().spacing(2.0));
            ui.add(Shortcut::new(&["?"]).description("All shortcuts"));
        });
    });
    ui.add(Divider::new().strong());
    Card::new().tone(kit.tones.warning).show(ui, |ui| {
        ui.label(RichText::new("A card in a tone: the one item that needs attention.").color(kit.text));
    });
}
