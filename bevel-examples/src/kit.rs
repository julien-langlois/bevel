//! Every control of `bevel_widgets::kit`, section by section: the guide's kit page shows one
//! screenshot per [`Section`] (`tests/kit_screenshots.rs`), and `src/bin/kit.rs` runs the whole
//! sheet in a window.

use bevel_theme::{Mode, Theme};
use bevel_widgets::kit::{
    Avatar, Badge, Button, ButtonSize, Callout, Card, Checkbox, ChoiceChip, Collapsible, CommandBox, Counter, Dialog, Divider, EmptyState, Field,
    Figure, FilterChip, FormField, KeyValues, Kit, LegendChip, LegendItem, Link, ListRow, Menu, MenuHeading, MenuItem, MenuSeparator, MetricRow,
    NumberField, ProgressBar, RadioGroup, RemovableChip, SectionHeader, Segmented, Select, Shortcut, Spinner, SplitButton, StackedBar, Stat, Status,
    StatusDot, Switch, Tabs, TextArea, Toast, Tooltip, TooltipExt as _, Trend, Variant, Well, glyph,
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
    Forms,
    Navigation,
    Overlays,
    Tooltips,
    Dialog,
    Settings,
    Dashboard,
}

impl Section {
    pub const ALL: [Section; 15] = [
        Section::Buttons,
        Section::Choices,
        Section::Badges,
        Section::Bars,
        Section::Figures,
        Section::Messages,
        Section::Structure,
        Section::Fields,
        Section::Forms,
        Section::Navigation,
        Section::Overlays,
        Section::Tooltips,
        Section::Dialog,
        Section::Settings,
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
            Section::Forms => ("forms", "Forms: check boxes, radio groups, selects, text areas, number fields"),
            Section::Navigation => ("navigation", "Tabs, list rows, sections that fold, links, removable chips"),
            Section::Overlays => ("overlays", "Wells, commands to copy, split buttons, menus and toasts"),
            Section::Tooltips => ("tooltips", "Tooltips"),
            Section::Dialog => ("dialog", "A dialog"),
            Section::Settings => ("settings", "A dialog whose body reaches its edges"),
            Section::Dashboard => ("dashboard", "Put together: a dashboard"),
        }
    }
}

/// The sheet's state: what the controls change.
pub struct KitSheet {
    pub mode: Mode,
    /// The height the last section drawn by [`KitSheet::section_panel`] took, in points.
    pub height: f32,
    applied: Option<Mode>,
    hide_zeros: bool,
    notify: bool,
    reviews: bool,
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
    forget_token: bool,
    forget_key: bool,
    all_projects: bool,
    theme_choice: usize,
    intake: usize,
    activity: usize,
    branches: String,
    duration: String,
    name: String,
    comment: String,
    minutes: f64,
    tab: usize,
    pill: usize,
    row: usize,
    filters: Vec<&'static str>,
    menu_opened: bool,
    /// For a still image: what only shows on hover shows at once.
    still: bool,
    grouping: usize,
    drafts: bool,
    series: [bool; 2],
    sort: usize,
}

impl KitSheet {
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            height: 0.0,
            applied: None,
            hide_zeros: true,
            notify: false,
            reviews: true,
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
            forget_token: true,
            forget_key: false,
            all_projects: false,
            theme_choice: 0,
            intake: 0,
            activity: 1,
            branches: "main, release 1.2".to_owned(),
            duration: String::new(),
            name: String::new(),
            comment: "Reviewed the migration, rebased on main and fixed the flaky pipeline test.".to_owned(),
            minutes: 15.0,
            tab: 1,
            pill: 0,
            row: 1,
            filters: vec!["label: backend", "waiting on me", "author: Marina"],
            menu_opened: false,
            still: false,
            grouping: 1,
            drafts: true,
            series: [true, false],
            sort: 0,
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
        self.still = true;
        let theme = Theme::get(ui.ctx());
        let frame = theme.content_frame().inner_margin(Margin::same(20)).show(ui, |ui| {
            ui.set_width(width);
            self.section(ui, section);
        });
        self.height = frame.response.rect.height();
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
            Section::Forms => self.forms(ui),
            Section::Navigation => self.navigation(ui, &kit),
            Section::Overlays => self.overlays(ui, &kit),
            Section::Tooltips => tooltips(ui, &kit, self.still),
            Section::Dialog => dialog(ui, &mut self.duration),
            Section::Settings => settings(ui, &kit, &mut self.row, [&mut self.notify, &mut self.reviews]),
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
        Segmented::new(&mut self.grouping, &["By week", "By month", "By release"])
            .fill_width()
            .id_salt("grouping")
            .show_each(ui, |i, segment| segment.tooltip(["Seven days, from Monday", "Calendar months", "From one tag to the next"][i]));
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

    fn forms(&mut self, ui: &mut Ui) {
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.add(
                Checkbox::new(&mut self.forget_token, "Also delete the GitLab token").detail("https://gitlab.example.com · no other project uses it"),
            );
            ui.add(Checkbox::new(&mut self.forget_key, "Also delete the ticket tracker's key"));
            ui.add(Checkbox::new(&mut self.all_projects, "All projects").indeterminate(true));
            ui.add_enabled(false, Checkbox::new(&mut self.forget_key, "Unavailable"));
            ui.add_space(12.0);
            ui.add(RadioGroup::new(&mut self.theme_choice, &["Follow the system", "Light", "Dark"]).name("Theme").id_salt("theme"));
            ui.add_space(12.0);
            ui.add(
                RadioGroup::new(&mut self.intake, &["Every new MR of the project", "Only those I add"])
                    .details(&["Tracked as soon as it is opened.", "By number, link or the palette."])
                    .cards()
                    .name("How merge requests come in")
                    .id_salt("intake"),
            );

            let ui = &mut cols[1];
            ui.spacing_mut().item_spacing.y = 14.0;
            FormField::new("Name")
                .optional("optional")
                .help("Shown in the tab")
                .show(ui, |ui| Field::new(&mut self.name).hint("GitLab's name").id_salt("name").show(ui));
            let wrong = self.branches.contains(" 1");
            FormField::new("Tracked branches")
                .error(wrong.then_some("Branch names have no spaces; separate them with commas."))
                .help("Comma-separated, in the table's order")
                .show(ui, |ui| Field::new(&mut self.branches).mono().error(wrong).id_salt("branches").show(ui));
            FormField::new("Activity")
                .show(ui, |ui| Select::new(&mut self.activity, &["Design", "Development", "Review", "Support"]).id_salt("activity").show(ui));
            let count = format!("{} / 255", self.comment.chars().count());
            FormField::new("Comment")
                .help("Sent with the time entry")
                .aside(&count)
                .show(ui, |ui| TextArea::new(&mut self.comment).rows(3).char_limit(255).id_salt("comment").show(ui));
            FormField::new("Refresh every")
                .show(ui, |ui| NumberField::new(&mut self.minutes).range(1.0..=120.0).unit("minutes").id_salt("minutes").show(ui));
        });
    }

    fn navigation(&mut self, ui: &mut Ui, kit: &Kit) {
        ui.add(
            Tabs::new(&mut self.tab, &["Overview", "Changes", "Pipelines", "Discussion"])
                .counts(&[None, Some(12), None, Some(3)])
                .dots(&[None, None, Some((Status::Danger, "The last one failed")), Some((Status::Warning, "Two threads are open"))])
                .name("Merge request"),
        );
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.spacing_mut().item_spacing.y = 2.0;
            for (i, (name, count)) in
                [("All", "46"), ("Waiting on me", "4"), ("Waiting on others", "12"), ("To promote", "6")].into_iter().enumerate()
            {
                let row = ListRow::new(name).trailing(count).selected(self.row == i).leading(move |p, r, c| glyph::dot(p, r, 6.0, c));
                let row = if i == 1 { row.trailing_tone(kit.tones.warning) } else { row };
                if ui.add(row).clicked() {
                    self.row = i;
                }
            }
            ui.add(ListRow::new("Hide drafts").switch(&mut self.drafts).trailing("3"));
            ui.add(ListRow::new("Merged").checkbox_in(&mut self.series[0], kit.tones.success).trailing("14"));
            ui.add(ListRow::new("Closed").checkbox_in(&mut self.series[1], kit.tones.danger).trailing("2"));
            ui.add(ListRow::new("!200 feat(api): GraphQL endpoint for shipments").detail("Marina Graphetti · 21 min ago").keycap("Enter"));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                let mut gone = None;
                for (i, filter) in self.filters.iter().enumerate() {
                    let tone = if i == 1 { kit.tones.warning } else { kit.tones.info };
                    if RemovableChip::new(filter).tone(tone).show(ui).removed {
                        gone = Some(i);
                    }
                }
                if let Some(i) = gone {
                    self.filters.remove(i);
                }
            });

            let ui = &mut cols[1];
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add(Tabs::new(&mut self.pill, &["Review", "Changes", "Branches", "Ticket", "Pipelines", "Description"]).pills(3).name("Inspector"));
            ui.add_space(6.0);
            Collapsible::new("PEOPLE").summary("3").show(ui, |ui| {
                KeyValues::new().show(ui, |rows| {
                    rows.row("Author", |ui| {
                        ui.label("Renovate Bot");
                    });
                    rows.row("Reviewers", |ui| {
                        ui.label("None");
                    });
                });
            });
            Collapsible::new("PLANNING").summary("v2.4.0 · Fri 18/12").default_open(false).show(ui, |ui| ui.label("v2.4.0"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.add(Link::new("Show in the table"));
                ui.add(Link::new("Open in GitLab").icon(glyph::external));
                ui.add(Link::new("14 behind").tone(kit.tones.danger));
            });
            ui.add(Link::new("v2.4.0 · Shipments over GraphQL, and the partners' history with their documents").medium().truncate());
        });
    }

    fn overlays(&mut self, ui: &mut Ui, kit: &Kit) {
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            let button = ui.add(Button::new("Snooze").size(ButtonSize::Small));
            let id = egui::Id::NULL.with("kit-sheet-menu");
            if !self.menu_opened {
                egui::Popup::open_id(ui.ctx(), id);
                self.menu_opened = true;
            }
            Menu::new(&button).id(id).width(250.0).title("!482").subtitle("feat(api): GraphQL endpoint for shipments").show(|ui| {
                ui.add(MenuItem::new("For 1 hour").keycap("1"));
                ui.add(MenuItem::new("Until Monday").keycap("2"));
                ui.add(MenuSeparator);
                ui.add(MenuHeading::new("Sort by"));
                for (i, name) in ["Age", "Title"].into_iter().enumerate() {
                    if ui.add(MenuItem::new(name).radio(self.sort == i)).clicked() {
                        self.sort = i;
                    }
                }
                ui.add(MenuSeparator);
                ui.add(MenuItem::new("Pick a date…").icon(glyph::clock));
                ui.add(MenuItem::new("Stop tracking").icon(glyph::close).danger());
            });
            ui.add_space(340.0);

            let ui = &mut cols[1];
            ui.spacing_mut().item_spacing.y = 12.0;
            Well::new().show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("#4271").monospace().color(kit.accent));
                    ui.add(Badge::new("IN PROGRESS", kit.tones.success).strong());
                });
                ui.label(RichText::new("Expose shipments over GraphQL for the partners").font(kit.medium_font(0.0)).color(kit.text));
                ui.label(RichText::new("16h 45m / 24h · 80 %").font(kit.font(-1.5)).color(kit.text_muted));
            });
            ui.add(CommandBox::new("git cherry-pick -x a23fed53ec9dbf3e4aad09365ea823affc726e4d"));
            ui.add(CommandBox::new("git fetch origin\ngit switch feat/shipments-over-graphql\ngit rebase origin/main").multiline());
            ui.horizontal(|ui| {
                SplitButton::new("Copy the report").icon(glyph::copy).menu_name("Choose a format").show(ui);
                SplitButton::new("Merge").variant(Variant::Primary).show(ui);
            });
            Toast::new("Pipeline passed on !200")
                .status(Status::Success)
                .detail("feat(api): GraphQL endpoint for the shipments of a partner")
                .truncate_detail()
                .action("Open")
                .width(ui.available_width())
                .show(ui);
        });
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
        ui.add(Badge::new("!482", t.info).mono().clickable(true).name("Open !482"));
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

/// A dialog over the section: the section keeps its height, the dialog sits in its middle.
fn dialog(ui: &mut Ui, duration: &mut String) {
    ui.add_space(300.0);
    Dialog::new("kit-sheet-dialog", "Log time").subtitle("#4271 — Expose shipments over GraphQL").icon(glyph::clock).hint("Esc", "to cancel").show(
        ui.ctx(),
        |ui| {
            FormField::new("Duration").show(ui, |ui| Field::new(duration).hint("1h30, 45m, 1.5").id_salt("dialog-duration").show(ui));
        },
        |ui| {
            ui.add(Button::primary("Log time"));
            ui.add(Button::new("Cancel"));
        },
    );
}

/// Three controls and their tooltips: under the pointer in a window, all three at once in a still
/// image.
fn tooltips(ui: &mut Ui, kit: &Kit, still: bool) {
    let t = &kit.tones;
    ui.memory_mut(|m| m.set_everything_is_visible(still));
    // Each column as wide as its tooltip, so that the three stand side by side.
    let column = |ui: &mut Ui, width: f32, add: &dyn Fn(&mut Ui)| {
        ui.allocate_ui_with_layout(vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(width);
            add(ui);
        });
    };
    ui.horizontal_top(|ui| {
        column(ui, 205.0, &|ui| {
            ui.add(Button::new("Refresh")).tooltip(Tooltip::from("Read everything again").key("F5"));
            ui.add_space(70.0);
            ui.add_enabled(false, Button::new("Merge")).tooltip("Two threads are open");
        });
        column(ui, 260.0, &|ui| {
            ui.add(Button::new("Week of 14 December")).tooltip(
                Tooltip::new()
                    .title("Week of 14 December")
                    .subtitle("Merge requests opened that week")
                    .figure(Figure::new("Merged", "11").square(t.success.fg).note("55 %"))
                    .figure(Figure::new("In review", "7").square(t.warning.fg).note("35 %"))
                    .figure(Figure::new("Closed", "2").square(t.neutral.fg).note("10 %"))
                    .figure(Figure::new("Total", "20").strong())
                    .bar([(11.0, t.success.fg), (7.0, t.warning.fg), (2.0, t.neutral.fg)])
                    .hint("Click to list them"),
            );
        });
        column(ui, 330.0, &|ui| {
            ui.add(Button::new("!482")).tooltip(
                Tooltip::new()
                    .item("!482", "feat(api): expose shipments")
                    .person("Ada Lovelace", "@ada")
                    .badge("APPROVED", t.success)
                    .badge("2 behind", t.warning)
                    .mono("feat/shipments-over-graphql")
                    .dot(t.danger.fg, "Its last pipeline failed"),
            );
        });
    });
    ui.add_space(110.0);
    ui.memory_mut(|m| m.set_everything_is_visible(false));
}

/// A dialog with its tabs down its left edge and more than a hint in its footer.
fn settings(ui: &mut Ui, kit: &Kit, tab: &mut usize, [notify, reviews]: [&mut bool; 2]) {
    ui.add_space(380.0);
    let dialog = Dialog::new("kit-sheet-settings", "Settings").subtitle("gitlab.example.com").width(560.0);
    dialog.body_margin(Margin::ZERO).heading_rule().show_sections(ui.ctx(), |dialog| {
        dialog.body(|ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                egui::Frame::new().fill(kit.surface).inner_margin(Margin::same(8)).show(ui, |ui| {
                    ui.set_width(150.0);
                    ui.set_height(170.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (i, name) in ["Appearance", "Notifications", "Sync", "About"].into_iter().enumerate() {
                            if ui.add(ListRow::new(name).selected(*tab == i)).clicked() {
                                *tab = i;
                            }
                        }
                    });
                });
                egui::Frame::new().inner_margin(Margin::same(18)).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        ui.add(Switch::new(notify, "Desktop notifications"));
                        ui.add(Checkbox::new(reviews, "Reviews asked of me").detail("As soon as the next refresh sees one"));
                    });
                });
            });
        });
        dialog.footer_row(|row| {
            row.aside(|ui| ui.add(Link::new("Open the file").small().icon(glyph::external)));
            row.buttons(|ui| {
                ui.add(Button::primary("Done"));
                ui.add(Button::new("Reset"));
            });
        });
    });
}
