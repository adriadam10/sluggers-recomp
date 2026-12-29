//! The buttons in the game's pictures, which are the Wii Remote's, shown as those of what the player uses (recomp-wii's
//! `wii_render::buttons`). `buttons.txt` says which of the game's textures have them, and where.

use crate::sideways;
use wii_render::buttons::{Buttons, Prompts, Wii};

pub const BUTTONS: Buttons = Buttons { pictures: include_str!("buttons.txt"), stands_for };

/// The one of the player's that does what the game shows `wii` for: where the remote is held sideways its buttons changed
/// places (sideways.rs). A gamepad has a pad of its own; a keyboard's are the keys of the stick, which is the pad too.
fn stands_for(wii: Wii, prompts: Prompts) -> Wii {
    match (wii, sideways::turned_now()) {
        (Wii::Dpad, _) if prompts == Prompts::KeyboardMouse => Wii::Stick,
        (Wii::Two, true) => Wii::A,
        (Wii::One, true) => Wii::B,
        (Wii::A, true) => Wii::Two,
        (Wii::B, true) => Wii::One,
        _ => wii,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_list_of_textures_is_right() {
        assert_eq!(wii_render::buttons::check(super::BUTTONS.pictures), Ok(()));
    }
}
