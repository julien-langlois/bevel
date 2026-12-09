//! A section that folds away under its heading.

use egui::text::LayoutJob;
use egui::{Align2, CornerRadius, CursorIcon, Id, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use super::paint::Crisp as _;
use super::{Kit, focus_ring, glyph};

/// A section under a heading in small spaced capitals ("PEOPLE"), with a chevron that folds it
/// away: a click on the heading (or Space/Enter while it has focus) opens or closes it. A
/// [`Collapsible::summary`] stays at the heading's right, open or folded ("v2.4.0 · Fri 18/12").
///
/// The open state is kept in egui's memory under the section's id, so it survives across frames
/// (and across the items of a list when the id stays the same); [`Collapsible::open`] hands it to
/// the app instead, to keep it in its own settings. Screen readers hear a button that is expanded
/// or collapsed, named by the heading.
///
/// The heading is drawn as written: pass it in capitals for the capital look, as with
/// [`super::SectionHeader`].
///
/// ```ignore
/// Collapsible::new("PEOPLE").summary("3").show(ui, |ui| { /* rows */ });
/// ```
pub struct Collapsible<'a> {
    title: &'a str,
    summary: Option<&'a str>,
    default_open: bool,
    open: Option<&'a mut bool>,
    id_salt: Option<egui::IdSalt>,
}

/// What a [`Collapsible`] did this frame.
pub struct CollapsibleResponse<R> {
    /// The heading's response: `clicked()` when it was folded or opened.
    pub header: Response,
    /// Open after this frame.
    pub open: bool,
    /// What the body returned, when it was drawn.
    pub body: Option<R>,
}

impl<'a> Collapsible<'a> {
    pub fn new(title: &'a str) -> Self {
        Self { title, summary: None, default_open: true, open: None, id_salt: None }
    }

    /// Muted text at the heading's right, shown open or folded.
    pub fn summary(mut self, summary: &'a str) -> Self {
        self.summary = Some(summary);
        self
    }

    /// Open the first time it is shown (the default); `false` starts it folded.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The app keeps the open state: the heading flips `open`.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The id the open state is kept under, in this `Ui`'s scope (the title otherwise).
    pub fn id_salt(mut self, salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(salt));
        self
    }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> CollapsibleResponse<R> {
        let kit = Kit::for_ui(ui);
        let id = match self.id_salt {
            Some(salt) => ui.scope_id().with_salt(salt),
            None => ui.scope_id().with(("bevel-kit-collapsible", self.title)),
        };
        let state = Id::NULL.with("bevel-kit-collapsible-open").with(id);
        let mut open = match &self.open {
            Some(open) => **open,
            None => ui.data(|d| d.get_temp::<bool>(state)).unwrap_or(self.default_open),
        };

        let mut job = LayoutJob::simple_singleline(self.title.to_owned(), kit.strong_font(-2.0), kit.text_secondary);
        if let Some(section) = job.sections.first_mut() {
            section.format.extra_letter_spacing = 0.6;
        }
        let title = ui.painter().layout_job(job);
        let height = (title.size().y + 10.0).max(24.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let header = ui.interact(rect, id, Sense::click());
        if header.clicked() {
            open = !open;
        }
        let shown = open;
        header.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.title));
        ui.ctx().accesskit_node_builder(id, |node| node.set_expanded(shown));

        if ui.is_rect_visible(rect) {
            let radius = CornerRadius::same(kit.radii.medium);
            if header.hovered() {
                ui.painter().crisp_fill(rect, radius, kit.raised);
            }
            let tint = if header.hovered() { kit.text } else { kit.text_secondary };
            let chevron = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), Vec2::splat(12.0));
            glyph::chevron(ui.painter(), chevron, open, tint);
            let mut right = rect.right() - 8.0;
            if let Some(summary) = self.summary {
                let galley = ui.painter().text(pos2(right, rect.center().y), Align2::RIGHT_CENTER, summary, kit.font(-1.0), kit.text_muted);
                right = galley.left() - 8.0;
            }
            let at = pos2(chevron.right() + 8.0, rect.center().y - title.size().y / 2.0);
            let clip = Rect::from_min_max(pos2(at.x, rect.top()), pos2(right.max(at.x), rect.bottom()));
            ui.painter().with_clip_rect(clip).galley(at, title, tint);
            focus_ring(ui, &kit, &header, kit.radii.medium);
        }

        match self.open {
            Some(target) => *target = open,
            None => {
                ui.data_mut(|d| d.insert_temp(state, open));
            }
        }
        let body = open.then(|| body(ui));
        CollapsibleResponse { header: header.on_hover_cursor(CursorIcon::PointingHand), open, body }
    }
}
