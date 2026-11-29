//! What the runtime knows about the inside of the game executable: the
//! functions its modifications replace and the data those touch.
//!
//! The addresses are those of build `pc-1999-10-29` (see
//! `andy_recomp::builds`), each documented with how it was established.
//! Another build of the game has the same things at other addresses;
//! [`Addresses`] can be translated for it (`andy_recomp::pairing`).

use andy_cpu::interp::Fault;

use crate::mods::{
    BRIEF_NOTICES, DRAW_DISTANCE, FAR_ENEMIES, MENU_ARROWS_BY_TEXT, MOUSE_CONTROLS, NAMED_KEYS, ONE_TYPEFACE,
    ORBIT_CAMERA, RETURN_ACCEPTS, SKIP_MODE_SELECT, STEADY_PACE, STRAIGHT_SHOTS, THIRTY_FRAMES,
    VISOR_ANYWHERE, VISOR_KEEPS_VIEW, VISOR_PASSAGE, WALK_IN_VISOR, WALKING_KEYS,
};
use crate::{Machine, Stop};

/// A function of the game that a modification replaces with native code.
///
/// The original is never executed: when control reaches its address the
/// native function runs instead and returns to the caller. A recompiled
/// build simply leaves the original out.
pub struct Replacement {
    /// The modification this replacement belongs to (see `crate::mods`).
    pub modification: &'static str,
    /// Where the function is, among the addresses of the build.
    pub address: fn(&Addresses) -> u32,
    pub name: &'static str,
    /// Bytes of arguments the original removes from the stack on return.
    pub callee_pops: u32,
    /// For a stretch of code inside a function instead of a whole
    /// function: where the game goes on after it. The native code leaves
    /// the registers and the stack as the stretch would.
    pub resume: Option<u32>,
    /// Other places the game may go on at after a stretch, which the
    /// native code then says itself ([`Machine::resume_at`]).
    pub also_resumes: &'static [u32],
    /// Whether it is written against the reference build's code and data
    /// and so cannot serve another build run as it is.
    pub reference_only: bool,
    /// Performs the function's effects, register results included.
    pub function: fn(&mut Machine) -> Result<(), Stop>,
}

/// The addresses of the reference build's code at which a replacement
/// starts or the game's code is taken up again after one: places control
/// arrives at from the runtime, which code compiled from the game must
/// be cut at (`andy_recomp::blocks`).
pub fn replacement_points() -> Vec<u32> {
    let points = REPLACEMENTS.iter().flat_map(|replacement| {
        let fixed = [Some((replacement.address)(&Addresses::REFERENCE)), replacement.resume];
        fixed.into_iter().flatten().chain(replacement.also_resumes.iter().copied())
    });
    points.collect()
}

/// The replacement of a `push` of a text that names an action
/// (`crate::names::PLACES`).
macro_rules! named_text {
    ($site:expr) => {
        Replacement {
            modification: NAMED_KEYS,
            address: |_| $site,
            name: "a text that names an action, taken to be drawn",
            callee_pops: 0,
            resume: Some($site + crate::names::PUSH_LENGTH),
            also_resumes: &[],
            reference_only: true,
            function: crate::names::take_text,
        }
    };
}

pub static REPLACEMENTS: &[Replacement] = &[
    named_text!(0x0043_7695),
    named_text!(0x0043_775F),
    named_text!(0x0049_CBBA),
    named_text!(0x0043_80AD),
    named_text!(0x0043_9FEB),
    named_text!(0x0043_AAA4),
    named_text!(0x0043_A249),
    named_text!(0x0049_BEF9),
    named_text!(0x0049_C198),
    named_text!(0x0049_C1A7),
    Replacement {
        modification: NAMED_KEYS,
        address: |_| crate::names::BOXED_HINTS[0].site,
        name: "the pause menu's hint",
        callee_pops: 0,
        resume: Some(crate::names::BOXED_HINTS[0].next),
        also_resumes: &[],
        reference_only: true,
        function: crate::names::draw_boxed_hint,
    },
    Replacement {
        modification: NAMED_KEYS,
        address: |_| crate::names::BOXED_HINTS[1].site,
        name: "the token prompt's hint",
        callee_pops: 0,
        resume: Some(crate::names::BOXED_HINTS[1].next),
        also_resumes: &[],
        reference_only: true,
        function: crate::names::draw_boxed_hint,
    },
    Replacement {
        modification: NAMED_KEYS,
        address: |_| crate::names::CONTINUE_DRAWN,
        name: "the dialogue box's \"press jump to continue\"",
        callee_pops: 0,
        resume: Some(crate::names::CONTINUE_DRAWN_NEXT),
        also_resumes: &[],
        reference_only: true,
        function: crate::names::draw_continue,
    },
    Replacement {
        modification: NAMED_KEYS,
        address: |_| crate::names::WRAP,
        name: "a dialogue's text, taken to be laid out",
        callee_pops: 0,
        resume: Some(crate::names::WRAP_BODY),
        also_resumes: &[],
        reference_only: true,
        function: crate::names::wrap_named,
    },
    Replacement {
        modification: VISOR_PASSAGE,
        address: |_| crate::camera::VISOR_LEFT,
        name: "leaving the visor",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_LEFT_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::leave_visor,
    },
    Replacement {
        modification: STRAIGHT_SHOTS,
        address: |_| crate::shots::SHOT_AIMED,
        name: "the aim of a shot outside the visor",
        callee_pops: 0,
        resume: Some(crate::shots::SHOT_AIMED_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::shots::aim_shot,
    },
    Replacement {
        modification: STRAIGHT_SHOTS,
        address: |_| crate::shots::VISOR_SHOT_AIMED,
        name: "the aim of a shot in the visor",
        callee_pops: 0,
        resume: Some(crate::shots::SHOT_AIMED_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::shots::aim_visor_shot,
    },
    Replacement {
        modification: BRIEF_NOTICES,
        address: |_| crate::notices::WAIT_SET,
        name: "how soon a press ends a notice",
        callee_pops: 0,
        resume: Some(crate::notices::WAIT_SET_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::notices::set_wait,
    },
    Replacement {
        modification: WALK_IN_VISOR,
        address: |_| crate::camera::VISOR_TURN_READ,
        name: "the directions the visor turns the aim sideways by",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_TURN_READ_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::visor_turn_read,
    },
    Replacement {
        modification: WALK_IN_VISOR,
        address: |_| crate::camera::VISOR_TILT_READ,
        name: "the directions the visor turns the aim up and down by",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_TILT_READ_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::visor_tilt_read,
    },
    Replacement {
        modification: WALK_IN_VISOR,
        address: |_| crate::camera::VISOR_TARGET_KEPT,
        name: "the directions that let go of a target",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_TARGET_KEPT_ON),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::visor_keeps_target,
    },
    Replacement {
        modification: WALK_IN_VISOR,
        address: |_| crate::camera::VISOR_STANDS,
        name: "the push on the character in the visor",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_STANDS_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::walk_in_visor,
    },
    Replacement {
        modification: VISOR_ANYWHERE,
        address: |_| crate::camera::VISOR_ASKED,
        name: "entering the visor",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_ASKED_DONE),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::ask_for_visor,
    },
    Replacement {
        modification: RETURN_ACCEPTS,
        address: |_| crate::controls::MASKS_KEPT,
        name: "Return among the menus' actions",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::controls::return_accepts,
    },
    Replacement {
        modification: RETURN_ACCEPTS,
        address: |_| crate::controls::PAD_MADE,
        name: "the mask the character's pad is made from",
        callee_pops: 0,
        resume: Some(crate::controls::PAD_MADE_FROM),
        also_resumes: &[],
        reference_only: true,
        function: crate::controls::pad_without_accept,
    },
    Replacement {
        modification: VISOR_KEEPS_VIEW,
        address: |_| crate::camera::VISOR_ENTERED,
        name: "the view on entering the visor",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_VIEW_SET),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::enter_visor,
    },
    Replacement {
        modification: STEADY_PACE,
        address: |_| crate::pace::STEP_WORKED_OUT,
        name: "the time step of a frame",
        callee_pops: 0,
        resume: Some(crate::pace::STEP_WORKED),
        also_resumes: &[],
        reference_only: true,
        function: crate::pace::work_step_out,
    },
    Replacement {
        modification: THIRTY_FRAMES,
        address: |_| crate::pace::STEP_KEPT_ABOVE,
        name: "the least time step of a frame",
        callee_pops: 0,
        resume: Some(crate::pace::STEP_SET),
        also_resumes: &[],
        reference_only: true,
        function: crate::pace::keep_step_above,
    },
    Replacement {
        modification: FAR_ENEMIES,
        address: |_| crate::distance::SEEN_DECIDED,
        name: "the objects seen from afar",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::distance::find_far_objects,
    },
    Replacement {
        modification: FAR_ENEMIES,
        address: |_| crate::distance::DRAW_LIST_MADE,
        name: "the list of objects to draw",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::distance::make_draw_list,
    },
    Replacement {
        modification: FAR_ENEMIES,
        address: |_| crate::distance::ENTRY_ASKED,
        name: "whether an object of the list is drawn",
        callee_pops: 0,
        resume: Some(crate::distance::ENTRY_DRAWN),
        also_resumes: &[crate::distance::ENTRY_PASSED_OVER],
        reference_only: true,
        function: crate::distance::entry_is_drawn,
    },
    Replacement {
        modification: DRAW_DISTANCE,
        address: |_| crate::distance::SCENERY_LIMITS,
        name: "the scenery's limits",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::distance::set_scenery_limits,
    },
    Replacement {
        modification: DRAW_DISTANCE,
        address: |_| crate::distance::COIN_TESTED,
        name: "a coin's distance when drawing",
        callee_pops: 0,
        resume: Some(crate::distance::COIN_DRAWN),
        also_resumes: &[crate::distance::COIN_LEFT_OUT],
        reference_only: true,
        function: crate::distance::test_coin,
    },
    Replacement {
        modification: DRAW_DISTANCE,
        address: |_| crate::distance::COIN_PICKABLE,
        name: "whether a coin can be picked up",
        callee_pops: 0,
        resume: Some(crate::distance::COIN_CONSIDERED),
        also_resumes: &[crate::distance::COIN_PASSED_OVER],
        reference_only: true,
        function: crate::distance::coin_is_pickable,
    },
    Replacement {
        modification: WALKING_KEYS,
        address: |_| crate::controls::CONTROLS_MADE,
        name: "the walking keys among the controls",
        callee_pops: 0,
        resume: Some(crate::controls::CONTROLS_READ),
        also_resumes: &[],
        reference_only: true,
        function: crate::controls::add_walking_keys,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::controls::CONTROLS_READ,
        name: "the mouse among the controls",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::controls::add_the_mouse,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::options::PAGE_ENTERED,
        name: "a page of the options entered",
        callee_pops: 0,
        resume: Some(crate::options::PAGE_ENTERED_NEXT),
        also_resumes: &[],
        reference_only: true,
        function: crate::options::enter_page,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::options::DOWN_ASKED,
        name: "the last entry of the options",
        callee_pops: 0,
        resume: Some(crate::options::DOWN_TAKEN),
        also_resumes: &[crate::options::DOWN_REFUSED],
        reference_only: true,
        function: crate::options::limit_down,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::options::PAGE_ACCEPTED,
        name: "a page of the options accepted",
        callee_pops: 0,
        resume: Some(crate::options::PAGE_ACCEPTED_NEXT),
        also_resumes: &[],
        reference_only: true,
        function: crate::options::accept_page,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::options::ENTRIES_DRAWN,
        name: "the options' fifth entry",
        callee_pops: 0,
        resume: Some(crate::options::ENTRIES_DRAWN_NEXT),
        also_resumes: &[],
        reference_only: true,
        function: crate::options::draw_fifth_entry,
    },
    Replacement {
        modification: MOUSE_CONTROLS,
        address: |_| crate::options::PAGE_SOUGHT,
        name: "the options' page for the mouse and the camera",
        callee_pops: 0,
        resume: Some(crate::options::PAGE_SOUGHT_NEXT),
        also_resumes: &[crate::options::PAGE_DONE],
        reference_only: true,
        function: crate::options::run_page,
    },
    Replacement {
        modification: ORBIT_CAMERA,
        address: |_| crate::camera::CAMERA_FOLLOWED,
        name: "the view tilted beyond the camera's lowest place",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::tilt_view,
    },
    Replacement {
        modification: ORBIT_CAMERA,
        address: |_| crate::camera::VISOR_TURNS,
        name: "the visor's aim",
        callee_pops: 0,
        resume: Some(crate::camera::VISOR_TURNED),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::aim_visor,
    },
    Replacement {
        modification: ORBIT_CAMERA,
        address: |_| crate::camera::ANGLES_DECIDED,
        name: "the player's turn of the camera",
        callee_pops: 0,
        resume: Some(crate::camera::ANGLES_DECIDED_BY_THE_GAME),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::turn_camera,
    },
    Replacement {
        modification: ORBIT_CAMERA,
        address: |_| crate::camera::CAMERA_PLACED,
        name: "what the player set of the camera",
        callee_pops: 0,
        resume: Some(crate::camera::CAMERA_PLACED_FROM),
        also_resumes: &[],
        reference_only: true,
        function: crate::camera::keep_camera,
    },
    Replacement {
        modification: SKIP_MODE_SELECT,
        address: |addresses| addresses.mode_select,
        name: "screen mode select",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: false,
        function: select_screen_mode,
    },
    Replacement {
        modification: MENU_ARROWS_BY_TEXT,
        address: |_| MAIN_MENU_ARROWS,
        name: "main menu arrows",
        callee_pops: 0,
        resume: Some(MAIN_MENU_AFTER_ARROWS),
        also_resumes: &[],
        reference_only: true,
        function: draw_main_menu_arrows,
    },
    Replacement {
        modification: MENU_ARROWS_BY_TEXT,
        address: |_| OPTIONS_POINTERS,
        name: "options menu pointers",
        callee_pops: 0,
        resume: Some(OPTIONS_AFTER_POINTERS),
        also_resumes: &[],
        reference_only: true,
        function: draw_options_pointers,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| 0x0049_B580,
        name: "text in the large typeface, centred",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::typeface::draw_large_centred,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| 0x0049_B2A0,
        name: "text in the small typeface, centred",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::typeface::draw_small_centred,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| 0x0049_B3B0,
        name: "text in the small typeface, at a place",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::typeface::draw_small_at,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| 0x0049_B630,
        name: "a character of the levels' typeface",
        callee_pops: 0,
        resume: None,
        also_resumes: &[],
        reference_only: true,
        function: crate::typeface::draw_level_character,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| 0x0049_D390,
        name: "text in the large typeface, in quads: its lines",
        callee_pops: 0,
        resume: None,
        also_resumes: &[crate::typeface::QUADS_BODY],
        reference_only: true,
        function: crate::typeface::draw_quads_lines,
    },
    Replacement {
        modification: ONE_TYPEFACE,
        address: |_| crate::typeface::QUADS_GLYPH,
        name: "which glyph of the large typeface a character of a text drawn in quads is",
        callee_pops: 0,
        resume: Some(crate::typeface::QUADS_DRAW),
        also_resumes: &[crate::typeface::QUADS_NEXT],
        reference_only: true,
        function: crate::typeface::choose_quads_glyph,
    },
];

// The main menu (the function at 0x437C40) draws, every frame, two arrows
// beside the entry chosen and then its five entries, each centred on the
// screen's middle (x = 160 of 320) by the function at 0x49B580, which sets
// the letters of the large typeface 12 apart. The arrows are drawn at
// x = 64 and x = 240 whatever the entry: right for "start game", which
// is ten letters, and for nothing else.

/// Where the stretch that draws the two arrows begins, and where the code
/// goes on after the two calls (it then removes their twenty arguments).
const MAIN_MENU_ARROWS: u32 = 0x0043_7E61;
const MAIN_MENU_AFTER_ARROWS: u32 = 0x0043_7EAE;
/// The function that draws a sprite: x, y, sheet, picture, three colour
/// values, opacity and two scales.
pub(crate) const DRAW_SPRITE: u32 = 0x0049_3F40;
/// The sheet of the arrows; its pictures 0 and 1 point right and left.
const ARROW_SHEET: u32 = 0x3E;
/// Not zero when there is a game to continue: the first entry then reads
/// otherwise.
const GAME_TO_CONTINUE: u32 = 0x0083_0D58;
/// Where the code holds the address of each entry's text: the first
/// entry's two wordings, then the other four.
const MAIN_MENU_TEXTS: [u32; 6] =
    [0x0043_7EC7, 0x0043_7EC0, 0x0043_7EDB, 0x0043_7EEF, 0x0043_7F03, 0x0043_7F17];
/// The first entry's height on the screen and the step to the next.
const MAIN_MENU_TOP: u32 = 0x78;
const MAIN_MENU_STEP: u32 = 0x14;
/// The middle of the screen, on which the menus' texts are centred.
pub(crate) const SCREEN_MIDDLE: i32 = 160;
/// How far left of a text's first letter the left arrow is drawn, and how
/// far right of its last letter's place the right one: what the original
/// has for its ten-letter entry (100 - 64 and 240 - 220).
const ARROW_BEFORE: i32 = 36;
const ARROW_AFTER: i32 = 20;

// The options menu (in the function at 0x437400) draws, every frame, two
// pointers beside the entry chosen, at x = 48 and x = 240, and then its
// four entries in the small typeface, centred, eight apart: right for an
// entry of twenty letters, the longest the reference has. A longer one,
// as other languages have, runs under the pointers. (With the mouse's
// controls the list has a fifth entry, drawn by `crate::options`.)

/// Where the stretch that draws the two pointers begins, and where the
/// code goes on after the two calls (it then removes their eight
/// arguments).
const OPTIONS_POINTERS: u32 = 0x0043_75FB;
const OPTIONS_AFTER_POINTERS: u32 = 0x0043_7620;
/// The sheet of the pointers, and the first of its pictures they turn
/// through.
const POINTER_SHEET: u32 = 0x34;
const POINTER_PICTURES: u32 = 0x10;
/// Where the code holds the address of each entry's text.
const OPTIONS_TEXTS: [u32; 4] = [0x0043_7641, 0x0043_7657, 0x0043_766C, 0x0043_7682];
/// The height the pointers are at beside the first entry (the first of
/// the heights at 0x4F6BD4) and the step to the next.
const OPTIONS_TOP: i32 = 65;
const OPTIONS_STEP: i32 = 20;
/// Where the reference draws the two pointers, and how far left of a
/// text's first letter the left one is then: what it has for its entry
/// of twenty letters (80 - 48; the right one is drawn where the text
/// ends).
const POINTER_LEFT: i32 = 48;
const POINTER_RIGHT: i32 = 240;
const POINTER_BEFORE: i32 = 32;

/// Replaces the stretch of the options menu that draws the two pointers:
/// where the entry they are at is wider than the reference's widest, they
/// stand further apart, beside it; never closer than the reference has
/// them.
///
/// At the stretch's start `ebx` holds the picture the left pointer is
/// turned to and `esi` the pointers' height; it leaves the arguments of
/// its two calls on the stack.
fn draw_options_pointers(m: &mut Machine) -> Result<(), Stop> {
    let (turn, y) = (m.cpu.regs[3], m.cpu.regs[6]);
    let mut half_widths = Vec::with_capacity(5);
    for site in OPTIONS_TEXTS {
        let text = m.game_word(site)?;
        let text = crate::typeface::text_at(m, text);
        half_widths.push(crate::typeface::small_half_width(&text));
    }
    // The fifth entry, where the list has one (`crate::options`).
    if m.os.mods.is_enabled(MOUSE_CONTROLS) {
        half_widths.push(crate::typeface::small_half_width(m.os.controls.page_wording.name));
    }
    // Where the pointers are between two entries, in 256ths of a step.
    let last = half_widths.len() as i32 - 1;
    let along = ((y as i32 - OPTIONS_TOP) * 256 / OPTIONS_STEP).clamp(0, last * 256);
    let (from, part) = ((along / 256).min(last - 1) as usize, along - (along / 256).min(last - 1) * 256);
    let half_width = (half_widths[from] * (256 - part) + half_widths[from + 1] * part) / 256;
    let left = POINTER_LEFT.min(SCREEN_MIDDLE - half_width - POINTER_BEFORE);
    let right = POINTER_RIGHT.max(SCREEN_MIDDLE + half_width);
    let esp = m.cpu.regs[4];
    let pictures = [turn + POINTER_PICTURES, ((turn + 2) & 7) + POINTER_PICTURES];
    for (x, picture) in [left, right].into_iter().zip(pictures) {
        m.call_guest_c(crate::typeface::DRAW_ICON, &[x as u32, y, POINTER_SHEET, picture])?;
    }
    // The stretch's two calls leave their arguments for the code after it.
    m.cpu.regs[4] = esp - 4 * 8;
    Ok(())
}

/// Replaces the stretch of the main menu that draws the two arrows: they
/// are drawn beside the text of the entry they are at, wherever that text
/// begins and ends, instead of at two fixed places. While they move from
/// one entry to the next, they go from the one width to the other.
///
/// At the stretch's start `eax` holds the arrows' brightness step, `ebx`
/// zero, `edi` the arrows' height and `ebp` the height of the entry
/// chosen; it leaves four times `eax` in `esi` and the arguments of its
/// two calls on the stack.
fn draw_main_menu_arrows(m: &mut Machine) -> Result<(), Stop> {
    let (step, y) = (m.cpu.regs[0], m.cpu.regs[7]);
    let brightness = step * 4;
    m.cpu.regs[6] = brightness;
    // Half the width of each entry's text, as the text function lays it
    // out. (With the text function switched off, the reference's own
    // lays it out twelve apart whatever its length: the same up to
    // twenty letters.)
    let continuing = m.game_word(GAME_TO_CONTINUE)? != 0;
    let mut half_widths = [0i32; 5];
    for (entry, half_width) in half_widths.iter_mut().enumerate() {
        let site = match entry {
            0 => MAIN_MENU_TEXTS[usize::from(continuing)],
            other => MAIN_MENU_TEXTS[other + 1],
        };
        let text = m.game_word(site)?;
        let text = crate::typeface::text_at(m, text);
        *half_width = crate::typeface::large_half_width(&text);
    }
    // Where the arrows are between two entries, in 256ths of a step.
    let along = (y.saturating_sub(MAIN_MENU_TOP) as i32 * 256 / MAIN_MENU_STEP as i32).clamp(0, 4 * 256);
    let (from, part) = ((along / 256).min(3) as usize, along - (along / 256).min(3) * 256);
    let half_width = (half_widths[from] * (256 - part) + half_widths[from + 1] * part) / 256;
    let (left, right) = (SCREEN_MIDDLE - half_width - ARROW_BEFORE, SCREEN_MIDDLE + half_width + ARROW_AFTER);
    let esp = m.cpu.regs[4];
    for (x, picture) in [(left, 0), (right, 1)] {
        let arguments = [x as u32, y, ARROW_SHEET, picture, brightness, brightness, 0x80, 0xFF, 0x800, 0x800];
        m.call_guest_c(DRAW_SPRITE, &arguments)?;
    }
    // The stretch's two calls leave their arguments for the code after it.
    m.cpu.regs[4] = esp - 4 * 20;
    Ok(())
}

// The game keeps what its device enumeration found (code at 0x4AC4D0, which
// follows the DirectX 6 SDK's D3DFrame) in three linked lists.

/// The addresses in the executable that the runtime knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Addresses {
    /// The function that shows the "Screen Mode Select" window.
    pub mode_select: u32,
    /// Head of the list of DirectDraw drivers (returned by the function
    /// at `0x4AD000`).
    pub driver_list: u32,
    /// The driver the renderer will use.
    pub selected_driver: u32,
    /// Indices of the chosen driver, device and mode, saved to `toy2.cfg`.
    pub saved_driver_index: u32,
    pub saved_device_index: u32,
    pub saved_mode_index: u32,
}

impl Addresses {
    /// Those of the reference build.
    pub const REFERENCE: Addresses = Addresses {
        mode_select: 0x0043_2020,
        driver_list: 0x0088_4028,
        selected_driver: 0x0088_4030,
        saved_driver_index: 0x0050_8D7C,
        saved_device_index: 0x0050_8D80,
        saved_mode_index: 0x0050_8D84,
    };

    /// Those of another build, given where each address of the reference
    /// build is there. `None` if one of them is not known there.
    pub fn translated(translate: impl Fn(u32) -> Option<u32>) -> Option<Addresses> {
        let reference = Addresses::REFERENCE;
        Some(Addresses {
            mode_select: translate(reference.mode_select)?,
            driver_list: translate(reference.driver_list)?,
            selected_driver: translate(reference.selected_driver)?,
            saved_driver_index: translate(reference.saved_driver_index)?,
            saved_device_index: translate(reference.saved_device_index)?,
            saved_mode_index: translate(reference.saved_mode_index)?,
        })
    }
}

impl Default for Addresses {
    fn default() -> Addresses {
        Addresses::REFERENCE
    }
}

// Fields of a driver record.
const DRIVER_SELECTED_DEVICE: u32 = 0x378;
const DRIVER_DEVICES: u32 = 0x37C;
// Fields of a 3D device record.
const DEVICE_IS_HARDWARE: u32 = 0x138;
const DEVICE_WINDOWED: u32 = 0x140;
const DEVICE_SELECTED_MODE: u32 = 0x144;
const DEVICE_MODES: u32 = 0x148;
const DEVICE_NEXT: u32 = 0x14C;
// Fields of a display mode record: it starts with a surface description,
// whose third word is the height.
const MODE_HEIGHT: u32 = 0x08;
const MODE_NEXT: u32 = 0xA4;

impl Machine {
    pub(crate) fn game_word(&mut self, address: u32) -> Result<u32, Stop> {
        self.memory.read(address, 4).ok_or(Stop::Fault(Fault::Memory { address, write: false }))
    }

    pub(crate) fn set_game_word(&mut self, address: u32, value: u32) -> Result<(), Stop> {
        self.memory.write(address, 4, value).ok_or(Stop::Fault(Fault::Memory { address, write: true }))
    }
}

/// Replaces the "Screen Mode Select" window (the function at `0x432020`).
///
/// The original shows a window, lets the user pick a display driver, a
/// render method and a resolution with the keyboard, and leaves the choice in
/// the records and variables written below. This makes the choice the
/// original proposes when nothing was saved (its path at `0x432330`, through
/// the helpers at `0x431CA0`, `0x431D40` and `0x431E00`): the first driver,
/// its first hardware device, and that device's first mode at least 480
/// lines high. Full screen, as the original always leaves it.
fn select_screen_mode(m: &mut Machine) -> Result<(), Stop> {
    let addresses = m.os.addresses;
    let driver = m.game_word(addresses.driver_list)?;

    let first_device = m.game_word(driver + DRIVER_DEVICES)?;
    let (mut device, mut device_index) = (first_device, 0);
    while device != 0 && m.game_word(device + DEVICE_IS_HARDWARE)? == 0 {
        device = m.game_word(device + DEVICE_NEXT)?;
        device_index += 1;
    }
    if device == 0 {
        // No hardware device: the first one, whatever it is.
        (device, device_index) = (first_device, 0);
    }
    m.set_game_word(driver + DRIVER_SELECTED_DEVICE, device)?;

    let (mut mode, mut mode_index) = (m.game_word(device + DEVICE_MODES)?, 0);
    loop {
        let next = m.game_word(mode + MODE_NEXT)?;
        if next == 0 || m.game_word(mode + MODE_HEIGHT)? >= 480 {
            break;
        }
        (mode, mode_index) = (next, mode_index + 1);
    }
    m.set_game_word(device + DEVICE_SELECTED_MODE, mode)?;
    m.set_game_word(device + DEVICE_WINDOWED, 0)?;

    m.set_game_word(addresses.selected_driver, driver)?;
    m.set_game_word(addresses.saved_driver_index, 0)?;
    m.set_game_word(addresses.saved_device_index, device_index)?;
    m.set_game_word(addresses.saved_mode_index, mode_index)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn mode_selection_takes_the_first_hardware_device_and_the_first_480_line_mode() {
        let mut m = testing::machine();
        m.memory.map(Addresses::REFERENCE.saved_driver_index & !0xFFF, 0x1000);
        m.memory.map(Addresses::REFERENCE.driver_list & !0xFFF, 0x1000);
        let driver = m.scratch(0x400);
        let [software, hardware] = [m.scratch(0x200), m.scratch(0x200)];
        let modes: Vec<u32> = (0..4).map(|_| m.scratch(0x100)).collect();
        m.memory.write(Addresses::REFERENCE.driver_list, 4, driver).unwrap();
        m.memory.write(driver + DRIVER_DEVICES, 4, software).unwrap();
        m.memory.write(software + DEVICE_NEXT, 4, hardware).unwrap();
        m.memory.write(hardware + DEVICE_IS_HARDWARE, 4, 1).unwrap();
        m.memory.write(hardware + DEVICE_WINDOWED, 4, 1).unwrap();
        m.memory.write(hardware + DEVICE_MODES, 4, modes[0]).unwrap();
        for (index, height) in [200, 240, 480, 600].into_iter().enumerate() {
            m.memory.write(modes[index] + MODE_HEIGHT, 4, height).unwrap();
            m.memory.write(modes[index] + MODE_NEXT, 4, modes.get(index + 1).copied().unwrap_or(0)).unwrap();
        }
        m.memory.write(Addresses::REFERENCE.saved_mode_index, 4, 46).unwrap(); // a stale saved choice

        select_screen_mode(&mut m).unwrap();
        let word = |m: &mut Machine, at: u32| m.memory.read(at, 4).unwrap();
        assert_eq!(word(&mut m, Addresses::REFERENCE.selected_driver), driver);
        assert_eq!(word(&mut m, driver + DRIVER_SELECTED_DEVICE), hardware);
        assert_eq!(word(&mut m, hardware + DEVICE_SELECTED_MODE), modes[2]);
        assert_eq!(word(&mut m, hardware + DEVICE_WINDOWED), 0);
        assert_eq!(
            [
                Addresses::REFERENCE.saved_driver_index,
                Addresses::REFERENCE.saved_device_index,
                Addresses::REFERENCE.saved_mode_index
            ]
            .map(|at| word(&mut m, at)),
            [0, 1, 2]
        );

        // With only low modes it settles on the last one, as the original does.
        m.memory.write(modes[1] + MODE_NEXT, 4, 0).unwrap();
        select_screen_mode(&mut m).unwrap();
        assert_eq!(word(&mut m, hardware + DEVICE_SELECTED_MODE), modes[1]);
    }
}
