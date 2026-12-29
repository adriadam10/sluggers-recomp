//! A match played with buttons. The game has three ways of holding the remote, which each player picks before a match:
//! upright, to pitch and bat by swinging it; with a Nunchuk; and sideways, like the controller of a NES, where the pad
//! moves, 2 pitches, bats and throws, and 1 runs. A keyboard and a gamepad have nothing to swing, so whoever plays with
//! one of them gets the last.
//!
//! Sideways, the game turns the pad itself: what the player sees as up is the remote's right. So the player's directions
//! are turned the other way here first. And the buttons under the thumb are then 2 and 1, so they change places with A and
//! B: whoever confirms with A in the menus pitches and bats with it. (A does something else then: the pitcher throws to a
//! base.)
//!
//! A minigame asks each player first, and any of them can be played sideways; but it starts from upright, where one has to
//! know that A changes it. So for whoever plays with buttons it starts from sideways. A still changes it.
//!
//! What Lakitu says in a practice waits for A however the remote is held, while every other text takes 2 of a remote held
//! sideways. So there the player's A, which is 2, counts as both.
//!
//! An item is thrown at a fielder without aiming, since there is nothing to aim with; but the practice of throwing them has
//! no fielders, and nothing said where to throw: they could not be thrown. So there they go to where the ball is.
//!
//! Before a player's first inning the game can teach the controls, but it only has pages of the remote being swung, for
//! whoever holds it sideways too. So whoever plays with buttons is not shown them.

use crate::code::original;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use wii_input::{Remote, button};
use wii_runtime::{Cpu, GuestFn, Mem};

/// What of `sluggers.cfg` is here.
pub const HOOKS: [(&str, GuestFn); 2] = [("minigame_styles", hle_minigame_styles), ("practice_text", hle_practice_text)];

/// The channels whose player plays with buttons, a bit each.
static BUTTONS_ONLY: AtomicU32 = AtomicU32::new(0);
/// Whether the first player's buttons are now those of a remote held sideways.
static TURNED_NOW: AtomicBool = AtomicBool::new(false);

pub fn turned_now() -> bool {
    TURNED_NOW.load(Ordering::Relaxed)
}

/// The game's variables that lead to what is needed: they stay where they are.
const SETTINGS: u32 = 0x8079_56C0;
const MODE: u32 = 0x8079_5DE0;
const DEMO: u32 = 0x8079_5A98;
/// What the game keeps of the controllers during a match, only while there is one.
const MATCH_CONTROLS: u32 = 0x8079_4C20;

/// What it reads of the remotes: this points to what points to them, and the buttons the first has just pressed are there.
const REMOTES: u32 = 0x8079_5EC8;
const PRESSED: u32 = 22;
/// The game's own numbers for two of them.
const GAMES_A: u16 = 0x0800;
const GAMES_TWO: u16 = 0x0100;

/// `Sys::CGameSetting`: whether each player holds the remote sideways, a byte each.
const HELD_SIDEWAYS: u32 = 58;
/// And whether each is taught the controls (0x80138630).
const TAUGHT: u32 = 66;
/// The number of the part of the game that is on: here, a match and the practices of the training. (Not the minigames: each
/// asks how the remote is held before it starts.)
const MODE_NOW: u32 = 2;
const A_MATCH: u16 = 2;
const TRAINING: u16 = 23;
/// Whether the match is the one the title shows, when nobody plays.
const IS_DEMO: u32 = 5;

/// What aims the items a player throws, and in a practice, the table of its class: `GmOjyama::COjyamaComTraining`.
const AIMS: u32 = 0x8079_5E70;
const AIMS_IN_PRACTICE: u32 = 0x806C_C4D0;
/// Of that: the player it aims for, where to (its last number the other way round), and whether there is somewhere.
const AIMS_FOR: u32 = 36;
const TARGET: u32 = 52;
const HAS_TARGET: u32 = 64;
/// The ball, and where it is.
const BALL: u32 = 0x8079_442C;
const BALL_IS: u32 = 164;

/// How far the stick is pushed, of 1, to be a direction, and how much of it each way to be a diagonal.
const PUSHED: f32 = 0.5;
const DIAGONAL: f32 = 0.38;

/// Where the variable at `address` points, if anywhere.
fn at(mem: Mem, address: u32) -> Option<u32> {
    Some(mem.r32(address)).filter(|&to| to != 0)
}

/// While a match loads: whoever plays on `chan` holds the remote sideways in it, and is not taught to swing it.
fn choose(mem: Mem, chan: u32) {
    let loads = at(mem, MATCH_CONTROLS).is_none()
        && at(mem, MODE).is_some_and(|mode| matches!(mem.r16(mode + MODE_NOW), A_MATCH | TRAINING))
        && at(mem, DEMO).is_some_and(|demo| mem.r8(demo + IS_DEMO) == 0);
    if let Some(settings) = at(mem, SETTINGS).filter(|_| loads) {
        mem.w8(settings + HELD_SIDEWAYS + chan, 1);
        mem.w8(settings + TAUGHT + chan, 0);
    }
}

/// In the practice of the items, the one the player on `chan` throws goes to where the ball is.
fn aim_in_practice(mem: Mem, chan: u32) {
    let aims = at(mem, AIMS).filter(|&aims| mem.r32(aims) == AIMS_IN_PRACTICE && u32::from(mem.r8(aims + AIMS_FOR)) == chan);
    if let (Some(aims), Some(ball)) = (aims, at(mem, BALL)) {
        mem.w32(aims + TARGET, mem.r32(ball + BALL_IS));
        mem.w32(aims + TARGET + 4, mem.r32(ball + BALL_IS + 4));
        mem.w32(aims + TARGET + 8, mem.r32(ball + BALL_IS + 8) ^ 0x8000_0000);
        mem.w8(aims + HAS_TARGET, 1);
    }
}

/// A minigame is about to ask: whoever is in `buttons_only` holds the remote sideways, to begin with.
fn choose_for_minigame(mem: Mem, buttons_only: u32) {
    if let Some(settings) = at(mem, SETTINGS) {
        for chan in (0..4).filter(|chan| buttons_only >> chan & 1 != 0) {
            mem.w8(settings + HELD_SIDEWAYS + chan, 1);
        }
    }
}

/// `(which of them, or -1)`: the game copies how each player held the remote last, for its question to start from.
extern "C" fn hle_minigame_styles(c: &mut Cpu) {
    choose_for_minigame(c.mem, BUTTONS_ONLY.load(Ordering::Relaxed));
    original(0x8043_9100, c);
}

/// Adds A to what the first player has just pressed, if it is 2; and says where that is and what it was, to put it back.
fn two_is_a_too(mem: Mem) -> Option<(u32, u16)> {
    let pressed = at(mem, at(mem, REMOTES)?)? + PRESSED;
    let was = mem.r16(pressed);
    if was & GAMES_TWO == 0 {
        return None;
    }
    mem.w16(pressed, was | GAMES_A);
    Some((pressed, was))
}

/// What is said in a practice (`Gm2d_Bb_local::CS2d_TrFuki_Text`), a field of it: only the first player's A is looked at.
extern "C" fn hle_practice_text(c: &mut Cpu) {
    let changed = if BUTTONS_ONLY.load(Ordering::Relaxed) & 1 != 0 { two_is_a_too(c.mem) } else { None };
    original(0x8031_0E28, c);
    if let Some((pressed, was)) = changed {
        c.mem.w16(pressed, was);
    }
}

/// The directions the stick is pushed to.
pub fn directions([x, y]: [f32; 2]) -> u32 {
    let far = x.hypot(y);
    if far.is_nan() || far < PUSHED {
        return 0;
    }
    let ways = [(x, button::RIGHT), (-x, button::LEFT), (y, button::UP), (-y, button::DOWN)];
    ways.into_iter().filter(|(way, _)| way / far > DIAGONAL).fold(0, |all, (_, one)| all | one)
}

/// The buttons of a remote held sideways, from those the player means.
fn turned(meant: u32) -> u32 {
    const TURNS: [(u32, u32); 8] = [
        (button::UP, button::RIGHT),
        (button::RIGHT, button::DOWN),
        (button::DOWN, button::LEFT),
        (button::LEFT, button::UP),
        (button::A, button::TWO),
        (button::B, button::ONE),
        (button::TWO, button::A),
        (button::ONE, button::B),
    ];
    let kept = TURNS.iter().fold(meant, |kept, (from, _)| kept & !from);
    TURNS.iter().filter(|(from, _)| meant & from != 0).fold(kept, |all, (_, to)| all | to)
}

/// What the game is to read of the player on `chan`. A real remote is held as its player likes.
pub fn held(mem: Mem, chan: u32, mut remote: Remote) -> Remote {
    if remote.real.is_some() {
        BUTTONS_ONLY.fetch_and(!(1 << chan), Ordering::Relaxed);
        return remote;
    }
    BUTTONS_ONLY.fetch_or(1 << chan, Ordering::Relaxed);
    choose(mem, chan);
    remote.buttons |= directions(remote.stick);
    let sideways = at(mem, MATCH_CONTROLS).is_some() && at(mem, SETTINGS).is_some_and(|settings| mem.r8(settings + HELD_SIDEWAYS + chan) != 0);
    if chan == 0 {
        TURNED_NOW.store(sideways, Ordering::Relaxed);
    }
    if sideways {
        aim_in_practice(mem, chan);
        remote.buttons = turned(remote.buttons);
    }
    remote
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the game does with a remote held sideways (0x8015AF04).
    fn as_the_game_turns_it(held: u32) -> u32 {
        let turns = [(button::UP, button::LEFT), (button::DOWN, button::RIGHT), (button::LEFT, button::DOWN), (button::RIGHT, button::UP)];
        turns.iter().filter(|(from, _)| held & from != 0).fold(0, |all, (_, to)| all | to)
    }

    #[test]
    fn a_direction_is_the_one_the_player_means() {
        for way in [button::UP, button::DOWN, button::LEFT, button::RIGHT, button::UP | button::LEFT] {
            assert_eq!(as_the_game_turns_it(turned(way)), way);
        }
    }

    #[test]
    fn the_buttons_of_the_menus_play_too() {
        assert_eq!(turned(button::A | button::PLUS), button::TWO | button::PLUS);
        assert_eq!((turned(button::B), turned(button::TWO)), (button::ONE, button::A));
    }

    #[test]
    fn the_stick_is_a_pad_of_eight_ways() {
        assert_eq!(directions([0.3, 0.2]), 0);
        assert_eq!(directions([1.0, 0.1]), button::RIGHT);
        assert_eq!(directions([-0.7, 0.7]), button::LEFT | button::UP);
        assert_eq!(directions([0.1, -0.9]), button::DOWN);
    }

    fn game(mode: u16, demo: u8) -> Mem {
        let mem = Mem::new();
        for (variable, to) in [(SETTINGS, 0x8100_0000), (MODE, 0x8100_0100), (DEMO, 0x8100_0200)] {
            mem.w32(variable, to);
        }
        mem.write_bytes(0x8100_0100 + MODE_NOW, &mode.to_be_bytes());
        mem.w8(0x8100_0200 + IS_DEMO, demo);
        mem
    }

    #[test]
    fn a_match_is_played_sideways_but_the_titles() {
        for (mode, demo, sideways) in [(A_MATCH, 0, 1), (TRAINING, 0, 1), (A_MATCH, 1, 0), (3, 0, 0)] {
            let mem = game(mode, demo);
            mem.w8(0x8100_0001 + TAUGHT, 1);
            held(mem, 1, Remote::default());
            assert_eq!(mem.r8(0x8100_0001 + TAUGHT), 1 - sideways);
            assert_eq!((mem.r8(0x8100_0000 + HELD_SIDEWAYS), mem.r8(0x8100_0001 + HELD_SIDEWAYS)), (0, sideways));
        }
    }

    #[test]
    fn a_minigame_starts_from_sideways_for_whoever_has_only_buttons() {
        let mem = game(3, 0);
        choose_for_minigame(mem, 0b10);
        assert_eq!((mem.r8(0x8100_0000 + HELD_SIDEWAYS), mem.r8(0x8100_0001 + HELD_SIDEWAYS)), (0, 1));
    }

    #[test]
    fn a_practices_text_takes_two_for_a() {
        let mem = Mem::new();
        assert_eq!(two_is_a_too(mem), None);
        mem.w32(REMOTES, 0x8100_0000);
        mem.w32(0x8100_0000, 0x8100_0100);
        let pressed = 0x8100_0100 + PRESSED;
        assert_eq!(two_is_a_too(mem), None);
        mem.w16(pressed, GAMES_TWO);
        assert_eq!(two_is_a_too(mem), Some((pressed, GAMES_TWO)));
        assert_eq!(mem.r16(pressed), GAMES_TWO | GAMES_A);
    }

    #[test]
    fn an_item_goes_to_the_ball_only_in_its_practice_and_for_who_throws_it() {
        for (class, chan, aimed) in [(AIMS_IN_PRACTICE, 0, 1), (AIMS_IN_PRACTICE, 4, 0), (0x806C_C3B8, 0, 0)] {
            let mem = Mem::new();
            let (aims, ball) = (0x8100_0000, 0x8100_0100);
            mem.w32(AIMS, aims);
            mem.w32(BALL, ball);
            mem.w32(aims, class);
            mem.w8(aims + AIMS_FOR, chan);
            for (i, place) in [1.5f32, 0.25, 20.0].into_iter().enumerate() {
                mem.w32(ball + BALL_IS + 4 * i as u32, place.to_bits());
            }
            aim_in_practice(mem, 0);
            assert_eq!(mem.r8(aims + HAS_TARGET), aimed);
            let to = [0, 4, 8].map(|i| f32::from_bits(mem.r32(aims + TARGET + i)));
            assert_eq!(to, if aimed == 1 { [1.5, 0.25, -20.0] } else { [0.0; 3] });
        }
    }

    #[test]
    fn the_pad_is_turned_only_in_the_match() {
        let mem = game(A_MATCH, 0);
        let up = Remote { buttons: button::UP, ..Remote::default() };
        assert_eq!(held(mem, 0, up).buttons, button::UP);
        mem.w32(MATCH_CONTROLS, 0x8100_0300);
        assert_eq!(held(mem, 0, up).buttons, button::RIGHT);
    }
}
