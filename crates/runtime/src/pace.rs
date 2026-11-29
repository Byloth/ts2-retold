//! The pace of the game's frames (`thirty-frames`, ADR 0023).
//!
//! At the end of a frame the game measures how long the frame took, in
//! sixtieths of a second rounded up, takes that as the time step of the
//! next frame (between 1 and 4), and waits out the rest of it. So its
//! frames last one, two, three or four sixtieths, by how long its own work
//! takes on the machine, and the rate it shows goes from 60 a second down
//! to 15, changing as the work does.
//!
//! Addresses are the reference build's; see `docs/CODE-DISCOVERY.md`.

use crate::{Machine, Stop};

/// In the function that sets the time step (`0x490860`): where it keeps
/// the step (in `ecx`) from being less than one, and the instruction
/// after that stretch.
pub const STEP_KEPT_ABOVE: u32 = 0x0049_090E;
pub const STEP_SET: u32 = 0x0049_091E;
/// The time step of the frame, in sixtieths of a second.
const STEP: u32 = 0x0052_F2D4;
/// Two sixtieths: thirty frames a second.
const LEAST_STEP: u32 = 2;

/// In place of the stretch that keeps the time step from being less than
/// one: it is kept from being less than two. A frame then never lasts
/// less than a thirtieth of a second, whatever the speed of the machine,
/// and as long as the game's work fits in that the rate is a steady
/// thirty.
pub fn keep_step_above(m: &mut Machine) -> Result<(), Stop> {
    if (m.cpu.regs[1] as i32) < LEAST_STEP as i32 {
        m.cpu.regs[1] = LEAST_STEP;
        m.set_game_word(STEP, LEAST_STEP)?;
        m.cpu.instructions += 2;
    }
    m.cpu.instructions += 2;
    Ok(())
}
