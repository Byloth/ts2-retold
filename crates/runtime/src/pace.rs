//! The pace of the game's frames (`steady-pace` and `thirty-frames`, ADR 0023).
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

/// In the same function: the stretch that works the time step out from
/// the milliseconds the frame took (in `edi`), into `ecx` and the game's
/// variable, and the instruction after it.
pub const STEP_WORKED_OUT: u32 = 0x0049_08A6;
pub const STEP_WORKED: u32 = 0x0049_08F4;

/// In place of the stretch that works the time step out: the nearest
/// whole number of sixtieths to the time the frame took.
///
/// The original takes the sixtieths in the whole milliseconds it measured
/// and adds one unless they come out exactly: a frame that waited for the
/// screen's next picture lasts 16 or 17 milliseconds by the clock, and at
/// 17 the step is two sixtieths, held for a second after. On a machine
/// fast enough for sixty frames the original so wavers between sixty and
/// thirty. With the nearest number a frame of one picture of the screen
/// is one sixtieth, and the pace is steady.
pub fn work_step_out(m: &mut Machine) -> Result<(), Stop> {
    let took = m.cpu.regs[7] as i32;
    let step = ((took.max(0) as i64 * 60 + 500) / 1000) as u32;
    m.cpu.regs[1] = step;
    m.set_game_word(STEP, step)?;
    m.cpu.instructions += 25;
    Ok(())
}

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
