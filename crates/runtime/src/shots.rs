//! Where the character's shots go outside the visor (`straight-shots`,
//! ADR 0021).
//!
//! Fired in third person, the original's laser is given the character's
//! heading and a mark that asks for help: the game then looks for the
//! object nearest his facing and either steers the shot to it or turns
//! him towards it. This takes the help away and gives the shot a little
//! scatter instead, more the faster he moves.
//!
//! Addresses are the reference build's; see `docs/CODE-DISCOVERY.md`.

use crate::{Machine, Stop};

/// In the function that fires (`0x434990`): the three instructions that
/// set a third-person shot's elevation (`ebx` = 0), the mark that asks for
/// help (`ebp` = 1) and its direction (`esi`, the heading of the character
/// `edx` points to); and the instruction after them.
pub const SHOT_AIMED: u32 = 0x0043_4BEA;
pub const SHOT_AIMED_DONE: u32 = 0x0043_4BF5;
/// The character's heading, from his start; 4096 to the turn.
const HEADING: u32 = 0x0E;
/// His speed forwards and sideways; 960 running.
const SPEEDS: [u32; 2] = [0x0052_F374, 0x0052_F378];
const RUNNING: i32 = 960;
/// How far from straight a shot may go, standing and running, in the
/// game's unit of angle: about two thirds of a degree, and about four.
const SCATTER_STANDING: i32 = 8;
const SCATTER_RUNNING: i32 = 48;

/// The next number of the scatter's own sequence: the same every run, so
/// that a recording replays, and none of the game's own random numbers
/// is taken.
fn next(state: &mut u32) -> u32 {
    // Marsaglia's xorshift, 32 bits.
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// A number between `-most` and `most`, more often near 0.
fn scatter(state: &mut u32, most: i32) -> i32 {
    let span = most as u32 + 1;
    (next(state) % span) as i32 - (next(state) % span) as i32
}

/// In place of the three instructions that aim a shot fired outside the
/// visor: straight along the character's heading, without the game's help,
/// off by a little that grows with his speed.
pub fn aim_shot(m: &mut Machine) -> Result<(), Stop> {
    let character = m.cpu.regs[2];
    let heading = m.game_half(character + HEADING)? as u16 as i16 as i32;
    let mut speed = 0;
    for at in SPEEDS {
        speed = speed.max((m.game_word(at)? as i32).abs());
    }
    let most = SCATTER_STANDING + (SCATTER_RUNNING - SCATTER_STANDING) * speed.min(RUNNING) / RUNNING;
    let state = &mut m.os.scatter;
    let (sideways, up) = (scatter(state, most), scatter(state, most));
    m.cpu.regs[6] = (heading + sideways) as u32;
    m.cpu.regs[3] = up as u32;
    m.cpu.regs[5] = 0;
    m.cpu.instructions += 3;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scatter_stays_within_its_bounds_and_is_the_same_every_run() {
        let (mut first, mut second) = (0x2F6E_2B1, 0x2F6E_2B1);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..1000 {
            let off = scatter(&mut first, 8);
            assert!((-8..=8).contains(&off));
            assert_eq!(off, scatter(&mut second, 8));
            seen.insert(off);
        }
        // Every amount turns up, the small ones most.
        assert_eq!(seen.len(), 17);
    }
}
