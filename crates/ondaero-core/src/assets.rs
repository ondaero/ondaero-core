// SPDX-License-Identifier: GPL-3.0-or-later
//! What Ondaero on Windows and on Linux draw alike: the icons, the assistant's mascots and the colours. The GNOME
//! extension keeps a copy of them (ondaero-linux, `scripts/sync-assets.sh`); these are the ones to change.

/// Every icon, by its file's name ("isle-home" for assets/icons/isle-home.svg), sorted by name.
pub static ICONS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// The icon named `name`, if there is one.
pub fn icon(name: &str) -> Option<&'static str> {
    ICONS
        .binary_search_by(|(each, _)| each.cmp(&name))
        .ok()
        .map(|at| ICONS[at].1)
}

/// The assistant's mascots, as the GNOME extension's botMascots.js has them.
pub static MASCOTS_JS: &str = include_str!("../assets/botMascots.js");

/// The colours, as the GNOME extension's palette.js has them.
pub static PALETTE_JS: &str = include_str!("../assets/palette.js");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_found_by_its_name() {
        assert!(ICONS.len() > 100);
        assert!(ICONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(icon("isle-home").is_some_and(|svg| svg.contains("<svg")));
        assert!(icon("no-such-icon").is_none());
        assert!(MASCOTS_JS.contains("export") && !PALETTE_JS.is_empty());
    }
}
