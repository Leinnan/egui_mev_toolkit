//! Convert Iced key presses and expose the rows and actions of a command palette.

use iced_core::keyboard::{Key, Modifiers};
use mev_commands_core::{Chord, PhysicalModifiers, Platform, rank_labels};

pub use mev_commands_core::PaletteItem;

/// Compare a named shortcut to an Iced logical key press.
#[must_use]
pub fn matches(
    chord: &Chord<impl AsRef<str>>,
    key: &Key,
    modifiers: Modifiers,
    platform: Platform,
) -> bool {
    let modifiers = PhysicalModifiers {
        logo: modifiers.logo(),
        control: modifiers.control(),
        alt: modifiers.alt(),
        shift: modifiers.shift(),
    };
    match key.as_ref() {
        Key::Character(key) => chord.matches(key, modifiers, platform),
        Key::Named(key) => chord.matches(&format!("{key:?}"), modifiers, platform),
        Key::Unidentified => false,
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
