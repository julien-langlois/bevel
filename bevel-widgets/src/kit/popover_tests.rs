//! Where a popover opens, and who opens it.

use super::*;
use egui::{Key, Margin, Rect, RectAlign, Ui, vec2};
use egui_kittest::{Harness, kittest::Queryable as _};

fn harness<S>(state: S, ui: impl FnMut(&mut Ui, &mut S) + 'static) -> Harness<'static, S> {
    let mut h = Harness::builder().with_size(vec2(760.0, 440.0)).build_ui_state(ui, state);
    h.ctx.global_style_mut(|s| s.animation_time = 0.0);
    h.run();
    h
}

/// The anchor's rect and the content's, open under `place`.
fn placed(place: impl Fn(Popover<'_>) -> Popover<'_> + 'static) -> (Rect, Rect) {
    let mut h = harness((true, Rect::NOTHING, Rect::NOTHING), move |ui, (open, anchor, content)| {
        ui.add_space(120.0);
        ui.horizontal(|ui| {
            ui.add_space(300.0);
            let button = ui.add(Button::new("Notifications"));
            *anchor = button.rect;
            if let Some(rect) = place(Popover::new(&button).width(200.0).open(open)).show(|ui| ui.allocate_space(vec2(200.0, 60.0)).1) {
                *content = rect;
            }
        });
    });
    h.run();
    (h.state().1, h.state().2)
}

#[test]
fn a_popover_opens_where_it_is_told_with_the_margin_and_gap_it_is_given() {
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0;
    // The content sits inside the frame's outline, one point wide.
    let (anchor, content) = placed(|p| p);
    assert!(near(content.left(), anchor.left() + 13.0) && near(content.top(), anchor.bottom() + 4.0 + 13.0), "{anchor:?} {content:?}");
    let (anchor, content) = placed(|p| p.margin(Margin::ZERO).gap(10.0));
    assert!(near(content.left(), anchor.left() + 1.0) && near(content.top(), anchor.bottom() + 11.0), "{anchor:?} {content:?}");
    let (anchor, content) = placed(|p| p.margin(0).align(RectAlign::BOTTOM_END));
    assert!(near(content.right(), anchor.right() - 1.0), "{anchor:?} {content:?}");
    let (anchor, content) = placed(|p| p.margin(0).align(RectAlign::TOP_START));
    assert!(near(content.bottom(), anchor.top() - 5.0), "{anchor:?} {content:?}");
}

#[test]
fn the_apps_flag_opens_a_popover_and_hears_it_close() {
    let mut h = harness(false, |ui, open| {
        if ui.add(Link::new("What is new?")).clicked() {
            *open = true;
        }
        let button = ui.add(Button::new("Due date"));
        Popover::new(&button).open(open).show(|ui| ui.label("December 2026"));
    });
    assert!(h.query_by_label("December 2026").is_none());
    // From elsewhere in the app.
    h.get_by_label("What is new?").click();
    h.run();
    assert!(*h.state() && h.query_by_label("December 2026").is_some());
    h.key_press(Key::Escape);
    h.run();
    assert!(!*h.state() && h.query_by_label("December 2026").is_none());
    // From its own button, which also closes it.
    for shown in [true, false] {
        h.get_by_label("Due date").click();
        h.run();
        assert_eq!((*h.state(), h.query_by_label("December 2026").is_some()), (shown, shown));
    }
}
