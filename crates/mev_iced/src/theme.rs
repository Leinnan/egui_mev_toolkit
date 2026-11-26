//! Convert semantic tokens to Iced colors and widget styles.

use std::borrow::Cow;

use iced_core::{
    Color, Theme,
    theme::{
        Palette as IcedPalette,
        palette::{Background, Extended, Pair, Primary, Secondary},
    },
};

pub use mev_theme_core::{Appearance, GRAPHITE_DARK, GRAPHITE_LIGHT, Metrics, Palette, Srgba};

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
    let pair = |background, foreground| Pair::new(color(background), color(foreground));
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
            strong: pair(p.accent, p.on_accent),
        };
        e.secondary = Secondary {
            base: pair(p.card_bg, p.text),
            weak: pair(p.section_bg, p.text),
            strong: pair(p.card_bg_hover, p.text),
        };
        e
    })
}
