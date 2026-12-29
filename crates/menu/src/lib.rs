//! What is this game's own of the launcher, the settings and the menu while playing, which are recomp-wii's (`wii_menu`), and
//! the keys and buttons it is played with.

use wii_menu::{Colours, Language, Menu};

pub mod controls;

pub const MENU: Menu = Menu {
    repo: "adriadam10/sluggers-recomp",
    // Set by packaging/build.sh.
    version: option_env!("SLUGGERS_VERSION"),
    icon: include_bytes!("../../../packaging/icon.png"),
    colours: Colours {
        ground: [0xFF0A2417, 0xFF17462C],
        surface: 0xFF1D5636,
        raised: 0xFF357A52,
        text: 0xFFF6FBF4,
        muted: 0xFFB2D0BD,
        accent: 0xFFF2B632,
        on_accent: 0xFF0F3320,
    },
    // A ball field seen from above, across the corner: grass, its cut and the infield.
    backdrop: &[(620.0, 0xFF206640), (530.0, 0xFF1C5A38), (440.0, 0xFF206640), (350.0, 0xFF1C5A38), (260.0, 0xFF206640), (190.0, 0xFF8A5A33)],
    languages: &[
        Language { setting: 1, console: 1, systems: &["en"] },
        Language { setting: 3, console: 3, systems: &["fr"] },
        Language { setting: 4, console: 4, systems: &["es", "ca", "gl", "eu"] },
    ],
    switches: &[],
    words: &[[
        "Your copy of the game, the USA version (.wbfs, .iso, .rvz, .wia or .ciso)",
        "Tu copia del juego, la versión de Estados Unidos (.wbfs, .iso, .rvz, .wia o .ciso)",
        "Votre copie du jeu, la version américaine (.wbfs, .iso, .rvz, .wia ou .ciso)",
        "Deine Kopie des Spiels, die US-Version (.wbfs, .iso, .rvz, .wia oder .ciso)",
        "La tua copia del gioco, la versione americana (.wbfs, .iso, .rvz, .wia o .ciso)",
    ]],
};

#[cfg(test)]
mod tests {
    /// An option no setting takes would do nothing.
    #[test]
    fn every_option_of_the_manifest_is_read() {
        wii_menu::set(super::MENU);
        assert_eq!(wii_menu::unread_options(include_str!("../../../recomplauncher.json")), Ok(vec![]));
    }

    #[test]
    fn a_system_in_a_language_the_game_does_not_have_gets_english() {
        wii_menu::set(super::MENU);
        let settings = wii_menu::Settings::default();
        assert_eq!(["es_ES.UTF-8", "ca_ES.UTF-8", "fr_CA", "de_DE", "C"].map(|system| settings.console_language(system)), [4, 4, 3, 1, 1]);
    }
}
