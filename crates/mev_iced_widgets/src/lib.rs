//! Theme-driven Iced widget styles and reusable UI composites.
//!
//! All colours are read through [`mev_iced::theme::palette_of`], and icon
//! slots accept caller-supplied elements so no SVG backend or global handle
//! cache is required.

pub mod composites;
pub mod styles;

pub use composites::*;
pub use styles::*;
