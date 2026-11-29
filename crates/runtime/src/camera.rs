//! The game's camera, turned by the player as well (ADR 0021).
//!
//! The game's camera goes around the character on a sphere: an angle
//! sideways, an elevation and a distance. Each frame its function decides
//! the two angles (the "active" camera turns behind the character, both
//! swing away from walls and come back to a rest elevation) and then
//! places the camera from them, eased, out of walls, turned to the
//! character. The player's turn is added to the angles before the game
//! decides, and what he set is put back where the game would undo it:
//! everything else is the game's own.

use crate::{Machine, Stop};

/// In the function of the camera that follows (`0x4045E0`): where it has
/// eased the distance and starts deciding the angles, and the tail all its
/// branches arrive at, which places the camera from them.
pub const ANGLES_DECIDED: u32 = 0x0040_46CE;
pub const CAMERA_PLACED: u32 = 0x0040_53B1;
/// The tail's second instruction.
pub const CAMERA_PLACED_FROM: u32 = 0x0040_53B5;
/// The stretch's second instruction, and what its first loads into `eax`.
pub const ANGLES_DECIDED_BY_THE_GAME: u32 = 0x0040_46D3;
const SPEED_SIDEWAYS: u32 = 0x0052_F368;

/// The game's time step of the frame.
const STEP: u32 = 0x0052_F2D4;
/// The camera's own numbers, from the start of its structure.
const YAW: u32 = 0x28;
const ELEVATION: u32 = 0x2E;

/// The player's view goes from looking steeply up to looking down from
/// almost straight above (1024 is a quarter turn). The camera itself goes
/// no lower than a little above the ground the character stands on: at
/// its rest it is 256 units above the height it looks at, and 1200 away.
/// Below that the view is tilted instead, upwards past the character: the
/// camera stays where it is and no longer looks straight at him. (The
/// original's own camera stays within -0x200 and 0x300 and always looks
/// at the character.)
const VIEW_LOWEST: i32 = -0x300;
const CAMERA_LOWEST: i32 = -0x60;
const HIGHEST: i32 = 0x380;
/// The camera's rotation about the axis across the view, 4096 to the turn.
const ROTATION_UP_AND_DOWN: u32 = 0x20;
/// Which way that rotation goes when the view is tilted up.
const TILT_UP: i32 = -1;
/// The `ret` of the follower's function, and its camera.
pub const CAMERA_FOLLOWED: u32 = 0x0040_5825;
const FOLLOWER: u32 = 0x0052_F3A0;

/// In place of the `ret` of the follower's function: the view is tilted
/// up by what the player asked for beyond the lowest place of the camera.
/// The tilt is taken off again before the function next runs, which eases
/// this rotation from its own last value.
pub fn tilt_view(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.instructions += 1;
    let tilt = m.os.controls.tilt;
    if tilt != 0 {
        let rotation = m.game_half(FOLLOWER + ROTATION_UP_AND_DOWN)? as i32;
        m.set_game_half(FOLLOWER + ROTATION_UP_AND_DOWN, (rotation + TILT_UP * tilt) as u32 & 0xFFF)?;
        m.os.controls.tilt_applied = TILT_UP * tilt;
    }
    Ok(())
}

/// In the visor's function (`0x4038E0`): where every path arrives with the
/// two rates it turns the aim by, and the instruction after the two this
/// stands for.
pub const VISOR_TURNS: u32 = 0x0040_3FC1;
pub const VISOR_TURNED: u32 = 0x0040_3FC6;
/// Where the character faces: the visor looks that way.
const HEADING: u32 = 0x0052_F30E;
/// In the visor the camera's wanted place holds the aim's elevation
/// instead, 0 for level; a quarter turn more, it is kept within these.
const AIM_ELEVATION: u32 = 0x0C;
const AIM_LIMITS: (i32, i32) = (0xC8, 0x720);

/// A joypad's second stick at rest: the game's own measure for its first.
const STICK_AT_REST: i32 = 0x1800;

/// What the player turns the view by in this frame, sideways and up or
/// down, as angles: the mouse's movement, and a joypad's second stick
/// held for the frame's time step.
fn player_turn(m: &mut Machine, step: i32) -> [i32; 2] {
    let motion = m.os.input.frame_motion;
    let stick = m.os.input.pad.map_or([0; 2], |pad| [pad.axes[3] as i32, pad.axes[4] as i32]);
    let controls = &mut m.os.controls;
    let mut turned = [0; 2];
    for axis in 0..2 {
        // Past its rest the stick turns in proportion, up to its rate.
        let pushed = stick[axis].signum() * (stick[axis].abs() - STICK_AT_REST).max(0);
        let by_stick = pushed * controls.stick_turn[axis] * step / (0x8000 - STICK_AT_REST);
        let parts = motion[axis] * controls.turn[axis] + by_stick + controls.turn_left_over[axis];
        turned[axis] = parts.div_euclid(256);
        controls.turn_left_over[axis] = parts.rem_euclid(256);
    }
    if controls.inverted {
        turned[1] = -turned[1];
    }
    turned
}

/// In the visor's function, where the visor is entered: the stretch that
/// sets the view to where the character faces and level, and the
/// instruction after it.
pub const VISOR_ENTERED: u32 = 0x0040_3934;
pub const VISOR_VIEW_SET: u32 = 0x0040_3945;
/// The heading the character is turning to.
const HEADING_WANTED: u32 = 0x0052_F348;
/// The camera's rotation about the upright axis.
const ROTATION_SIDEWAYS: u32 = 0x22;

/// In place of the stretch that sets the visor's view on entering it
/// (`esi` holds the camera, `edi` is 0): the view stays the one the camera
/// had. The original turns the view to where the character faces and
/// level; here the character is turned to where the camera looked, and
/// the aim starts at the camera's own tilt, within the visor's limits.
pub fn enter_visor(m: &mut Machine) -> Result<(), Stop> {
    let camera = m.cpu.regs[6];
    // The camera stands behind its angle sideways and looks along it.
    let yaw = m.game_half(camera + YAW)? & 0xFFF;
    let tilt = m.game_half(camera + ROTATION_UP_AND_DOWN)? as i32 & 0xFFF;
    let tilt = if tilt >= 0x800 { tilt - 0x1000 } else { tilt };
    let aim = (tilt + 0x400).clamp(AIM_LIMITS.0, AIM_LIMITS.1) - 0x400;
    m.set_game_half(HEADING, yaw)?;
    m.set_game_half(HEADING_WANTED, yaw)?;
    m.set_game_half(camera + ROTATION_SIDEWAYS, yaw)?;
    m.set_game_word(camera + AIM_ELEVATION, aim as u32 & 0xFFF)?;
    // The view was the follower's, with any tilt of the player's in it:
    // it is the visor's from here.
    m.os.controls.tilt_applied = 0;
    m.cpu.regs[0] = m.cpu.regs[0] & !0xFFFF | yaw;
    m.cpu.instructions += 4;
    Ok(())
}

/// In place of two instructions of the visor, where it is about to turn
/// the aim by its two rates: the mouse's movement turns it first, straight
/// and not through the rates. `ebp` holds the camera, `ebx` the time step,
/// `esi` the rate sideways; it leaves their product in `eax`, as the two
/// instructions do.
pub fn aim_visor(m: &mut Machine) -> Result<(), Stop> {
    let camera = m.cpu.regs[5];
    // The visor turns the camera itself: no tilt of the follower's is in it.
    m.os.controls.tilt_applied = 0;
    let step = m.cpu.regs[3] as i32;
    let [sideways, down] = player_turn(m, step);
    if sideways != 0 {
        let heading = m.game_half(HEADING)? as i32;
        m.set_game_half(HEADING, (heading + sideways) as u32 & 0xFFF)?;
    }
    if down != 0 {
        let elevation = (m.game_word(camera + AIM_ELEVATION)? as i32 + 0x400) & 0xFFF;
        let elevation = (elevation + down * VISOR_DOWN).clamp(AIM_LIMITS.0, AIM_LIMITS.1);
        m.set_game_word(camera + AIM_ELEVATION, (elevation - 0x400) as u32 & 0xFFF)?;
    }
    m.cpu.regs[0] = m.cpu.regs[3].wrapping_mul(m.cpu.regs[6]);
    m.cpu.instructions += 2;
    Ok(())
}

/// Which way the aim's elevation goes when the mouse moves down.
const VISOR_DOWN: i32 = 1;

/// How long after the player last turned the camera the "active" camera
/// leaves it where he put it, in sixtieths of a second, before it goes
/// back behind the character as it does by itself.
const LEFT_ALONE: i32 = 90;
/// The game's options: this bit is the "active" camera, which turns
/// behind the character by itself.
const OPTIONS: u32 = 0x0052_F0CC;
const CAMERA_TURNS_BY_ITSELF: u32 = 0x40;
/// How long the character has stood still: the active camera turns behind
/// him once it has been a while.
const STOOD_STILL: u32 = 0x0050_A534;

/// In place of the first instruction of the stretch that decides the
/// camera's two angles (`esi` holds the camera): the player's turn of this
/// frame is added to them first, and then the game decides as it always
/// does, with its own camera chosen in the pause menu, its swinging away
/// from walls and its easing.
pub fn turn_camera(m: &mut Machine) -> Result<(), Stop> {
    let camera = m.cpu.regs[6];
    let step = m.game_word(STEP)? as i32;
    // The tilt given to the view at the end of the last frame comes off,
    // so that the game eases the rotation from its own value.
    let applied = std::mem::take(&mut m.os.controls.tilt_applied);
    if applied != 0 {
        let rotation = m.game_half(camera + ROTATION_UP_AND_DOWN)? as i32;
        m.set_game_half(camera + ROTATION_UP_AND_DOWN, (rotation - applied) as u32 & 0xFFF)?;
    }
    let turned = player_turn(m, step);
    let found = m.game_half(camera + ELEVATION)? as u16 as i16 as i32;
    let active = m.memory.read(OPTIONS, 1).unwrap_or(0) & CAMERA_TURNS_BY_ITSELF != 0;
    let controls = &mut m.os.controls;
    if turned != [0, 0] {
        controls.left_alone = LEFT_ALONE;
    } else {
        controls.left_alone = (controls.left_alone - step).max(0);
    }
    // The view up and down the player has set is kept: for good by the
    // camera that does not turn by itself, and by the other until it has
    // been left alone for a while. A view not set is the game's own.
    if turned[1] != 0 {
        let from = controls.view.unwrap_or(found);
        controls.view = Some((from + turned[1]).clamp(VIEW_LOWEST, HIGHEST));
    } else if active && controls.left_alone == 0 {
        controls.view = None;
    }
    controls.tilt = 0;
    let turning = controls.left_alone > 0;
    let view = controls.view;
    if turned[0] != 0 {
        let yaw = (m.game_half(camera + YAW)? as i32 + turned[0]) & 0xFFF;
        m.set_game_half(camera + YAW, yaw as u32)?;
    }
    if let Some(view) = view {
        m.set_game_half(camera + ELEVATION, view.max(CAMERA_LOWEST) as u32 & 0xFFFF)?;
    }
    m.os.controls.yaw_put = m.game_half(camera + YAW)?;
    // The game counts how long the character has stood still before its
    // active camera turns behind him: the player turning the camera
    // starts that count again, as the camera's own two actions do.
    if turning {
        m.set_game_word(STOOD_STILL, 0)?;
    }
    // The instruction this stands for.
    m.cpu.regs[0] = m.game_word(SPEED_SIDEWAYS)?;
    m.cpu.instructions += 1;
    Ok(())
}

/// In place of the first instruction of the tail that places the camera
/// from its two angles (it loads the elevation into `edx`): what the
/// player has set is put back over what the game decided in between — the
/// view up and down while it is kept, and, for the camera that turns by
/// itself, the angle sideways while the player is turning it or has just
/// done.
pub fn keep_camera(m: &mut Machine) -> Result<(), Stop> {
    let camera = m.cpu.regs[6];
    let active = m.memory.read(OPTIONS, 1).unwrap_or(0) & CAMERA_TURNS_BY_ITSELF != 0;
    let controls = &mut m.os.controls;
    let (view, yaw, turning) = (controls.view, controls.yaw_put, controls.left_alone > 0);
    if let Some(view) = view {
        let elevation = view.max(CAMERA_LOWEST);
        controls.tilt = elevation - view;
        m.set_game_half(camera + ELEVATION, elevation as u32 & 0xFFFF)?;
    }
    if active && turning {
        m.set_game_half(camera + YAW, yaw)?;
    }
    m.cpu.regs[2] = m.game_half(camera + ELEVATION)? as u16 as i16 as i32 as u32;
    m.cpu.instructions += 1;
    Ok(())
}
