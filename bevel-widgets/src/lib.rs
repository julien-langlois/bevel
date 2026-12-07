#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! Small, reusable egui components for desktop and web apps.
//!
//! Applications own their assets, themes, layouts, commands and document semantics. Components
//! accept focused style values and return egui responses; no application engine is required.
//!
//! The [bevel guide](https://julien-langlois.github.io/bevel/controls.html) explains how the pieces fit,
//! with complete examples and screenshots.

pub mod buttons;
pub mod direction;
pub mod docking;
mod focus;
pub mod fonts;
pub mod icons;
pub mod kit;
pub mod layout;
pub mod localized;
pub mod panes;
pub mod tabs;
#[cfg(all(feature = "screen-testing", not(target_arch = "wasm32")))]
pub mod testing;
pub mod text;
pub mod theme;
