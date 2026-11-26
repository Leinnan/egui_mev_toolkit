use crate::Srgba;

/// Colours named by role (text, card, accent, …) rather than by value, so the
/// same widget code renders every look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Primary text.
    pub text: Srgba,
    /// Secondary text (captions, subtitles, card titles).
    pub text_weak: Srgba,
    /// Form labels next to controls.
    pub text_label: Srgba,
    /// Placeholder / hint text and decorative icons.
    pub hint_text: Srgba,
    /// The canvas behind docked panes: the gaps between them.
    pub body_bg: Srgba,
    /// Central content background.
    pub panel_bg: Srgba,
    /// Sidebar / navigation pane background.
    pub sidebar_bg: Srgba,
    /// Toolbar background.
    pub toolbar_bg: Srgba,
    /// The active tab of a pane's tab strip.
    pub pane_tab_active: Srgba,
    /// Floating windows, menus and dialogs.
    pub window_bg: Srgba,
    /// Cards and button faces.
    pub card_bg: Srgba,
    /// Neutral hover fill for cards, segments and buttons.
    pub card_bg_hover: Srgba,
    /// Selected card or row fill.
    pub card_bg_selected: Srgba,
    /// Card border.
    pub card_stroke: Srgba,
    /// Grouped areas and code wells.
    pub section_bg: Srgba,
    /// Text-field wells and other recessed surfaces.
    pub extreme_bg: Srgba,
    /// Slider rails, switch tracks and checkbox wells.
    pub control_track: Srgba,
    /// Standard 1px control border.
    pub border: Srgba,
    /// Hairline dividers and pill fills.
    pub border_subtle: Srgba,
    /// Accent colour for fills, links and focus.
    pub accent: Srgba,
    /// Accent fill while hovered.
    pub accent_hover: Srgba,
    /// Dim accent, behind a selected segmented option.
    pub accent_dim: Srgba,
    /// Second accent, for links and non-brand selection.
    pub accent_secondary: Srgba,
    /// Text and glyphs drawn on top of an accent fill.
    pub on_accent: Srgba,
    /// Selected rows, segments and text selection.
    pub selection_bg: Srgba,
    /// Hover fill for borderless (subtle) items such as navigation rows.
    pub subtle_hover: Srgba,
    /// Selected fill for borderless (subtle) items such as navigation rows.
    pub subtle_selected: Srgba,
    /// Positive status (connected, saved).
    pub success: Srgba,
    /// Warning status.
    pub caution: Srgba,
    /// Errors and destructive actions.
    pub critical: Srgba,
    /// Neutral status dot.
    pub neutral: Srgba,
    /// Small section headers.
    pub section_label: Srgba,
    /// Large ghost glyphs in empty-state placeholders.
    pub ghost: Srgba,
    /// Backdrop behind modal dialogs.
    pub smoke: Srgba,
    /// Informational banner background.
    pub info_bg: Srgba,
    /// Success banner background.
    pub success_bg: Srgba,
    /// Warning banner background.
    pub caution_bg: Srgba,
    /// Error banner background.
    pub critical_bg: Srgba,
}
