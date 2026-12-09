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
| `Switch` | On/off with its label (or the track alone, the label kept as the accessible name) |
| `Segmented` | One choice among a few; the arrow keys move it |
| `FilterChip` | A rounded on/off filter that takes a tone when on |
| `ChoiceChip` | One choice of a small set as a chip (a radio button to screen readers), outlined or `solid` |
| `LegendChip` | A clickable legend entry with a dot, a name and a count: selected, dimmed, outlined |
| `Badge` | A state, tag or label: strong capitals, monospace, pill, outlined; a leading dot or app-painted mark |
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
| `NumberField` | A number with − and + buttons and a unit, within a range, in steps, with the region's own format |
| `FormField` | What goes around a form control: its label (and an "optional" tag), its help or its error, an aside |

![Buttons](images/kit/buttons-dark.png)
![Choices](images/kit/choices-dark.png)
![Badges](images/kit/badges-dark.png)
![Figures](images/kit/figures-dark.png)
![Messages](images/kit/messages-dark.png)
![Structure](images/kit/structure-light.png)
![Forms](images/kit/forms-dark.png)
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

## Crisp at every scale

egui rounds rectangles, text and straight segments to pixels, but a "1-point" line at 125 %
is 1.25 device pixels and covers two pixel rows, both half-tinted. The kit's rules, borders
and bars are sized in **device pixels** and snapped (`kit::paint`): a divider is one solid
pixel row at 100, 125, 150 or 200 %. The `Crisp` trait gives an app's own painting the same
helpers (`hairline_h`, `hairline_v`, `crisp_fill`, `crisp_frame`), and the kit's tests check
the coverage of each pixel row at fractional scales. For egui's own `Frame`, `Card::frame_for(ui)`
and `Theme::card_frame_for(ctx)` give a card frame whose outline is one device pixel at the
current scale (`Card::frame(&kit)` and `Theme::card_frame()` keep a one-point outline).

## Keyboard and screen readers

Every interactive control takes focus with Tab, shows the kit's focus ring, and activates with
Enter or Space; `Segmented` and `RadioGroup` also move with the arrows, a closed `Select` and a
`NumberField` step with the up and down ones. Each reports a role and a name to AccessKit (a
switch as a switch with its state, a check box as checked, unchecked or mixed, a segmented
control or a radio group as a radio group, a select as a combo box with its value, a number
field as a spin button with its bounds, a callout as an alert), so tests find them by label:
`harness.get_by_label("Hide zeros")`. Inside a `FormField`, the label is the control's name.

## Text and languages

The controls draw the text they are given and never translate it: labels, the dismiss and
clear buttons' names (`dismissible_named`, `clear_button`), a number field's button names
(`button_names`) and a form field's "optional" tag come from the app. A section
header's capitals are the app's choice too, since case is a matter of the language.
