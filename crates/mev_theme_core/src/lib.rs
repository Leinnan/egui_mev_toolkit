//! Semantic colors, appearance, and sizing for desktop interfaces.

mod accent;
mod graphite;
mod metrics;
mod palette;
#[cfg(feature = "native")]
pub mod system;

pub use accent::{AccentPreset, AdjustedAccent, SystemColors, adjust_accent, group_palette};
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

    /// Return this color with a straight-alpha channel `0..=255`.
    #[must_use]
    pub const fn with_alpha(self, alpha: u8) -> Self {
        let [r, g, b, _] = self.0;
        Self([r, g, b, alpha])
    }

    /// Return this color with a floating-point alpha clamped to `0.0..=1.0`.
    #[must_use]
    pub fn with_alpha_f32(self, alpha: f32) -> Self {
        let alpha = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        self.with_alpha(alpha)
    }

    /// Linearly blend two opaque sRGB colors, clamping `t` to `0.0..=1.0`.
    #[must_use]
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let lerp = |a: u8, b: u8| {
            let a = f32::from(a);
            let b = f32::from(b);
            (a + (b - a) * t).round().clamp(0.0, 255.0) as u8
        };
        let [r1, g1, b1, _] = self.0;
        let [r2, g2, b2, _] = other.0;
        Self::rgb(lerp(r1, r2), lerp(g1, g2), lerp(b1, b2))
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

    /// Black or white, whichever achieves stronger WCAG contrast against `self`.
    #[must_use]
    pub fn readable_on(self) -> Self {
        let black = Self::rgb(0, 0, 0);
        let white = Self::rgb(255, 255, 255);
        if self.contrast(black) >= self.contrast(white) {
            black
        } else {
            white
        }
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
