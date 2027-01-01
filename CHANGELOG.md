# CHANGELOG

All notable changes to this project will be documented in this file.

## [0.1.10] - 2027-01-01

### 🚀 Features

- **widgets**: Tooltips that say a word, or lay out figures, an item or a person
- **widgets**: A list row can carry a check box, a switch or a count in a tone, and say what it is
- **widgets**: A toast keeps its action beside its detail, or on a line of its own
- **widgets**: A command box can show several commands on their own lines
- **widgets**: Context menus, and menus with a title, groups and ticked items
- **widgets**: A link takes a tone, a medium weight and an ellipsis when the room is short
- **widgets**: A split button, for an action with other ways to run it
- **widgets**: A tab can carry a dot that says something there needs a look
- **widgets**: A badge can be clicked: an item's number that opens it, a role that can be changed
- **widgets**: A popover opens on the side it is told, with the margin it is given
- **widgets**: A dialog's body can reach its edges, and its footer hold more than a hint
- **widgets**: A segmented control can fill the width and explain each option

### 🐛 Bug Fixes

- **widgets**: A select's long option ends in "…" in the field and shows whole in its list
- **widgets**: A toast's action sits as close under the title as a detail alone does
- **widgets**: A tooltip's bar keeps its proportions however large its shares are
- **widgets**: A tooltip is as tall as its words, not as the app's controls
- **widgets**: A list row stays unwind-safe with a check box or a switch in it
- **widgets**: Satisfy clippy 1.101 in the font metrics

### 📚 Documentation

- The example sheet's settings keep what is ticked, and the guide a comma
- The guide shows the kit's tooltips, split buttons, context menus and settings dialogs
- **widgets**: A split button's menu name is for screen readers, the tooltip is the app's

### 🧪 Tests

- **widgets**: A select's list stays in the window when its field does not
- **widgets**: A multi-line command box breaks a word longer than its width
- **widgets**: The focus stays where the arrows put it while a menu is open
- **widgets**: A clearer name for the test of the tabs' dots
- **widgets**: A clickable badge is pressed with Space as well as Enter

### ⚙️ Miscellaneous

- **deps**: Bump the actions group across 1 directory with 2 updates


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.9...v0.1.10

## [0.1.9] - 2026-12-17

### 🐛 Bug Fixes

- **theme**: No two status tones of a colour scheme share a colour


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.8...v0.1.9

## [0.1.8] - 2026-12-17

### 🚀 Features

- **theme**: Any colour of the app's own reads at WCAG AA on any theme, and the schemes keep their true hues

### 🐛 Bug Fixes

- **theme**: An adjusted colour reads on every ground even when they straddle mid-grey

### ⚙️ Miscellaneous

- **deps**: Bump the actions group across 1 directory with 2 updates


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.7...v0.1.8

## [0.1.7] - 2026-12-16

### 🚀 Features

- **theme**: Well-known colour schemes as themes that read at WCAG AA, in the new bevel-schemes crate

### 🐛 Bug Fixes

- **schemes**: Authors' links in the docs stop before the punctuation that follows them


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.6...v0.1.7

## [0.1.6] - 2026-12-16

### 🐛 Bug Fixes

- **theme**: Every text, accent and badge of both themes reads at WCAG AA, on the selection too

### 🧪 Tests

- **theme**: The contrast test covers the selected rail item's surface


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.5...v0.1.6

## [0.1.5] - 2026-12-11

### 🚀 Features

- **widgets**: A combobox finds an option in a long list as it is typed
- **widgets**: Text can be centred by its capitals, next to an icon or in a bar
- **i18n**: The system's country and countries' names in every well-covered language

### 🐛 Bug Fixes

- **i18n**: The countries' list holds countries only
- **i18n**: Bevel-i18n builds with its dependencies at their lowest allowed versions

### 🧪 Tests

- **widgets**: A font's cap height is the same in points at 100 % and 200 %

### 🏗️ Build

- **i18n**: Bevel-i18n runs on ICU4X 2.4, so apps can use crates that need it


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.4...v0.1.5

## [0.1.4] - 2026-12-09

### 🚀 Features

- **widgets**: The kit gains tabs, list rows, folding sections, links, removable chips, wells, commands to copy, menus, popovers, dialogs and toasts

### 🐛 Bug Fixes

- **widgets**: A menu grows to its widest item and gives the focus back after a pick, and tabs have a name of their own

### 📚 Documentation

- The kit guide shows navigation, overlays and a dialog

### 🧪 Tests

- **widgets**: An open menu moves with the arrows and a popover closes on Escape


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.3...v0.1.4

## [0.1.3] - 2026-12-09

### 🚀 Features

- **widgets**: The kit gains form controls: check boxes, radio groups, drop-down lists, text areas, number fields and the frame that labels them

### 🐛 Bug Fixes

- **widgets**: A segmented control's segments and a select's options belong to their group for screen readers
- **widgets**: Number fields keep what is typed, radio options belong to their group, and a select leaves the focus where a click put it
- **deps**: Serde 1.0.230 replaces the yanked 1.0.229 in the lockfile

### 📚 Documentation

- The kit guide's screenshots keep their bottom margin

### ⚙️ Miscellaneous

- **deps**: Bump the actions group with 2 updates


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.2...v0.1.3

## [0.1.2] - 2026-12-07

### 🚀 Features

- **widgets**: A callout can hold its action at its right, on the message's line
- **widgets**: A figure tile's trend can take any tone too
- **widgets**: A metric row's trend can take any tone, for a change to watch rather than an alarm
- **theme**: Theme::card_frame_for(ctx) draws a card's outline one device pixel wide
- **widgets**: The kit gains choice and legend chips, badge marks, richer figures and messages, and crisp card outlines

### 🐛 Bug Fixes

- **widgets**: Password fields, trends and clickable metric rows speak and show focus right, and period bars always fit
- **widgets**: Badges, callouts, empty states and metric rows stay Send, Sync and unwind-safe

### 📚 Documentation

- The kit guide and its screenshots show the new chips, badge marks, figures and messages

### 🧪 Tests

- **widgets**: The rendering tests draw on one shared GPU device, so software Vulkan no longer crashes them on CI


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.1...v0.1.2

## [0.1.1] - 2026-12-07

### 🚀 Features

- **theme**: Theme::apply installs the widget kit, built from the theme's tokens
- **widgets**: A ready-to-use kit of everyday controls, crisp at fractional scales

### 🐛 Bug Fixes

- **deps**: serde_json 1.0.157 closes RUSTSEC-2026-0649 in the test dependencies
- **deps**: pin-project-lite 0.2.19 replaces the yanked 0.2.17 in the lock file

### 📚 Documentation

- The guide shows every kit control, with screenshots in both themes

### ⚙️ Miscellaneous

- **deps**: Bump the actions group across 1 directory with 3 updates


**Full Changelog**: https://github.com/julien-langlois/bevel/compare/v0.1.0...v0.1.1

## [0.1.0] - 2026-11-16

### 🚀 Features

- Bevel 0.1.0, egui design tokens, controls and native window chrome

### 🐛 Bug Fixes

- **ci**: Pass on macOS and Windows, raise the minimal dependency versions


