//! Semantic colors, appearance, and sizing for desktop interfaces.

mod graphite;
mod metrics;
mod palette;

pub use graphite::{GRAPHITE_DARK, GRAPHITE_LIGHT};
pub use metrics::Metrics;
pub use palette::Palette;

/// sRGB channels and alpha, stored without premultiplication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Srgba(pub [u8; 4]);

impl Srgba {
    /// An opaque sRGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }

    /// WCAG relative luminance of the RGB channels. Composite transparent
    /// colors against their actual background before measuring contrast.
    #[must_use]
    pub fn luminance(self) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        let [r, g, b, _] = self.0;
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    }

    /// WCAG contrast ratio for two opaque colors.
    #[must_use]
    pub fn contrast(self, other: Self) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

/// The app's preferred appearance. The shell supplies its system setting.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    #[must_use]
    pub const fn is_dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }
}
