# Colour schemes

`bevel-schemes` holds well-known colour schemes as their authors published them, and
`Theme::from_scheme` (feature `schemes` of `bevel-theme`) turns one into a theme that reads
at WCAG AA.

```toml
bevel-theme = { version = "0.1", features = ["schemes"] }
bevel-schemes = "0.1"
```

```rust,ignore
{{#include ../../bevel-examples/src/lib.rs:schemes}}
```

| Dark | Light |
| --- | --- |
| Tokyo Night, Catppuccin Mocha, Nord, Dracula, Gruvbox Dark, Rosé Pine, One Dark | Catppuccin Latte, Gruvbox Light, Solarized Light |

## Two layers

**`bevel-schemes` is data, verbatim.** Each `Scheme` is a [base16] palette: sixteen colours
from the background to the accents, exactly as in
[tinted-theming/schemes](https://github.com/tinted-theming/schemes), with its author and the
project it follows. A test checks the crate's values against the source files. It has no
dependency and builds without `std`, so it serves apps beyond egui too. A scheme's `slug`
is what an app saves; `counterpart()` gives the other variant of its family (Catppuccin
Mocha ↔ Latte, Gruvbox Dark ↔ Light), for a dark/light switch.

**`Theme::from_scheme` makes it read.** Most of these palettes are made for code, where a
comment may be faint on purpose; in an app, the same colour is a caption that must be read.
So the conversion:

- keeps the scheme's **ground**: the content surface is its background, and the other
  surfaces are taken from it toward its text (or toward black for the chrome and the fields
  of a dark scheme, white for the panels of a light one);
- takes its **hues**: `base0D` (blue) is the accent; each status tone takes the scheme's
  accent nearest in hue, since a slot's name is not its colour (Tokyo Night's `base08`,
  "red", is lavender), or a colour of that hue in the scheme's lightness and colourfulness
  when the scheme has none. Each accent stands for one tone at most, and two tones that
  would still look alike once readable are pulled apart, so the series of a chart never
  share a colour;
- makes each colour drawn as **text** (the three text levels, the accent, each tone's text)
  lighter or darker, keeping its hue and its colourfulness, until it reads at 4.5:1 on every
  surface it may lie on, the selection included: a green stays green, never a grey-green;
- darkens the **accent fill** until white button text reads on it.

The same adjustment serves an app's own colours on any theme, see
[Your own colours](theme.md#your-own-colours); `bevel_theme::contrast` does the measuring. `bevel-theme`'s tests run the contrast
check on every scheme's theme, so a new scheme or a change to the conversion can't ship
below AA.

## Each scheme, before and after

The lowest contrast of each role over the theme's surfaces (chrome, rail, panels, fields,
the selection), with the colour as published, then as the theme draws it. Hover a swatch
for its role and value.

{{#include schemes-table.md}}

## How they look

The kit's dashboard in each theme.

| | |
| --- | --- |
| ![Tokyo Night](images/schemes/tokyo-night.png) | ![Catppuccin Mocha](images/schemes/catppuccin-mocha.png) |
| ![Nord](images/schemes/nord.png) | ![Dracula](images/schemes/dracula.png) |
| ![Gruvbox Dark](images/schemes/gruvbox-dark.png) | ![Rosé Pine](images/schemes/rose-pine.png) |
| ![One Dark](images/schemes/one-dark.png) | ![Catppuccin Latte](images/schemes/catppuccin-latte.png) |
| ![Gruvbox Light](images/schemes/gruvbox-light.png) | ![Solarized Light](images/schemes/solarized-light.png) |

## Adding a scheme

Copy its file from tinted-theming's `base16/` folder into `bevel-schemes/data/`, list it in
`bevel-schemes/generate.py` (its slug, the name to show, its family, its upstream project and
license), run the script, then the screenshots
(`cargo test -p bevel-examples --test scheme_screenshots -- --ignored`) for this page.

[base16]: https://github.com/tinted-theming/home/blob/main/styling.md
