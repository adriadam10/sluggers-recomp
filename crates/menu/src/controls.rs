//! What plays this game on a keyboard, a mouse and a gamepad. In a match A pitches, bats and throws the ball, B runs, and
//! 2 has the pitcher throw to a base (`game-build/app/src/sideways.rs`); the menus are pointed at, and take A.

use wii_settings::{Action, Bindings, CoStar, GamepadBind, InputBind, InputSettings, Key, MouseButton, PadButton, Slot};

/// The keys and buttons that differ from recomp-wii's, which are those of another game. (`None`: nothing.)
fn change<T: Copy>(bindings: &mut Bindings<T>, changes: &[(Action, Option<T>, Option<T>)]) {
    for (action, main, other) in changes {
        bindings.set_slot(*action, Slot::Main, *main);
        bindings.set_slot(*action, Slot::Alt, *other);
    }
}

/// The controls, with a second gamepad for the second player while one is connected.
pub fn controls() -> InputSettings {
    use Action::{A, B, C, DpadDown, DpadLeft, DpadRight, DpadUp, One, Shake, Two, Z};
    use GamepadBind::Button;
    use InputBind::{Key as K, Mouse as M};
    let mut input = InputSettings { co_star: CoStar::Gamepad, ..InputSettings::as_in_the_readme() };
    change(
        &mut input.keyboard,
        &[
            (A, Some(K(Key::Space)), Some(M(MouseButton::Left))),
            (B, Some(K(Key::ShiftLeft)), Some(M(MouseButton::Right))),
            (Two, Some(K(Key::KeyQ)), Some(K(Key::Digit2))),
            (One, Some(K(Key::Digit1)), None),
            (Shake, Some(K(Key::KeyE)), None),
            // (The arrows, which are the stick, do as the pad.)
            (DpadUp, None, None),
            (DpadDown, None, None),
            (DpadLeft, None, None),
            (DpadRight, None, None),
            (Z, None, None),
            (C, None, None),
        ],
    );
    change(
        &mut input.gamepad,
        &[
            (A, Some(Button(PadButton::South)), Some(Button(PadButton::RightTrigger))),
            (B, Some(Button(PadButton::East)), Some(Button(PadButton::West))),
            (Two, Some(Button(PadButton::North)), None),
            (Shake, Some(Button(PadButton::LeftTrigger)), None),
            (Z, None, None),
            (C, None, None),
        ],
    );
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{A, B, Two};

    #[test]
    fn a_key_or_button_does_one_thing() {
        let input = controls();
        let keys: Vec<_> = input.keyboard.iter_all().filter_map(|(_, _, bind)| bind).collect();
        let buttons: Vec<_> = input.gamepad.iter_all().filter_map(|(_, _, bind)| bind).collect();
        assert!((1..keys.len()).all(|i| !keys[..i].contains(&keys[i])), "{keys:?}");
        assert!((1..buttons.len()).all(|i| !buttons[..i].contains(&buttons[i])), "{buttons:?}");
    }

    #[test]
    fn a_match_can_be_played_with_either() {
        let input = controls();
        for action in [Action::StickUp, Action::StickLeft, A, B, Two, Action::Plus] {
            assert!(input.keyboard.get(action).is_some() && input.gamepad.get(action).is_some(), "{action:?}");
        }
    }
}
