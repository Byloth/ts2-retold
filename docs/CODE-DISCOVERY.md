# Code discovery

Results of `andy analyze` on build `pc-1999-10-29` (2026-11-20). Reproduce with
the command in `CLAUDE.md`. Method: `crates/recomp/src/analysis.rs`.

## Result

| Code section, 896,331 bytes | Bytes | Share |
|---|---|---|
| Instructions | 865,451 | 96.55% |
| Jump tables | 6,956 | 0.78% |
| Alignment padding | 14,248 | 1.59% |
| Data referenced by code | 4,511 | 0.50% |
| Unexplained | 5,165 | 0.58% |

- 262,490 instructions, **130 distinct mnemonics** (the translator's whole
  instruction set).
- 2,414 functions: 1,368 called directly, 225 only through stored pointers,
  820 unreferenced ("orphans").
- 144 jump tables, 8,126 direct calls, 1,504 indirect calls.
- **No conflict on any path reached by direct control flow.** All 22 recorded
  conflicts are on speculative paths.
- All 177 imports are referenced from code.

## Findings

- **Dead code is plentiful.** 820 functions have no reference of any kind: no
  call, no stored pointer. The largest is 19.6 KB. They are aligned to 16
  bytes like every compiled function and have normal prologues, so they are
  real functions that the linker kept (the build evidently lacks
  function-level linking). They are translated like any other function; some
  may be console leftovers worth a look. Why they are dead is `UNVERIFIED`.
- **Unexplained bytes (0.58%) are almost all data tables inside the code
  section**, in two blocks at `0x4A7199` (695 bytes) and `0x4A7471` (4,095
  bytes). Their layout (offset, flags, pointer to a GUID) matches DirectInput
  device data formats from the statically linked DirectInput library
  (`UNVERIFIED`). The remaining ~370 bytes are fragments of hand-written C
  runtime routines and 2–3 byte alignment leftovers.
- **Orphans are only adopted when they look compiled**: aligned to 16 bytes or
  directly following code, and free of instructions a Win32 program never
  executes (`iretd`, port I/O, segment loads…). An earlier, looser rule
  adopted ~250 "functions" out of the DirectInput tables; the give-away was
  154 `iretd` instructions in the census.
- **Four indirect jumps are not jump tables:**
  - `0x413E26` `jmp eax`: a tail call through a function pointer, in game code.
  - `0x4D3EC5`, `0x4D3F51`, `0x4D6AED`: C runtime floating-point helpers
    (maths dispatch, Pentium FDIV workaround). The `int 6` conflicts at
    `0x4D6AFD…` belong to the same helper and never execute on a working CPU.
- **The C runtime occupies the top of the section** (roughly `0x4CC000` up).
  Its functions are the only unaligned ones. They are candidates for
  replacement by native implementations instead of translation; the exact
  boundary is `UNVERIFIED`.

## Known limits of the analysis

- Back-to-back jump tables are read as one (successors over-approximated).
- 775 instructions belong to more than one function (shared tails); the
  translator must duplicate or split them.
- A call to a function that never returns is followed as if it returned.
- Function boundaries of address-taken code are heuristic: a stored pointer to
  code that is also reached by fall-through is treated as a label (4 cases).
- Two speculative overlaps (`0x47C570`, `0x49B255`) are not yet explained.

## Controls (reference build; read for ADR 0021)

- `0x414AF0` (no arguments, one `ret` at `0x414E0A`) reads the devices
  once a frame: the keyboard's 256 bytes into `0x529A00`, the first
  joystick's state into `0x529CD8`. It leaves the mask of actions held, 16
  bits, at `0x529B00`, and an analogue pair for walking at `0x731CD8` (x)
  and `0x731CDC` (y, up positive); `[0x830C34]` = 1 says the pair is a
  stick's and its length counts.
- `0x452180` keeps the mask of the frame before (`0x882794`) and this
  frame's (`0x88279C`); while playing, `0x49EBA0` makes the pad word
  `0x52AD88` from them (previous: `0x52F2FE`). There are no "just pressed"
  words: whoever needs one compares the two.
- Actions (from the controls screen's table at `0x500E58`): up 0x10, right
  0x20, down 0x40, left 0x80, camera left 0x100, camera right 0x200, visor
  0x400, target lock 0x800, menu 0x8, cancel 0x1000, spin 0x2000, jump
  0x4000, fire 0x8000.
- The table of bindings: 38 entries of code and mask at `0x529B10`
  (`{-1, 0}` is empty); codes are keyboard scan codes, or 0x400 and up for
  joystick buttons. Saved in slot 99 (`Toy299.sav`), not in `toy2.cfg`;
  edited by the controls screen `0x49C420`, which reads keys raw.
- Raw keys that go round the actions: F3 to F6, the controls screen, the
  start-up selection, skipping a movie.
- `UNVERIFIED`: everything about the joystick was read, not run.

## Camera (reference build; read for ADR 0021)

- The camera in use is 20 bytes at `0x52ADC0`: a place (three 32-bit
  numbers; 32 to one unit of Direct3D, y downwards) and three angles of 16
  bits, 4096 to the turn. `0x4CE050` makes the view and projection matrices
  from it; Direct3D transforms the vertices.
- `0x405860`, once a frame after the character's update, chooses where
  that comes from: the follower's structure at `0x52F3A0` (`0x4045E0`), the
  visor (`0x4038E0`, while `[0x50A13C]` is not 0), or the scripted camera
  at `0x52B7E8` (`0x403640`, while bit 0 of `0x52B816` is set), and blends
  from one to another over 64 ticks.
- The follower's structure: place eased (+0), place wanted (+0x0C; its x
  and z are what the walking directions are taken from, in `0x433F40`),
  heights followed and looked at (+0x18, +0x1C), angles (+0x20), distance
  (+0x26, wanted 1200 in `0x50A128`), the angle sideways (+0x28), the
  elevation (+0x2E, at rest 0x40).
- `0x4045E0`: eases the distance; from `0x4046CE` decides the two angles,
  in a branch for standing still or on a pole and one for moving (bit 0x40
  of `0x52F0CC` is the "active" camera, which turns behind the character,
  and turns the character with the camera's actions); from `0x4053B1` its
  tail places the camera from the angles, eased or exactly (two marks among
  its variables), and turns it to the character.
- Collision: `0x48A4C0` prepares the level's surfaces around a segment,
  `0x48C860` casts a sphere along one and cuts the movement short.
- Sines: 4096 numbers of 16 bits at `0x4FE788`, 16384 for one. The frame's
  time step is at `0x52F2D4`.
- `UNVERIFIED`: the states in which the camera is forced behind the
  character; what the visor's code does was read, not run.

## Distances (reference build, first level; read for ADR 0022)

- Scenery: `0x4CDD10(detail)` copies a row of the table at `0x508D28`
  (three rows of six floats: far layer from, near layer to, two near
  planes, distance all round, the far layer's inner radius) into
  `0x508D14`, `0x508D18`, `0x508D08`, `0x508D10` and, through `0x4BC410`,
  the squares at `0x5088B0` and `0x5088B4`. The detail is `[0x508D74]`,
  1 unless changed (F5, F6, the graphics page). `0x4CDDD0` draws the two
  layers.
- Coins and pickup marks: entries of 16 bytes (place, a kind at +0x0C,
  flags at +0x0D), listed at `[0x559D6C]`. The draw function `0x440F70`
  tests each (`0x4413A4`: the squares of the two horizontal differences,
  a sixteenth each, against the square of `[0x54BEF0]` = 0x680) and marks
  those it draws with bit 0x80 of the flags; the pickup loop in
  `0x4A0F80` (`0x4A11CC`) considers only those.
- Enemies and characters: 64 slots of 0x9C bytes at `0x52C840`. The update
  walk `0x4086F0` builds the list at `0x52F1D0` and `0x447BD0` sets bit 0
  at +0x40 for those seen: room drawn, within four times the range at
  +0x42 (1280, 1800 or 3800 by type), in view. `0x4CDC20` draws only
  those; the walk keeps an object's script running while it is seen or
  within its radius plus 3200.
- The far plane is 48000; a linear fog from 24000 is set by `0x4B2CF0`
  under conditions not met in the first level.

## The visor, the character's states, shots (reference build; read for ADR 0021)

- The character's state `0x53C828` is rebuilt every frame in his update
  `0x436220`, a bit for each thing: 1 on the ground, 0x10 a pole, 0x20 a
  long fall or the stun of landing, 0x40 a stomp, 0x80 firing, 0x100 the
  visor, 0x10000 sliding ground. Bit 0x100 of his flags `0x52F340` is
  "under water".
- A new press of the visor's action is taken at `0x43684E`: on the ground
  with nothing else but firing, it asks for the visor (`[0x50A13C]` = 3)
  and clears his velocity. In the visor the update goes on (jump, gravity,
  collision, firing, damage); only the ground movement `0x4346C0` is left
  out, and `0x4343D0(character, numbers, go)` is called with `go` = 0.
  That function turns the velocity into "forwards along the heading" and
  "sideways", applies friction and, for `go` of 1 or -1, a push forwards
  or backwards up to a top speed (0x380), and keeps the two speeds at
  `0x52F374` and `0x52F378`.
- In the visor's function `0x4038E0` the directions of the pad word turn
  the aim (`0x403C70` sideways, `0x403CE6` up and down) and let go of a
  target (`0x403D71`).
- Firing is `0x434990`: outside the visor it passes the heading, an
  elevation of 0 and a mark of 1 to `0x4A5D30(kind, yaw, pitch, place,
  offset, range, mark)`, which with the mark looks for the object of the
  list `0x52F1D0` nearest the facing and steers the shot to it if it is
  within 0x80 of angle, or else turns the character to it. Shots hit at
  once (a cast, not a moving thing).
- Leaving the visor, hurt (`0x4071E0`), a scripted camera or the grapple
  put it away. States 3 and 5 last no time. The picture's fade is
  `0x4A1BB0(r, g, b, speed)`, stepped once a frame by `0x4A1BE0`.
## Texts that name an action (reference build; read for `named-keys`)

- From a binding to its name: the table of bindings `0x529B10` to
  `0x529C40` (38 entries of a code and a mask; an unused entry has code
  0xFFFFFFFF and no mask), searched by `0x415240` (first entry with exactly
  that mask); the names at `0x4ED398`, entries of a text and a code ended
  by an entry with no text (153 in the reference), searched by `0x4152A0`.
  The controls screen draws the one through the other. The names are
  small letters; the arrow keys are the capitals A, B, C, D (up, down,
  left, right), which the small typeface draws as arrows. In another
  language's build the table's texts are that language's, and the pairing
  carries them as it does every text.
- The texts, by where they are taken (all `push` of the address unless
  said): `0x4380AD` "press jump" (title, `0x49B580`); `0x437695`
  "jump:select  cancel:go back" and `0x43775F`, `0x49CBBA` "jump:accept
  cancel:go back" (options, `0x49B3B0` at size 0x600, centred on 0xA0);
  `0x439FEB` "press jump to exit", `0x43AAA4` "press jump to select",
  `0x43A249` "jump to select" (`0x49D750`, the large typeface in quads,
  13 apart around 0xA0, 0xA0 and 0x100 of 512); `0x49BEF9`, `0x49C1A7`
  "jump:select  cancel:menu" and `0x49C198` "jump:save  cancel:continue"
  (loading and saving, `0x49B990`, which formats with `vsprintf` and then
  draws in quads around 0x100); `0x49FF16` and `0x4A027D` "jump to
  select" (the token prompt and the pause menu, `0x401FB0`: the levels'
  typeface, 8 apart, centred on 0xA0, one call of `0x49B630` a
  character); `0x401E20` to `0x401E72` "press jump to continue" (the
  dialogue box `0x401C30` measures it in place and draws it by
  `0x49B630`, at height 0x30, from (40 - length) * 4).
- The boxes of the last two are drawn by `0x401B60(x, y, width, height,
  ...)`, sizes in 4096ths, on a screen 512 wide: the pause menu's at
  0x4A02A9 from 0xA0, 0xC0 wide (15 characters), the token prompt's at
  0x49FF37 from 0x4D, 0x166 wide (27).
- The level select (`0x438A50`) pushes "jump to select" and "cancel to go
  back" at `0x439803` and `0x439813` for `0x49D750` at x = 13 * (the
  first text's length) - 475 (`0x4397F3`), which is left of the screen:
  they are not seen (no frame of the level select shows them).
- A dialogue's text, whoever starts it (`0x401AD0`, `0x402420`,
  `0x402610`, `0x4027F0`), is laid out by `0x401A00(text)` into the
  buffer `0x50A298` (0x21C bytes, first filled with spaces): lines of 36
  characters not counting `^` (which switches the highlight), broken at
  the last space, each line but the last padded with spaces to 36; no
  test of the buffer's end. The hints of the first level are the table
  at `0x4F0EE8` (entries of four words: the hint's number, another
  number, the text, a word; ended by a negative number),
  registered by `0x4025C0`; a hint is started by picking up a block with
  a question mark (`0x4A1362`: the item's kind is the hint's number).
  Texts that name an action: `0x4F04D0` (fire, spin), `0x4F05BC` (jump),
  `0x4F0638` (camera left and right), `0x4F0784` (jump), `0x4F07FC`
  (jump), `0x4F08B8` (jump), `0x4F090C` (visor toggle, target lock,
  fire), `0x4F0A18` (jump, spin), `0x4F3120` and `0x4F31EC` (target lock,
  fire; the first lacks the name: "using the  button"), `0x4F42B8` and
  `0x4F4384` (jump, twice each).
- Seen run: the title, the options' hint before and after binding jump
  to another key in the controls screen, the pause menu with a short and
  a long name, the dialogue box's prompt, and the hint of the poles
  (`0x4F07FC`), reached in the first level's corridor.

## The slime boss of level 6 (reference build; read to check its pace)

Found from the owner's saved game with `boot --watch` (the memory at every
frame where it changes); the numbers below were both read in the code and
seen in a run.

- The boss is the object of slot 0 (`0x52C840`, type `0x10`); its function
  is `0x41AA10`, its values are set up by `0x41A8A0`.
- Its size is `[0x52F75C]`, shown eased in `[0x52F704]`; the ceiling of the
  stage is `[0x52F6F0]`: `0x1000` at first, `0x800` more after each stage,
  beaten at `0x3800` (five stages).
- A hit is seen as the energy (`+0x7E`) not being `[0x52F730]` (99) any
  more (`0x41AC6E`): the energy is put back and the size loses `0x300`,
  whatever hit it. Under `0x200` the stage is won.
- The size grows back by `32 * [0x52F2D4]` a frame (`0x41AF11`), that is 32
  for every sixtieth of a second whatever the frame rate: the `0x300` of a
  hit are back in 0.4 seconds. (While the spawn record's flags `+0x1A` are
  4 it grows back by a thirty-second of what is missing instead,
  `0x41AEEE`.)
- A hit (`0x408A60`) leaves the object untouchable for the ticks its
  weapon says (table `0x4E066C`, six bytes a weapon: kind, ticks, damage):
  4 for the laser, 30 for kinds 1 and 5. The count goes down with the time
  step (`0x407790`).
- So a stage is won only by hits in a row faster than the size grows
  back: at six shots a second each hit is worth `0x300 - 0x140`, and the
  first stage takes eight in a row. Seen: with the game's own aim the
  same recorded shots hit 19 times in 61 and won the first stage; with
  `straight-shots` (no aim of the game's, and scatter) none of them hit.

## The notices at the start (reference build; read for `brief-notices`)

- `0x438520(picture)` shows one notice; the front end calls it twice
  (`0x4384C9`: pictures 2 and 3, trademarks and rating).
- It counts 600 sixtieths of a second down in `esi` by the time step,
  starts the fade to black (`0x4A1BB0(0, 0, 0, 12)`) when 23 are left and
  returns at 0.
- A new press of jump, fire, spin or cancel (`0xF000` in the menus' word
  `0x88279C`, not in the one before, `0x882794`) sets the count to 24,
  which starts that fade, when the count is under `edi`: 300, or 600 when
  the word at `0x72EFD8` is set (`0x438586..0x4385A2`). So the original
  lets a notice be ended after five seconds.
