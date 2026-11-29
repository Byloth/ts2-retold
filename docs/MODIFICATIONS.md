# Modifications

Everything the port does differently from the original game (ADR 0004). The
source of truth is `crates/runtime/src/mods.rs`; `andy mods` prints the same
list. With every entry off the port behaves like the original.

| Identifier | Class | Affects simulation | On by default | What it does |
|---|---|---|---|---|
| `language` | feature | no | no | The game in another language (ADR 0016), from the user's own disc of that language (`TS2_LANGUAGE_DIR`): Italian, French or Spanish, told by the disc. A language is data and nothing else: the places of the executable that refer to a text refer to the text that language's executable has in the same place; speech, movies and textures are read from that disc. Code, level data and timings stay the reference's. **Incomplete**: only the large typeface of the menus is drawn the one way (`one-typeface`); in the other typefaces letters with accents are still wrong. |
| `one-typeface` | feature | no | yes | Text in the three typefaces (large, small, levels') is drawn by one function with one table from character to glyph, for every language, from one atlas put together from all the discs at hand, with every sign any of them has, each once (ADR 0016): the hyphen, the accents, `¿ ¡ Æ Œ Ç` are there for every language. It also draws the digits and signs the original's function leaves out though the typeface has them (the stroke among them), lays out texts with line breaks, and sets a line closer when it is too wide. English texts come out as in the original, pixel for pixel. |
| `menu-load-save-wording` | feature | no | yes | The main menu's entry for loading and saving reads "load/save" ("carica/salva", "charger/sauvegarder", "cargar/guardar"), where the original has "load game" and the other languages "carica-salva opzioni", "charger-sauvegarder", "cargar-guardar". Needs `one-typeface` for the stroke. Decided by the owner. |
| `menu-arrows-by-text` | fix | no | yes | What a menu draws beside the entry chosen follows that entry's text, worked out when it is drawn. The two arrows of the main menu stand beside the text wherever it begins and ends, and go from one width to the other as they move; the original draws them at two fixed places that suit its first entry, ten letters long: beside a shorter entry they stand far off, and on a longer one (in other languages) they fall on the text. The two pointers of the options menu stand where the original has them, and further apart where an entry is wider than the original's widest, twenty letters. |
| `menu-load-before-options` | feature | no | yes | In the main menu the entry for loading and saving comes before the options (the original has the options second and loading third), in every language. Decided by the owner. |
| `mouse-controls` | feature | no | yes | The mouse's buttons are controls (ADR 0021): where the game has read its devices and made its mask of actions, the actions bound to the buttons held are added. By default the left button fires, the middle one spins, and the right one holds the visor view (first person) for as long as it is held, where the key for it is a switch. The options have a fifth entry, "mouse and camera" (in the game's language), whose page is made after the graphics page: the mouse's sensitivity in ten steps, the vertical axis inverted or not, and the right button holding the visor or spinning. What is set there, and the camera chosen in the pause menu, is kept in `retold.ini` in the state directory. The original takes no notice of the mouse and has four options; with the mouse left alone and the options not opened nothing differs. |
| `render-scale` | graphics | no | yes | Triangles are drawn at a finer grain than the game's picture (ADR 0014): three by three texels to each of its pixels unless `--scale` says otherwise, so 1920 by 1440 for the game's 640 by 480. Edges lose their steps and no longer jump as the view moves; textures and everything the game draws in rectangles (menus' pictures, copies, fills) keep their own pixels. Where the game reads the picture back it gets its own size, each pixel the mean of its texels. The original draws at the size of the display mode. |
| `draw-distance` | graphics | yes | yes | Scenery, the objects drawn with it, and coins are drawn from farther away (ADR 0022): three times the original's distances unless `--distance` says otherwise, up to the world's far plane. The original ends its detailed scenery 6500 units from the camera (12000 at its own high detail) and its coins at about 6650. Only tests that decide drawing are changed: a coin is still picked up only where the original would have drawn it. Enemies are `far-enemies`' matter. Drawing more is more of the game's code run in a frame, and the machine's clock is its instructions: frames take longer on it, as on a slower computer. |
| `far-enemies` | graphics | yes | yes | Enemies and characters are drawn from farther away than the game sees them (ADR 0022): within four times their range times the factor of `draw-distance`, if they are alive, in a room that was drawn and in view. The picture only: the game does not update one until its own rule wakes it, so from afar they stand as they were left and do not move. The original draws an enemy only while it updates it. Like `draw-distance` it costs time on the machine's clock. Decided by the owner. |
| `steady-pace` | gameplay | yes | yes | The game's time step is the nearest whole number of sixtieths of a second to the time the last frame took (ADR 0023). The original counts the sixtieths in the whole milliseconds it measured and adds one unless they come out exactly, so that a frame of one picture of the screen, 16 or 17 milliseconds by the clock, is now one sixtieth and now two: on a machine fast enough it wavers between sixty frames a second and thirty. With this it shows a steady sixty, and what moves goes at the pace it has at thirty (the character's walk was measured: within two parts in a hundred). |
| `thirty-frames` | gameplay | yes | no | The game shows a steady thirty frames a second (ADR 0023): its time step, which it sets from how long the last frame took (one to four sixtieths of a second) and waits out, is kept from being less than two sixtieths. The original shows sixty when its work fits in a sixtieth and thirty, twenty or fifteen when it does not, changing from one to another as the work does, and what moves does not move quite the same at each. With it off, on a fast machine, the game shows sixty. |
| `visor-keeps-view` | gameplay | yes | yes | Entering the visor (first person) keeps the view the camera had (ADR 0021): the character is turned to where the camera looked, and the aim starts at the camera's tilt. The original turns the view to where the character faces, and level, so that with the camera turned away from him the view swings round on aiming. Decided by the owner. |
| `return-accepts` | feature | no | yes | Return accepts in menus and prompts, beside the space bar (ADR 0021): a press of Return (or the number pad's Enter) that begins while a menu, a loading screen's prompt, a dialogue or the pause menu is up counts as the menus' accept, and not as the action Return is bound to, until the key is let go. In the original accepting is the jump's key alone, and Return in the pause menu closes it and opens it again. While the character is played Return is what it was. Decided by the owner. |
| `visor-anywhere` | gameplay | yes | yes | The visor (first person) can be entered while walking, jumping or falling, and the character keeps his speed (ADR 0021). The original enters it only on the ground and stops him. It still stays out under water, on a pole, in a long fall and in the other states that keep it out, since its view assumes an upright character. Decided by the owner. |
| `walk-in-visor` | gameplay | yes | yes | In the visor (first person) the directions walk the character, forwards, backwards and sideways across the view, at half his pace, and the mouse alone aims (ADR 0021). In the original the directions turn the aim there and the character stands, and holding one lets go of a target. Decided by the owner. |
| `straight-shots` | gameplay | yes | yes | A shot fired outside the visor goes straight where the character faces, a little off: up to two thirds of a degree standing and about four degrees running (ADR 0021). In the original the game helps: it steers the shot to the object nearest his facing, or turns him towards it. In the visor a shot goes where it is aimed while he stands, as before, and is scattered by his speed while he moves (he walks there with `walk-in-visor`). Decided by the owner. |
| `brief-notices` | feature | no | yes | The two notices shown when the game starts, on trademarks and on its rating, can be ended by a press of jump, fire, spin or cancel once they have been shown for a second, with the fade to black they end with anyway. In the original a press ends them only after five seconds; left alone they stay their ten seconds here too. Decided by the owner. |
| `visor-passage` | graphics | yes | yes | Going between the third person and the visor is a short dissolve (ADR 0021): the picture of the view left is laid over the pictures of the view entered, fainter each time, for a fifth of a second. The original cuts from one to the other. The way in needs `visor-anywhere`. Decided by the owner. |
| `visor-sway` | graphics | no | yes | The visor's view sways a little (ADR 0021): slowly up and down with the character's breath while he stands, and with his steps, more and quicker and leaning from side to side, while he walks. In the original the view is still. It needs `orbit-camera`. Decided by the owner. |
| `named-keys` | feature | no | yes | Where a text names an action, it names the key the action is bound to now (ADR 0021): "press space to continue" for the original's "press jump to continue", "if you press lcontrol you can attack with your laser" for "if you press the fire button". The name is the one the game's controls screen shows, read from the game's table of bindings when the text is drawn, so it follows a rebinding: the first key bound to the action, else the first joystick button, else the mouse's button (`mouse-controls`). In the title's and the dialogue box's prompts, the hints under the options, the screens for loading and saving, the pause menu and the token prompt (set closer there if the line outgrows the box), and the hints and characters' words of the levels, which the game's own function then lays out. Where a name would not fit, cannot be drawn by the typeface (the arrows outside the small one; digits and signs without `one-typeface`), or the action is bound to nothing, the text is the original's. English texts only so far: in another language the texts are that language's own, unchanged. Decided by the owner. |
| `walking-keys` | feature | no | yes | W, A, S and D walk, beside the arrows (ADR 0021): where the game has read its devices, the directions of those keys held are added to its mask of actions, as its own keys' are. The arrows and every binding of the game's own stay as they are; the original has nothing on those four keys. Decided by the owner. |
| `orbit-camera` | gameplay | yes | yes | The player turns the game's camera, with the mouse or a joypad's second stick (ADR 0021): his turn is added to the camera's two angles before the game decides them, and what he set is kept where the game would undo it. The camera that does not turn by itself ("passive") stays where he puts it; the one that does ("active"), left alone for a second and a half, goes back behind the character as it does in the original. Everything else is the game's: the easing, the swinging away from walls, the scripted cameras. Looking up beyond the camera's lowest place tilts the view past the character. In the visor (first person) the mouse aims. |
| `skip-mode-select` | feature | no | yes | The start-up "Screen Mode Select" window does not exist: the game's routine for it is replaced by one that makes the choice the original proposes when nothing was saved (the first hardware 3D device and the first mode at least 480 lines high: 640×480 at 16 bits, full screen). Choices saved in `toy2.cfg` are ignored, since they index lists that differ from one machine to another. |

## How modifications attach

A modification that changes what the game's code does **replaces a function**
(`crates/runtime/src/game.rs`): when control reaches the function's address,
a native function runs in its place and returns to the caller. The original
is never executed, and a recompiled build leaves it out altogether. Addresses
are those of one exact build of the executable.

A replacement can also stand for **a stretch of code inside a function**:
it runs when control reaches the stretch's first instruction, and the game
goes on after the stretch. `menu-arrows-by-text` replaces the stretch of
the main menu (`0x437E61` to `0x437EAE`) that draws the two arrows: it
measures the text of the entry they are at (the large typeface sets its
letters 12 apart) and calls the game's own sprite function with the two
places worked out, where the original passes 64 and 240. The same
modification replaces the stretch of the options menu (`0x4375FB` to
`0x437620`) that draws its two pointers at 48 and 240.

A modification can also be **a change of the image** before it is loaded:
`menu-load-before-options` exchanges, in the main menu's code, the texts
of its second and third entry and the numbers it answers for them
(`crates/recomp/src/menu.rs`).

`skip-mode-select` replaces the function at `0x432020`. The replacement
writes the same records and variables the original leaves behind, following
the original's own default path; a unit test checks the selection rule.

With the modification off the original routine runs and its window would
have to be shown, which needs GDI text (`docs/BACKLOG.md`); until then the
machine stops at the first text output.

`named-keys` replaces no text and no text function: it stands where a
text that names an action is taken to be drawn (`crates/runtime/src/names.rs`).
Ten `push` instructions that hand such a text to a text function push
the text with the keys named instead (kept in the game's memory); the
first instruction of the function that lays a dialogue's text out
(`0x401A00`) gives it the text with the keys named, and the function then
breaks the lines as it always does; and three stretches draw their line
themselves, with the game's function for a character: the dialogue box's
"press jump to continue" (`0x401E20` to `0x401E72`) and the hints of the
pause menu and the token prompt (`0x4A027D` to `0x4A028C`, `0x49FF16` to
`0x49FF22`), which are set closer when the name makes them longer than
their box. Which words name an action is a list of wordings, tried
against the text; what the action is bound to is read from the game's
table (`0x529B10`) and named by the game's own table of names
(`0x4ED398`) each time.

`language` does not replace functions: it changes the image before it is
loaded (`crates/recomp/src/language.rs`) and says which files are read
from the other language's disc (`crates/runtime/src/files.rs`). The
addresses of the reference executable are paired with those of the other
build through their code (`crates/recomp/src/pairing.rs`), and each place
that refers to a text is made to refer to the text of the paired place.
Texts referred to from places that could not be aligned, because the code
around them differs, are told apart by their order between two aligned
places (`Hybrid::texts_between`): one for one, two of the other build as
the two lines of one text where it draws in two lines what the reference
draws in one, and a text right after an aligned one as a further line of
it. What cannot be told apart stays in English and is listed every time
the game is started.
Nothing else: no function and no table of the other build is taken, and
the code that runs, with its timings, is the reference's for every
language (ADR 0016, "A language is data").

`one-typeface` has three parts. When the game is started, the one atlas
of each typeface is put together from the discs at hand
(`crates/cli/src/atlas.rs`, `crates/recomp/src/typeface.rs`): the common
cells from the reference disc, then every other sign once, in a fixed
place, from the first disc that has it. What each disc's page holds is
written in the repository, page by page, known by the hash of its pixels.
The atlas takes the place of each disc's page as texture files are read
(`Files::texture_filter`), and the image gets a sheet record with all the
atlas's cells. Then the reference's text functions (`0x49B580` for the
large typeface, `0x49B2A0` and `0x49B3B0` for the small one, `0x49B630`
for a character of the levels' one, and the stretch `0x49D3DA` to
`0x49D57C` of `0x49D390`, which chooses the glyph of a text drawn in
quads) are replaced
by native ones (`crates/runtime/src/typeface.rs`) that lay a text out one
way and draw through one table from character to glyph, the same for
every language: with the English texts the pictures are the original's,
pixel for pixel.

`menu-load-save-wording` changes the image: the entry's text is the
project's own, in a section of its own (`crates/recomp/src/menu.rs`).

A language's game can itself be run as a comparison: `andy boot` runs the
Italian executable as it is (the addresses the runtime knows are translated
through the pairing), and the pictures of the two runs with the same input
are compared. Nothing of either executable is in the
repository: the image is computed from the two files when the game is
started.

## Not modifications

Choices about the machine the game runs on are not listed here, because the
original game also met different machines: the display adapter (ADR 0012),
Windows 98 and the install location (ADR 0011), the virtual clock.
