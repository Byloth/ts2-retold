//! The key an action is bound to, named where the game's texts name the
//! action (`named-keys`, ADR 0021).
//!
//! The game's texts say "press jump to continue" and "if you press the
//! fire button": they name the action, which a console's pad has a button
//! for, and leave the player to find the key. Here a text that names an
//! action is drawn with the name of what the action is bound to now: the
//! key (or joystick button) of the game's own table of bindings, by the
//! name the game's controls screen gives it, or else the button of the
//! mouse the project bound to it.
//!
//! Nothing is rewritten in the image: the name is put in when the text is
//! taken to be drawn, so that it follows the bindings as they change.
//! Which words of a text are an action's name is data ([`TONGUES`]): the
//! wordings the texts of a language use, each with the words around it
//! that tell it from the same word used otherwise ("press jump" names the
//! key, "to jump farther" does not). A text none of the wordings is found
//! in is drawn as it is; so is every text of a language no wordings were
//! written for.
//!
//! Addresses are the reference build's; how they were found is in
//! `docs/CODE-DISCOVERY.md`.

use andy_recomp::typeface::{Face, LARGE, LEVELS, SMALL};

use crate::controls::{Binding, action};
use crate::mods::{MOUSE_CONTROLS, ONE_TYPEFACE};
use crate::typeface::text_at;
use crate::win32::dinput::MOUSE_BUTTONS;
use crate::{Machine, Stop};

/// What the words that name an action become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    /// The name of what the action (a bit of the mask of actions) is
    /// bound to.
    Key(u32),
    /// These words.
    Words(&'static [u8]),
}

/// A way the texts of a language name an action: `words`, where they
/// stand between `before` and `after`, become `named`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wording {
    pub before: &'static [u8],
    pub words: &'static [u8],
    pub after: &'static [u8],
    pub named: &'static [Named],
}

/// The wordings of one language's texts, and what that language calls
/// the mouse's buttons (in [`crate::controls::Controls::buttons`]' order)
/// where its wordings stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tongue {
    pub wordings: &'static [Wording],
    pub buttons: [&'static [u8]; MOUSE_BUTTONS],
}

/// A wording whose words become the name of what one action is bound to.
const fn key(before: &'static [u8], words: &'static [u8], after: &'static [u8], action: u32) -> Wording {
    let named: &'static [Named] = match action {
        action::JUMP => &[Named::Key(action::JUMP)],
        action::FIRE => &[Named::Key(action::FIRE)],
        action::SPIN => &[Named::Key(action::SPIN)],
        action::VISOR => &[Named::Key(action::VISOR)],
        action::TARGET_LOCK => &[Named::Key(action::TARGET_LOCK)],
        action::CANCEL => &[Named::Key(action::CANCEL)],
        _ => panic!("an action a wording names"),
    };
    Wording { before, words, after, named }
}

/// The wordings known, language by language. A text is tried against
/// each language's in turn; no code asks which language the game is in.
///
/// The reference's (English): every text of the executable that names an
/// action was read (`docs/CODE-DISCOVERY.md` lists them), and these are
/// the ways they do it. Where a text says "the fire button", the key's
/// name stands for all three words. One text of the reference lacks the
/// name ("using the  button and", where its twin has "the target lock
/// button"): the key is named there too.
pub static TONGUES: &[Tongue] = &[
    Tongue {
        wordings: &[
            // The menus, the prompts, and the hints of the levels.
            key(b"press ", b"jump", b"", action::JUMP),
            key(b"", b"jump", b":", action::JUMP),
            key(b"", b"cancel", b":", action::CANCEL),
            key(b"", b"jump", b" to select", action::JUMP),
            key(b"", b"cancel", b" to go back", action::CANCEL),
            // The hints and the characters' words.
            key(b"press ", b"the jump button", b"", action::JUMP),
            key(b"press ", b"the fire button", b"", action::FIRE),
            key(b"press ", b"the spin button", b"", action::SPIN),
            key(b"press ", b"the visor toggle button", b"", action::VISOR),
            key(b"", b"the target lock button", b"", action::TARGET_LOCK),
            key(b"using ", b"the  button", b" and", action::TARGET_LOCK),
            key(b"press ", b"fire", b" to use your laser", action::FIRE),
            key(b"pressing ", b"fire", b"!", action::FIRE),
            key(b"pressing ", b"jump", b" and then", action::JUMP),
            key(b"pressing ^", b"spin", b"^ while", action::SPIN),
            Wording {
                before: b"",
                words: b"the ^jump^ button",
                after: b"",
                named: &[Named::Words(b"^"), Named::Key(action::JUMP), Named::Words(b"^")],
            },
            Wording {
                before: b"",
                words: b"the camera left and right buttons",
                after: b" turn",
                named: &[
                    Named::Key(action::CAMERA_LEFT),
                    Named::Words(b" and "),
                    Named::Key(action::CAMERA_RIGHT),
                ],
            },
        ],
        buttons: [
            b"the left mouse button",
            b"the right mouse button",
            b"the middle mouse button",
            b"the fourth mouse button",
        ],
    },
    // The Italian build's: the ways its texts name an action, read in its
    // executable. "premi il tasto salto" becomes "premi barra spaziatrice",
    // as that build's own title has it.
    Tongue {
        wordings: &[
            // The menus and the prompts.
            key(b"premi ", b"il tasto salto", b"", action::JUMP),
            key(b"", b"tasto salto", b":", action::JUMP),
            key(b"", b"tasto annulla", b":", action::CANCEL),
            key(b"", b"tasto rotazione", b":", action::SPIN),
            key(b"", b"tasto salto", b" per selezionare", action::JUMP),
            key(b"premi ", b"il tasto fuoco", b" per cominciare", action::FIRE),
            // The hints and the characters' words.
            key(b"", b"il tasto per saltare", b"", action::JUMP),
            key(b"", b"il tasto di fuoco", b"", action::FIRE),
            key(b"", b"il tasto di rotazione", b"", action::SPIN),
            key(b"", b"il tasto aggancia bersaglio", b"", action::TARGET_LOCK),
            Wording {
                before: b"",
                words: b"il tasto per ^saltare^",
                after: b"",
                named: &[Named::Words(b"^"), Named::Key(action::JUMP), Named::Words(b"^")],
            },
            Wording {
                before: b"",
                words: b"il tasto di ^rotazione^",
                after: b"",
                named: &[Named::Words(b"^"), Named::Key(action::SPIN), Named::Words(b"^")],
            },
        ],
        buttons: [
            b"il tasto sinistro del mouse",
            b"il tasto destro del mouse",
            b"il tasto centrale del mouse",
            b"il quarto tasto del mouse",
        ],
    },
];

/// What an action is bound to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bound {
    /// A key or a joystick's button, by the name the game has for it.
    Key(Vec<u8>),
    /// A button of the mouse, by its number.
    Button(usize),
}

fn is_letter(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte >= 0xC0
}

/// Where `find` stands in `text` as words of its own: not inside a longer
/// word at either end.
fn places_of(text: &[u8], find: &[u8]) -> Vec<usize> {
    let (Some(&first), Some(&last)) = (find.first(), find.last()) else { return Vec::new() };
    let whole = |&at: &usize| {
        let before = at.checked_sub(1).map(|before| text[before]);
        let after = text.get(at + find.len()).copied();
        !(is_letter(first) && before.is_some_and(is_letter))
            && !(is_letter(last) && after.is_some_and(is_letter))
    };
    (0..text.len().saturating_sub(find.len() - 1))
        .filter(|&at| text[at..].starts_with(find))
        .filter(whole)
        .collect()
}

/// A text with the keys named, or `None` if it names no action a name
/// can be given for. `bound` says what an action is bound to, and `shown`
/// whether a name can be drawn where the text goes; an action that is
/// bound to nothing, or to something whose name cannot be drawn, keeps
/// the text's own words.
pub fn named(
    text: &[u8],
    bound: &mut dyn FnMut(u32) -> Option<Bound>,
    shown: &dyn Fn(&[u8]) -> bool,
) -> Option<Vec<u8>> {
    for tongue in TONGUES {
        // The words to change: from, to, and what is put there.
        let mut changes: Vec<(usize, usize, Vec<u8>)> = Vec::new();
        for wording in tongue.wordings {
            let find = [wording.before, wording.words, wording.after].concat();
            for at in places_of(text, &find) {
                let (from, to) = (at + wording.before.len(), at + wording.before.len() + wording.words.len());
                if changes.iter().any(|&(other_from, other_to, _)| from < other_to && other_from < to) {
                    continue;
                }
                // Every name the wording wants, or the words stay.
                let mut put = Some(Vec::new());
                for named in wording.named {
                    let name = match *named {
                        Named::Words(words) => Some(words.to_vec()),
                        Named::Key(action) => match bound(action) {
                            Some(Bound::Key(name)) => Some(name),
                            Some(Bound::Button(button)) => {
                                tongue.buttons.get(button).map(|name| name.to_vec())
                            }
                            None => None,
                        }
                        .filter(|name| !name.is_empty() && shown(name)),
                    };
                    put = put.zip(name).map(|(put, name)| [put, name].concat());
                }
                if let Some(put) = put {
                    changes.push((from, to, put));
                }
            }
        }
        if changes.is_empty() {
            continue;
        }
        changes.sort_unstable_by_key(|&(from, _, _)| from);
        let (mut result, mut done) = (Vec::with_capacity(text.len() + 32), 0);
        for (from, to, put) in changes {
            result.extend_from_slice(&text[done..from]);
            result.extend_from_slice(&put);
            done = to;
        }
        result.extend_from_slice(&text[done..]);
        return (result != text).then_some(result);
    }
    None
}

/// The typeface a text is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typeface {
    Large,
    Small,
    Levels,
}

/// Whether a key's name can be drawn in a typeface.
///
/// Small letters and spaces every text function draws. The capitals A to
/// D are the game's way of writing the four arrows (the names of the
/// arrow keys are written so), and only the small typeface has arrows.
/// Digits and signs are drawn where the one table from character to
/// glyph has them, if texts are drawn by it (`one-typeface`): the
/// original's functions leave out some that the typefaces have.
pub fn can_draw(name: &[u8], typeface: Typeface, one_table: bool) -> bool {
    let face: &Face = match typeface {
        Typeface::Large => &LARGE,
        Typeface::Small => &SMALL,
        Typeface::Levels => &LEVELS,
    };
    name.iter().all(|&character| match character {
        b' ' | b'a'..=b'z' => true,
        b'A'..=b'D' => typeface == Typeface::Small,
        // The levels' texts switch their highlight with this one, and a
        // format takes the other for its own.
        b'^' | b'%' => false,
        _ => one_table && face.glyph(character).is_some(),
    })
}

/// The game's table of bindings: entries of a code and a mask of actions
/// (`0x529B10` to `0x529C40`); an entry not in use has no mask. Codes
/// under 0x100 are keys.
const BINDINGS: u32 = 0x0052_9B10;
const BINDINGS_END: u32 = 0x0052_9C40;
const FIRST_NOT_A_KEY: u32 = 0x100;
/// The game's table of names: entries of a text and a code, ended by an
/// entry with no text (`0x4ED398`; the game's own lookup is at
/// `0x4152A0`). In another language the texts are that language's.
const NAMES: u32 = 0x004E_D398;
/// More entries than any build's table has (153).
const MOST_NAMES: u32 = 512;

/// The name the game has for a code, if it has one.
fn name_of(m: &mut Machine, code: u32) -> Result<Option<Vec<u8>>, Stop> {
    for entry in 0..MOST_NAMES {
        let text = m.game_word(NAMES + 8 * entry)?;
        if text == 0 {
            break;
        }
        if m.game_word(NAMES + 8 * entry + 4)? == code {
            return Ok(Some(text_at(m, text)));
        }
    }
    Ok(None)
}

/// What an action is bound to now. The keyboard comes first: the first
/// key the game's table binds to exactly that action; if there is none,
/// the first joystick button the table binds to it; if the table has
/// nothing for it, the first button of the mouse bound to it (the visor
/// held by a button counts as the visor's action).
pub fn bound_to(m: &mut Machine, action: u32) -> Result<Option<Bound>, Stop> {
    let mut codes = Vec::new();
    for entry in (BINDINGS..BINDINGS_END).step_by(8) {
        if m.game_word(entry + 4)? == action {
            codes.push(m.game_word(entry)?);
        }
    }
    codes.sort_by_key(|&code| code >= FIRST_NOT_A_KEY);
    for code in codes {
        if let Some(name) = name_of(m, code)? {
            return Ok(Some(Bound::Key(name)));
        }
    }
    if !m.os.mods.is_enabled(MOUSE_CONTROLS) {
        return Ok(None);
    }
    let button = m.os.controls.buttons.iter().position(|&binding| match binding {
        Binding::Action(bound) => bound == action,
        Binding::VisorWhileHeld => action == action::VISOR,
        Binding::Nothing => false,
    });
    Ok(button.map(Bound::Button))
}

/// A text of the game with the keys named for a place drawn in a
/// typeface, or `None` if it is to be drawn as it is.
fn named_text(m: &mut Machine, text: &[u8], typeface: Typeface) -> Result<Option<Vec<u8>>, Stop> {
    let one_table = m.os.mods.is_enabled(ONE_TYPEFACE);
    let mut stop = None;
    let mut bound = |action| match bound_to(m, action) {
        Ok(bound) => bound,
        Err(error) => {
            stop = Some(error);
            None
        }
    };
    let result = named(text, &mut bound, &|name| can_draw(name, typeface, one_table));
    match stop {
        Some(stop) => Err(stop),
        None => Ok(result),
    }
}

/// A place of the code that takes a text naming an action and hands it
/// to one of the game's text functions: a `push` of the text's address.
pub struct Place {
    /// Where the `push` is.
    pub site: u32,
    pub typeface: Typeface,
    /// How many characters a line has room for there: the function draws
    /// the line as wide as it is. A text that would not fit with the
    /// keys named is drawn as it is.
    pub room: usize,
}

/// Those places. The small typeface at size 0x600 sets its letters 6
/// apart on a screen 320 wide, centred (`0x49B3B0`, mode 1); the large
/// one centred by `0x49B580` 12 apart, up to the 240 that leave room for
/// a menu's arrows; in quads (`0x49D390`) 13 apart around a place on a
/// screen 512 wide: 0x100 its middle, or 0xA0.
///
/// The level select's two hints ("jump to select", "cancel to go back",
/// pushed at `0x439803` and `0x439813`) are not among them: the function
/// puts them at 13 times the first one's length less 475, which is left
/// of the screen, and they are never seen.
pub static PLACES: &[Place] = &[
    // The options' list and its pages: "jump:select  cancel:go back",
    // "jump:accept  cancel:go back".
    Place { site: 0x0043_7695, typeface: Typeface::Small, room: 53 },
    Place { site: 0x0043_775F, typeface: Typeface::Small, room: 53 },
    Place { site: 0x0049_CBBA, typeface: Typeface::Small, room: 53 },
    // The title screen: "press jump".
    Place { site: 0x0043_80AD, typeface: Typeface::Large, room: 20 },
    // "press jump to exit", "press jump to select", "jump to select".
    Place { site: 0x0043_9FEB, typeface: Typeface::Large, room: 24 },
    Place { site: 0x0043_AAA4, typeface: Typeface::Large, room: 24 },
    Place { site: 0x0043_A249, typeface: Typeface::Large, room: 39 },
    // Loading and saving: "jump:select  cancel:menu", "jump:save
    // cancel:continue". (These are formats, which `0x49B990` hands to
    // `vsprintf`: no name with a `%` is put in a text.)
    Place { site: 0x0049_BEF9, typeface: Typeface::Large, room: 39 },
    Place { site: 0x0049_C198, typeface: Typeface::Large, room: 39 },
    Place { site: 0x0049_C1A7, typeface: Typeface::Large, room: 39 },
];

/// How long a `push` of an address is.
pub const PUSH_LENGTH: u32 = 5;

/// In place of a `push` of a text that names an action ([`PLACES`]): the
/// text pushed has the keys named, if it fits there.
pub fn take_text(m: &mut Machine) -> Result<(), Stop> {
    let site = m.cpu.eip;
    let place = PLACES.iter().find(|place| place.site == site).expect("a replacement stands at a place");
    let mut text = m.game_word(site + 1)?;
    let bytes = text_at(m, text);
    let named = named_text(m, &bytes, place.typeface)?;
    let fits = |named: &Vec<u8>| named.split(|&byte| byte == b'\n').all(|line| line.len() <= place.room);
    if let Some(named) = named.filter(fits) {
        text = m.os.kept_string(&mut m.memory, &named);
    }
    let esp = m.cpu.regs[4] - 4;
    m.set_game_word(esp, text)?;
    m.cpu.regs[4] = esp;
    m.cpu.instructions += 1;
    Ok(())
}

/// The game's function that draws one character of the levels' typeface
/// (x, y, the character, three colours, which sprite function), and how
/// far apart the texts of the levels set their letters.
const DRAW_LEVEL_CHARACTER: u32 = 0x0049_B630;
const LEVELS_STEP: i32 = 8;

/// Where the first letter of a centred line of the levels' typeface
/// goes, and how far apart its letters are, in 256ths: 8 apart as the
/// game sets them, or closer if the line is longer than its room.
pub fn levels_line(letters: usize, middle: i32, room: usize) -> (i32, i32) {
    let (letters, room) = (letters as i32, room as i32);
    if letters <= room.max(1) {
        return (middle - letters * LEVELS_STEP / 2, 256 * LEVELS_STEP);
    }
    // The last letter's cell ends where the room does.
    let step = 256 * LEVELS_STEP * (room - 1) / (letters - 1);
    let width = (letters - 1) * step / 256 + LEVELS_STEP;
    (middle - width / 2, step)
}

/// Draws a text of one line in the levels' typeface as the game's
/// function at `0x401FB0` does, centred on the screen's middle (or on
/// 0x100 for the other sprite function), with the keys named: if it is
/// then longer than its room, it is set closer. A text no key is named
/// in is drawn as the game draws it, whatever its length.
fn draw_levels_line(
    m: &mut Machine,
    text: u32,
    y: u32,
    room: usize,
    colours: [u32; 3],
    which: u32,
) -> Result<(), Stop> {
    let mut line = text_at(m, text);
    let mut room_given = line.len();
    if let Some(named) = named_text(m, &line, Typeface::Levels)? {
        (line, room_given) = (named, room);
    }
    let middle = if which != 0 { 0x100 } else { 0xA0 };
    let (first, step) = levels_line(line.len(), middle, room_given);
    let [c1, c2, c3] = colours;
    for (at, &character) in line.iter().enumerate() {
        let x = first + at as i32 * step / 256;
        m.call_guest_c(DRAW_LEVEL_CHARACTER, &[x as u32, y, character.into(), c1, c2, c3, which])?;
    }
    Ok(())
}

/// The stretch of the dialogue box (`0x401C30`) that draws "press jump to
/// continue" under a full page: it measures the text and draws it
/// character by character at height 0x30, white, centred on a screen 40
/// characters wide. Where it begins, where the code goes on, and where
/// it holds the text's address.
pub const CONTINUE_DRAWN: u32 = 0x0040_1E20;
pub const CONTINUE_DRAWN_NEXT: u32 = 0x0040_1E72;
const CONTINUE_TEXT: u32 = 0x0040_1E2B;
const CONTINUE_HEIGHT: u32 = 0x30;
/// A line of the dialogue box is 36 characters (the game wraps its texts
/// to that): the prompt under it is kept to the same, set closer if a
/// key's name makes it longer.
const SCREEN_ROOM: usize = 36;

/// In place of that stretch: the line with the key named. Of what the
/// stretch leaves in the registers the code after it reads nothing: it
/// loads `esi`, `edi` and `ebp` anew, and the rest is what a call leaves.
pub fn draw_continue(m: &mut Machine) -> Result<(), Stop> {
    let text = m.game_word(CONTINUE_TEXT)?;
    draw_levels_line(m, text, CONTINUE_HEIGHT, SCREEN_ROOM, [0xFF; 3], 0)
}

/// A hint drawn in a box by the function at `0x401FB0`: where the
/// stretch begins (a `push` of the text, a `push` of the height, the
/// call), where the code goes on, and where the code that draws the box
/// right after (`0x401B60`) holds the box's width. The height and the
/// width are read from the code when the hint is drawn: a language may
/// have its own (`andy_recomp::language`).
pub struct BoxedHint {
    pub site: u32,
    pub next: u32,
    width_at: u32,
}

/// The pause menu's and the token prompt's "jump to select". In the
/// reference their boxes are 0xC0 and 0x166 wide on a screen of 512,
/// where a character's 8 of 320 are 12.8: 15 and 27 characters.
pub static BOXED_HINTS: [BoxedHint; 2] = [
    BoxedHint { site: 0x004A_027D, next: 0x004A_028C, width_at: 0x004A_029E },
    BoxedHint { site: 0x0049_FF16, next: 0x0049_FF22, width_at: 0x0049_FF2F },
];

/// How many characters of the levels' typeface a box so wide has room
/// for: the width is in 4096ths of a screen 512 wide.
pub fn characters_in(width: u32) -> usize {
    (width >> 12) as usize * 5 / 64
}

/// In place of such a stretch: the hint with the key named, set closer
/// if it is then longer than the box. At the stretch's start the stack
/// holds the three colours and which sprite function, already pushed;
/// the stretch leaves its own two arguments above them.
pub fn draw_boxed_hint(m: &mut Machine) -> Result<(), Stop> {
    let site = m.cpu.eip;
    let hint = BOXED_HINTS.iter().find(|hint| hint.site == site).expect("a replacement stands at a hint");
    let esp = m.cpu.regs[4];
    let mut pushed = [0; 4];
    for (number, value) in pushed.iter_mut().enumerate() {
        *value = m.game_word(esp + 4 * number as u32)?;
    }
    let [c1, c2, c3, which] = pushed;
    let text = m.game_word(site + 1)?;
    // The height's `push` follows the text's: of one byte, or of four.
    let height = match m.game_word(site + 5)? {
        short if short & 0xFF == 0x6A => (short >> 8) as u8 as i8 as u32,
        _ => m.game_word(site + 6)?,
    };
    let room = characters_in(m.game_word(hint.width_at)?);
    m.set_game_word(esp - 4, text)?;
    m.set_game_word(esp - 8, height)?;
    m.cpu.regs[4] = esp - 8;
    draw_levels_line(m, text, height, room, [c1, c2, c3], which)
}

/// The function that lays a dialogue's text out for its box (`0x401A00`):
/// it fills a buffer of 0x21C bytes with lines of 36 characters, broken
/// at spaces and padded with spaces (`^`, which switches the highlight,
/// is copied and not counted). Its first instruction is `push ebx`.
pub const WRAP: u32 = 0x0040_1A00;
pub const WRAP_BODY: u32 = 0x0040_1A01;
const WRAPPED_ROOM: usize = 0x21C;
const WRAP_LINE: usize = 36;

/// How many bytes that function writes for a text, its end included; it
/// does not ask whether they fit. `None` for a text it cannot break: one
/// with more than a line without a space.
pub fn wrapped_size(text: &[u8]) -> Option<usize> {
    let at = |place: usize| text.get(place).copied().unwrap_or(0);
    let (mut start, mut size) = (0, 0);
    loop {
        // A line's worth of characters, if the text has as many left.
        let (mut end, mut counted) = (start, 0);
        while counted < WRAP_LINE {
            match at(end) {
                0 => return Some(size + (text.len() - start) + 1),
                b'^' => {}
                _ => counted += 1,
            }
            end += 1;
        }
        match at(end) {
            // The line ends with a word: the next begins after the space.
            b' ' => {
                size += end - start;
                start = end + 1;
            }
            0 => {
                size += end - start;
                start = end;
            }
            // Inside a word: back to the space before it, and to the
            // last character before that space. The line is that much,
            // one space, and spaces up to its length.
            _ => {
                let mut last = end - 1;
                while at(last) != b' ' {
                    if last == start {
                        return None;
                    }
                    if at(last) != b'^' {
                        counted -= 1;
                    }
                    last -= 1;
                }
                let next = last + 1;
                while at(last) == b' ' {
                    if last == start {
                        return None;
                    }
                    counted -= 1;
                    last -= 1;
                }
                size += (last + 2 - start) + (WRAP_LINE - 1 - counted);
                start = next;
            }
        }
    }
}

/// In place of that function's first instruction: a text that names an
/// action is laid out with the keys named, by the function itself, if
/// what it writes then still fits its buffer. Its one argument is the
/// text.
pub fn wrap_named(m: &mut Machine) -> Result<(), Stop> {
    let esp = m.cpu.regs[4];
    let text = m.game_word(esp + 4)?;
    let bytes = text_at(m, text);
    let named = named_text(m, &bytes, Typeface::Levels)?;
    let fits = |named: &Vec<u8>| wrapped_size(named).is_some_and(|size| size <= WRAPPED_ROOM);
    if let Some(named) = named.filter(fits) {
        let named = m.os.kept_string(&mut m.memory, &named);
        m.set_game_word(esp + 4, named)?;
    }
    // The instruction this stands for.
    m.set_game_word(esp - 4, m.cpu.regs[3])?;
    m.cpu.regs[4] = esp - 4;
    m.cpu.instructions += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    /// The reference's bindings when nothing was changed, by the names
    /// its table has.
    fn defaults(action: u32) -> Option<Bound> {
        let name: &[u8] = match action {
            action::JUMP => b"space",
            action::FIRE => b"lcontrol",
            action::SPIN => b"lshift",
            action::CAMERA_LEFT => b"del",
            action::CAMERA_RIGHT => b"next",
            action::VISOR => b"tab",
            action::TARGET_LOCK => b"q",
            action::CANCEL => b"x",
            _ => return None,
        };
        Some(Bound::Key(name.to_vec()))
    }

    fn with(text: &[u8], mut bound: impl FnMut(u32) -> Option<Bound>) -> Option<String> {
        let named = named(text, &mut bound, &|name| can_draw(name, Typeface::Levels, true));
        named.map(|named| String::from_utf8_lossy(&named).into_owned())
    }

    #[test]
    fn the_words_that_name_an_action_become_the_keys_name() {
        let named = |text: &[u8]| with(text, defaults);
        assert_eq!(named(b"press jump to continue").as_deref(), Some("press space to continue"));
        assert_eq!(named(b"press jump").as_deref(), Some("press space"));
        assert_eq!(named(b"jump to select").as_deref(), Some("space to select"));
        assert_eq!(named(b"press jump to select").as_deref(), Some("press space to select"));
        assert_eq!(named(b"cancel to go back").as_deref(), Some("x to go back"));
        assert_eq!(named(b"jump:select  cancel:go back").as_deref(), Some("space:select  x:go back"));
        assert_eq!(named(b"jump:save  cancel:continue").as_deref(), Some("space:save  x:continue"));
        // Only where the word names the key.
        assert_eq!(
            named(b"if you jump at a bar. press jump when you have left the bar to jump farther.").as_deref(),
            Some("if you jump at a bar. press space when you have left the bar to jump farther.")
        );
        assert_eq!(
            named(b"if you press the jump button once and then press it again you can do an extended jump.")
                .as_deref(),
            Some("if you press space once and then press it again you can do an extended jump.")
        );
        assert_eq!(
            named(
                b"if you press the fire button you can attack. if you press the spin button you can \
                  attack with your spin attack. hold down the button. objects that are fired at you."
            )
            .as_deref(),
            Some(
                "if you press lcontrol you can attack. if you press lshift you can attack with your \
                 spin attack. hold down the button. objects that are fired at you."
            )
        );
        assert_eq!(
            named(
                b"by using your visor view. press the visor toggle button to activate the view. then \
                  press the target lock button to swap, then press fire to use your laser."
            )
            .as_deref(),
            Some(
                "by using your visor view. press tab to activate the view. then press q to swap, then \
                 press lcontrol to use your laser."
            )
        );
        // The highlight stays around the name.
        assert_eq!(
            named(b"the ^stomp^ icon by pressing jump and then pressing ^spin^ while you are in the air.")
                .as_deref(),
            Some("the ^stomp^ icon by pressing space and then pressing ^lshift^ while you are in the air.")
        );
        assert_eq!(
            named(b"holding down the ^jump^ button and letting go of the ^jump^ button.").as_deref(),
            Some("holding down ^space^ and letting go of ^space^.")
        );
        assert_eq!(
            named(b"passive camera will not turn. the camera left and right buttons turn the ^camera^")
                .as_deref(),
            Some("passive camera will not turn. del and next turn the ^camera^")
        );
        // The text that lacks the name, and its twin.
        assert_eq!(
            named(b"in visor view using the  button and you can launch the hook by pressing fire!")
                .as_deref(),
            Some("in visor view using q and you can launch the hook by pressing lcontrol!")
        );
        assert_eq!(
            named(b"in visor view using the target lock button and by pressing fire!").as_deref(),
            Some("in visor view using q and by pressing lcontrol!")
        );
        // The Italian build's texts, by its own wordings.
        assert_eq!(
            named(b"premi il tasto salto per continuare").as_deref(),
            Some("premi space per continuare")
        );
        assert_eq!(named(b"tasto salto:selezionare").as_deref(), Some("space:selezionare"));
        assert_eq!(
            named(b"premendo il tasto di fuoco puoi attaccare con il laser.").as_deref(),
            Some("premendo lcontrol puoi attaccare con il laser.")
        );
        // Texts that use the words otherwise, and a language without wordings.
        for text in [
            &b"jump onto it and it will fall to the ground."[..],
            b"you can jump on the plane from the central pole.",
            b"^stomp^ the buttons to raise and lower the water level.",
            b"return to accept, esc to cancel",
            b"jump/change",
            b"pause menu",
            b"appuyez sur saut pour continuer",
            b"calpesta il pulsante per afferrare il ^gettone^.",
            b"puoi saltare sull'aereo dal pilastro centrale.",
            b"press jumper",
            b"compress jump",
            b"",
        ] {
            assert_eq!(named(text), None, "{}", String::from_utf8_lossy(text));
        }
    }

    #[test]
    fn the_name_follows_the_binding() {
        let rebound = |action| match action {
            action::JUMP => Some(Bound::Key(b"return".to_vec())),
            action::FIRE => Some(Bound::Button(0)),
            action::SPIN => Some(Bound::Button(2)),
            action::CAMERA_LEFT => Some(Bound::Key(b"joy 7".to_vec())),
            other => defaults(other),
        };
        assert_eq!(with(b"press jump to continue", rebound).as_deref(), Some("press return to continue"));
        assert_eq!(
            with(b"if you press the fire button you can attack with your laser.", rebound).as_deref(),
            Some("if you press the left mouse button you can attack with your laser.")
        );
        assert_eq!(
            with(b"by pressing jump and then pressing ^spin^ while you are in the air.", rebound).as_deref(),
            Some("by pressing return and then pressing ^the middle mouse button^ while you are in the air.")
        );
        assert_eq!(
            with(b"the camera left and right buttons turn the ^camera^", rebound).as_deref(),
            Some("joy 7 and next turn the ^camera^")
        );
    }

    #[test]
    fn an_action_bound_to_nothing_keeps_its_words() {
        assert_eq!(with(b"press jump to continue", |_| None), None);
        let no_jump = |action| defaults(action).filter(|_| action != action::JUMP);
        assert_eq!(with(b"jump:select  cancel:go back", no_jump).as_deref(), Some("jump:select  x:go back"));
        // Both names of a wording, or neither.
        let no_right = |action| defaults(action).filter(|_| action != action::CAMERA_RIGHT);
        assert_eq!(with(b"the camera left and right buttons turn the ^camera^", no_right), None);
        // A name the typeface cannot draw is no name.
        let arrow = |action| defaults(action).map(|_| Bound::Key(b"A".to_vec()));
        assert_eq!(with(b"press jump to continue", arrow), None);
    }

    #[test]
    fn names_are_drawn_where_the_typeface_has_them() {
        for typeface in [Typeface::Large, Typeface::Small, Typeface::Levels] {
            for one_table in [false, true] {
                assert!(can_draw(b"space", typeface, one_table));
                assert!(can_draw(b"the left mouse button", typeface, one_table));
                // The arrows are the small typeface's.
                assert_eq!(can_draw(b"A", typeface, one_table), typeface == Typeface::Small);
                assert_eq!(can_draw(b"pov D", typeface, one_table), typeface == Typeface::Small);
                // Digits come with the one table.
                assert_eq!(can_draw(b"joy 1", typeface, one_table), one_table);
                assert!(!can_draw(b"^", typeface, one_table));
                assert!(!can_draw(b"%", typeface, one_table));
            }
        }
    }

    #[test]
    fn a_box_has_room_for_the_characters_its_width_holds() {
        // The reference's two boxes, and the Italian pause menu's.
        assert_eq!(characters_in(0xC_0000), 15);
        assert_eq!(characters_in(0x16_6000), 27);
        assert_eq!(characters_in(0x16_8000), 28);
    }

    #[test]
    fn a_line_longer_than_its_room_is_set_closer() {
        // As the game's function: from the middle less four a letter.
        assert_eq!(levels_line(14, 0xA0, 15), (0xA0 - 4 * 14, 256 * 8));
        assert_eq!(levels_line(15, 0xA0, 15), (100, 256 * 8));
        assert_eq!(levels_line(22, 0xA0, 40), (0xA0 - 4 * 22, 256 * 8));
        // "lcontrol to select" in the pause menu's box: within its 120.
        // (from 100 to 220).
        for letters in 16..40 {
            let (first, step) = levels_line(letters, 0xA0, 15);
            let last = first + (letters as i32 - 1) * step / 256;
            assert!(first >= 100 && last + 8 <= 220 && step < 256 * 8, "{letters}");
        }
        assert_eq!(levels_line(18, 0xA0, 15), (101, 1686));
        assert_eq!(levels_line(0, 0xA0, 15), (0xA0, 256 * 8));
    }

    #[test]
    fn the_size_of_a_wrapped_text_is_the_games() {
        // Shorter than a line: the text and its end.
        assert_eq!(wrapped_size(b""), Some(1));
        assert_eq!(wrapped_size(b"hello buzz"), Some(11));
        // Exactly a line, and a line then a space.
        let line = [b'a'; 36];
        assert_eq!(wrapped_size(&line), Some(37));
        assert_eq!(wrapped_size(&[&line[..], b" b"].concat()), Some(36 + 2));
        // Broken inside a word: the line is padded to its length.
        let text = [&[b'a'; 30][..], b" bbbbbbbbbb cc"].concat();
        assert_eq!(wrapped_size(&text), Some(36 + 14));
        // The highlight's sign is copied and not counted.
        let text = [&[b'a'; 28][..], b" ^b^ bbbbbbbbbb cc"].concat();
        assert_eq!(wrapped_size(&text), Some(38 + 14));
        // Several spaces before the break are one.
        let text = [&[b'a'; 30][..], b"   bbbbbbbbbb"].concat();
        assert_eq!(wrapped_size(&text), Some(36 + 11));
        // A word longer than a line cannot be broken.
        assert_eq!(wrapped_size(&[b'a'; 40]), None);
        assert_eq!(wrapped_size(&[&[b'a'; 10][..], b" ", &[b'b'; 40][..]].concat()), None);
    }

    /// A machine with the game's two tables: the bindings given, and
    /// names for some codes.
    fn machine(bindings: &[(u32, u32)]) -> Machine {
        let mut m = testing::machine();
        m.memory.map(BINDINGS & !0xFFF, 0x1000);
        m.memory.map(NAMES & !0xFFF, 0x1000);
        for (entry, at) in (BINDINGS..BINDINGS_END).step_by(8).enumerate() {
            let (code, mask) = bindings.get(entry).copied().unwrap_or((0xFFFF_FFFF, 0));
            m.memory.write(at, 4, code).unwrap();
            m.memory.write(at + 4, 4, mask).unwrap();
        }
        let names: [(&[u8], u32); 5] =
            [(b"return", 0x1C), (b"space", 0x39), (b"lcontrol", 0x1D), (b"f1", 0x3B), (b"joy 1", 0x400)];
        for (entry, (name, code)) in names.into_iter().enumerate() {
            let text = m.os.string(&mut m.memory, name);
            m.memory.write(NAMES + 8 * entry as u32, 4, text).unwrap();
            m.memory.write(NAMES + 8 * entry as u32 + 4, 4, code).unwrap();
        }
        m
    }

    fn key(name: &[u8]) -> Option<Bound> {
        Some(Bound::Key(name.to_vec()))
    }

    #[test]
    fn what_an_action_is_bound_to_is_read_from_the_games_table() {
        // The first key of the table for exactly that action.
        let table = [(0x2D, 0x1000), (0x39, action::JUMP), (0x1D, action::FIRE), (0x3B, action::JUMP)];
        let mut m = machine(&table);
        assert_eq!(bound_to(&mut m, action::JUMP).unwrap(), key(b"space"));
        assert_eq!(bound_to(&mut m, action::FIRE).unwrap(), key(b"lcontrol"));
        // A key before a joystick's button, wherever each stands.
        let mut m = machine(&[(0x400, action::JUMP), (0x1C, action::JUMP)]);
        assert_eq!(bound_to(&mut m, action::JUMP).unwrap(), key(b"return"));
        let mut m = machine(&[(0x400, action::JUMP)]);
        assert_eq!(bound_to(&mut m, action::JUMP).unwrap(), key(b"joy 1"));
        // A key the game has no name for is passed over.
        let mut m = machine(&[(0x77, action::JUMP), (0x3B, action::JUMP)]);
        assert_eq!(bound_to(&mut m, action::JUMP).unwrap(), key(b"f1"));
        // Nothing in the table: the mouse's button, if the mouse is a control.
        let mut m = machine(&[(0x39, action::JUMP)]);
        assert_eq!(bound_to(&mut m, action::FIRE).unwrap(), Some(Bound::Button(0)));
        assert_eq!(bound_to(&mut m, action::VISOR).unwrap(), Some(Bound::Button(1)));
        assert_eq!(bound_to(&mut m, action::SPIN).unwrap(), Some(Bound::Button(2)));
        assert_eq!(bound_to(&mut m, action::TARGET_LOCK).unwrap(), None);
        m.os.controls.buttons[1] = Binding::Action(action::SPIN);
        assert_eq!(bound_to(&mut m, action::VISOR).unwrap(), None);
        assert_eq!(bound_to(&mut m, action::SPIN).unwrap(), Some(Bound::Button(1)));
        m.os.mods.set(MOUSE_CONTROLS, false).unwrap();
        assert_eq!(bound_to(&mut m, action::FIRE).unwrap(), None);
    }

    #[test]
    fn a_rebinding_changes_the_text_that_is_pushed() {
        // A place's `push` in the code, and its text in the data.
        let site = PLACES[0].site;
        let mut m = machine(&[(0x39, action::JUMP)]);
        m.memory.map(site & !0xFFF, 0x1000);
        let text = m.os.string(&mut m.memory, b"jump:select  cancel:go back");
        m.memory.write(site + 1, 4, text).unwrap();
        let stack = m.scratch(0x100) + 0x80;
        let pushed = |m: &mut Machine| {
            (m.cpu.eip, m.cpu.regs[4]) = (site, stack);
            take_text(m).unwrap();
            assert_eq!(m.cpu.regs[4], stack - 4);
            let pushed = m.memory.read(stack - 4, 4).unwrap();
            String::from_utf8(text_at(m, pushed)).unwrap()
        };
        assert_eq!(pushed(&mut m), "space:select  cancel:go back");
        // The game's controls screen binds jump to another key.
        m.memory.write(BINDINGS, 4, 0x1C).unwrap();
        assert_eq!(pushed(&mut m), "return:select  cancel:go back");
        // And to nothing: the text as it is, at its own address.
        m.memory.write(BINDINGS + 4, 4, 0).unwrap();
        assert_eq!(pushed(&mut m), "jump:select  cancel:go back");
        assert_eq!(m.memory.read(stack - 4, 4), Some(text));
        // A text that would not fit its place stays as it is.
        let long = [&[b'a'; 50][..], b" press jump"].concat();
        let text = m.os.string(&mut m.memory, &long);
        m.memory.write(site + 1, 4, text).unwrap();
        m.memory.write(BINDINGS + 4, 4, action::JUMP).unwrap();
        assert_eq!(pushed(&mut m).len(), long.len());
        assert_eq!(m.memory.read(stack - 4, 4), Some(text));
    }

    #[test]
    fn every_place_and_hint_has_its_replacement() {
        use crate::game::{Addresses, REPLACEMENTS};
        let of = |function: fn(&mut Machine) -> Result<(), Stop>| -> Vec<(u32, Option<u32>)> {
            let mut places: Vec<_> = REPLACEMENTS
                .iter()
                .filter(|replacement| replacement.function as usize == function as usize)
                .map(|replacement| ((replacement.address)(&Addresses::REFERENCE), replacement.resume))
                .collect();
            places.sort_unstable();
            places
        };
        let mut places: Vec<_> =
            PLACES.iter().map(|place| (place.site, Some(place.site + PUSH_LENGTH))).collect();
        places.sort_unstable();
        assert_eq!(of(take_text), places);
        let mut hints: Vec<_> = BOXED_HINTS.iter().map(|hint| (hint.site, Some(hint.next))).collect();
        hints.sort_unstable();
        assert_eq!(of(draw_boxed_hint), hints);
    }
}
