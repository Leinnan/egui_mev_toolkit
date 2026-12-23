//! Reusable layout and chrome composites built on top of [`crate::styles`].

use iced_core::{
    Alignment, Background, Border, Color, Length, Padding, Theme, mouse::Interaction,
    text::Wrapping,
};
use iced_widget::{
    Space, button, column, container, mouse_area, opaque, row, rule, scrollable, text,
};
use mev_commands_core::{Chord, Platform};
use mev_iced::theme::{alpha, palette_of};

type Element<'a, M> = iced_core::Element<'a, M, Theme, iced_widget::Renderer>;

use crate::styles::{
    RADIUS_MEDIUM, RADIUS_PILL, RADIUS_SMALL, Tone, border_rule, bottom_fade_style, ghost_button,
    popover, quiet_scroll, secondary_button, segment_button,
};

/// A 1 px horizontal divider styled with the palette border color.
#[must_use]
pub fn divider<'a, M: 'a>() -> Element<'a, M> {
    rule::horizontal(1).style(border_rule).into()
}

/// A 1 px vertical divider styled with the palette border color.
#[must_use]
pub fn vdivider<'a, M: 'a>() -> Element<'a, M> {
    rule::vertical(1).style(border_rule).into()
}

/// Thin quiet vertical scrollable container.
pub fn scroll<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> scrollable::Scrollable<'a, M> {
    scrollable(content)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new()
                .width(6)
                .scroller_width(6)
                .margin(2),
        ))
        .style(quiet_scroll)
}

/// A short gradient fade from transparent to the panel surface colour.
#[must_use]
pub fn bottom_fade<'a, M: 'a>(height: f32) -> Element<'a, M> {
    container(Space::new().width(Length::Fill).height(height))
        .width(Length::Fill)
        .style(bottom_fade_style)
        .into()
}

/// A small circular indicator dot in a semantic color.
pub fn dot<'a, M: 'a>(
    pick: impl Fn(&mev_iced::theme::SemanticColors) -> Color + 'a,
    size: f32,
) -> Element<'a, M> {
    container(Space::new().width(size).height(size))
        .style(move |t: &Theme| container::Style {
            background: Some(Background::Color(pick(&palette_of(t)))),
            border: Border {
                radius: (size / 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// A rounded pill container (tags, counts, badges).
pub fn pill<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    small: bool,
    bg: Tone,
) -> container::Container<'a, M> {
    container(content)
        .padding(if small { [2.0, 8.0] } else { [1.0, 6.0] })
        .style(move |t: &Theme| container::Style {
            background: Some(Background::Color(bg(&palette_of(t)))),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
}

/// A chip tinted with a semantic color (soft fill, matching border & text).
pub fn tinted_chip<'a, M: 'a>(
    icon: Option<Element<'a, M>>,
    label: String,
    size: f32,
    tone: Tone,
) -> container::Container<'a, M> {
    let mut r = row![].spacing(4.0).align_y(Alignment::Center);
    if let Some(icon) = icon {
        r = r.push(icon);
    }
    r = r.push(
        text(label)
            .size(size)
            .wrapping(Wrapping::None)
            .style(move |t: &Theme| text::Style {
                color: Some(tone(&palette_of(t))),
            }),
    );
    container(r).padding([1.0, 6.0]).style(move |t: &Theme| {
        let c = palette_of(t);
        let color = tone(&c);
        container::Style {
            background: Some(Background::Color(alpha(
                color,
                if c.dark { 0.16 } else { 0.11 },
            ))),
            border: Border {
                radius: RADIUS_SMALL.into(),
                width: 1.0,
                color: alpha(color, 0.28),
            },
            ..container::Style::default()
        }
    })
}

/// A keyboard shortcut chip formatted for `platform` (`"Mod+Shift+F"` -> `"⇧⌘F"` on macOS).
#[must_use]
pub fn kbd<'a, M: 'a>(shortcut: &str, platform: Platform) -> Element<'a, M> {
    let label =
        Chord::parse(shortcut).map_or_else(|| shortcut.to_owned(), |chord| chord.display(platform));
    container(text(label).size(11.0).style(|t: &Theme| text::Style {
        color: Some(palette_of(t).muted),
    }))
    .padding([1, 5])
    .style(|t: &Theme| {
        let c = palette_of(t);
        container::Style {
            background: Some(Background::Color(c.raised)),
            border: Border {
                radius: RADIUS_SMALL.into(),
                width: 1.0,
                color: c.border,
            },
            ..container::Style::default()
        }
    })
    .into()
}

/// A small uppercase section label.
#[must_use]
pub fn section_label<'a, M: 'a>(label: &str) -> Element<'a, M> {
    text(label.to_uppercase())
        .size(11.0)
        .style(|t: &Theme| text::Style {
            color: Some(palette_of(t).muted),
        })
        .into()
}

/// A collapsible section header with optional count and trailing actions.
pub fn section_header<'a, M: Clone + 'a>(
    chevron: Element<'a, M>,
    label: &str,
    count: Option<u32>,
    toggle: M,
    actions: Vec<Element<'a, M>>,
) -> Element<'a, M> {
    let mut title = row![chevron, section_label(label)]
        .spacing(4.0)
        .align_y(Alignment::Center);
    if let Some(n) = count {
        title = title.push(
            text(n.to_string())
                .size(11.0)
                .style(|t: &Theme| text::Style {
                    color: Some(palette_of(t).faint),
                }),
        );
    }
    let mut r = row![
        button(title)
            .padding(Padding {
                top: 4.0,
                bottom: 4.0,
                left: 4.0,
                right: 8.0,
            })
            .style(ghost_button)
            .on_press(toggle),
        Space::new().width(Length::Fill),
    ]
    .spacing(2.0)
    .align_y(Alignment::Center);
    for action in actions {
        r = r.push(action);
    }
    container(r)
        .padding(Padding {
            top: 8.0,
            bottom: 2.0,
            left: 4.0,
            right: 0.0,
        })
        .into()
}

/// Where a [`modal`] sits in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// Anchored near the top (e.g. a quick switcher or command palette).
    Top(f32),
    /// Centered vertically and horizontally.
    Center,
}

/// Render `content` over a dimmed backdrop; clicking the backdrop emits `close`.
pub fn modal<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    close: M,
    placement: Placement,
) -> Element<'a, M> {
    let layer = container(opaque(content))
        .center_x(Length::Fill)
        .height(Length::Fill);
    let layer = match placement {
        Placement::Top(top) => layer.padding(Padding {
            top,
            ..Padding::ZERO
        }),
        Placement::Center => layer.center_y(Length::Fill).padding(24.0),
    };
    opaque(
        mouse_area(layer.style(|_| container::Style {
            background: Some(Background::Color(Color {
                a: 0.4,
                ..Color::BLACK
            })),
            ..container::Style::default()
        }))
        .on_press(close),
    )
}

/// Standard dialog card with `24 px` padding and popover elevation.
pub fn dialog<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: f32,
) -> container::Container<'a, M> {
    container(content).padding(24.0).width(width).style(popover)
}

/// Dialog title row with optional leading icon and trailing close element.
pub fn dialog_header<'a, M: 'a>(
    icon: Option<Element<'a, M>>,
    title: impl text::IntoFragment<'a>,
    close: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut r = row![].spacing(8.0).align_y(Alignment::Center);
    if let Some(icon) = icon {
        r = r.push(icon);
    }
    r = r.push(text(title).size(18.0).width(Length::Fill));
    if let Some(close) = close {
        r = r.push(close);
    }
    r.into()
}

/// Right-aligned action row for dialog footers.
#[must_use]
pub fn dialog_actions<'a, M: 'a>(buttons: Vec<Element<'a, M>>) -> Element<'a, M> {
    let mut r = row![Space::new().width(Length::Fill)]
        .spacing(8.0)
        .align_y(Alignment::Center);
    for button in buttons {
        r = r.push(button);
    }
    container(r)
        .padding(Padding {
            top: 4.0,
            ..Padding::ZERO
        })
        .into()
}

/// A compact horizontal segmented control.
pub fn segmented<'a, T: Copy + PartialEq + 'a, M: Clone + 'a>(
    options: &[(T, &'a str)],
    current: T,
    on_select: impl Fn(T) -> M,
) -> Element<'a, M> {
    let mut r = row![].spacing(2.0);
    for &(value, label) in options {
        let active = value == current;
        r = r.push(
            button(text(label).size(12.0))
                .padding([4.0, 8.0])
                .style(segment_button(active))
                .on_press(on_select(value)),
        );
    }
    container(r)
        .padding(2.0)
        .style(|t: &Theme| {
            let c = palette_of(t);
            container::Style {
                background: Some(Background::Color(c.surface)),
                border: Border {
                    radius: RADIUS_MEDIUM.into(),
                    width: 1.0,
                    color: c.border,
                },
                ..container::Style::default()
            }
        })
        .into()
}

/// A full-width segmented control whose segments share space equally.
pub fn segmented_fill<'a, T: Copy + PartialEq + 'a, M: Clone + 'a>(
    options: &[(T, &'a str)],
    current: T,
    on_select: impl Fn(T) -> M,
) -> Element<'a, M> {
    let mut r = row![].spacing(2.0).width(Length::Fill);
    for &(value, label) in options {
        let active = value == current;
        r = r.push(
            button(
                container(text(label).size(12.0).wrapping(Wrapping::None))
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .clip(true),
            )
            .width(Length::FillPortion(1))
            .padding([4.0, 2.0])
            .style(segment_button(active))
            .on_press(on_select(value)),
        );
    }
    container(r)
        .padding(2.0)
        .width(Length::Fill)
        .style(|t: &Theme| {
            let c = palette_of(t);
            container::Style {
                background: Some(Background::Color(c.sunken)),
                border: Border {
                    radius: RADIUS_MEDIUM.into(),
                    width: 1.0,
                    color: c.border,
                },
                ..container::Style::default()
            }
        })
        .into()
}

/// Transient bottom-centered notification pill with optional action and dismiss button.
pub fn toast<'a, M: Clone + 'a>(
    leading: Option<Element<'a, M>>,
    message: &str,
    action: Option<(&'a str, M)>,
    dismiss: M,
    bottom_offset: f32,
) -> Element<'a, M> {
    let mut content = row![].spacing(8.0).align_y(Alignment::Center);
    if let Some(leading) = leading {
        content = content.push(leading);
    }
    content = content.push(text(message.to_owned()).size(13.0));
    if let Some((label, msg)) = action {
        content = content.push(
            button(text(label).size(12.0))
                .padding([4.0, 8.0])
                .style(secondary_button)
                .on_press(msg),
        );
    }
    content = content.push(
        button(text("×").size(13.0))
            .padding([2.0, 6.0])
            .style(ghost_button)
            .on_press(dismiss),
    );
    let pill = container(content).padding([8.0, 12.0]).style(popover);
    container(pill)
        .center_x(Length::Fill)
        .align_bottom(Length::Fill)
        .padding(Padding {
            bottom: bottom_offset,
            ..Padding::ZERO
        })
        .into()
}

/// Centered empty-state layout with optional icon and action row.
pub fn empty_state<'a, M: 'a>(
    icon: Option<Element<'a, M>>,
    title: &str,
    detail: &str,
    actions: Option<Element<'a, M>>,
) -> Element<'a, M> {
    let mut col = column![]
        .spacing(8.0)
        .align_x(Alignment::Center)
        .max_width(420);
    if let Some(icon) = icon {
        col = col.push(icon);
    }
    col = col.push(text(title.to_owned()).size(18.0)).push(
        text(detail.to_owned())
            .size(13.0)
            .align_x(Alignment::Center)
            .style(|t: &Theme| text::Style {
                color: Some(palette_of(t).muted),
            }),
    );
    if let Some(actions) = actions {
        col = col.push(Space::new().height(8.0)).push(actions);
    }
    container(col).center(Length::Fill).into()
}

/// A 1 px vertical divider with a wider invisible hit target for drag-resizing panes.
#[must_use]
pub fn resize_handle<'a, M: Clone + 'a>(on_press: M) -> Element<'a, M> {
    mouse_area(row![Space::new().width(2), vdivider(), Space::new().width(2)].height(Length::Fill))
        .on_press(on_press)
        .interaction(Interaction::ResizingHorizontally)
        .into()
}

/// Clamp a dragged pane width into `[min, max]`, guarding against non-finite values.
#[must_use]
pub fn clamp_pane_width(width: f32, min: f32, max: f32) -> f32 {
    if !width.is_finite() {
        return min;
    }
    width.clamp(min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_pane_width_handles_bounds_and_nan() {
        assert_eq!(clamp_pane_width(100.0, 200.0, 420.0), 200.0);
        assert_eq!(clamp_pane_width(300.0, 200.0, 420.0), 300.0);
        assert_eq!(clamp_pane_width(900.0, 200.0, 420.0), 420.0);
        assert_eq!(clamp_pane_width(f32::NAN, 200.0, 420.0), 200.0);
    }

    #[test]
    fn kbd_formats_chord_for_platform() {
        let _mac: Element<'_, ()> = kbd("Mod+Shift+F", Platform::Mac);
        let _other: Element<'_, ()> = kbd("Mod+Shift+F", Platform::Other);
    }
}
