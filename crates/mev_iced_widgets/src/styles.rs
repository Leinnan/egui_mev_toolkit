//! Button, container, input, rule, and scrollbar styles driven by
//! [`mev_iced::theme::palette_of`].

use iced_core::{
    Background, Border, Color, Shadow, Theme, Vector,
    gradient::{Gradient, Linear},
};
use iced_widget::{button, container, rule, scrollable, text_input};
use mev_iced::theme::{SemanticColors, alpha, palette_of};

/// Shared corner radii matching desktop design tokens.
pub const RADIUS_SMALL: f32 = 4.0;
pub const RADIUS_MEDIUM: f32 = 6.0;
pub const RADIUS_LARGE: f32 = 10.0;
pub const RADIUS_PILL: f32 = 999.0;

/// Selector picking one semantic color from [`SemanticColors`].
pub type Tone = fn(&SemanticColors) -> Color;

/// Soft drop shadow for floating menus, popovers, and tooltips.
#[must_use]
pub const fn popover_shadow() -> Shadow {
    Shadow {
        color: Color {
            a: 0.25,
            ..Color::BLACK
        },
        offset: Vector::new(0.0, 4.0),
        blur_radius: 12.0,
    }
}

/// Primary accent button style.
#[must_use]
pub fn primary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = palette_of(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => c.accent_hover,
        button::Status::Disabled => alpha(c.accent, 0.4),
        button::Status::Active => c.accent,
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: c.on_accent,
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Outlined raised button style for secondary actions.
#[must_use]
pub fn secondary_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = palette_of(theme);
    let (bg, border) = match status {
        button::Status::Hovered | button::Status::Pressed => (c.surface, c.border_strong),
        _ => (c.raised, c.border),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: if status == button::Status::Disabled {
            c.faint
        } else {
            c.text
        },
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            width: 1.0,
            color: border,
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Destructive button style.
#[must_use]
pub fn danger_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = palette_of(theme);
    let bg = if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        alpha(c.danger, 0.85)
    } else {
        c.danger
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: if c.dark { c.bg } else { c.raised },
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Transparent button until hovered or pressed (toolbar and row actions).
#[must_use]
pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = palette_of(theme);
    let background = match status {
        button::Status::Hovered => Some(Background::Color(alpha(c.text, 0.07))),
        button::Status::Pressed => Some(Background::Color(alpha(c.text, 0.12))),
        _ => None,
    };
    button::Style {
        background,
        text_color: if status == button::Status::Disabled {
            c.faint
        } else {
            c.text
        },
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            ..Border::default()
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Full-width outlined "add" button style.
#[must_use]
pub fn outline_add_button(theme: &Theme, status: button::Status) -> button::Style {
    let c = palette_of(theme);
    let hovered = status == button::Status::Hovered;
    button::Style {
        background: Some(Background::Color(if hovered {
            alpha(c.text, 0.05)
        } else {
            Color::TRANSPARENT
        })),
        text_color: c.muted,
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            width: 1.0,
            color: alpha(c.border_strong, if hovered { 1.0 } else { 0.7 }),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

/// Selectable list row style (selected rows receive the soft accent fill).
pub fn row_button(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let c = palette_of(theme);
        let background = if selected {
            Some(Background::Color(c.accent_soft))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(alpha(c.text, 0.06))),
                button::Status::Pressed => Some(Background::Color(alpha(c.text, 0.1))),
                _ => None,
            }
        };
        button::Style {
            background,
            text_color: c.text,
            border: Border {
                radius: RADIUS_MEDIUM.into(),
                ..Border::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Navigation/scope row style with a soft accent outline when active.
pub fn scope_row_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let c = palette_of(theme);
        let background = if active {
            Some(Background::Color(c.accent_soft))
        } else {
            match status {
                button::Status::Hovered => Some(Background::Color(alpha(c.text, 0.06))),
                button::Status::Pressed => Some(Background::Color(alpha(c.text, 0.1))),
                _ => None,
            }
        };
        button::Style {
            background,
            text_color: c.text,
            border: Border {
                radius: RADIUS_MEDIUM.into(),
                width: if active { 1.0 } else { 0.0 },
                color: alpha(c.accent, 0.28),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Segmented-control item style.
pub fn segment_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let c = palette_of(theme);
        button::Style {
            background: if active {
                Some(Background::Color(c.raised))
            } else if status == button::Status::Hovered {
                Some(Background::Color(alpha(c.text, 0.05)))
            } else {
                None
            },
            text_color: if active { c.text } else { c.muted },
            border: Border {
                radius: RADIUS_SMALL.into(),
                width: if active { 1.0 } else { 0.0 },
                color: c.border,
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Secondary panel background (sidebar, inspector, status bar).
#[must_use]
pub fn surface(theme: &Theme) -> container::Style {
    let c = palette_of(theme);
    container::Style {
        background: Some(Background::Color(c.surface)),
        text_color: Some(c.text),
        ..container::Style::default()
    }
}

/// Intermediate column background (e.g. a notes or items list column).
#[must_use]
pub fn list_surface(theme: &Theme) -> container::Style {
    let c = palette_of(theme);
    container::Style {
        background: Some(Background::Color(c.list)),
        text_color: Some(c.text),
        ..container::Style::default()
    }
}

/// Main page/canvas background.
#[must_use]
pub fn page(theme: &Theme) -> container::Style {
    let c = palette_of(theme);
    container::Style {
        background: Some(Background::Color(c.bg)),
        text_color: Some(c.text),
        ..container::Style::default()
    }
}

/// Raised card with a hairline border.
#[must_use]
pub fn card(theme: &Theme) -> container::Style {
    let c = palette_of(theme);
    container::Style {
        background: Some(Background::Color(c.raised)),
        text_color: Some(c.text),
        border: Border {
            radius: RADIUS_LARGE.into(),
            width: 1.0,
            color: c.border,
        },
        ..container::Style::default()
    }
}

/// Card with popover elevation shadow.
#[must_use]
pub fn popover(theme: &Theme) -> container::Style {
    container::Style {
        shadow: popover_shadow(),
        ..card(theme)
    }
}

/// Floating overlay/HUD panel with a stronger border and deeper shadow.
#[must_use]
pub fn floating_panel(theme: &Theme) -> container::Style {
    let c = palette_of(theme);
    container::Style {
        background: Some(Background::Color(c.raised)),
        text_color: Some(c.text),
        border: Border {
            radius: RADIUS_LARGE.into(),
            width: 1.0,
            color: c.border_strong,
        },
        shadow: Shadow {
            color: Color {
                a: if c.dark { 0.48 } else { 0.16 },
                ..Color::BLACK
            },
            offset: Vector::new(0.0, 8.0),
            blur_radius: 22.0,
        },
        ..container::Style::default()
    }
}

/// Vertical linear fade from transparent to the panel surface color.
#[must_use]
pub fn bottom_fade_style(theme: &Theme) -> container::Style {
    let s = palette_of(theme).surface;
    container::Style {
        background: Some(Background::Gradient(Gradient::Linear(
            Linear::new(std::f32::consts::FRAC_PI_2)
                .add_stop(0.0, Color { a: 0.0, ..s })
                .add_stop(1.0, s),
        ))),
        ..container::Style::default()
    }
}

/// Tinted status banner container style.
pub fn banner(pick: Tone) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let c = palette_of(theme);
        let tone = pick(&c);
        container::Style {
            background: Some(Background::Color(alpha(
                tone,
                if c.dark { 0.14 } else { 0.10 },
            ))),
            text_color: Some(c.text),
            border: Border {
                radius: RADIUS_MEDIUM.into(),
                width: 1.0,
                color: alpha(tone, 0.35),
            },
            ..container::Style::default()
        }
    }
}

/// Thin hairline rule style in the palette's border colour.
#[must_use]
pub fn border_rule(theme: &Theme) -> rule::Style {
    rule::Style {
        color: palette_of(theme).border,
        ..rule::default(theme)
    }
}

/// Quiet scrollbars that appear only while hovered or dragged.
#[must_use]
pub fn quiet_scroll(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let c = palette_of(theme);
    let mut style = scrollable::default(theme, status);
    let hovered = matches!(
        status,
        scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
    );
    style.container.background = None;
    style.container.border = Border::default();
    for rail in [&mut style.vertical_rail, &mut style.horizontal_rail] {
        rail.background = None;
        rail.border = Border::default();
        rail.scroller.background =
            Background::Color(alpha(c.muted, if hovered { 0.42 } else { 0.0 }));
        rail.scroller.border = Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        };
    }
    style
}

/// Bordered text-input style driven by the active palette.
#[must_use]
pub fn input(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let c = palette_of(theme);
    let border = match status {
        text_input::Status::Focused { .. } => c.accent,
        text_input::Status::Hovered => c.border_strong,
        _ => c.border,
    };
    text_input::Style {
        background: Background::Color(c.raised),
        border: Border {
            radius: RADIUS_MEDIUM.into(),
            width: 1.0,
            color: border,
        },
        icon: c.muted,
        placeholder: c.faint,
        value: c.text,
        selection: alpha(c.accent, 0.3),
    }
}

/// Transparent borderless text-input style for composing framed fields.
#[must_use]
pub fn bare_input(theme: &Theme, _status: text_input::Status) -> text_input::Style {
    let c = palette_of(theme);
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: c.muted,
        placeholder: c.faint,
        value: c.text,
        selection: alpha(c.accent, 0.3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mev_iced::theme::{GRAPHITE_DARK, GRAPHITE_LIGHT, theme};

    #[test]
    fn styles_render_for_dark_and_light_themes() {
        for (name, palette, dark) in [
            ("Dark", &GRAPHITE_DARK, true),
            ("Light", &GRAPHITE_LIGHT, false),
        ] {
            let t = theme(name, palette, dark);
            assert!(
                primary_button(&t, button::Status::Active)
                    .background
                    .is_some()
            );
            assert!(
                secondary_button(&t, button::Status::Hovered)
                    .background
                    .is_some()
            );
            assert!(
                danger_button(&t, button::Status::Pressed)
                    .background
                    .is_some()
            );
            assert!(
                ghost_button(&t, button::Status::Active)
                    .background
                    .is_none()
            );
            assert!(
                ghost_button(&t, button::Status::Hovered)
                    .background
                    .is_some()
            );
            assert!(
                row_button(true)(&t, button::Status::Active)
                    .background
                    .is_some()
            );
            assert!(
                scope_row_button(true)(&t, button::Status::Active)
                    .border
                    .width
                    > 0.0
            );
            assert!(
                segment_button(true)(&t, button::Status::Active)
                    .background
                    .is_some()
            );
            assert!(outline_add_button(&t, button::Status::Hovered).border.width > 0.0);
            assert!(surface(&t).background.is_some());
            assert!(list_surface(&t).background.is_some());
            assert!(page(&t).background.is_some());
            assert!(popover(&t).shadow.blur_radius > 0.0);
            assert!(floating_panel(&t).shadow.blur_radius > 0.0);
            assert!(bottom_fade_style(&t).background.is_some());
            assert!(banner(|c| c.warning)(&t).border.width > 0.0);
            assert_eq!(border_rule(&t).color, palette_of(&t).border);
            assert!(
                input(&t, text_input::Status::Focused { is_hovered: false })
                    .border
                    .color
                    == palette_of(&t).accent
            );
            assert_eq!(bare_input(&t, text_input::Status::Active).border.width, 0.0);
        }
    }
}
