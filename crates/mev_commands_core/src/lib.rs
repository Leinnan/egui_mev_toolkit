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

impl<K: AsRef<str>> Chord<K> {
    /// Match a logical key and the exact physical modifiers on this platform.
    #[must_use]
    pub fn matches(&self, key: &str, modifiers: PhysicalModifiers, platform: Platform) -> bool {
        self.key.as_ref().eq_ignore_ascii_case(key)
            && self.modifiers.physical(platform) == modifiers
    }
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
}
