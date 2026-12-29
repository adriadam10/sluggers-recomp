//! The game's executable, from the player's extracted copy, as Rust source. (It loads no other code: `docs/research.md`.)

use crate::{GAME_ID, Result};
use std::path::Path;
use wii_recomp::{Analysis, Config, GenStats, RegionMap};

pub(crate) const CONFIG: &str = include_str!("../../../game-build/sluggers.cfg");
/// How many crates the code is split into, to compile in parallel within the machine's memory.
pub const PARTS: usize = 160;

/// Translates the game in `game` (the folder that holds `sys` and `files`) into source files in `out`.
pub fn translate(game: &Path, out: &Path) -> Result<GenStats> {
    let file = game.join("sys/main.dol");
    let dol = wii_dol::Dol::parse(std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?)?;
    let config = Config::parse(CONFIG)?;
    let region = RegionMap::parse(&format!("game {GAME_ID}\nrange 80000000 81800000 0"))?;
    let entries: Vec<u32> = config.entries.iter().copied().collect();
    let analysis = Analysis::run_with(&dol, &entries);
    for addr in config.hooks.keys().chain(&config.noreturn) {
        if !analysis.entries.contains_key(addr) {
            return Err(format!("sluggers.cfg: {addr:#010x} is not a function entry").into());
        }
    }
    // (Anywhere else, the loop would spin for nothing, and nobody would be told.)
    for addr in &config.idle {
        let word = dol.read_u32(*addr).unwrap_or_default();
        if !matches!(word >> 26, 16 | 18) {
            return Err(format!("sluggers.cfg: {addr:#010x} is not a branch").into());
        }
    }
    std::fs::create_dir_all(out)?;
    let options = wii_recomp::Options { parts: PARTS, config, region, modules: Vec::new() };
    Ok(wii_recomp::generate(&analysis, out, &options)?)
}
