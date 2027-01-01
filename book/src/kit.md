# The kit: everyday controls

`bevel_widgets::kit` is a ready-to-use set of the controls most app screens need, all drawn
from one set of design roles (a `Kit`): text and surface colors, an accent, status tones,
radii, sizes and the text families. `Theme::apply` (bevel-theme, `widgets` feature) builds the
kit from the theme's tokens and installs it, so after it every control below needs no style
argument:

```rust,ignore
use bevel_widgets::kit::{Button, Switch, Segmented, Badge, Status, Callout};

Theme::dark().apply(ctx);           // once, and on a theme switch

if ui.add(Button::primary("Save changes")).clicked() { /* … */ }
ui.add(Switch::new(&mut hide_zeros, "Hide zeros"));
ui.add(Segmented::new(&mut range, &["4 weeks", "Quarter"]));
ui.add(Badge::new("MERGED", kit.tones.success).strong());
Callout::new("Since last session: 1 merged").status(Status::Info).dismissible().show(ui);
```

Without bevel-theme, `Kit::install` takes an app's own roles, and with no kit installed at all
the controls derive one from egui's visuals (`Kit::from_visuals`).

`cargo run -p bevel-examples --bin kit` shows every control in a window.

## What it holds

| Control | For |
| --- | --- |
| `Button` | Text buttons: `Primary`, `Secondary`, `Ghost`, `Danger`; two sizes; an optional icon the app paints; `name()` for an icon-only button's screen-reader name; `width()` to plan a row |
| `SplitButton` | A main action and, behind a chevron, its variants: one control to look at, two to press; the variants of `Button` |
| `Switch` | On/off with its label (or the track alone, the label kept as the accessible name) |
| `Segmented` | One choice among a few; the arrow keys move it; as wide as its column (`fill_width`) |
| `FilterChip` | A rounded on/off filter that takes a tone when on |
| `ChoiceChip` | One choice of a small set as a chip (a radio button to screen readers), outlined or `solid` |
| `LegendChip` | A clickable legend entry with a dot, a name and a count: selected, dimmed, outlined |
| `Badge` | A state, tag or label: strong capitals, monospace, pill, outlined; a leading dot or app-painted mark; `clickable`, it is a button |
| `Counter` | A round count ("99+" past 99), solid or subtle |
| `StatusDot`, `LegendItem` | A dot (named for screen readers), a legend entry with its value |
| `Avatar` | Initials in a tone that stays with the name |
| `Spinner` | Work in progress, repainting at 12 frames a second rather than the display's rate |
| `ProgressBar`, `StackedBar` | A share of a whole; several shares side by side |
| `Stat`, `MetricRow` | A figure tile (with a trend, a highlight, a bar per period, a colored caption); a "name … value" row (with a trend, an indent, a mark, dimmed, clickable) |
| `Callout`, `EmptyState` | A message in the page in the tone of its `Status` (or any tone), with the app's own sign, a body under the text (`show_with`) or an action at its right (`show_trailing`), dismissible; what an empty page shows, with its own icon |
| `Card`, `SectionHeader`, `Divider`, `KeyValues` | The structure of a page |
| `Keycap`, `Shortcut` | Keys and key combinations in hints and help sheets |
| `Field` | A text field with an icon, a hint, a clear button and an "in use" accent; hidden (`password`), in error, monospace |
| `TextArea` | A text field of several lines that grows with its text, with a character limit; in error, monospace |
| `Checkbox` | A check box with its label and an optional detail under it; partly checked (`indeterminate`); the box alone |
| `RadioGroup` | One choice among a few as radio buttons, each with an optional detail; as outlined cards; in a row |
| `Select` | A drop-down list drawn like a field, the chosen option ticked; a placeholder; in error |
| `Combobox` | A `Select` you can type into, for long lists: what is typed filters the options, accents and case aside, the matched letters in the accent |
| `NumberField` | A number with − and + buttons and a unit, within a range, in steps, with the region's own format |
| `FormField` | What goes around a form control: its label (and an "optional" tag), its help or its error, an aside |
| `Tabs` | The views of a page as underlined tabs with optional counts and status dots, or of a narrow panel as a grid of pills; the arrow keys move them |
| `ListRow` | A row of a list that can be picked: a sign, its text and a muted line under it, a count (in a tone, if it matters) or a keycap at the right; selected, indented; with a check box or a switch the whole row flips |
| `Collapsible` | A section that folds under a heading in small capitals, a summary kept at its right; the open state in egui's memory or the app's |
| `Link` | Text in the accent, or in a tone, that reads as a link, with an optional sign after it; in the medium weight; cut to the room it has |
| `RemovableChip` | Something applied (a filter, a label) as a chip with a cross: a click or Backspace takes it away |
| `Well` | A sunken box inside a panel or a card, one step down from the surface |
| `CommandBox` | A command or value to copy, in monospace, on one line or several (`multiline`); copies whole on a click and says so for a moment |
| `Menu`, `MenuItem`, `MenuHeading`, `MenuSeparator` | Actions opened from a button or a right click: items with a sign and a key, a danger item, ticked ones, groups with their heading; what the menu acts on at its top; the arrows move through them |
| `Popover` | Anything opened from a button over the page (a calendar, a preview), closed by a click outside or Escape; its side, gap and margin |
| `Tooltip` | What a control does or what a figure means, on hover or on the keyboard focus: a word and its key, or a title, figures with their swatches, a bar, a person, badges |
| `Dialog` | A window that waits for an answer: a heading with a sign, a title and a subtitle, the body, a footer with a key hint and the buttons; a body up to the edges, for tabs down a side |
| `Toast` | A short note that something happened, in its status's tone, with an action link and a dismiss button; its detail kept on one line |

![Buttons](images/kit/buttons-dark.png)
![Choices](images/kit/choices-dark.png)
![Badges](images/kit/badges-dark.png)
![Figures](images/kit/figures-dark.png)
![Messages](images/kit/messages-dark.png)
![Structure](images/kit/structure-light.png)
![Forms](images/kit/forms-dark.png)
![Navigation](images/kit/navigation-dark.png)
![Overlays](images/kit/overlays-light.png)
![Tooltips](images/kit/tooltips-light.png)
![A dialog](images/kit/dialog-dark.png)
![A dialog with its tabs down a side](images/kit/settings-dark.png)
![A dashboard from the kit](images/kit/dashboard-dark.png)

## Forms

A form is a column of `FormField`s, each around one control. The frame draws the label, then
the control the closure draws, then a help line, or the error in the danger tone in its place;
an aside sits at the right of that line (a count, a limit). It ties the control to the label and
to the help or error, so a screen reader names the control by its label and reads the line as
its description. Outlining the control itself stays the control's job: `Field`, `TextArea`,
`Select` and `NumberField` take `.error(true)`.

```rust,ignore
use bevel_widgets::kit::{Checkbox, Field, FormField, NumberField, RadioGroup, Select, TextArea};

FormField::new("Name").optional("optional").help("Shown in the tab")
    .show(ui, |ui| Field::new(&mut name).hint("GitLab's name").show(ui));

let wrong = branches.contains(' ');
FormField::new("Tracked branches")
    .help("Comma-separated, in the table's order")
    .error(wrong.then_some("Branch names have no spaces"))
    .show(ui, |ui| Field::new(&mut branches).mono().error(wrong).show(ui));

FormField::new("Activity")
    .show(ui, |ui| Select::new(&mut activity, &["Design", "Development", "Review"]).show(ui));

let count = format!("{} / 255", comment.chars().count());
FormField::new("Comment").aside(&count)
    .show(ui, |ui| TextArea::new(&mut comment).rows(3).char_limit(255).show(ui));

FormField::new("Refresh every")
    .show(ui, |ui| NumberField::new(&mut minutes).range(1.0..=120.0).unit("minutes").show(ui));

ui.add(Checkbox::new(&mut forget, "Also delete the token").detail("No other project uses it"));
ui.add(RadioGroup::new(&mut intake, &["Every new MR", "Only those I add"])
    .details(&["Tracked as soon as it is opened.", "By number, link or the palette."])
    .cards()
    .name("How merge requests come in"));
```

- **Check boxes** toggle from the whole row (box, label and detail). `indeterminate` shows a
  dash for "some of a list" and reports a mixed state; a click then checks the box, and the app
  clears the mixed state.
- **Radio groups** move the choice with the four arrows while an option has focus, as
  `Segmented` does. `cards()` gives each option a card, for a few choices that each need a
  sentence; `horizontal()` puts them in a row.
- **Selects** open their list on a click, Space or Enter, with the chosen option ticked and
  focused; a pick or Escape closes it and gives the focus back to the field. Closed and
  focused, the up and down arrows step through the options, as a native select does.
- **Comboboxes** look like a select, closed. A click, Enter, Space or a typed letter opens them
  as a search box: the options holding what is typed stay (folded with `bevel_i18n::Folder` for
  `.locale(..)`, those starting with it first), with the count left at the field's end. The
  arrows move through them, Enter or a click picks, Escape or a click outside keeps the choice.
  Its texts (`search_hint`, `no_match`, `count`) are English until the app sets them.
- **Number fields** step with their buttons and with the up and down arrows; typed text is
  read on Enter or when the field loses focus, clamped to the range and rounded to the
  decimals, and text that is not a number keeps the old value. `format` and `parse` take the
  region's digits and separators, for instance from `localized::LocaleNumbers`:

  ```rust,ignore
  NumberField::new(&mut ratio).decimals(1)
      .format(|v| numbers.format(v, 1..=1))
      .parse(|text| numbers.parse(text).ok())
      .show(ui);
  ```

## Navigation and overlays

```rust,ignore
use bevel_widgets::kit::{Collapsible, CommandBox, Dialog, Link, ListRow, Menu, MenuItem, MenuSeparator, RemovableChip, SplitButton, Status, Tabs, Toast};

ui.add(Tabs::new(&mut view, &["Overview", "Changes", "Pipelines"]).counts(&[None, Some(12), None]).name("Merge request"));
ui.add(Tabs::new(&mut panel, &["Review", "Changes", "Ticket", "Pipelines"]).pills(2).name("Inspector"));
// A dot after a name says a tab wants attention, and why to screen readers.
ui.add(Tabs::new(&mut view, &["Overview", "Pipelines"]).dots(&[None, Some((Status::Danger, "failed"))]));

if ui.add(ListRow::new("Waiting on me").trailing("4").selected(current == 1)).clicked() { current = 1; }
if ui.add(ListRow::new("Hide drafts").trailing("3").switch(&mut hide_drafts)).changed() { /* … */ }

Collapsible::new("PEOPLE").summary("3").show(ui, |ui| { /* rows */ });

if RemovableChip::new("label: backend").show(ui).removed { filters.remove(i); }
if ui.add(Link::new("Show in the table")).clicked() { /* … */ }
ui.add(CommandBox::new("git cherry-pick -x a23fed5"));

let snooze = ui.add(Button::new("Snooze"));
Menu::new(&snooze).show(|ui| {
    if ui.add(MenuItem::new("For 1 hour").keycap("1")).clicked() { /* … */ }
    ui.add(MenuSeparator);
    if ui.add(MenuItem::new("Stop tracking").danger()).clicked() { /* … */ }
});

// A right click on a row (or the Menu key) opens the menu of what it names.
Menu::context(&row).title("!482").subtitle("GraphQL endpoint for shipments").show(|ui| {
    if ui.add(MenuItem::new("By age").radio(sort == Sort::Age)).clicked() { sort = Sort::Age; }
});

let copy = SplitButton::new("Copy the report").menu_name("Other formats").show(ui);
if copy.main.clicked() { /* … */ }
Menu::new(&copy.menu).show(|ui| { /* the other formats */ });

if open {
    let shown = Dialog::new("log-time", "Log time").subtitle("#4271").hint("Esc", "to cancel").show(
        ctx,
        |ui| { /* fields */ },
        |ui| ui.add(Button::primary("Log time")).clicked(), // the footer lays buttons right to left
    );
    if shown.close || shown.footer { open = false; }
}
```

- **Dialogs** are the app's to open and close: it calls `show` each frame while one is open
  and closes it when the response says so (the close button, Escape, a click on the dimmed
  page) or when a footer button does. egui's modal blocks the page behind it. For a body up to the
  dialog's edges and more than a hint in the footer, `show_sections` lays out the parts one by one
  in a single closure, so that they can share what they change:

  ```rust,ignore
  Dialog::new("settings", "Settings").body_margin(Margin::ZERO).heading_rule().show_sections(ctx, |dialog| {
      dialog.body(|ui| { /* the tabs, then the page */ });
      dialog.footer_row(|row| {
          row.aside(|ui| ui.add(Link::new("Open the file")));
          row.buttons(|ui| ui.add(Button::primary("Done")));
      });
  });
  ```
- **Menus and popovers** open on a click on their anchor and close on a click outside or
  Escape; a menu also closes on a pick, and its first item takes the focus when it opens.
  `keep_open` leaves the menu there after a pick, for options ticked one after the other. Both take
  a side (`align`), a `gap`, and an `open` flag when the app opens them itself.
- **Each part of a control** can have its own tooltip: `Tabs::show_each` and `Segmented::show_each`
  hand over the response of every tab or segment.
- **Toasts** are drawn one at a time; the stack, its corner and how long each stays are the
  app's.
- **Wells** sit in what is already a surface (a side panel, a card); a `Card` sits on the
  content area.

## Tooltips

`TooltipExt` puts a tooltip on any response. A word is enough for an action; figures get a layout
that reads at a glance instead of a sentence:

```rust,ignore
use bevel_widgets::kit::{Figure, Tooltip, TooltipExt as _};

ui.add(Button::new("Refresh")).tooltip(Tooltip::from("Read everything again").key("F5"));

column.tooltip(
    Tooltip::new()
        .title("Week of 14 December")
        .figure(Figure::new("Merged", "11").square(merged).note("55 %"))
        .figure(Figure::new("In review", "9").square(review).note("45 %"))
        .figure(Figure::new("Total", "20").strong())
        .bar([(11.0, merged), (9.0, review)])
        .hint("Click to list them")
        .at_pointer(), // over a chart, beside the pointer
);
```

A tooltip shows on a disabled control too, to say why it is, and on the control that Tab or an
arrow reaches. Escape or a press takes it away. Screen readers hear it as the control's
description, or as its name when the control has none (an icon alone).

## Crisp at every scale

egui rounds rectangles, text and straight segments to pixels, but a "1-point" line at 125 %
is 1.25 device pixels and covers two pixel rows, both half-tinted. The kit's rules, borders
and bars are sized in **device pixels** and snapped (`kit::paint`): a divider is one solid
pixel row at 100, 125, 150 or 200 %. The `Crisp` trait gives an app's own painting the same
helpers (`hairline_h`, `hairline_v`, `crisp_fill`, `crisp_frame`), and the kit's tests check
the coverage of each pixel row at fractional scales. For egui's own `Frame`, `Card::frame_for(ui)`
and `Theme::card_frame_for(ctx)` give a card frame whose outline is one device pixel at the
current scale (`Card::frame(&kit)` and `Theme::card_frame()` keep a one-point outline).

Text next to an icon or in a bar reads centred when its capitals are, not its box (which keeps
room for descenders): `paint::cap_centred_top(painter, &galley, center_y)` gives the top to paint
a one-line galley at, and `paint::cap_height` the height of a font's capitals.

## Keyboard and screen readers

Every interactive control takes focus with Tab, shows the kit's focus ring, and activates with
Enter or Space; `Segmented`, `RadioGroup` and `Tabs` also move with the arrows, a closed `Select`
and a `NumberField` step with the up and down ones, the items of an open `Menu` take the focus in
turn with them, and a focused `RemovableChip` goes on Backspace or Delete. The Menu key and
Shift+F10 open a `Menu::context` on the focused control. A `ListRow` with a check box or a switch
is one stop, and flips from anywhere on the row. Each reports a role and a name to AccessKit (a
switch as a switch with its state, a check box as checked, unchecked or mixed, a segmented
control or a radio group as a radio group, a select as a combo box with its value, a number
field as a spin button with its bounds, a callout as an alert, tabs as a tab list, a list row as
an option, a fold as expanded or collapsed, a link as a link, a menu as a menu, a dialog by its
title, a toast as a polite status), so tests find them by label:
`harness.get_by_label("Hide zeros")`. Inside a `FormField`, the label is the control's name.

## Text and languages

The controls draw the text they are given and never translate it: labels, the dismiss and
clear buttons' names (`dismissible_named`, `clear_button`), a number field's button names
(`button_names`), a form field's "optional" tag, a dialog's close button (`close_name`), a
toast's dismiss button (`dismiss_name`), a removable chip's name (`remove_name`), a command
box's name and "Copied" (`copy_name`, `copied_text`), a split button's chevron (`menu_name`) and a
clickable badge's name (`name`) come from the app; English ones stand in when it gives none. A section
header's capitals are the app's choice too, since case is a matter of the language.
