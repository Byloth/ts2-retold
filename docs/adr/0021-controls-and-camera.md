# ADR 0021: Controls and camera — the mouse among the actions, a camera turned by it

Status: accepted (2026-11-21), first part built

## Context

The owner wants the game played as third-person games are played now: the
mouse turns a camera that goes around the character, its buttons attack and
aim, a joypad works, and all of it can be set in the game's options. The
original's controls stay available, and with the modifications off the game
is the original (ADR 0004).

What the game does was read from its code first (`docs/CODE-DISCOVERY.md`,
"Controls" and "Camera"):

- One function a frame (`0x414AF0`) reads the keyboard and the first
  joystick and leaves **a mask of sixteen actions** (`0x529B00`), with an
  analogue pair for walking. Everything else reads that mask and works out
  by itself when an action went down. Its table of bindings holds keys and
  joystick buttons; the game takes no notice of the mouse.
- The camera that follows the character (`0x4045E0`) **already goes around
  it on a sphere**: an angle sideways, an elevation, a distance. The
  function first decides those (the "active" camera turns behind the
  character; the "passive" one waits for the camera's two actions; both
  swing away from walls and come back to one elevation), and its tail
  places the camera from them, pushes it out of walls and turns it to the
  character.
- The directions the character walks in are already taken from the
  camera's place: not from where the character faces.
- The visor (first person), the cameras the levels script and the pause
  take the camera over in the function that calls the follower, not in it.

## Decision

1. **The mouse joins the actions where the game has just made them**
   (`mouse-controls`): at the `ret` of `0x414AF0` the actions bound to the
   mouse's buttons are added to the mask. Nothing is made up further back:
   no key presses, no device the game did not ask for. The game's own
   reading of keyboard and joystick is untouched, and so is its table.
2. **A binding is "the action while held" or "the visor while held"**. On
   a key the game's visor is a switch; a mouse button holds it, as aiming
   is held in a first-person game: the action is given when the button and
   the view disagree, and only a visor the button put on is put away when
   the button is let go.
   Defaults: left fires, middle spins, right holds the visor.
3. **The orbit camera replaces the decision of the two angles and nothing
   else** (`orbit-camera`): the stretch `0x4046CE`–`0x4053B1` of the
   follower. The angles are the player's (the mouse's movement of the
   frame, and the camera's two actions as the passive camera takes them);
   the height looked at follows the character as in the original; one cast
   of the game's own collision from the character's head to the camera's
   place brings the camera nearer, as the original does; and the game's
   tail places the camera, told to put it exactly (its "snap" marks) and
   not ease it. The visor, the scripted cameras and the pause are reached
   as before, since they are chosen outside this function.
4. **The mouse goes by the clock of recorded input** (ADR 0017): what it
   moved between two reads of the keyboard is that frame's movement
   (`Input::frame_motion`), and recordings carry it (`move X Y WHEEL`) and
   the buttons (`press MOUSE_RIGHT`). A session with the mouse replays as
   one with the keyboard does.
5. **In the visor the mouse aims** (part of `orbit-camera`): where the
   visor's function is about to turn the aim by its two rates
   (`0x403FC1`), the mouse's movement of the frame turns it first, straight
   and not through the rates: sideways it turns the character, as the
   visor does, and up and down it moves the aim's elevation within the
   visor's own limits. The direction actions go on working beside it.
6. **The window holds the mouse while the game has it**: a press on the
   picture takes it (pointer hidden and held), F10 or leaving the window
   gives it back. The game is given the mouse's own movement, not the
   pointer's.

7. **W, A, S and D walk, beside the arrows** (`walking-keys`, decided by
   the owner): added to the mask one instruction before the mouse's
   buttons, from the keyboard as the function has just read it, with the
   analogue pair at a whole push as the function's own keys leave it.
8. **A joypad is the joystick the game already asks for.** The game
   enumerates joysticks, reads the first through DirectInput and has its
   own bindings for ten buttons and its own analogue walking; all the
   runtime adds is the device (`Input::pad`: six axes, sixteen buttons, a
   direction pad; a polled device with the second device interface, axes
   from 0 to 65535). This works with every modification off. On top of it
   `orbit-camera` reads the pad's second stick: past its rest it turns the
   camera, and the visor's aim, in proportion.
   Recordings carry the pad (`0 plug PAD`, `axis X -20000`, `press PAD_1`,
   `hat 2`), read 0 being before the game starts, when it looks for
   joysticks.

9. **The pause menu lists three cameras.** Its camera page is a list of
   the game's two; three short stretches make it a list of three: the
   number of entries the page has (`0x49F518`), the choice
   (`0x49F6C5`–`0x49F6FC`) and the drawing (`0x4A0132`–`0x4A0179`), with
   the game's own text function and shades. The third camera's name is the
   project's, in the game's language. Which of the three is chosen is kept
   in the runtime, beside the game's own bit for its two; with one of the
   game's cameras chosen the stretch of the follower runs as the game's
   code.

10. **The options have a fifth entry, "mouse and camera"** (part of
    `mouse-controls`; `crates/runtime/src/options.rs`). Not rows of the
    controls screen: each of those captures one control into the game's
    saved table, which has no room. The options screen is one function
    with its own loop (`0x4371B0`); five short stretches of it are
    replaced, each standing for the instructions it takes the place of:
    - `0x437407`–`0x437410`, the three instructions that keep down from
      going past the fourth entry: it stops at the fifth. The pointers
      need nothing: the word after the table of the four heights
      (`0x4F6BE4`) holds 145, the fifth's height at the same step;
    - `0x43768C`, the first instruction after the four entries are drawn:
      the fifth is drawn with the same function, at 145 + 14;
    - `0x437374`, the first instruction of what the loop sets aside on
      entering a page: the page takes its copy of the settings;
    - `0x43773C`, the first instruction of the loop's search for the page
      the pointers are at: at the fifth entry a frame of the page is done
      and the loop goes on as after any page (`0x4376AE`);
    - `0x4375BB`, the first instruction of what the loop does when a page
      is accepted: the copy becomes the settings and they are written
      down. Cancel needs nothing: the copy is dropped.

    The page follows the game's graphics page (`0x49CAA0`): the title, a
    row every 25 units from 0x4B, the row chosen blinking, the two arrows
    of sheet 0x38 going after it, that page's own two lines of help, its
    delay of 15 time steps between directions and its sounds. Its rows:
    the mouse's sensitivity (1 to 10; a step is 56 of `Controls::turn`,
    both axes, and the fourth is the 224 the mouse had), the vertical
    axis (normal or inverted), the right button (holding the visor, or
    spinning; the middle button spins either way). The rows are drawn
    with the small typeface's function that places a text (`0x49B3B0`),
    centred: the one that centres on the screen (`0x49B2A0`) has no
    digits and draws 1 to 4 as the buttons' icons. Accepting sets only
    what a row was moved on.
    The pointers of `menu-arrows-by-text` take the fifth entry's width
    into account.
11. **The settings are kept between sessions** in `retold.ini` in the
    state directory, beside the game's saves, not in the game's saved
    block. It is read when the machine's system is made (`Os::new`), and
    written when the page is accepted and when a camera is chosen in the
    pause menu. No file means the defaults. Lines of `key=value`; `#`
    starts a comment; a line that is not a known key with one of its
    values is passed over and leaves that setting as it is:

    ```ini
    mouse_sensitivity=4      # 1 to 10
    vertical_inverted=no     # yes, no
    left_button=fire         # nothing, visor (while held), fire, spin
    right_button=visor
    middle_button=spin
    fourth_button=nothing
    camera=orbit             # orbit, game (one of the game's two)
    ```

    Which of the game's two cameras is the game's to remember (its bit is
    saved with the game). `boot` prints the settings it read.

12. **Looking up tilts the view; the camera stays above the ground**
    (2026-11-27, after the owner played with it). Lowered to look up, the
    camera met the floor, came right up to the character's helmet and
    still did not see far up; on stairs it went into the steps, and at
    times outside the room, with nothing drawn around the character. The
    player's view up and down is now a number of its own: down to a
    little above the ground (-0x60) it is the camera's elevation, as
    before; below that the camera stays there and the view is tilted up
    instead, past the character, as far as -0x300 in all. The tilt is
    added to the camera's rotation where the follower's function returns
    (`0x405825`) and taken off before it next runs, so that the game's own
    easing of that rotation goes on from its own value.

13. **No third camera: the player turns the game's own two**
    (2026-11-29; the owner's notes 2 and 3 after playing). The camera
    that "orbited" replaced the game's decision of the two angles, and so
    left out what that decision does besides (the swinging away from
    walls, the easing), was abrupt, and stood as a third choice in the
    pause menu that behaved like the passive one. Points 3 and 9 above
    are withdrawn. Now:
    - before the game decides the angles (`0x4046CE`, one instruction),
      the player's turn of the frame is added to them;
    - where all the branches of that decision arrive (`0x4053B1`, one
      instruction), what the player set is put back over what the game
      changed: the view up and down for as long as it is kept, and for the
      active camera the angle sideways while he is turning it or has done
      within a second and a half;
    - the game then places the camera as it always does, eased;
    - the **passive** camera stays where the player puts it; the
      **active** one, left alone for a second and a half, goes back behind
      the character and to its own height, as the game's does. Turning the
      camera also starts again the game's own count of how long the
      character has stood still, as the camera's two actions do.
    The pause menu has its two cameras again, the settings file no longer
    names a camera, and the modification is still `orbit-camera`.

14. **Entering the visor keeps the camera's view** (`visor-keeps-view`,
    the owner's note 4). Where the visor's function sets its view on
    entering (`0x403934` to `0x403945`), the original turns it to where
    the character faces, and level; now the character is turned to the
    camera's angle sideways (the camera stands behind that angle and
    looks along it) and the aim starts at the camera's own tilt, within
    the visor's limits. Seen in a recording against the original: with
    the camera turned a quarter away from the character, the view on
    aiming stays where it was, where the original's swings back.

15. **Return accepts in menus** (`return-accepts`, the owner's note 1).
    The menus read two words, this frame's mask of actions and the last
    one's, kept by `0x452180`; accepting is the jump's action. At that
    function's `ret` a press of Return that began while a menu or a prompt
    was up gives the mask the accept and takes from it the action Return
    is bound to (the pause menu's), until the key is let go; and where the
    character's pad word is made from the mask (`0x49EBA5`) an accept that
    is Return's alone is left out. "A menu or a prompt is up" is read from
    the game's state: the scene is not a level's, or in a level it is
    paused, a loading screen is up, a dialogue or a token's prompt waits.
    Return is the key itself and not whatever is bound to the pause menu.
    `UNVERIFIED`: the dialogue box and the token's prompt, which no
    recording reaches.

16. **The visor at any moment, walking in it, and shots without help**
    (the owner's notes 5, 7 and 6; three modifications, each changing the
    game). What the game does was read first (`docs/CODE-DISCOVERY.md`,
    "The visor").
    - `visor-anywhere`: the stretch of the character's update that takes
      a press of the visor's action (`0x436872` to `0x4368AF`) enters the
      visor in the air as on the ground, and no longer stops the
      character. It stays out under water and in the states whose bit
      keeps it out (a pole, a long fall or the stun of landing, a stomp,
      sliding ground): the visor's view assumes an upright character.
    - `walk-in-visor`: in the visor's function the three reads of the
      directions (`0x403C70`, `0x403CE6`, `0x403D71`) see none, so the aim
      is the mouse's alone and walking does not let go of a target; and in
      the update's visor branch (`0x43698B`) the directions push the
      character: forwards and backwards by the game's own push along his
      heading, which in the visor is the view, and sideways by the same
      push across it, at half the top speed.
    - `straight-shots`: where a shot fired outside the visor is aimed
      (`0x434BEA`), it goes along the heading without the mark that asks
      the game to steer it to the nearest object or turn the character to
      it, off by a scatter of the modification's own: up to 8 units of
      angle standing, 48 running. The scatter's sequence is its own and
      the same every run; the game's table of random numbers is left
      alone.
    Seen in recordings: the visor entered while walking and in the middle
    of a jump; the view moving forwards, right, backwards and left with
    the aim still; the heading unchanged after eight shots where the
    original's turned to 0x16F.
    `UNVERIFIED`: a long fall (it shares its bit with the stun of landing
    and is kept out), swimming, the pace of half as a feel, and what the
    owner makes of the scatter.

17. **A short passage between the third person and the visor**
    (`visor-passage`, the owner's note 8). With the game's own fade of the
    picture (`0x4A1BB0`, which sets the brightness to go to; the game
    steps to it once a frame): on the way in the press starts a fade to
    black and the camera's distance is brought down while it lasts; when
    the picture is dark the visor is entered, if the character can still
    have it, and the fade goes back. On the way out the stretch that
    leaves the visor (`0x404515`) starts the fade and the visor is left in
    the dark. About an eighth of a second each way. If the dark does not
    come in half a second, something else having the fade, the view
    changes anyway. Seen frame by frame in a recording: the closing in is
    hardly seen in so short a fade; the easing out of the game's camera
    after leaving is.
18. **The key is named** (`named-keys`, the owner's note 1). The texts
    name actions ("press jump to continue", "if you press the fire
    button"); the key an action is bound to is in the game's table of
    bindings (`0x529B10`, entries of a code and a mask) and its name in
    the table the controls screen draws from (`0x4ED398`). Both are read
    when a text is taken to be drawn, never written into the image, so
    the text follows the controls screen. Which is named: the first key
    the table binds to exactly that action, else the first joystick
    button it binds, else the first button of the mouse bound to it
    (`mouse-controls`; these are named by the project, "the left mouse
    button").
    Which words of a text are the action's name is data: a list of
    wordings, each the words with what stands before and after them
    ("press" before "jump"; "the fire button" after "press"), tried
    against every text that passes one of the places below. A text in
    which none is found is drawn as it is, and that is every text of a
    language no wordings were written for: only the reference's
    (English) have been. The reference's list finds its 24 texts that
    name an action and no other string of the executable, and nothing in
    the Italian, French and Spanish executables.
    The places: ten `push` instructions of a text's address (the title,
    the options' two hints and the graphics page's, three screens of the
    large typeface in quads, loading and saving); the first instruction
    of `0x401A00`, which every dialogue's text passes and which then
    breaks the lines of the text it was given; and three stretches that
    draw a line character by character, drawn here instead: the dialogue
    box's prompt, the pause menu's hint and the token prompt's. The last
    two stand in boxes of 15 and 27 characters, and are set closer when
    the name makes them longer; a text handed to one of the game's
    functions keeps its own words if it would outgrow its place, and a
    dialogue's if what `0x401A00` writes would outgrow its buffer of
    0x21C bytes (the function does not ask; its layout is modelled to
    know, and the model was compared with the buffer for two texts).
    A name is only put where the typeface can draw it: small letters
    everywhere, the arrows (the capitals A to D of the arrow keys' names)
    in the small typeface alone, digits and signs where `one-typeface`
    has them. A replaced instruction is counted as the instruction it is;
    the stretches are not counted, as those of the menus' arrows are not.
    Left out: the level select's two hints, which the original draws left
    of the screen (`0x4397F6`: 13 times the text's length less 475), and
    the loading screens' "PRESS JUMP", which is a picture (backlog).
    `UNVERIFIED`: the token prompt, the two screens of `0x439FEB` and
    `0x43AAA4`, `0x43A249`, and the screens for loading and saving, which
    no recording here reaches (their rooms are read from the code); a
    joystick's button or the mouse's named on the screen (unit tests
    only). The compiled game, every block checked against the
    interpreter, runs the recording of a hint (title, dialogue, prompt)
    to the same count of instructions as the interpreter.

19. **After the owner played again (2026-11-29)**: four changes.
    - *The turned camera was slow under the hand.* The game brings its
      camera an eighth of the way to its place each sixtieth of a second
      (its easing, `0x52AD98`, 16); while the player turns it, and for the
      second and a half after, the easing is 4: half the way. Left alone
      it is the game's again.
    - *The active camera jumped back from a view up.* The view the player
      set was given back to the game at once, and with it went the tilt of
      point 12. It now goes back to the camera's rest 12 units of angle a
      sixtieth of a second, and is the game's again once there.
    - *`visor-sway`*: the visor's camera moves up and down with a sine of
      the game's own table, slowly and little standing (the breath), more
      and quicker with his speed (the steps), and leans a little from side
      to side walking. The sines being the game's, a recording replays on
      any computer.
    - *The passage of point 17 through black was slow and ugly.* It is
      withdrawn. `visor-passage` is now a dissolve: the picture of the
      view left is kept by the video backend (`Video::dissolve`) and laid
      over the next twelve pictures, fainter each time, a fifth of a
      second at sixty frames. Nothing waits: the view changes at once, as
      in the original.
20. **The view set before the visor does not come back after it**
    (2026-11-29, the owner). He looked up, entered the visor, followed
    an enemy down, left the visor, and found the camera looking up
    again: the view he had set for the camera that follows was still
    kept. In the visor it is now dropped, so on leaving the camera goes
    to its own place behind the character, level, as the game has it.
    Seen in the frames of the `leave` recording.
21. **Shots in the visor scatter while he moves** (2026-11-30, the
    owner, after the slime boss of level 6, which `straight-shots` made
    far harder than it was made to be: `docs/CODE-DISCOVERY.md`). The
    rule is now whole: outside the visor a shot is straight and a little
    off, more with his speed; in the visor it is exact while he stands,
    as the original's, and off by his speed alone while he moves
    (`0x434BCE`, the visor's stretch of the function that fires). A run
    that only stands in the visor is the original's to the instruction;
    one that walks is not (the `visorshots` recording).

## Still to build

- The joypad on Linux: the `gilrs` crate wants the system's libudev
  headers there, which this project does not ask to be installed. On
  Windows the machine's joystick is plugged in from the start and a real
  pad drives it from whenever it is plugged in (`crates/cli/src/pad.rs`;
  looking for a pad only at the start found none, the system telling of
  them a moment later) — written and type-checked, never run with a pad.

## Consequences and what is not verified

- With `mouse-controls` on and the mouse untouched, a run is the original's
  to the instruction (the replaced `ret` is counted as the instruction it
  is): the recordings of `tools/check.sh` are unchanged.
- `orbit-camera` changes what a recording of the keyboard does, since the
  directions follow the camera: older recordings are replayed without it.
- The orbit camera does not do what the original's angle decision also did:
  the hint points and turns the level scripts give the camera, the states
  in which the original forces the camera behind the character (what each
  is, is `UNVERIFIED`), and the swinging away from walls. Where a level
  relies on one of them the view differs; none has been met yet.
- The camera's elevation is kept between -0x60 and 0x380 (the original's
  own stays within -0x200 and 0x300), and the view tilts up to 0x2A0 more.
  What the owner reported besides (the camera in the steps of a stair,
  the view outside the room, the point looked at moving ahead when looking
  down, which he likes) has three recordings of his; whether the lower
  limit alone cures the first two is `UNVERIFIED`: the replays here did
  not show a frame with the room gone.
- The original's swinging away from walls is still not there; the other
  recompilation of this game (of its PlayStation version) keeps the game's
  own avoidance in charge and only adds the player's angles, which is the
  way to go if the camera still ends up where it should not.
- Not run on Windows or with a real mouse by the author: the window's part
  (holding the pointer, relative movement) is the owner's to try.
- The game's joystick code has been run with a recorded pad (walking with
  the stick, jumping with the first button); the range of an axis that was
  given none, 0 to 65535, and all ones for a direction pad that is not
  there are DirectInput's as remembered, `UNVERIFIED` against a reference.
- The mouse turns the camera by seven eighths of a unit of angle a count
  (4681 counts a turn) unless the options say otherwise: from a quarter
  of that to two and a half times it.
- With `mouse-controls` on, the list of options draws one text more, so a
  run that opens the options is no longer the original's to the
  instruction: the outcomes `tools/check.sh` has for `options` and
  `options-list` are to be recorded again. With it off the options are
  the original's (the `options` recording gives the same instructions
  and the same frames as before).
- A recording replays from the state it was made from, and the settings
  file is part of that state: one that sets something leaves it for the
  next run from the same directory.
- The page was run in English, with the one typeface and with the
  original's text functions. The wordings of the other languages were
  not seen drawn, and neither the page in the compiled game
  (`--check-blocks`): `UNVERIFIED`.
