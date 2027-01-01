//! Where a toast puts its action: beside its detail, or under it.

use super::*;
use egui::{Rect, vec2};
use egui_kittest::{Harness, kittest::Queryable as _};

const LONG: &str = "feat(api): expose the shipments of a partner over GraphQL, with their whole history and their documents";

/// The toast's height, the detail's rect, the link's rect, the dots drawn.
fn drawn(detail: &'static str, truncate: bool) -> (f32, Rect, Rect, usize) {
    let mut h = Harness::builder().with_size(vec2(520.0, 300.0)).build_ui_state(
        move |ui, height: &mut f32| {
            let toast = Toast::new("Pipeline passed on !200").detail(detail).action("Open");
            *height = if truncate { toast.truncate_detail() } else { toast }.show(ui).response.rect.height();
        },
        0.0f32,
    );
    h.run();
    (*h.state(), h.get_by_label(detail).rect(), h.get_by_label("Open").rect(), h.query_all_by_label("·").count())
}

#[test]
fn a_short_detail_has_the_action_beside_it() {
    for truncate in [false, true] {
        let (_, detail, link, dots) = drawn("feat(api): GraphQL", truncate);
        assert!(link.left() > detail.right() && link.center().y < detail.bottom(), "{detail:?} {link:?}");
        assert_eq!(dots, 1);
    }
}

#[test]
fn a_long_detail_puts_the_action_on_its_own_line_without_a_dot() {
    let (_, detail, link, dots) = drawn(LONG, false);
    assert!(link.top() >= detail.bottom(), "{detail:?} {link:?}");
    assert_eq!(link.left(), detail.left());
    assert_eq!(dots, 0, "no dot left hanging");
}

#[test]
fn a_truncated_detail_keeps_the_action_on_its_line_and_every_toast_one_height() {
    let (height, detail, link, dots) = drawn(LONG, true);
    assert!(link.left() > detail.right() && link.center().y < detail.bottom(), "{detail:?} {link:?}");
    assert_eq!(dots, 1);
    assert_eq!(height, drawn("feat(api): GraphQL", true).0);
    assert!(height < drawn(LONG, false).0);
}

#[test]
fn a_toast_is_as_tall_with_an_action_beside_its_detail_as_without() {
    let ctx = egui::Context::default();
    let height = |toast: fn() -> Toast<'static>| {
        let mut height = 0.0;
        for _ in 0..2 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.spacing_mut().interact_size.y = 40.0;
                height = toast().show(ui).response.rect.height();
            });
            output.textures_delta.clear();
        }
        height
    };
    let alone = height(|| Toast::new("Pipeline passed").detail("GraphQL endpoint"));
    assert_eq!(height(|| Toast::new("Pipeline passed").detail("GraphQL endpoint").action("Open")), alone);
}
