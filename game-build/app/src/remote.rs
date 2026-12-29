//! The players' Wii Remotes: the first on channel 0, played with the keyboard, mouse or a gamepad (`wii-input`), and a
//! second one on channel 1 while a second gamepad is connected.
//!
//! The game reads its controllers each frame with `KPADRead`, `WPADRead` and `WPADProbe`, all from one function. Here they
//! answer for the virtual remotes, with the records `wii_input::kpad` makes from the players' input; the other channels
//! have none, and the Bluetooth stack underneath stays idle.
//!
//! Adapted from FaceShip's `game/app/src/remote.rs` (GPL-3.0, commit 3aef365), by way of lo12-recomp.

use crate::code::original;
use crate::sideways;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use wii_input::kpad::{self, Repeat, Status, Synth};
use wii_runtime::{Cpu, GuestFn, clock};

/// What of `sluggers.cfg` is here.
pub const HOOKS: [(&str, GuestFn); 6] = [
    ("wpad_probe", hle_wpad_probe),
    ("kpad_read", hle_kpad_read),
    ("wpad_read", hle_wpad_read),
    ("wpad_get_info_async", hle_wpad_get_info_async),
    ("wpad_control_motor", hle_wpad_control_motor),
    ("wpad_is_dpd_enabled", hle_wpad_is_dpd_enabled),
];

const ERR_NONE: u32 = 0;
const ERR_NO_CONTROLLER: u32 = -1i32 as u32;

/// Size of a KPAD record in this game's library (August 2007): that of later ones, which `wii_input` makes, starts the same.
const RECORD: usize = 0x84;
/// Size of WPAD's record of a remote with nothing plugged in, and where it has the kind of device and the error.
const RAW: usize = 0x2A;
const RAW_KIND: usize = 0x28;
const RAW_ERROR: usize = 0x29;
/// WPAD's acceleration for 1 g.
const RAW_G: f32 = 100.0;

struct Reader {
    synth: Synth,
    repeat: Repeat,
    /// When, by the game's clock, it was last read.
    last_read: Option<u64>,
    newest: Status,
}

impl Reader {
    fn new() -> Reader {
        Reader { synth: Synth::core(), repeat: Repeat::default(), last_read: None, newest: Status::default() }
    }
}

static READERS: Mutex<[Option<Reader>; 2]> = Mutex::new([None, None]);
/// The first player's remote is always there; the second's, since the last read that found it.
static SECOND: AtomicBool = AtomicBool::new(false);

/// Whether `chan` has a virtual remote.
fn connected(chan: u32) -> bool {
    chan == 0 || (chan == 1 && SECOND.load(Ordering::Acquire))
}

/// Calls the game's `callback(channel, result)`, and leaves the registers as they were.
fn call_guest(c: &mut Cpu, callback: u32, chan: u32, result: u32) {
    let saved = c.save_registers();
    (c.r[3], c.r[4], c.lr) = (chan, result, 0);
    c.call_indirect(callback);
    c.restore_registers(&saved);
}

/// `WPADProbe(channel, device type)`.
extern "C" fn hle_wpad_probe(c: &mut Cpu) {
    let (chan, device) = (c.r[3], c.r[4]);
    let (kind, result) = if connected(chan) { (kpad::DEV_CORE, ERR_NONE) } else { (kpad::DEV_NONE, ERR_NO_CONTROLLER) };
    if device != 0 {
        c.mem.w32(device, kind as u32);
    }
    c.r[3] = result;
}

/// The remote of the player on `chan` as it is held now, or was in the recording that is played.
fn sample(chan: u32) -> Option<wii_input::Remote> {
    let remote = wii_orders::through(chan as usize, || match chan {
        0 => Some(wii_input::sample()),
        1 => wii_input::sample_second(),
        _ => None,
    });
    if chan == 1 && SECOND.swap(remote.is_some(), Ordering::AcqRel) != remote.is_some() {
        eprintln!("[input] second player's Wii Remote {}", if remote.is_some() { "connected" } else { "gone" });
    }
    remote
}

/// `KPADRead(channel, records, how many fit)`: the number of records, newest first.
extern "C" fn hle_kpad_read(c: &mut Cpu) {
    let (chan, records, length) = (c.r[3], c.r[4], c.r[5]);
    let Some(remote) = sample(chan) else {
        c.r[3] = 0;
        return;
    };
    let mut readers = READERS.lock().unwrap_or_else(|e| e.into_inner());
    let remote = sideways::held(c.mem, chan, remote);
    let reader = readers[chan as usize].get_or_insert_with(Reader::new);
    let now = clock::now();
    let elapsed = reader.last_read.map_or(0.0, |t| now.saturating_sub(t) as f64 / 1e9);
    reader.last_read = Some(now);
    let samples = reader.synth.read(&remote, elapsed, length as usize, &mut reader.repeat);
    if let Some(newest) = samples.first() {
        reader.newest = *newest;
    }
    for (i, record) in samples.iter().enumerate() {
        c.mem.write_bytes(records + (i * RECORD) as u32, &record.to_bytes()[..RECORD]);
    }
    c.r[3] = samples.len() as u32;
}

/// WPAD's record of the remote that KPAD tells of in `status`, without what its camera sees.
fn raw(status: &Status) -> [u8; RAW] {
    let mut record = [0; RAW];
    record[..2].copy_from_slice(&(status.hold as u16 & 0x7FFF).to_be_bytes());
    // KPAD turns the remote's own axes: its x is the remote's, the other way round, its y is up, and its z towards the player.
    let [x, y, z] = status.acc;
    for (i, pull) in [-x, -z, -y].into_iter().enumerate() {
        record[2 + 2 * i..4 + 2 * i].copy_from_slice(&((pull * RAW_G) as i16).to_be_bytes());
    }
    record[RAW_KIND] = kpad::DEV_CORE;
    record
}

/// `WPADRead(channel, record)`: the remote as it reports, which KPAD reads for the game too.
extern "C" fn hle_wpad_read(c: &mut Cpu) {
    let (chan, at) = (c.r[3], c.r[4]);
    let record = if connected(chan) {
        let readers = READERS.lock().unwrap_or_else(|e| e.into_inner());
        raw(&readers[chan as usize].as_ref().map(|reader| reader.newest).unwrap_or_default())
    } else {
        let mut none = [0; RAW];
        none[RAW_KIND] = kpad::DEV_NONE;
        none[RAW_ERROR] = ERR_NO_CONTROLLER as u8;
        none
    };
    c.mem.write_bytes(at, &record);
}

/// Whether the remote's camera is on: always, so the game does not ask the Bluetooth stack for it each frame.
extern "C" fn hle_wpad_is_dpd_enabled(c: &mut Cpu) {
    c.r[3] = connected(c.r[3]) as u32;
}

/// `WPADGetInfoAsync(channel, info, callback)`: the battery and what the remote has on.
extern "C" fn hle_wpad_get_info_async(c: &mut Cpu) {
    let (chan, info, callback) = (c.r[3], c.r[4], c.r[5]);
    if !connected(chan) {
        original(0x8060_2420, c);
        return;
    }
    if info != 0 {
        let (battery, low) = wii_input::real_battery(chan as usize).unwrap_or((4, false));
        let (battery, low) = (battery.min(4), (low || battery == 0) as u32);
        // The camera; the speaker, the extension and low battery; and who asks for a button's report.
        for (offset, value) in [(0x00, 1), (0x04, 0), (0x08, 0), (0x0C, low), (0x10, 0)] {
            c.mem.w32(info + offset, value);
        }
        c.mem.write_bytes(info + 0x14, &[battery, 0x1, 0, 0]);
    }
    if callback != 0 {
        call_guest(c, callback, chan, ERR_NONE);
    }
    c.r[3] = ERR_NONE;
}

/// `WPADControlMotor(channel, on)`.
extern "C" fn hle_wpad_control_motor(c: &mut Cpu) {
    let on = c.r[4] == 1;
    match c.r[3] {
        0 => wii_input::rumble(on),
        1 if connected(1) => wii_input::rumble_second(on),
        _ => original(0x8060_2640, c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_at_rest_reports_its_weight_and_buttons() {
        let record = raw(&Status { hold: kpad::bits::A, acc: [0.0, -1.0, 0.0], ..Status::default() });
        assert_eq!(record[..8], [0x08, 0x00, 0, 0, 0, 0, 0, 100]);
        assert_eq!((record[RAW_KIND], record[RAW_ERROR]), (kpad::DEV_CORE, 0));
    }
}
