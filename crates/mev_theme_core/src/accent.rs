//! Accent presets, contrast-enforcing accent adjustment, and categorical
//! palette colors.

use crate::{Palette, Srgba};

/// User-selectable accent colour choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccentPreset {
    #[default]
    System,
    Amber,
    Blue,
    Green,
    Teal,
    Violet,
    Rose,
}

impl AccentPreset {
    pub const ALL: [Self; 7] = [
        Self::System,
        Self::Amber,
        Self::Blue,
        Self::Green,
        Self::Teal,
        Self::Violet,
        Self::Rose,
    ];

    /// Resolve a persisted key back to its preset (defaults to `System`).
    #[must_use]
    pub fn from_key(key: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|preset| preset.key() == key)
            .unwrap_or_default()
    }

    /// Stable lowercase key suitable for settings files.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Amber => "amber",
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Violet => "violet",
            Self::Rose => "rose",
        }
    }

    /// The starting colour before contrast adjustment.
    #[must_use]
    pub const fn seed(self, dark: bool, system_accent: Option<Srgba>) -> Srgba {
        if matches!(self, Self::System)
            && let Some(color) = system_accent
        {
            return color;
        }
        let (light, night) = match self {
            Self::System | Self::Blue => {
                (Srgba::rgb(0x00, 0x5C, 0xB8), Srgba::rgb(0x4C, 0x8D, 0xFF))
            }
            Self::Amber => (Srgba::rgb(0x88, 0x4B, 0x08), Srgba::rgb(0xE8, 0xA3, 0x3D)),
            Self::Green => (Srgba::rgb(0x1E, 0x6D, 0x43), Srgba::rgb(0x79, 0xD6, 0xA1)),
            Self::Teal => (Srgba::rgb(0x00, 0x6B, 0x69), Srgba::rgb(0x62, 0xD4, 0xCC)),
            Self::Violet => (Srgba::rgb(0x60, 0x42, 0xA9), Srgba::rgb(0xBE, 0xA8, 0xFF)),
            Self::Rose => (Srgba::rgb(0xA1, 0x35, 0x60), Srgba::rgb(0xFF, 0x9A, 0xBD)),
        };
        if dark { night } else { light }
    }
}

/// OS accent and contrast preferences supplied by the shell (or `system` with
/// the `native` feature).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemColors {
    pub accent: Option<Srgba>,
    pub high_contrast: bool,
}

/// Contrast-adjusted accent roles computed for a target appearance and surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdjustedAccent {
    pub accent: Srgba,
    pub hover: Srgba,
    pub on_accent: Srgba,
    pub soft: Srgba,
}

/// Adjust a seed accent so it achieves at least WCAG AA contrast (4.5:1, or
/// 5.0:1 when `high_contrast` is set) against both `on_accent` and every
/// surface tinted with the soft accent fill.
#[must_use]
pub fn adjust_accent(
    seed: Srgba,
    dark: bool,
    high_contrast: bool,
    surfaces: &[Srgba],
    soft_opacity: f32,
) -> AdjustedAccent {
    let opacity = soft_opacity.clamp(0.0, 1.0);
    let toward = if dark {
        Srgba::rgb(255, 255, 255)
    } else {
        Srgba::rgb(0, 0, 0)
    };
    let on_accent = if dark {
        Srgba::rgb(0, 0, 0)
    } else {
        Srgba::rgb(255, 255, 255)
    };
    let target_surface_ratio = if high_contrast { 5.0 } else { 4.5 };

    let reads = |candidate: Srgba| {
        candidate.contrast(on_accent) >= 4.5
            && surfaces
                .iter()
                .all(|&bg| candidate.contrast(bg.mix(candidate, opacity)) >= target_surface_ratio)
    };

    let adjusted = (0..=32)
        .map(|step| seed.mix(toward, step as f32 / 32.0))
        .find(|&candidate| reads(candidate))
        .unwrap_or(toward);

    AdjustedAccent {
        accent: adjusted,
        hover: adjusted.mix(toward, 0.16),
        on_accent,
        soft: adjusted.with_alpha_f32(opacity),
    }
}

/// An 8-colour categorical palette suited for groups, tags, or graph nodes.
#[must_use]
pub const fn group_palette(dark: bool) -> [Srgba; 8] {
    if dark {
        [
            Srgba::rgb(0xE8, 0xA3, 0x3D),
            Srgba::rgb(0x7A, 0xA7, 0xC7),
            Srgba::rgb(0x8F, 0xBF, 0x7A),
            Srgba::rgb(0xB4, 0x9A, 0xD8),
            Srgba::rgb(0xE0, 0x6C, 0x5B),
            Srgba::rgb(0x6F, 0xAF, 0x9A),
            Srgba::rgb(0xE6, 0xC0, 0x7B),
            Srgba::rgb(0xD4, 0x8A, 0xA8),
        ]
    } else {
        [
            Srgba::rgb(0xA3, 0x60, 0x0F),
            Srgba::rgb(0x2F, 0x66, 0x90),
            Srgba::rgb(0x3F, 0x7A, 0x2E),
            Srgba::rgb(0x6B, 0x4C, 0x9A),
            Srgba::rgb(0xB3, 0x39, 0x2A),
            Srgba::rgb(0x2A, 0x73, 0x5E),
            Srgba::rgb(0x8C, 0x62, 0x00),
            Srgba::rgb(0x9E, 0x44, 0x6B),
        ]
    }
}

impl Palette {
    /// Apply a contrast-enforced accent colour across the palette's accent and
    /// selection roles.
    #[must_use]
    pub fn with_accent(mut self, seed: Srgba, dark: bool, high_contrast: bool) -> Self {
        let opacity = if dark { 0.18 } else { 0.12 };
        let surfaces = [
            self.panel_bg,
            self.sidebar_bg,
            self.card_bg,
            self.extreme_bg,
        ];
        let adjusted = adjust_accent(seed, dark, high_contrast, &surfaces, opacity);
        self.accent = adjusted.accent;
        self.accent_hover = adjusted.hover;
        self.accent_dim = adjusted.soft;
        self.on_accent = adjusted.on_accent;
        self.selection_bg = adjusted.soft;
        self
    }

    /// Strengthen borders and secondary text for high-contrast accessibility.
    #[must_use]
    pub fn with_high_contrast(mut self) -> Self {
        self.border = self.text_weak;
        self.border_subtle = self.border;
        self.card_stroke = self.text_weak;
        self.hint_text = self.text_weak;
        self.text_weak = self.text_weak.mix(self.text, 0.45);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GRAPHITE_DARK, GRAPHITE_LIGHT};

    #[test]
    fn adjusted_accents_meet_contrast_on_extreme_seeds() {
        for dark in [false, true] {
            let base = if dark { GRAPHITE_DARK } else { GRAPHITE_LIGHT };
            let surfaces = [
                base.panel_bg,
                base.sidebar_bg,
                base.card_bg,
                base.extreme_bg,
            ];
            let opacity = if dark { 0.18 } else { 0.12 };
            for seed in [
                Srgba::rgb(0, 0, 0),
                Srgba::rgb(255, 255, 255),
                Srgba::rgb(0xFF, 0xFF, 0x00),
                Srgba::rgb(0x10, 0x10, 0x80),
            ] {
                let adj = adjust_accent(seed, dark, true, &surfaces, opacity);
                assert!(adj.accent.contrast(adj.on_accent) >= 4.5);
                assert!(adj.hover.contrast(adj.on_accent) >= 4.5);
                for surface in surfaces {
                    assert!(adj.accent.contrast(surface.mix(adj.accent, opacity)) >= 5.0);
                }
            }
        }
    }

    #[test]
    fn accent_presets_round_trip_and_respect_system_override() {
        for preset in AccentPreset::ALL {
            assert_eq!(AccentPreset::from_key(preset.key()), preset);
        }
        assert_eq!(AccentPreset::from_key("unknown"), AccentPreset::System);
        let override_color = Srgba::rgb(0xE2, 0xB3, 0x3E);
        assert_eq!(
            AccentPreset::System.seed(true, Some(override_color)),
            override_color
        );
        assert_eq!(
            AccentPreset::Blue.seed(true, Some(override_color)),
            AccentPreset::Blue.seed(true, None)
        );
    }

    #[test]
    fn palette_with_high_contrast_sharpens_secondary_text() {
        let p = GRAPHITE_DARK.with_high_contrast();
        assert!(
            p.text_weak.contrast(p.panel_bg)
                > GRAPHITE_DARK.text_weak.contrast(GRAPHITE_DARK.panel_bg)
        );
        assert_eq!(p.border, GRAPHITE_DARK.text_weak);
    }
}
