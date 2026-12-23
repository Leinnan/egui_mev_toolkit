//! Shortcut matching and command models shared by desktop frontends.

use std::borrow::Cow;

use fuzzy_matcher::{FuzzyMatcher as _, skim::SkimMatcherV2};

/// The platform determines which physical key acts as the primary modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Other,
}

impl Platform {
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else {
            Self::Other
        }
    }
}

/// The logical modifiers a command requires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    pub primary: bool,
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

/// The physical modifier keys held during a key press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysicalModifiers {
    pub logo: bool,
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Modifiers {
    /// Resolve the primary modifier for the shell receiving the key press.
    #[must_use]
    pub const fn physical(self, platform: Platform) -> PhysicalModifiers {
        let mac = matches!(platform, Platform::Mac);
        PhysicalModifiers {
            logo: mac && self.primary,
            control: self.control || (!mac && self.primary),
            alt: self.alt,
            shift: self.shift,
        }
    }
}

/// A named logical key and the modifiers required to invoke its command.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Chord<K> {
    pub key: K,
    pub modifiers: Modifiers,
}

impl<'a> Chord<&'a str> {
    /// Parse command labels using Mod or Cmd for the primary modifier and Ctrl
    /// for physical Control. Persisted app formats can use their own codecs.
    #[must_use]
    pub fn parse(label: &'a str) -> Option<Self> {
        let (prefix, key) = if label == "+" {
            ("", "+")
        } else if let Some(prefix) = label.strip_suffix("++") {
            (prefix, "+")
        } else {
            match label.rsplit_once('+') {
                Some(("", _)) => return None,
                Some(parts) => parts,
                None => ("", label),
            }
        };
        let key = key.trim();
        if key.is_empty() {
            return None;
        }
        let mut modifiers = Modifiers::default();
        for part in prefix.split('+').filter(|_| !prefix.is_empty()) {
            match part.trim().to_ascii_lowercase().as_str() {
                "mod" | "cmd" | "command" => modifiers.primary = true,
                "ctrl" | "control" => modifiers.control = true,
                "alt" | "option" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                _ => return None,
            }
        }
        Some(Self { key, modifiers })
    }
}

/// Keys typically reached through Shift, so a press of one may arrive with
/// Shift held even when the shortcut does not ask for it (e.g. `Mod++` is
/// `Shift+=` on a US layout).
#[must_use]
pub fn typed_with_shift(key: &str) -> bool {
    matches!(key, "+" | "|" | ":" | "?" | "!" | "{" | "}")
}

impl<K: AsRef<str>> Chord<K> {
    /// Match a logical key and the exact physical modifiers on this platform.
    #[must_use]
    pub fn matches(&self, key: &str, modifiers: PhysicalModifiers, platform: Platform) -> bool {
        self.matches_with_physical(key, None, modifiers, platform)
    }

    /// Match a logical key (or an optional physical key name when Option/Shift
    /// composed the logical character, such as Option+L -> `"¬"` or
    /// Shift+`\` -> `"|"`) against this chord on `platform`.
    #[must_use]
    pub fn matches_with_physical(
        &self,
        key: &str,
        physical_key: Option<&str>,
        modifiers: PhysicalModifiers,
        platform: Platform,
    ) -> bool {
        let expected = self.modifiers.physical(platform);
        let mods_ok = modifiers == expected
            || (typed_with_shift(key)
                && modifiers.logo == expected.logo
                && modifiers.control == expected.control
                && modifiers.alt == expected.alt
                && modifiers.shift);
        if !mods_ok {
            return false;
        }
        let target = self.key.as_ref();
        target.eq_ignore_ascii_case(key)
            || physical_key.is_some_and(|phys| target.eq_ignore_ascii_case(phys))
    }

    /// Format this chord as menus and shortcut chips show it on `platform`
    /// (for example `"⇧⌘F"` on macOS or `"Ctrl+Shift+F"` elsewhere).
    #[must_use]
    pub fn display(&self, platform: Platform) -> String {
        let mac = matches!(platform, Platform::Mac);
        let key = match self.key.as_ref() {
            "Left" | "ArrowLeft" => "←",
            "Right" | "ArrowRight" => "→",
            "Up" | "ArrowUp" => "↑",
            "Down" | "ArrowDown" => "↓",
            other => other,
        };
        let mut parts: Vec<&str> = Vec::new();
        if mac {
            if self.modifiers.control {
                parts.push("⌃");
            }
            if self.modifiers.alt {
                parts.push("⌥");
            }
            if self.modifiers.shift {
                parts.push("⇧");
            }
            if self.modifiers.primary {
                parts.push("⌘");
            }
            parts.push(key);
            parts.concat()
        } else {
            if self.modifiers.primary || self.modifiers.control {
                parts.push("Ctrl");
            }
            if self.modifiers.alt {
                parts.push("Alt");
            }
            if self.modifiers.shift {
                parts.push("Shift");
            }
            parts.push(key);
            parts.join("+")
        }
    }
}

/// Move a selection index by `delta` with wrap-around, returning `0` when
/// `len` is zero.
#[must_use]
pub fn move_selection(current: usize, delta: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
    let next = (current as i64 + delta as i64).rem_euclid(len_i);
    usize::try_from(next).unwrap_or(0)
}

/// A command binding with an explicit policy for text fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding<C, K> {
    pub chord: Chord<K>,
    pub command: C,
    pub in_text: bool,
}

impl<C, K: AsRef<str>> Binding<C, K> {
    #[must_use]
    pub fn matches(
        &self,
        key: &str,
        modifiers: PhysicalModifiers,
        platform: Platform,
        text_focused: bool,
    ) -> bool {
        (!text_focused || self.in_text) && self.chord.matches(key, modifiers, platform)
    }
}

/// What the shell can currently offer for a command.
pub trait Availability<C> {
    fn enabled(&self, _command: &C) -> bool {
        true
    }

    fn label(&self, _command: &C) -> Option<Cow<'_, str>> {
        None
    }

    fn checked(&self, _command: &C) -> bool {
        false
    }
}

impl<C> Availability<C> for () {}

/// An action offered by a command palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem<A> {
    pub action: A,
    pub name: Cow<'static, str>,
    pub shortcut: Option<String>,
    pub enabled: bool,
}

impl<A> PaletteItem<A> {
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, action: A) -> Self {
        Self {
            action,
            name: name.into(),
            shortcut: None,
            enabled: true,
        }
    }

    #[must_use]
    pub fn shortcut(mut self, shortcut: Option<String>) -> Self {
        self.shortcut = shortcut;
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

/// Match labels case-insensitively. Ties retain the caller's order and an
/// empty query returns every row.
#[must_use]
pub fn rank_labels<'a>(labels: impl IntoIterator<Item = &'a str>, query: &str) -> Vec<usize> {
    let query = query.trim();
    let labels = labels.into_iter();
    if query.is_empty() {
        return (0..labels.count()).collect();
    }
    let matcher = SkimMatcherV2::default().ignore_case();
    let mut matches: Vec<_> = labels
        .enumerate()
        .filter_map(|(index, label)| {
            matcher
                .fuzzy_match(label, query)
                .map(|score| (score, index))
        })
        .collect();
    matches.sort_by_key(|&(score, _)| std::cmp::Reverse(score));
    matches.into_iter().map(|(_, index)| index).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_and_physical_control_resolve_per_platform() {
        let primary = Chord::parse("Mod+Shift++").unwrap();
        let control = Chord::parse("Ctrl+Shift++").unwrap();
        assert_eq!(primary.key, "+");
        let windows = PhysicalModifiers {
            control: true,
            shift: true,
            ..PhysicalModifiers::default()
        };
        let mac = PhysicalModifiers {
            logo: true,
            shift: true,
            ..PhysicalModifiers::default()
        };
        assert!(primary.matches("+", windows, Platform::Other));
        assert!(control.matches("+", windows, Platform::Other));
        assert!(!primary.matches("+", windows, Platform::Mac));
        assert!(primary.matches("+", mac, Platform::Mac));
        assert!(control.matches("+", windows, Platform::Mac));
        assert!(!control.matches("+", mac, Platform::Mac));
    }

    #[test]
    fn text_focus_respects_the_binding_policy() {
        let binding = Binding {
            chord: Chord::parse("F5").unwrap(),
            command: "refresh",
            in_text: false,
        };
        assert!(binding.matches("f5", PhysicalModifiers::default(), Platform::Other, false));
        assert!(!binding.matches("f5", PhysicalModifiers::default(), Platform::Other, true));
    }

    #[test]
    fn display_formats_for_each_platform() {
        let chord = Chord::parse("Mod+Shift+F").unwrap();
        assert_eq!(chord.display(Platform::Mac), "⇧⌘F");
        assert_eq!(chord.display(Platform::Other), "Ctrl+Shift+F");
        let arrows = Chord::parse("Mod+Alt+ArrowLeft").unwrap();
        assert_eq!(arrows.display(Platform::Mac), "⌥⌘←");
        assert_eq!(arrows.display(Platform::Other), "Ctrl+Alt+←");
    }

    #[test]
    fn physical_key_and_shifted_punctuation_match() {
        let alt_l = Chord::parse("Mod+Alt+L").unwrap();
        let mac_alt = PhysicalModifiers {
            logo: true,
            alt: true,
            ..PhysicalModifiers::default()
        };
        assert!(!alt_l.matches("¬", mac_alt, Platform::Mac));
        assert!(alt_l.matches_with_physical("¬", Some("l"), mac_alt, Platform::Mac));

        let plus = Chord::parse("Mod++").unwrap();
        let mac_shift = PhysicalModifiers {
            logo: true,
            shift: true,
            ..PhysicalModifiers::default()
        };
        assert!(plus.matches("+", mac_shift, Platform::Mac));
    }

    #[test]
    fn move_selection_wraps_and_handles_empty() {
        assert_eq!(move_selection(0, -1, 3), 2);
        assert_eq!(move_selection(2, 1, 3), 0);
        assert_eq!(move_selection(1, 2, 3), 0);
        assert_eq!(move_selection(5, 1, 0), 0);
    }
}
