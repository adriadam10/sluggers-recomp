//! The library with the game's code (`crates/code`): opens it and puts the two halves together.

use std::path::Path;
use std::sync::OnceLock;
use wii_library::Code;
use wii_runtime::{Cpu, Entry, GuestFn, install_functions, install_modules};

/// What replaces the game's functions: each `hook NAME` of `sluggers.cfg`.
const HOOKS: [&[(&str, GuestFn)]; 3] = [&crate::hooks::HOOKS, &crate::remote::HOOKS, &crate::sideways::HOOKS];

static ORIGINALS: OnceLock<&'static [Entry]> = OnceLock::new();

/// Loads the library, for as long as the program runs.
pub fn load(folder: &Path) -> Result<(), String> {
    let file = sluggers_code::library(folder);
    if !file.exists() {
        return Err(format!("{} is not there: the game has to be prepared for this version of the program", file.display()));
    }
    // SAFETY: the library is the one this version of the program makes: its name says so.
    let Code { functions, originals, hooks, modules } = unsafe { wii_library::open(&file) }.map_err(|e| e.to_string())?;
    for hook in hooks {
        let (_, run) = HOOKS.iter().copied().flatten().find(|(name, _)| *name == hook.name()).ok_or_else(|| format!("no function for the hook {}", hook.name()))?;
        hook.set(*run);
    }
    let _ = ORIGINALS.set(originals);
    install_functions(functions);
    install_modules(modules);
    Ok(())
}

/// Runs the translated original of a hooked function.
pub fn original(address: u32, c: &mut Cpu) {
    let originals = ORIGINALS.get().copied().unwrap_or_default();
    match originals.iter().find(|entry| entry.address == address) {
        Some(entry) => (entry.run)(c),
        None => panic!("the function at {address:#010x} is not hooked"),
    }
}
