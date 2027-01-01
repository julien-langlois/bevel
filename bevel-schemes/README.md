# bevel-schemes

Well-known colour schemes as their published [base16] palettes, verbatim: data only, no
dependency, `no_std`.

| Dark | Light |
| --- | --- |
| Tokyo Night, Catppuccin Mocha, Nord, Dracula, Gruvbox Dark, Rosé Pine, One Dark | Catppuccin Latte, Gruvbox Light, Solarized Light |

```rust
let scheme = bevel_schemes::by_slug("dracula").unwrap();
println!("{} by {}: background {:?}", scheme.name, scheme.author, scheme.background());
for dark in bevel_schemes::of_variant(bevel_schemes::Variant::Dark) {
    println!("{}", dark.name);
}
```

Each `Scheme` keeps the sixteen colours as published, so they can be checked against the
source. Several of them don't read at WCAG AA as they are (comments, some accents): an app
maps them onto its own roles and fixes that. `bevel-theme` does both with
`Theme::from_scheme` (feature `schemes`); see the guide's
[colour schemes](https://julien-langlois.github.io/bevel/schemes.html) page, which shows each
palette before and after.

## Where the palettes come from

The YAML files in `data/` are copies of
[tinted-theming/schemes](https://github.com/tinted-theming/schemes) (`base16/`, MIT,
`data/LICENSE-tinted-theming`); `src/data.rs` is generated from them by `generate.py`, and a
test checks they still match. Each scheme names its base16 author and the project it
follows, every one under the MIT license.

## License

The code is licensed under either of the Apache License, Version 2.0 or the MIT license, at
your option. The palettes are under the MIT license of their authors.

[base16]: https://github.com/tinted-theming/home/blob/main/styling.md
