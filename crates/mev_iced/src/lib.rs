//! Opt-in adapters for Iced. The calling application supplies its renderer.

#[cfg(feature = "commands")]
pub mod commands;
#[cfg(feature = "theme")]
pub mod theme;
