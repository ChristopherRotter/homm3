# clients/ — HoMMage's playable clients (client and map-client lanes)

HoMMage is an unofficial rules engine for Heroes III; its players' program is the crate `h3-client`,
`hommage` in the download ("The player's program", below).

**Two lanes** (since 2026-10-23, `lanes.toml`): the **client** lane builds the battle client (E17,
`h3-view`, the battle's tables, layouts, scenarios and situations), the **map-client** lane the
adventure map client (E24, its crates `crates/h3-map…` and its folder `map/`). The foundation,
`h3-assets`, `h3-render`, `h3-sdl`, both viewers' common parts `h3-ui` (E24 M3 T1a), this
workspace's `Cargo.toml`, `deny.toml`, `.gitignore`,
this file, `scripts/` and the string catalogue `text/`, and the capture harness `capture/` are
common: either lane changes them in its own pull request, an additive change freely, a change in
behaviour noted in the other lane's inbox (`docs/08-work-process.md`, "Lanes").

Everything with graphics, sound, input or a window lives here, outside the engine core. The engine
core (`crates/`) stays headless, deterministic and free of assets; clients use it through its
public crates and, later, through the server's protocol.

**State:** each lane's position is in its HANDOFF (`docs/lanes/client/HANDOFF.md`,
`docs/lanes/map-client/HANDOFF.md`), the done tasks in the epics' logs (`docs/epics/E17-log.md`,
`docs/epics/E24-log.md`); this file's earlier state history (E17 M0 to M3 T3b) is in
`docs/epics/E17-archive.md`, "clients/README.md's state history". Decisions: ADR-0020
and the epic file `docs/epics/E17-clients.md`; tasks in `docs/lanes/client/QUEUE.md`.

## Layout

A separate Cargo workspace with its own `Cargo.toml` and `Cargo.lock`, excluded from the engine
workspace (root `Cargo.toml`: `exclude = ["clients"]`) and with its own CI job. The engine's lints
are copied into `clients/Cargo.toml`, its `clippy.toml` into `clients/clippy.toml` with the bans of
the writes added ("The player's program, its folders and its package"; `check.sh` compares the two);
the engine's `rustfmt.toml`, `rust-toolchain.toml` and `.cargo/config.toml` at the repository root apply
as they are (the tools search the parent directories).

- **The gates:** `clients/scripts/check.sh` runs fmt, clippy, the tests, `cargo deny`, 100 %
  coverage of the pure crates and the CI path filter's check; the CI job runs the same script, and
  it is the full local check while CI cannot run (`docs/05-testing.md`, "CI"). It needs
  `cargo-deny`, `cargo-llvm-cov` and the LLVM tools.
- **The real-asset gate:** `cargo run --release -p h3-battle-client -- gate [--install <dir>] [--out <dir>]`
  (from `clients/`) opens the four LODs of the installation copy (default: `$H3_INSTALL`, then the
  repository's `original-data/install`, then the installation the player's program finds) as the client starts, their tables alone (CLT-Q2; E27 M2
  T3b: `h3_battle_client::lods`, a batch's entries read by their ranges), reads every entry by its
  range and decodes every PCX, PAL, DEF and MSK (it fails if one does not), prints the entries by
  extension and the times (the start's among them), and writes every entry with its verdict to
  `clients/out/gate/entries.tsv` and the inventory (findings, duplicates, names nothing mentions)
  to `clients/out/gate/report.md`; then it checks that every name in the asset tables
  (`--tables <dir>`, default `clients/assets`) is found where the game searches it and decodes.
  Then the sound archives (`Heroes3.snd`, `H3ab_ahd.snd`; skipped if absent): every WAV decodes
  with `h3_assets::wav` to SDL's own loader's samples (`clients/out/gate/sounds.tsv`), and every
  sound the tables name is one of them. Then the string catalogue (`--keys <file>`, default
  `clients/text/keys.toml`): every key's original forms are read from the text tables where the
  game searches them, each row's `%s` and `%d` as the key names them, the client's own pack beside
  the catalogue gives every key of its own (E27 M2 T6b2), and the battle log's sample lines
  compose from them. A debug build takes about ten times as long.
- **The Bink clips** (E17 M5 T4b2a): `cargo run --release -p h3-battle-client -- video [<name>...]
  [--vid <file>] [--out <dir>] [--reference <dir>] [--sample <seed>]... [--original]` (from
  `clients/`) decodes a video archive's Bink clips (default the repository's
  `original-data/battle-videos.vid`, the result window's ten; the game's `Data/VIDEO.VID` holds
  them too) with `h3-bink` and writes each as `clients/out/video/<name>` and its frames as
  `<stem>.yuv` (raw YUV 4:2:0, FFmpeg's `rawvideo` `yuv420p` bytes); `--reference` compares them
  with another decoder's (exit 1 on a difference), `--original` reads as the game's DLL reads
  (CLT-Q68). `clients/scripts/bink-check.sh` runs it against the game's own `BINKW32.DLL` under
  Wine (E17 M6 T6c1: `bink-dll.py`, the capture harness's setup first) on the clips and eight
  synthetic samples: all byte for byte. Since E27 M2 T2 a clip with a sound track also gets
  `<stem>.pcm` (its first track's samples, as the DLL's decoder gives them: 16-bit
  little-endian, the channels interleaved), compared with the reference's too; `--sound-tables
  <file>` writes the sound decoder's band scales and FFT twiddles (the DLL's, `binkprobe
  sound-tables`), and `bink-check.sh` with no arguments checks the shell's four Bink clips' sound
  (`--vid ../original-data/shell-videos.vid`; their video is T2b's, E27 design §8.4).
- **The Smacker clips** (E27 M2 T1): the same command with `--smacker` decodes a video archive's
  Smacker clips (default `original-data/shell-videos.vid`, the shell's eight) with `h3-smacker`,
  writing each frame's colour indices and palette as `<stem>.pal8` and the original's 5-6-5 copy
  of the frames (`SMACKW32.DLL`'s, CLT-Q119: the comparisons' only) as `<stem>.565`.
  `clients/scripts/smacker-check.sh` runs it against the game's own `SMACKW32.DLL` under Wine
  (`smacker-dll.py`, the capture harness's setup first) on the shell's clips, AB's `Credits.smk`
  (`H3ab_ahd.vid`) and eight synthetic samples: all byte for byte. Since E27 M2 T2 each described
  sound track is written as `<stem>.t<k>.pcm` (the samples `SMACKW32.DLL` hands Miles) and
  compared too; since E27 M2 T5a2 every frame's `SmackToBufferRect` calls (`h3_smacker::Rects`)
  as `<stem>.rects` (the clip at the buffer's corner) and `<stem>.shifted.rects` (at (83, 187)),
  compared line by line with `smackprobe rects`' text. `--play` (either format) plays each clip's sound through the window's audio at
  the effects setting 9 instead of writing files (`h3_view::clip_sound`, `HostSound::play_clip`).
- **The game shell's frame** (E27 M2 T3a; `h3-battle-client`'s `h3-view shell` until the shell's
  own crate, `h3-client`): `cargo run -p h3-client -- shell [--script
  <file>] [--no-intro]` (from `clients/`) drives the shell's screens headless (`h3_view::shell`):
  it prints the screen on, the task that builds it and the words it takes; each word read (a line
  of standard input, or of the script, echoed) ends the screen and prints the next, until Quit. A
  script's word the screen does not take ends the run with exit code 1. Since M2 T4 `--window`
  shows it in a window (the built screens drawn from `layouts/shell.toml`: the main menu at rest;
  the others black until their task; the words still from standard input), and `--steps <file>
  --frames <dir>` plays a capture recipe's steps on the shell's own clock into frames, which
  `capture/h3shell.py drawn` compares with the original's shots (`capture/README.md`, "The
  shell's screens").
  Since M2 T5a the start's clips play first unless `--no-intro` (`h3_view::shell::start`: from the
  video archives, `shell-videos.vid` standing in for `VIDEO.VID`; `--video-quality low` plays the
  Smacker copies), in the replay as the DLLs show them, in the window whole; a key or a press
  skips them. The menus take their inputs since T6a and T6b1; since T6b2 New Game's Campaign and
  Tutorial and the main menu's Credits show the client's stub, a notice over their menu whose OK
  goes back to it (the replay stops there: not the original's screens). High Scores is built
  since E27 M4 T1a (`h3_view::shell::scores`: both tables, `CampHigh.txt`'s defaults, the
  creatures stepping); since T1b Reset asks its question and its OK resets both tables, the
  window's scores file read at the start over the defaults and written at that OK (`--scores
  <file>`, else the player's `scores.toml`; never the installation's `HiScore.dat`).
  Since E27's "Begin calls play" (2026-12-01) the window plays a game begun from the scenario
  screen: at the loading screen's black the map client's play takes the window and the sound
  (`h3_map_client::play::play`), and its end is the shell's (Escape asks the original's quit question, whose OK is the main menu, since E24's last task); since
  E27 M5 T5a a saved game loaded is played the same way, restored from its commands, but a load
  whose names change the save's humans ends at the client's notice (`CLT-STUB-13`, narrowed);
  the replay plays on into play (M5 T1c1). Since E27 M5 T1b the shell lends play its dialogs (`h3_map_client::play::Dialogs`): the System Options
  button and O open them over the running map: the system options (M5 T2b, T3) and Save's
  screen, which writes the game (M5 T4a, T4b).
- **A look at the drawers:** `cargo run --release -p h3-battle-client -- sprite CPKMAN.DEF --group 2
  --background CmBkGrMt.pcx [--mirror]` draws every frame of one group of a DEF side by side over
  a PCX, as the battle draws a stack, into `clients/out/sprite/` (the base archives searched
  first, as the game does).
- **A battle still:** `cargo run --release -p h3-battle-client -- render scenarios/one-hex.toml [--seed
  <n>] [--list]` (from `clients/`) runs the scenario file (as `h3 run` reads it, packs from the
  repository's `packs/`) in-process in `h3-protocol`'s session, joins it as a spectator and writes
  that record (`clients/out/render/<stem>-s<seed>.jsonl`); a record file (`.jsonl`) is read
  directly. Its first snapshot, the asset tables and `clients/layouts/battle.toml` give the draw
  list (`--list` prints it); the assets load as one checkpoint batch; the PNG goes to
  `clients/out/render/`. Drawn so far: the background (the picture of an empty surrounding,
  CLT-Q4), the obstacles, every living stack standing on its hex, the active stack's outline, the
  heroes and their flags (M3 T3a), the war machines and the heal's magic animation (M3 T3b), the
  count boxes (M3 T4a; hidden through walks and flights, M3 T5a; a strike's kills from its end,
  M3 T5b-1; not yet tinted by spells), a hero's cast on one stack (M3 T7b-1: the hero's casting
  frames, the spell's animation over its target, a resisted cast's, Magic Arrow's and Ice Bolt's
  projectile and hit, their sounds and log lines), good luck, good and bad morale and Fear over
  their stack (M3 T7b-2b-2b: the last two with its hit, their sounds and lines), the
  creatures' effects of a melee strike (M3 T7b-2b-3: Poison and Acid Breath cast at the
  strike's end, Life Drain, Death Stare, the Thunderbird's bolt, the Rust Dragon's acid), a
  hero's Lightning Bolt, the mass and area spells (M3 T7c-1: a mass timed spell, Death Ripple,
  Destroy Undead, the area spells' animation at their hex and reactions, a creature's cast such
  as the Faerie Dragon's), the spell objects and Armageddon (M3 T7c-2: Quicksand's pits, Land
  Mines, a Force Field and a Fire Wall placed by their animations at a hex, drawn in the
  obstacles' passes and gone with their vanish animations at a round's start; Armageddon tiled
  over the battlefield with every stack's reaction), raised stacks, the creatures' own animations
  and Chain Lightning (M3 T7c-3: Resurrection's animation over a stack raised, a lying one's
  death group backwards; Fire Shield's return; the Magogs' and the Liches' explosions; Chain
  Lightning's rays from stack to stack, the original's draws in the frame check), the
  panel (M3 T6a: its picture in the acting player's colours and its buttons as the turn's start
  sets them, `h3_view::panel`; since M3 T6b through the battle's turns and with its log's lines,
  `scene::Panels`); not yet
  corpses or the grid. With `--at <ms>` (and
  `--speed <0-2>`) the record's commands are played at the original's timing first and each
  stack is drawn in its pose then (`h3_view::anim`, E17 M2 T4a); `--frames <dir>` draws so each
  time a capture's `frames.toml` lists, with the original's fidgets (the capture set, M3 T1b-2)
  and its drawing bugs (M3 T4a: the client draws them fixed, the comparisons as the original).
- **The timing check:** `cargo run --release -p h3-battle-client -- sequences [<id>]` (from `clients/`)
  plays each recorded sequence of `situations/sequences.toml` with its engine commands, times it
  with `h3_view::anim` (the original's drawing bugs in the timeline too, M3 T7d:
  `anim::Stage::bugs`; the window, `render` and `play` draw them fixed) and compares the timeline with the one the harness recorded in the
  original (`docs/epics/E17-design.md` §7.8); it exits 1 on a difference and writes the records
  and timelines to `clients/out/sequences/`. The unit tests replay the same sequences from their
  numbers, without the original files. A sequence may be a battle in progress, both sides played
  in hot seat (`situation --hot-seat`; E17 M3 T1a, the runbook's "A battle in progress").
- **A whole battle, frame by frame** (E17 M2 T4b-2a, design §7.10): `cargo run --release -p h3-battle-client
  -- play scenarios/battle.toml [--seed <n>] [--png] [--from <ms>] [--to <ms>]` (from `clients/`)
  has a simple bot fight the scenario to its end in-process (or reads a record file), as it is
  played since E17 M5 T1b (each command asked for when the frames reach the timeline's end, sent
  from its seat through `h3-protocol`'s session: `live.rs`), plays its commands at the
  original's timing with the viewer's own fidgets and draws every distinct frame:
  `clients/out/play/<stem>-s<seed>/` holds the record, `frames.txt` (each frame's moment),
  `cues.txt` (the creatures' sounds as they start and stop, T5b) and, with `--png`, `f<ms>.png`;
  `--to` past the end lets the battle idle. `--moments` (E17 M5 T1a) times a frame's moment for
  each quarter of the frames: `anim::Playhead`'s, which reads the timeline forward and draws
  `play`'s, `window`'s and `sequences`' frames, against `scene::Moment::at`'s, the reference read
  from the battle's start.
- **A battle in a window** (E17 M2 T5a, ADR-0024, design §8.1): `cargo run --release -p h3-battle-client
  -- window scenarios/battle.toml [--seed <n>] [--scale <n>] [--vsync] [--drawn-cursor]
  [--fullscreen] [--sight fair|all-seeing]` (from `clients/`) loads the battle as `play` does
  and shows each frame when it
  falls due, at the largest integer scale that fits the display. Every key goes through the
  table `h3_view::keys` (E24 M3 T1b, *provisional*): the window's own are the map window's (F2
  the music, F3 the creatures' sounds, Ctrl+F5 pause, Ctrl+F6 a frame on while paused, Ctrl+F7
  restart, Ctrl+F8 vsync, F9 the cursor's kind, F11 fullscreen, Esc quit; with Ctrl since E17 M6
  T4b2a, the user, 2026-11-04: F5 to F8 alone are the original battle's, F5 Creature Info's
  level), the battle's the original's hotkeys by
  what is open over the battle (nothing, the spell book, a message box, an aim, the result
  window: each takes its own and the window's that work whatever is open, so Esc is the book's
  close, the box's Cancel, the aim's give-up and the result window's OK there); the user's `keys.toml` (`--keys`, else the player's, "The player's program" below)
  overrides them in its `[battle]` table (its format: the usage). The panel's Options (or O) opens
  the combat options dialog on a human's turn (E17 M6 T4a, design §12.12); its settings come from
  the user's `settings.toml` (`--settings`, else the player's; its `[battle]` table of
  the original's registry values, *provisional*), else a first run's, and are written back there
  (whole, through a sibling file, the file's other tables kept: the shell's system options'
  `[system]`, E27 M5 T2b1; the graphics options' `[graphics]`, E27 M5 T7: `animated_map_under_dialogs`,
  default `false`, the adventure map's objects stepping under the system options and Save's screen,
  read by the shell's window at each play and by `h3-map-view play`, never by the replay; the sound
  options' `[sound]`, E24 M6 T9, read likewise: `wait_for_sounds`, "The player's program" below; the shell's
  window takes its music and effects volumes from the file at its start and from the settings play
  left after each play) as the dialog closes after a click and at F5 to F8; every setting is in effect (the combat speed: an explicit
  `--speed` wins for the run) but the spell book's animation, kept only. The mouse is the battle's (E17 M3 T6c-2,
  design §9.10): its cursor, the stack it marks and enters, its hints in the log; a panel button
  shows its click frame while the mouse or its hotkey (S, R, O, A, C, W, D, Space) holds it, the
  log's scroll buttons and ↑ ↓ scroll the log. Retreat and Surrender (their buttons, R and S; E17
  M5 T4a, design §7.19) ask first in a message box (the price, then "You don't have enough gold!"
  when the side cannot pay), its OK or Enter leaving the battle, Cancel or Esc fighting on. Auto
  Combat (its button or A against the computer; E17 M5 T4c1, design §7.22) lets the computer play
  the human's stacks, the panel dimmed but its button, selected; any key of the battle or press
  stops it as the next turn starts; with Combat Auto Spells set the computer also casts for the
  human's hero as each turn starts (E17 M6 T5b1, design §12.18). The computer is the engine's
  original one (E17 M6 T5b1, `h3_battle_ai`, *provisional*): on its side's world by default,
  seeing the whole battle with `--sight all-seeing`; it may cast and retreat. The sound (T5b,
  design §8.2; the installation's
  `Data/*.snd` and `MP3/`): from the battle's start its start sound plays while the clock waits,
  then the battle music loops, and every stack's sounds follow its animations; once the battle
  is decided its end's tune plays once instead, after the music's 900 ms fade-out (M3 T8, M7 T3c:
  the music through `h3_ui::music` on the host's sound, `audio::HostSound`; held and faded out
  without the window's focus); `--mute` plays none (in a sandbox: `SDL_AUDIO_DRIVER=disk` writes the mix to `./sdlaudio.raw`).
  `--measure <s>` runs unattended and prints how late the frames showed; `--check <s>` also reads
  every frame back and compares it with the frame drawn headless (exit 1 on a difference; in a
  sandbox under Xvfb); `--leave retreat|surrender` makes an unattended run's human side leave at
  its first turn it may, through the question, the battle checked against the bot's up to it;
  `--auto <n>` switches Auto Combat on at the human's n-th turn and stops it two commands later, `--auto-question cancel|retreat|surrender` answers its question when the computer would leave for the human (E17 M6 T5b2a, *provisional*: cancel by default), `--close-result` presses the result window's OK once it has shown 400 ms (and Eagle Eye's boxes after it), so the run ends with the battle instead of at its seconds (E17 M7 T1d) (an unattended run presses a fixed bot's choices, the battle checked against the same battle fought again at once, the computer's choices asked again in order). A whole game's record (`h3-server record`'s, format 4) plays its battle `--battle <k>` (from 1, the first by default) as a record, ending in its result window, whose OK hands the outcome back (E17 M7 T3b1; design §13.3). Building it builds SDL 3 from its sources: CMake, a C compiler and, on
  Linux, the X11 headers (`.github/workflows/clients.yml` lists them; ALSA's and Pulse's for the
  sound). A Windows build cross-compiles (`rustup target add x86_64-pc-windows-gnu`, `mingw-w64`,
  `cargo build --release -p h3-battle-client --target x86_64-pc-windows-gnu`); copied anywhere inside a
  checkout's `clients/`, it finds the tables, layouts and packs from its own place (the next
  section).
- **The frame check** (E17 M2 T4b-1, design §7.9): `python3 capture/h3drive.py frames` (from
  `clients/`, in a sandbox with the harness) keeps every distinct battlefield the original shows
  in each recorded sequence, draws the viewer's frame at the same times (`h3-view sequences
  --frames`) and compares them with masks against the counts in `situations/timelines/`; since
  M3 T6b the whole panel, the log's item where the original's text is the viewer's (design §9.8).
- **Without the original** (2026-10-20): `python3 capture/h3drive.py drawn` draws the viewer's
  frames of every sequence and situation at the times the last capture kept
  (`situations/kept/`) and compares their digests with `kept/drawn.txt`: a task captures in the
  original only what it lists as changed (the runbook, "Which captures a change needs").

- **The map's real-asset gate** (E24 M1 T2): `cargo run --release -p h3-map-client -- gate
  [--install <dir>] [--map <dir>] [--maps <dir>]` (from `clients/`) loads the map's tables and
  the adventure screen's layout (`clients/map/`), finds every name they hold where the game
  searches it in the four LODs and decodes it, and checks that each DEF's group 0 holds the
  frames the view draws, the terrains', rivers' and roads' as many as the highest picture any
  shipped map gives (`<install>/Maps`); since E24 M2 T5 every sound the tables name in the sound
  archives and every terrain's music in `<install>/MP3`, decoded; it prints each DEF's frames,
  encodings and run pixels, each sound's length, and exits 1 on a problem (findings:
  `docs/epics/E24-design.md` §1.9).
- **A still of the adventure map** (E24 M1 T3b1): `cargo run --release -p h3-map-client -- render
  <map.h3m> --view <x>,<y>[,<z>]` (from `clients/`) draws the adventure screen at that view as
  the original does, so far its frame and the view's terrain, rivers, roads, edge, objects and
  their shadows (T4), heroes and boats (T5a), unexplored tiles and corner gems, and writes a PNG
  under
  `clients/out/map/`; `--at`, `--cycles`, `--viewer`, `--hidden`, `--bugs original` and `--list`
  as its usage says (findings: `docs/epics/E24-design.md` §1.10). `h3-map-view situation
  <situation.toml> --out <map.h3m>` writes a situation's map (`map/situations/`, E24 M1 T3b2);
  `python3 capture/h3map.py set` compares the map's capture set with the original (the
  runbook, "The map's stills").
- **The map over time** (E24 M2 T2): `cargo run --release -p h3-map-client -- sequences [<id>]
  [--frames <dir>]` (from `clients/`) replays the recorded sequences (`map/sequences.toml`)
  without the original: the map's timeline (`h3_map_view::timeline`: the redraws, the palette
  steps, the scroll by Ctrl and the direction keys and at the frame's edges, the edge cursors)
  from each sequence's situation, its live part at 0 and its inputs, the screen drawn wherever it
  changes, every line compared with `map/timelines/<id>.txt` (exit 1 on a difference; a walk,
  E24 M2 T3a: the selected hero's steps and the path's walk at the hero speeds, its lines but the
  `screen` ones, which wait for the walk drawn, M2 T3b); `--frames` writes our frames for the harness's frame check, `python3
  capture/h3map.py frames` (the runbook, "The map's sequences").
- **Play on a map** (E24 M5 T2b): `cargo run --release -p h3-map-client -- play <map.h3m>
  [--seed <n>] [--humans <c>,...]` (from `clients/`) begins a game as the shell's Begin makes it
  and plays it through `h3_map_client::play::play`, the entry the shell calls (its window and
  sound lent, how play ended handed back: the client lane's inbox has the API); until E24 M5 T3
  the game is started in-process and its first human's start shown standing, with `window`'s
  keys and mouse.
- **The map in a window** (E24 M2 T4a, T4b1, T5): `cargo run --release -p h3-map-client -- window
  <sequence | situation>` (from `clients/`) shows a recorded sequence (its inputs replayed at
  their times) or a situation (its kept live part) through `h3-sdl` at the original's frame
  times, drawn as `sequences` draws it. Past a sequence's inputs, and in a situation from the
  start, the map takes the player's input (T4b1, design §3.10): Ctrl and a direction key (the
  keypad's too) scroll, a direction key steps the selected hero (a held key repeats), the
  pointer at the frame's edges scrolls with the edge cursors, a click shows a path the map knows
  and walks it on its destination; the cursor is the hardware one, or drawn (`--drawn-cursor`).
  The map's sound plays (T5, design §3.11: the terrain's music as the original's music thread
  plays it (T6a2), the step sound, the ambient loops; `--mute` none, `--cues <file>` writes each cue played). Every key goes through the table
  `h3_map_view::keys` (*provisional*): F2 the music, F3 the effects, Ctrl+F5 pause, Ctrl+F6 the
  next frame while paused, Ctrl+F7 restart, Ctrl+F8 vsync, F9 the cursor's kind, F11
  fullscreen, Esc quit (the battle window's own too, E24 M3 T1b; with Ctrl since E17 M6 T4b2a,
  the user, 2026-11-04). **In play** (the shell's games and `h3-map-view play` and `connect`) the
  quit key does what the original's Escape does (E24's last task, design-last §9.77): on the bare map
  it asks the original's quit question (GENRLTXT 70), whose OK ends play to the main menu; in a battle it does
  nothing but stop Auto Combat; over a window or a box it is that one's Cancel. The window's close
  button ends the program. A user's `keys.toml` (`--keys`, else the
  player's) overrides them command by command in its `[map]` table (its format: the usage); a key the client
  has bound to another command itself since (P, the puzzle map's) goes to the file's command, and the
  report's line of the keys says so. `--check <s>` reads every frame back (Xvfb in the sandbox) and plays
  every action headless to check each change shown, `--measure <s>` times them; both take the
  map's input.

| Path | What |
|---|---|
| `clients/Cargo.toml`, `clients/Cargo.lock`, `clients/deny.toml` | the client workspace (`deny.toml`: the engine's policy, kept identical by `check.sh` until M2) |
| `clients/scripts/check.sh` | the client's gates (local and CI) |
| `clients/crates/h3-assets` | decoders: palettes, PCX, DEF, MSK, the bitmap fonts (`fnt`, M3 T4a), the sound archives and their IMA ADPCM WAVs (done), the video archives' directories (`vid`, E17 M5 T4b2a); encoders for synthetic test assets (`build`); the gate's checks (`check`, `survey`); reads LOD archives through `crates/h3-formats` (a path dependency into the engine workspace) |
| `clients/crates/h3-bink` | the Bink video and sound decoder (E17 M5 T4b2a, CLT-Q29), pure and `no_std`: a port of FFmpeg 6.1.1's demuxer (`Clip`: the header, the frame index, a frame's video and audio packets, the tracks) and its video decoder of revision `b`, the game's clips' (`Decoder`: YUV 4:2:0 frames decoded in place, `Frame`, `Plane`), under the GPL-2.0-or-later with FFmpeg's copyright lines; its inverse DCT and dequantizers are `BINKW32.DLL`'s instead, the DLL's x87 arithmetic emulated in integers (`x87`, E17 M6 T6c1, CLT-Q30), and `Reading` reads as the format means (`Fixed`, the client's) or as the DLL misreads it (`Original`, for the comparisons: a residue whose first bit plane is 128, CLT-Q68); the sound (`audio`, E27 M2 T2) is the DLL's decoder: FFmpeg's revision-`b` format, its FFT Takuya Ooura's `fft8g.c` as the DLL compiled it (`fft`, credited in its header, CLT-Q120), the trigonometry in fixed point (`trig`); `build` writes synthetic clips of every block type, with sound (`sample`, `sample_sound`), `check` decodes and hashes a clip's frames and its sound. No dependency |
| `clients/crates/h3-smacker` | the Smacker video decoder (E27 M2 T1, decision 5, CLT-Q80), pure and `no_std`: a port of FFmpeg 6.1.1's demuxer (`Clip`: the header, the frame table and the trees; `Reader`: the frames in order, each palette change applied, each described track's audio packet) and its video decoder of both versions (`Decoder`: 8-bit indexed frames decoded in place with their palettes, `Frame`, which blocks each frame wrote: `Frame::written`), under the GPL-2.0-or-later with FFmpeg's copyright lines; every frame of the shell's clips `SMACKW32.DLL`'s byte for byte (`clients/scripts/smacker-check.sh`); `build` writes synthetic clips of every block type and palette operation (`sample`), `check` decodes and hashes a clip's frames and makes the original's 5-6-5 copy of them (`original_16`: the DLL converts only the blocks a frame writes, CLT-Q119); `sound` (E27 M2 T2) decodes a track's packets as FFmpeg's and the DLL's decoders do (`Samples`); `Rects` (E27 M2 T5a2) gives a frame's rectangles as the DLL's `SmackToBufferRect` does, from the decoder's map of changed spans (`Frame::spans`), ported from a reading of the DLL. No dependency |
| `clients/crates/h3-render` | the software compositor: the screen in a 16-bit pixel format, palettes truncated into it, the executable's frame drawers (shadows, outline and flag colours, mirroring, clipping), opaque images, text in the bitmap fonts (`text`: the executable's text drawer), its tint of a rectangle (`tint`) and a battle stack's palette effects (`recolour`: the glows, the petrified look, a clone's colours; E17 M5 T5b1), PNG bytes |
| `clients/crates/h3-view` | the scene model (the library: `record` reads a record (its lines by `h3_protocol::record`, the reader beside the server's writer shared with the map client lane since E24 M5 T2c; `game_record` a whole game's, each battle its player saw as a record of its own: E17 M7 T3b1; the hero ids of a `BattleStarted` need not be in the player's view yet, so names and portraits come from the battle's own snapshot, never from a look at the map at the battle's start: CLT-Q199 (a)), `anim` plays its commands at the original's timing, `scene` makes the draw list of a snapshot at a moment, `batch` holds a checkpoint's decoded assets, `compose` draws the list into a frame; `tables` and `layout` load the asset tables and the layouts, of `h3-ui`'s dialog items, and `panel` is the battle's panel of them: M3 T6a; `mouse`, the battle's mouse as a still and over time, `mouse::track`: M3 T6c; `keys`, the battle window's commands by what is open over the battle, their names and the original's keys, through `h3-ui`'s table: E24 M3 T1b). The library also has `sound` (the opening's start sound and music, the end's tune) and `clip` (the result window's clip: which, which frame when, its pixels as `BINKW32.DLL` converts them: E17 M5 T4b2b), `clip_sound` (a Bink or Smacker clip's samples and the volume it plays at: E27 M2 T2, CLT-Q121), `shell` (the game shell's frame: the menu loop's screens and switches, its headless driver's words in `shell::text`: E27 M2 T3a; what its built screens show from `layouts/shell.toml`, `shell::look`, and a capture recipe's steps on its own clock, `shell::replay`: E27 M2 T4) and `remote` (the client's side of a game on a server without its I/O: the welcome's checks, the pins, the join, the record it grows, the content check: E17 M5 T6a; the login, the re-key and the accounts file: E17 M5 T7) and `account` (what morale's and luck's descriptions tell of a stack's sources from the wire's lists of a hero's effects and an army's creatures, both creature dialogs' part: E24 M6 T1b1, moved from the battle client's `stats`); its clock, cursor, dialog items and string catalogue are `h3-ui`'s (E24 M3 T1a). Its package depends on `h3-assets`, `h3-bink` (`clip`), `h3-smacker` (`clip_sound`), `h3-protocol`, `h3-render`, `h3-ui`, `serde`, `serde_json` and `toml` only, the pure crates' allowlist in `tests/purity.rs`; its adapters are `h3-battle-client`'s since E17 M7 T3a1 |
| `clients/crates/h3-battle-client` | the battle client (E17 M7 T3a1: `h3-view`'s binary until then, a library since so that another host runs the battle; the `h3-view` command line is its binary, `src/bin/h3-view/`, with `harvest`, `play` and `situation`): the real-asset gate, the tables' harvester (the binary's), `sprite`, the headless renderer `render` with its scenario adapter, the timing check `sequences`, `play` (a battle fought by its bot and drawn frame by frame; the binary's), `situation` (a scenario's battle as a map for the original; the binary's), `window` (the battle in a window, through `h3-sdl`; with `play` it loads the battle through `battle.rs`; since E17 M7 T3a2 the battle is an element a host's window runs, `window::Hosted`, this command's window its first host: E17 design §13.2; its sound on the host's, `audio::HostSound`, since E17 M7 T3c: §13.6), `connect` (a game on a server, headless, through `net`, the connection's I/O thread: E17 M5 T6a), `account` (an account's key derived and kept: E17 M5 T7), `game_seat` (a whole game's battle played live through its host's game, `GameSeat`: E17 M7 T3b2, design §13.4) (its `shell` moved to `h3-client`, below, with the shell's own crate). It depends on `h3-view` and the other client crates and, as an adapter, on `h3-pack-battle`, `h3-battle`, `h3-battle-ai` (the window's computer, E17 M6 T5b1), `h3-content`, `h3-content-battle`, `h3-contracts`, `h3-kernel`, `h3-map`, `h3-pack-towns` and `h3-towns` (the stats dialog's buildings, E17 M6 T3c3), `h3-sdl`, `nanomp3` (the music) and the connection's `tungstenite`, `rustls`, `rustls-graviola`, `rustls-native-certs`, `ed25519-dalek` and `getrandom` (E17 M5 T6a) and `argon2` (the account's key, E17 M5 T7); its tests also on `h3-files`, `h3-game` and `h3-pack-adventure` (a test host's real game, E17 M7 T3b2); left out of the coverage gate as the binaries are |
| `clients/crates/h3-client` | the game shell (E27; the shell's own crate, E24 M5 T2b's agreement: `h3-battle-client`'s until then, so that the shell can call the map client's play, which hosts the battles through the battle client), an adapter library and the `h3-client` command line, the player's program: `shell` (the game shell's frame driven headless, `h3-client shell`: E27 M2 T3a; a recipe's frames and the window: T4), `begin` (a game's setup, M3 T6), `save` and `saves` (a saved game and its load, the load mode's list, `h3-client save`: M4), `replay_play` (a recipe's replay on into play's own loop in a window with no display, M5 T1c1). It depends on `h3-battle-client` (the archives, the string catalogue, the key table, the sound, the scenario screen's maps and the game's rules), `h3-map-client` (play, a begun game handed to it: E27's "Begin calls play"), `h3-view` and the other client crates and, as an adapter, on `h3-content`, `h3-contracts`, `h3-files`, `h3-game`, `h3-map` and `h3-sim` (the save, the engine's adventure replay); left out of the coverage gate as the battle client is |
| `clients/crates/h3-ui` | what both viewers share (E24 M3 T1a, the user's decision at its T0; common to both client lanes as the foundation is), pure and `no_std`: `clock` (a viewer's clock in the window), `cursor` (the game's mouse cursor) with `sprite` (the decoded DEF it draws), `ui` (the dialog items screens are made of, E17 M3 T6a, and their own draw items, which a viewer's scene takes), `paint` (their drawers, from any batch's assets: E24 M3 T2a; the rectangle each can change, `reach`: E24 M3 T4c), `text` (the string catalogue and its language packs), `input` (a dialog's press, hold and release of its DEF buttons, boxes and bars, one implementation for the battle's dialogs and the shell's: E27 M2 T3a, decision 20), `keys` (the table of what each key does, generic over a viewer's commands and the contexts a dialog over its screen makes, with both windows' own commands and the user's file of `[map]` and `[battle]` tables: E24 M3 T1b) and `music` (the original's music thread for a window's music stream, E24 M2 T6a2; a track played once, the battle's end tune, E17 M7 T3c). Its package depends on `h3-assets`, `h3-render`, `serde`, `serde_json` and `toml` (its own `tests/purity.rs`) |
| `clients/crates/h3-sdl` | the platform adapter (ADR-0024): every SDL 3 call and all of the client's `unsafe` code; `sdl3-sys` with SDL built from its sources and linked statically; the window (integer scale, nearest sampling, centred), its events, the hardware cursor, the read-back; a window with no display whose clock and inputs a `Script`'s (E27 M5 T1c1, `Window::headless`: no SDL call); the audio device and its streams; SDL's own WAV loader for the gate. Left out of the coverage gate as an adapter |
| `clients/assets/{base,ab,sod}.toml` | the asset tables per expansion (below): content keys to archive entry names and the drawing's numbers, asset fixes; identifiers and numbers only |
| `clients/layouts/battle.toml` | the battle screen's layout at the native resolution (ADR-0020 point 3: layouts are data): the frame, the hex boxes, where sprites stand, the stack canvas, the layer-1 pass's columns, the outline's palette entry, the heroes' and flags' canvases, the count box (`docs/epics/E17-design.md` §4), the panel below the battlefield as a dialog of the executable's items (§9.5, §9.7: its picture, buttons and the log's item, `h3_ui::ui`), the hero's spell book (`[book]`, §7.17: a dialog of pictures, DEF items, texts and areas, its shadow, the schools' order, the ribbons and its cursor; `h3_view::book`); an HD layout is another file of the same format (*provisional*) |
| `clients/scenarios/*.toml` | the client's battle scenarios (the scenario format of `packs/README.md`) for `h3-view render` and `play`: the stills T7 renders, `smoke.toml` the captured smoke battle (T8), `battle.toml` the whole battle `play` fights (M2 T4b-2a) |
| `clients/capture/` | the reference captures (below; the runbook `capture/README.md`): `setup.sh`, the driver `h3drive.py` and its screens' probes, `h3cap.py` (diffs, obstacles), the `xdd.dll` source (forwarder and virtual clock) |
| `clients/situations/` | the capture set (`set.toml`) and its situations' scenario files: what the harness shows the original, with each frame's recorded differences; the recorded sequences (`sequences.toml`, `timelines/`) with their engine commands (the casts' since M3 T7a-2a, with the screen's changes); those prepared for a recording, while any wait (`to-record.toml`, E17 M6 T5b1: the harness's only until recorded, the file removed once empty); `kept/`, what the last captures kept and the viewer's digests at those times |
| `clients/crates/h3-map-view` | the adventure map's viewer (the map-client lane, E24): the library (pure, `no_std`) holds the map's static art read from the raw `.h3m` (`art`), its live part (`live`: the objects standing, a random object's drawn template, owners, heroes, boats, the viewer's explored tiles, the path shown, the moment), the map's asset tables (`tables`), the adventure screen's layout (`layout`: since E24 M3 T2a its dialog and resource bar in `h3-ui`'s format), what the panels show (`panels`: the buttons' states and colours from the live part's kingdom, E24 M3 T2a; the hero and town lists' slots and selections, `lists`, E24 M3 T4a), what the gate checks of a DEF (`check`), the still: the draw list at a view (`scene`), its decoded assets (`batch`), the map's drawers (`draw`) and the composition into a frame (`compose`), the capture set's situations (`situation`), the map over time (`timeline`: the original's loop on a clock of milliseconds; `sequence`, the recorded sequences; E24 M2 T2), the window's (E24 M2 T4a: `replay`, the timeline run forward as the clock needs, since T4b1 given the player's actions as they come; `keys`, the window's commands, their defaults and actions, through `h3-ui`'s table) and the map's sound (`sound`: the tiles' ambient sounds and the original's sound state, cued by the timeline; E24 M2 T5), the creature dialog of an own hero's stack and its Dismiss's question (`creature`: E24 M6 T1b1, from the hero's facts, the rules, the battle's asset tables and the descriptions' sources `h3_view::account` it shares with the battle); its clock, cursor, key table and music are `h3-ui`'s (E24 M3 T1a). Its package depends on `h3-assets`, `h3-map` (the raw model), `h3-render`, `h3-ui`, the engine's pure `h3-protocol`, `h3-game`, `h3-adventure` and `h3-kernel` (a record's, E24 M4 T3a), since E24 M6 T1b1 the client lane's pure `h3-view` and the engine's pure `h3-content` (the creature dialog's), since E24 M6 T3b2b1 the engine's pure `h3-heroes` (the hero screen's experience box), `serde` and `toml` only (`tests/purity.rs`, a copy of `h3-view`'s for this crate); its adapters are `h3-map-client`'s since E24 M5 T2a |
| `clients/crates/h3-map-client` | the adventure map client (the map-client lane; E24 M5 T2a: `h3-map-view`'s binary until then, a library since so that the shell runs the map, the user's decision at M5 T0; the `h3-map-view` command line is its binary, `src/bin/h3-map-view/`): the map's real-asset gate (`gate`), `render`, `situation`, `sequences`, `records` (a whole game's record played headless), `play` (since E24 M5 T2b: play's entry for the shell, a game begun and played on the host's window and sound lent) and `window` (the map in a window through `h3-sdl`, its painter `paint`, its sound `audio` and `sounds`, a record's battles hosted through `h3-battle-client`'s element, `battles`: E24 design §5.20). It depends on `h3-map-view` and the other client crates and, as an adapter, on `h3-formats`, `h3-sdl`, `nanomp3`, `h3-files`, `h3-contracts` and, since E24 M4 T5b1 (its `window --record` hosts a record's battles, the user's choice of a dependency over a binary over both), the battle client `h3-battle-client` and `h3-view`; left out of the coverage gate as the binaries are |
| `clients/map/assets/base.toml` | the map's asset tables (below, "The map's asset tables") |
| `clients/map/layouts/adventure.toml` | the adventure screen's layout at the native resolution: the frame and its picture, the view's place, tile, loops and clip, the corner gems (`docs/epics/E24-design.md` §1.1, §1.2, §1.9), the scroll's limits and edge zones and the adventure cursor's DEF, frames and hot spots (§3.4, E24 M2 T2), the adventure dialog's items, the resource bar and what the panels' logic needs (§4.1, E24 M3 T2a); an HD layout is another file of the same format (*provisional*) |
| `clients/map/layouts/town.toml` | the town screen's layout at the native resolution: the panel below the view, the town dialog's items as `town_dialog_create` 0x5C34D0 adds them, the garrison bars' among them (E24 M7 T2b; `docs/epics/E24-design-m7.md` §7.15; *provisional*) |
| `clients/map/town/base.toml`, `ab.toml` | the town screen's view by faction (E24 M7 T1a1; `docs/epics/E24-design-m7.md` §7.1): the background, the display pieces, the halls' companions and the pieces in the drawing order, read by `h3_map_view::town` since M7 T2a (§7.14; *provisional*, M7's review list) |
| `clients/map/masks.toml` | what the map viewer does not draw yet, left out of every comparison (E24 M3 T2a): the panels' rectangles M3's later tasks draw, read by `capture/h3map.py` and the viewer's `sequences` |
| `clients/out/` | local output (renders, reports); gitignored |

The decoders, the compositor and the scene model are pure (no I/O, clock or threads; time is an
input) and tested on synthetic data: the libraries of `h3-assets`, `h3-bink`, `h3-render`,
`h3-smacker`, `h3-ui` and `h3-view` are `no_std` and carry the engine's logic lint header; `h3-view`'s `tests/purity.rs`
checks the header, the sources and an allowlist of each pure crate's dependencies (`h3-ui` and
`h3-map-view` have their own; the engine's `check-arch` does not see this workspace). `h3-view`'s binary holds the adapters. The first client is a battle replay
viewer on the real assets; a full game record/replay viewer follows.

## The asset tables

One table per rule pack, `clients/assets/<pack>.toml` (ADR-0020 point 5), generated once by
`cargo run --release -p h3-battle-client -- harvest [--install <dir>] [--packs <dir>] [--out <dir>]` from
the installation copy's `Heroes3.exe` and `H3bitmap.lod` (`cranim.txt`, `crtraits.txt`,
`hotraits.txt`, `sptraits.txt`), keyed by
the committed packs (its default `--out` is `clients/out/harvest`, so a fresh harvest is diffed
against the committed tables, never written over them); afterwards they are source, edited by hand
and reviewed as diffs. The client
never reads the executable. Loader: `h3_view::tables` (pure); `tests/tables.rs` checks them
against the packs; the gate checks their names against the archives. The format (*provisional*,
on the M1 review list):

- `[table]`: `id` (the pack's) and `depends` (the pack's dependencies). An expansion selection
  is a table id: it loads that table and its dependencies, dependencies first; keys are
  qualified by their table's id (`base:pikeman`). Unknown sections and fields, unknown or
  circular dependencies and a key defined twice are errors.
- `[battle]` (in exactly one table of a selection): `groups`, the creature DEF groups the battle
  shows (`moving`, `mouse_over`, `standing`, the reactions `hit`, `defend`, `death`, `strike` and
  `shoot` up, straight and down, `move_start`, `move_end`; design §7), `hero_groups` (a battle
  hero's: `standing`, `idle`, `defeat`, `victory`, `cast`; M3 T3a), `flags` (the left and the
  right side's flag DEFs), `hero_pictures` (the heroes' battle pictures by the hero class's town
  × 2 + female, `hero_battle_defs`' 18 records, each `def`, `cast`, `cast_frames`; optional; E17
  M7 T3b2, design §13.5), `magic` (M3 T3b: the magic animations by number, each `def`, `place`,
  where it is drawn over a stack, 0 on the hex, 1 centred, 2 above, 3 beside, higher not over a
  stack, and `translucent`; design §7.15), `heal_sound` (the First Aid Tent's heal),
  `resist_sound` (a spell resisted by the stack it was aimed at; M3 T7b-1) and
  `good_morale_sound`, `bad_morale_sound`, `fear_sound`, `luck_sound` (the rolled effects over a
  stack; M3 T7b-2b-2b, optional, entry names without an extension), `drain_sound`,
  `thunderbolt_sound` (Life Drain's and the Thunderbird's bolt's; M3 T7b-2b-3, optional),
  `wall_explosions` (a wall shot's two explosion DEFs: a shot with damage's, then one without;
  M4 T2b), `wall_sounds` (their landings' sounds, the same order) and `siege_sounds` (the
  drawbridge's and a Land Mine's blast; M4 T2c-1), each optional, the sounds entry names without
  an extension (a siege without them draws no explosion and plays no such sound).
- `[[creature]]`: `key`, `original` (its original id, the executable's creature number: its
  record among `crtraits.txt`'s creature rows; M3 T4b-1), `def` (the battle sprite), `times` (`cranim.txt`'s fidget interval, walk,
  attack and flight distance as the executable keeps them: scaled by 9000, 500, 500, 115 and
  truncated), optional `troop_count_offset`, `attack_climax`, `missile` (a shooter's projectile
  DEF), `missile_offsets` (up, straight, down; x, y), `missile_angles` (12, in degrees), `ray`
  (a ray shooter's five colours, R, G, B from the ray's edge inward, M3 T1b-1) and `sounds`
  (T5b: the sound archives' entries of `move`, `attack`, `wince`, `shot`, `death`, `defend`,
  `start`, `end`; one the creature lacks is left out; `h3-view harvest` writes them).
- `[[hero]]`: `key` (a hero type's), `original` (its hero type, its record among
  `hotraits.txt`'s; M3 T7b-1), `def`, its battle picture (by its class's town and its sex, design
  §4.5; M3 T3a), and from the same record `cast` (its cast point in the DEF's frame, x, y) and
  `cast_frames` (the casting group's frames played before the spell; M3 T7b-1, design §7.16);
  `small_portrait` (its small portrait, the same record's +0x30; E27 M3 T3b1: the scenario
  screen's advanced options); `female = true` for a female hero type (the static hero table's +0; E17 M6 T5a: the Summons'
  box's pronoun, design §12.17); `picture` (its own record of `hero_pictures`, the same DEF and
  cast, of its own sex: the client draws the other sex's when a map gave it; E17 M7 T3b2).
- `[[spell]]` (M3 T7b-1): `key`, `original` (its spell number, its record among `sptraits.txt`'s
  spell rows), optional `animation` (its magic animation's number, the spell record's +8),
  `sound` (the record's +4, an entry name without its extension) and `projectile` with
  `projectile_angles` (the DEFs a handler flies and their angles in degrees: Magic Arrow's and Ice
  Bolt's).
- `[[battlefield]]`: `key` (a terrain's, or a special battlefield's: the packs' `[[battlefield]]`
  of `battle.toml`, M3 T2) and `backgrounds` (the pictures by the variant the adventure map
  picks; a special battlefield has one, which wins over the terrain's).
- `[[town]]` (M4 T1b, design §10.1; *provisional*, a review-list item): `key` (a faction's: the
  packs' `[[faction]]`, whose order is the town type), `original` (the town type), `background`
  (the siege's, in place of the terrain's), `turrets` (`shooter`, the creature drawn in them by
  its original id; `shift`, its drawer's extra x: 44 for a two-hex creature, 5 less for the
  Medusa; `missile`; the `keep`'s, `lower` and `upper` tower's points) and `parts`, the 18 wall
  parts by index (WALLS.TXT's rows): `at` (the picture's top-left), `hex` (the hex whose pass
  draws it, absent for the drawbridge, its rope, the moat, its lip and the back wall) and
  `pictures` (five, by the part's picture state; empty: none).
- `[[obstacle]]`: `key` (`obstacle_<n>`, the packs' numbering) and either `def`, `rows` (height in
  hex rows) and `layer` (1: drawn before every stack, 0: in the row passes) for a usual obstacle,
  or `pcx` and `at` (its top-left on the screen) for an absolute one.
- `[[fix]]`: `id` (`CLT-QUIRK-<n>`), `source`, `target` (the key it changes), `summary`; the change's
  own fields come with the first fix (none yet).

Which table an entry belongs to is the pack that defines its key (since M3 T2 every entry's: the
SoD fields and their obstacles in `sod.toml`); `harvest` would keep graphics no pack defines in
`base.toml`. Where the names and numbers come from: `docs/epics/E17-design.md` §5.

## The map's asset tables

The adventure map's tables (E24 M1 T2), `clients/map/assets/<pack>.toml` (only `base.toml` so
far: the AB and SoD packs add nothing the view draws until their objects come, T4), in the rule
packs' dependency graph as the battle's; written from the code reading (`docs/epics/E24-design.md`
§1.3 to §1.6) and maintained as source. Keyed by the `.h3m`'s codes, not by the packs' keys: the
map's static art is the raw map's (*provisional*, on the M1 review list). Loader:
`h3_map_view::tables` (pure); `tests/tables.rs` checks the committed table, the gate its names.
The format:

- `[table]`: `id`, `depends`, as the battle's tables.
- `[map]` (in exactly one table of a selection): `edge` (the map's edge, `edg.def`), `path`
  (the path's arrows and their shadows, `adag.def`, its 50 frames; E24 M1 T5b2), `road_offset`
  (how far below its tile a road is drawn, 16), `cycle_ms` (the palette cycles' step, 200),
  `frame_ms` (the objects' frame step, 180), `scroll_steps` (a scroll step's tiles at the three
  scroll speeds, 1, 2, 3), `scroll_ms` (the edge scroll's time between steps, 70) and `poll_ms`
  (the mouse poll's, 33; E24 M2 T2); `[map.walk]` (E24 M2 T3a): `groups` (the walking group by
  the step's direction, 8), `frames` (the frames a walking group steps through, 8), `frame_ms` (a
  frame's time at the hero speeds 1 to 3, 50) and `pixels` (per hero speed 1 to 4 the pixels each
  frame slides the view by, summing to a tile; none at speed 4, one draw); `[map.shroud]`: `full` and `edge` (the
  unexplored tiles' DEFs) and `pieces` (each mask's piece, 256 numbers: the executable's table);
  `[map.heroes]` (E24 M1 T5a): `classes` (a hero's map DEF by class, 18), `flags` (its flag by
  owner, 8), `boats` and `waves` (by type, 3 each), `boat_flags` (by type × 8 + colour, 24) and
  `groups` (the group each facing 0–7 draws; mirrored above 4), each list of exactly its
  length; `[map.owners]` (E24 M1 T5b1): `palette` (`game.pal`), `neutral` (the entry of an
  object without an owner, 63; a colour's is the next but the colour) and `classes` (the classes
  whose bodies draw their flag pixels in it); `[map.towns]`: `village`, `fort` and `capitol` (a
  town's picture by faction without a Fort, with one, with a Capitol: 9 each); `[map.records]`
  and `[map.minimap]` (E24 M3 T3a: what a tile records of its objects, the minimap's colours,
  sizes and box; `docs/epics/E24-design.md` §4.4); `[map.lists]` (E24 M3 T4a, §4.5): `portraits`
  (a hero's small portrait by its record's portrait, 163), `movement` and `mana` (a bar's frame by
  the points left or the mana: `step`, `round`, `top`, `from`) and `towns` (the town list's
  frames in `itpa.def`: `empty`, `selected`, `fort`, `village`, `faction`, `built`); optional
  `[map.sound]` (E24 M2 T5, *provisional*; `docs/epics/E24-design.md` §3.11; without it the map
  plays no sound): `flying` (the flying hero's step sound, `horse10.wav`), `loops` (the ambient
  loops' WAVs by the original's index, 70), `volumes` (a loop's volume by distance 0 to 3),
  `shore` and `shore_pictures` (water below that picture sounds as that loop), `loaded_as` (the
  map's classes the game loads as others, `[map's, game's]`), `ownable` and `hole` (the classes
  a tile without an entrance records first: 0x505610's walks), `objects` (an entrance tile's loop
  by class, `{ class, subclass?, loop }`, the first that matches), `dwelling_creatures` (a
  dwelling's creature by subclass), `creatures` (its loop by creature, `{ creatures, loop }`) and
  `creature_default`, `mines` (a mine's loop by type) and `abandoned`, `blocking` (a tile's loop
  without an entrance by its class) and `grounds` with `ground_loops` (the special grounds of a
  tile of no class, the first from the top, and their loops); every loop named by its WAV name,
  one of `loops`.
- `[[terrain]]`, `[[river]]`, `[[road]]`: `code` (the `.h3m`'s; 0 is no river or road), `def` (a
  tile's picture is its group 0's frame), optional `cycles` (the palette ranges the tick rotates,
  first and last entry); a terrain's optional `music` (its track's name, `MP3/<name>.mp3`; none
  where the music goes on, rock) and `step` (the walking hero's step sound; E24 M2 T5). A code
  defined twice in a selection is an error.

## The string catalogue

Every text the client shows is a key's message, looked up in language packs by priority: the
player's pack, the client's own, the original's (E17 M3 T4b-1; the user, 2026-10-13 and
2026-10-19; ADR-0020's amendment draft in `docs/lanes/client/adr-drafts/`; detail:
`docs/epics/E17-design.md` §9). Library: `h3_ui::text` (pure; `h3_view::text` until E24 M3 T1a); the command `h3-view text`
prints every key's forms from the installation, or one key's text (`h3-view text
battle.log.damage attacker=Imps damage=4 count=2 [--pack de.json]`). The battle log's lines are
composed from the keys as the executable composes them from its rows (`h3_view::battle_log`, M3
T4b-2a, design §9.4: a strike's damage and perish rows, wait, defend, morale, luck, Fear (M3
T7b-2b-2b), Life Drain, Death Stare, the Thunderbird's bolt, Poison, Acid Breath (M3 T7b-2b-3),
a cast without a target, Death Ripple's and Destroy Undead's damage, an area spell's (M3 T7c-1),
Armageddon's (M3 T7c-2), a raise's (M3 T7c-3), and the log
entries a line becomes; the text the log's item shows, M3 T4b-2b-2; the heal's and the round's
lines, which event writes which line and when, and the log kept as the executable keeps it, M3
T6b, design §9.8); `h3-view text --log` prints sample lines, and the viewer's frames show the
log's lines over the battle.

- **The key catalogue** `clients/text/keys.toml` (committed; identifiers and numbers only, as the
  asset tables): `[[key]]` with `id` (lower-case segments of letters, digits and `-` joined by
  `.`), `args` (the names its messages may use, each `text` or `number`), `plural` (forms by the
  number `count`), `contexts` (forms by the argument `context`) and `original`, its forms in the
  user's text tables: `form` (the suffix: `one`, `other`, a context; none for the only form),
  `at = "<TABLE>:<record>[:<column>]"` (records from 0 with the header rows) or
  `at = "EXE:0x<address>"` (M3 T7b-2b-3, *provisional*: a string of the user's `Heroes3.exe`
  itself, read at run time, for a line the executable writes from its own text: Acid Breath's)
  and `printf` (the arguments the row's `%s` and `%d` or `%i` stand for, in order);
  `[[family]]`: a key per asset-table
  entry (`creature`: `creature.<table>:<key>`, a creature's names; `spell` and `hero`, M3 T7b-1),
  its row the non-blank record of its original id from `first` (with `by`, the records whose
  column `by` is filled: `sptraits.txt`'s group rows fill only their first), its forms' columns in
  `forms` (plural), in `contexts` (by the argument `context`: a spell's description by mastery,
  E17 M5 T3a), or its one form's in `column`; `list` names another family's entries (the
  `spell` list for `spell-text`); `raw = true` takes the texts as they are, not as `printf`
  rows (a `%` is a percent sign). Unknown fields are errors.
- **A language pack** is nested JSON with i18next's conventions: objects nest a key's segments,
  a string is a message, `{{name}}` a placeholder (any other brace is text: the original's
  highlight braces stay), the suffixes `_<context>` and `_<category>` its forms (`_one`, `_few`,
  `_many`, `_other`: CLDR's integer rules for the pack's language, which is its file's name,
  `de.json`). A lookup tries `<key>_<context>_<category>`, `…_<context>_other`,
  `…_<context>`, `<key>_<category>`, `<key>_other`, `<key>` in each pack, then the next pack; a
  key no pack has shows itself.
- **The original's text** is read at run time from the user's tables through the catalogue, with
  the executable's rule (`one` for exactly 1); it is never committed, nor is a translation of it:
  a player may load a pack of their own, which the project neither ships nor hosts (CLT-Q7).
- **The client's own pack** `clients/text/en.json` (committed since E27 M2 T6b2, with the
  client's first own strings: the shell's stubs' notices, `shell.stub.*`) holds the messages of
  the keys without `original` forms, beside the key catalogue (`h3_battle_client::text::own_pack`;
  a pack beside another `--keys` file is that one's). The catalogue asks it after the player's
  pack and before the original's (`h3-view text`, and every client's catalogue,
  `h3_battle_client::log::catalogue`); an entry no key names, a placeholder its key lacks, or one
  of the client's own keys it gives no last form of (`<key>`, a plural key's `<key>_other`:
  `Pack::lacks`) is an error, which the gate checks too.

## Reference captures

*Provisional* (E17 M1 T8, M2 T1, T3; ADR-0020 point 9; `docs/epics/E17-design.md` §6, §7). The original
runs unattended in a Linux sandbox under Wine, on a virtual X display at 16 bits, from a copy under
`original-data/` (never the installation); our `xdd.dll` takes over its clock, so every frame is
taken at an exact game time, and a driver steers it by fixed coordinates, recognising screens by
probe pixels. The capture set (`situations/set.toml`: every land terrain and special
battlefield, human-first openings, two-hex stacks facing either way, usual and absolute
obstacles, every hero's battle picture and the heroes' idle motion) runs with one command and compares
each frame with our render at its time, outside masks over what we do not draw yet. The game's own battle state
is read from its memory (M2 T3, `capture/h3mem.py`), so the recorded sequences
(`situations/sequences.toml`: a walk, shots, a flight and a strike with its retaliation) check the
animations' timing millisecond by millisecond against timelines of numbers. The runbook, its
common uses and its traps: [`capture/README.md`](capture/README.md). Captures stay in the sandbox
or `clients/out/` and are never committed (ADR-0009).

## The player's program, its folders and its package

E22 M4. `h3-client` is what a player starts, under the name `hommage` in the package: cargo's name
stays for a checkout and its scripts, `packaging/client/archive-client.sh` names the file. What the
program prints of itself goes by its own file's name (`h3_battle_client::version::program`), so a
text never writes one of the two out. The viewers `h3-view` and `h3-map-view` are tools for building
it, though the rules below hold for all three.

**The program's own files** (asset tables, layouts, texts, packs) are found by
`h3_battle_client::assets::clients_dir`, never by a path compiled in: the folder
`$H3_CLIENTS_DIR` names (tests, a try with other files); else, going up from the program and then
from the working directory, the first folder with `data/clients/` (a package) or with the
checkout's `clients/`. The packs lie beside it, in `packs/`. `h3-client check` reads them all and
says whether they are whole, each of `assets::FILES` there and not empty (a part of a pack may be
missing to the rules without a word); it needs no installation.

**The player's files** (E28 M1 T1, E22 M4 T8; `h3_battle_client::folder`) lie in two places.

- **An install**, that is, an unpacked package (the list `FILES.txt` beside the program,
  `h3_battle_client::package`) that is set up (an `install.txt` in its folder), holds what the player
  sees and edits in its own folder: `settings.toml`, `keys.toml`, `scores.toml`, `install.txt`,
  `saves/`, and `game/`, the copy of the original's files. No package's list may name one of these
  (`folder::PLAYERS`), so an update leaves them alone. An install that cannot be written any more is
  told, once, and the user's own folder stands in (`installs-not-written.txt` there keeps the answer,
  until the install can be written again: what was saved meanwhile is copied into it then).
  What lay in the user's own folder before the install was set up is copied into it then, nothing
  secret and nothing over a file that is there (`h3_client::brought`). A program's folder that has the
  player's files but no list that reads, or an update broken off in it, stops the start with the
  reason (`package::here`): another folder's settings would look like theirs lost.
- **The user's own folder** holds what is secret, always: `accounts.txt`, `pins.txt`, `seats.toml`
  (beside `pins.txt`), and `games/` with the saves of servers' games, whose files are the keys to them
  (`saves::Folders`); also `installs.txt`, the places of the installs. **Without an install** (a build
  in a checkout, a package not set up) it holds all of the player's files, the saves in `games/`. The
  system names it (`h3_sdl::user_folder`, without a window too): `%APPDATA%\hommage` on Windows, by
  SDL; `$XDG_DATA_HOME/hommage` or `~/.local/share/hommage` on Linux, by the specification SDL follows but
  for an empty or relative variable, which counts as unset. When it cannot be made the program says so
  and stops: the working directory never stands in for it.

`settings.toml` keeps the network play's two values in its `[network]` table (E24 M8): `server`, the
address TCP/IP dials (written by hand, `--server` before it), and `name`, the player's name of the
Multiplayer dialog, written where the dialog takes one.

Its `[sound]` table holds one switch, written by hand (E24 M6 T9): `wait_for_sounds`, `true` when it is not
there. On, play waits for a sound where the original does, at most 4 s: at a hot seat's turn after "<name>'s
turn", after a spell cast on the map, a building built, a hero hired in a town, and in battle. With
`wait_for_sounds = false` nothing waits and the sound plays on, as under the HD mod. `--wait-for-sounds on|off`
(`h3-client shell --window`, `h3-map-view play`, `h3-view window`) goes before the file for one run. A battle's
start sound follows it too: off, the battle and its music begin at once under it. A record's battles on the map
always wait.

Its `[game]` table holds one choice, written by hand (E24 L2): `computer`, who plays the colours no human
holds in a game on this machine. `"fair"`, when it is not there, plays on what its player may know;
`"faithful"` is the original's computer player, which reads part of the map through the fog. It is read when a
game begins and stays the game's: a restart keeps it, a save holds it, a loaded game plays its save's.
`h3-map-view play --computers fair|faithful|idle` says it for one game (`idle`: each of their turns ended at
once, the scripted games').

- **A file in the working directory wins**, for each name by itself: if `./settings.toml` exists it
  is read *and written*, and the folder's is neither; if it does not, the folder's is read and
  written, and nothing is ever made in the working directory. `./games` wins only when a save of
  the client's is in it (a `games` folder is a common thing to have). In a folder of the original's
  installation, or of the program's own install, nothing wins. An option (`--settings`, `--games`) goes before both.
- **Nothing is ever written into an installation** by any of the three programs, whether an option, a
  variable, the working directory or a symbolic link names the place: `h3_battle_client::writes`
  holds every write and refuses it there, a path the player named already at the start. A new write
  goes through it too: `clippy.toml` here bans the others, and the programs started and SDL's
  writes with them (an exception is an `#[expect]` with its reason; Windows' own code, which clippy
  does not see on Linux, is read by a test). It cannot know a folder from below an installation shown
  elsewhere without a link (a bind mount, a network share of `Games` alone), one whose folders cannot
  be listed, or a place changed by another program just as it writes. A hard link to an
  installation's file looks like any file: a file that is there is replaced by a new one, never
  written into, unless a symbolic link leads to that hard link.
- `accounts.txt` and `seats.toml` (the tokens of the seats held on servers) are secrets: on Unix they
  and the folder are the owner's alone (0600, 0700).
- `$H3_PLAYER_DIR` names another folder: the gates and the capture harness set it, so that they
  never read the settings of whoever runs them; a `cargo test` by hand without it takes
  `target/player`. It moves all of the player's files, an install's too. A replay (`h3-client shell --steps`, a script)
  reads neither the settings nor the saves of the folder.

**The installation** (`h3_battle_client::install`), only ever read: `--install`, else
`$H3_INSTALL`, else in a checkout its staged copy (`original-data/install`), else the copy in the
program's own folder (`game/`), else the one remembered (`install.txt`), else the usual places (GOG's
registry entry, the original installer's, GOG's and the old default folders; on Linux the same folders
in Wine's and Lutris' drives). `h3-client install` tells the one in use and why. It is an
installation when `Heroes3.exe` is there and the four LOD archives read; one named by the option or
the variable that is none is an error that says which of the two named it, never passed over. The
viewers take the same one but do not ask.

**The first start** (E22 M4 T8; `h3_client::first`) asks in the system's dialogs (`h3_sdl::dialogs`), or
at the console where there are none: a new install or the update of an older one, where Heroes III is,
whether to copy its files. It asks in a package that is not set up, with a person there (standard
input is a terminal, the video driver not `dummy`) and nothing named by the option or the variable; so
a script, a gate or a kit never meets a question, and a checkout's build asks only in the terminal, as
before, when it finds no installation. `h3-client install --new`, `--copy` and `--update <folder>` do
the same without a question.

- **The copy** (`h3_battle_client::copy`) has what the client opens and nothing else: `Heroes3.exe`, in
  `Data/` the four LODs, the two sound and the two video archives, `MP3/*.mp3`, `Maps/*.h3m`. A test
  reads the client's code for a file of the original's opened anew: one that is not in the copy fails
  it. Each file is written with its size and a checksum compared, `H3bitmap.lod`, by which every write
  guard knows an installation, last of all under its own name: until then the folder is the copy's to
  write, from then on nobody's. So the guard has no exception for it. The files are read-only. The
  copy's own file `about-this-copy.txt` lists them with their lengths: one broken off is removed, at
  the next "Copy" alone, only when nothing else is in it. A finished one that lost a file is not mended
  (that would need a way around the guard); the player is told to move maps of their own and delete it.
- **The update** (`h3_battle_client::update`) replaces the files the older install's `FILES.txt` names
  by this package's, through a folder beside them (`update.part`), and puts the old ones back when one
  fails or at the next "Update" after a stop, whatever moment that was. An archive unpacked by hand over
  a stopped one mends it: the version whose list is there then, whole, stays. The program may have another
  name in the new package; one that the player renamed stays as the old version, and is told. A list is another folder's text and not trusted: a name that is not plainly a
  package's own is refused. A file of the player's in the place of one that only the new package has
  stops it, and so does one that a virus scanner takes meanwhile. No text calls a folder one to delete
  unless nothing but a package is in it.

**On a server** (E24 M8 T7c to T8b): New Game, Multiplayer, TCP/IP lists, hosts and joins whole
games on the server that `settings.toml` names (`[network]`, `server = "wss://h3.example.org"`; without a
scheme `ws://` and port 7878), else the one Search is told; `--server` goes before both. It is the
address the server calls itself by (`public_url`), or the client refuses it. A game begun is taken up
again with `h3-client shell --window --online "<address> --game <n> --player <n>"`, by the token in
`seats.toml`. Online, accounts and ladders are E28's; battles by themselves need `h3-view`. What the
packages' texts promise of this, `packaging/tests/test_release.py` holds.

**`hommage://` links** (letters only: a plain `xdg-open` takes no digit in a scheme):
`hommage register-link` has the system start `hommage open "<link>"` for them, for the current user
only: a desktop entry in `$XDG_DATA_HOME/applications` made the scheme's handler with `xdg-mime`, or
`HKEY_CURRENT_USER\Software\Classes\hommage` with `reg.exe`.
Another program that opens them already is told and left (on Windows one registered for all users is
only told: the user's own comes before it), and `unregister-link` removes only what this program
wrote. A link comes from any web page, so `open` takes exactly one argument, at most 2048 bytes of an
address's characters, and shows nothing of one that breaks this (`docs/06-security.md`). It answers
"not yet" until E21 M2 and E28 give links a meaning.

**The package** (`packaging/client/`): `archive-client.sh <target>` packs
`hommage-client-<version>-<target>`, a `.zip` for `x86_64-pc-windows-gnu`, a `.tar.gz` for
`x86_64-unknown-linux-gnu`: `build-client.sh`'s program as `hommage`, the player's `README.txt`,
`data/` (the tables, layouts, texts and packs above) and the licence's files. `test-archive.py` lists every file
that may be in one, so nothing of the original or of a capture gets in, and `--run` starts a Linux
one's program in an empty place. Linux's is built with `--container` (Ubuntu 20.04), so that glibc
2.31 is enough; built on a newer system it asks for that one's. SDL is linked statically and loads
X11, OpenGL and the sound as it runs; Wayland's desktops run it through Xwayland. Each archive has
the linker's map compared with `packaging/notices.toml`: an SDL update needs its entry reviewed. The
viewers stay out of the package.

## Asset policy

- **No asset ever enters git or CI** (ADR-0009). The clients read the sprites, images, fonts and
  sounds from the user's own installation at run time; the installation is read-only.
- Decoders are tested on **small synthetic sprites** built in the tests (invented pixels and
  palettes), plus a **local real-asset gate** that runs only on a machine with the installation,
  like `cargo xtask verify --with-original-data` in the engine.
- A **headless render-to-PNG mode** lets agents check what a screen looks like without a window.
  Screenshots stay local: they go to a gitignored directory (`clients/out/`) and are never
  committed.
- The client lanes need the user's computer online for the real assets (`AGENTS.md`, "Lanes").
