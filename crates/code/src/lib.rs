//! What the library with the game's code is made from: the executable, from the player's own copy, as Rust source.
//! `wii_library` compiles it, and the program opens the result (`game-build/app/src/code.rs`).

pub mod translate;

use std::path::{Path, PathBuf};
pub use wii_library::Result;
use wii_library::{Stamp, compile::Profile};

/// The only version supported: the USA's, disc revision 0. (The game also came out in Japan.)
pub const GAME_ID: &str = "RMBE01";

/// Which functions of the game run in a match and the other modes, for the compiler to put them together (`tools/train.sh`). It
/// has their names and how often each branch is taken, nothing of their code.
const PROFILE: &[u8] = include_bytes!("../game.profdata.xz");

/// The profile, left in `folder` for the compiler.
pub fn profile(folder: &Path) -> Result<Profile> {
    Profile::unpack(PROFILE, folder)
}

/// Changes with whatever the library is made from: recomp-wii's part of it, these files and the profile.
pub fn stamp() -> Stamp {
    Stamp::of(&[translate::CONFIG, include_str!("translate.rs")]).with(PROFILE)
}

/// The library's file in the data folder's `code`.
pub fn library(folder: &Path) -> PathBuf {
    stamp().library(folder)
}

/// Whether a disc of this game id and revision is the version supported, or why not.
pub fn check_version(id: &[u8], revision: u8) -> std::result::Result<(), String> {
    let id = String::from_utf8_lossy(id);
    match (id.as_ref(), revision) {
        (GAME_ID, 0) => Ok(()),
        (GAME_ID, _) => Err(format!("this is revision {revision} of the game, and only revision 0 is supported")),
        ("RMBJ01", _) => Err("the Japanese version is not supported, only the USA's (RMBE01)".into()),
        _ => Err(format!("{id} is not Mario Super Sluggers (RMBE01)")),
    }
}

#[cfg(test)]
mod tests {
    use super::check_version;

    #[test]
    fn only_the_first_usa_disc_is_taken() {
        assert!(check_version(b"RMBE01", 0).is_ok());
        assert!(check_version(b"RMBE01", 1).is_err() && check_version(b"RMBJ01", 0).is_err() && check_version(b"SIIP8P", 0).is_err());
    }
}
