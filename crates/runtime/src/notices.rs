//! The two notices shown when the game starts, on trademarks and on its
//! rating (`brief-notices`).
//!
//! The function that shows one (`0x438520`) keeps it for 600 sixtieths of
//! a second, the fades in and out included, and lets a press of jump,
//! fire, spin or cancel end it early with the same fade to black once
//! fewer than 300 are left: after five seconds. (All 600 when the word at
//! `0x72EFD8` is set, that is from the start.) This makes the wait one
//! second.
//!
//! Addresses are the reference build's; see `docs/CODE-DISCOVERY.md`.

use crate::{Machine, Stop};

/// In the function that shows a notice: the four instructions that work
/// out, in `edi`, how much of the notice's time must be left at most for
/// a press to end it (`di` holds the word that says "from the start");
/// and the instruction after them.
pub const WAIT_SET: u32 = 0x0043_8597;
pub const WAIT_SET_DONE: u32 = 0x0043_85A8;
/// How long a notice stays, and how long it must have been there before a
/// press ends it, in sixtieths of a second.
const STAYS: u32 = 600;
const WAIT: u32 = 60;

/// In place of those four instructions: a press ends the notice once it
/// has been shown for a second.
pub fn set_wait(m: &mut Machine) -> Result<(), Stop> {
    let from_the_start = m.cpu.regs[7] & 0xFFFF != 0;
    m.cpu.regs[7] = if from_the_start { STAYS } else { STAYS - WAIT };
    m.cpu.instructions += 4;
    Ok(())
}
