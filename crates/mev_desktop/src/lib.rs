//! Desktop application services usable from any shell.

#[cfg(feature = "dialogs")]
pub mod dialogs;
pub mod logs;
pub mod paths;
#[cfg(any(feature = "toml", feature = "json"))]
pub mod settings;

pub use logs::LogBuffer;
pub use paths::{AppId, AppPaths};
#[cfg(any(feature = "toml", feature = "json"))]
pub use settings::{Format, Settings};
