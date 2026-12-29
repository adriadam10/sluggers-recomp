//! Guest functions replaced by native code: each `hook` of `sluggers.cfg` goes to the `hle_<name>` here, in remote.rs or in sideways.rs
//! (code.rs), and the translated original stays available (`original`). Adapted from FaceShip's `game/app/src/hooks.rs`.

use crate::code::original;
use wii_hw::report::{self, GuestArgs};
use wii_hw::sched;
use wii_runtime::{Cpu, GuestFn};

/// What of `sluggers.cfg` is here.
pub const HOOKS: [(&str, GuestFn); 5] = [
    ("os_save_context", hle_os_save_context),
    ("os_load_context", hle_os_load_context),
    ("os_init_context", hle_os_init_context),
    ("os_report", hle_os_report),
    ("os_panic", hle_os_panic),
];

/// Save context: run the original, then note which host thread can resume this context.
extern "C" fn hle_os_save_context(c: &mut Cpu) {
    let context = c.r[3];
    original(0x8059_81dc, c);
    sched::context_saved(context);
}

/// Load context: a thread switch (or the return from an interrupt handler).
extern "C" fn hle_os_load_context(c: &mut Cpu) {
    sched::load_context(c);
}

/// Init context: a new thread is being set up in this block.
extern "C" fn hle_os_init_context(c: &mut Cpu) {
    let context = c.r[3];
    original(0x8059_83c0, c);
    sched::context_initialized(context);
}

/// The game's debug print: `(format, ...)`.
extern "C" fn hle_os_report(c: &mut Cpu) {
    let text = report::format(c.mem, c.r[3], &mut GuestArgs::new(c, 4));
    eprintln!("[game] {}", text.trim_end_matches('\n'));
}

/// The game's fatal error: `(file, line, format, ...)`.
extern "C" fn hle_os_panic(c: &mut Cpu) {
    let file = c.mem.read_cstr(c.r[3], 256);
    let line = c.r[4];
    let text = report::format(c.mem, c.r[5], &mut GuestArgs::new(c, 6));
    panic!("the game reported a fatal error at {file}:{line}: {text}");
}
