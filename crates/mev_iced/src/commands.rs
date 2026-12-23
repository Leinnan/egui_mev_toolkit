//! Convert Iced key presses and expose the rows and actions of a command palette.

use iced_core::keyboard::{
    Key, Modifiers,
    key::{Code, Physical},
};
use mev_commands_core::{Chord, PhysicalModifiers, Platform, rank_labels};

pub use mev_commands_core::{PaletteItem, move_selection};

fn to_physical_modifiers(modifiers: Modifiers) -> PhysicalModifiers {
    PhysicalModifiers {
        logo: modifiers.logo(),
        control: modifiers.control(),
        alt: modifiers.alt(),
        shift: modifiers.shift(),
    }
}

/// Map an Iced physical key code to the logical character name used in shortcut
/// chords, so shortcuts still match when Option/Shift composes a different
/// character (e.g. Option+L -> `"¬"`, Shift+`\` -> `"|"`).
#[must_use]
pub const fn physical_key_name(physical: &Physical) -> Option<&'static str> {
    let Physical::Code(code) = physical else {
        return None;
    };
    Some(match code {
        Code::KeyA => "a",
        Code::KeyB => "b",
        Code::KeyC => "c",
        Code::KeyD => "d",
        Code::KeyE => "e",
        Code::KeyF => "f",
        Code::KeyG => "g",
        Code::KeyH => "h",
        Code::KeyI => "i",
        Code::KeyJ => "j",
        Code::KeyK => "k",
        Code::KeyL => "l",
        Code::KeyM => "m",
        Code::KeyN => "n",
        Code::KeyO => "o",
        Code::KeyP => "p",
        Code::KeyQ => "q",
        Code::KeyR => "r",
        Code::KeyS => "s",
        Code::KeyT => "t",
        Code::KeyU => "u",
        Code::KeyV => "v",
        Code::KeyW => "w",
        Code::KeyX => "x",
        Code::KeyY => "y",
        Code::KeyZ => "z",
        Code::Digit0 => "0",
        Code::Digit1 => "1",
        Code::Digit2 => "2",
        Code::Digit3 => "3",
        Code::Digit4 => "4",
        Code::Digit5 => "5",
        Code::Digit6 => "6",
        Code::Digit7 => "7",
        Code::Digit8 => "8",
        Code::Digit9 => "9",
        Code::Backslash => "\\",
        Code::Slash => "/",
        Code::Comma => ",",
        Code::Period => ".",
        Code::Semicolon => ";",
        Code::Quote => "'",
        Code::BracketLeft => "[",
        Code::BracketRight => "]",
        Code::Minus => "-",
        Code::Equal => "=",
        Code::Backquote => "`",
        _ => return None,
    })
}

/// Compare a named shortcut to an Iced logical key press.
#[must_use]
pub fn matches(
    chord: &Chord<impl AsRef<str>>,
    key: &Key,
    modifiers: Modifiers,
    platform: Platform,
) -> bool {
    let modifiers = to_physical_modifiers(modifiers);
    match key.as_ref() {
        Key::Character(key) => chord.matches(key, modifiers, platform),
        Key::Named(key) => chord.matches(&format!("{key:?}"), modifiers, platform),
        Key::Unidentified => false,
    }
}

/// Compare a named shortcut to an Iced key press, falling back to `physical`
/// when Option/Shift composed a different logical character.
#[must_use]
pub fn matches_with_physical(
    chord: &Chord<impl AsRef<str>>,
    key: &Key,
    physical: &Physical,
    modifiers: Modifiers,
    platform: Platform,
) -> bool {
    let modifiers = to_physical_modifiers(modifiers);
    let phys = physical_key_name(physical);
    match key.as_ref() {
        Key::Character(key) => chord.matches_with_physical(key, phys, modifiers, platform),
        Key::Named(key) => {
            chord.matches_with_physical(&format!("{key:?}"), phys, modifiers, platform)
        }
        Key::Unidentified => phys.is_some_and(|p| chord.matches(p, modifiers, platform)),
    }
}

/// Rank palette rows for the app's current search. Disabled rows stay visible.
pub fn palette_rows<'a, A>(
    items: &'a [PaletteItem<A>],
    query: &str,
) -> impl Iterator<Item = (usize, &'a PaletteItem<A>)> {
    rank_labels(items.iter().map(|item| item.name.as_ref()), query)
        .into_iter()
        .map(|index| (index, &items[index]))
}

/// Select the action in a row if it still exists and is enabled.
#[must_use]
pub fn choose<A>(items: &[PaletteItem<A>], index: usize) -> Option<&A> {
    items
        .get(index)
        .filter(|item| item.enabled)
        .map(|item| &item.action)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_fallback_matches_composed_macos_shortcuts() {
        let chord = Chord::parse("Mod+Alt+L").unwrap();
        let mods = Modifiers::LOGO | Modifiers::ALT;
        let logical = Key::Character("¬".into());
        assert!(!matches(&chord, &logical, mods, Platform::Mac));
        assert!(matches_with_physical(
            &chord,
            &logical,
            &Physical::Code(Code::KeyL),
            mods,
            Platform::Mac
        ));

        let focus = Chord::parse("Mod+Shift+\\").unwrap();
        let shift_mods = Modifiers::LOGO | Modifiers::SHIFT;
        assert!(matches_with_physical(
            &focus,
            &Key::Character("|".into()),
            &Physical::Code(Code::Backslash),
            shift_mods,
            Platform::Mac
        ));
    }
}
