//! OS accent colour and contrast preference watching via `mundy`.

use crate::{Srgba, SystemColors};

/// Start watching the OS accent colour and contrast preferences.
///
/// The returned stream yields [`mundy::Preferences`] values that can be
/// converted with [`from_preferences`].
#[must_use]
pub fn preferences_stream() -> mundy::PreferencesStream {
    mundy::Preferences::stream(mundy::Interest::AccentColor | mundy::Interest::Contrast)
}

/// Convert a [`mundy::Preferences`] snapshot into framework-independent
/// [`SystemColors`].
#[must_use]
pub fn from_preferences(prefs: mundy::Preferences) -> SystemColors {
    let channel = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    SystemColors {
        accent: prefs
            .accent_color
            .0
            .map(|c| Srgba::rgb(channel(c.red), channel(c.green), channel(c.blue))),
        high_contrast: prefs.contrast.is_more(),
    }
}
