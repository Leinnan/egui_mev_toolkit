use egui::{Context, Ui};

use crate::theme::Theme;

/// Sizing tokens: corner radii, control heights, spacing and the type ramp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Corner radius of buttons, inputs, rows and segments (px).
    pub control_radius: u8,
    /// Corner radius of cards and banners (px).
    pub card_radius: u8,
    /// Corner radius of dialogs, flyouts and windows (px).
    pub overlay_radius: u8,
    /// Corner radius of a docked pane (px).
    pub pane_radius: u8,
    /// Height of prominent custom buttons and text fields (px).
    pub control_height: f32,
    /// Height of egui's built-in interactive widgets (px).
    pub interact_height: f32,
    /// Height of a list or tree row (px).
    pub row_height: f32,
    /// Height of one row in a settings group (px).
    pub settings_row_height: f32,
    /// Size of a toolbar's icon button (px).
    pub toolbar_icon_size: [f32; 2],
    /// Vertical margin of a toolbar (px).
    pub toolbar_margin: i8,
    /// Horizontal margin inside a text field (px).
    pub text_field_margin: i8,
    /// Height of a single-line navigation row (px).
    pub nav_row_height: f32,
    /// Height of a two-line navigation row (px).
    pub nav_row_height_two_line: f32,
    /// Vertical gap between stacked cards and sections (px).
    pub card_gap: f32,
    /// Inner padding of a card (px).
    pub card_padding: i8,
    /// Fixed width of the label column in form rows (px).
    pub label_width: f32,
    /// Gap between docked panes, where the body shows through (px).
    pub pane_gap: f32,
    /// Inner padding of a docked pane's body (px).
    pub pane_padding: i8,
    /// Caption text size (px).
    pub caption: f32,
    /// Body text size (px).
    pub body: f32,
    /// Subtitle text size: dialog and item titles (px).
    pub subtitle: f32,
    /// Page title text size (px).
    pub title: f32,
}

impl Metrics {
    /// Build egui metrics from shared sizing tokens.
    #[must_use]
    pub const fn from_tokens(tokens: mev_theme_core::Metrics) -> Self {
        Self {
            control_radius: tokens.control_radius,
            card_radius: tokens.card_radius,
            overlay_radius: tokens.overlay_radius,
            pane_radius: tokens.pane_radius,
            control_height: tokens.control_height,
            interact_height: tokens.interact_height,
            row_height: tokens.row_height,
            settings_row_height: tokens.settings_row_height,
            toolbar_icon_size: tokens.toolbar_icon_size,
            toolbar_margin: tokens.toolbar_margin,
            text_field_margin: tokens.text_field_margin,
            nav_row_height: tokens.nav_row_height,
            nav_row_height_two_line: tokens.nav_row_height_two_line,
            card_gap: tokens.card_gap,
            card_padding: tokens.card_padding,
            label_width: tokens.label_width,
            pane_gap: tokens.pane_gap,
            pane_padding: tokens.pane_padding,
            caption: tokens.caption,
            body: tokens.body,
            subtitle: tokens.subtitle,
            title: tokens.title,
        }
    }

    /// Compact macOS-style sizing.
    pub const GRAPHITE: Self = Self::from_tokens(mev_theme_core::Metrics::GRAPHITE);

    /// Roomier desktop sizing, with taller controls and rounder cards.
    pub const COMFORTABLE: Self = Self::from_tokens(mev_theme_core::Metrics::COMFORTABLE);

    /// Dense sizing for developer tools.
    pub const DENSE: Self = Self::from_tokens(mev_theme_core::Metrics::DENSE);

    /// WinUI 3 design tokens.
    pub const FLUENT: Self = Self::from_tokens(mev_theme_core::Metrics::FLUENT);

    /// The installed metrics of the context `ui` belongs to.
    #[must_use]
    pub fn of(ui: &Ui) -> Self {
        Theme::of(ui.ctx()).metrics
    }

    /// The installed metrics of `ctx`.
    #[must_use]
    pub fn of_ctx(ctx: &Context) -> Self {
        Theme::of(ctx).metrics
    }
}
