//! Convert semantic tokens to Iced colors and widget styles.

use std::borrow::Cow;

use iced_core::{
    Color, Font, Theme,
    font::{Style as FontStyle, Weight},
    theme::{
        Palette as IcedPalette,
        palette::{Background, Extended, Pair, Primary, Secondary},
    },
};

pub use mev_theme_core::{
    AccentPreset, AdjustedAccent, Appearance, GRAPHITE_DARK, GRAPHITE_LIGHT, Metrics, Palette,
    Srgba, SystemColors, adjust_accent, group_palette,
};

/// Convert a straight-alpha token to Iced's channels.
#[must_use]
pub const fn color(token: Srgba) -> Color {
    let [r, g, b, a] = token.0;
    Color::from_rgba(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    )
}

/// Return `color` with its alpha channel replaced (for translucent tints).
#[must_use]
pub const fn alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Linearly interpolate the RGB channels of two Iced colors.
#[must_use]
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

/// Semantic colours read back out of an Iced [`Theme`]'s extended palette so
/// widget style closures never hardcode colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SemanticColors {
    pub dark: bool,
    pub bg: Color,
    pub surface: Color,
    pub list: Color,
    pub raised: Color,
    pub sunken: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub accent_soft: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

/// Read the semantic colours written by [`theme`] back out of `theme`.
#[must_use]
pub fn palette_of(theme: &Theme) -> SemanticColors {
    let e = theme.extended_palette();
    let b = &e.background;
    SemanticColors {
        dark: e.is_dark,
        bg: b.base.color,
        sunken: b.weakest.color,
        surface: b.weaker.color,
        list: mix(b.base.color, b.weaker.color, 0.5),
        raised: b.weak.color,
        border: b.neutral.color,
        border_strong: b.strong.color,
        faint: b.stronger.color,
        muted: b.strongest.color,
        text: b.base.text,
        accent: e.primary.base.color,
        on_accent: e.primary.base.text,
        accent_soft: e.primary.weak.color,
        accent_hover: e.primary.strong.color,
        success: e.success.base.color,
        warning: e.warning.base.color,
        danger: e.danger.base.color,
    }
}

/// A named UI and monospace font family bundle supplied by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontSet {
    pub ui: Font,
    pub medium: Font,
    pub semibold: Font,
    pub bold: Font,
    pub italic: Font,
    pub bold_italic: Font,
    pub mono: Font,
    pub mono_bold: Font,
}

impl FontSet {
    /// Build a weight/style descriptor for an app-bundled UI family and mono family.
    #[must_use]
    pub const fn new(ui_family: &'static str, mono_family: &'static str) -> Self {
        let ui = Font::with_name(ui_family);
        let mono = Font::with_name(mono_family);
        Self {
            ui,
            medium: Font {
                weight: Weight::Medium,
                ..ui
            },
            semibold: Font {
                weight: Weight::Semibold,
                ..ui
            },
            bold: Font {
                weight: Weight::Bold,
                ..ui
            },
            italic: Font {
                style: FontStyle::Italic,
                ..ui
            },
            bold_italic: Font {
                weight: Weight::Bold,
                style: FontStyle::Italic,
                ..ui
            },
            mono,
            mono_bold: Font {
                weight: Weight::Bold,
                ..mono
            },
        }
    }

    /// Return the UI font matching `bold` and `italic`.
    #[must_use]
    pub const fn styled(&self, bold: bool, italic: bool) -> Font {
        match (bold, italic) {
            (true, true) => self.bold_italic,
            (true, false) => self.bold,
            (false, true) => self.italic,
            (false, false) => self.ui,
        }
    }
}

/// Apply the semantic roles to both standard and extended Iced widget colors.
#[must_use]
pub fn theme(name: impl Into<Cow<'static, str>>, p: &Palette, dark: bool) -> Theme {
    let base = IcedPalette {
        background: color(p.panel_bg),
        text: color(p.text),
        primary: color(p.accent),
        success: color(p.success),
        warning: color(p.caution),
        danger: color(p.critical),
    };
    let pair = |background, foreground| Pair {
        color: color(background),
        text: color(foreground),
    };
    Theme::custom_with_fn(name, base, |palette| {
        let mut e = Extended::generate(palette);
        e.is_dark = dark;
        e.background = Background {
            base: pair(p.panel_bg, p.text),
            weakest: pair(p.sidebar_bg, p.text),
            weaker: pair(p.section_bg, p.text),
            weak: pair(p.card_bg, p.text),
            neutral: pair(p.border, p.text),
            strong: pair(p.card_bg_hover, p.text),
            stronger: pair(p.hint_text, p.text),
            strongest: pair(p.text_weak, p.text),
        };
        e.primary = Primary {
            base: pair(p.accent, p.on_accent),
            weak: pair(p.accent_dim, p.text),
            strong: pair(p.accent_hover, p.on_accent),
        };
        e.secondary = Secondary {
            base: pair(p.card_bg, p.text),
            weak: pair(p.section_bg, p.text),
            strong: pair(p.card_bg_hover, p.text),
        };
        e
    })
}

/// Apply a base palette with a contrast-enforced accent colour and optional
/// high-contrast border/text strengthening.
#[must_use]
pub fn theme_with_accent(
    name: impl Into<Cow<'static, str>>,
    base: &Palette,
    dark: bool,
    seed_accent: Srgba,
    high_contrast: bool,
) -> Theme {
    let palette = if high_contrast {
        base.with_high_contrast()
    } else {
        *base
    }
    .with_accent(seed_accent, dark, high_contrast);
    theme(name, &palette, dark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_of_reads_back_semantic_roles_and_accent_hover() {
        let built = theme("Graphite Dark", &GRAPHITE_DARK, true);
        let c = palette_of(&built);
        assert!(c.dark);
        assert_eq!(c.bg, color(GRAPHITE_DARK.panel_bg));
        assert_eq!(c.sunken, color(GRAPHITE_DARK.sidebar_bg));
        assert_eq!(c.surface, color(GRAPHITE_DARK.section_bg));
        assert_eq!(c.raised, color(GRAPHITE_DARK.card_bg));
        assert_eq!(c.border, color(GRAPHITE_DARK.border));
        assert_eq!(c.text, color(GRAPHITE_DARK.text));
        assert_eq!(c.accent, color(GRAPHITE_DARK.accent));
        assert_eq!(c.accent_hover, color(GRAPHITE_DARK.accent_hover));
        assert_eq!(c.on_accent, color(GRAPHITE_DARK.on_accent));
        assert_eq!(c.accent_soft, color(GRAPHITE_DARK.accent_dim));
    }

    #[test]
    fn theme_with_accent_adjusts_primary_hover_to_differ_from_base() {
        let built = theme_with_accent(
            "Custom",
            &GRAPHITE_DARK,
            true,
            Srgba::rgb(0x4C, 0x8D, 0xFF),
            true,
        );
        let c = palette_of(&built);
        assert_ne!(c.accent, c.accent_hover);
    }

    #[test]
    fn font_set_maps_weights_and_styles() {
        let fonts = FontSet::new("Inter", "JetBrains Mono");
        assert_eq!(fonts.styled(true, false), fonts.bold);
        assert_eq!(fonts.styled(false, true), fonts.italic);
        assert_eq!(fonts.styled(true, true), fonts.bold_italic);
        assert_eq!(fonts.styled(false, false), fonts.ui);
    }
}
