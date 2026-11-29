//! The catalogue of modifications (ADR 0004).
//!
//! Everything the port does differently from the original game is listed
//! here, with an identifier and a switch. With every entry off, the port
//! behaves like the original.

/// What kind of change a modification is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Corrects a defect of the original.
    Fix,
    /// Presentation only.
    Graphics,
    /// Changes what happens in the game.
    Gameplay,
    /// Adds or removes something around the game.
    Feature,
}

#[derive(Debug)]
pub struct Modification {
    pub id: &'static str,
    pub class: Class,
    /// Whether results of the simulation can differ with it on.
    pub affects_simulation: bool,
    pub enabled_by_default: bool,
    pub summary: &'static str,
}

pub const SKIP_MODE_SELECT: &str = "skip-mode-select";

pub const LANGUAGE: &str = "language";
pub const MENU_ARROWS_BY_TEXT: &str = "menu-arrows-by-text";
pub const MENU_LOAD_SAVE_WORDING: &str = "menu-load-save-wording";
pub const ONE_TYPEFACE: &str = "one-typeface";
pub const MENU_LOAD_BEFORE_OPTIONS: &str = "menu-load-before-options";
pub const MOUSE_CONTROLS: &str = "mouse-controls";
pub const ORBIT_CAMERA: &str = "orbit-camera";
pub const WALKING_KEYS: &str = "walking-keys";
pub const RENDER_SCALE: &str = "render-scale";
pub const DRAW_DISTANCE: &str = "draw-distance";
pub const THIRTY_FRAMES: &str = "thirty-frames";
pub const STEADY_PACE: &str = "steady-pace";
pub const RETURN_ACCEPTS: &str = "return-accepts";
pub const VISOR_KEEPS_VIEW: &str = "visor-keeps-view";
pub const VISOR_ANYWHERE: &str = "visor-anywhere";
pub const WALK_IN_VISOR: &str = "walk-in-visor";
pub const STRAIGHT_SHOTS: &str = "straight-shots";
pub const VISOR_PASSAGE: &str = "visor-passage";
pub const VISOR_SWAY: &str = "visor-sway";
pub const FAR_ENEMIES: &str = "far-enemies";
pub const NAMED_KEYS: &str = "named-keys";
pub const BRIEF_NOTICES: &str = "brief-notices";

pub static CATALOGUE: &[Modification] = &[
    Modification {
        id: ONE_TYPEFACE,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "Text in the three typefaces (large, small, levels') is drawn by one function with one table from character to \
                  glyph, for every language, from one atlas put together from all the discs at hand, with \
                  every sign any of them has, each once (ADR 0016): the hyphen, the accents and the signs \
                  of each language are there for every language. It also draws the digits and signs the \
                  original's function leaves out though the typeface has them (the stroke among them), \
                  lays out texts with line breaks, and sets a line closer when it is too wide. English \
                  texts come out as in the original, pixel for pixel.",
    },
    Modification {
        id: MENU_LOAD_SAVE_WORDING,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "The main menu's entry for loading and saving reads \"load/save\" (in Italian \
                  \"carica/salva\", in French \"charger/sauvegarder\", in Spanish \"cargar/guardar\"), \
                  where the original has \"load game\" and the other languages \
                  \"carica-salva opzioni\", \"charger-sauvegarder\", \"cargar-guardar\". Needs one-typeface for the stroke. Decided by the owner.",
    },
    Modification {
        id: MENU_ARROWS_BY_TEXT,
        class: Class::Fix,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "What a menu draws beside the entry chosen follows that entry's text, worked out when \
                  it is drawn. The two arrows of the main menu stand beside the text wherever it begins \
                  and ends, and go from one width to the other as they move; the original draws them at \
                  two fixed places that suit its first entry, ten letters long: beside a shorter entry \
                  they stand far off, and on a longer one (in other languages) they fall on the text. \
                  The two pointers of the options menu stand where the original has them, and further \
                  apart where an entry is wider than the original's widest, twenty letters.",
    },
    Modification {
        id: MENU_LOAD_BEFORE_OPTIONS,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "In the main menu the entry for loading and saving comes before the options (the \
                  original has the options second and loading third), in every language. Decided by the \
                  owner.",
    },
    Modification {
        id: MOUSE_CONTROLS,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "The mouse's buttons are controls (ADR 0021): where the game has read its devices and made its \
                  mask of actions, the actions bound to the buttons held are added. By default the left button \
                  fires, the middle one spins, and the right one holds the visor view (first person) for as long \
                  as it is held, where the key for it is a switch. The options have a fifth entry, \"mouse and \
                  camera\" (in the game's language), whose page is made after the graphics page: the mouse's \
                  sensitivity in ten steps, the vertical axis inverted or not, and the right button holding \
                  the visor or spinning. What is set there, and the camera chosen in the pause menu, is kept \
                  in retold.ini in the state directory. The original takes no notice of the mouse and has \
                  four options; with the mouse left alone and the options not opened nothing differs.",
    },
    Modification {
        id: RENDER_SCALE,
        class: Class::Graphics,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "Triangles are drawn at a finer grain than the game's picture (ADR 0014): three by three \
                  texels to each of its pixels unless --scale says otherwise, so 1920 by 1440 for the \
                  game's 640 by 480. Edges lose their steps and no longer jump as the view moves; \
                  textures and everything the game draws in rectangles (menus' pictures, copies, fills) \
                  keep their own pixels. Where the game reads the picture back it gets its own size, \
                  each pixel the mean of its texels. The original draws at the size of the display mode.",
    },
    Modification {
        id: DRAW_DISTANCE,
        class: Class::Graphics,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "Scenery, the objects drawn with it, and coins are drawn from farther away (ADR 0022): \
                  three times the original's distances unless --distance says otherwise, up to the \
                  world's far plane. The original ends its detailed scenery 6500 units from the camera \
                  (12000 at its own high detail) and its coins at about 6650. Only tests that decide \
                  drawing are changed: a coin is still picked up only where the original would have \
                  drawn it. Enemies are far-enemies' matter. Drawing more is more of the game's code run in a frame, and the \
                  machine's clock is its instructions: frames take longer on it, as on a slower computer.",
    },
    Modification {
        id: FAR_ENEMIES,
        class: Class::Graphics,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "Enemies and characters are drawn from farther away than the game sees them (ADR 0022): \
                  within four times their range times the factor of draw-distance, if they are alive, \
                  in a room that was drawn and in view. The picture only: the game does not update one \
                  until its own rule wakes it, so from afar they stand as they were left and do not \
                  move. The original draws an enemy only while it updates it. Like draw-distance it \
                  costs time on the machine's clock. Decided by the owner.",
    },
    Modification {
        id: STEADY_PACE,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "The game's time step is the nearest whole number of sixtieths of a second to the time \
                  the last frame took (ADR 0023). The original counts the sixtieths in the whole \
                  milliseconds it measured and adds one unless they come out exactly, so that a frame \
                  of one picture of the screen, 16 or 17 milliseconds by the clock, is now one sixtieth \
                  and now two: on a machine fast enough it wavers between sixty frames a second and \
                  thirty. With this it shows a steady sixty, and what moves goes at the pace it has at \
                  thirty (the character's walk was measured: within two parts in a hundred).",
    },
    Modification {
        id: THIRTY_FRAMES,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: false,
        summary: "The game shows a steady thirty frames a second (ADR 0023): its time step, which it sets \
                  from how long the last frame took (one to four sixtieths of a second) and waits out, \
                  is kept from being less than two sixtieths. The original shows sixty when its work \
                  fits in a sixtieth and thirty, twenty or fifteen when it does not, changing from one \
                  to another as the work does, and what moves does not move quite the same at each. \
                  With it off, on a fast machine, the game shows sixty.",
    },
    Modification {
        id: VISOR_KEEPS_VIEW,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "Entering the visor (first person) keeps the view the camera had (ADR 0021): the \
                  character is turned to where the camera looked, and the aim starts at the camera's \
                  tilt. The original turns the view to where the character faces, and level, so that \
                  with the camera turned away from him the view swings round on aiming. Decided by the \
                  owner.",
    },
    Modification {
        id: RETURN_ACCEPTS,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "Return accepts in menus and prompts, beside the space bar (ADR 0021): a press of Return \
                  (or the number pad's Enter) that begins while a menu, a loading screen's prompt, a \
                  dialogue or the pause menu is up counts as the menus' accept, and not as the action \
                  Return is bound to, until the key is let go. In the original accepting is the jump's \
                  key alone, and Return in the pause menu closes it and opens it again. While the \
                  character is played Return is what it was. Decided by the owner.",
    },
    Modification {
        id: VISOR_ANYWHERE,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "The visor (first person) can be entered while walking, jumping or falling, and the \
                  character keeps his speed (ADR 0021). The original enters it only on the ground and \
                  stops him. It still stays out under water, on a pole, in a long fall and in the other \
                  states that keep it out, since its view assumes an upright character. Decided by the \
                  owner.",
    },
    Modification {
        id: WALK_IN_VISOR,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "In the visor (first person) the directions walk the character, forwards, backwards and \
                  sideways across the view, at half his pace, and the mouse alone aims (ADR 0021). In the \
                  original the directions turn the aim there and the character stands, and holding one \
                  lets go of a target. Decided by the owner.",
    },
    Modification {
        id: STRAIGHT_SHOTS,
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "A shot fired outside the visor goes straight where the character faces, a little off: \
                  up to two thirds of a degree standing and about four degrees running (ADR 0021). In \
                  the original the game helps: it steers the shot to the object nearest his facing, or \
                  turns him towards it. In the visor a shot goes where it is aimed while he stands, \
                  as before, and is scattered by his speed while he moves (he walks there with \
                  `walk-in-visor`). Decided by the owner.",
    },
    Modification {
        id: BRIEF_NOTICES,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "The two notices shown when the game starts, on trademarks and on its rating, can be \
                  ended by a press of jump, fire, spin or cancel once they have been shown for a \
                  second, with the fade to black they end with anyway. In the original a press ends \
                  them only after five seconds; left alone they stay their ten seconds here too. \
                  Decided by the owner.",
    },
    Modification {
        id: VISOR_PASSAGE,
        class: Class::Graphics,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "Going between the third person and the visor is a short dissolve (ADR 0021): the \
                  picture of the view left is laid over the pictures of the view entered, fainter each \
                  time, for a fifth of a second. The original cuts from one to the other. The way in \
                  needs visor-anywhere. Decided by the owner.",
    },
    Modification {
        id: NAMED_KEYS,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "Where a text names an action, it names the key the action is bound to now (ADR 0021): \
                  \"press space to continue\" for the original's \"press jump to continue\", \"if you \
                  press lcontrol you can attack with your laser\" for \"if you press the fire button\". \
                  The name is the one the game's controls screen shows, read from the game's table of \
                  bindings when the text is drawn, so it follows a rebinding: the first key bound to \
                  the action, else the first joystick button, else the mouse's button (mouse-controls). \
                  In the title's and the dialogue box's prompts, the hints under the options, the \
                  screens for loading and saving, the pause menu and the token prompt (set closer \
                  there if the line outgrows the box), and the hints and characters' words of the \
                  levels, which the game's own function then lays out. Where a name would not fit, \
                  cannot be drawn by the typeface (the arrows outside the small one; digits and signs \
                  without one-typeface), or the action is bound to nothing, the text is the \
                  original's. English texts only so far: in another language the texts are that \
                  language's own, unchanged. Decided by the owner.",
    },
    Modification {
        id: VISOR_SWAY,
        class: Class::Graphics,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "The visor's view sways a little (ADR 0021): slowly up and down with the character's \
                  breath while he stands, and with his steps, more and quicker and leaning from side to \
                  side, while he walks. In the original the view is still. It needs orbit-camera. \
                  Decided by the owner.",
    },
    Modification {
        id: WALKING_KEYS,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "W, A, S and D walk, beside the arrows (ADR 0021): where the game has read its devices, \
                  the directions of those keys held are added to its mask of actions, as its own keys' \
                  are. The arrows and every binding of the game's own stay as they are; the original \
                  has nothing on those four keys. Decided by the owner.",
    },
    Modification {
        id: ORBIT_CAMERA, // (the name is from when it was a camera of its own)
        class: Class::Gameplay,
        affects_simulation: true,
        enabled_by_default: true,
        summary: "The player turns the game's camera, with the mouse or a joypad's second stick (ADR 0021): \
                  his turn is added to the camera's two angles before the game decides them, and what he \
                  set is kept where the game would undo it. The camera that does not turn by itself \
                  (\"passive\") stays where he puts it; the one that does (\"active\"), left alone for a \
                  second and a half, goes back behind the character as it does in the original. \
                  Everything else is the game's: the easing, the swinging away from walls, the scripted \
                  cameras. Looking up beyond the camera's lowest place tilts the view past the \
                  character. In the visor (first person) the mouse aims.",
    },
    Modification {
        id: LANGUAGE,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: false,
        summary: "The game in another language (ADR 0016), from the user's own disc of that language \
                  (TS2_LANGUAGE_DIR): Italian, French or Spanish, told by the disc. A language is data and \
                  nothing else: the places of the executable that refer to a text refer to the text that \
                  language's executable has in the same place; speech, movies and textures are read from \
                  that disc. Code, level data and timings stay the reference's. INCOMPLETE: only the \
                  large typeface of the menus is drawn the one way (one-typeface); in the other \
                  typefaces letters with accents are still wrong.",
    },
    Modification {
        id: SKIP_MODE_SELECT,
        class: Class::Feature,
        affects_simulation: false,
        enabled_by_default: true,
        summary: "The start-up \"Screen Mode Select\" window does not exist: the game's routine for it is \
              replaced by one that makes the choice the original proposes when nothing was saved (the \
              first hardware 3D device and the first mode at least 480 lines high: 640x480 at 16 bits, \
              full screen). Choices saved in toy2.cfg are ignored, since they index lists that differ \
              from one machine to another.",
    },
];

/// Which modifications are switched on for this run.
#[derive(Debug, Clone)]
pub struct Modifications {
    enabled: Vec<&'static str>,
}

impl Default for Modifications {
    fn default() -> Self {
        Modifications { enabled: CATALOGUE.iter().filter(|m| m.enabled_by_default).map(|m| m.id).collect() }
    }
}

impl Modifications {
    /// None switched on: the game as its executable is.
    pub fn none() -> Modifications {
        Modifications { enabled: Vec::new() }
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.enabled.contains(&id)
    }

    /// Switches a modification on or off. Fails for an unknown identifier.
    pub fn set(&mut self, id: &str, enabled: bool) -> Result<(), String> {
        let entry =
            CATALOGUE.iter().find(|m| m.id == id).ok_or_else(|| format!("unknown modification {id:?}"))?;
        self.enabled.retain(|&other| other != entry.id);
        if enabled {
            self.enabled.push(entry.id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_are_unique_and_switchable() {
        for (index, entry) in CATALOGUE.iter().enumerate() {
            assert!(CATALOGUE[..index].iter().all(|other| other.id != entry.id), "{} listed twice", entry.id);
        }
        let mut mods = Modifications::default();
        assert!(mods.is_enabled(SKIP_MODE_SELECT));
        mods.set(SKIP_MODE_SELECT, false).unwrap();
        assert!(!mods.is_enabled(SKIP_MODE_SELECT));
        assert!(mods.set("no-such-thing", true).is_err());
    }
}
