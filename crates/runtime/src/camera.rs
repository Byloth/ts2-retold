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

/// In the visor's function, the three places that read the directions of
/// the character's pad word, to turn the aim by them and to let go of a
/// target: two loads of the word's low byte with the instruction after
/// each, and a test with the two places it goes on at.
pub const VISOR_TURN_READ: u32 = 0x0040_3C70;
pub const VISOR_TURN_READ_DONE: u32 = 0x0040_3C76;
pub const VISOR_TILT_READ: u32 = 0x0040_3CE6;
pub const VISOR_TILT_READ_DONE: u32 = 0x0040_3CEB;
pub const VISOR_TARGET_KEPT: u32 = 0x0040_3D71;
pub const VISOR_TARGET_KEPT_ON: u32 = 0x0040_3DB8;
/// In the character's update, the visor's branch: the instruction that
/// says "no push forwards or backwards" (`edi` = 0), before the call
/// that prepares the movement; the instruction after it.
pub const VISOR_STANDS: u32 = 0x0043_698B;
pub const VISOR_STANDS_DONE: u32 = 0x0043_698D;
/// The character's pad word, and its bits for the four directions.
const PAD: u32 = 0x0052_AD88;
const DIRECTIONS: u32 = 0xF0;
const FORWARDS: u32 = 0x10;
const RIGHT: u32 = 0x20;
const BACKWARDS: u32 = 0x40;
const LEFT: u32 = 0x80;
/// The character's velocity in the world, along x and along z.
const VELOCITY: [u32; 2] = [0x0052_F368, 0x0052_F370];
/// Sines, 16 bits each, 4096 to the turn, 16384 for one.
const SINES: u32 = 0x004F_E788;
/// How fast the character goes while aiming, in 256ths of his speed.
const AIMING_PACE: i32 = 128;
/// The movement's numbers the update keeps on its stack, from `esp` at
/// the instruction replaced: the friction sideways, the friction and the
/// push forwards, the top speed.
const FRICTION_SIDEWAYS: u32 = 0x1C;
const FRICTION_FORWARDS: u32 = 0x20;
const PUSH_FORWARDS: u32 = 0x24;
const TOP_SPEED: u32 = 0x2C;

/// The pad word's low byte without its directions: in the visor they walk
/// the character and do not turn the aim.
fn pad_without_directions(m: &mut Machine) -> Result<u32, Stop> {
    Ok(m.game_half(PAD)? & 0xFF & !DIRECTIONS)
}

/// In place of the load of the pad word's low byte into `dl`, where the
/// visor turns the aim sideways by the directions.
pub fn visor_turn_read(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.regs[2] = m.cpu.regs[2] & !0xFF | pad_without_directions(m)?;
    m.cpu.instructions += 1;
    Ok(())
}

/// The same into `al`, where the visor turns the aim up and down.
pub fn visor_tilt_read(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.regs[0] = m.cpu.regs[0] & !0xFF | pad_without_directions(m)?;
    m.cpu.instructions += 1;
    Ok(())
}

/// In place of the test that lets go of a target when a direction is
/// held: walking does not let go of it.
pub fn visor_keeps_target(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.instructions += 2;
    Ok(())
}

/// In place of the instruction that keeps the character from being
/// pushed while he aims: the directions walk him, at half his pace, where
/// the view looks. Forwards and backwards are the game's own push along
/// his heading, which in the visor is the view; sideways the same push is
/// given across it, with the friction the game has forwards instead of
/// the stronger one it has sideways.
pub fn walk_in_visor(m: &mut Machine) -> Result<(), Stop> {
    let esp = m.cpu.regs[4];
    let pad = m.game_half(PAD)?;
    let along = (pad & FORWARDS != 0) as i32 - (pad & BACKWARDS != 0) as i32;
    let across = (pad & RIGHT != 0) as i32 - (pad & LEFT != 0) as i32;
    m.cpu.regs[7] = along as u32;
    if along != 0 || across != 0 {
        let top = m.game_word(esp + TOP_SPEED)? as i32 * AIMING_PACE / 256;
        m.set_game_word(esp + TOP_SPEED, top as u32)?;
    }
    if across != 0 {
        let friction = m.game_word(esp + FRICTION_FORWARDS)?;
        let push = (m.game_word(esp + PUSH_FORWARDS)? as i32 + friction as i32) * across * SIDEWAYS;
        m.set_game_word(esp + FRICTION_SIDEWAYS, friction)?;
        let heading = m.game_half(HEADING)? & 0xFFF;
        let sine = |m: &mut Machine, angle: u32| -> Result<i32, Stop> {
            Ok(m.game_half(SINES + 2 * (angle & 0xFFF))? as u16 as i16 as i32)
        };
        // Across the heading: a quarter turn from it.
        let (x, z) = (sine(m, heading + 0x400)?, -sine(m, heading)?);
        for (at, part) in VELOCITY.into_iter().zip([x, z]) {
            let velocity = m.game_word(at)? as i32 + ((push * part) >> 14);
            m.set_game_word(at, velocity as u32)?;
        }
    }
    m.cpu.instructions += 1;
    Ok(())
}

/// Which way across the heading the right is.
const SIDEWAYS: i32 = 1;

/// In the character's update (`0x436220`), where a new press of the
/// visor's action is taken: the stretch that tests the character's state
/// and enters the visor, and the instruction after it.
pub const VISOR_ASKED: u32 = 0x0043_6872;
pub const VISOR_ASKED_DONE: u32 = 0x0043_68AF;
/// The character's state, a bit for each thing he is doing: 1 on the
/// ground, 0x80 firing, 0x100 in the visor; the others (a pole, a long
/// fall or the stun of landing, a stomp, sliding ground...) keep the
/// visor out.
const STATE: u32 = 0x0053_C828;
const STATE_ALLOWS_VISOR: u32 = 0x1 | 0x80;
const STATE_VISOR: u32 = 0x100;
/// The character's flags: 0x100 while he is under water.
const CHARACTER_FLAGS: u32 = 0x0052_F340;
const UNDER_WATER: u32 = 0x100;
/// The high byte of the last frame's pad word: the visor's action is
/// marked there as seen.
const PAD_BEFORE_HIGH: u32 = 0x0052_F2FF;
/// The view: 3 asks for the visor.
const VIEW: u32 = 0x0050_A13C;
/// Cleared by the original on entering; what it is, is not known.
const CLEARED_ON_ENTERING: u32 = 0x0053_C83C;

/// In place of the stretch that enters the visor: it is entered on the
/// ground or in the air, walking or standing, and the character keeps the
/// speed he has. The original enters it only on the ground and stops him
/// there. Under water, on a pole and in the other states that keep it out
/// it stays out: the visor's view assumes an upright character.
pub fn ask_for_visor(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.instructions += 4;
    if !visor_allowed(m)? {
        return Ok(());
    }
    let seen = m.memory.read(PAD_BEFORE_HIGH, 1).unwrap_or(0);
    let _ = m.memory.write(PAD_BEFORE_HIGH, 1, seen | 4);
    enter_the_visor(m)?;
    if m.os.mods.is_enabled(crate::mods::VISOR_PASSAGE) {
        m.video.dissolve(PASSAGE_PICTURES);
    }
    m.cpu.instructions += 6;
    Ok(())
}

/// Whether the character's state lets the visor in.
fn visor_allowed(m: &mut Machine) -> Result<bool, Stop> {
    let state = m.game_word(STATE)?;
    let under_water = m.game_half(CHARACTER_FLAGS)? & UNDER_WATER != 0;
    Ok(state & 0xF_FFFF & !STATE_ALLOWS_VISOR == 0 && !under_water)
}

/// What the original does on entering the visor, but for stopping the
/// character.
fn enter_the_visor(m: &mut Machine) -> Result<(), Stop> {
    let state = m.game_word(STATE)?;
    m.set_game_word(VIEW, 3)?;
    m.set_game_word(STATE, state | STATE_VISOR)?;
    m.set_game_word(CLEARED_ON_ENTERING, 0)
}

/// Going between the third person and the visor (`visor-passage`): the
/// picture of the view left dissolves into the pictures of the view
/// entered, over this many of them (a fifth of a second at sixty).
const PASSAGE_PICTURES: u32 = 12;
/// The sound the original makes on leaving the visor, and the function
/// that makes a sound at a place.
const SOUND: u32 = 0x0049_E660;
const SOUND_OF_LEAVING: u32 = 0x2B;
const CHARACTER: u32 = 0x0052_F300;
/// In the visor's function, the stretch that leaves the visor on a new
/// press of its action (`eax` holds the view), and the instruction after.
pub const VISOR_LEFT: u32 = 0x0040_4515;
pub const VISOR_LEFT_DONE: u32 = 0x0040_4538;

/// In place of the stretch that leaves the visor (`eax` holds the view,
/// 4 in the visor): what the original does, and the view left dissolves
/// into the one that follows.
pub fn leave_visor(m: &mut Machine) -> Result<(), Stop> {
    m.cpu.instructions += 2;
    if m.cpu.regs[0] != 4 {
        return Ok(());
    }
    m.set_game_word(VIEW, 5)?;
    let esp = m.cpu.regs[4];
    m.call_guest_c(SOUND, &[SOUND_OF_LEAVING, CHARACTER])?;
    m.cpu.regs[4] = esp;
    m.cpu.regs[0] = 5;
    m.video.dissolve(PASSAGE_PICTURES);
    m.cpu.instructions += 6;
    Ok(())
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

/// The visor's view sways a little (`visor-sway`): up and down slowly
/// with the character's breath while he stands, and with his steps, more
/// and quicker, while he walks. How far, in the units of place (32 to a
/// unit of distance), and how many units of angle (4096 a turn) the sway
/// goes round in a sixtieth of a second.
const BREATH: (i32, i32) = (40, 18);
const STEPS: (i32, i32) = (150, 110);
/// The view leans sideways with the steps, by this many units of angle.
const LEAN: i32 = 10;
/// His speed forwards and sideways; 960 running.
const SPEEDS: [u32; 2] = [0x0052_F374, 0x0052_F378];
const RUNNING: i32 = 960;
/// The camera's height (y, downwards) and its rotation about the view.
const HEIGHT: u32 = 0x04;
const ROTATION_ABOUT_VIEW: u32 = 0x24;

/// Moves the visor's camera by the sway of this frame. The sines are the
/// game's own table, so that a recording replays on any computer.
fn sway_view(m: &mut Machine, camera: u32, step: i32) -> Result<(), Stop> {
    if !m.os.mods.is_enabled(crate::mods::VISOR_SWAY) {
        return Ok(());
    }
    let mut speed = 0;
    for at in SPEEDS {
        speed = speed.max((m.game_word(at)? as i32).abs());
    }
    let walking = speed.min(RUNNING);
    // From the breath's measure to the steps', by how fast he goes.
    let between = |still: i32, stepping: i32| still + (stepping - still) * walking / RUNNING;
    let controls = &mut m.os.controls;
    controls.sway = (controls.sway + between(BREATH.1, STEPS.1) * step) & 0xFFF;
    let phase = controls.sway as u32;
    let sine = |m: &mut Machine, angle: u32| -> Result<i32, Stop> {
        Ok(m.game_half(SINES + 2 * (angle & 0xFFF))? as u16 as i16 as i32)
    };
    let up_and_down = (sine(m, phase)? * between(BREATH.0, STEPS.0)) >> 14;
    let height = m.game_word(camera + HEIGHT)? as i32 + up_and_down;
    m.set_game_word(camera + HEIGHT, height as u32)?;
    // A step is half a sway: the lean goes one way and back in two.
    let lean = (sine(m, phase / 2)? * LEAN * walking / RUNNING) >> 14;
    m.set_game_half(camera + ROTATION_ABOUT_VIEW, lean as u32 & 0xFFF)?;
    m.os.controls.leaned = true;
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
    // Nor does the view the player had set before the visor outlast it:
    // he has looked elsewhere since, and on leaving the camera goes to
    // its own place behind the character, as the game has it.
    m.os.controls.view = None;
    m.os.controls.left_alone = 0;
    let step = m.cpu.regs[3] as i32;
    sway_view(m, camera, step)?;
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
/// The elevation the game's camera rests at, and how fast a view the
/// player set goes back to it, in units of angle a sixtieth of a second.
const REST: i32 = 0x40;
const GOING_BACK: i32 = 12;
/// How quickly the camera comes to where it is wanted while the player
/// turns it: the game moves it a part of the way each sixtieth of a
/// second, one in half this number (16 by itself, an eighth of the way).
const EASING: u32 = 0x0052_AD98;
const EASING_OF_THE_GAME: u32 = 0x10;
const EASING_WHILE_TURNED: u32 = 4;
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
    // A lean the visor's sway left in the camera is taken out: the camera
    // that follows does not lean, and does not set this itself.
    if std::mem::take(&mut m.os.controls.leaned) {
        m.set_game_half(camera + ROTATION_ABOUT_VIEW, 0)?;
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
    } else if let (true, 0, Some(view)) = (active, controls.left_alone, controls.view) {
        // Left alone, the camera that turns by itself goes back to its own
        // height: the view kept is brought there little by little, and
        // given back to the game once it is there.
        let back = (view + GOING_BACK * step).min(REST);
        controls.view = (back < REST).then_some(back);
        if view > REST {
            controls.view = None;
        }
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
    // While the player turns the camera it comes to its place quickly:
    // half of the way each sixtieth of a second, where the game's own
    // easing, an eighth, feels slow under the hand. Left alone it eases
    // as the game has it.
    let easing = m.game_word(EASING)?;
    if turning && easing <= EASING_OF_THE_GAME {
        m.set_game_word(EASING, EASING_WHILE_TURNED)?;
    } else if !turning && easing < EASING_OF_THE_GAME {
        m.set_game_word(EASING, EASING_OF_THE_GAME)?;
    }
    m.cpu.regs[2] = m.game_half(camera + ELEVATION)? as u16 as i16 as i32 as u32;
    m.cpu.instructions += 1;
    Ok(())
}
