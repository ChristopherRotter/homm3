# E17 — archive: the closed milestones

Moved out of `E17-clients.md` on 2026-10-24, verbatim: the task lists and exit records of the closed milestones M0 to M3; M4 (sieges) added at its closure (2026-10-27), M5 (live play) at its closure (2026-10-31, T8c), M6 (the battle screen complete) at its closure (2026-11-10, T7c), M7 (the battle client's last steps) and the adventure lane's harness H1 and H2 at E17's closure (2026-11-12, M7 T4).

### M0 — the workspace

- `clients/` builds as its own workspace with `h3-assets`, `h3-render` and `h3-view`, path
  dependencies on the engine crates working, the engine's lint settings, `deny` with the engine's
  allowlist.
- The client CI job (a shared change): fmt, clippy, tests, coverage of the pure crates, deny.
- A local real-asset gate command that finds `original-data/install/`.
- **Exit:** the job green on a pull request (while CI cannot run: `clients/scripts/check.sh`
  locally); the ADR draft accepted (numbered by a shared change).
- **Done 2026-10-12** ([log](E17-log.md#m0--the-workspace-2026-10-12)): the workspace, the gates
  (`clients/scripts/check.sh`, the job `clients.yml`), `h3-view gate` (the user's four LODs: 11 981
  entries, opened in about 0.2 s); ADR-0020 accepted; CLT-Q2 filed.

### M1 — assets and a battle still

- Code readings: archive lookup and precedence, the screen pixel format, the keyed colours and
  the shadow operation (where shadows overlap too), the battle screen's geometry and draw order.
- Decoders: palettes, PCX (8- and 24-bit), DEF (all frame formats, groups, offsets), MSK.
- The real-asset gate: every entry of the four LODs decodes; a report of duplicates, unreferenced
  entries and odd names; load time.
- The asset tables' format and their first content: creatures, battlefields and obstacles.
- The compositor and `h3-view render`: a PNG of a battle still (the background, obstacles, stacks
  standing on their hexes, facing correctly) from a record's snapshot.
- **Exit:** the gate passes on the user's files; the still renders; the first automated diff
  against the original passes or lists its differences as M2/M3 items (the user, 2026-10-13).
- **T2 + T3 done 2026-10-12** ([log](E17-log.md#m1-t2--t3--the-decoders-and-the-inventory-2026-10-12),
  [design §1–2](E17-design.md)): the PAL, PCX, DEF and MSK decoders; the gate decodes every entry
  of the user's four LODs (none fails) and writes the inventory report.
- **T1 done 2026-10-12** ([log](E17-log.md#m1-t1--code-reading-archives-screen-format-keyed-colours-2026-10-12),
  [design §3](E17-design.md)): the base archives win; the screen is 16-bit, palettes truncated to
  it; shadows halve or quarter the 16-bit pixel below, compounding; runs of index ≥ 8 skipped.
- **T6 done 2026-10-12** ([log](E17-log.md#m1-t6--the-compositor-2026-10-12)): `h3-render` draws
  decoded frames as the executable's drawers do (design §3.3) into a 16-bit screen and encodes it
  as PNG; `h3-view sprite` shows it on the user's files.
- **T5 done 2026-10-13** ([log](E17-log.md#m1-t5--code-reading-the-battle-screen-2026-10-13),
  [design §4](E17-design.md)): the hex boxes, a stack's canvas by facing (a two-hex stack anchored
  at its rear hex), the count box, background and obstacles, the heroes, the draw order; VCMI
  agrees except for one obstacle's height and the order inside a row.
- **T4 done 2026-10-13** ([log](E17-log.md#m1-t4--the-asset-tables-2026-10-13),
  [design §5](E17-design.md)): `clients/assets/{base,ab,sod}.toml` (144 creatures, the
  battlefields, 125 obstacle types), `h3-view harvest`, the pure loader `h3_view::tables`; every
  pack key has an entry but water's and rock's backgrounds (none in the original); the gate finds
  and decodes all 307 names.
- **T7 done 2026-10-13** ([log](E17-log.md#m1-t7--a-battle-still-2026-10-13)): `h3-view render`
  draws a battle still from a record's first snapshot, or from a scenario file run in-process
  as a spectator of `h3-protocol`'s session: the background, the obstacles of both layers and the
  absolute one, every living stack standing on its hex (two-hex stacks from their rear hex), the
  active stack's outline; the layout is data (`clients/layouts/battle.toml`); three stills from
  the user's files (`clients/scenarios/`).
- **T8 done 2026-10-13** ([log](E17-log.md#m1-t8--m1s-closure-2026-10-13), [design §6](E17-design.md)):
  a fresh reviewer's 13 findings (two bugs fixed: the obstacle removal rule, the DEF frame's
  memory); the review list accepted; the original captured automatically under Wine in the
  sandbox (`clients/capture/`); the smoke battle's background, obstacles and stacks match it pixel
  for pixel; the differences (heroes, war machines, count boxes, the panel, moving stacks, the
  outline unchecked) are M2/M3 items. **M1 done.**

### M2 — the battle replay viewer

- The capture harness (first, the user's requirement for exhaustive diffs): situations as
  generated maps, human-first openings, the scenario rebuilt from the capture, masks for what is
  not drawn yet, a situation set with recorded differences, unattended in the sandbox.
- The window, input and audio evaluation and the user's choice (and licence step, if any).
- The scene model: messages to animations at the original's timing (`CRANIM.TXT`, the
  executable), moves (a walk hex by hex: CLT-Q1, built 2026-10-13, wire v29), strikes, shots
  and projectiles, deaths, waits and defends; a frame at any time, headless.
- The window adapter playing a record at the original's frame rate.
- **Exit:** a record of a full battle plays in the window and renders headless frame by frame.
- **T1 done 2026-10-13** ([log](E17-log.md#m2-t1--the-capture-harness-2026-10-13),
  [design §6.1, §6.2](E17-design.md), runbook `clients/capture/README.md`): our `xdd.dll` takes
  over the original's only clock import, so the harness freezes and steps the game's time by
  milliseconds; a driver by fixed coordinates and probe pixels; `h3-view situation`; the capture
  set (`clients/situations/set.toml`): every land terrain, human-first openings, two-hex stacks
  facing either way, usual and absolute obstacles, all matching outside the masks but for the
  outline's colour (its pulse, T3/T4) and an idle animation; reproducible from a fresh prefix. The
  scene takes a terrain's third background (0x41ADB0 read; CLT-Q4).
- **T3 done 2026-10-13** ([log](E17-log.md#m2-t3--code-reading-the-battles-animation-timing-2026-10-13),
  [design §7](E17-design.md)): the frame deadline and the idle step, the combat speed's factors,
  walks, flights, turns, strikes and their reactions, shots and projectiles, fidgets, each with its
  address and confirmed in the original to the millisecond: the harness reads the game's battle
  state from its memory (`capture/h3mem.py`) and replays recorded timelines
  (`situations/sequences.toml`). CLT-Q1 decided (a) by the user.
- **CLT-Q1 built 2026-10-13** (the user's request, `cross-lane`, #169): the engine reports a
  walk hex by hex, the wire is v29 (`OPEN-QUESTIONS.md`, answered).
- **T4a done 2026-10-13** ([log](E17-log.md#m2-t4a--the-scene-over-time-the-timeline-2026-10-13),
  [design §7.8](E17-design.md)): `h3_view::anim` plays a record's commands at the original's
  timing; `h3-view sequences` checks the viewer's timeline against the three recorded sequences:
  all three as recorded, every line; `render --at <ms>`.
- **T6 done 2026-10-13** (the user's high-priority request; [log](E17-log.md#m2-t6--experiments-on-the-adventure-map-2026-10-13),
  [design §6.3](E17-design.md)): the harness plays the domain lanes' experiment batches on the
  adventure map (`capture/h3adv.py batch`): hot seat, heroes from the hero list, a tile clicked
  twice, turns, each record read from the game's memory into the batch's results template. E08
  batch 2: D3a–D3d as the user's results, every field; D5's piles within their ranges.
- **T4b-1 done 2026-10-13** ([log](E17-log.md#m2-t4b-1--the-frame-check-2026-10-13),
  [design §7.9](E17-design.md)): the frame check (`capture/h3drive.py frames`): every distinct
  battlefield of the recorded sequences in the original against the viewer's frame at the same
  time; walk and shot exact in every frame (the arrow at every step), melee 68 of 75 (the rest
  listed); the projectile, the outline's pulse and the idle steps built; the shooter's strike
  loop and the flight's points corrected.
- **T4b-2a done 2026-10-14** ([log](E17-log.md#m2-t4b-2a--a-full-battle-frame-by-frame-2026-10-14),
  [design §7.10](E17-design.md)): M2's headless exit: `h3-view play` has a bot fight a scenario to
  its end and draws every frame of it headless (`scenarios/battle.toml`: 24 commands, about 1 100
  frames in 3 s); turns read in the executable and built (walks, flights, both sides of a melee,
  shooters, turning back; a turned two-hex stack on its other hex), the draw layers (walk 3/7,
  striker 6, struck 5, corpses 1), fidgets from the viewer's own generator, a flight's two
  standing frames. The three recorded sequences unchanged; a fourth, `turn` (a two-hex walk's
  turn and turn back), recorded in the original: its timeline as recorded and all 39 frames
  exact. A strike's and a shot's turns are read and unit-tested only (no opening sets them up).

- **T2 done 2026-10-14** ([log](E17-log.md#m2-t2--the-window-input-and-audio-evaluation-2026-10-14),
  [design §8](E17-design.md)): three spikes (SDL 3, `minifb` and `miniquad` with `tinyaudio`) on
  the throwaway branch `client/e17-m2-t2-spikes`, measured in the sandbox and on the user's
  Windows machine: all exact at integer scales; SDL 3 alone with clean sound (the others
  crackled), a hardware cursor, fullscreen and DPI awareness. The user chose SDL 3 (`sdl3-sys`,
  static); MP3 by `nanomp3`; the game's IMA ADPCM sounds decoded in `h3-assets`.
- **T5a done 2026-10-14** ([log](E17-log.md#m2-t5a--a-battle-in-a-window-2026-10-14),
  [design §8.1](E17-design.md)): M2's exit: the platform adapter `h3-sdl` (every SDL call) and
  `h3-view window`, which shows a scenario's or a record's battle at the original's frame times,
  at an integer scale, with the game's cursor (hardware or drawn), pause, steps and restart;
  `--check` reads every frame back: under Xvfb all exact. T5 split in three: T5b the sound, T5c
  M2's closure.
- **T5b done 2026-10-14** ([log](E17-log.md#m2-t5b--the-sound-2026-10-14),
  [design §8.2](E17-design.md)): the sound archives decoded (`h3_assets::snd`, `wav`: every
  complete frame up to the `fact` chunk's count; all 1 232 entries equal SDL's samples, a gate
  check); when the battle's sounds play, read in the executable (the start sound while the
  battle's clock waits, the music looping and fading in, each stack's eight sounds with their
  groups); the timeline's cues and the asset tables' `sounds`; `h3-view window` plays the opening,
  the music and the creatures' sounds (`nanomp3`; keys M and E, `--mute`).
- **T5c done 2026-10-14** ([log](E17-log.md#m2-t5c--m2s-closure-2026-10-14)): M2's exit checked
  on master; a fresh reviewer's 12 findings, each checked (10 fixed: the next turn after the
  turn-backs, layer changes at the next idle step, a created stack's strike, a breath's groups
  17–19, the window's step, redraw and cursor, the fade-in, an undecodable sound; one is the
  original's behaviour, pinned by a test); the review list accepted by the user (all 31 items);
  M3 refined with the user (QUEUE: T1a–T9; T4b-2b became M3 T1a and T1b; the rays and the spell
  animations added at the user's word). **M2 done.**

### M3 — fidelity

Refined at M2's closure (T5c) with the user; the tasks in `docs/lanes/client/QUEUE.md`.

- The scene over time completed (T1a, T1b-1, T1b-2; M2's T4b-2b): turns, the walk-by, deaths,
  defending, shots up and down, the **rays** (the user: Arch Magi and Beholders draw an energy
  ray, not a projectile), and recordings that check the provisional rules (the flier's layer, the
  shot's loop, the breath's groups); Haste and Slow with the spells (T7b; T1b re-cut with the
  user, 2026-10-15).
- A representative situation set over the harness: every battlefield (T2), the heroes (T3a) and
  war machines (T3b), the count boxes (T5) and the panel (T6), each mask removed as it is drawn;
  sieges later.
- Fonts and the text drawer (T4a, with the count boxes in the stills), the string catalogue and
  the language packs (T4b-1, an ADR-0020 amendment; T4b-2a the log's lines read and composed,
  T4b-2b a line drawn), and the battle interface (T5, T6: the boxes over time, the panel, the
  log, the cursors). T4 split with the user on 2026-10-15, T4b and T4b-2 on 2026-10-19.
- The **spell animations** (the user, at T5c: their plethora; T7a the code reading, split with
  the user on 2026-10-21 into T7a-1, the reading, and T7a-2, the harness's casts and the
  recordings; T7b on stacks with morale and luck, split with the user on 2026-10-21 into
  T7b-1, a hero's cast on one stack, and T7b-2, the rest, which the user split on 2026-10-21
  into T7b-2a, the parts without the original's rolls, and T7b-2b, morale, luck and the
  creatures' rolled animations, which the user split on 2026-10-21 into T7b-2b-1, the harness
  forcing the original's rolls (the user's wish), T7b-2b-2, morale, luck and fear (its first part
  T7b-2b-2a, a scenario's hero's luck and morale on the original's map, at the user's word), and
  T7b-2b-3, the creatures' rolled animations; T7c area spells, rays and spell obstacles, split
  with the user on 2026-10-22 into T7c-1, the area and mass spells, T7c-2, the spell obstacles and
  Armageddon, and T7c-3, raised stacks, the creatures' own animations and Chain Lightning) and
  their sounds.
- The sound's remainder (T8: the battle's end; the volume settings later).
- **Exit:** the reference set passes, or each difference is a listed fix or a classified quirk.
- **T1a done 2026-10-14** ([log](E17-log.md#m3-t1a--turns-and-the-walk-by-2026-10-14),
  [design §7.10, §7.11](E17-design.md)): a battle in progress in the original (hot seat, the
  harness plays both sides and acts as each turn starts); `climb` and `behind` recorded: a walk's
  later flip, a melee whose striker and target both turn, a shot whose shooter turns; both
  timelines as recorded on the first try, frames 43 of 43 and 164 of 194 exact. The walk-by
  difference read: the original redraws by dirty rectangles (shadows drawn again, the saved
  screen's count boxes); the user's decision: not copied, the frame check classifies them
  (**T1c**; Decisions).
- **T1c done 2026-10-15** ([log](E17-log.md#m3-t1c--the-frame-check-classifies-redraw-artifacts-2026-10-15),
  [design §7.11](E17-design.md)): a differing pixel is a redraw artifact when the original's is
  ours with one to four more shadows (or an earlier moment's with at least one more); the frame
  files record `<ms> <differing> <artifacts>`. The six sequences captured again, every count as
  recorded: `behind`'s 30 frames and 6 of `melee`'s 7 artifacts only; `melee` at 3 966 keeps the
  stale count box (231 pixels) listed for T5.
- **T1b-1 done 2026-10-15** ([log](E17-log.md#m3-t1b-1--shots-and-rays-2026-10-15),
  [design §7.12, §7.4](E17-design.md)): the ray read (`draw_ray` and its helpers) and built in
  integers (`h3_view::ray`); the hot-seat sequence `shots` (three rays, the Cyclops' throws, a
  defend reaction, a death by a shot) as recorded, all 139 frames equal to the original's outside
  the masks; a shooter now plays its group out beyond the reactions.
- **T1b-2 done 2026-10-15** ([log](E17-log.md#m3-t1b-2--flights-the-breath-the-mouse-and-the-set-by-time-2026-10-15),
  [design §7.13](E17-design.md)): the hot-seat sequence `fly` (two flights across rows, a
  breath on two stacks) as recorded on the first run, its frames exact or redraw artifacts only:
  a flier's layer 8 and the breath's groups and detection lifted from *provisional*; the mouse
  over a stack read (`battle_mouse_stack` 0x477C20: group 1 at once, the outline 0x70) and
  recorded (`hover`), the window's mouse-over queued for T6; the capture set compares each frame
  at its time, all 17 exact outside the masks.
- **T2 done 2026-10-15** ([log](E17-log.md#m3-t2--every-battlefield-2026-10-15),
  [design §5, §6.2](E17-design.md)): the special battlefields keyed by the packs (`base` 5, `sod`
  7) and drawn by the observation's `battlefield` over the terrain's picture; the shore and the
  nine special grounds set up in the original and captured, all exact (11 frames, the shore once
  with an absolute obstacle); the deck and the two boats drawn from scenarios, their capture
  waiting for boats in `h3-map`'s writer (CLT-Q5).
- **T3a done 2026-10-15** ([log](E17-log.md#m3-t3a--the-heroes-2026-10-15),
  [design §4.5, §7.14](E17-design.md)): T3 split with the user, the war machines left as T3b.
  The heroes' battle pictures read (by the class's town and the hero's sex, 18 DEFs; Conflux by
  sex, not by class as VCMI) and harvested, each side's flag in its player's colours and hero
  drawn, the flags and the heroes' idle motion, defeat and victory over time; the `heroes` mask
  gone from the capture set (28 situations, 44 frames, all exact: every hero picture, the idle
  motion) and from the frame check (the heroes from the original's memory).
- **T3b done 2026-10-15** ([log](E17-log.md#m3-t3b--the-war-machines-2026-10-15),
  [design §7.15](E17-design.md)): the war machines drawn as stacks (no count box, no fidget) and
  numbered as the original's records; an automatic machine's turn ticks the battle loop once;
  the First Aid Tent's heal under magic animation 79 (`PlayMagicAnimation` read for one stack,
  the translucent drawer 0x47EF60, the table 0x641E08 harvested). Captured: `war-machines` and
  the smoke battle (30 situations, 55 frames, all exact) and the hot-seat sequence `machines`
  (two Ballistas' shots, the heal: timeline and 106 frames exact).
- **T4a done 2026-10-15** ([log](E17-log.md#m3-t4a--fonts-the-text-drawer-and-the-count-boxes-2026-10-15),
  [design §3.6, §3.7, §4.3](E17-design.md)): T4 split with the user (the catalogue left as T4b).
  The fonts read and decoded (`h3_assets::fnt`, the gate decodes all nine), the executable's
  text drawer ported with its line breaking and quirks (`h3_render::text`), its tint in exact
  integers (`h3_render::tint`), each stack's count box drawn after its sprite (the layout's
  `[count_box]`). The capture set without the count-box mask: 31 situations, 57 frames, all
  exact (the new `counts`: three to five digits).

- **T4b-1 done 2026-10-19** ([log](E17-log.md#m3-t4b-1--the-string-catalogues-format-2026-10-19),
  [design §9](E17-design.md)): T4b split with the user (the log's text drawn left as T4b-2). The
  catalogue built (`h3_view::text`): the committed key catalogue `clients/text/keys.toml` (the
  battle log's first keys, the creatures' names as a family over the asset tables' original
  ids), packs as nested JSON (i18next's conventions, CLDR's integer plural rules), the original's
  pack read at run time from the user's tables, a player's pack before it (CLT-Q7); the gate reads
  all 155 keys' 306 forms; `h3-view text` formats the log's lines from them.
- **T4b-2a done 2026-10-19** ([log](E17-log.md#m3-t4b-2a--the-battle-logs-lines-read-and-composed-2026-10-19),
  [design §9.4](E17-design.md)): T4b-2 split with the user (the line drawn left as T4b-2b). The
  log's lines read in the executable (`battle_log_add`, the strike's line and its callers, wait,
  defend, morale, luck): its row n is record n, a name's form and a row's by the number of exactly
  1; the keys lifted from *provisional* (the war machine's row added, the bad luck row dropped:
  the original has none); `h3_view::battle_log` composes them and the entries a line becomes;
  the gate composes 12 sample lines from the user's tables, `h3-view text --log` prints them.
- **T4b-2b-1 done 2026-10-19** ([log](E17-log.md#m3-t4b-2b-1--the-logs-item-in-the-panel-2026-10-19),
  [design §9.5](E17-design.md)): T4b-2b split with the user (a strike's line against a capture
  left as T4b-2b-2). The panel's log item read (a text item over `cRollovr.pcx` at (214, 563),
  400 × 32, `smalfont.fnt`, colour 1, centred; two entries as its text) and drawn (the layout's
  `[log]`, `Draw::Log`); the capture set compares it (`panel_beside_log`), the harness's cursor
  parked beside it: 31 situations, all frames exact.
- **T4b-2b-2 done 2026-10-19** ([log](E17-log.md#m3-t4b-2b-2--a-strikes-line-against-a-capture-2026-10-19),
  [design §9.6](E17-design.md)): narrowed with the user to one line in a still (when it appears,
  several entries and the scroll left to T6). The hot-seat sequence `strike`: the Archangel's
  fixed damage kills all ten Pikemen, so the engine's line is the original's; the viewer draws
  the record's first strike's line (`battle_log::shown`, the small font's line count) from the
  sequence's `log_at`, the frame check compares the log's item from then on: exact.
- **T5a done 2026-10-20** ([log](E17-log.md#m3-t5a--the-count-boxes-through-walks-and-flights-2026-10-20),
  [design §4.3](E17-design.md)): T5 split with the user (the boxes whose numbers never change
  first; the numbers over time T5b; the spells' tint to T7b). +0x30 read (set through a walk and
  a flight) and built (`Pose::boxless`), a dead stack's hex freed at the strike's end; `walk`,
  `turn`, `climb` and `strike` compare their boxes (`boxes = true`): artifacts only, but 134
  pixels of the original's redraws at `strike`'s 2 730 ms, listed.
- **T5b-1 done 2026-10-20** ([log](E17-log.md#m3-t5b-1--the-count-boxs-number-over-time-2026-10-20),
  [design §4.3](E17-design.md)): T5b split with the user (`shot` and `melee` first; the other
  four sequences' boxes T5b-2). +0x50 read (the count before a damage's deaths, −1 again at the
  strike's end, whose whole redraw shows it at once) and built (`anim::CountKey`,
  `Moment::counts`; the strike's end shows its pending poses at once); the frame check masks and
  lists a box only where its count is not the original's; `shot` and `melee` (run to the strike
  back's end, 7 000 ms) compare their boxes: 40 to 37 and 30 to 12 exact, artifacts only.
- **T5b-2a done 2026-10-20** ([log](E17-log.md#m3-t5b-2a--the-count-boxes-in-behind-and-shots-2026-10-20),
  [design §4.3](E17-design.md)): T5b-2 split with the user (`behind` and `shots` first; `fly`
  and `machines` T5b-2b). Both compare their boxes; `behind` runs to the Marksmen's second
  shot's end (4 000 ms); a shot's struck stacks take layer 5 as in a melee (the original's
  memory); listed: the first arrow's steps over the rocks (the original's redraws, §7.11).
- **T5b-2b done 2026-10-20** ([log](E17-log.md#m3-t5b-2b--the-count-boxes-in-fly-and-machines-2026-10-20),
  [design §4.3, §7.15](E17-design.md)): both sequences at once (the user). Every sequence with
  frames now compares its boxes; a magic animation is drawn after its stack's count box
  (`draw_battle_stack`'s part 0 runs on from the sprite into the box: the heal's frames lie over
  the patient's box in `machines`, now exact in all 106 frames); the heal never changes a box's
  number (it lowers +0x58 only); `fly`'s breath kills differ from the original's (8 and 13
  against 9 and 16): both boxes listed from 4 300 ms.
- **T6a done 2026-10-20** ([log](E17-log.md#m3-t6a--the-panels-still-2026-10-20),
  [design §9.7](E17-design.md)): T6 split with the user (the panel and the log over time T6b; the
  status line, the cursors and the mouse T6c), who asked for reusable UI components. The
  executable's dialog items read (a picture, a DEF button and its states, a text over a picture)
  and built as components (`h3_view::ui`, the layout's `[panel]` as a list of items), the panel's
  base and `battle_controls_state` read in full and the controls' states at a turn's start built
  (`h3_view::panel`); the capture set compares the whole panel: 31 situations, 57 frames exact
  (the game's parked cursor masked); `drawn` digests what the comparisons see.
- **T6b done 2026-10-20** ([log](E17-log.md#m3-t6b--the-panel-and-the-log-over-a-battle-2026-10-20),
  [design §9.8](E17-design.md)): the user took it whole. The log's state read (new entries,
  the 3 000 ms status rule, settling, the scroll) and where each line is written; the timeline
  records what the battle writes and when, `battle_log::Log` keeps it, `scene::Panels` draws the
  panel through the battle's turns (kept colours and scroll buttons). The harness keeps panel
  changes and reads the log: the ten sequences compare the panel, every count as recorded, the
  log's item exact in 228 frames, listed in 668 (hints, T6c; rolled lines).
- **T6c-1 done 2026-10-20** ([log](E17-log.md#m3-t6c-1--the-mouses-still-2026-10-20),
  [design §9.9](E17-design.md)): T6c split with the user (the still T6c-1, over time T6c-2). The
  battle's mouse read (where it is, the cursor's kind and frame, the attack's twelve slots, the
  hints over the field and the panel, the software cursor's hot spots; its even x a drawing bug
  reproduced for the comparisons only, the user) and built as
  `h3_view::mouse` over the legal commands; stills draw the cursor, the hint and the marked
  stack's outline. 26 mouse situations exact from 100 ms; the set's parked cursor drawn, its
  masks gone: 57 situations, 85 frames exact.
- **T6c-2 done 2026-10-21** ([log](E17-log.md#m3-t6c-2--the-mouse-over-time-2026-10-21),
  [design §9.10](E17-design.md)): taken whole (the user). When the battle takes the mouse (a
  human's waiting turn; queued through actions, posted again at a human's turn), the hints in
  the log (forced or not, the hex-change rule, the target left over), entering a stack (its
  group 1 on the idle steps, stood by an action, its partial redraw), the software cursor's
  33 ms poll; built as `mouse::track` over each turn's battle from the engine, played through the
  sequences (their hint listings gone, the cursor drawn, `hover` compared) and the window (the
  mouse, pressed buttons, the hotkeys, the log's scroll); a ray hides the cursor. Every
  timeline as recorded; the sequences captured afresh with the cursor compared: 922 frames, the
  recorded counts unchanged, the hint listings gone (173 rolled lines left of 668), `hover` 16
  of 20 frames exact (four with the mouse's partial redraw's leftover pixels).
- **T7a-1 done 2026-10-21** ([log](E17-log.md#m3-t7a-1--the-magic-animations-read-2026-10-21),
  [design §7.16](E17-design.md)): T7a split with the user (the reading; the harness's casts and
  the recordings T7a-2). Which of seven players draws each spell's and creature's animation (one
  stack, the marked stacks, several, a raise, a hex, the field, their own drawers), each
  player's timing, the hero's cast frames around the spell, a creature caster's group, morale,
  fear and luck with their sounds and log lines; 16 map entries added. Candidates for T7a-2's
  recordings: animations a call names but never draws, a mass animation's missing last frame, a
  caster's group by an angle unlike the shot's.
- **T7a-2a done 2026-10-21** ([log](E17-log.md#m3-t7a-2a--the-harness-casts-2026-10-21),
  [design §7.16](E17-design.md)): T7a-2 split with the user (the harness first; the other
  recordings T7a-2b). The spell book read; the scenarios' heroes carry books; `cast:` in the
  harness and the viewer; two proofs recorded (`situations/casts.toml`): a hero's cast as read,
  a Faerie Dragon's group by its own angle confirmed (review list).
- **T7a-2b done 2026-10-21** ([log](E17-log.md#m3-t7a-2b--the-magic-animations-recorded-2026-10-21),
  [design §7.16](E17-design.md)): every player of §7.16 recorded (seven sequences in
  `casts.toml`, `dragon` again with its screens: the harness's `screens`, the box where the screen
  changed). The times read held; corrected by the recordings: Chain Lightning's 38 and Fire
  Shield's 11 drawn over marked stacks, the projectile's DEF by the opposite angle, a mass
  reaction's hit running on into standing. Confirmed: a mass animation's last frame never shown,
  Animate Dead's 50, the Liches' plain cloud; new: Chain Lightning's 37 never on the screen, a
  Fire Wall's second hex placed at the first's (review list).
- **T8 done 2026-10-21** ([log](E17-log.md#m3-t8--the-battles-end-tune-2026-10-21),
  [design §8.2](E17-design.md)): the battle's end read (the result's window picks one of six
  tunes by the side shown, the outcome and a town; played once, the effects ended, when the next
  turn would start) and recorded (`end`: decided at 3 730 ms, the viewer's timeline as recorded);
  the window plays the tune; the start sound and the heal at their loader's volume, 127. The
  volume settings and a track resuming wait for the client's options (later).
- **T7b-1 done 2026-10-21** ([log](E17-log.md#m3-t7b-1--a-heros-cast-on-one-stack-2026-10-21),
  [design §7.16](E17-design.md)): T7b split with the user (a hero's cast on one stack; morale,
  luck, Haste and Slow's walk, the count box's tint and the rest T7b-2). The viewer plays a hero's
  cast: its casting frames, a timed spell's line and animation (player 1), a resisted cast's
  sound, line and 78 beside the target, Magic Arrow's projectile and its animation over the struck
  stack's loop (players 7 and 2), their sounds; the outline cleared at the click, the spell book
  disabled from it, the aimed spell's status line. Harvested: the spells' sounds, animations and
  projectiles, the heroes' cast points; the spells' and heroes' names in the catalogue. `cast`,
  `resist`, `arrow` moved into `sequences.toml`: their timelines as recorded, `arrow`'s 168 frames
  exact, `cast`'s and `resist`'s but the count box's spell tint (T7b-2) and one frame of `cast`
  (the review list).
- **T7b-2a done 2026-10-21** ([log](E17-log.md#m3-t7b-2a--the-count-boxs-tint-haste-and-slows-walk-dispel-cure-disrupting-ray-2026-10-21),
  [design §4.3, §7.3, §7.16](E17-design.md)): T7b-2 split with the user (the parts without the
  original's rolls; morale, luck and the creatures' rolled animations T7b-2b). The count box's
  tint by its stack's spells (the spell records' sign harvested), Haste and Slow's walk time,
  Dispel, Cure and Disrupting Ray on one stack with their lines. `haste` and `dispel` recorded,
  played as recorded and their frames exact; `cast`'s and `resist`'s boxes exact.
- **T7b-2b-1 done 2026-10-21** ([log](E17-log.md#m3-t7b-2b-1--the-harness-forces-the-originals-rolls-2026-10-21),
  the runbook's "Forced rolls"): T7b-2b split with the user, who asked for the original's rolls
  reproduced at will first. `xdd.dll` redirects the calls of nine rolls (good and bad morale,
  fear, melee and shot luck, Death Stare, the Thunderbird's bolt, the Rust Dragon's acid, Poison)
  to a function that draws as the call would and returns a forced draw where the harness asks
  (`roll:<name>`, a sequence's `fail`); checked on good morale and fear in the original, four
  sequences replayed as recorded.
- **T7b-2b-2a done 2026-10-21** ([log](E17-log.md#m3-t7b-2b-2a--a-heros-luck-and-morale-on-the-originals-map-2026-10-21),
  the runbook's "Forced rolls"): at the user's word, luck made forceable. `h3-view situation`
  gives a scenario's hero the skill level behind each of its morale and luck `effects`
  (Leadership, Luck: the pack's level whose effects are that change alone); `h3mem` reads a
  stack's morale and luck. Checked in the original: the Marksmen at luck 3 and morale 3 as in
  the engine, a forced lucky shot (animation 18, its line), a failed one as the recorded `shot`.
- **T7b-2b-2b done 2026-10-21** ([log](E17-log.md#m3-t7b-2b-2b--morale-luck-and-fear-2026-10-21),
  design §7.16, §9.8): not split, at the user's word. Good luck (18) and good morale (20) over
  their stack, bad morale (30) and Fear (15) with its hit group beside them, their sounds (the
  asset tables' `[battle]` names, harvested), good morale's line after its animation and Fear's
  (GENRLTXT 729); a frozen stack never becomes the active one; the stack that acted last stays
  outlined through good morale and a freeze (found by the frame check). `luck`, `morale`, `bad`
  and `fear` recorded with forced rolls, their engine seeds searched: played as recorded, frames
  exact.
- **T7b-2b-3 done 2026-10-22** ([log](E17-log.md#m3-t7b-2b-3--the-creatures-strike-effects-2026-10-22),
  design §7.4, §7.16): not split, at the user's word. A melee strike's pending spells cast at its
  animation's end (Poison with the stack's hit, Acid Breath with the executable's own line, read
  through the catalogue's new `EXE:` source), then the strike's line and the striker's effect:
  Life Drain, Death Stare, the Thunderbird's bolt, the Rust Dragon's acid; a hero's Lightning
  Bolt; their sounds; a melee loop counts a defending stack's hit group; a cast's outline.
  `thunder`, `acid`, `stare` and `lightning` recorded with forced rolls, seeds matching the
  original's damage: played as recorded, frames as the original's but a landing flier's boxes.

- **T7c-1 done 2026-10-22** ([log](E17-log.md#m3-t7c-1--the-area-and-mass-spells-2026-10-22),
  design §7.16): T7c split with the user. The mass animation (Slow at Expert, Death Ripple and
  Destroy Undead's handlers, their lines), the area spells' animation at the hex and reactions,
  a creature's cast (the Faerie Dragon's group by the angle), `strike_animation` playing every
  stack on after its loop, the cast's tail (counts, outline), the mouse's highlight cleared as a
  cast starts, the book's empty status line. `mass` and `dragon` recorded (seed 174): played as
  recorded, frames as the original's but its redraw artifacts (the draw's log line listed).
- **T7c-2 done 2026-10-22** ([log](E17-log.md#m3-t7c-2--the-spell-objects-and-armageddon-2026-10-22),
  design §7.16): not split, at the user's word. The spell objects (Quicksand, Land Mine, Force
  Field, Fire Wall) placed by their animations at a hex, drawn in the obstacles' passes by the
  idle steps, gone with their vanish animations at a round's start before its line; Armageddon
  tiled over the battlefield with every stack's reaction, then its line. `obstacles` recorded
  (seed 517 487 719: the original's four pits): played as recorded, all 84 frames as the
  original's.
- **T7c-3 done 2026-10-22** ([log](E17-log.md#m3-t7c-3--raises-fire-shield-the-liches-cloud-and-chain-lightning-2026-10-22),
  design §7.16): not split, at the user's word. `raise_stack` (Resurrection, Animate Dead,
  Sacrifice's target, an Archangel, a Phoenix: Resurrection's 50 over the stack, a lying one's
  death group backwards, its line first), Fire Shield's return (11 over the shields with the
  striker's hit, its line), the Magogs' and the Liches' explosions (drawn plain, as spots), Chain
  Lightning (37 never shown, three rays at once for 100 ms each, 38 over every stack struck, its
  line); the rays' draws logged by the harness and kept for the frame check (the user's choice).
  `raise`, `creatures` and `bolt` moved from `casts.toml` (gone) into `sequences.toml`: played as
  recorded (seeds 9 and 566 for the original's damage); frames as the original's: `raise` 107,
  `bolt` 47 (every pixel of the rays), `creatures` 114 but the landing Archangels' redraw
  artifacts.
- **T7d done 2026-10-22** ([log](E17-log.md#m3-t7d--a-creatures-cast-its-drawing-bugs-fixed-2026-10-22),
  design §7.16): CLT-Q8's three drawing bugs fixed in what the client draws (a creature
  caster's group by the rows' angle, a missed caster standing at once, the mouse's stack
  unmarked at the action's start), the original's kept for the comparisons by
  `anim::Stage::bugs` (`h3-view sequences` only). Every sequence and situation drawn as before.
- **T9a done 2026-10-23** ([log](E17-log.md#m3-t9a--every-capture-afresh-2026-10-22-to-23)):
  every sequence (31) and situation (57) captured afresh, each as recorded (four after a rerun:
  the original's rolls and a step's lag, known traps); `kept/` refreshed, `drawn` the same.
- **T9b-1 done 2026-10-23** ([log](E17-log.md#m3-t9b-1--t9as-two-points-2026-10-23)): T9b
  split in five with the user (T9b-2 to T9b-4 the reviewer by area, T9b-5 the review list);
  `raise`'s varying `before` read as harmless (the frame check uses it in a cast only); a
  game's first screen waits through a display that dumps no 5-6-5 screen.
- **T9b done 2026-10-23** ([log](E17-log.md#m3-t9b--m3s-review-the-reviewers-and-the-review-list-2026-10-23)):
  three fresh reviewers in parallel (the user), 26 findings, 20 fixed (the timeline 7, the
  interface 5, the harness 9: a capture that differs no longer refreshes `kept/`), 5 queued;
  every frame drawn as before, the set and a sample of sequences as recorded; the review list
  accepted (the log); CLT-Q9 to Q17 answered (fixed, the original's for the comparisons only;
  Q15 listed).
- **T9c done 2026-10-23** ([log](E17-log.md#m3-t9c--the-next-milestone-the-lane-split-2026-10-23)):
  the user split the lane (CLT-Q18): sieges (M4) and then live play (M5) here, the adventure map
  in the new map-client lane (E24); the foundation and the harness common; T9d stays M3's last.
- **T9d done 2026-10-23** ([log](E17-log.md#m3-t9d--clt-q9-to-q17s-answers-built-2026-10-23),
  design §7.16): not split, at the user's word. CLT-Q9 to Q14, Q16 and Q17 fixed in what the
  client draws, the original's for the comparisons only (`anim::Stage::bugs`); Q10 in every
  creature (the DEFs: visible in 87 of 145) and in Armageddon's loop. `sacrifice` recorded (seed
  5): Q17's line confirmed, the victim leaving without a corpse in a dissolve (its time built,
  `anim::GONE`; its blend listed); played as recorded, frames as the original's but the
  dissolve's seven blending steps. Every other sequence and situation drawn as before. **M3
  done.**

### M4 — sieges

Refined at T0 (2026-10-23) with the user; the tasks in `docs/lanes/client/QUEUE.md`. The engine
plays sieges since E04c (`Siege` with the wall parts' hit points, the gate and the moat;
`WallShot`, `WallQuaked`, `WallDestroyed`, `GateOpened`, `GateClosed`, `MoatDamage`; the turrets
as stacks at hexes 251, 254, 255; BAT-SIE-*); the viewer draws none of it yet. The original's
siege drawing rests on tables the battle lane read (`installation.md` §7.27 to §7.31): per town
18 wall parts (`siege_wall_parts_by_town` 0x66D868: hit points, screen point, the hex after which
each is drawn, six pictures), the turrets (0x63CF88), the backgrounds (0x63D2A0); the pictures
are 28 PCX per town (`Sg<town><part>.pcx`: the background, five walls in two states, the arch,
two towers and the keep with their caps, the top wall, the moat and its lip, four drawbridge
states; the Tower 26, without the moat).

- **T1a, the siege still read:** the redraw's siege branches (`battle_redraw` 0x494440's parts,
  the row passes' pass 0, the moat's second call, the towers last), which picture a part shows by
  its hit points, what the background buffer composes once; compared with VCMI; the town tables
  harvested into the asset tables (moved into T1b by the user at T1a). It says which towns
  follow the same rules (the user: then only a subset is captured in T1b).
- **T1b, the siege still captured:** the situation writer places a town (faction, fort level),
  the harness steps the attacker in, the viewer draws the background, walls, gate, moat, towers,
  turret shooters and the Catapult; situations for every town with a Castle, one Fort, one
  Citadel; **damaged and destroyed walls as stills** (the user, 2026-10-23): the harness sets
  the walls' hit points in the original's memory at the start and the situation gives the viewer
  the same values, on Castle and Conflux (T1a: the rules are the same in every town).
- **T2a, the siege over time read:** the Catapult's shot (`wall_shot_animate` 0x445FD0), a
  turret's (`turret_shot` 0x465AD0), the drawbridge (`gate_open` 0x4671C0, `gate_close`
  0x4672E0: the engine reports `GateOpened` after the step, the original opens the gate
  before it),
  Earthquake (0x5A7C80), the moat's damage, the Tower's mines, the siege's cursors, status lines
  and log lines.
- **T2b, the Catapult and the turrets recorded:** hot-seat siege sequences with the original's
  rolls forced (hits, misses, a wall and a tower destroyed; the keep's and the towers' shots).
- **T2c, the gate, the moat, Earthquake and the mouse recorded** (cut in two by the user,
  2026-10-24: T2c-1 the gate, the moat and a mine; T2c-2 Earthquake, the shots and the mouse): a
  defender out through the gate and back, a stack in the moat, a mine, Earthquake, a hero with
  Ballistics aiming the Catapult, a shot through the walls; the siege cursors.
- **T3, M4's closure:** a fresh reviewer, every capture afresh, the review list, M5 refined
  (cut in three by the user, 2026-10-26: T3a the reviewers' findings fixed, T3b every capture
  afresh with the hovered item read, T3c the review list and M5; T3b cut in two by the user:
  T3b-1 the hovered item, the stills, the siege sequences and `walk`, `turn`, `climb`, T3b-2 the
  other 29 sequences).
- **Exit:** the siege situations and sequences pass, or each difference is a listed fix or a
  classified quirk.
- **T0 done 2026-10-23** ([log](E17-log.md#m4-t0--m4-sieges-refined-2026-10-23)): the cut
  above agreed; the wall states as stills by memory, on a subset of towns if the rules agree.
- **T1a done 2026-10-23** ([log](E17-log.md#m4-t1a--the-siege-still-read-2026-10-23), design
  §10.1): the siege still read (the 18 parts and their picture states, the drawbridge and its
  rope, the walls drawn in three strips across the rows, the turrets' shooters, the moat over a
  stack), the same rules in every town; VCMI differs on a few points; the harvest moved into
  T1b, the wall states on Castle and Conflux (the user).
- **T1b done 2026-10-23** ([log](E17-log.md#m4-t1b--the-siege-still-captured-2026-10-23), design
  §10.1 "Captured"; not split, the user): the town tables harvested (`[[town]]`), the siege
  drawn (`h3_view::siege`), 15 siege situations exact: every town with a Castle, a Fort, a
  Citadel, and the walls hit and destroyed on Castle and Conflux (memory writes); hot seat with
  commanded war machines (the record opens after automatic shots), the Tower by the defender's
  record (its mines).
- **T2a done 2026-10-23** ([log](E17-log.md#m4-t2a--the-siege-over-time-read-2026-10-23), design
  §10.2; not split, the user): what moves in a siege read (the wall shot, the turret's shot, the
  drawbridge, the moat, the mines, Earthquake, the mouse's siege kinds, the end tune's town);
  T2b's and T2c's sequences listed; CLT-Q19 to Q21 answered (the slips fixed, the original's for
  the comparisons; the opening's automatic acts recorded by the server lane).
- **T2b done 2026-10-23** ([log](E17-log.md#m4-t2b--the-catapult-and-the-turrets-recorded-2026-10-23),
  design §10.2 "Recorded"; not split, the user): the turrets' and the wall shots' animation
  (the rock's arc, the explosions over the redraws, the parts' states at frame 5, CLT-Q19 (1) to
  (5) under `Bugs::Original`); seven sequences recorded (`keep`, `hit`, `missed`, `automatic`,
  `breach`, `tower`, `cyclops`), every timeline as recorded, the frames exact but the listed
  differences (the first frame's outline row, the explosions' shadows, the status line's hint,
  one stale square); CLT-Q22 asked (the explosion cut at the top edge, built as recommended).
- **T2c-1 done 2026-10-24** ([log](E17-log.md#m4-t2c-1--the-gate-the-moat-and-a-mine-recorded-2026-10-24),
  design §10.2 "Recorded (M4 T2c-1)"; T2c cut in two by the user): the drawbridge (the walk's
  stop and restart, the closing, its rectangle alone: CLT-Q23 asked, built as recommended), the
  moat's damage and re-entry, a mine's blast mid-walk; `gate`, `gate-fortress`, `moat` and
  `mine` as recorded, their frames exact but the listed differences; found: a reaction's hold
  without a striker, a standing wall's hex taking a count box's place.
- **T2c-2 done 2026-10-26** ([log](E17-log.md#m4-t2c-2--earthquake-the-shots-and-the-mouse-recorded-2026-10-26),
  design §10.2 "Recorded (M4 T2c-2)"; not cut, the user): Earthquake (the shake copied, the
  explosions over every target hit), the town's end tune, the siege's mouse (16, 22, the walls'
  broken arrow); `quake`, `defended`, `aim` and `through` as recorded, their frames exact but the
  listed differences; T2b's and T2c-1's nine with the Catapult's hint recaptured without their
  ` log` masks; found: the status line kept at a hot-seat human turn with the mouse parked.
- **T3a done 2026-10-26** ([log](E17-log.md#m4-t3a--m4s-review-the-reviewers-findings-fixed-2026-10-26);
  T3 cut in three by the user): three fresh reviewers (the drawing and timeline, the mouse and
  the adapters, the harness), 17 findings: 16 fixed (a hex's every entry played, no moat over a
  flier, the turrets' shot sound, the rectangles by the fort, a still's wall names, the harness
  refusing what it cannot force; tests and the format doc), R1-3 queued; review items 10 to 12.
- **T3b-1 done 2026-10-27** ([log](E17-log.md#m4-t3b-1--the-hovered-item-the-stills-and-the-siege-sequences-afresh-2026-10-27),
  design §10.2 "Recorded afresh"; T3b cut in two by the user): the harness reads the hovered
  item per step; the status line settled (the panel's picture entered once after the opening,
  `aim`'s exception with it; the viewer tracks the hovered item, the hot-seat proxy gone); the
  stills and 18 sequences captured afresh, as recorded but `aim`'s ` log` masks; review item 13.
- **T3b-2 done 2026-10-27** ([log](E17-log.md#m4-t3b-2--the-other-captures-afresh-2026-10-27);
  not cut): the other 29 sequences captured afresh, all as recorded (`strike`, `luck` and `bolt`
  at a rerun: the original's own variation, the starting bonus likely; `sacrifice` with the
  engine's seed searched again for the original's 23); the casts' hovered item fits T3b-1's
  rule (the book's forgetting still *provisional*); `drawn` recorded; review items 14 and 15.
- **T3c done 2026-10-27** ([log](E17-log.md#m4-t3c--m4s-review-list-m5-refined-2026-10-27);
  the user present): the review list accepted (items 1 to 14 as built; 15 built at M5's
  closure, T8); CLT-Q22 to Q24 answered (a): the client draws them fixed, the original's for
  the comparisons only (Q24's switch in M5 T2); M5 (live play) refined: T1 to T8 (the epic's
  M5, QUEUE). **M4 done.**

### M5 — live play

Refined at M4's closure (T3c, 2026-10-27) with the user; the tasks in
`docs/lanes/client/QUEUE.md`. A battle played in the window: hot seat in-process first (each seat
a human or the viewer's Greedy bot), then a game on a server (by a seat token, then accounts).
The viewer plays records whose commands are all known before the first frame; live play adds
commands as they come, takes them from the mouse and the keys, and draws what a played battle
shows that the recordings did not need: the spell book, the hero's aim, the battle's dialogs,
the stacks created mid-battle.

- **T1a, a frame without the rescan** (R2-7; done 2026-10-27): `anim::Playhead` reads the
  timeline forward, a frame costing what changed since the one before (0.3 to 1 µs, against
  `Moment::at`'s 1.6 to 7 µs over `play`'s 82 seconds and 306 µs half an hour after its end; the
  2.3 ms a frame was the composing); `play`, `window` and `sequences` draw through it.
- **T1b, the timeline that grows** (T1 cut in two, the user; done 2026-10-27): `anim::Growing`
  takes the commands as they arrive (its lists only appended to); `play` and the window fight a
  scenario as they play it (`live.rs`: the session in-process, both seats held, the bot's
  command asked for when a frame reaches the timeline's end), the record, the panel, the mouse
  and the batch growing with it; `play`'s output byte for byte as fought at once.
- **T2, hot seat: the player's commands** (cut in two by the user, 2026-10-27; the Faerie
  Dragon's cast moved to T3, its key entering the hero's aim):
  - **T2a, the click's command** (done 2026-10-27): `mouse::click` and `button` (a walk, a
    strike from the slot's from-hex, a shot, a heal, a wall shot, Wait and Defend), read (design
    §9.11: the input queue emptied at every turn's start); CLT-Q24's switch; scripted presses
    over every scenario's turns give the engine's legal commands but a two-hex stack's step one
    hex back (CLT-Q25: the original's copied).
  - **T2b, hot seat in the window** (done 2026-10-27; whole, the user): `--human` (the sides a
    human plays here, the battle's human players); the battle waiting at its timeline's end
    (`Growing::waiting`), a press's or a button's command through the session, input made while
    the battle takes none dropped; the screen showing the side to act's hidden objects (every
    side's events, `Timeline::screen`); unattended runs pressing the bot's choices (design
    §9.12).
- **T3, the spell book and the hero's aim** (cut in two by the user, 2026-10-27):
  - **T3a, the spell book** (done 2026-10-27): read (design §7.17: the dialog's items, the page,
    the keys, the move's hint and cursor, the shadow), drawn (`h3_view::book`, `ui`'s DEF items,
    texts alone and areas) and used in the window (its button or C, a spell without a target
    cast at once); its stills (`book`, `book-page`, `book-fire`, `book-hint`) exact; CLT-Q26.
  - **T3b, the hero's aim** (done 2026-10-28; whole, the user): read (design §7.18: the aim's
    loop and cursor, the cast's line and the refusals, the area's marks, the spell cursor's
    frames, the callers' ends, the cast's start), built (`mouse::aim`, the aim in `track`, the
    window's aim by the book or a Faerie Dragon's F, Escape or the right button giving it up,
    unattended casts pressed through the book and the aim); `spell-aim` recorded; `cast`'s 71
    pixels found to be the book's closing, a redraw artifact (listed); CLT-Q27.
- **T4, the battle's dialogs** (cut in three by the user, 2026-10-28): read, drawn, recorded.
  - **T4a, the message box, Retreat and Surrender** (done 2026-10-28): read (design §7.19: the
    box's layout, frame, items and input, the text tables' quotes), built (`h3_view::message`,
    the window's and the stills' boxes: Retreat's and Surrender's questions and refusal, the
    book's refusal and description, "affects no one"); six stills exact; CLT-Q28.
  - **T4b, the result window** (cut in two by the user, 2026-10-28):
    - **T4b1, the window without its clip** (done 2026-10-28): read (design §7.20: the items, a
      hero-less side's face, the losses, the text, the experience, the handler), built
      (`h3_view::result`, a DEF item's mirror, the heroes' portraits; the window's result opened
      as the battle is decided, its OK closing the battle's screen); `result-retreat`,
      `result-surrender` and `end`'s last frame exact, `defended`'s but 122 artifacts.
    - **T4b2, the clip** (cut in two by the user, 2026-10-28; a port of FFmpeg's decoder, the
      user's choice, CLT-Q29):
      - **T4b2a, the decoder** (done 2026-10-28): `h3-bink` (the Bink file, the video of revision
        `b`), `h3_assets::vid`, `h3-view video` and `bink-check.sh`; the ten clips and eight
        synthetic samples as FFmpeg decodes them, byte for byte.
      - **T4b2b, the clip in the window** (done 2026-10-28; design §7.21): the playback read
        (0x597570 to 0x44DAA0, the archives' lookup), the timing and the colours found by
        running `BINKW32.DLL` as a black box (`binkprobe.exe`) and in its tables (the user's
        leave), drawn in the window, the stills and the sequences (`h3_view::clip`,
        `Draw::Video`); the harness given the clips and the DLL's clock; CLT-Q30 (the DLL's float
        DCT: listed, exact later), CLT-Q31 (two timing slips: fixed, the original's for the
        comparisons); `result-*` and `end` exact but the DCT's pixels, `defended` as before plus
        them.
  - **T4c, Auto Combat and the tactics phase** (cut in two by the user, 2026-10-28):
    - **T4c1, Auto Combat** (done 2026-10-28; design §7.22): read (the switch, the stop by the
      input queue's read at a turn's start, the panel dimmed with its button selected, the
      mouse), built (`h3_view::auto`, the panel's `Autoplay`, the window's switch and stop, the
      bot playing the human's side, `--auto`); `auto` and `auto-stop` recorded, their panels and
      cursors exact.
    - **T4c2, the tactics phase** (cut in two by the user, 2026-10-29):
      - **T4c2a, the phase drawn** (done 2026-10-29; design §7.23): read (the message at the
        phase's start, its panel 0x46C050, the panel built for the defender, the movement
        shade's overlay and search, the cursor), built (`h3_view::tactics`, `Draw::Shade`, the
        layout's `[tactics_panel]`, the message before the first turn in the stills and the
        window); seven stills exact; CLT-Q32.
      - **T4c2b, the phase played** (done 2026-10-29, kept whole by the user; design §7.24):
        read (the placement as the walk, Next Creature, Start Combat and the panels' swap, the
        shade over the turns, the computer's phase, Auto Combat in it, the keys), built (the
        engine's placement steps, `cross-lane`; the buttons' commands, `Context::Tactics`, the
        window's panel shown, `tactics::shade_at`); `tactics-play` recorded.
- **T5, what a played battle shows** (cut in two by the user, 2026-10-29):
  - **T5a, the dissolves and the created stacks** (done 2026-10-29; design §7.25): read (the
    blend, its rectangle, the stacks removed without a corpse, the created stacks, Clone's
    place and slide, Teleport's), built (`Screen::dissolve_rect`, `anim::created`, the window's
    notices, the engine's `NotCreated`, `cross-lane`); `teleport`, `clone`, `summon`, `demons`
    recorded, `sacrifice` exact; the Demons' back buffer a slip not copied; CLT-Q33.
  - **T5b, the palette effects, the panel by the turn's controller, the sounds' waits** (cut in
    two by the user, 2026-10-29):
    - **T5b1, the palette effects** (done 2026-10-29; design §7.26): read (`draw_battle_stack`'s
      chain, the recolour, Stone Gaze's glow, the petrified look, the HSV round trip, the glows'
      redraws, Stone Gaze's line), built (`h3_render::recolour`, the timeline's `LookKey`s,
      `Draw::Creature`'s `effect`); `bloodlust` and `stone` recorded, their glows and looks exact;
      `clone`'s colours exact; CLT-Q34.
    - **T5b2, the panel and the sounds' waits** (done 2026-10-29, kept whole by the user;
      design §8.3, §9.12): read (the acting side by the controller, `wait_for_sample` and
      `sample_wait` at their 30 battle sites), built (`Timeline::controllers`,
      `Panels::with_controllers`, `sound::Lengths`, the timeline's waits, the window's lengths;
      the harness's `sound` runs); `hypnotize`, `summon-turn` and six `*-sound` sequences
      recorded; CLT-Q34 answered (a).
- **T6, a game on a server** (cut in two by the user, 2026-10-30: the part that needs no
  original data first; design §11):
  - **T6a, the connection, headless** (done 2026-10-30; design §11.1): the user's dependency
    (the server's stack, blocking on the I/O thread only: `tungstenite`, `rustls` with
    `rustls-graviola` and the OS roots, `ed25519-dalek`, `getrandom`); `h3_view::remote` (the
    hello, the welcome's checks, the pins, a join by token or a game created, the record fetched
    and grown, commands, the content check), the I/O thread (`net`), `h3-view connect`; tested
    over loopback (`ws://` and `wss://`, a drop and a re-join) and against `h3-server`.
  - **T6b, the window over a server** (cut in two by the user, 2026-10-30):
    - **T6b1, the window plays a seat** (done 2026-10-30; design §11.2): `h3-view window
      --server`, the battle growing by what the server sends (polled at each frame), the turn
      from `YourTurn` with the aims' targets by `Query`, the seat's battle derived
      (`h3_view::remote::seen`), both content outcomes, a drop's re-join keeping the timeline,
      `remote_turn` (the seat's player the one human here); two windows on a local `h3-server`
      played a battle to its end, every frame exact.
    - **T6b2, the record that opens mid-battle** (done 2026-10-30, kept whole by the user;
      design §11.3): the snapshot's dead among the corpses (R2-8: raised as recorded), the box
      by the timeline's living set, the moat's strip by the fixed rows (R1-3); a re-join's
      record extends the one taken or opens afresh (`remote::rejoined`): a new timeline; a join
      mid-battle and a restart of a local `h3-server` played, every frame exact.
- **T7, accounts** (done 2026-10-30, kept whole by the user; design §11.4): `argon2` the
  engine's (the user's choice), the password from standard input shown as typed (the user's
  choice); `h3-view account` derives and keeps the key (`remote::Accounts`), the test vector
  reproduced; `Client::login` with the re-key from an earlier key due at the server after a
  password change; seats by account; `remote::farewell`; played logged in on a local
  `h3-server`, headless and in two windows to the result window, seats re-taken by account
  after drops, every frame exact.
- **T8, M5's closure:** a fresh reviewer, the recipes' starting bonus set to Gold (M4's item 15),
  every capture afresh, the review list, the next milestone refined. Cut by the user into
  concurrent fractions (QUEUE); **T8a done:** the harness's two instances, the bonus Gold,
  reviewers R1, R3, R4 and their fixes, all stills and sequences 0 to 27 as recorded. T8b cut
  in two by the user; **T8b1 done:** sequences 28 to 64 as recorded, reviewers R7 (the harness)
  and R2a/R2b (the decoder, the clip) and their fixes; **T8b2 done** (2026-10-31; the user's
  fractions: three concurrent sub-agents, the runner the leftovers): reviewers R4b, R5a to R5c,
  R6 and their fixes, R1's, R3-1's, R2b's and R7-8's leftovers; items 78 to 86, CLT-Q35. **T8c
  done** (2026-10-31, the user's checkpoint): the review list accepted as built; CLT-Q26 to
  Q28, Q32, Q33 and Q35 answered; M6 refined. **M5 done.**
- **Exit:** a battle played to its end in the window, in hot seat and on a server; the new
  screens (the book, the aim, the dialogs, the created stacks) pass against the original, or each
  difference is a listed fix or a classified quirk.

### M6 — the battle screen complete

Refined at M5's closure (T8c, 2026-10-31) with the user; the tasks in
`docs/lanes/client/QUEUE.md`, each cut with the user at its start when it outgrows half a
context. What a played battle shows of the original's battle screen that M5 did not build: a
stack's and a turret's info, the right button's popups, the combat options dialog with its
settings in effect; with them M5's gaps (its review list's "not built") and the items that
waited in the inbox for a free slot. Ranked play and the server browser follow as M7.

- **T1, the answered slips** (done 2026-10-31): CLT-Q26, Q27 (1) and (2), Q28 with the text's
  centring everywhere (the box's text the readings' only one off its centre), Q33 and Q35 (its
  tune and clip with its text) fixed in the client's profile, the original's for the comparisons
  only; `drawn` all the same.
- **T2, a stack's info** (cut in three by the user, 2026-11-02): **T2a1** (done 2026-11-02) the
  stats dialog read (0x5F3360, design §12.1) and drawn, four stills exact against the original
  but the panel's line over a Faerie Dragon (CLT-Q36 to Q38 asked, answered 2026-11-02); T2a2
  cut in two by the user (2026-11-02): **T2a2a** (done 2026-11-02) the dialog in the window
  (design §12.2: its OK, keys, hints and cursor, the key T, the battle's mouse at its close; hot
  seat and a server; CLT-Q37 and Q38 (1) to (3) fixed; six stills exact); T2a2b cut in two by
  the user (2026-11-02): **T2a2b1** (done 2026-11-02) the right button's descriptions held in a
  popup but morale's and luck's (design §12.3), the cast button into the dragon's aim (CLT-Q38
  (4)), CLT-Q39 asked and answered; four stills and a sequence exact; **T2a2b2** (done
  2026-11-03) morale's and luck's descriptions (design §12.4) as far as the observation tells
  their sources (CLT-Q40: the rest requested from the battle, server and adventure lanes, public
  when carried, as VCMI), CLT-Q41 fixed; seven stills exact; T2b cut in two by the user
  (2026-11-03): **T2b1** (done 2026-11-03) the right button's held dialog over any stack (design
  §12.5; T2a1's Ballista slip fixed), five stills exact; **T2b2** (done 2026-11-03) a turret's
  info by either button (design §12.6), four stills exact but 35 pixels of the held popup's
  shadow (listed); a box before the first turn framed by the opening's side (CLT-Q28 (2)). T2
  done.
- **T3, the right button's other popups** (cut in two by the user, 2026-11-03; the battlefield
  has no other items than T2b1's reading found): **T3a** (done 2026-11-03) the panel's controls'
  help (0x472A50, design §12.7), a disabled control's too, five stills exact; **T3b** the heroes'
  info windows (`battle_right_click`'s 0xFC and 0xFD: 0x46C370, 0x46CC10, 0x46CDF0), cut in two by
  the user (2026-11-03): **T3b1** (done 2026-11-03) the window read and drawn, held by the right
  button, its counts (design §12.8), two stills exact at their first capture; **T3b2** (done
  2026-11-03) its morale and luck (`hero_morale`, `hero_luck` read whole: the hero's own, 0 on
  Cursed Ground; from CLT-Q40's carry), CLT-Q42 asked, three stills exact.
  **T3c** (from the inbox, 2026-11-03): morale's and luck's descriptions' carried lines (§12.4's
  *not built*), cut in two by the user (2026-11-03): **T3c1** (done 2026-11-03) the hero's lists
  read whole (0x4DC320, 0x4DCAC0; design §12.9) and drawn from the carry (the artifacts,
  Leadership or Luck, the rest as temporary; the visits and the Grail in the rest meanwhile), the
  header and pictures by the unclamped value, three stills exact; **T3c2** (done 2026-11-03,
  design §12.10) the Hourglass's and the Spirit of Oppression's lines, the Angelic Alliance's
  join, a siege town's buildings and the Grail's line (the pack record's index in the asset
  tables, *provisional*); unit-tested, `stats-morale-siege` added; **T3c3** (done 2026-11-04,
  design §12.11) the buildings named by the packs' town records (the user's choice), the
  original's town built by their map slots, the writer's Grail-as-Leadership fixed, three stills
  exact (`stats-morale-siege`, `-tavern`, `stats-luck-siege`). T3 done.
- **T4, the combat options dialog:** the panel's Options read, drawn and in effect (the grid, the
  movement and cursor shadows, the combat speed, the Auto Combat options, the rest as read), kept
  in the client's settings; recorded. Cut in three by the user (2026-11-04): **T4a** (done 2026-11-04, design §12.12) the dialog
  read whole (0x46E3B0, 0x46F7B0), drawn and in the window (O and the panel's button), the
  settings file, the combat speed and both volumes in effect, CLT-Q43 and Q44 asked, six stills
  exact; **T4b** the Auto Combat options and Creature Info in effect, cut in three by the user
  (2026-11-04): **T4b1** (done 2026-11-04, design §12.13) the Auto Combat options restricting the window's bot, **T4b2a** (done 2026-11-04, design §12.14) Creature
  Info's level without new windows (F5, the status line's damage), **T4b2b** the army info
  windows on the hover, cut in two by the user (2026-11-04): **T4b2b1** (done 2026-11-04, design
  §12.15) the hover read whole (both kinds of window), the heroes' windows on the hover and kept
  after their right press, CLT-Q47 to Q50 asked and answered (Q47 copied, Q48 to Q50 fixed),
  four stills exact (`army-info-hero`, `-hero-enemy`, `-none`, `-kept`); **T4b2b2** (done 2026-11-04, design §12.15) the stacks' four windows built, filled and shown
  at levels 1 and 2, a still's status line at its level, CLT-Q48 fixed and CLT-Q51 copied, six
  stills exact (`army-info-stack`, `-stack-enemy`, `-spells`, `-stack-f5`, `-ballista`,
  `-spells-f5`); T4b done;
  **T4c** (done 2026-11-05, design §12.16; kept whole by the user) the grid, the movement and cursor
  shadows and the aims' shades drawn, F6 to F8 saved at once, CLT-Q52 to Q56 asked and answered
  (all five fixed), 11 stills exact and 5 sequences (their 17 other frames the original's listed
  redraw artifacts); T4 done.
- **T5, M5's gaps:** the book's refusal messages, the Auto Combat bot's casts and retreat
  question, Force Field's and Fire Wall's aim, Eagle Eye's message, Bloodlust's glow, the effects
  not drawn yet and their sounds' waits (M5's items 5, 9, 24, 42, 45, 79, 84), each as far as read.
  Cut in four by the user (2026-11-05): **T5a** (done 2026-11-05, design §12.17) the book's
  refusals, the aim's other messages and Force Field's and Fire Wall's aim (items 5, 9, 84),
  CLT-Q57 to Q60 asked and answered, six stills and five sequences recorded; **T5b** the bot's
  casts and retreat question (24), cut in two by the user (2026-11-05): **T5b1** (done
  2026-11-05, design §12.18) the window's computer the engine's original one (`--sight`, fair by
  default; the engine's parts by the cross-lane #739), its casts for the human's hero, CLT-Q61
  and Q62 asked and answered, two sequences recorded; **T5b2** cut in two by the user
  (2026-11-05): **T5b2a** (done 2026-11-06, design §12.19) Auto Combat's retreat question and the
  offer (the engine's part by the cross-lane #745), three sequences recorded; **T5b2b** (done
  2026-11-06, kept whole by the user, design §12.20) CLT-Q61's stop at the cast's end, a question
  at a later turn and a human's turn right after an answer, three sequences recorded, CLT-Q64
  asked; **T5c** (done 2026-11-06, kept whole by the user, design §12.21) Eagle Eye's message
  after the window and the message box with two to eight pictures (the experience after the
  window shows nothing on the battle screen: its levels come on the map), CLT-Q65 and Q66 asked,
  two sequences exact; **T5d** the effects, their waits and Bloodlust's glow (42, 45), cut in
  two by the user (2026-11-06): T5d1 done (the effects of a turn's and a round's start: the
  Wraiths' mana drain, regeneration, Poison's round damage; design §12.22; `starts`,
  `starts-sound`), **T5d2** the strikes'
  and casts', cut in two by the user (2026-11-06): T5d2a done (Death Blow, the Ogre Magi's
  Bloodlust glow; design §12.23), T5d2b done (Ice Bolt's explosion, the Familiars' channel;
  design §12.24; `channel`, `channel-sound`); **T5e**
  (added by the user at T5c) the captured artifacts' message after Eagle Eye's (§12.21),
  deferred by the user at its start (2026-11-07) to when the battle client runs inside an
  adventure game ("Later" below): its list is the adventure's outcome (HER-ART-004, `h3-game`'s
  `heroes_after_battle`), so no artifacts go into the battle's scenario. T5 done.
- **T6, the inbox's waiting items:** the deck and the two boats as situations (CLT-Q5), `h3-bink`
  as `BINKW32.DLL`'s float transform (CLT-Q30), the Demons' dissolve, the dialog items through
  `h3_ui::paint`, the purity test's holes (R2-15), R4-2 and R4-9. Cut in three by the user
  (2026-11-07): **T6a** (done 2026-11-07) the purity test's three holes closed, the dialog items
  drawn by `h3_ui::paint` alone (`h3-view`'s copy gone; `drawn` all the same) and `drawn`'s
  digest of what a sequence's masks depend on (R4-2, recorded from `master`'s viewer first);
  **T6b** the recordings (CLT-Q5's deck and boats, the Demons' dissolve, R4-9), cut in two by the
  user (2026-11-07): **T6b1** (done 2026-11-07) the deck and the two boats as capture
  situations (CLT-Q5 closed: `h3-view situation` writes empty boats, the harness boards them in
  hot seat and attacks on day 2 by clicks; `deck` and `boats` exact; design §6.2), **T6b2**
  (done 2026-11-07) the Demons' dissolve (CLT-Q67: the corpse leaves by the same slip as the
  rock, the cast's first clipped redraw copying the background into the whole back buffer;
  fixed, the original's for the comparisons; `demons` exact; design §7.25); R4-9 moved into
  T7 (its check needs every sequence with redraw artifacts captured afresh, about 51 of 91, as
  T7 captures everything); **T6c** `h3-bink` as `BINKW32.DLL` (CLT-Q30), cut in two by the
  user (2026-11-07): **T6c1** (done 2026-11-07) the decoder as the DLL's (its x87 DCT and
  dequantizers in integers; the ten clips and the samples exact against its planes; CLT-Q68
  asked, answered fix; design §7.27), **T6c2** (done 2026-11-07) the captures' listed DCT
  pixels captured again (every clip frame exact), `drawn` recorded, CLT-Q30 closed. T6 done.
- **T7, M6's closure:** a fresh reviewer, every capture afresh, the review list, M7 refined;
  R4-9 (a stricter shadow chain in `h3cap.redraws`, checked on T7's captures). Cut in three by
  the user (2026-11-09): **T7a** (done 2026-11-09/10) R4-9 and every capture afresh (all 172
  situations and 91 sequences as recorded; the stricter rule moved 1 044 pixels of 16 frames'
  listed differences from artifacts, recorded; design §7.11); before T7b the inbox's protocol
  v38 readers (done 2026-11-10: the battle's start no command, CLT-STUB-3 lifted, `drawn` all
  the same; CLT-Q69 asked; design §12.25); **T7b** (done 2026-11-10, the user's "one session,
  delegated": 12 reviewers and 6 fixers, 56 findings, 51 fixed, 3 left; CLT-Q70 to Q77 asked;
  review items 49 to 62; PR on `client/e17-m6-t7b`); **T7c** (done 2026-11-10, the user's
  checkpoint; kept whole by the user): the review list accepted as built (item 62's tests
  kept), CLT-Q42 to Q44, Q63 to Q66 and Q69 to Q77 answered, T7b's leftovers placed, M7
  refined (shortened by the user: E17 ends with it). T7 done. **M6 done.**
- **Exit:** a played battle shows every dialog and popup of the original's battle screen, each
  passing against the original or with each difference a listed fix or a classified quirk; the
  combat options in effect.

### M7 — the battle client's last steps

Refined at M6's closure (T7c, 2026-11-10) with the user, **shorter than first planned**: ranked
play, the pause by agreement and the server browser are not built in E17 ("Decisions", "Later").
M7 builds M6's answers and makes the battle a library entry a host's window runs (the map
client's battles, and later any front end), then closes the epic. The tasks in
`docs/lanes/client/QUEUE.md`, each cut with the user at its start when it outgrows half a
context.

- **T1, the answered slips** (cut in four with the user at its start, 2026-11-10):
  - **T1a done 2026-11-10** (the combat options dialog and the keys F6 to F8;
    [log](E17-log.md#m7-t1a--the-options-dialogs-slips-and-f6-to-f8-on-every-turn-2026-11-10)):
    CLT-Q43 (2) and (3), Q44 (c) in the client's profile; Q74's one click and Q75's F6 to F8 on
    every turn with the acting stack's reach in both.
  - **T1b done 2026-11-10** (the other answered slips;
    [log](E17-log.md#m7-t1b--the-other-answered-slips-2026-11-10)): CLT-Q70 (b) a heroless
    side's dialog and army info windows in its own player's colours, Q71 (b) a held panel
    button let go when a dialog takes its key's release (the original's as built until T1c),
    Q77 (b) the pictures box's rows; each in the client's profile.
  - **T1c done 2026-11-10** (the reads and captures;
    [log](E17-log.md#m7-t1c--the-reads-and-captures-the-answers-name-2026-11-10)): Q73's
    0x5994B0 read (the original starts a combat tune as the bar rises: the client's a copy in
    effect), the stills `stats-ability` (R2-1), `stats-held` (Q71: the pressed frame kept, the
    original's profile as built) and, with sound, `options-sound` and `options-speed-sound` (Q74:
    one click); the harness's `key-down:`/`key-up:` and sound stills.
  - **T1d done 2026-11-10** (the tools;
    [log](E17-log.md#m7-t1d--the-tools-2026-11-10)): `--close-result`; `Changes::after` and the
    cast's stop under test.
- **T2 done 2026-11-11** (the DEF button's own loop, CLT-Q72 (a), T7b's R3-4, M6 review item
  52; kept whole with the user; [log](E17-log.md#m7-t2--the-def-buttons-own-loop-2026-11-11),
  design §13.1): in both profiles, while the mouse holds an enabled DEF button (the panel's, the
  stats dialog's OK and cast button, the options dialog's, a box's) keys and the right press are
  dropped, the right release ends the hold with its click, the moves reach the button alone and
  the battle and the stats dialog's creature stand; a disabled panel button takes no press. The
  harness's `down:`; the stills `hold-right`, `stats-hold-right`, `options-hold-right`, exact.
- **T3, the battle as a hosted entry** (the map client lane's request for E24 M4 T5, the inbox of
  2026-10-31; cut in four with the user at its start, 2026-11-11, who agreed the entry's shape for
  the map client lane: the host owns the window, its loop and the frame, the battle drawn
  natively as any element of it, so that a later layout, HD's, shows it as a dialog over the
  adventure screen; design §13.2):
  - **T3a1 done 2026-11-11** ([log](E17-log.md#m7-t3a1-and-t3a2--the-battle-clients-library-and-the-hosted-element-2026-11-11)):
    `h3-view`'s binary became the library crate `h3-battle-client` (the user: an adapter crate,
    left out of the coverage gate as the binaries are), the `h3-view` command line its binary,
    `h3-view` the pure library alone; nothing changed in behaviour.
  - **T3a2 done 2026-11-11** (same log entry): the window's loop as the element
    `window::Hosted` (with `Prepared` and `Setup`), `h3-view window` its first host. Built
    without the original data (the user's choice); checked by the next session with the data
    staged (the windowless host test, `window --check`, `drawn`, the gate, `check.sh`).
  - **T3b**, cut in two with the user (2026-11-11): **T3b1 done 2026-11-11**
    ([log](E17-log.md#m7-t3b1--a-whole-games-battle-from-its-record-2026-11-11); design §13.3):
    a whole game's record gives each battle its player saw as a record of its own
    (`h3_view::game_record`), which the element plays to its result window and hands back
    (`Hosted::outcome`, `Ground::in_game`); `--battle <k>`; the battlefield picture's variant and
    each side's colour from the wire (CLT-Q4, CLT-Q6); the map client lane told the API.
    **T3b2 done 2026-11-11** (kept whole with the user;
    [log](E17-log.md#m7-t3b2--a-whole-games-battle-played-live-and-the-picture-by-sex-2026-11-11);
    design §13.4, §13.5): the same battle played live through the host's game
    (`game_seat::GameSeat`, `battle::Remote`, `Ground::load_game`; a test host's real game,
    `clients.yml`'s paths by #851); the hero's battle picture by the map's sex in the client's
    profile (CLT-Q78 (b): the original draws the type's).
  - **T3c done 2026-11-11** (kept whole with the user;
    [log](E17-log.md#m7-t3c--the-battles-sound-on-the-hosts-2026-11-11); design §13.6): the
    sound on the host's (`audio::HostSound`, lent by `Setup::sound` and handed back by
    `Hosted::take_sound`), the music through the common `h3_ui::music` (a track played once: the
    end's tune after the combat music's 900 ms fade-out), the focus lost and regained
    (`Hosted::focus`), the frame widened by `h3_render::screen::Widening` (0.33 ms a frame
    against 3.5).
- **T4 done 2026-11-12** (M7's and E17's closure; kept whole by the user, the session a
  coordinator of sub-agents; [log](E17-log.md#m7-t4--m7s-and-e17s-closure-closedate)): four fresh
  reviewers (21 findings, five medium, none high) and two fixers (every finding fixed, four by the
  user's decision); the captures where M7 changed the battle screen afresh, as recorded; the
  review list accepted (items 1 to 9 as built, 10 to REVLAST the review's); the open threads
  placed (E27, E24 M4 T5 and M5, the new backlog rows E28 and E29, the lane's inbox, the
  adventure lane's inbox); E17 closed (`docs/BACKLOG.md`, E27's draft, `lanes.toml`: a
  `shared/` pull request). **M7 done; E17 done.**
- **Exit:** M6's answers built and recorded; a battle runs inside a host's window to its result
  and hands back; every open thread of E17 placed in another epic or the backlog.

### The adventure lane's harness (H1, H2: its batch E3)

Taken ahead of M3's remainder on 2026-10-19 (the user): the adventure lane's E08 T22a waits on
it (`docs/rules/surveys/E08-battles.md` §13; the requests in the queue's inbox since 2026-10-13).

- **H1 done 2026-10-19** ([log](E17-log.md#h1--questions-the-difficulty-battles-from-the-map-2026-10-19),
  [design §6.3](E17-design.md)): `h3adv.py` answers a visit's questions by the record their text
  was written from (`h3lod.py`, the topmost dialog's text in memory), starts a game at a chosen
  difficulty, plays the battles a step opens (auto combat, a retreat or a surrender by side) with
  their stacks read at the start and the end, and records heroes' details, the players' resources
  before and after and a tile's monster from memory; `setup.sh` turns on the auto combat of
  creatures. The check recipe (`capture/batches/harness-check.toml`) plays each; batch 2 still
  reproduces.
- **H2 done 2026-10-19** ([log](E17-log.md#h2--the-underground-more-heroes-the-starts-reads-a-second-day-2026-10-19)):
  a `walk` onto either level (the view switched by the panel's button; shown on a shipped map),
  the hero list scrolled beyond five heroes, a level-up's skill chosen, the heroes off the map's
  experience, the date; the check recipe plays a second day.

## clients/README.md's state history

Moved out of `clients/README.md` on 2026-10-24, verbatim: its "State" paragraph, last written at M3 T3b.

**State:** E17 M0 built (2026-10-12): the workspace, its gates (`scripts/check.sh`, the CI job
`.github/workflows/clients.yml`) and the real-asset gate. M1 T2 + T3 (2026-10-12): the decoders
for palettes, PCX, DEF and MSK (`h3-assets`); the gate decodes every one of them in the user's
archives (findings: `docs/epics/E17-design.md`). M1 T1 + T6 (2026-10-12): the code reading of
the executable's drawing (design §3) and the compositor (`h3-render`) that follows it; `h3-view
sprite` draws a DEF's group over an image into a PNG. M1 T5 + T4 (2026-10-13): the battle
screen's reading (design §4) and the asset tables (`clients/assets/`, below). M1 T7 (2026-10-13):
`h3-view render`, a battle still from a record or a scenario file. M1 T8 (2026-10-13): reference
captures of the original, run under Wine in a sandbox, and the first exact diff (below). M2 T1,
T3 (2026-10-13): the capture harness and the animation timing. M2 T4a (2026-10-13): the scene
over time (`anim`), checked against the recorded sequences, and `render --at`. M2 T4b-1
(2026-10-13): the frame check, every frame of the recorded sequences against the original's. M2
T2 (2026-10-14): the window, input and audio library chosen by measurement and the user: SDL 3
(ADR-0024, `docs/epics/E17-design.md` §8). M2 T5a (2026-10-14): the SDL 3 adapter `h3-sdl` and
`h3-view window`, a battle in a window at the original's frame times (M2's exit). M2 T5b
(2026-10-14): the sound archives decoded (`h3-assets`), the battle's music and creature sounds in
the window at the times the executable plays them (design §8.2). M2 T5c (2026-10-14): M2 closed
after a fresh review; M3 (fidelity) refined. M3 T1a, T1c (2026-10-14/15): a battle in progress in
hot seat, the redraw artifacts classified. M3 T1b-1 (2026-10-15): the Arch Magi's and Beholders'
energy ray (`h3_view::ray`, design §7.12). M3 T3a, T3b (2026-10-15): the heroes and their flags;
the war machines and the First Aid Tent's heal under its magic animation (design §7.14, §7.15).

## The epic's status line until M4

Moved out of `E17-clients.md` on 2026-10-27 (M4 T3c), verbatim:

Status: **in progress**: M0 done (2026-10-12); M1 done (2026-10-13: T1, T2, T3 and T6 on 2026-10-12, T5, T4, T7 and T8 on 2026-10-13); M2 done (2026-10-14: T1, T3, T4a, T6 and T4b-1 on 2026-10-13, T4b-2a, T2, T5a, T5b and T5c on 2026-10-14); M3 done (2026-10-23: T1a–T1c, T2, T3a, T3b, T4a, T4b-1, T4b-2a, T4b-2b-1, T4b-2b-2, T5a, T5b-1, T5b-2a, T5b-2b, T6a, T6b, T6c-1, T6c-2, T7a-1, T7a-2a, T7a-2b, T8, T7b-1, T7b-2a, T7b-2b-1, T7b-2b-2a, T7b-2b-2b, T7b-2b-3, T7c-1, T7c-2, T7c-3, T7d, T9a, T9b-1, T9b, T9c, T9d); M4 refined (2026-10-23, T0), T1a, T1b, T2a and T2b done (2026-10-23), T2c-1 (2026-10-24); the adventure lane's harness H1 and H2 done (2026-10-19). Refined 2026-10-12 (E17a, the asset notes,
done the same day). Decisions: [ADR-0020](../adr/0020-clients.md) (accepted at the M0 checkpoint,
point 7 rewritten there). Working detail (code readings, formats, layouts): `docs/epics/E17-design.md`,
created by the first task that has detail to record; done tasks in full:
[`E17-log.md`](E17-log.md). Lane: client (`docs/lanes/client/HANDOFF.md`; the user's asset notes
are there). Next: M4 T2c-2 (sieges: Earthquake, the shots and the mouse recorded), M5 live play after M4
(`docs/lanes/client/QUEUE.md`). Since T9c (2026-10-23) this epic
is the battle client's; the adventure map client is E24, the map-client lane's.

## The epic's "Later" at its closure

Moved out of `E17-clients.md` at E17's closure (2026-11-12, M7 T4), verbatim; replaced there by "Placed at the closure".

**Not in E17** (the user, 2026-11-10; "Decisions"): **ranked play** (the ladders, the queue
and the accept step, the ratings, the leaderboards), the pause by agreement, the server browser
and a login dialog in the window: after E27, by a refinement of their own; first through the
website (E21). The server lane's notes on what a live client must do stay in `NOTES.md`, "The
live client". Placed at M7's closure (T4): HD layouts, graphics options beyond `faithful`, the
client's options (volumes; a two-hex stack's step one hex back by the mouse as a gameplay
option, off by default: CLT-Q25), video. The adventure map and the full game viewer: E24, the
map-client lane. When the battle client runs inside an adventure game (M7 T3's entry, E24 M4
T5): **M6 T5e**, the captured artifacts' message after Eagle Eye's (deferred by the user, 2026-11-07;
`captured_artifacts_message` 0x4772B0, design §12.21: GENRLTXT 31, eight artifact pictures a
box through `h3_view::message::pictures`, a pickup sound each), its list the adventure's capture
(HER-ART-004) told to the winner's owner; its reading of 0x4772B0 and of the artifact picture
(type 8) to finish then, a server's seat with it (built 2026-12-28, design §12.21; the rest of
0x4772B0 still to read).
