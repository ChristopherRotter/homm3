# Reference captures: the runbook

*Provisional* (E17 M1 T8, M2 T1, T3, T6, T4b-1, H1, H2; ADR-0020 point 9; findings in `docs/epics/E17-design.md` §6).
The original game runs unattended in a Linux sandbox under Wine, on a virtual X display at 16 bits,
so an XWD dump of the display is the original's own 5-6-5 screen and compares exactly with our
renders. A script steers it through its menus by fixed coordinates and recognises each screen by a
few probe pixels, so nobody has to look at a screenshot. Our `xdd.dll` takes over the game's
clock, so each frame is taken at an exact game time.

Two rules: the game runs from a copy under `original-data/wine/` (never the installation, ADR-0009:
it writes saves and settings into its folder), and captures and renders of the original never
enter git (they stay in the sandbox or `clients/out/`).

**Who changes it** (the user, 2026-10-23, at the client lane's split): the harness is a common
path (`lanes.toml`). Any lane changes it in its own pull request (the client and map-client
lanes, the adventure lane's recipes and reads) without the `cross-lane` label; a change that can
alter the original's side runs the harness's own check (`h3adv.py batch
capture/batches/harness-check.toml`, "Common uses") and, for the battle's captures, point 4
below; a change in behaviour goes into the inboxes of the lanes that use it (client, map-client,
adventure).

## The pieces

| File | What it does |
|---|---|
| `setup.sh [copy]` | Installs 32-bit Wine, Xvfb, xdotool, xset, ImageMagick and mingw-w64; makes the run directory `original-data/wine/game` from the copy (default `original-data/install`), its `VIDEO.VID` the user's `original-data/battle-videos.vid` (the result window's clips, E17 M5 T4b2b) and `original-data/shell-videos.vid` (the shell's 13 clips, E27 M1 T2) joined into one archive (either alone when only it is staged; an empty archive without both, and it says which); builds `xdd.dll`, `binkprobe.exe`, `smackprobe.exe`, the stand-in Miles (`mss/MSS32.DLL`, E27 M2 T2) and `mssprobe.exe` with its devices (`original-data/wine/mssprobe/`, E24 M6 T9); writes the game's settings (no intro, no grid, no sound, full screen, a hero's path shown before it walks, auto combat playing the creatures, the spell book's page turns without their videos) into the Wine prefix (`$WINEPREFIX`, default `~/.wine-h3`, in a directory the shell's user owns). |
| `xdd.c`, `xdd.def` | Our `xdd.dll`: forwards the GOG executable's `DirectDrawCreate` to Wine's ddraw, the **virtual clock** (BINKW32.DLL's too) and the **forced rolls** (below); with sound the samples and (E27 M2 T5b2) the clips' sound on the clock (below, "The clips' sound on the game's run"); (E14 T1b1) with `H3TIME` the **random map's date** (below, "The random map's oracle"); (E31 T2k, section 12) with `H3AI` the **computer player's trace**: Tan's turn logged by hooks on 15 of its calls (the ack's nineteenth field): its noise's draw, which `H3AINOISE` forces, the quick battle (E31 T4e2) and the Grail's target, its refreshes and the dig with the C runtime's seed (E31 T5h, experiment X1) among them (below, "The computer's trace (E31 T2k)"); (E24 M7 T1b2b, section 13) with `H3MUSIC` the **music asked for**, each `play_music` call logged (above, "The town screen's sequences"). |
| `smackprobe.c` | Our `smackprobe.exe` (E27 M2 T1): the game's `SMACKW32.DLL` run on a video archive's Smacker clips as a black box: every frame as the DLL leaves it in the buffer (8 bits, 5-5-5 or 5-6-5) and its palette, the sound it hands Miles (T2), every frame's `SmackToBufferRect` rectangles (T5a2; below, "The clips") and the frames' times with the sound on (T5b1: `wait`, below, "The clips' sound clock"). |
| `vsound.h` | A stand-in DirectSound on a given clock (E27 M2 T5b1), included by `smackprobe.c` and (T5b2) `xdd.c`: below, "The clips' sound clock". |
| `mss32.c`, `mss32.def`, `mss32.rc` | Our stand-in for Miles' `MSS32.DLL` (E27 M2 T2), built into the run directory's `mss/` (the game's own stays beside `Heroes3.exe` and the game never loads this one: in a capture `xdd.c`'s section 6 answers a sample's status): the probes load it before a DLL asks for Miles, and it writes the sound the DLL hands Miles to files (below, "The clips' sound"); `MssMinimum`, `MssHold` and `MssLoads` for `binkprobe start` (E27 M2 T5b2). |
| `binkprobe.c` | Our `binkprobe.exe` (E17 M5 T4b2b): the game's `BINKW32.DLL` run on a video archive's clips as a black box, its clock ours: every frame as the DLL copies it (5-6-5, YUY2, …), the result window's playback by the millisecond, the DLL's dequantizers (below, "The clips"), when a clip's sound starts on the stand-in Miles (E27 M2 T5b2: `start`, below, "The clips' sound on the game's run"); at the game's x87 control word 0x27F (E17 M6 T6c1). |
| `mssprobe.c`, `mssprobe-dsound.c`, `mssprobe-winmm.c` | Our `mssprobe.exe` (E24 M6 T9): the game's own `MSS32.DLL` run as a black box: what it answers of a sample's status, whether a music track goes on at its place; and the two devices that play in real time, a `DSOUND.DLL` (`vsound.h` on the real clock) and a `WINMM.DLL` (below, "The sound library alone"). |
| `h3drive.py` | The driver: starts the game, the recipes (fixed coordinates, screens by probes), the clock, dumps; the commands `battle`, `set`, `learn`, `shot`, `sequence`, `sequences`, `frames`. |
| `test_h3drive.py` | Checks of the driver's parts that need no game, Wine or display, its commands recorded (E17 M7 T4: a key or button an action holds let go at the game's stop and start; E24 M4 T6: the game's disk check before the start): `python3 -m unittest test_h3drive` from here. |
| `test_h3map.py` | The same for `h3map.py` and `h3lod.py` (E24 M4 T6): the staging's checks and writes, `frames`' kept live parts, the engine's binaries checked, the kept texts' alphabet against `h3-map-view`'s `tests/texts.rs`; since E24 M5 T5 the hot seat's set-up, checks and timeline lines: `python3 -m unittest test_h3map` from here. |
| `test_h3screens.py` | Checks of `h3screens.py` (E24 L8): the set, an input's point or key, what the last one chooses, the Obelisks in the game's order, ours' arguments: `python3 -m unittest test_h3screens` from here. |
| `test_h3cells.py` | Checks of `h3cells.py` (E24 L8) on made masks and lines: `python3 -m unittest test_h3cells` from here. |
| `test_h3altar.py` | Checks of `h3altar.py`, the Altar of Sacrifice's recordings (E24 M6 T6f): the set's list, a shot's inputs, the facts' lines, a spot's point, a shot's comparison, `drawn.txt` written as read: `python3 -m unittest test_h3altar` from here. |
| `h3altar.py` | The Altar of Sacrifice's window recorded shot by shot (E24 M6 T6f, `map-client-sub1`): `h3map.py altar`'s. Below, "The Altar of Sacrifice". |
| `screens.toml` | The screens the driver recognises: 12 probes `[x, y, 5-6-5 value]` each (numbers only). |
| `h3cap.py` | `diff` (our render against a capture, with masks) and `find` (the original's obstacles in a capture); `compare` and `boxes_at` for the frame check. |
| `h3mem.py` | Reads the running game's state from its memory: the battle's clocks, idle steps, active stack and the mouse's highlight, each stack's group, frame, hex, offsets and draw layer, and each side's hero's group and frame and its flag's frame (M3 T3a), the magic animation drawn and the stacks under it (M3 T3b), the battle's outcome (H1); the adventure map's players, heroes (with their experience, level, army and skills: H1), view and path, the difficulty, a tile's monster, the topmost dialog's text (H1; below); since E08 T47a the topmost dialog's kind and its items' boxes, states and texts, a hero's army slot by slot, worn positions, flags and learned spells, the artifact held, the battle's tactics phase; since E08 T57 a map object's word on its entrance tile, the Universities' skills, a hero's spell points, morale and luck bonuses and status flags, a stack's army slot, a message box's pictures and captions, the game's version; since E08 T68a the battle's ship flag and the obstacles' hexes; since E08 T79a the mines' and Lighthouses' records, a tile's own word, each battle side's owner and controllers, auto combat's flag; since E09 T3b the towns' records (owner, faction, entrance, garrison and visiting heroes, army, the buildings standing and every built: `towns`, `town_record`, `town_at`); since E08 T90 the dwellings' records, the players' teams, the map objects' class and subclass, a tile's blocked and visitable bits, a Refugee Camp's words, the hire dialog (`dwellings`, `teams`, `objects`, `access`, `camp`, `recruit_dialog`), the status bar's text, a player's human flag; since E09 T54 the Artifact Merchants' stock and the town screen's town (`stock`, `screen_town`); since E31 T2k the raw records' decoders (`decode_hero`, `decode_player`, `decode_ai_record`: the H3AI log's records without the game) and the computer's fields of a hero (destination, points beyond, must-go, patrol, done mark, threat, experience weight), `Mem.ai_record`; since E09 T64 a hero's marks of the towns and a town's index and Mystic Pond (`visited_towns`, `number`, `pond`), a disc's explored tiles (`explored_disc`, `disc_tiles`) and the movement table MOVEMENT.TXT filled (`movement_table`); since E24 M7 T1b1 the town screen as its manager holds it (`town_screen`: the pieces and their counters, the hovered building, the town list's top and place, the creature panel's cells) and an army by slot (`army_slots`); since T1b2a the setting Town Outlines (`TOWN_OUTLINES`); since E09 T75 the town list of Town Portal and the Castle Gate (`town_gate`: the towns it lists, its scroll and selection), the Obelisks and the puzzle map (`obelisks`: the count, each map Obelisk's index by its entrance and the marks; `puzzle_mask`, `piece_order`, `puzzle_bonus`, `puzzle_dialog`; the decoders `decode_piece_order`, `mark_colours`); since E09 T75 (batch TWN-8c) a tile's draw list and the objects it holds (`tile_draw_list`, `tile_objects`, the decoder `decode_draw_list`; the Hole's class `HOLE_CLASS`). |
| `h3adv.py` | The adventure map (M2 T6, H1, H2): hot seat at a chosen difficulty, heroes (the list scrolled), tiles of either level clicked twice, questions answered, battles played, level-ups chosen, turns, artifacts put on from the backpack in the hero screen (E08 T37a), the hero screen's, the exchange's, the army, creature and split dialogs' items clicked by their ids and a tactics phase ended (E08 T47a), a choice between two pictures made, steps run over a grid of tiles and a new game started again until its draws hold what the recipe requires (E08 T57), boats boarded and left, a key pressed for a hero, a second click made on a condition (E08 T68a), the sea pickups' words read and visits picked by them, legs sailed over open water, a table's rows filled step by step (E08 T68b), mine records and Shipyards read, the boat dialog and Leave Guards played, auto combat turned on again at each stop (E08 T79a), since E09 T3b the map started anew within a batch (`new_game`), a battle won by a list of targets, the towns' records read and the town screen noted and closed, since E08 T100a Replay Opponent Turn played on the frozen clock and a step played only on a tile, since E10 T16 each colour's starting bonus and handicap pressed, maps selected in the scenario list and shipped maps played, since E09 T75 Town Portal's town list chosen from (a cast's `town`) and the town screen's Castle Gate played (`gate`), the puzzle window read and closed (after a first obelisk visit, or opened by a step's `puzzle = true`) and the dig (`dig = true`: the Adventure Options' Dig; `dig = "key"`: D), a tavern offer clicked by its hero's name, the find's boxes and a building's line of a morale or luck window named by their records; `batch` plays an experiment batch and fills its results template, `compare` sets two filled templates side by side, `learn-button`. |
| `h3trace.py` | The computer player's trace (E31 T2k, the ai lane): `run` plays a trace map in hot seat with `H3AI` on (Tan the computer, Red and Blue ending their turns), makes the setup's draws the engine's (with `--noise` its noise's draws too) and parses the log into `trace.json`; `parse` the log alone; `diff` against `h3 ai trace`'s lines into `diff.md` (per search its draw count; forced, a noise-bound choice in full; since E31 T5h trace T-B's Grail rows and experiment X1). Below, "The computer's trace (E31 T2k)". |
| `h3hillfort.py` | `h3map.py hill-fort`'s: a Hill Fort's window recorded and compared (E24 M6 T6e; below, "The Hill Fort"). |
| `h3quests.py`, `test_h3quests.py` | `h3map.py quest-log`'s: the quest log recorded and compared, and its checks without Wine (E24 L9; below, "The quest log"). |
| `h3overview.py` | `h3map.py overview`'s: the Kingdom Overview recorded and compared (E24 L10; below, "The Kingdom Overview"). |
| `h3start.py` | `h3map.py start`'s: the question of the combination a new game's artifact bonus completes, over the loading screen (E24 M6 T9; below, "The start's combination"). |
| `h3map.py` | The adventure map's stills (E24 M1 T3b2, the map client lane): `still` shows a situation of `../map/situations/` in the original (a single scenario, a writer's map or a shipped one whole, the human's explored tiles written, the view by the minimap, the clock frozen), draws ours and diffs them; `set` runs the map's capture set, keeping each live part; `drawn` (T6a) draws ours from the kept ones without the original; `frames` (E24 M2 T1a1) records the map's sequences, 1 ms at a time (T1a2: with their options and inputs); `town` (E24 M7 T1b1) the town screen's stills, `town-frames` (T1b2a) its sequences, `hall` (T4b1) the hall's and a building's dialog's stills; `creature` (E24 M6 T1b1) the map's creature dialog over the hero screen, `split` (T1b2) its split dialog, `army` (T1c1) the army dialog, `recruit` (T2a) the recruit dialog, `hero` (T3b1) the hero screen as it opens, `meeting` (T4b1) the meeting's exchange screen. Below, "The map's stills", "The map's sequences", "The town screen's stills", "The hall's stills", "The town screen's sequences", "The creature dialog", "The split dialog", "The army dialog", "The recruit dialog", "The hero screen" and "The meeting". |
| `h3screens.py` | `h3map.py screens` (E24 L8): the recordings of the Adventure Options window and the puzzle map (`../map/screens/set.toml`): below, "The adventure options and the puzzle map". |
| `h3cells.py` | The scenery's cells (E24 L8): `crates/h3-map/src/pictures/cells.rs`, the cells each of `Objects.txt`'s scenery pictures draws a body or a shadow in, compared with the archives' `.msk` (`h3cells.py`) or written from them (`--write`). |
| `h3world.py` | `h3map.py world` (E24 M6 T6g): the recordings of the view of the world (`../map/world/set.toml`): below, "The view of the world". |
| `h3play.py` | A game played by hand in play's window (E24 M5 T7b, *provisional*): `run` plays a command file of a player's mouse and keys (`click`, `rclick`, `rdown`, `rup`, `move`, `key`, `type`, `wait`, `await`, `shot`, `quit`; since E24 M6 T8 `expect`: a line of play's report, a file with one checked whole) in `h3-map-view play --by-hand` (since E24 M8 T5c3 with `--connect` a server's seat's window, `h3-map-view connect --window`) under its own Xvfb (since E24 M5's follow-up `--measure`: the frames timed, none read back); `do` plays one more line in the running play (`--append` keeps it), `shot` looks, `stop` ends play and the display. Below, "A game by hand in play". |
| `test_h3play.py` | Checks of `h3play.py` that need no game and no display: the command files' lines and the kept games, play's command line, a hung run's exit (E24 M5 T8): `python3 -m unittest test_h3play` from here. |
| `h3shell.py` | The game shell's screens (E27 M1 T2): recipes from the game's start to each screen outside play on a clock frozen from the first read, each recorded twice and compared, their digests kept; `run`, `play`, `learn`, `list`; `drawn`, the viewer's frames of each recipe against the kept digests, without Wine (E27 M2 T4). Below, "The shell's screens". |
| `hota-setup.sh` | HotA's instance (E34 M1 T1c): `setup.sh` for it, HotA's files over its run directory, the run copy's `DDRAW.dll` import renamed `xdd.dll`. Below, "HotA". |
| `hd-setup.sh` | Plain HD's instance (E29 M1 T2): `setup.sh` for it, HD's files over its run directory, two imports of the run copy of HD's `Heroes3.exe` renamed `xdd.dll`. Below, "HD". |
| `h3rmg.py` | The random map generator's oracle (E14 T1b1, the rmg lane): a case's choices on the scenario screen's Random Map tab, its seed as the fixed date, Begin, the generated map kept and checked; `one`, `corpus`, `read`, `templates`; the phase oracle (T1b2: `--phases`, `phases`, the draws and the step dumps). Below, "The random map's oracle". |
| `test_h3trace.py` | Checks of `h3trace.py`'s log parser and diff on a log written as `xdd.c` section 12 writes it (E31 T2k): `python3 -m unittest test_h3trace` from here. |
| `test_h3rmg.py` | Checks of the phase oracle's readers (the log by phase, the dumps compared, the memory bits told apart) on files written as `xdd.c` section 10 writes them: `python3 -m unittest test_h3rmg` from here. |
| `test_h3adv.py` | Checks of the reads batch TWN-7 added (E09 T64: a hero's marks of the towns, a town's index and Mystic Pond, a disc's explored tiles, the movement table, the messages' numbers and gains, the creature dialog's buttons and offer, the question's pictures, the marks' write, the town screen's bars and the Kingdom Overview's stacks by name, a repeated field of a template; since E09 T75 batch TWN-8a's: the town list read from memory, its rows and records, every town in the game's order, a hero's travel) on records and memory written there, without the game; also batch TWN-8b's (the obelisks' count and marks by index, the factions at the setup, the puzzle's shown mask, a faction's order table, the bonus byte, the puzzle window's read) and batch TWN-8c's (a tile's draw list and its Hole, a dig step's reads, the hero screen's morale and luck, a building's line, the find's boxes, a tavern offer by name, the cursor's artifact): `python3 -m unittest test_h3adv` from here. |
| `rmg/` | The oracle's corpus (`corpus.toml`: each case's choices and seed) and its kept digests (`kept.txt`, numbers and template names only; the maps never). |
| `shell/` | The shell's recipes by group (`<group>.toml`), each group's probes (`<group>.screens.toml`) and kept digests (`kept/<group>.txt`, numbers only); the viewer's record (`drawn.txt`, E27 M2 T4). |
| `h3lod.py` | The original's text tables, read from the run directory's LODs at run time (H1): which record a dialog's text was written from (`ADVEVENT:86`); never their text. |
| `batches/` | The batches' recipes: a spec's procedure as steps (`E08-batch-2.toml`), and the harness's own check (`harness-check.toml`, its spec in `checks/`). |
| `../situations/` | The capture set: `set.toml` and its situations' scenario files; the recorded sequences, `sequences.toml`, their scenarios `seq-*.toml` and `timelines/`. |
| `h3-view situation` | Writes the original's map for a scenario's battle (`cargo run --release -p h3-battle-client -- help`). |
| `../situations/kept/` | What the last capture of each sequence (`sequences/<id>.toml`) and situation (`set/<id>.toml`) kept: its frames' times and the fidgets and heroes the original's memory showed (numbers only), written by `frames` and `set`; and `drawn.txt`, the digests of the viewer's frames at those times and of what their masks depend on (`drawn --record`). |

Before the first run: stage the copy's files (`Heroes3.exe`, the five DLLs `BINKW32.DLL`,
`IFC20.dll`, `MP3DEC.ASI`, `MSS32.DLL`, `SMACKW32.DLL`, `Data/` with the four LODs, `Heroes3.snd`,
`H3ab_ahd.snd`, `H3ab_ahd.vid`, `original-data/battle-videos.vid` and, for the shell's screens,
`original-data/shell-videos.vid` (184 MB) and `original-data/games/`; one large file per staging
call), run `clients/capture/setup.sh`,
and build `cargo build --release -p h3-battle-client` in `clients/`. A run of the whole set takes about 50 minutes (172 situations, 222 frames, E17 M6 T7a).

## Which captures a change needs

Capturing the original is slow (M3 T9a, in a fresh sandbox, which keeps no frames of an earlier
one: the 31 sequences about 3½ hours, 2 to 18 minutes each, in batches (Traps); the 72
situations about 15 minutes, M4 T1b), so a task captures only what its change can
alter (the user, 2026-10-20):

1. **Always, without the original:** from `clients/`, after `cargo build --release -p h3-battle-client`,
   `python3 capture/h3drive.py drawn` (about 3 minutes; no Wine, only the user's original files
   for the assets). The viewer draws every sequence and situation at the times `kept/` holds and
   compares each frame's digest with `kept/drawn.txt`; its timeline check (`h3-view sequences`)
   runs with it. The digest is of the frame's pixels outside the fixed masks its comparison
   applies (a situation's `mask`; a sequence's none since M3 T6c-2, its parked cursor from T6b,
   its panel before; E17 M3 T6a) and, for a sequence, of what its other masks depend on (E17 M6
   T6a, R4-2: the poses and count boxes the viewer drew, `ours.txt`, and its log item's text,
   `ours-log.json`; `h3drive.py mask_inputs`): a frame whose digest is the same shows the
   comparison what the last capture compared, so its recorded count still holds.
2. **Capture what changed:** `frames --only <id>` or `set --only <id>` for each one `drawn` lists
   as `CHANGED` or `new`, and for each sequence or situation whose entry the task adds or
   changes (scenario, actions, `ms`, `boxes`, masks: the kept times or the comparison change
   with it). Record their counts as before.
3. **Then** `drawn --record`, and commit `kept/` and `drawn.txt` with the task (the captures
   refresh `kept/` themselves, but only from a capture as recorded or new, M3 T9b: one that
   differs leaves `kept/` as it was; once its new counts are recorded, `frames --only <id>
   --reuse` or `set --only <id>` keeps it). `drawn --record` fails when an item could not be
   drawn, its digests left as they were.
4. **Everything** (`frames` and `set` without `--only`; E17 M6 T7a: the 91 sequences about 6
   hours on two instances, 4.6 s a kept frame, one runner per instance popping a shared queue,
   longest first): at a milestone's closure, and after a
   change to the harness (`capture/*.py`, `xdd.c`, `setup.sh`, `screens.toml`) that can change
   the original's side: how it is driven, captured or read. A change to `drawn` alone (how the
   viewer's frames are digested) cannot: there the digests are recorded again from the last
   captured state, `drawn --record` with the viewer that state was compared with (E17 M3 T6a: a
   worktree of `master`), before the task's own change.

**The map's stills** (E24 M1 T6a, the map client lane) follow the same rules with their own
tools, from `clients/` after `cargo build --release -p h3-map-client`: 1. `python3
capture/h3map.py drawn` (no Wine; about a minute) draws each situation of
`map/situations/set.toml` with the live part its last capture kept (`map/situations/kept/<id>.toml`,
the still's `live.toml`: numbers and the DEFs' names) and compares the digest of its pixels
outside the masks with `map/situations/kept/drawn.txt`; 2. `h3map.py set --only <id>` for each
`CHANGED`, `new` or `STALE` one (a kept live part records the digest of the situation it showed,
since T6b: a situation whose staging changed is stale) and each situation whose entry the task
adds or changes (its count recorded with why); 3. `h3map.py drawn --record`, `kept/` and `drawn.txt` committed with
the task (`set` keeps a capture's live part only when it is as recorded or new); 4. the whole
set at a milestone's closure and after a harness change that can alter the original's side.

Since E24 M2 T2 `drawn` covers the map's recorded sequences too: each one's frames drawn from
its kept live part at 0 (`map/timelines/<id>-live.toml`, which `frames` keeps from a run as
recorded or new, with the digest of the situation it showed: `STALE` when that changed) at the
times its screen changes (`h3-map-view sequences <id> --frames`, which also checks the timeline:
a timeline not as recorded fails the sequence), their digests outside the panels against
`map/timelines/drawn.txt` (`<id> t<ms> <digest>`); `frames --only <id>` for a sequence it lists
as `CHANGED`, `new` or `STALE` (and its counts recorded), then `drawn --record`. A walk is M2
T3's.

**The engine's starts** (E24 M4 T3a, design §5.9): a situation with `explored = "start"` (a
writer's map too) captured as above, then the engine's start of the same map compared with it,
no Wine needed: from `clients/`, `target/release/h3-map-view situation map/situations/<id>.toml
--out <dir>/<id>.raw.h3m`, `gzip -nc` it to `<dir>/<id>.h3m` (the engine reads only gzip), then in
`<dir>` `h3 adventure run --map <id>.h3m --packs-dir <repo>/packs --script <an empty file>
--record <id>.replay.toml` and `h3-server record <id>.replay.toml --packs-dir <repo>/packs --root .
--out .` (the engine's `target/debug/h3`, `h3-server`); last `h3-map-view render <dir>/<id>.h3m
--view <the situation's> --record <dir>/<id>.replay.player-0.jsonl --live
map/situations/kept/<id>.toml --check`: no difference in the viewer, the explored tiles, the
objects the view shows (their pictures and owners) and the heroes and boats on explored tiles
(`engine-start-owners`, `engine-start-town`). Without `--check` it draws the start (the record's
map view over the capture's live part). Since E24 M4 T3b1 (design §5.10) the panels too (the
kingdom, the status window, the kingdom's window, `[chosen]`), and `python3 capture/h3map.py
engine [--only <id>]` runs all of it for the situations of `set.toml` with an `engine` entry
(after `cargo build -p h3-cli -p h3-server` in the root workspace; `H3_ENGINE` names another
directory of the two; since E24 M4 T6 a missing one is said up front and binaries older than the
engine's sources are warned of, `h3map.check_engine`): the check against the kept live part and the whole screen against ours at
the kept live part, each as the entry expects (`differs`: the check's differences, `pixels`: the
differing count; `{}` exact). A comparison of the panels gives its heroes' armies in the map
(`map_army`: the new game draws none), `bonus = "gold"` (no artifact from the starting bonus) and
the engine's `resources` written, shown by a `select` and a `reselect` of the start's hero. Since
E24 M4 T3b2 (design §5.11) the check compares the mouse-over too (every explored tile's hint and
cursor), a situation's `pointer` (a point inside a drawn tile of the view, off the scroll zones)
parks the mouse over the map last (its tile's cost read first, `look_over_view`; a still's only:
a sequence parks it at 0, so its situation has none, E24 M4 T6), and a shipped map's situation
may give `bonus = "gold"` with `players` (the map's rows of the advanced options; since E24 M4 T6
set before Begin as a writer's map's, `to_shipped`: until then dropped, R6-1), `resources`,
`select`, `reselect` (after a `select` only) and `pointer` (`start-jared`, `start-good-witch`:
the two shipped starts with no draw in sight).

**The town screen's stills** (E24 M7 T2a, T2b) are in `drawn` too: ours' whole screen from each
kept live part against the original's digest kept with it (`exact`) and against
`map/town/kept/drawn.txt`; a still that is not `exact` is ours to fix, its capture (`town --only
<id>`, below) needed only when the staging or the harness changed (or to see the differing
pixels).

**The shell's screens** (E27 M2 T4) follow them too: `python3 capture/h3shell.py drawn` (no Wine;
seconds) plays every recipe in the viewer and compares each shot with the original's kept digest
(`exact`) and with `shell/drawn.txt`; a task that builds or changes a screen records it (`drawn
--record`), adds the recipes its screen still lacks (`run --only <id> --record`), and runs the
groups whose recipes reach the screen again only when the harness's side changes (the
runbook's "The shell's screens").

`drawn` reporting every one the same (a change that reaches no reference frame) needs no Wine
setup at all. Its digests are of the PNG files' pixels (`h3_render::png`'s unfiltered rows): a
change of the viewer's PNG encoder's format shows every frame as changed; then `drawn --record`
once, after `frames` and `set` passed.

## Common uses

**Run the capture set** (the regression check): from `clients/`,

```
python3 capture/h3drive.py set [--only <id>] [--out <dir>]
```

For each situation: its map (`h3-view situation`), its frames in the original with the stacks
its memory holds at each (`h3mem`), our frame at each time (M3 T1b-2: `h3-view render --frames`,
which, as `sequences --frames`, draws the original's drawing bugs the client otherwise fixes, so
that the comparison stays exact: M3 T4a, design §3.6;
the outline's pulse on the original's clock, a fidget in the original's poses, as the frame check
does), and the masked diff of each frame against the count `set.toml` records. One line per
frame (`grass t=0: 0 differing (recorded 0) ok`); exit 1 if any count changed. The mouse rests
where the situation's `mouse` says (M3 T6c-1; the harness moves it there at the opening, the clock
frozen; default the parked point): `frames.toml` names it, and the viewer draws its cursor, the
status line's hint and the stack it marks (design §9.9). Take such frames from 100 ms: at the
opening itself the original shows the new cursor where the mouse was.
`<dir>/frames.sha1` holds the pixels' digests: two runs (say, one after a fresh `setup.sh`) agree
when these files do. Each situation's folder keeps the frames (`t00000.xwd`, …), their
`frames.toml`, ours (`ours/t00000.png`, …, and what it drew, `ours.txt`), its record
(`ours.jsonl`) and a `diff-t*.png` (differing pixels red, masked ones blue).

**One battle at chosen times:**

```
./target/release/h3-view situation situations/grass.toml --out out/grass.h3m [--tile 20,20]
python3 capture/h3drive.py battle out/grass.h3m out/grass --frames 0,100,200 [--keep]
python3 capture/h3cap.py diff out/grass/t00000.xwd ours.png --record ours.jsonl \
    --mask panel,count_boxes --out diff.png
```

The times are milliseconds after the battle's opening on the game's own clock. `--keep` leaves the
game running (frozen) for more commands; `wineserver -k` ends it.

**Add a situation:** write its scenario beside `set.toml` without obstacles, add its entry, run
`set --only <id>` (it prints `new`), then `python3 capture/h3cap.py find
<out>/<id>/t00000.xwd situations/<id>.toml` prints the original's obstacles as scenario lines (a
score of 1.0 is an exact match; an obstacle partly covered by another scores above 0.9). Paste
them, run again, and record each frame's count with why. Situations need the human's stack to
open (speed above every enemy's; the original's AI acts at once) and armies of one faction or
without Leadership's morale. Each side's hero is the scenario's (`attacker_hero`,
`defender_hero`, with their primary skills; M3 T3a) with the scenario's war machines as
artifacts (`attacker_war_machines`, `defender_war_machines`; M3 T3b), without other artifacts;
its skills only the school skills of its masteries (below) and those behind its `effects` (M3
T7b-2b-2a: a morale or luck change of 1 to 3 to its own stacks becomes Leadership or Luck at that
level, the pack's skill level whose effects are that change alone; any other effect is refused);
an entry's `hot_seat = true` (M3 T3b) starts it in hot seat, so that a faster stack of
Blue's opens idle instead of acting (`smoke`);
the packs in their order (base, ab, sod) give the original's hero types. A scenario's
`battlefield` (M3 T2) is set up on the defender's (Blue's) tile: water east of it for the shore
(`base:shore`, on sand), a special ground under both heroes for the nine ground fields; `find`
then tries the field's own obstacle types. A ship's deck (`base:deck`) and the two boats
(`base:boats`), fought on water (E17 M6 T6b1, CLT-Q5), need `hot_seat = true`: the map puts an
empty boat north of each hero who fights from one (Blue's on its tile; Red's, for the boats, west
of it), and `board` (`set` runs it before the step into the battle) has Red's hero board on day 1,
Blue's in its turn (`h3adv.walk` onto the boat), then on Red's day 2 clicks Blue's boat twice
(`into_battle`'s `click`: the arrow key starts no battle from the shore); `find` tries the water's
types on the deck (type 55).

**A siege over time** (E17 M4 T2b, design §10.2): a sequence's `key = "Up"` steps into the town
(`sequence --key Up`); in a siege the timeline adds, after the heroes, each change of a turret
record's pose, `<ms> turret <k> g<group> f<frame> d<facing>` (k 0 the keep, 1 the lower tower, 2
the upper; `h3mem.Mem.siege`), and of the walls' picture states, `<ms> walls <18 states> gate
<state>`. The turret stacks themselves are the defender's last records (`1.3 g2 f0 h254`…), whose
poses never change. A commanded turret is shot with `hex:`, the Catapult or a Cyclops aimed with
`hex:` at a wall's aim hex (29, 62, 96, 130, 182, 183) or `click:` into the keep's or the upper
tower's rectangle; the wall shots' rolls are forced (above). The Catapult on its own acts in the
command before it when the defender commands its turrets (Artillery): the record opens on the
keep's turn. E17 M4 T2c-2: a hero's Earthquake is `cast:<k>` without a hex, its hits forced in
order (`roll:quake_target:<a>,<b>,...`); `move:600,40` and `move:770,250` rest the mouse over
the upper tower's and the keep's rectangles (`aim`: the cursor's kinds 16 and 22).

**A siege** (E17 M4 T1b, design §10.1): a scenario's `[scenario.siege]` (faction, fort level,
moat) makes `h3-view situation` write Blue's town of that faction (Objects.txt's first picture
of class 98; the fort level's buildings, each with those below; an empty garrison) with Blue's
hero on its entrance and Red's south of it; the entry's `key = "Up"` steps Red north into it.
The turrets act first every round, then the Catapult: on their own they would act before the
engine's record opens (`BattleState::new` drops the start's events), so a siege's entry is
`hot_seat = true` and its heroes command their machines (`catapult = 1`, `[...ballista]`: the
situation writes Ballistics and Artillery); the keep's turn opens it (the Catapult's without
turrets). In hot seat the original shows the side to act's view: `seat = "defender"` renders
the defender's record instead of a spectator's (`h3-view render --seat`; a Tower's mines on the
keep's turn). `walls = { parts = [18 picture states], gate = n }` writes a siege's wall states
into the original once its setup has set them and before the battle screen shows
(`h3drive.into_battle`, `h3mem.write_walls`: the parts' states +0x13FA8 and the gate's
+0x53A4, the hit points left, or a destroyed turret's turn would pass), and the viewer draws the
same (`h3-view render --walls`, *provisional*); the states are checked before the game starts
(E17 M4 T3a: each part's 0 to 4, the gate's 0 to 3; one past them reads another part's picture).

**A dialog's still** (E17 M5 T3a, design §7.17): an entry's `actions` (the sequences' `key:`,
`click:` and `move:`) run after the mouse's move, at the frozen clock, and go into the kept
`frames.toml`; `h3-view render --frames` plays them into the dialog (the spell book: `key:c` opens
it, a `click:` presses there and parks the mouse, a `move:` rests it). Since E17 M7 T1c
(CLT-Q71) `key-down:<name>` holds a key (the display's key repeat off first) across the actions
after it and `key-up:<name>` lets it go: in a still a panel button's hotkey held over the battle,
drawn pressed, and let go while a dialog takes the release (`stats-held`). Since E17 M7 T2
(CLT-Q72, design §13.1) `down:x,y` moves the mouse there and holds the left button down across the
actions after it (let go after the frames, after the right button): over a DEF button its own loop
runs, so in a still only `move:` and `right:` (the entry's last action) may follow (`hold-right`,
`stats-hold-right`, `options-hold-right`). The book needs the hero's
spells, so its stills render the attacker's record (`seat = "attacker"`). After a `move:` the
original's cursor stays where it was until the clock steps (its status line follows at once):
take such frames from 100 ms. Since E17 M6 T2a2b1 (design §12.3) `right:x,y` moves the mouse
there and holds the right button down through the frames (released after the last; the stats
dialog's descriptions, and since E17 M6 T2b1 over the battle a stack's held dialog, §12.5, since
T2b2 a turret's info where no stack is, §12.6, since T3a over the panel a control's help, §12.7,
since T3b1 over a hero its info window, §12.8):
it is an entry's last action; a `click:` over a turret opens its info's box (T2b2). Since E17 M6
T4b2b1 (design §12.15) `right-click:x,y` moves the mouse there and presses and releases the right
button (over a hero: its window kept at Creature Info's levels 1 and 2), the mouse left there;
an entry's `army_info = 1` or `2` is the level it runs at: `set` writes it into the prefix's
registry (`Combat Army Info Level`, `h3drive.ARMY_INFO`) before the game starts, puts the
prefix's value back after the run (`Game.stop`; `setup.sh` leaves it unset, 0) and copies it into
`frames.toml` (the viewer's level, 0 without it); an entry with a `key:F5` and no `army_info`
runs at 0 and is put back too (the game saves the level F5 cycles to at once). Since E17 M6 T4c
(design §12.16) an entry's `grid`, `cursor_shadow` and `movement_shadow` (each 0 or 1) are the
grid's and the shadows' options it runs at, written the same way (`Show Combat Grid`, `Show
Combat Mouse Hex`, `Combat Shade Level`; `h3drive.SHADES`), a situation's copied into
`frames.toml`, a sequence's read by the viewer from `sequences.toml`; an entry pressing `key:F6`,
`key:F7` or `key:F8` without its option's value runs at 0 and is put back too. Since E17 M6 T5b1
(design §12.18) a sequence's `auto_creatures` and `auto_spells` (each 0 or 1) are the Auto Combat
options it runs at (`Combat Auto Creatures`, `Combat Auto Spells`; `h3drive.AUTO`), written and
put back the same way (`registry_values`), the viewer reading them from `sequences.toml`
(`setup.sh`'s Creatures 1 and Spells unset without them); sequences prepared for a recording wait
in a `situations/to-record.toml` (`sequences situations/to-record.toml --only <id>`), each moved
into `sequences.toml` with its commands once recorded, the file removed once empty (T5b1's
`auto-cast` and `auto-cast-human` were recorded so, and T5b2b's `auto-cast-stop`,
`auto-retreat-later` and `auto-retreat-human`, their prepared `step:` actions as `at:`: a step's
states keep the time before it). Since E17 M6 T5b2a (design §12.19) Auto Combat's
question: when the computer's retreat test says yes for the human's stack that plays itself,
the original asks whether to retreat (GENRLTXT 414), its OK offering, with both heroes there and
the gold enough, to save the army for its price (record 130, the gold's picture); in a
sequence a `key:Return`, `key:Escape` or `click:` on a button between the action's millisecond
and the answer that gave the command answers the box open (the question's, then the offer's),
no stop, and the command after it is marked `question = true` with its `at` the last answer
(`{ seat = "Attacker", command = { Retreat = {} }, at = 2000, question = true }`; recorded: the
battle held behind the boxes, its outline and the outline's pulse as they were, no idle step, the
command the computer's from then, the loop's one tick at the answer putting the frames' deadline
at most at now; a first command's box opens at `pre`, the switch's). What the
test reads comes from the scenario: `attacker_funds` (20 000, the harness's Normal; the original's
gold is that plus the Gold starting bonus, 500 to 1 000, which no threshold here reaches),
`difficulty = 1` (the harness's), `[scenario.attacker_retreat]` (`experience`, `tavern`) and
the enemy's hero (`defender_hero`; the map needs one, so the Retreat without it is not
recorded); `h3-view situation` writes, for `tavern`, a town of the side's player with a Tavern
(Red's Castle, Blue's Stronghold; an `artifacts` worth or `wanted` it refuses: *not built*) and
no experience: the original levels a hero up for its map's experience as the game starts (5000:
Orrin at level 5, his primary skills 2, 3, 2, 2, Offense and First Aid learned), so `sequence`
writes the facts' `experience` into the hero's record on the adventure map before the battle
(`scenario_experience`, `h3mem.write_experience`), its level and skills the scenario's. The
retreat test's predictions over the scenario's thousands of creatures can outlast an action's
settle: an entry's `wait_idle = true` waits after each action at the frozen clock until the game
has read it 500 times (without it the question's box was drawn after the state of its
millisecond was read in one of four runs). Recorded (`sequences.toml`'s `auto-retreat-cancel`,
`auto-retreat-surrender`, `auto-retreat-flee` over `seq-auto-retreat.toml`): the offer's OK at
(359, 414) (its box 320 × 320 at (240, 140), the buttons 64 × 30 at (327, 399) and (409, 399)). A
situation's
actions draw the cursor shadow at every move the battle takes, `key:F6` to `key:F8`'s and the
options dialog's compositions (the stills take no spell's aim: an aim's shade is a sequence's,
`aim:<k>:<n>` then `move:`). The setup
turns "Animate SpellBook" off (the page turn's videos, Smacker clips of `battle-videos.vid` the
client does not play); nothing recorded before it turned a page. Since E17 M5 T4a (design
§7.19) `key:r` and `key:s` open Retreat's and Surrender's questions, and an open message box takes the `key:` (`key:Return`, `key:Escape`: down
and up, its button's click) and the `click:` (press and release on its button); the park move
after a `click:` that opened a box goes to the box, so the book behind keeps its hint
(`msg-mana`). A battle's gold is the Normal difficulty's (Red 20 000): `dialogs.toml` prices its
surrender above it. Since E17 M5 T4c2a (design §7.23) a scenario's hero has its `tactics` level as
the Tactics skill on the map; a battle that opens in a human's tactics phase shows the phase's
message at the opening (`tactics-open`), the situation's `mouse` moving over it: `key:Return`
closes it and the first turn starts, the mouse keeping the turn's pointer until a `move:` after
it gives the battle's cursor (CLT-Q32: `tactics-rest`, `tactics-move`). A sequence through the
phase (E17 M5 T4c2b, `tactics-play`): its first `key:Return` is the message's OK (no command, the
viewer's `pointer::inputs` skips it), `hex:` places the active stack, `key:space` is Next Creature
and a later `key:Return` Start Combat. A turn acted on in the millisecond it starts shows no
shade: wait on it with an `at:` first. Next Creature on the phase's last stack gives the same
stack again and shows nothing.

**Another battlefield:** the original's obstacles depend on the battle's tile, the background on
what stands around it (§4.4): `--tile x,y` (the set's `tile`) moves the battle. At (20, 20) on dirt
the original places an absolute obstacle.

**Frame by frame** (timings, T3), as a library from `clients/capture/`:

```python
import h3drive
game = h3drive.Game("out/steps")
game.start("out/grass.h3m")
h3drive.to_scenario(game)              # main menu -> adventure map
t0 = h3drive.into_battle(game)         # freezes the clock, steps 10 ms until the battle shows
for ms in range(1, 101):
    game.clock("step 1")               # one millisecond on; waits until the game is idle
    game.dump(f"out/steps/{ms:04d}.xwd")
game.stop()
```

**A sequence frame by frame** (no screenshots): from `clients/`,

```
python3 capture/h3drive.py sequence out/walk.h3m out/walk --action hex:40 --ms 2700 [--pre <ms>] [--screen]
python3 capture/h3drive.py sequences [--only walk]
```

`sequence` opens the battle, steps the clock `--pre` ms, performs the actions at the frozen clock
(`hex:<n>` clicks a hex at `hex_point`, `key:d` defends, `click:x,y`, `move:x,y`, `step:<ms>`,
`cast:<k>[:<hex>]` casts a spell from the hero's book, below; `aim:<k>:<n>` aims one, E17 M5
T3b; `look:x,y` presses a stack to look at, its stats dialog, and `cast-button:x,y:<n>` clicks the
dialog's cast button, the spell numbered n aimed, each a click that parks the mouse, E17 M6
T2a2b1; the viewer takes `look:` only right before `cast-button:`, whose aim's first `hex:` or
`click:` it takes as a target the aim accepts, closing the dialog: the dialog's other input is a
still's) and
then steps 1 ms at a time, reading the game's state after each step: `<out>/states.jsonl` (every
state, with `--screen` a digest of the battlefield's pixels) and `<out>/timeline.txt` (one line per
change of a stack's group, frame or hex, by the original's records: each side's army, then its
war machines; after them a change of the magic animation drawn, `<ms> magic <number> f<frame>
<side>.<record>…` or `<ms> magic -`, M3 T3b; then `<ms> end` once the battle is decided, M3 T8:
the manager's +0x132F8, when the result's window opens and its tune starts, `end`). `sequences`
replays the recorded ones and fails when a timeline changes; add one like a situation (its
entry, `new`, then copy its timeline into `timelines/`).

**Casts** (M3 T7a-2a, design §7.16): a scenario's hero gets a spell book with `spell_book`
(the engine's keys) and `mana` 10 per `knowledge` (the original's hero starts so; `h3-view
situation` refuses other mana, writes the book into slot 17 and numbers its spells by
`sptraits.txt`'s names). `cast:<k>[:<hex>]` opens the book by its key C, clicks its place `k`
(0 to 11: row by row, the left page first; the first opening shows the combat spells of all
schools, sorted by level, then school, then name) and then the target hex if the spell takes one.
A Faerie Dragon casts its drawn spell by a click on its target (`hex:<n>`: the cursor's cast).
`key:a` (E17 M5 T4c1, design §7.22) switches Auto Combat on at a human's turn: the computer acts
in the same millisecond; while it plays, a `key:` or a click (`hex:`, `click:`) stops it as the next
turn starts and does nothing else (`auto`, `auto-stop`). Press during an action after an `at:<ms>`,
never a `step:<ms>`: a step jumps the clock and the action's frames with it (the sequence then ends
`ms` after the `at:`).
`aim:<k>:<n>` (E17 M5 T3b, design §7.18) opens the book and clicks its place `k`, whose spell
(numbered `n` in the original: the viewer's, the harness ignores it) takes a target: the aim is
left under way with the mouse at the place, for `move:`, `at:` (its frames: the spell cursor's
step every 100 ms, on a grid `align_mouse_poll` sets from the opening as the poll's), `key:Escape`
(given up) or `hex:<n>` (cast).
`--heroes` (an entry's `heroes = true`) adds each change of a hero's group or frame to the
timeline (`<ms> hero <side> g<group> f<frame>`): a hero's cast. `--screens` (an entry's
`screens = true`, M3 T7a-2b) ends each time whose screen differs from the step before with
`<ms> screen <x0>,<y0>,<x1>,<y1>`, the box of the pixels that changed (x1, y1 exclusive; numbers
only): the magic animations memory does not show (the at-hex and Armageddon players, the
projectiles, the rays, the Liches' cloud). The screen shows a frame a deadline after memory
holds it (design §7.1: a 100 ms animation's frame drawn at 3 400 shows at 3 500). Such a run
dumps every step, about 25 ms a step (a 9 s sequence takes 6 minutes). A key pressed at the
frozen clock right after a hero's cast acts once the cast has played (its stack defends as the
hero stands). A
scenario's `masteries` become the hero's school skills on the original's map (`situation`: Fire,
Air, Water, Earth Magic at the level the masteries ask; a mass spell at Expert). A Fire Wall or
Force Field beside an obstacle is refused (the book closes, no cast): aim at open ground. The
casts' sequences, recorded at T7a-2a and T7a-2b (`dragon`, `bolt`, `mass`, `raise`, `obstacles`,
`creatures`; design §7.16, "Recorded"), waited in `situations/casts.toml` until the viewer's
timeline played them; all are in `sequences.toml` since T7c-3, which removed that file (`cast`,
`resist` and `arrow` moved at T7b-1, `haste` and `dispel` were recorded at T7b-2a; `sacrifice` at
T9d: a spell with a second target takes it by a `hex:` right after its `cast:`). A recorded
timeline's `screen` lines are left out of the timing check (they are the frame check's).
Chain Lightning's rays turn by the original's draws: `xdd.dll` logs them (the `ray_aim` site,
"Logged draws" in `xdd.c`) and `frames` keeps them in the frame file's `rays`, so the viewer
draws the same rays in the frame check (T7c-3). A frame that replaced another within its
millisecond keeps the heroes that one showed (`before`): as a cast starts, memory holds its first
frame a deadline before the screen shows it (T7c-3, `raise`: a rolled defeat's frame still shown). A stack whose hero just
cast acts by `key:` only: a `turn:` naming the stack already active passes at once, so pick the
speeds so the turns alternate (`haste`'s Vampire Lords, speed 9).

**A battle in progress** (M3 T1a): `--hot-seat` (an entry's `hot_seat = true`) starts the map in
hot seat with Blue a human too (`h3-view situation --hot-seat`), so the actions play both sides and
nothing acts on its own. Among the actions, `turn:<side>.<record>` steps 1 ms at a time, each step
read, until that stack's turn starts (the game names it the active stack), and the actions after
it act then; its time goes to `<out>/turns.txt` (`at:<ms>` steps so up to a time; since M3 T7a-2a
a `turn:` that waits more than 30 s of game time fails, naming the active stack; since M3 T7a-2b
it first writes the states and the timeline so far). Act as the turn
starts: a player who waits lets fidgets start, which the viewer's timeline does not have. In the
entry's `[[sequence.command]]`s, `at` gives each player's command its time from `turns.txt` (`ms`
counts from the last one). `behind` (`seq-behind.toml`): two rounds, 8 commands, about 16.5 s
(to the Marksmen's second shot's end since M3 T5b-2a); `shots` (`seq-shots.toml`, M3 T1b-1): two
rounds, 6 commands, three rays, about 10 s; `fly` (`seq-fly.toml`, M3 T1b-2): two flights
across rows and a breath, about 9 s; `machines` (`seq-machines.toml`, M3 T3b): the war machines
act on their own after the Archers' shot (two Ballistas' shots and the tent's heal), about 8.5 s; `strike` (`seq-strike.toml`, M3 T4b-2b-2):
the Archangel's fixed damage kills the Pikemen, about 4.3 s, its log line compared (below). A war machine without Artillery or First Aid
needs no action (the engine plays its turn inside the command before it). A two-hex striker
stands where the cursor's slot inside the target's hex says (design §7.13): `click:x,y` with an
offset from the hex's point picks it. `hover` (M3 T1b-2) moves the mouse over a stack
(`move:x,y`) and away; it has no engine command: since M3 T6c-2 the viewer plays the opening's
battle with the harness's mouse over it (design §9.10), and the timeline check leaves out the
original's own fidgets (those of the stacks the mouse did not enter). Every sequence's actions
are the viewer's mouse too (`h3-view sequences` reads `actions`: the mouse parked first, `hex:`
and `click:` move, click and park it again, `move:` moves it, `key:` acts).

**The frame check** (M2 T4b-1, design §7.9): from `clients/`,

```
python3 capture/h3drive.py frames [--only <id>] [--out <dir>] [--reuse]
```

For each recorded sequence: its battle in the original, stepped 1 ms at a time, keeping every
distinct screen (its battlefield and, since M3 T6b, its panel, since T6c-2 its cursor: the
mouse poll's next time 0x69CA18 set to the opening's, so the cursor moves on the same 33 ms grid
in every run, design §9.10;
`<dir>/<id>/frames/t<ms>.npz` and their states in `frames.jsonl`, the log's item and entries
among them: `h3mem`'s `battle_log`); the viewer's frame at each of those times (`h3-view
sequences <id> --frames <dir>`: `ours/`, what it drew in `ours.txt` and its log item's text in
`ours-log.json`, with the heroes the original showed: their defeat and victory come from its
generator; the flags are the viewer's own; its cursor where the original's memory says the
cursor is drawn, `frames.toml`'s `cursor`, M3 T6c-2); the masked diff of each pair (the count
boxes where the drawn poses show them; the heroes are compared since M3 T3a, the panel since
T6b, the cursor since T6c-2), written to `frames.txt` and, for a frame that differs, `diff/t<ms>.png`; each line
compared with the sequence's recorded `timelines/<id>-frames.txt` (`ok`, `new`, `CHANGED`; exit 1
on a change). The log's item (M3 T6b, design §9.8) is compared where the original's shows the
text the viewer drew; where it shows another (a line whose numbers the engine rolled otherwise;
the status line's hints are the viewer's since M3 T6c-2) and its pixels differ, the item is
masked and listed at the end of the frame's line, ` log`. An entry with `boxes = true` (M3 T5a) compares the count boxes; any other
masks them where the drawn poses show them and where the viewer drew them (`ours.txt` lists the
boxes it drew, ` box<x>,<y>n<count>@<side>.<record>`). With `boxes`, a box whose count is not the
one the original's memory shows (`h3mem`'s `shown`, +0x50, while it is not −1, else its `count`;
M3 T5b, design §4.3: the engine rolls its own damage) is masked and listed at the end of its
frame's line, ` n<side>.<record>`. Each line is `<ms> <differing> <artifacts>` (M3 T1c): the differing
pixels outside the masks and how many of them are the original's **redraw artifacts**
(`h3cap.redraws`, design §7.11): its pixel is ours at that moment with one more shadow; or,
where ours is a value a shadow leaves (`SHADOW_VALUES`, E17 M6 T7a, R4-9), ours with two to
five more, or one we drew there at an earlier moment of the sequence with at least one more
(E17 M6 T7b, R12-1: the shadow values' test does not hold the one-shadow case). The
diff PNG marks those yellow, any other difference red; a change in either count fails. The
original's frames live only in the sandbox that captured them (`clients/out/`, never in git):
a new sandbox captures them again (all nine with frames, about 60 minutes: `shots`, `fly` and `machines` about 9 each) before `--reuse` works (a run that stopped, stalled or left a forced draw untaken keeps none since
M3 T9b). `--reuse` keeps the original's frames from an earlier run and only redraws
and compares (after a change to the viewer). About 14 minutes for the first four sequences and 20
more for `behind` (default `<dir>`: `clients/out/frames`). Only a fidget comes from the
original's memory; everything else is the viewer's own timeline.

**An experiment batch on the adventure map** (M2 T6, H1; `docs/experiments/README.md`): from
`clients/`,

```
python3 capture/h3adv.py batch capture/batches/E08-batch-2.toml [--map <h3m>] [--out <dir>]
python3 capture/h3adv.py compare out/batches/E08-batch-2/E08-batch-2.md ../experiments/results/E08-batch-2.md
python3 capture/h3adv.py batch capture/batches/harness-check.toml     # the harness's own check
```

`batch` compiles the recipe's spec with `h3-experiment` (the engine's workspace; `--map` plays a
map compiled before, after checking its stamp, and since E09 T3b fills the template beside it,
`<batch>-template.md`, when that holds the same stamp, without a build), starts it in hot seat
with the recipe's `players` as the humans (at least two: the hot-seat dialog takes no fewer) at the recipe's
`difficulty` (`easy` to `impossible`, default `normal`, checked in memory), plays the steps and
writes `<out>/<batch>.md`, the batch's results template filled in (a note at its top says how it
was played), and `<out>/steps.jsonl`, each step's observation. E08 batch 2 (41 steps) takes about
three minutes, the check about four (E08 T32b1).

A recipe is the spec's procedure as `[[step]]`s. A hero's step selects the hero (`hero`, its name
on the map; from the hero list, scrolled when the player has more than five) and, with `walk =
[x, y]` (or `[x, y, level]`, 1 the underground: the view switches by the panel's level button),
clicks the tile once, reads the path's marks from memory (on both levels), clicks it again and
waits until the hero, its points and the players' resources rest, on the way:

- **answering questions** (a monster's offer to join, to join for gold, to flee; a guarded pile's
  question): a dialog with both an OK and a Cancel button; its text, read from the game's memory,
  is named by the record it was written from (`h3lod`: `ADVEVENT:86` join, `88` or `89+90` join
  for gold, `91` flee; anything else `other`), and `answer` says `yes` or `no`, for every question
  or per kind (`answer = { join = "no", flee = "yes", other = "no" }`). A question the step does
  not answer stops the batch.
- **playing battles**: the battle screen; its stacks are read at the start and the end, and
  `battle` says how: `auto` (auto combat: the computer plays every human side to the end),
  `retreat` or `surrender` (the attacker; `defender retreat`, `defender surrender`: every other
  stack defends until one of that side's acts, which then retreats or surrenders, the
  confirmation's OK clicked). The result window's OK (`[button.battle_ok]`) ends it. A battle the
  step does not plan stops the batch.
- **choosing a level-up's skill**: the dialog whose OK stays disabled (`[button.ok_disabled]`)
  until one of its two offered skills is clicked: `level_up = "left"` (the default) or `"right"`,
  or a list of them, one per such dialog in order (the last one repeated; E08 T32b1); since E08
  T37b also a skill's name (`"Logistics"`), taken on whichever side it stands (the left if
  neither offers it: the dialog's record shows the offers; batch E5e's forced level-ups). Every
  level-up dialog, with two offers, one or none, is recorded from the game's memory (E08 T32b1):
  the hero (its name in the dialog's text), its new level, the primary skill raised and the
  offers, read from the dialog's picture items (`level_up_dialog` 0x4F8880: item 2009 the primary
  skill's frame, 2010 the left offer or the only one, 2011 the right one, a skill's frame 3 ×
  skill + 3 + the hero's level of it before), and the one taken.
- clicking any other dialog's OK, its text's record noted (`messages`; E08 T32b1).

Since E08 T32b1 `battle` may also be `attack`: every stack attacks the other side's nearest one
(creatures before war machines) until the battle ends, as a player would: the mouse rests over the
target's hexes, off their centre toward each free neighbour in turn, until the combat cursor shows
a melee attack (its sword frames 7 to 14), and clicks there; a target out of reach this turn (the
hex records' attack mark, +0x4A) makes the stack move to the free hex nearest it within its speed
(a flyer's reach). The war machines act by themselves. Or a plan (batch E4's E4-9): `{ attack =
"Ballista", by = "defender", then = "attack" }`: while the other side has a living stack of that
creature, each stack of the side named attacks it and every other stack defends; then `then`
(`attack` or `auto`) plays the rest. The battle's record holds its field (`battlefield`).

Since E08 T37a a step may instead put artifacts on from the backpack: `equip = { "Boots of
Speed" = "feet", "Spyglass" = "misc 1" }` opens the hero's screen (a click on the hero on the map:
the `hero_screen` probes), clicks each artifact in the backpack (the cursor takes it; the first five
places shown, no scrolling) and then its slot, checks in memory that the slot holds it, and closes
the screen (`Return`): the original's own equipping, as a player's (batch E5's E5-3b and E5-10b).

**Screens and their items** (E08 T47a, batch E6): `screen = "hero"` opens the hero's screen (as
`equip` does) and plays the step's `actions` there; a walk that opens an exchange (a meeting with
another of the player's heroes) or an army dialog (a join that finds no room) plays its `actions`
there. Each action does one thing: `click = [<item>, …]` (left clicks in order, each on whichever
screen shows then), `right = "<item>"` (the right button held while the screen is read: a question
that stays after the release is answered, a window shown while it is held goes with it) or `slider
= "max"` (the split dialog's slider moved by its right arrow until the counts stop changing), or
nothing (only reads); a question that comes is answered with the action's `answer` (`yes`, `no`;
one without stops the batch), a message's OK is clicked (its record kept), and `record` and `note`
read right after the action, as a step's do. A screen the actions leave open is closed (the hero
screen's and the exchange's close, the army dialog's OK: no change), so a walk without `actions`
meets or joins and closes at once. Nothing is clicked by fixed coordinates: the screen showing is
the topmost dialog's kind (`h3mem.dialog`, its vtable: `h3adv.SCREEN_KINDS`), and an item is found
by its id among the dialog's items in memory, which hold their boxes (`h3mem.dialog_items`). The
items by name (`h3adv.SCREEN_ITEMS`; the procedures' ids, survey `E08-army.md`; `<part>:<n>` the
part's n-th: an army slot from 0 at the left, a worn position by its number 0 to 18, a backpack
place from 0 at the left of the five shown; for a worn position or a backpack place n may be an
artifact's name, the position that holds it or the place that shows it):

| Screen | Items |
|---|---|
| hero (`hero_screen_proc` 0x4DD2D0) | `army:<slot>`, `worn:<position>`, `backpack:<place>`, `backpack left`, `backpack right` (the arrows: the last entry becomes the first, the first the last), `loose`, `tight`, `tactics` (the tactics formation), `split`, `close` |
| exchange (`swap_manager_proc` 0x5AFDF0; left the visitor) | `left army:<slot>`, `right army:<slot>`, `left worn:<position>`, `right worn:<position>`, `left backpack:<place>`, `right backpack:<place>`, their arrows `left backpack left`, …, `left split`, `right split`, `close` |
| army (the join's dialog, 0x5D11D0; since E08 T79a also a mine's Leave Guards, `army_dialog_with` 0x5D12B0) | `upper:<slot>` (the group; the mine's guards), `lower:<slot>` (the hero's army), `split`, `ok` |
| creature (0x4C6C50, a slot clicked twice) | `dismiss`, `ok` |
| split (0x449E90) | `ok`, `cancel` (and `slider = "max"`) |
| message | `ok`; a question `yes`, `no` |
| battle | `start` (the tactics phase's Start Combat) |
| boat (a Shipyard's boat dialog, `shipyard_dialog_create` 0x5D1EF0, vtable 0x643908; E08 T79a) | `build` (30722, the result 0x7802 that builds), `cancel` (30721) |

A battle that opens in its tactics phase (battle manager +0x13D68 at its start; the observation
`tactics`) is ended at once, as the templates ask: the phase's message's OK, then its Start
button, before `battle` plays (batch E6's E6-6). A step walks, equips or opens a screen.

A step without `walk`, `equip` or `screen` only reads. `record` fills the template's fields and table rows
from the observation; `before:<observation>` reads the same right before the step (since E08 T57
any observation, tiles and words too; in an action's `record` still not `explored:`, `word:`,
`object:` or `monster:`). A table of one
value column is filled by the row's label; since E08 T37a a wider one cell by cell, by `<row label>
| <column>` (`"W (2, 10) | after the battle" = "explored:2,10"`), and `compare` keys such cells
the same way:

| Observation | What |
|---|---|
| `arrived`, `moved` | yes or no: the hero stands on the tile; it left its tile |
| `mark`, `marks`, `points`, `points_if_moved` | the target's path mark at the first click (green, red, none), the marks, the points left (if it moved) |
| `path_tiles[:<row>]` | the tiles the path's marks lay on at the first click, by row then column (`31,12 31,13 31,14`), or those of one row; `none` (E08 T37b: batch E5b's E5-11) |
| `resource:<name>[:<colour>]` | a resource of the hero's player (or of `red`, `blue`, …) |
| `difficulty`, `date` | the game's difficulty; the date (`month 1, week 1, day 2`) |
| `heroes:experience` | the heroes off the map (E3-7): `147 heroes: 40 to 90; 2 at 40, 1 at 90` |
| `level_ups` | the level-up dialogs passed |
| `level_up:<n>:<part>` | the step's n-th level-up dialog (from 1): `level`, `primary` (attack, defense, power, knowledge), `left`, `right` (a skill's name, `none`), `taken` (`left (Wisdom)`, or the only offer), `hero` (E08 T32b1) |
| `messages` | the records of the other dialogs closed with their OK (`GENRLTXT:79, …`, `?` for a text not identified, `none`) |
| `battlefield`, `battlefield:terrain` | the last battle's special field (`Clover Field`, `none`) and its terrain (`grass`) (battle manager +0x53C0, +0x5394) |
| `destroyed:<creature>` | yes or no: no stack of that creature that was in the last battle at its start stands at its end (`destroyed:Ballista`) |
| `question`, `questions` | the questions' kinds (`join, flee`; `none`), their records |
| `battle`, `winner`, `retreated`, `surrendered` | yes or no; the side (`attacker`, `defender`, `none`) |
| `stacks:start`, `stacks:end[:<side>]` | the battle's stacks (`attacker 20 Archangels \| defender 3 Pikemen, 2 Halberdiers`) |
| `hexes:start[:<side>]` | their hexes at the start (the formation) |
| `hero:<detail>`, `hero[<name>]:<detail>` | the step's hero after the step, or another by name: `experience`, `level`, `primary` (`3/5/1/2`), `army`, `skill:<name>` (none, basic, advanced, expert), `on_map`, `tile`; since E08 T32b1 `skills` (`Leadership expert, Wisdom basic`, in the hero's order), `seed` (the level seed, hero +0x8F), `wisdom_offer` and `school_offer` (the levels Wisdom and a school were last offered at, +0x90, +0x3F), `artifacts` (worn: `Ballista (war machine 1), …` in slot order) and `backpack`; since E08 T32b2 `equipment` (the worn artifacts but the war machines and the spell book: a starting bonus's); since E08 T37a `points` (the points left, +0x4D: read without a walk at a turn start, the points the turn start set) and `day_points` (+0x49, the day's points: the movement bar's length) |
| `hero:slots`, `hero:positions`, `hero:flags`, `hero:spells` (also `hero[<name>]:`) | since E08 T47a: the army slot by slot as memory holds it, the count signed (`0: 10 Pikemen, 4: 40000 Peasants`; a count without a creature `2: -25536 (no creature)`), the worn artifacts by position number (`9: Wizard's Well, 16: Catapult`), the flags (+0x48: `2 (loose, tactics formation on)`), the learned spells (+0x3EA, in the spells' order) |
| `shown:<army part>`, `shown:backpack` | since E08 T47a, read from the screen showing: the counts it shows under an army's slots (`shown:army` the hero screen's, `shown:left army`, `shown:right army` the exchange's, `shown:upper`, `shown:lower` the army dialog's: `0: 10, 3: 5`), the hero screen's five backpack places left to right (`empty` for an empty one) |
| `screen`, `dialog`, `split:counts`, `shown`, `tactics` | since E08 T47a: the screen showing (`hero`, `exchange`, `army`, `map`, …), the record the topmost dialog's text was written from (a title: `GENRLTXT:36`), the split dialog's two counts as it shows them (`10 : 0`, the source first), what an action's right click opened (`question GENRLTXT:733`, `window ?`, `none`), whether the last battle opened in its tactics phase |
| `explored:x,y[,level][:<colour>]` | yes or no: the player (the step's hero's owner, or `red`, `blue`, …) has explored the tile: its bit in the tile's vision word (`tile_vision_word` 0x4F79B0, the words at 0x6989F8; E08 T37a) |
| `monster:x,y`, `aggression:x,y`, `never_flees:x,y` | the monster on a tile (`30 Pikemen`, `none`), its aggression (−4 to 10) and flag, from the tile's word |
| `word:x,y[,level]`, `object:x,y[,level]` | since E08 T57: the word of the object anchored there (`0xffff93ff`), read on its entrance tile (a University's is left of its corner; without an object anchored there the tile's own), and what it holds by that word (below, "Rewards on the map"); `none` once the object is gone |
| `hero:spell_points`, `hero:morale_bonus`, `hero:luck_bonus`, `hero:status`, `hero:backpack_count` | since E08 T57: the spell points (+0x18), the bonuses until the next battle's end (+0x11A, +0x11B), the status flags in hex (+0x105: 0x200000 a Warrior's Tomb's penalty taken, 0x1000 a looted Pyramid's), the backpack's count (+0x3D4) |
| `choice`, `choice:left`, `choice:right`, `choice:taken` | since E08 T57: the step's choices between two pictures (`1000 gold or 525 experience: right`), or one part of each |
| `message_pictures` | since E08 T57: the pictures of the messages closed with their OK, with their captions (`ADVEVENT:175: 1000 experience, Expert Learning`; messages without pictures left out; `none`) |
| `level_up_dialogs` | since E08 T57: the step's level-up dialogs in one line (`level 2: Wisdom or Learning, took left (Wisdom)`) |
| `treasury[:<colour>]`, `offering:<skill>`, `map_kind` | since E08 T57: a player's seven resources (`40 wood, …, 30900 gold`), how many of the game's Universities offer the skill (`2 of 30`), the game's version (`RoE`, `AB`, `SoD`: game +0x1F698) |
| `opening:rows`, `morale:start[:<side>]`, `luck:start[:<side>]` | since E08 T57: the last battle's stacks at its opening as table rows (side, army slot, hex, creature, count; a `rows` record), and each stack's morale or luck as set at the start (`20 Pikemen -3, 10 Centaurs -3`) |
| `boat`, `boat[<hero>]`, `boat:x,y[,level]`, `boats:used` | since E08 T68a: a boat's record (game +0x4E3BC, `structs.toml` "boat": `tile 20,4,0; in use 1; type 0; facing 2; owner red; captain E8-1; aboard 1`): the step's hero's (the boat in use whose captain it is, the one it is aboard first), a hero's by name, the one in use whose record stands on a tile; `none`; how many records are in use |
| `drawn` | since E08 T68a: how the view draws the step's hero, by `h3mem.map_heroes`' rule read from its record (a turn's start lifts the selected hero off its tile): `in a boat (type 0, flag 0)`, `in a boat (no boat record)`, `on foot` |
| `opening:field`, `battlefield:ship`, `blocked` | since E08 T68a: the last battle's opening in one line (`terrain sand, special field shore, ship flag 0, blocked hexes 23, 24`), its ship flag (battle manager +0x53C6: 0 or 1), the hexes an obstacle blocks (the hex records' flag 0x2 on a hex no stack stands on; `none`) |
| `again`, `key` | since E08 T68a: whether a walk with `again_if` clicked a second time (yes or no); what a `key` step did: `stepped`, `scrolled` (the view moved, the hero did not) or `nothing` |
| `battle:tile`, `boat_record:x,y[,level]`, `treasury_changed`, `text:<literal>` | since E08 T68b: the step's hero's tile as the last battle opened; every boat record on a tile, in use or not (a beaten hero's boat freed); whether the step changed the hero's player's treasury (yes or no); a literal (a table row's tile) |
| `mine:x,y[,level]`, `tile:x,y[,level]`, `cursor`, `screens`, `opening:sides`, `opening:stacks:<side>`, `opening:slots:<side>`, `stops` | since E08 T79a: below, "Mines, Lighthouses and Shipyards" |
| `income[:<colour>]`, `gardens[:<colour>]`, `growth:x,y[,level]`, `gain[:<colour>]` | since E08 T79b: below, "The day's start" |
| `town:x,y[,level]:<part>`, `towns:every_vs_built`, `towns:owned_garrisons`, `hero:slot:<n>`, `opening:slot:<n>:<side>`, `town_screen`, `unknown_screens` | since E09 T3b: below, "Towns" |
| `cast:<part>` | since E08 T139a: a cast step's parts (`book`, `button`, `listed`, `place`, `view`, `dialog`, `hovers`, `hover:<n>`, `clicks`, `click:<n>`, `cancel`, `spell_points`): below, "Casts on the adventure map" |
| `hero:facing`, `hero:doors`, `hero:fly`, `hero:water_walk`, `hero:scrolls`, `hero:name`, `hero:byte:<offset>` | since E08 T139a: the facing (+0x47: 0 up, clockwise, 2 right), the day's Dimension Doors (i8 +0x10D), Fly's and Water Walk's levels today (i32 +0x112, +0x116: -1 not cast; structs.toml "hero"), the worn Spell Scrolls' spells (`misc 1: Dimension Door`), the record's name with its type (`Prisoner 1 (type 8)`), a signed byte of the record read live |
| `path_order`, `explored_in:x0,y0..x1,y1[,level][:<colour>]`, `popups` | since E08 T139a: the path's marks in walking order (chained from the hero's tile by neighbours: `5,24 6,24 …`), the explored tiles of a box (`16,10 17,10`; `none`), a step's `popup = [[x, y], ...]` windows in order (`10,10: ?: [class 62 name]; …`) |
| `boat:<name>`, `boat:<name>:<part>`, `boats`, `boats:beside`, `saved`, `loaded` | since E08 T139a (batch E15c): a recipe's boat by name (`boats`), one field of it, every record by name, those beside the step's hero; a `save` step's file and message, a `load` step's file and whether the boats' records are the save's: above, "Casts on the adventure map" |
| `hero:visited_towns` (also `hero[<name>]:`, `town:x,y:visitor:`), `town:x,y[,level]:pond`, `town:x,y[,level]:index`, `explored_disc:x,y,r[,level][:<colour>]`, `movement_table`, `message_numbers`, `creature:upgrade` | since E09 T64 (batch TWN-7; survey `docs/rules/surveys/E09-hero-buildings.md` §2 to §8): the towns whose mark the hero holds (+0x121, `std::bitset<48>` by the town's index +0x0: `town 0 (7, 7), town 3 (20, 61, 1)`; `town 5 (no such town)`; `none`), the town's Mystic Pond draw of the week (+0x34 the amount, +0x38 the resource: `3 sulfur`, `none` for 0 and −1, else `amount 0, resource 3`) and its index (+0x0), of a disc's tiles on the map (√(dx² + dy²) ≤ r + 0.5: the Cover of Darkness's hide and a town's sight, `h3mem.disc_tiles`) how many the player (as `explored:`'s) has explored (`416 of 1313`: 1 313 tiles for 20 whole), MOVEMENT.TXT as the game loaded it (`load_movement_table` 0x4D7240: `land 1000, …; sea 1500, 2250, 3000, 3750; gloves 300, boots 600, necklace 1000, wings 600, stables 400, lighthouse 500`), each message closed with its OK with the numbers its text showed (`GENRLTXT:584 (1150), GENRLTXT:678 (no numbers)`; the numbers only, ADR-0009), the creature dialog's Upgrade read live (item 300; `enabled (state 0x6)`, `disabled (state 0xe)`: short of a resource, `no button` without a town's upgrade, `no creature dialog`); `click = ["upgrade"]` presses it (GENRLTXT 208 asked: `answer`). The Stables' mark is `hero:bit:1` (+0x105), the sea points a turn's start set `hero:day_points` with `hero:in_boat`; since E09 T64 also `message_gains`, `question_pictures`, `creature:dismiss`, `creature:offered`, `item:<id>`: below, "The town's upgrade and the Kingdom Overview" |
| `towns:list`, `screen:town`, `gate`, `gate:<part>`, `hero:travel` (also `hero[<name>]:`) | since E09 T75 (batch TWN-8a; survey `docs/rules/surveys/E09-travel-grail.md` §2, §3): every town in the game's order with its place, entrance, owner and visitor (`0 TB (46,34) blue, visitor none; …`), the town screen's town (`I2 (town 4)`), a step's or action's town list (Town Portal's at Advanced and Expert, the Castle Gate's: `opened`, `list`, `chosen`, `ok`, `screen`), a hero's tile with the level, points, the day's maximum and spell points; a cast's `town` and the town screen's `gate = <town> | "cancel"` choose from the list: below, "Town Portal's list and the Castle Gate" |
| `obelisks`, `obelisks:count`, `obelisks:marks`, `obelisks:visited[:<colour>]`, `game:factions`, `puzzle[:<part>]`, `puzzles`, `puzzle_mask`, `puzzle_bonus[:<colour>]` | since E09 T75 (batch TWN-8b; survey `docs/rules/surveys/E09-travel-grail.md` §4, §5): the obelisks' count (game +0x4E3E8) and each map Obelisk by its index (its entrance tile's word; under a hero standing there the object's) with its mark's colours (game +0x4E3E9 + index: `count 5; 0 (8,10): red; 1 (11,10): none; …`), how many marks hold a colour's bit (`2 of 5`), each colour's faction at the setup (game +0x1F6B0: `red castle (0), blue castle (0); the others -1`), the step's last puzzle window read as it showed (the viewer, the dialog's faction +0x128, the uncovered ranks of `puzzle_shown_mask` 0x6976E8 and their pieces by rank through `puzzle_piece_order` 0x681F64: `red, castle (0): 3 pieces; ranks 0, 3, 34; pieces 47, 44, 13`; the parts `count`, `ranks`, `pieces`, `viewer`, `faction`, `bonus`, `visited`; `none`), every window of the step (`1 window: 6 pieces`, `none`), the mask live, a player record's bonus byte (+0x38); a hero step's `puzzle = true` opens the window from the Adventure Options: below, "The Obelisks and the puzzle map" |
| `dig`, `dig:hole_before`, `hole[:x,y[,level]]`, `tile_objects:x,y[,level]`, `shown:morale`, `shown:luck`, `held_artifact` | since E09 T75 (batch TWN-8c; survey `docs/rules/surveys/E09-travel-grail.md` §6 to §8): how a `dig` step dug (`options (Dig state 0x6)`, `key D`; `no dig`) and whether a Hole lay on the hero's tile before it, whether a tile's draw list (map_item +0xE: begin +0x12, end +0x16, 4-byte entries) holds a Hole (class 124: `yes (object 16)`, `no`; `hole` the step's hero's tile after the step), the objects it holds bottom to top (`object 16 class 124.0 (AVLholg0.def; anchor 44,30, cell 0,0, layer 0)`, `none`), the hero screen's morale and luck pictures (items 116 and 117: the frame the value + 3, `+2 (frame 5)`; `no hero screen`) and the artifact on the cursor (`Boots of Speed`, `none`); the day's maximum is `hero:day_points` (+0x49). A morale or luck window's line `<building> +2` reads `BLDGSPEC:9 (castle 26) +2` in `popup:lines`; the find's boxes `GENRLTXT:59 [then The Grail, 0 more characters]` and `ARTRAITS:4.22 (The Grail's description)`: below, "The dig and the Grail" |

`expect = { marks = <n>, path = "green", question = "join, flee", battle = true, dialogs = true }`
notes a difference under the encounter's "anything odd" (`dialogs = true`: dialogs passed after
the walk are expected). `note = { <label> = <observation> }` (E08 T32b2) reads as `record` does
and adds `<label>: <value>` under "anything odd" unless it reads `none` (batch E4: a hero's
`equipment`, the starting bonus's trap). `end_turn = true` ends the turn. Everything the record holds comes from
the game's memory, not from the screen. `compare` prints each record line of two filled templates
as the same or different (random amounts differ by nature: judge them by their ranges).

**Rewards on the map** (E08 T57, batch E7; `docs/rules/surveys/E08-rewards.md`). `object:x,y`
decodes the word of the object anchored at (x, y) (`h3mem.object_at`, on its entrance tile) by its
class, as the visit functions read it (`docs/exe/map.toml`): an artifact's name (class 5: the
subclass); a Treasure Chest's `artifact <name>` (bit 10, bits 0–9) or `<n> gold` (bits 11–14 in
500s); a Corpse's `artifact <name>` (bit 16, bits 6–15) or `empty`; a Wagon's `artifact <name>`
(bits 13 and 14, bits 15–24), `<n> <resource>` (bits 0–4, 25–28) or `empty` (bit 13 clear); a
Warrior's Tomb's `artifact <name>` (bit 0, bits 13–22) or `empty`; a Shrine's spell (bits 13–22);
a Witch Hut's skill (bits 13–19); a University's four skills (the game's Universities, +0x4E3CC, at
bits 13–24); a Pyramid's `guarded` or `looted` (bit 0) and its spell (bits 13–20); `Pandora's
Box`, `event`, `Spell Scroll`, `class <n>` for another, `none` without one.

A message box whose OK waits for one of two pictures (a Treasure Chest's gold or experience:
`chest_gold_or_experience` 0x4A6440; its frames are items 0x7809, the left, and 0x780A) is
answered by the step's `choice` (`left` or `right`, or a list, one per such box in order, the last
one repeated): the side's frame clicked, then the OK; each side's picture and caption are kept
(`choice`). Every message closed with its OK keeps its pictures too (`message_pictures`:
`h3mem.dialog_pictures`, a picture item with the text item starting at its bottom as its caption;
`resour82.def`, `pskill.def`, `artifact.def`, `spells.def`, `spellscr.def` and `secskill.def`
named, any other DEF by its name and frame). `level_up` also takes `not <skill>`: the offer that
is not that skill (the left if neither is). A battle's record keeps every stack's army slot, hex,
morale and luck at the opening (`opening`).

A recipe's steps may run over a grid of tiles: `each = { from = [x, y], to = [x, y], step = [dx,
dy] }` (rows, then columns), `{x}` and `{y}` in the step's strings replaced by each tile's. A step
without a walk reads its `record` at every tile at once (`"({x}, {y}) | the word (hex)" =
"word:{x},{y}"`); with `walk = "each"` it walks to each tile in turn, and `select = { holds =
"artifact", controls = <n> }` keeps only the tiles whose object holds an artifact by its word,
nearest first from the hero, then the `n` nearest without one (read when the step comes). A
record's value may be a list of observations (joined by `; `), and a field named `+<field>` adds
to what an earlier step put there (`; ` between). `once = true` clicks the target once: the path
is read and the hero stays (E7-23). `days = <n>` lets a walk whose target the path does not reach
today (its mark red) wait up to n times for the hero's player's next turn (the other players'
turns are ended; "anything odd" says so), before the step reads anything, so that its `before:`
reads never cross a day's start; each new day the route is set anew (a click beside the hero,
then on the target), and the walk's first click then walks at once. `near = true` first approaches a target the hero's player has not
explored (the original's pathfinder finds no path onto an unexplored tile): the hero walks to the
open tile nearest the target (`h3mem.open_tiles`: explored, without an object, not closed, outside
every monster's guard) until the target is explored, as a player would. Both happen before the step's
reads (`h3adv.ready`). A recipe's `[[require]]` entries (`{ what, each = {…},
holds = "artifact" }`) need an artifact among each grid's objects: a new game without one is
started again, up to 20 times (the filled template's note says how often), as the specs' restart
rules say.

**Boats and the sea** (E08 T68a, batch E8a; `docs/rules/surveys/E08-sea.md`). A boat is boarded
by a walk onto its tile from the land beside it and left by a walk onto a coastal tile beside it:
the walk's `arrived` holds either way (the hero's record stands on the boat's tile, then on the
coast). `object:x,y` decodes a Flotsam's word (class 29: `Flotsam: 10 wood, 500 gold`, survey
§8.2). `key = "<xdotool key name>"` selects the step's hero, centres the view on it and presses the
key once (`Right`: the arrow that steps the selected hero east, E8-7), then waits as a walk does
(`key`: stepped, scrolled or nothing). `again_if = { marks = <n> }` makes a walk's second click
only when its first showed that many path marks (E8-4: the diagonal clicked again only when its
marks are the single step). `only_if = "aboard"` plays a step only while its hero is in a boat
(status bit 18); otherwise its fields read `not played: <hero> is not in a boat` (E8-3's landings
after the first). A battle's record keeps its ship flag and the obstacles' hexes at the opening.
Since T68a the path's marks (`marks`, `mark`, `path_tiles`) are read only while the map shows a
path (adventure manager +0x4C, as `path_arrows`): a click that finds no path leaves the last
path's arrows in memory, and batch E8a's second run read them as a walker's marks.
`dump = "<name>"` saves the screen after the step as `<out>/<name>.xwd` (`convert` makes a PNG of
it) for an agent to look at: E8-5's hero on water.

Since E08 T68b (batch E8b): `object:x,y` decodes a Sea Chest's word (class 82: `Sea Chest:
nothing`, `1500 gold` or `artifact <name>, 1000 gold` by bits 0 to 2, the artifact in bits 3 to 12;
survey §8.3), a Shipwreck Survivor's (86: `Survivor: artifact <name>`, §8.4) and an Ocean
Bottle's (59: `the map's text "..."` or `no text`, from the game's message records, +0x4E37C,
§8.5); an artifact chest and a Survivor hold an artifact for `[[require]]` and `select`. `select`
takes `holds = "artifact"` or `is = "<object text>"` (the objects whose `object:` text starts so;
neither: any object), `count` (the nearest so many), `controls` and `then = ["<object text>",
…]` (after them the nearest of each: E8-6's chest of kind 1, then of kind 0). A hero in a boat
approaches an unexplored target (`near`) and sets its route anew (`days`) over open **water**
tiles only (`h3mem.open_tiles(…, water=True)`). A message's record may be `RANDSIGN:<n>` (a sign's
or bottle's default text, by its number: the column mod 25) or `the map's text "..."` (a text a
message record of the map holds: ours, never the original's). A table without row labels is
filled step by step: a record field `"row:<the table's first column>" = [<cell>, …]` adds a row
(a cell one observation or a list of them), a step over a grid without a walk one row per tile;
a section with several such tables fills each by its first column. A grid step without a walk
reads its `note` at every tile too (E8-6's chests at the start).

**Mines, Lighthouses and Shipyards** (E08 T79a, batch E9a; `docs/rules/surveys/E08-economy.md`
§2 to §5). `mine:x,y[,level]` reads the mine or Lighthouse record whose entrance is that tile (game
+0x4E38C, 0x40 bytes each, `h3mem.mines`: `record 0; owner none; resource gems; abandoned 1;
guards 0: 163 Troglodytes`; a Lighthouse's resource `Lighthouse (100)`; `none` without one).
`tile:x,y[,level]` reads a tile's own word and class (`word:` reads the entrance's of an object
anchored there): a Shipyard's decoded (`0xff321f00 class 87.0 (owner red, boat tile 31,50)`), a
hero's tile with the hero's name and the word and class under it (its record's +0x14, +0xC). A
walk records the cursor over its target before its first click (`cursor`: `type 1, frame 6` over
an own Shipyard's tile), and `screens` the army, exchange and boat screens it passed. The boat
dialog is a screen (above): a walk onto an own Shipyard's entrance, or a single click (`once`) on
any of its tiles from afar, plays the step's `actions` there (`click = ["build"]`), and a dialog
they leave open is cancelled; a mine's own visit opens the army dialog titled Leave Guards
(GENRLTXT 710; `click = ["lower:0", "upper:0"]` moves the hero's first stack into the mine). A
battle's record keeps each side's owner and controllers at its opening (`opening:sides`: `attacker
red (human 1, here 1); defender blue (human 1, here 1)`, battle manager +0x54A8, +0x54A4, +0x54A6)
and a side's stacks (`opening:stacks:<side>`, one line; `opening:slots:<side>`, table rows of army
slot, creature and count). `battle = "auto again"` turns auto combat on by its flag (manager
+0x132C4, pressed only while off) and again at each stop; when the key leaves it off three times
(a battle between two human players in hot seat: an owned mine's guards are their human owner's
side, E9-2) or a stack waits with it on, the rest is played as `attack`, every turn recorded as
waiting for an order or acting without one (`stops`). A section with two tables of the same first
column fills the second by `row:<column>#2` (E9-1's two battles' slots). `h3lod` names a mine's
flag message `MINEEVNT:<n>` (the first run named it `GENRLTXT:4`, its picture's caption), a
record's title braces optional.

**The day's start** (E08 T79b, batch E9b; `docs/rules/surveys/E08-economy.md` §7 to §12).
`income[:<colour>]` reads a player's day's income (player +0x108, seven i32, wood to gold: `0 wood,
5 mercury, 2 ore, …`; computed at each day's start, `player_daily_income` 0x4B8AF0, and kept until
the next), `gardens[:<colour>]` its Mystical Gardens' mask (+0xB8: `0x00000001 (Gardens 0)`, a bit
per Garden by the index in its word), `growth:x,y[,level]` a wandering monster's count with the
sixteenths of its word's bits 27 to 30 (`47 Pikemen and 4/16 (756 sixteenths), grows`; `does not
grow` with the map's flag, bit 18), `gain[:<colour>]` what the step changed in the player's
treasury (`+4 sulfur`, `none`); the player is the step's hero's owner, in an end-turn step the new
current player, unless named. `object:x,y` decodes the weekly objects' words: a Windmill's (112:
`Windmill: 4 sulfur; marks 0x01`, `empty (sulfur)` once taken: the amount bits 13 to 16, the
resource 0 to 3), a Water Wheel's (109: `500 gold` or `empty`, bits 0 to 4 in 500s) and a Mystical
Garden's (55: `Garden 0: full, 5 gems` or `empty (500 gold)`: bit 10, the resource bits 6 to 9, the
index 0 to 4), the visited marks of the first two the teams' bits 5 to 12; an object a hero stands
on is read through the hero's record (+0xC, +0x14: `… (under E9-8)`, `word:` too). An end-turn
step takes `encounter`, `record` and `note`: the new turn's messages (`messages`,
`message_pictures`: the hot-seat turn's and the timed events' at its start, `dismiss`) and every
player's resources after it. A message whose text is one of the spec's own (its timed events'
and events' `message`s) is named `the map's text "..."`. A table row whose label an earlier row of
its table has is keyed `<label>#<n>` (n from 2: `1 | wood`, then `1#2 | wood`), by `fill` and
`compare` alike. A recipe's `gold = true` gives every player the starting bonus Gold (E17 M5 T8a's
`to_hot_seat(gold=True)`), which the filled template's header names.

**Towns** (E09 T3b, batch TWN-1; `docs/rules/surveys/E09-towns.md` §5, §8, §9).
`town:x,y[,level]:<part>` reads the record of the town whose entrance is that tile (the game's
towns from +0x21614 to the vector's end +0x21618, 0x168 bytes each, `structs.toml` "town";
`h3mem.town_at`): `owner` (+0x1: `red`, …, `neutral`), `visitor` (+0x10: the visiting hero's name,
`none`), `built` and `every` (the buildings standing +0x150 and every built +0x158, a bit per
building id: `5, 7, 10, 30`, `none`), `garrison` (+0xE0: `slot 0: 12 Goblins, slot 2: 5 Wolf
Riders`, `empty`) and `slot:<n>` (`5 Pikemen`, `empty`); `no town` without one there. Over every
town: `towns:every_vs_built` (the towns whose two sets differ, by entrance: `(7, 7): every {5, 7,
10, 30} built {5, 10, 30}; …`, `none`) and `towns:owned_garrisons` (`all 25 empty`, or `1 of 25
with a stack: (20, 61): slot 0: 1 Cavalier, …`). `hero:slot:<n>` (also `hero[<name>]:`) is one
army slot (`4 Swordsmen`, `empty`), `opening:slot:<n>:<side>` the last battle's opening stack of
that side whose army slot is n (`4 Swordsmen`, `none`: a siege's merged army slot by slot). They
read the game's memory as it stands, so `before:` reads them right before the step (`pre_read`;
in an action's `record` they are refused, as the tiles are, and so is `before:hero[<name>]:`). In
a list a literal ending in `: ` labels the value after it (`["text:game 1: ",
"towns:every_vs_built"]`: `game 1: none`). `new_game = true` stops the game and starts the map
anew as the batch's first start does (`h3adv.start_game`: hot seat with the recipe's players,
difficulty and starting bonus, the difficulty checked, `require` met; a fresh `h3mem.Mem`) and
takes `encounter`, `record` and `note` as an end-turn step does (batch TWN-1's games 2 and 3; the
filled template's header counts them). A battle table's `attack` may be a list of creatures (`{
attack = ["Marksman", "Monk", …], by = "attacker", then = "attack" }`): each in turn while every
other stack defends, one gone passed over (TWN-1-3b: Blue's shooters never act; `attack` strikes
in melee only and was never tried with a shooter); a retreat or surrender waits out its side's
Catapult (a siege's: without Ballistics it acts by itself).

The town screen is the topmost dialog of vtable 0x64372C (`h3adv.TOWN_SCREEN_VTABLE`; set by
`town_dialog_create` 0x5C34D0, which the town manager keeps at its +0x118; read live under Wine):
a walk notes it (`town_screen`: `yes`, `no`) and closes it by its exit button, item 30720 (the
check mark, as the hero screen's close), else the key `Return` (Escape closes it too); every other
unknown screen's vtable is noted (`unknown_screens`; the level-up dialog, 0x63FE60 from
`level_up_dialog`, is known as `level_up`). A screen the harness cannot pass still stops the batch
after 30 s, with the topmost dialog's vtable in the error. A town's visitor (+0x10) reads −1 while its
hero is the selected one and holds it otherwise (observed under Wine, E09 T3b's probe: TWN-1-4 on
the gate after entering, −1 while selected, 18 once TWN-1-1 was selected and on Blue's turn; the
town screen sets it while it shows): read a visitor with another hero selected.

**The hall and the build** (E09 T14b, batch TWN-2; `docs/rules/surveys/E09-construction.md` §1).
A walk's `actions` play on the town screen when it opens (once), then the walk closes what they
left open: a building's dialog by its Cancel, the hall by its close, the town screen as above.
The actions: `hall = true` clicks the hall's building (the town screen's buildings are its items,
each id a building id and its box the picture's; the hall's is the shown one of 10 to 13, clicked
at its box's centre: the Conflux's and the Castle's tried; the panel's hall picture, item 158,
opens nothing) and waits for the hall (vtable 0x6437A0, `h3adv.HALL_VTABLE`); `slot = <building
id>` clicks the hall's slot that shows that building and waits for its dialog (vtable 0x643944);
`click = ["build"]` presses its Build (item 30722; Cancel 30721, the hall's close 30720). The
hall's slot k is its picture item 700 + k (its frame the building shown), its name 600 + k, the bar
under it 400 + k (frame 0 built, 1 buildable, 2 not now, 3 never: the Shipyard without water) and a
red cross 800 + k (drawn with 2 and 3). The reads: `town:x,y:mark` (the day's mark +0x2),
`hall:slot:<id>` (the look of the slot showing building <id>: `built`, `buildable`, `not now`,
`never`), `build:button` (`enabled (state 0x6)`, or `greyed` with the state: bit 0x8 or 0x20 set;
a greyed Build does nothing when pressed), `build:text` (the requirements' text item 5 as the
record it was written from and the building ids it names: `GENRLTXT:53, names 38`;
`h3lod.building_names` of the visited town's faction, the names never written out),
`screen` (what shows after an action: `build`, `hall`, `town`) and `town_screen_closed`. A Build
that builds closes the dialog and the hall at once (the town screen shows). Observed under Wine
(batch TWN-2): a hero's visit sets a bit of the town's standing set +0x150 that no building of
its faction has (22 in a Conflux, 23 in a Castle) as the town screen opens, and it stays after
the screen closes; a build then copies it into the every-built set +0x158 (recomputed from the
standing set). Without an enemy the game ends at a visit's close ("all your enemies have been
defeated"): a map whose players are all allies needs a player outside their team.

**Growth, the garrison hero and a town's hire** (E09 T23, batch TWN-3; `docs/rules/surveys/E09-growth.md`
§1 to §9). The town reads gain `town:x,y:counts` (the available creatures +0x16, i16 by the
faction's index: `base 14, 9, 7, 0, 0, 0, 0; upgraded 0, …`), `count:<i>`, `dwellings` (the
external dwellings' counts +0x118, the same layout), `portal` (+0x3C, +0x40: `14 Pikemen`, `none
(count 21936)`: the count is not set until the first draw) and `garrison_hero` (+0xC: its name,
`none`); `kinds` reads the week's and the month's kinds and creatures (0x697750, 0x6983FC,
0x698834, 0x697748: `week 0 (name 7), month 1 (Griffin)`). Two town screen actions:
`hero_in = true` moves the visitor into the garrison (its portrait, item 124 at (241, 483), then
the garrison's, the flag 100 or the garrison hero 122 at (241, 387), each 58 × 64; the visitor's
selection frame is item 125): a click acts in the mode the hover set (`town_hero_hover`
0x5C7250), and a click right after one mouse move was lost under Wine (the hover not yet run), so
each click waits until the status line (item 151) changes; a refusal's message is recorded
(`GENRLTXT:276`) and its OK clicked. `building = <id>` clicks the town screen's building (its
item, at its box's centre) and waits for its hire dialog; `amount` and `click = ["recruit"]` then
act there, and the walk closes a hire dialog left open by its Close. `hire:creatures` reads the
creatures the dialog offers with the counts it reads (`14 Halberdiers, 14 Pikemen`: an upgraded
dwelling's two, one count). Observed (batch TWN-3): a Recruit closes the town's hire dialog even
with two creatures offered; a dwelling's hire question (`ADVEVENT:35`) comes at a walk onto a
neutral one, after its flag (`answer = { hire = "no" }`); a player without a town is out of the
game after seven days of play (a map's opponent needs one when the batch plays a week).

**Dwellings, the hire dialog and a computer player's turn** (E08 T90, batches E10a and E10b;
`docs/rules/surveys/E08-dwellings.md` §2.1, §5, §7, §9). `dwelling:x,y[,level]` reads the dwelling
record whose entrance is that tile (game +0x4E39C, 0x5C bytes each, `h3mem.dwellings`: `record 3;
class 20.1; owner none; creatures 0: 14 Pikemen; guards 0: 3 Green Dragons`; `guards none`; `none`
without one: found by the entrance, so a hero standing there hides nothing). `teams` the players'
team bytes (game +0x1F879: `red 0, blue 0, tan 1, …`). `objects:x0,y0:x1,y1[,level]` the map's
objects anchored in a rectangle with their template's class and subclass (`h3mem.objects`: the
object records' anchor, which for a random dwelling is its drawn picture's, one tile off the
spec's `at` for some pictures; `13,30 class 17 subclass 8`), `access:x0,y0:x1,y1[,level]` the tiles
of the rectangle with the blocked bit (tile +0xD bit 0x01) and the visitable one (0x10). `camp:x,y[,level]`
a Refugee Camp's words on its entrance tile (subclass +0x22 the creature, +0x0 the count word:
`tile 19,10,0; creature 14 (Pikemen); count word 7`). **The hire dialog** is a screen (`hire`; the
topmost dialog's vtable 0x640C4C, observed; its manager, the vtable 0x640C70 of the docs, is found 0x80
after it, else by a scan of the writable memory, `h3mem.recruit_dialog`): a walk onto a dwelling (or
Camp) plays the step's `actions` there, `click = ["max", "recruit"]` (Max 532, Recruit 30722,
Close 30721; the slider is item 559, vtable 0x641D50, observed) and `amount = <n>` (the slider's
right end clicked until the amount, +0xB8, is n; its left end takes one), and a dialog they leave
open is closed by Close. `hire` reads the dialog now (`most 3; amount 0; ally 0; selected 0
(counts 4); max enabled, recruit disabled, close enabled, slider enabled`; the most +0xAC, the
ally's flag +0x4C, a button disabled when its state has bit 0x8 or 0x20; `closed` without one),
`hire:most`, `amount`, `ally`, `enabled`, `counts`, `items` (every item, id and state) one
field; `hire:opening[:part]` the dialog as it opened, before any click, `hire:after[:part]` as the
actions left it (`closed` after a Recruit that closed it), `none` when no hire dialog opened.
Observed: an own dialog opens with Recruit disabled (amount 0) and the slider's state 0x06; an
ally's with +0x4C 1, every button and the slider disabled (0x2E) and the most still set; a Recruit
of the one creature of a Barracks closes the dialog. **The status bar and the popup**: a step
`hint = [x, y]` puts the mouse on the tile and reads the status bar (the adventure dialog's item
200, the message buffer 0x6973D8 beside it), `popup = [x, y]` right-clicks the tile (the button
held, the window read, released), each in a step of its own (no walk); `hint` and `popup` record
them as what the text holds, never the text (ADR-0009): the game's own names replaced by their
label, `[CRGEN1 row 58 name] - [owned-by text of red]`, `[other: n characters]` for the rest,
the popup first with the record h3lod names it by (`GENRLTXT:198: ... / / ...`); `hint:raw`
whether the bar and the buffer agree. `opening:defender` the last battle's defending side's owner
(`blue (human 1, here 1)`, `none (human 0, here 0)`: `opening:sides`' second half). A computer
player's turn: `end_turn` polls the current player every 0.02 s and, while it is a computer's
(player +0xE2 clear), waits it out (limit `AI_TURN_LIMIT`, 240 s), noting each computer colour it
saw in `ai_turns` (`tan (0.4 s)`; `none`). Observed on the E10a map (Tan's one hero walled in):
the current player went from Blue straight to Red, Tan never seen, so `ai_turns` read `none`:
the game plays a computer player inside the end-turn without showing it as the current player
(or too fast to poll). Read what Tan did from its own state (`treasury:tan`, its hero by the name
the map gives it: `hero[<name>]:tile`, `hero[<name>]:points`); the step returns at the next human's turn
as before.

**Teleporters and Replay Opponent Turn** (E08 T100a, batch E11a; `docs/rules/surveys/E08-teleporters.md`
§10, §12). A step `replay = true` (or `{ watch = [x0, y0, x1, y1], dumps = <n> }`) selects its
hero, clicks the panel's Adventure Options button (the map dialog's item 9: `adventure_command`
0x409A70's control 9 runs `adventure_options_run` 0x41AB00), and in its dialog (vtable 0x63A610,
observed; items View World 1, the Puzzle Map 2, the scenario's information 3, Dig 4, Replay
Opponent Turn 5, OK 30722, and 200, 201) clicks Replay Opponent Turn. It plays on the **frozen
clock**, stepped 20 ms at a time: after each step the replay's flag (the byte 0x696A04, set by
`turn_records_replay` 0x49D7A0 while it plays) and the view's top-left tile and level are read,
each new view kept with its time and, once the screen rests, dumped (`<out>/replay-<n>.xwd`, at
most `dumps`, 60; `dumps = "every"` after every step, at most 150); a dump taken in real time
showed the view before (the first run's). Nothing
started in 5 s of the game's time (the item disabled: its state 0x26 on day 1, 0x6 with records)
leaves the dialog by its OK. Observations: `replay` (`played (1020 ms of the game's time, …)`, `not started: …`),
`replay:views` (`35,22,0 → 35,22,1 → …`), `replay:watched` (the views holding a tile of `watch`,
with their dumps; `none`), `replay:options` (the dialog's vtable, the item's state, its ids),
`view:before`, `view:after` (the view's corner before the dialog and after the replay),
`view:size` (MAP_AREA's whole tiles, `18 x 17`). The dumps are the original's screen: look at
them, describe them in the log, never commit them (ADR-0009).

The other reads: `explored:x0,y0..x1,y1[,level][:colour]` a box's tiles row by row (`43,29 no,
44,29 no, …`); a step's `at_opening = ["<observation>", …]` reads them as its first battle opens
(before it is fought; `at_opening:<observation>`, `no battle (or not read)` without one, a
colour named: the battle's step has no hero record then); `battles` every battle of the step
(`1. at 10,50,0: defender 1 Peasant, winner attacker`); `exchange` whom a meeting showed as it
opened (the swap manager's +0x40, +0x44: `E11-6 (left, the visitor) and E11-6b (right)`;
`none`); `army:rows` the step's hero's army before and after it as a table's rows (slot,
creature, count before, count after; a `row:` field); `hero:in_boat` (yes or no: status bit
18). A `key` step (Space: `key = "space"`, a visit again) plays what the key brings by the step's
`answer`, `battle` and `level_up`, as a walk does. A row's branch: `only_if = { at = [x, y] }`
(or `[x, y, level]`) plays the step only while its hero stands there, and a skipped step leaves a
field another step filled (two branches of one row, the one that may lead onto the other's tile
first: E11-8's); `again_if = { marks = "any" }` clicks a second time only when the first click
showed a path. Observed (E11a, three runs): a monolith's, a gate's or a Whirlpool's jump
settles as a walk does (the hero's tile the exit's); the meeting at a gate's exit opens the
exchange, closed unchanged by its close; the replay of day 2 took about one second of the
game's time, its view at five corners (each jump's exit among them), and at a jump the screen
faded the old view out without drawing the exit's (the dumps of `dumps = "every"`): read what
the screen shows from the dumps, not from the view's corner alone.

Since E08 T100b (batch E11b; survey §12): a `key` step's `repeat = { most = <n>, first = <k>,
until = { with = "<hero>" } }` presses the key again and again (at most 60), each press as a
`key` step's (the hero selected, the view centred, what the key brings played by `answer`,
`battle` and `level_up`), read after it rests; with `until` it stops before a press once the
step's hero stands on the named hero's tile (before the first too: no press). Its observations:
`presses` (`60 presses`, `on E11-17's tile after 26 presses`), `presses:<columns>` a table row
per press (`n` the row's number from `first`, `from` and `to` the places, `tile`, `points`,
`army`, `messages`; a `row:` field) and `presses:changed` (the presses that moved the points or
the army or showed something; `none`). A recipe's `[places]` names tiles or boxes (`M1 = [26,
4]`, `W1 = [22, 15, 24, 16]`, a level last): `hero:place` the hero's place (else its tile),
`hero:at` its tile as a cell (`x,y`). `whirlpools` the Whirlpools' list in its order (`16
tiles: 22,15 23,15 …`; game +0x4E77C is the vector, its begin and end at +0x4E780 and +0x4E784,
observed; `h3mem.whirlpools`); `tile:x0,y0..x1,y1[,level]` a box's tiles (word, class, a hero
and what lies under it: `tile_text`), `tile:from` and `tile:here` the step's hero's tile before
and after the step, `tile:hero[<name>]` another hero's tile now; `answers` each question's
record with the answer given; `selected` the current player's selected hero; `target` a walk's
target. A step `walk = "off"` steps onto the hero's first open neighbour (north, east, south,
west, then the diagonals; water for a hero in a boat, land on foot; `h3mem.open_tiles`);
`only_if = { at = [x, y], empty = [x, y] }` (or `occupied = [x, y]`) plays a step only while no
hero (a hero) stands on that tile; a step `look = "<hero>"` (no `hero`) centres the view on that
hero by the minimap, selecting nobody, for its reads (its `before:` ones read before the view
moves) and its `dump`. Observed (E11b, three runs): **the selected hero is lifted off its tile's
record** after its move and at its turn's start (the tile shows what lies under it: after
E11-17b boarded the boat on W2's (18, 24) the tile read class 111, word -1; the landing E11-16
left the tile naming E11-17), while the view still draws it; **a scroll of the view puts it
back** (the minimap click every walk, key and `look` makes: before a `look`'s scroll the tile
named E11-17, after it E11-16 over E11-17). So a read of a selected hero's tile depends on the
harness's last scroll: read it with `before:` in a `look` and again after. The draws of a long
run of presses differ from run to run (the game runs in real time between them), unlike batch
E11a's few. The hot-seat turn's second OK in a townless game is the countdown, ARRAYTXT 128
(`?`: h3lod's tables leave ARRAYTXT out).

**Garrisons and the bonus visitables** (E08 T110, batches E12a and E12b;
`docs/rules/surveys/E08-garrisons-bonuses.md` §12). **A garrison's exchange** is a screen of its
own (`garrison`: `garrison_exchange_create` 0x5D0E00 writes the vtable 0x643890 over
`garrison_dialog_create` 0x5CE830, the army dialog's base; `read`): the army dialog's items (the
garrison's bar `upper:<n>` 115-121, the hero's `lower:<n>` 140-146, OK 30722); a walk plays the
step's `actions` in it and closes it with its OK, and notes each one as it opened, before the
actions (`garrison_dialogs`: `at 8,3: upper 0: 2 Pikemen; lower 0: 10 Archangels`). A bar's
selected slot has the state 0x6, the others 0x2 (observed): `bar:selected` after an action,
`bar:selected:before` before its clicks, `bar:clicks` each click with the slot selected after it
(`upper:0: upper 0 selected, lower:3: upper 0 selected`: a refused take leaves the selection); a
second click on a selected stack opens the creature's window, closed with its OK and noted
(`creature_windows`). An action's `row:<table>` field adds a row (several actions' rows all
kept), a `+<field>` joins. `garrison:x,y[,level][:index|owner|stacks|removable|entrance]` a
garrison's record by its entrance (game +0x4E3AC, 0x40 bytes: `h3mem.garrisons`). A battle's
`anti_magic` (+0x53C4 at its opening: `set (1)`, `clear (0)`). **The spell book in a battle of
two humans:** `battle = { book = "Bless", then = "attack" }` (or `"auto"`; `place = <k>` the
spell's place in the book, default 0) presses the book's key C (its button's: `hero_book_button`
0x59E900 behind both) at each side's first stack's turn: a refusal's message is noted and closed
(an anti-magic garrison's: GENRLTXT 685); an open book (vtable 0x641DCC) has the place clicked
and the spell aimed at the stack's own hex, the cast waited for (a stack's +0x20 while its
animation plays); then Defend; every later stack of a side done defends until both sides had
theirs, then `then` plays the rest. `book:attacker`, `book:defender`: `10 Archangels: the book
opened (0x641dcc); cast made; spell points 20 then 15; on the stack after: Bless (1 round); then
defends` (a stack's spells: `h3mem`'s `spells`, its rounds per spell id at +0x198).

The bonus visitables' reads: `fountain:x,y` a Fountain of Fortune's tile word (`value +2; team
bits none (word 0xfffe401f)`: bits 13 to 16 signed, the team bits 5 to 12), `spring:x,y` a Magic
Spring's entrance (`full (bit 6 set; word 0xffffffe0)`), each the tile's own word, under a hero
standing there (`(under <hero>)`); `hero:bit:<n>` a status bit (+0x105: `set`, `clear`),
`hero:word:<offset>` a u32 of the hero's record (hex, read live: the School of War bits +0x7B).
A step `cast = "View Earth"` (or `{ spell, place }`) opens the selected hero's spell book on the
adventure map (the key C), clicks the place (default 0: the hero's only adventure spell), closes
the spell's view (View Earth's vtable 0x643C54, observed) with Escape: `cast` (`the book opened;
View Earth; the view 0x643c54; spell points 20 then 18`). A step's `hint = [[x, y], ...]` reads
each tile's status bar text in order with the step's hero selected (the mouse parked first, the
text read until two reads 0.3 s apart agree; the view centred by the minimap for a tile out of
it): `hints`, each named by its parts (`57,24: [class 28 name] [XTRAINFO 16] [GENRLTXT 353]`:
the bonus line by its XTRAINFO record, visited 353, not visited 354); over a tile the current
player has not explored the mouse-over shows no hint and the bar keeps its text (batch E12b's
E12-16 before: the Mermaids' entrance), so the read says so. An end-turn step's `to_day
= <n>` ends turns until the recipe's first player's turn of day n (28 days a month). The hero
screen's morale and luck pictures are items 116 and 117 (observed; frame 3 neutral): an action
`right = "morale"` holds the right button on it, `popup:lines` the window's lines each by the
ARRAYTXT or GENRLTXT records that format it (`ARRAYTXT:97`, several `ARRAYTXT:68|93`; `[other: n
characters]`). `dialog:items[:<lo>-<hi>]` and `dialog:boxes[:<lo>-<hi>]` list the topmost
dialog's items (id, state, frame; the box and vtable), a probe for a new screen. A step
`skip_quietly = true` whose `only_if` does not hold records nothing (a row's rare branch). The
scenario list's starting bonus: each row's arrow is clicked until the memory reads Gold (a
player with a town and no hero has no Artifact: Random, Gold, Resource; batch E12b's Blue).

**Casts on the adventure map (E08 T139, batch E15;** `docs/rules/surveys/E08-spells.md` §4, §7,
§8). A step's `cast = "<spell>"` or `cast = { spell, place, button, hover, target, targets,
cancel }` opens the selected hero's spell book by the key C (`button = true`: by a click on the
panel's cast button, the adventure dialog's item 8, its state kept: `cast:button`, `enabled
(state 0x6)`), finds the spell's place by its name among the page's twelve places (the book
dialog's +0x7C + 4k, -1 an empty place; observed: the hero's adventure spells from place 0, a
bookless hero's worn scroll's spell listed too; `place` still forces one) and clicks it; the page
is `cast:listed` (`Dimension Door (place 0)`), a spell not listed closes the book (`cast:place`
`not listed`). Every message of the cast is kept in order (`messages`: a refusal over the book,
GENRLTXT 207, the book then closed; GENRLTXT 339 or 126 after it; 71 after a door onto water), a
spell's view (View Earth's) is closed by Escape, and the step ends once the map shows with the
hero's tile, points and spell points still for 1.5 s (a door's dissolve over). **A target
dialog** (Dimension Door's, vtable 0x63DB9C; Scuttle Boat's 0x63DBD8, kind `target`;
`cast:dialog` `door (0x63db9c)` or `none`): the mouse goes over each `hover` entry in order, then
left-clicks each `targets` entry (`target` one) while the dialog shows; a dialog still open after
them is cancelled (`cancel = "escape"`, the default, or `"right"`; `cast:cancel`). At each point
the harness moves the mouse to the cell beside first (the dialog reads a tile only when the
mouse's cell changes), waits until the adventure manager's +0xEC, +0xF0 hold the point's cell
(x / 32, y / 32), then reads the cursor (the mouse manager's type and frame: the door's **1/41**,
cradvntr.DEF frame 0x29; a refused tile's 1/0), the tile the cell picks (the view's corner plus
the cell) and the accept flag (the window manager's +0x38, 1 a target): `cast:hover:<n>` (`cursor
1/41, picks 17,19 (cell 9,17), accept 1`); `cast:click:<n>` adds whether the dialog stayed open or
closed and the messages after it. An entry is `[x, y]` (the drawn tile's centre), `[x, y, dx,
dy]` or `{ at = [x, y], offset = [dx, dy], record, note }`: the pointer dx, dy pixels from the
drawn tile's top-left corner (tiles are drawn from y 8 + 32 j but picked at y / 32, so a drawn
tile's lower 8 rows pick the row below, A-54: E15-16's `{ at = [17, 18], offset = [16, 28] }` is
y 548 and picks (17, 19)), its `record` and `note` read right after it as an action's (the
dialog's state between two clicks: E15-8's hidden tree). The view is the one the cast centred on
the hero (`adventure_cast_open`: the corner the hero's tile less (9, 8)). The reads around a cast:
`hero:doors`, `hero:fly`, `hero:water_walk` (also `before:`), `hero:scrolls`, `path_order`,
`explored_in:` (the reads table); a tile's `explored:` before a cast is a step of its own (a read
step without a walk).

Since batch E15c (E08 T139a; `batches/E08-batch-15c.toml`): **the boats by name.** A recipe's
`boats = { B1 = [38, 55, 1], … }` names, at the game's start (and at a `new_game`'s), the record in
use on each tile (one, or the batch stops); the records keep their order, so a boat summoned
elsewhere or sunk (in use 0) keeps its name. `boat:<name>` its record, `boat:<name>:<part>` one
field (`tile`, `in_use`, `type`, `facing`, `owner`, `captain`, `aboard`: a table's cell), `boats`
every record with its name (`B1: tile 38,55,1; in use 1; …`; an unnamed one `#<index>`),
`boats:beside` those in use on the step's hero's tile and its eight neighbours (the boat a Summon
Boat brought). **Saves and loads in a batch.** A step `save = "<name>"` (no hero) saves from the
system options (O, then their Save, S: game_save_dialog 0x418160), the field's name cleared and
`<name>` typed, Return; the message after it (GENRLTXT 351) kept and closed (`saved`: `E15c2.GM2
(GENRLTXT:351)`); an earlier run's save of that name is removed from the run's `Games/` first.
A step `load = "<name>"` stops the game, starts it again (the map stays in `Maps/`) and loads the
save by the main menu's Load Game (645, 192), Multiplayer (649, 180; the load menu's probes are
the shell's, `shell/menus.screens.toml`), Hot Seat with the recipe's `players`, the list's Load
(497, 553); the run's `Games/` must hold that save alone (the list's selection is not read). The
loaded day and current player must be the save's; `loaded` says whether the boats' records are
the save's (`E15c2.GM2; the boats' records as saved: yes`). A save from a hot seat of two humans
is `<name>.GM2`; the load list showed it selected, the turn's dialog (`turn_dialog`) after it.
Both steps take `record` and `note` as an end-turn step's (`boats`, `boat:<name>`, `date`).
Observed (E15c, two runs): Scuttle Boat's target dialog is the vtable 0x63DBD8 (`cast:dialog`
`scuttle (0x63dbd8)`), played as the door's: its cursor over an empty boat, seen or not, is
type 1 frame 42 (cradvntr.DEF 0x2A) with the accept flag 1, over an occupied boat or a tree type
1 frame 0 with 0; a click on a refused tile leaves the dialog open, a click on a boat closes it.
The map area's last column (cell 18, x 576 to 599) is reached by an offset from the column before
it (`{ at = [20, 12], offset = [38, 16] }`: x 590); `tile_point` reaches 18 columns. A hero with
the Admiral's Hat finds Summon Boat and Scuttle Boat on its book's page besides its own spells
(`cast:listed`); a book of two to four spells lists them from place 0, and the lookup by name
found each.

Observed (E12a and E12b, two runs each): the garrison's dialog opens on the entrance only (a walk
through an own garrison opens none); the hero screen opens on a click on the selected hero's own
tile (a Magic Well's or the Idol's: the hero **stands on** them after the visit, unlike the
Buoy, the Mermaids and the Sirens at sea, visited from the neighbouring water tile), so a visit
again there is Space.

**Creature banks** (E08 T120, batch E13; `docs/rules/surveys/E08-banks.md` §11). `bank:x,y[,level]`
a creature bank's record by its entrance (game +0x4E3DC, 0x6C bytes: `h3mem.bank`, the index the
entrance word's bits 13-24; under a hero standing there, the word under it): `record 4; guards
0: 4 Cyclopes, ...; resources 4 wood, ..., 0 gold; creature none; artifacts none; visited red,
looted no (word 0xfc00803f)`, or one part (`:index`, `:guards`, `:resources`, `:creature`,
`:artifacts` with each class from the artifact setup record's +0xC, `:bits`, `:word`).
`hero:backpack:classes` and `hero:artifacts:classes` add the classes. **The draws:** a recipe's
`[[require]]` `{ any = [[x, y], ...], bank = { gold = <n> | relics_below = <n> } }` starts the
game again until one of the banks meets it, and `starts = <n>` plays the n-th start whatever its
draws (`starts`: how many, each one's misses); a step's `walk = "pick"` with `pick = { among =
[[x, y], ...], bank = {...} }` walks to the first bank that meets it, else the first (`pick`).
**A visit's order:** `order` every dialog of the step as it came (`question ADVEVENT:32 (yes);
battle (the hero on 14,8); level-up (E13-2, level 2); message ADVEVENT:34; army dialog (the title
GENRLTXT:36 (Angels); upper 0: 4; lower 0: 10 Archangels, ...)`), `order:rows` as table rows;
`questions:at` the hero's tile and points as each question showed. An army dialog's bars are no
portraits' frames: its upper creature is the title's, the lower the hero's slots. **A battle's
opening:** `opening:cover[:<side>]` every hex each stack covers (`slot 0: 40 Griffins 14-15`),
`opening:cover_rows:<side>` as rows (slot, creature, count, hexes), `opening:machines` the war
machines on the field (`none`), `opening:shots` each shooter's shots (battle stack +0xD8). **The
plan `{ shoot = "<creature>", then = "auto" | "retreat" }`:** every other attacking stack
defends until the shooter's first turn; then its shots, the defender's stacks by slot, a shot
at the nearest enemy (the cursor's shot frames 3 and 15; with an enemy beside it a melee
strike), and once another stack's turn came the shots again (they drop after the shot's
animation, unless the Ammo Cart: stack_shot 0x43FA03; the first run read them during it); with
`retreat` the next turn reads the defender's stacks (`shoot:before_retreat`) and retreats.
`shoot[:shots_before|shots_after|action|before|after|before_retreat]`. A bank's hint names its
parts (`[CRBANKS row 2 name] ([GENRLTXT 203] [ARRAYTXT 185] [GENRLTXT 44])`: the kind, "Guarded
by", the size word, "creatures" or a creature's plural). `only_if`'s `points_at_least = <n>`
plays a step only with that many points left.

**Markets** (E08 T129a, batch E14; `docs/rules/surveys/E08-trades.md` §3 to §7). **The trade
window** is a screen (`market`): one dialog per screen, known by its vtable (`h3mem.MARKET_SCREENS`:
0x6439F8 resources for resources, 0x643A34 the transfer, 0x643A70 artifacts bought, 0x643AE8
creatures sold; the town's artifacts sold not seen), every screen's state in the same globals
(`h3mem.MARKET_GLOBALS`, read in the procedures: the pair given and wanted, the rate and its
direction, the slider's most and amount). A walk onto a market (or a `key = "space"` on its
entrance) notes it in `order` (`trade window (screen 4, creatures sold; kind 3, a Freelancer's
Guild)`), reads it as it opens, plays the step's `actions` there and closes it with its OK
(30722): `click` its items by name (`slot:<n>` the hero's slot 139-145, `give:<resource>` and
`pay:<resource>` 28-34, `want:<resource>` 63-69, `entry:<n>` a Black Market's entry 63-69,
`player:<colour>` the transfer's recipient 70-76 by its flag, `trade` 5, `max` 7, the screens'
buttons `resources` 16, `transfer` 17, `artifacts` 18, `creatures` 20, each waited for), `amount =
<n>` its slider (item 6, an end clicked until the amount global reads n). `market` reads it now
(in an action's record: after the action): `screen 4 (creatures sold); kind 3 (a Freelancer's
Guild); count 5; pair slot 0 (10 Pixies) for gold; rate 1 Pixie for 17 gold; most 10; amount 0`,
or one part (`:screen`, `:kind`, `:count`, `:pair`, `:rate` (one given for so many wanted, or so
many given for one), `:most`, `:amount`, `:slider` (whether it counts the given or the wanted),
`:recipients` (`blue`), `:entries` (the seven for sale, `empty` a sold one), `:buttons` (the
screens' buttons shown and Trade's state)); `market:opening[:<part>]` as the step's window opened,
`market:after[:<part>]` as its actions left it, `market:at` the hero's tile and points then
(`5,8 with 1360 points`), `markets` each window's screen and kind. The globals keep their values
after a trade (the pair -1) and after the window closes (the screen 0x7802): read them only while
a window shows. **A Black Market's record** by its entrance: `black_market:x,y[,level][:<part>]`
(game +0x1F680's vector, seven ids each, the object's word its index; under a hero standing there
the word under it): `record 0; Centaurs Axe (treasure), ...; word 0x00000000`, parts `index`,
`artifacts`, `classes` (`3 treasures, 3 minors, 1 major`), `word`; `black_markets` how many
records. `hero:backpack_last` the backpack's last entry. A wide table's cell in a record is
`<row> | <column>` (E08 T37a) and E09 T34's `<encounter>|<field>` names another encounter only with
no space before its `|` (since E08 T129a: the encounter's prefix had taken every cell key, the
harness check's included), so `E14-4|M1, day 29 | the seven` is E14-4's cell too. Observed (batch E14): the guild's window opens on screen 4 with no screens' buttons, a
Black Market's on 2 with none, a Trading Post's on 0 with the transfer's (17), the transfer's
screen with 16 back; Trade, Max and the slider read 0xE (disabled) until a pair is chosen; Space
on the entrance opens the window again on its first screen.

**The Altar and the Hill Fort** (E08 T129b, batch E14; `docs/rules/surveys/E08-trades.md` §12 to
§14; the layouts `docs/exe/structs.toml` `altar_dialog`, `hill_fort_dialog`). **The Altar of
Sacrifice's dialog** is a screen (`altar`, `h3mem.ALTAR_VTABLE`; both its screens one dialog): a
walk onto an Altar (or a `key = "space"` on it) notes it in `order` (`Altar's dialog (the
artifacts' screen; allowed artifacts, creatures)`), reads it as it opens, plays the step's
`actions` there and closes it with Done (every taken artifact returned). Its items by name:
`worn:<position or artifact>` (102 + 2 x position), `backpack:<place or artifact>` (139-143, the
five shown), `backpack left`, `backpack right`, `place:<n>` (the altar's 22, 147 + 2 x n; a click
with an artifact held puts it there), `from backpack` (192), `all` (the screen's own: 193 or
250), `creatures` (194), `artifacts` (251), `slot:<n>` (the army's, 203 + 3 x n: selects it),
`max` (249), `sacrifice` (256), `done` (257); `amount = <n>` the selected slot's amount by the
slider (248). `altar` reads it now: `the artifacts' screen (allowed artifacts, creatures; the
creatures' button enabled); total 1050; lacking 1000; on the altar 0: Mystic Orb of Mana (from the
backpack, 1050); held none; Sacrifice enabled` (the creatures' screen: `amounts 0: 3, 1: 1;
selected 1 (most 1)`), or one part (`:screen`, `:allowed`, `:other` (the other screen's button),
`:total`, `:lacking` (as the dialog's text shows it), `:places`, `:held` (the cursor's
artifact), `:amounts`, `:selected`, `:most` (the slider's ticks less one), `:sacrifice`,
`:buttons`); `altar:opening[:<part>]`, `altar:after[:<part>]`, `altar:at` as `market`'s.
**A level-up an action brings** (a sacrifice's: E14-17) is passed as the step's `level_up` (or the
action's) says, recorded as a walk's (`level_up_dialogs`) with the dialog under it (`order`:
`level-up (E14-17, level 2) over the altar dialog`, the level-up's +0xC), the screen dumped beside
the batch's output (`level-up-<hero>-<level>.xwd`), then closed by its own OK (item 30722: the
Altar's Done looks the same to `find_button`); an action's `order` lists its messages, questions
and level-ups in order. **The Hill Fort's dialog** is a screen (`hill_fort`,
`h3mem.HILL_FORT_VTABLE`): items `row:<slot>` (261 + slot), `all` (204), `ok` (30722, its close);
`hill_fort` reads it: `rows 0: 20 Pikemen: 0 (shown GENRLTXT:345), state 1, affordable; ...; the
whole 2243 gold, 2 gems, state 1, affordable`, or one part (`:rows`, `:row:<slot>[:stack|price|
state]`, `:whole`, `:buttons`); `hill_fort:opening`, `:after`, `:at` likewise. **The hire
dialog's creatures** (a War Machine Factory's three): `creature:<n>` (the n-th portrait's frame,
538 + n) selects one (not clicked when it is the one selected: a second click opens the
creature's window); `hire:creature`, `hire:cost` and `hire:available` (the Available count its
text item 521 shows) read it. A `key` step plays its `actions` in a screen the key opens (the
factory's hire dialog after Space). Observed (batch E14): an Altar opens on its artifacts' screen
when it offers it, the other screen's button disabled (state 0x26) when not offered; the buttons a
screen does not show read 0x0; Sacrifice, the backpack's button and all read disabled with
nothing to give; the Hill Fort's row buttons read enabled whatever the row's state (an empty
slot's disabled).

**Taverns and the Thieves' Guild** (E09 T34, batch TWN-4; `docs/rules/surveys/E09-tavern.md` §2
to §6, §13). **The offers:** `offers:<colour>` a player's two (player +0x28, +0x2C: `slot 0:
Christian (Knight), slot 1: empty`), `offer:<colour>:<slot>[:<detail>]` the hero record in a slot
(records are by type, game +0x21620 + 0x492 x type), by default as `hero[<name>]:offer` gives any
hero's: `Kalt (Planeswalker, type 135): 1 Pixie; points 1500 of 1500; spell points 20; artifacts
worn 0, backpack 0; returning` (the worn count leaves out the war machines and the spell book;
`returning` the status bit 17 of +0x105); `hero[<name>]:class`, `:returning`, `:owner` (`none`
for a hero out of the game: its record keeps everything). `pool:<name>` the hero's type's pool
state (game +0x4DF18: `free`, `reserved` 0x40, `a prisoner's` 0x41, a colour), `pool` the states'
counts; `heroes:<colour>` the player's heroes on the map (player +0x1: a garrison hero is off
the list). **The draws:** xdd.dll logs `tavern_class` and `tavern_type` (tavern_hero_draw's
random_between(1, the class weights' total) and (1, the class's free types)) and `leave_slot`
(hero_leave_game's random_between(0, 1)) with their ranges, `name value low high` in `draws`:
read as `tavern_class 37 of 1-94`; `start_draws[:<prefix>]` the draws before the batch's first
step (the game's start: the taverns' first fill). **The tavern dialog** (vtable 0x643980;
tavern_dialog 0x5D7EC0, read live under Wine): a town screen's action `tavern = true` clicks its
Tavern (building 5, or the Castle's Brotherhood 22 over it); there `click = ["offer:0"]` (the
portraits 5 and 6) selects an offer, `["recruit"]` (12) hires, `["guild"]` (11) opens the Thieves'
Guild, `["close"]` (30720) closes it; `tavern` reads it (`offers shown 0, 1; selected 0 (framed
0); Recruit enabled (state 0x6)`), `tavern:recruit` the button (`disabled (state 0x2e)`: bit 0x8
or 0x20), and an action `hover = "recruit"` puts the mouse on it until the status line (item 14)
changes, its record `hovered` (`GENRLTXT:n`, never the text). **The Thieves' Guild** (vtable
0x643764, 800 x 600): `guild` reads it (`9 rows: towns: 1st red, 2nd blue; ...; obelisks: 1st
blue+red; parts: red: hero TWN-4-7s (type 0), skills 5 5 1 1, tactic GENRLTXT:500, creature
Archangel; blue: ...`; `guild:rows`, `guild:parts`): each flag (itgflags.def, id 65535, frame its
colour) at x 253 + 66 x place + an offset, y 41 + 32 x row; per column c (its colour at the
window's +0x60) the best hero's portrait 750 + c (its small portrait's name, the hero info
table's +0x30, gives the type), the four primary skills' texts 1 + c, 10 + c, 20 + c, 30 + c, the
tactic a text at (251 + 66 x c, 452) and the best creature 850 + c (twcrport.def, frame the
creature + 2); a part not shown has no item. A walk that opens the window (the Den of Thieves,
after its message ADVEVENT 142) reads it (`guilds`; `guild` reads the step's last) and closes it
(30720). **Without a hero:** a step `town = [x, y]` opens the current player's town from the
town list (selected, then its row clicked again), plays its `actions` on the town screen and
closes what they left open (the guild, the tavern, a building's dialog, the hall) and the
screen; `town:x,y:visitor:<detail>` and `:garrison_hero:<detail>` read that hero
(`hero[<name>]:`'s details: a hired hero's `offer`, `tile`, `spells`), `:guild_spells` the
spells the guild shows (+0x44, six a level, +0xBC of each). **The guild by level** (E09 T44,
batch TWN-5; survey `docs/rules/surveys/E09-guild.md` §3): `town:x,y:guild` reads each level's
count and its drawn slots, the shown first (`level 1 shows 5: Magic Arrow, Haste, … | spare
Bless; …`: 6, 5, 4, 3, 2 slots a level, `guild_spell_slots[L] + 1`; the record's six past them
hold other data; `empty` a slot of −1, as a Castle's level 5), `:guild_level` (+0x14) and
`:week_flag` (the Mana Vortex's week, +0x33); `:standing` the hero on the entrance by the heroes'
tiles (its name; `:standing:<detail>` a detail), which reads where the visitor field gives −1
(its hero selected). A message an opening of the town screen brings (the Mana Vortex's, GENRLTXT
580) comes over the screen a moment after it shows (observed under Wine): a walk and a `town`
step wait for the screen to settle, record it (`messages`) and click its OK before the actions.
`hall = true` hovers the hall building's box (its centre, then a grid 8 pixels apart from the
middle out) until the status line names the hall (BLDGNEUT.TXT's names), then clicks there: a
Tower with Mage Guild 5 draws the guild over the hall's centre. **A step's writes before it plays:**
`resources = { <colour> = [wood, mercury, ore, sulfur, crystal, gems, gold] }`, `mana = {
"<hero>" = <n> }` (spell points), `narrow_pool = true | ["<hero>", ...]` (every free type of the
pool marked reserved but the named heroes' types: a map that allows no other type). The hero
screen's `click = ["dismiss"]` (129) asks GENRLTXT 23; `answer = "yes"` dismisses. A record's
field `<encounter>|<field>` fills another encounter's field (one step's reads for two rows).

**Players, eliminations and the game's end** (E10 T5a, batch GAM-1; `docs/rules/surveys/E10-teams.md`
§2 to §6). `player:<colour>[:<part>]` reads a player's standing (`heroes 1; towns 0; days 7; out 0;
human 1`: the heroes on the map +0x1, the towns +0x3E, the days without a town +0x3D, -1 with a
town, out of the game game +0x1F636 + colour, the human flag +0xE2; a part one number),
`current` the current player, `game:ended` the scenario's end flag 0x6972B8 with its result
0x699510 (`yes (result 1)`, `no`), `offer:<colour>:<slot>:pool` an offered type's pool state. An
end-turn step keeps the boxes before the next human's turn (`end_messages`,
`end_message_pictures`: the turn's end's GENRLTXT 7, a computer's turn's boxes) apart from the new
turn's (`messages`); with one human left End Turn comes back to it the next day with the
computer's turn played inside (its colour never current), so the wait also ends at the date's
change; a battle a computer's hero opens against a human side during the step is played by its
`battle` (auto combat; recorded as a walk's battles: `opening:sides`, `stacks:start`), one without
a plan stops the batch. `only_if = { current = "<colour>" }` ends the turn only while that colour
plays (else `not played`). A walk whose check ends the scenario passes the boxes (GENRLTXT 6, 96,
660) and, 3 s after the map gave way to the won or lost screen with the flag set, ends the step
(`ended`: `result 1 (the display: <out>/ended.xwd)`): the recipe's last step. `h3lod.identify`
names ARRAYTXT records too (the days' boxes ArrayTxt 128 and 129, `%s, you only have %d days
left…`). Town Portal's town list (vtable 0x642E30, `town_gate_dialog_create` 0x5C1AB0), which a
`cast` takes for a spell's view and closes with Escape (no cast), is read first: `cast:town_gate`
its texts labelled (`[TOWNNAME:9] / [GENRLTXT:687] / [SPTRAITS:14]`: one town), `cast:town_gate_items`
its items' ids, the screen dumped (`town-gate.xwd`). A hero's popup draws its army's counts
outside its text items: a step's `popup_dump = "<name>"` dumps the screen while the window shows.
Since E12 T10 (batch MOB-1d) `popup:army` its shown stacks (`2011: Angel; 2012: Angel`: the
cprsmall.def pictures, frame the creature + 2; Disguise's types) and `popup:lines` its lines
(its counts, skills and spell points are text items: a line of digits is kept as it is).
Observed (GAM-1a to -1e): the hot seat's turn box is GENRLTXT 14 (`%s's turn.`, the player's
crest), before the days' box; a capture opens the new owner's town screen; a human eliminated in
its own turn keeps its map until End Turn; the computer's siege comes with GENRLTXT 48 (`%s's %s
is under attack!`) first.

**The goals' moments** (E10 T11, batch GAM-2; survey `docs/rules/surveys/E10-conditions.md` §1.3,
§8). An End Turn, a new turn's boxes (`dismiss`) and a `town` step (no hero) end on the won or lost
screen as a walk does (`scenario_over`: the end flag 0x6972B8 set and the map gone for
`ENDED_QUIET` s): `ended` reads `result 1 (the display: <out>/ended.xwd)`, the boxes before it in
`end_messages` (End Turn) or `messages`; once the flag is set only a message box's OK is clicked,
never the shell's screens'. The steps after the end, up to a `new_game` step, are not played:
their fields read `not played: the scenario ended` (`ENDED_SKIP`), so a recipe plays every
reading's road and the one the game took shows where it ended. A `[[require]]` may name a
monster's aggression, `{ monster = [x, y], aggression = [lowest, highest], what = "…" }`
(`aggression_meets`): the map starts again until the draw at its load lies in the range (batch
GAM-2c: 5 to 7, the join for gold's window; run 2 took three starts). A step's `+` field joins
its actions' same field (read in a window, then after the screen closed) instead of replacing it.
Observed (GAM-2a to -2e): a garrison hero is off its player's hero list (`heroes:red` `0`,
`player:red` `heroes 0`); the goals' boxes: the creatures GENRLTXT 277 and the resources 279 at the
turn's end, the mines 291 (after the Lighthouse's ADVEVENT 69), the monster 287 (after the join
for gold's ADVEVENT 89+90, or the flight's 91), the transport 293 at the town's entry (no town
screen); a `new_game` after a won screen starts the map anew.

**The conditions, the scenario's information and the score** (E10 T11, batch GAM-2f to -2l;
survey `docs/rules/surveys/E10-conditions.md` §1.2, §3). A recipe with one player's name
(`players = ["Red"]`) plays a single scenario (`single_scenario`: New Game, Single Scenario, the
difficulty, Red's bonus Gold, Begin; Red human, the other colours the computer's; the hot seat's
OK waits for two names); a `new_game` step's own `players`, `difficulty` or `gold` start that
game so (GAM-2i: game 1 hot seat, game 2 single). `game:conditions` reads the conditions as the
game holds them (game +0x1F89C to +0x1F90C: `victory 5 (standard 1, computers 0, hero GAM-2-3b);
met by red; loss 1 (hero GAM-2-5); loss met no`, 255 the standard alone or no loss);
`game:grail` the Grail's place (+0x1F690 column, +0x1F692 row, +0x1F694 level, +0x1F696
present), `grail_finder` 0x69950C and the conquest flag 0x69951C (`at 12,17,0 (present 1); finder
red; conquest 1`). A writer's map holds no Grail (-1, -1, 255, present 0); a step's `grail = [x,
y]` writes its place (the dig compares the tile with those fields and needs the present byte;
the byte +0x1F695 between them is not the flag), and a `key = "d"` step digs (hero_dig 0x40EC90,
the hero not moved today). An `info = "<name>"` step (no hero) presses I: the scenario's
information (vtable 0x641710), its conditions' marks (`info:marks`: `scnrvict.def` frame the
goal's code, 11 the standard alone; `scnrloss.def` frame 3 none), its texts labelled
(`info:texts`: GENRLTXT 230 the hero's goal, 234 "also", 235 the standard victory, 228 the
standard loss; the map's name and description `[other: n characters]`), the screen dumped
(`<out>/<name>.xwd`), closed by Enter. A `score = "<name>"` step, played only after the won
screen, dumps the score screen (`<out>/<name>.xwd`: its five values are drawn, an agent looks
at it), clicks it away, types the step's `name` (default Red) into the new high score's dialog
(vtable 0x63EBBC) and reads the entry the game made (`score`: `score 285; days 22`, from the
manager 0x6993CC's scenarios' table, the row high_score_newest 0x67F1F8; the entry also goes
into the run directory's `Data/HiScore.dat`, which later runs load: delete it after the runs). `walk = "hero:<name>"` walks onto that hero's tile as
it stands when the step comes. Observed (GAM-2f to -2l): the score screen follows the won screen
in a single scenario and in hot seat alike; a hot seat's battle between two humans stopped auto
combat (`auto combat does not start`: play such rows as a single scenario); the dig's boxes read
`GENRLTXT:16` (identify's `%s the %s`): they are GENRLTXT 59 with the artifact's name, then its
description; the Grail's question at the hall GENRLTXT 598; a conquest's boxes GENRLTXT 6 (the
last enemy vanquished), then 660; a computer without a town is out at its eighth day's start
(GENRLTXT 9, then 660).

**The starting options and shipped maps** (E10 T16, batch GAM-3; survey
`docs/rules/surveys/E10-bonus.md` §1, §6). A recipe's `start` (the spec's `[[map.start]]` when the
recipe names none: `colour`, `bonus` "artifact", "gold", "resource" or "random", `handicap`
"none", "mild" or "severe") is pressed in the advanced options after the difficulty
(`h3drive.choose_starts`, generalising `gold_bonus`, whose behaviour stays): a colour's row is its
place among the colours that play in the selected map (the selected record's players block, the
handicap 0 of each: `h3mem.scenario_selected`), its bonus's right arrow clicked until its record
reads the bonus (at most four: the arrows skip Artifact without a hero and Resource under a Random
town), the handicap's caption button (`[scenario.advanced]` `handicap`, id 207; enabled in the hot
seat only) until it reads the handicap; each click must change that colour's record alone (a
colour's record: the human record holding it, else its computer record; `h3mem.scenario_records`)
and every choice is checked at the end, the records kept for `start:chosen`; once begun the
handicaps are checked in game +0x1F6A8. `pick = [{ map = "<file>", start = [...] }, …]` selects
maps in the scenario list in turn (`h3drive.select_map`: Show Available Scenarios, the rows clicked
from the first until the selected record's name or file is the map's, then the advanced options),
each with its own `start` pressed: GAM-3c chose Artifact on Arrogance, then selected Rebellion. A
recipe with `maps = ["<file>", …]` and no `spec` plays shipped maps (copied from
`original-data/install/Maps` into the run's `Maps/` together; their first boxes clicked away), its
template the recipe's own (`title`, `instructions`, `[[encounter]]` with `id`, `title`,
`questions`, `procedure`, `record` fields; `shipped_template`). A `read = true` step clicks
nothing, its records as an end-turn step's (a colour without a hero). The reads: `start:chosen`
(`Rebellion (Rebellion.h3m): red bonus artifact, handicap none; …`), `start:<colour>` (`bonus
gold (1); handicap mild (1); faction 0; first hero Orrin`: game +0x1F864 the drawn bonus, +0x1F6A8
the handicap, +0x1F6B0 the faction, +0x1F844 the first hero) or one part (`:bonus`, `:handicap`,
`:faction`, `:first_hero`), `resources:<colour>` (the treasury read live), `hero_list:<colour>`
(player +0x8 by name, in its order) and, as before, `income:<colour>` (player +0x108). Field
labels hold no colon before their end (`compare` keys a field by its text up to the first colon):
`day 1, Red's start`, not `day 1: Red's start`.

**The town's trades** (E09 T54, batch TWN-6; survey `docs/rules/surveys/E09-trades.md` §2 to
§6). A town screen's `building = <id>` clicks where the status line (item 151) names the
building (its faction's names; the centre, then a grid 8 pixels apart from the middle out: the
click goes by the screen's word map) and waits for what `opens` names: `hire` (the default),
`market`, `message` (recorded, `messages`, its OK clicked), `boat`, `university` or `nothing` (the
town screen still there 1.5 s later); another screen stops the batch. `pixel = [x, y]` clicks one
pixel once the status line changed over it (the Fortress's dock at (233, 341), the one pixel of
the Shipyard the ship leaves), the same `opens`. **The trade window's screen 3** (the artifacts
sold, vtable 0x643AAC): `sell` its button 19, `position:<n>` its place n (the frame 107 + n over
the picture 84 + n, its frame the artifact drawn: 0 to 17 the worn positions, 18 to 22 the
backpack's five places), `backpack left` 130 and `backpack right` 131; `market:places` the five
places as drawn (`18: Titan's Gladius, …`, `empty`), `market:offset` the backpack offset 0x6AAA70
(u8); a place's pair and rate name the artifact drawn there. `stock` the Artifact Merchants'
seven (game +0x1F664: `Badge of Courage (treasure), …`, `empty` a bought entry), `stock:classes`
their classes counted, `town:x,y:spot` the boat spot (+0x8, +0x9: `9,11`; `none` for 0xFF). **The
Magic University** (vtable 0x643BD8, `university_dialog` 0x5EF500; its purchase box the same
dialog, kind `university_buy` while the box's background, item 117, shows): slot k (0 to 3: Fire,
Air, Water, Earth Magic) is the skill's picture 104 + 3k (secskill.def, frame 3 x skill + 3), the
banners under its name and its `Basic` 105 + 3k, 106 + 3k (frame 1 green, learnable; 0 gold),
close 116, the status line 126; the box: the name 118, the picture 119, `Basic` 120, the tuition
121 (GENRLTXT 609), the gold 122, 123, buy 124 (hovered GENRLTXT 610), cancel 125 (258).
`click = ["slot:fire"]` (`air`, `water`, `earth`: the slot whose picture shows it; `slot:<n>`),
`["buy"]`, `["cancel"]`, `["close"]`; `university` reads the four in an action's record, each
slot's status line hovered (`Fire Magic: learnable (GENRLTXT:608; banner 1)`: 605 known, 606
cannot learn, 607 no more skills, 608 learnable), `university:buy` the buy button (`enabled
(state 0x6)`, `disabled (state 0x26)`), `hover = "slot:air"` one slot's record. The walk and a
`town` step close a trade window by its OK, a boat dialog by its Cancel, the purchase box by its
cancel, the University by its close. Observed under Wine (batch TWN-6): the right arrow 131 moves
the offset from 0 to 1, as the hero screen's; below 2 000 gold buy reads 0x26 and a press does
nothing; a purchase or a cancel hides the box and the slots read again; the town's Shipyard
shows the ship's build before it takes the price, so a `build` in its boat dialog waits for the
treasury to change (at most 8 s, `BOAT_PAYMENT`) before the reads.

**The town's upgrade and the Kingdom Overview** (E09 T64, batch TWN-7; survey
`docs/rules/surveys/E09-hero-buildings.md` §2 to §8). Read live under Wine: the town screen's
upper bar (the garrison's) holds its stacks' pictures 101 to 107 (their counts 108 to 114,
selection frames 115 to 121), the lower (the visitor's) 126 to 132 (133 to 139, 140 to 146);
`click = ["visitor:0", "visitor:0"]` (or `garrison:<n>`) clicks a stack twice, each click once the
hover ran over it (the status line changed: the click acts in the mode the hover set), which
opens its creature dialog (vtable 0x643C14); `shown:garrison`, `shown:visitor` the counts the bars
show. The dialog's `upgrade` (300) and `dismiss` (30723); a creature dialog left open is closed by
its OK. `screen = "kingdom"` (a step without a hero) opens the Kingdom Overview (vtable 0x640320,
`kingdom_overview_proc` 0x521960 in its slot 9; the adventure dialog's item 3), plays the step's
`actions` there and closes it (30720): `towns` (196) its towns page (`heroes` 195), whose row k (0
to 3: the current player's town list in order) has its items from 200 (k + 1): the garrison's
stacks + 5 to + 11 (counts + 12 to + 18), the visitor's portrait + 48 and stacks + 54 to + 60
(counts + 61 to + 67); `garrison:<x>,<y>:<n>`, `visitor:<x>,<y>:<n>` a town's stack by its
entrance (one left click: its creature dialog). The reads: `creature:dismiss` (as
`creature:upgrade`; `no button`), `creature:offered` (the dialog's stack and the creature its
Upgrade offers, +0x60, +0x64, +0x90 with the u8 +0x94: `2 Angels; offers Archangel`, `…; offers
none`), `question_pictures` (each question an action answered with its pictures: `GENRLTXT:208: 4
gems, 4000 gold`), `item:<id>` (the topmost dialog's item as a button: the hero screen's Dismiss
`item:129`), `message_gains` (each message with what changed in the current player's heroes,
every hero record it owns, the garrison's too: primary skills, points left and the day's points,
since the step's start or the last message, a hero it newly owns as `new` with its primary skills;
then `after: …`, a change after the last message: `GENRLTXT:582 (TWN-7-1b knowledge 1 to 2)`). A
step's `marks = { "<hero>" = [<town index>, …] }` writes a hero's marks of the towns (+0x121)
before the step ([] clears them: TWN-7-1's unmarked garrison hero and visitor). A template's field
whose label an earlier field of its section has is filled by `<label>#<n>`, as a table's row. A
tavern's Recruit is given 3 s to close the tavern dialog before the next action. Observed under
Wine (batch TWN-7): the hero screen's Dismiss is disabled (state 0xe) for a hero on a town's
entrance; a click on a tile not explored makes no path (a walk into the shroud goes in legs); after
a won siege the hero stands on the tile it attacked from, not the entrance, and is not the
town's visitor; the player's list of heroes (+0x8) leaves the garrison heroes out.

**Town Portal's list and the Castle Gate** (E09 T75, batch TWN-8a; survey
`docs/rules/surveys/E09-travel-grail.md` §2, §3). The town list of both (vtable 0x642E30,
`town_gate_dialog_create` 0x5C1AB0) is the screen kind `gate` (`h3mem.Mem.town_gate`: the game
towns' indices it lists, an i32 vector +0x64 to +0x68 in the caller's order, the scroll +0x70, the
selected entry +0x74, -1 at the start); its items `row:<n>` (4 to 12, the rows shown from the
top), `ok` (0x7802, disabled until a row is selected) and `cancel` (0x7801). A cast's `town`
(`cast = { spell = "Town Portal", town = "S" }`: a name of the recipe's `[places]` or `[x, y(,
level)]`; `"cancel"`) clicks that town's row (its entry less the scroll; the selection read
back), keeps the OK's state and clicks OK (`gate_choose`); without it the list is kept and closed
by Escape as before (`cast:view` still `0x642e30`). On the town screen an action `gate = <town> |
"cancel"` clicks the Castle Gate (building 22, where the status line names it), keeps what opened
(the list, or a message, its OK clicked: GENRLTXT 127 without a visitor), plays the list the same
way, then awaits the screen rebuilt for the chosen town (the town manager's +0x38) and passes the
arrival's messages (the destination's buildings: the Order of Fire's GENRLTXT 583); a list left
open is cancelled before the screen closes. The reads: `gate` (the step's or action's list: `the
list: B1 (town 5); cancelled`), `gate:opened`, `gate:list`, `gate:chosen`, `gate:ok`,
`gate:screen` (the screen's town before and after: `I1 (town 3) to I2 (town 4)`); `screen:town`
(the town screen's town, live; `(on top: map)` when another shows: the last screen's);
`towns:list` (every town in the game's order: `0 TB (46,34) blue, visitor none; …; 8 U (12,24,1)
red, visitor TWN-8-3b`, a hero on an entrance whose visitor reads none added, `none (TWN-8-3 on
the entrance)`); `hero:travel` (`tile 46,34,0; points 1700, the day's maximum 2000; spell points
34`). A town is named by the recipe's place (`TR (town 1)`), else by its entrance. Observed under
Wine (TWN-8a, two runs): a row's one click selects it and enables OK (state 0x6); the Castle
Gate's choice moves the visitor, rebuilds the screen for the destination and shows its Order of
Fire's message at once; an ally's town screen opens on a walk and its Castle Gate lists the
screen player's own gated towns; Red's town list opens Red's town whose visitor is Blue's hero.

**The Obelisks and the puzzle map** (E09 T75, batch TWN-8b; survey
`docs/rules/surveys/E09-travel-grail.md` §4, §5; read in the code). A human's first Obelisk visit
shows ADVEVENT 96, then the puzzle window (`puzzle_map_show` 0x41A7F0: the dialog
`puzzle_dialog_construct` 0x52C1E0, vtable 0x640600, kind `puzzle`); a walk waits for it after
that message's OK (its pieces are drawn and dissolved before it is the topmost dialog: its OK is
not clicked as a message's), reads it as it shows (`puzzles`) and closes it by its OK (30722;
Enter). A hero step's `puzzle = true` opens it on purpose (the Adventure Options, the map's item
9, then its Puzzle Map, item 2: AdvPuz.def), reads and closes it. The reads: `obelisks` (the
count, game +0x4E3E8, then each map Obelisk by its index, its entrance tile's word, with its
mark's colours, game +0x4E3E9 + index, a bit per colour: `count 5; 0 (8,10): red; 1 (11,10): none;
…`; a non-zero mark beyond the map's obelisks as `index 7 (no obelisk): red`), `obelisks:count`,
`obelisks:marks`, `obelisks:visited[:<colour>]` (how many marks hold the colour's bit, of the
count: `2 of 5`; the current player's by default), `game:factions` (each colour's faction at the
setup, game +0x1F6B0, an i32 a colour: `red castle (0), blue castle (0); the others -1`),
`puzzle` (the step's last window: the viewer, the current player in the hot seat; the dialog's
faction +0x128; the uncovered ranks, `puzzle_shown_mask` 0x6976E8, a `std::bitset<48>` of two
u32, rank r the bit r & 31 of the u32 r >> 5, set = uncovered; and their pieces by rank,
`puzzle_piece_order` 0x681F64, 9 factions × 48 i16, the piece at faction × 48 + rank: `red,
castle (0): 3 pieces; ranks 0, 3, 34; pieces 47, 44, 13`), its parts
`puzzle:count`, `:ranks`, `:pieces`, `:viewer`, `:faction`, `:bonus` (the viewer's player record
+0x38) and `:visited`, `puzzles` (every window of the step: `1 window: 6 pieces`, `none`),
`puzzle_mask` (the mask live: the last view's, of whichever colour) and `puzzle_bonus[:<colour>]`.
The Grail's place is `game:grail`, the messages `order` or `messages` (ADVEVENT 96 a first visit,
97 a repeat). Observed under Wine (batch TWN-8b): the obelisk's entrance is its own tile, where a
visit leaves the hero standing (the tile's word is then the hero's: `obelisks` reads the index
from the object under it, `tile_word`), so a click there opens the hero screen; Space visits it
again (`key = "space"`).

**The dig and the Grail** (E09 T75, batch TWN-8c; survey `docs/rules/surveys/E09-travel-grail.md`
§6 to §8; read in the code). A hero step's `dig = true` selects the hero, centres the view on it,
opens the Adventure Options (the map's item 9) and clicks its Dig (item 4, AdvDig.def:
`adventure_options_run` 0x41AB00's result 4, `options_dig` 0x41ABB3, `hero_dig` 0x40EC90 on the
selected hero's tile); `dig = "key"` presses D instead (`key_dig` 0x4092D4; not yet played by a
batch). A Dig item whose click leaves the dialog open is noted in `dig` and the dialog closed by
its OK. The step then waits as a walk's: the dig's message is recorded and closed by its OK
(`messages`, `order`: GENRLTXT 57 the points not the day's maximum, 248 a full backpack, 61
water, 98 not diggable, 60 nothing there); the find shows two boxes, GENRLTXT 59 with the
artifact's name appended to its text (no conversion: `GENRLTXT:59 [then The Grail, 0 more
characters]`, `APPENDED`; `identify` named it GENRLTXT 16, `%s the %s`, before) and then the
artifact's description (`ARTRAITS:4.22 (The Grail's description)`). The reads: `dig`,
`dig:hole_before` (the Hole on the hero's tile before the dig), `hole` (the hero's tile after the
step) and `hole:x,y` (a Hole, class 124, in the tile's draw list, as `tile_diggable` 0x4FCCF0
tests), `tile_objects:x,y` (the draw list's objects bottom to top, map_item +0xE: begin +0x12,
end +0x16, 4-byte entries of the object's index, its cell dy × 16 + dx from the anchor and the
layer), `hero:points` and `hero:day_points` (+0x4D, +0x49: the day's maximum), `game:grail`. In
the hero screen `click = ["worn:Boots of Speed", "backpack:0"]` takes a worn artifact off into the
backpack's first place (the first click puts it on the cursor, `held_artifact`; the second drops
it there); the screen's close then rewrites the day's maximum alone (`hero_screen_day_maximum`
0x4E1A33). The screen's morale and luck are `shown:morale` and `shown:luck` (its pictures 116
and 117, the frame the value + 3), their windows' lines `right = "morale"` with `popup:lines` (a
building's `"%s +2"`, the Colossus's or the Spirit Guardian's, as `BLDGSPEC:9 (castle 26) +2`). A
tavern's offer is clicked by its hero's name too (`click = ["offer:TWN-8-6"]`). Observed under
Wine (batch TWN-8c): the Grail object (class 36, radius 0) leaves nothing on its tile (its draw
list empty, its class 0, not blocked: a hero walks onto it); a dig that passes leaves a Hole
(AVLholg0.def on grass) anchored on the hero's tile; a hot seat's battle of two humans disables
auto combat (its button greyed; `battle = "attack"` plays both sides, above).

**Seer's Huts** (E12 T10, batch MOB-1c): a Seer's default texts are named by their SEERHUT.TXT row and variant column (`seer_record`: `message SEERHUT:22.3`, `question SEERHUT:24.1 (yes)`; identify reads a record's first field only); a hero stands on the hut's entrance after a visit, so a second visit steps off and back (a click on the hero's own tile opens the hero screen).

**A new screen** (another recipe): get there by hand once with `Game.click`/`key`, then
`python3 capture/h3drive.py learn <name> --in x0,y0,x1,y1 [--avoid …] [--also other-state.xwd]`
records its probes from the part of the screen that tells it apart (`--also`: the same screen in
another state, whose probes must agree). Add the recipe to `h3drive.py` with its coordinates. A
button that shows in more than one place (a dialog's OK): `python3 capture/h3adv.py learn-button
<name> x0,y0,x1,y1 [<dump.xwd>]` records 12 probes relative to its corner (`[button.<name>]`);
`h3adv.find_button` finds it anywhere on the screen.

**The map's stills** (E24 M1 T3b2, T4a, T4b, T5a, T5b1, T5b2, T6a, the map client lane;
`docs/epics/E24-design.md` §1.10, §2.6 to §2.10; the lists since E24 M3 T4a, §4.5): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py set [--only <id>]                       # the map's capture set
python3 capture/h3map.py still map/situations/<id>.toml [--keep]  # one situation
python3 capture/h3map.py drawn [--only <id>] [--record]          # ours from the kept live parts
```

A situation (`map/situations/<id>.toml`, its format in `h3_map_view::situation`) is a writer's
map (since E24 M6 T9 of an earlier `kind`, `"roe"` or `"ab"`, whose file holds less and whose windows
differ; its `underground` may hold `towns`; tiles given, or copied from a rectangle of a shipped map in `original-data/install/Maps`,
with the objects anchored there when the copy says `objects = true`; objects given by their
template's DEF, its line of the game's `Objects.txt`), its heroes (T5a: each with its tile and
optionally its owner, class, facing and walk; Red's and another colour's at least; one of Red's
with the tile its `path` shows, T5b2) and boats (tile, type, facing; a boarded one's flag
`colour`, T5b2), the view's top-left and the tiles Red has not explored; or a shipped
map loaded whole (`map = "<file>"` and
the view, T4b: `still` copies it from `original-data/install/Maps`, `to_shipped` begins it with
the scenario list's setup and closes its first day's messages by their OK; the screen it waits
for is `adventure`, since `adventure_map`'s probes hold the level button greyed, as a map without
an underground shows it; the explored bits are its human player's, and with `explored = "start"`
(T5b2) they stay as the new game left them). `still`
writes the map (`h3-map-view situation`), loads it as a single scenario, walks Red's heroes the
situation walks, by play (`h3adv.walk`, each checked to arrive: a hero boards a boat by walking
onto it; boarding takes the day's points, T5a), writes the lists' parts the situation gives
(E24 M3 T4a: Red's heroes' `points` and `mana`, `Mem.write_points` and `write_mana`; Red's towns'
`built`, a building built today, `Mem.write_town_built`, the town found by its record's place, its
entrance two columns left of its anchor; M3 T5b1, the status window: Red's heroes' `skills`,
`morale`, `luck` and `army`, `Mem.write_skills`, `write_bonuses`, `write_army`; Red's towns'
`garrison` and `garrison_hero`, the town's own army and its garrison hero's index +0xC) and selects
its `select` from its list (`h3adv.select`, a
hero on a tile; `h3adv.select_town`, a town on its anchor: the list scrolled until it shows, both
lists redrawn; a selection the turn's start made already is refused, since it would redraw
nothing), writes Red's explored
bit of every tile of the level (`h3mem.Mem.write_explored`: all but the situation's `hidden`
rectangles; the game's own reveal around its heroes is overwritten; not with `explored =
"start"`), centres the view by a minimap click (another view first if it is there already, so
that it redraws), parks the mouse, shows the path of the hero the situation gives one (T5b2: the
hero selected by the hero list, which centres the view on it, the view set again, the path's tile
clicked once as `h3adv.walk`'s first click, its arrow there awaited), turns the heroes and boats
the situation turns (`Mem.write_facing` into their records, the
heroes found by their records' tiles, `Mem.hero_on`: at a turn's start the original lifts the
selected hero off its tile until the view moves, T5a), writes the flag colour a situation gives
a boarded boat into its record (`Mem.write_boat_colour`, T5b2), steps 100 ms, freezes the clock, steps it to the later of the palette tick's next time and the
view's next redraw (the view is redrawn every 180 ms, the palettes rotate every 200 ms: between
the two memory is a step ahead of the screen; at that time the redraw's own tick rotates first)
and dumps the screen. The virtual clock drives the adventure map
as it drives a battle: frozen, the map stays still; the palette cycles' step k is read from the
cycling DEFs' palettes in memory (`Mem.def_palette`: each range a rotation of its file's by k,
mod 36; read until two reads 0.1 s apart agree, and again after the dump, since a read can meet
the tick's rotation half done; the terrains' and the rivers' each, T6a: the rivers' trail by one
step in about one game of seven, a tick during the map's load, design §1.6), the objects' frame step the screen shows (`Mem.frame_steps`
less one: the redraw draws before it counts) and every object's anchor and animation phase
(`Mem.map_objects`, the 12-byte records in the map's order; T4a), the viewing player, and every
object's template in memory, its DEF, class and subclass (`Mem.map_templates`; T4b: a random
object's is the copy a new game made, design §2.7) and the heroes and empty boats the view
draws (`Mem.map_heroes`: by the tiles of class 34 and 8 with a word, each hero's class, facing,
owner and boat; T5a) and every object's owner as the view finds it (`Mem.map_owners`, by its
entrance tile and the owner's record, -1 none; T5b1), the viewer's explored bits of every level
(`Mem.explored_rows`) and the path's arrows while one is shown (`Mem.path_arrows`: the manager's
+0x48 while +0x4C is set; T5b2), since E24 M3 T5b1 the status window (`Mem.status`: the kind shown,
a hero's or a town's record, the window's own items for the morale, luck, silo and income; a
town's name as its record of `TownName.txt`, a hero's `own_name` when its record's name is not its
type's; a window of another kind, or a town's name the table lacks, fails the still), all into
`live.toml`; since M3 T5b2 the situation's `teams` written into the game (+0x1F879) and its
`status`, 1 the date's or 2 the kingdom's, asked last until long after the still (the manager's
+0x398 and +0x39C: the next view's draw builds it, the still waits for it), the selection's window
read first as the live part's `selection`; `Mem.status` gives the date's picture's frame and the
kingdom's towns by their halls and players by team. Ours:
`h3-map-view render --bugs original --live live.toml` with the same view and hidden rectangles;
it refuses a `live.toml` whose anchors are not its map's (but a random dwelling's, which the
map's load moves: T5b1, design §2.9) and one whose towns' pictures are not those their buildings
give. A situation's objects may have an owner and its towns a faction, owner and buildings
(T5b1); every owning colour needs a hero, which makes it a player. A game that crashes on its way to the
map (`wine.log`'s "Unhandled page fault") is started once more: the original's tavern rumour at
a new game reads past its table about once in 800 games (`rumour_pick_text` 0x4CCF20; T4a saw
it once); so is one whose Wine exits before the main menu with an empty log (T4b saw it once,
right after the game before it stopped). Before counting the redraws, `still` waits until the
frozen clock lies before both deadlines (one already passed is met at the main loop's next idle
step: T4b saw the extra redraw once), and `set` shows a situation the harness fails to show
(the game, the clock or a read gave up) once more, saying so on stderr; a second failure, any
other, or the viewer's refusal of the live part (`REFUSED`) fails that situation alone, and the
set goes on (E24 M1 T6b). Before any write into the game's memory `still` checks that xdd.dll
redirected every roll's call (the executable read) and that the process it reads is the game it
started; after the dump it checks that the facings and boats' colours it staged are what memory
holds, and that `still.xwd` is the screen compared (T6b). A capture run alone:
T4b's runs beside a build failed so. Masked (`h3map.MASKS`, since E24 M3 T2a read from
`map/masks.toml`, which the viewer's `sequences` reads too): until M3 T2a the panels right of x
608 and below y 552 and the cursor parked over the right panel; since then only what M3's later
tasks draw (the minimap, the lists' contents, the status window, the amounts and the date, the
status bar's hint): the frame picture, the buttons, the status bar's and the resource bar's
pictures and the parked cursor (the live part's `pointer`) are compared; since M3 T3a the stills
(`set`, `still`, `drawn`'s situations) compare the minimap too, since T3b the sequences as well
(one mask, `panels`, again); since T4a the stills compare the hero and town lists (T4a's
`stills`, `panels` without them), since T4b the sequences as well (one mask, `panels`, again);
since T5a the resource bar's amounts and the date, since T5b1 the status window (`panels` the
status bar's hint alone).
Every situation of T3b2
is exact; `set.toml` records the counts. The menus run in real time, so each run's k and frame steps differ: they are read,
never assumed.

**The map's sequences** (E24 M2 T1a1, the map client lane; `docs/epics/E24-design.md` §3): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py frames [--only <id>] [--out <dir>] [--reuse]   # the recorded sequences
```

A sequence (`map/sequences.toml`: its id, a situation of `map/situations/`, one of the capture
set's or its own `seq-*.toml`, and `ms`) is staged as `still` stages its situation (`stage`: the
map, the game, the walks, the explored tiles, the view, the path, the facings), the clock frozen
once both the palette tick's and the redraw's next times lie ahead of it; then its 0 is the next
millisecond: `frames` writes both next times and the mouse poll's there (`Mem.write_u32`, the
harness's own timers: the phase between them is the map's load's real time) and checks that the
tick and the redraw ran at 0 (since E24 M3 T5b2 a sequence's `status = [kind, end]` asks that
status window's kind there until `end` ms after 0, the kind shown set to none so that 0's redraw
builds it afresh: the date's from its first frame; the selection's window read first, or at the
staging when the situation asked a kind; a date's window at 0 the sequence did not ask is
refused, its steps' times being unknown). Then 1-ms steps (each waits for 500 clock reads, as E17's
sequences) to `ms`, each followed by the state memory holds (the view, the frame steps, both
kinds' palette steps by `cycle_now`, the next times) and the screen (`Game.settled`): each screen
whose pixels outside the panels' mask changed is kept (`<out>/<id>/frames/t<ms>.npz`, its state in
`frames.jsonl`, every step's in `states.jsonl`; local, never in git). Written: the timeline
(`timeline.txt`, numbers only: the changes of the view, the objects' steps and the palette steps,
each counted from 0 since each run's own start differs, since E24 M3 T2a move hero's and next
hero's states (`buttons`, `Mem.buttons`), since T4b the selected hero's movement points
(`points`, `Mem.points`), and where the screen changed: E24 design §3.2) against
the one recorded in
`map/timelines/<id>.txt` (`ok`, `CHANGED`, `new`), and the live part the screen shows at 0
(`live.toml`, a still's; since E24 M3 T4b its kingdom read before the sequence's `points` are
written, as the hero list shows it: memory's points are the timeline's), with which the viewer's
frame at 0 is drawn and compared (`ours.png`,
`diff.png`; it must be exact). A run as recorded or new keeps that live part as
`map/timelines/<id>-live.toml`. A sequence of 8 000 ms takes about 10 minutes (75 ms a step; the staging adds half a minute);
`<out>` defaults to `out/map-frames`. A new sequence is recorded twice, its second run `ok`
(the first run's `timeline.txt` copied to `map/timelines/<id>.txt` by hand).

**The mouse-over** (E24 M3 T6a1, design §4.10): every live part ends with a `[hover]` table (since
E24 M4 T1a followed by its `[[turn]]` tables, below),
`Mem.hover`'s facts the cursor and the hints read that the map cannot give (each object's entrance
word and army, the towns' names as `TownName.txt` records and their types, the heroes' record
indices and own names, the viewer's lists, the teams, the guarded tiles, the selected hero's
costs and day points; numbers only). The costs: the original's pathfinder stops at the tile under
the pointer, so before a sequence's 0 `look_over_view` moves the pointer over each tile its
inputs visit and reads that tile's node (`Mem.node_cost`), then over the kingdom overview's button
and back to the parking (the status bar's hint as before) and writes the manager's +0xEC and
+0xF0 -1; a still reads none. The status bar's hint is compared in every situation and sequence
since M3 T7a (from T6a1 only in the items `map/masks.toml`'s `hinted` listed). Since
M3 T6a2a (design §4.11) `[hover]` holds `visits` too, per object what the viewer knows of it
(`Mem.visit` by `h3mem.VISIT_RULES`, the reading's rules; for the hero selected as read), and a
situation's `visits` (per object anchored on `at`: `known`, `visited`) are written after the view
is set (`Mem.write_visit`: the rules inverted, on the object's first entrance tile).
Since E24 L1 (`docs/epics/E24-design-last.md` §9.13) a `visits` entry may give the entrance's whole
`word` in place of them (what a Wheel, a Wagon, a chest or a Scholar holds; the handlers' bits), a
`[[objects]]` Spell Scroll its `spell`, an object without a body its `level` (1 the underground), and
`prisons` places a Prison with the next hero of a `class`; `[hover]` holds `refused` (`[[object,
reason], ...]`: 1 a Shrine without a Spell Book worn, 2 one above the hero's Wisdom, 3 a Witch Hut with
eight skills known; since E24 L5b 4 a Cartographer whose kind the player bought, written by its `visited`) and `full_backpack` (1). Two tables follow the live part where they happen in a
sequence: `[[leap]]` when the selected hero stands more than a step away a millisecond later with no
spell cast (`at`, `to`, its `army` there, the tiles `revealed` since 0: a teleporter's jump) and
`[[freed]]` when a situation with `prisons` puts one more hero in the player's list (`at`, its row
`hero`, its `id`, `own_name`, the `kingdom` with it).

**Options and inputs** (E24 M2 T1a2, design §3.4): a sequence's `scroll_speed` (0 to 2) and
`hero_speed` (1 to 4), the values the original holds, are written into its settings once the
situation is staged (`h3mem.SCROLL_SPEED`, `WALK_SPEED`); its `inputs` are each at a millisecond
from 1 to `ms`: `keydown` and `keyup` (xdotool's key names; `ctrl+Up` presses and releases the
Control key with Up: the map scrolls by Ctrl and the direction keys `Up`, `Prior`, `Right`,
`Next`, `Down`, `End`, `Left`, `Home`, without Ctrl they walk the selected hero) and `pointer` (a
point of the screen; the map scrolls while it lies within 16 pixels of a side; since E24 M3
T6a1 over the view too, with the mouse-over's facts below).
The step to that millisecond comes first, then the inputs, then the game reads the frozen clock
500 times more (it handles them at that millisecond), then the state and the screen. The
scroll's 70 ms run from its own last time, which `edge_scroll` sets to the clock at every call
while the pointer lies outside the zones (0x419978): the parked pointer aligns it, `frames`
writes nothing there (M2 T6a: it did, to no effect). A key name is one of the eight above, with
`ctrl+` or not, checked before the run (xdotool only warns about a name it does not know); a key
(the hotkeys too) or the button a killed run left down is released at the next run's start,
before its staging.
The display's key repeat is off (`xset r off`, which `setup.sh` installs): it repeats a held key
in real time, which a step spans many times over; a key a sequence leaves down is released when
it ends. The timeline has the cursor since T1a2 (`<ms> cursor <type> <frame> <x> <y>`,
`Mem.cursor`: its point is the mouse poll's, on the 33-ms grid from 0).

**The walk** (E24 M2 T1b, design §3.5): a sequence's `points` (the selected hero's movement
points, `Mem.write_points`, written with the speeds: a walk the points end, or a hero that
boarded a boat, which takes the day's points, sails) and the input `click` (a point of the
screen: the pointer moved there and the left button clicked in that millisecond; a tile clicked
shows the selected hero's path to it, clicked again the hero walks it; the game handles it, 500
clock reads, before the next input of that millisecond). Park the pointer over
the right panel in the same millisecond (`pointer = [700, 300]` after it): the cursor over the
view is M3's. At hero speed 4 the walk ends inside the click's millisecond, so the cursor stays at
the click's point until the next mouse poll (`walk-4`: drawn at 2700, gone at 2706); those frames
are compared like the others. The timeline's walk lines appear only where they change (at 0 they are the
situation's): `<ms> hero <x> <y> <level> <facing>` (the current player's selected hero,
`Mem.selected`), `<ms> walk <group> <frame> <x> <y>` (the lifted hero's group, the frame pass 9
draws next and the view's pixel offset, `Mem.walk`) and `<ms> arrows <x>,<y>,<level>,<arrow>
...` (the path's arrows left, `Mem.path_arrows`). A walk at hero speed 4 draws each step once
without a wait: all of it falls in its click's millisecond. Since T1b `frames` writes every map
object's animation phase 0 once the situation is staged (`Mem.write_phases`) and the objects'
frame steps (+0x100) 0 with the timers before the sequence's 0 (`Mem.write_frame_steps`): the
load gives each object a random phase and the steps count the load's real time, and where an
object's frames repeat a picture the box the screen changed in at a redraw moved with them from
run to run (two mines did); the live part at 0 reads them back.

**The buttons and the lists** (E24 M3 T6b1, design §4.13): the inputs `press` and `release` (a
point: the pointer moved there, then the left button down or up alone, `xdotool mousedown 1` and
`mouseup 1`, handled before the next input; a panel's button held between them runs the button's
own loop, the map standing still; a button left down at the end is released; since E24 M6 T5e,
design-m6 §6.27, the right button's `rpress` and `rrelease` likewise, `xdotool mousedown 3` and
`mouseup 3`: a cast's target dialog closes cancelled at the press; the viewer's
`Action::RightPress` and `RightRelease` after the pointer's move) and the panels'
hotkeys by their letters (`keydown`/`keyup` of `k`, `u`, `q`, `z`, `w`, `m`, `c`, `a`, `o`, `h`,
`e`: the key down presses the button, the key up clicks it; a dialog's button left down is only
released after the sequence's end). Since E24 M3 T6b3 Space (`keydown`/`keyup` of `space`: the
selected hero chosen again, its tile visited; design §4.15); several inputs may share a
millisecond, each its own message in the game's input ring of 63 (`walk-queue`: 82 during a step). A situation's `choose = true` has `choose_each` choose each of
Red's heroes and towns from their lists once the path is shown, reading each one's status window
(`status_toml`), a hero's path and tile, a town's place, then choose the staging's selection
again, scroll the lists back to their first slots and set the view again (the path checked to be
the one shown before): the live part's `[chosen]` (before `[hover]`), which the viewer's choices
show. With `choose` several heroes may have a `path` (each one's destination). With no hero
selected (a town chosen) the timeline's `hero` line has no numbers.

**The turn's change** (E24 M4 T1a, design §5.1): a sequence's `move_reminder` (0 or 1, written with
the speeds into Move Reminder's setting, `h3mem.MOVE_REMINDER` 0x698778; the harness's settings
keep it off: End Turn then asks nothing), its `rolls` (a table of `h3drive.ROLLS`' names and whole
numbers, each forced for every draw before the sequence's 0: "Forced rolls"; the week's and the
month's kinds and names) and a situation's `date = [month, week, day]` (written once staged:
`Mem.write_date`; the week's last day, so that End Turn starts the next week); the keys `Return`
and `Escape` among the inputs (a message box's OK and Cancel: `keydown` presses the button,
`keyup` clicks it). Since E24 M8 T5b2c4b (design-m8 §8.30) the chat edit's: `Tab` (opens it),
`BackSpace`, `Delete`, `F1` to `F8` (a whisper) and the lower-case letters and digits, typed
while it is open (the viewer's `Action::Text` for a key no other of the map's takes). The timeline's `<ms> date <month> <week> <day>` and `<ms> player <colour>`
lines where the date or the current player changes (none at 0), and the `cursor` line's type 0
while a box shows its default cursor. In each millisecond the date or the current player changed
`frames` appends a `[[turn]]` table to the live part, after `[hover]` (`turn_toml`: `at`, the
current `player`, its `kingdom` as the panels show it, the `status` window shown, `week` and
`month` as `[kind, name or creature]`, `Mem.calendar`), the facts the viewer's End Turn draws the
next day from (`turn-*`; Part B: the engine's events).

**Quick Combat** (E24 M8 T6c, design-m8 §8.39): a sequence's `quick_combat` (0 or 1,
`h3mem.QUICK_COMBAT` 0x69877C), written as the other options: the human's battle hidden, its
result window over the map (T6c's reference, `battle-won-quick`, the log's "M8 T6c" stage 4b; no
`battle` plan: no battle screen shows).

**A computer player's turn** (E24 M4 T1b1, design §5.2): a sequence's `computer_speed` (2 to 5,
Computer Walk Speed, `h3mem.COMPUTER_WALK_SPEED` 0x698758; the harness's settings keep the first
run's 3) and `blackout` (0 or 1, Blackout Computer, 0x698790), each written alone with the other
options (the system options set Blackout with speed 5), and its `seed` (a whole number of 32
bits): the game seeds the C library's generator once, with the running clock's time, and a
computer player's turn draws from it (its heroes' walks, a hero hired), so `seed` has `xdd.dll`
seed it again (its 8.: `Game.seed`, the ack's sixteenth field) just before Begin (the new game's
armies, tavern heroes and objects) and once more at the sequence's 0 (the draws the staging made
in real time); a sequence with a computer player's turn in sight gives one, or no two runs walk
alike. While the status window shows kind 5 (another player's turn) the timeline has `<ms> other
<crest> <sand> <glass>` where its frames change (`Mem.other_turn`: its DEF items 2191 to 2193;
kind 5's ids run from 2190, the other kinds' from 2000) and `<ms> other` once another kind shows;
the `hero`, `walk` and `points` lines follow the current player's selected hero, so a computer
player's walk shows in them as a human's. A `[[turn]]` table holds kind 5 in its `status` and,
since T1b1, the `heroes` and `boats` standing on the view's level (as the live part's: a computer
player's moves out of sight show there; the selected hero is lifted, the `hero` line's). The
`player` line prints since T1b1 (no earlier sequence changed the player across a millisecond). Since
T1b2 kind 5's `status` in a `[[turn]]` table holds its `value` too (the panel's for the current
player, set when it is built: 1 000 plus the sum of the player's heroes' maximum movement points,
`Mem.status` reading the adventure dialog's status panel +0x98 and its +0x44 per colour), which the
glass steps towards. **A sound run** (E24 M4 T1b2, MCL-Q30): a sequence with `sound = true` runs
as the Sound section's sequences do (the map's own sounds played out before the clock is frozen)
and lists each sample started in `<out>/<id>/sounds.txt` (`<ms from 0> <channel> <length ms>
<loops>`); its waits for samples can move the timeline, so it is a sequence of its own (an id of
its own, run from a scratch file with `--sequences <file> --no-check --out <dir>`), never one
recorded silent. Sequences recorded before the viewer plays them wait in a
file of their own: `frames --sequences <file> --no-check` records them (the frame check left out),
each moved into `sequences.toml` once the viewer plays it (T1b1's in `map/to-record.toml`, moved by
T1b2, the file removed). Since E24 M4 T6 (the reviewer's R6-7) only a run of `sequences.toml`'s
own sequences keeps its live part in `timelines/` (as recorded or new and exact at 0; a sound
run's too since E24 M5 T5 part three, a hot seat's start's with its frame at 0 left to the frame
check); another's stays under `<out>/<id>/live.toml`, and once its entry is in
`sequences.toml`, `frames --only <id> --reuse` (the same `--out`) keeps it and runs the frame
check. A run with an
`xdd.dll` built before T1b1 fails as stale where it reads the acknowledgement whole (15 fields,
not 16): rebuild it with `setup.sh`.

**The finds told** (E24 M4 T2a1, design §5.3): in each millisecond a message box first shows (the
window manager's top dialog not the adventure dialog, or another box's place, texts or pictures)
`frames` appends a `[[message]]` table to the live part, after the `[[turn]]` tables
(`message_toml`: `at`, its `box` as x, y, width and height, its `texts` in item order, the text
and the pictures' captions (as labels: "The kept texts as labels" below), its `pictures` as
`[DEF, frame, caption]`, its `buttons`' ids:
`Mem.message_box`), and in each the status window's kind 6 (a resource found) is first built a
`[[found]]` table (`at`, `resource`, `amount`, `text`: `Mem.found`, the adventure manager's +0x3A0
to +0x3A8). A situation's object may carry the body the writer writes (`h3_map_view::situation`):
a pile's `amount` (as the map stores it: gold is then ×100 in the game), a Shrine's `spell`, a
Witch Hut's `skills` (one drawn), an event's `rewards` (a table: `experience`, `mana`, `morale`,
`luck`, `resources`, `primary`, `skills`, `artifacts`, `spells`, `creatures`; written as an
`[[objects]]` table, since an inline table cannot span lines); a hero its `experience` (the levels
it reaches given at the start). T2a1's eleven (`find-*`, `turn-no-town`) waited in
`map/to-record.toml` until T2a2 moved them into `sequences.toml` (the file removed).

**The questions and choices** (E24 M4 T2b1, design §5.4): a `[[message]]` table also holds the
box's `style` (`message_box_style` 0x699520), the picture `chosen` in styles 7 and 10
(`message_box_chosen` 0x6993D4: 0x7809 or 0x780A, −1 none) and its `marks`, each button's and
choice frame's `[id, x, y, width, height, state]` as the dialog's items hold them (a click's
place: a frame's middle); a choice made or a button's state changed (a key held on it, the OK
enabled) appends a table of its own. A situation's object may also carry a monster's body
(`monster = { count, disposition, never_flees }`, class 54), a pile's or an artifact's `guards`
(`{ army = [[creature, count], ...], text = "..." }`: our own words; none, the game's own
question for an artifact and a fight at once for a pile) and Pandora's Box's `rewards`; a
`visits` entry the words the map's load draws (`Mem.write_fields`, written before the visit
marks): a monster's `aggression` (−16 to 15), a chest's `gold` (500 to 7 500 in 500s, as gold)
and a Tree of Knowledge's `price` (0 free, 1 gold, 2 gems), since E24 M5 T9c2 a Fountain of
Fortune's `fortune` (its luck, −8 to 7; the load draws −1 to 3; a hero on the tile left of the
object is anchored on the object's tile, so the word written finds two objects: put the hero
elsewhere), and since E24 L5 the `resource` an abandoned mine drew (its record's, `Mem.write_visit`: the
engine's under its seed, so that both boxes name one); a hero its `diplomacy` (0 to 3, the
level alone, `Mem.write_diplomacy`: a monster's offer to join for gold). T2b1's sequences
(`ask-*`, `choose-*`) waited in `map/to-record.toml` until T2b2 moved them into `sequences.toml`
(the file removed).

**The level-up's dialog** (E24 M4 T2c, design §5.5): `Mem.message_box` leaves the level-up dialog
out (its vtable 0x63FE60); a `[[level_up]]` table holds it in its place (`Mem.level_up_box`): its
millisecond, the `hero` (the selected one: the dialog keeps none; since E24 M5 T6c, after a
battle the sequence played won by another player's hero, that hero, `h3map.level_up_of`:
provisional, a defender's level-up in a computer's turn) and its new `level`, the dialog's place, texts and pictures in item order (`[name, frame]`, a PCX's frame −1), the
picture arguments it keeps (`offers`: the left and right `secskill.def` frames, −1 none), the
offer `chosen` (0x7DA, 0x7DB, 0 none) and the `marks` of its two frames and its OK; a choice or the
OK's state changed appends a table. A situation's hero may carry its `secondary` skills
(`[[skill, level], ...]`, levels 1 to 3, at most eight, `Mem.write_secondary`: every level and slot
cleared first; a `diplomacy` is written after it, and refused beside a Diplomacy in the list, E24
M4 T6), so that a level-up offers one advance or none. A sequence may press the keys `1`
and `2` (the dialog's left and right offers). T2c's sequences (`level-up*`) waited in
`map/to-record.toml` until the viewer played them: T2c moved them into `sequences.toml` (the file
removed).

**The kept texts as labels** (E24 M4, the labels task; ADR-0009): the live part never keeps the
original's texts. A `[[message]]` table's `texts` and its pictures' captions, a `[[level_up]]`
table's `texts` and a `[[found]]` table's `text` are written as the records they were made of
(`h3lod.label`, by the run directory's tables): `[ADVEVENT:86]` for a text one record formats
(two neighbours' `[ADVEVENT:89+90]`; each conversion only numbers and names), else piece by
piece, a name's row and field (`[CRTRAITS:3.1]`, field 1 a plural) or a record without
conversions (`[GENRLTXT:5]`), numbers and punctuation kept (`+2 [PRISKILL:0]`), any other piece
`[other: n characters]`; `[the map's text]` for a text the situation gives itself (a guard's
`text`: `h3map.own_texts`). `h3lod.py label <text>` shows one. Nothing of the viewer reads them;
the client test `h3-map-view`'s `tests/texts.rs` refuses a kept live part with anything else.

**A cast on the map** (E24 M4 T2d3, design §5.8): a sequence casts by the cast button's hotkey
(`keydown`/`keyup` of `c`: the key up opens the spell book, on its adventure bookmark at its first
opening) and a `click` on the book's place k (the dialog at (90, 2), place 0's middle at (246,
123): `h3drive.book_place`'s points), which closes it and casts. While the book is on top
(`Mem.spell_book`: its vtable 0x641DCC) a state's `book` is 1 and no screen is kept (the book is
M5's: the next screen kept is compared with the last kept before it), the timeline has `<ms> book
1` where it opens and `<ms> book 0` where it leaves, and `Mem.message_box` gives none. From the
book's close to the millisecond the hero's mana changes `frames` follows the cast and then appends
a `[[cast]]` table (after the other tables of that millisecond; at the end if the mana never
changed): `at` the book's close, the `spell` it answered (`Mem.modal_answer`: 0 to 69, 0x7801
closed), `spent` (−1 none), the hero's `mana`, and the `boats` moved or made since the book opened,
each `[from x, y, level, to x, y, level, type, facing]` (from −1, −1, −1 for one made). A
situation's hero may carry `spells` (0 to 69: the writer gives it the spell book worn in slot 17
and these spells; its artifacts are then the book alone). T2d3's sequences (`cast-boat*`) waited
in `map/to-record.toml` until the viewer played them: T2d3 moved them into `sequences.toml` (the
file removed). Since E24 M6 T5d1 (design-m6 §6.23) the table has `told` too, the GENRLTXT record
of the first message box shown from the book's close on (`told_record`: its text's label
`[GENRLTXT:<n>]`; -1 none, -2 a text of another kind): a ground's refusal (748, 685), Fly's in a
boat (193), Summon Boat's (334 to 337). A cast that opens a box in the click's millisecond leaves
the window manager's answer at -1 (the box's), so the `spell` is then the clicked place's
(`clicked_spell`: the book's spells as last read while it showed, `Mem.book_spells`); and the
`mana` compared is the hero's as the book opened (Fly and Water Walk spend it in the click's
millisecond: `spent` is then the click's). A table recorded before T5d1 has no `told` (none).
Since E24 M6 T5d2b1 (design-m6 §6.25) it has `to`, the selected hero's tile then (−1, −1, −1
without one), and `revealed`, the tiles the current player explored since the book opened
(`[x, y, level]` each by level, row and column, `Mem.explored_rows`): Town Portal's landing writes
the tile and reveals in the click's millisecond, its dissolve under way as the state is read; a
table recorded before T5d2b1 has neither (none). The casts' sequences (`cast-*`) set the spell points by the hero's class (an Elementalist, 17, for
Fly's 20 and Water Walk's 12: a hero's `mana` is a write that needs a selection of another hero),
and Summon Boat's draw by the `seed` (the C library's: 7 fails at a chance of 50, 1 passes).
Since E24 M6 T5e (design-m6 §6.27: the casts with a target) the table has `scuttled`, the boats
in use as the book opened and no longer (`[x, y, level]` each: Scuttle Boat's; a table recorded
before has none); a target dialog on top at the book's close gives the `spell`
(`BOOK_TARGETS`: its moves write the window manager's answer, 0 off the view, so the answer is
not the spell's), and `Mem.message_box` leaves a target dialog out (`h3mem.TARGET_VTABLES`: an
800 x 600 dialog of one area, no box). A situation's hero may carry `doors`, its Dimension Doors
cast today (i8 +0x10D, `h3mem.DOORS_CAST`, written with the lists' writes: nothing draws it, so
it needs no selection; GENRLTXT 339 at the mastery's count); since E24 M6 T9 (design-m6 §6.58)
likewise `disguise` and `visions`, the day's levels (i32 +0x10E, +0x129; 0 to 3): what a right press on
the map shows (`rpress`, held to `rrelease`), kept as a `[[popup]]` table of the live part
(`h3map.popup_toml`). Scuttle Boat's draw at a chance of
50 likewise by the `seed` (1 passes, 7 fails, the click at 600 and 400). Since T5e part B
(design-m6 §6.28: Town Portal's town list from Advanced, `town_gate_dialog_create` 0x5C1AB0) the
table has `gate` when the list opened during the cast: its towns as it opened (`Mem.town_gate`'s
game indices in its order, `gate_towns`), each `[x, y, level, name]`, the entrance and the name's
record in `TownName.txt` (a situation's own name as its text); absent: none opened. The list's
vtable gives the `spell` (`BOOK_TARGETS`: 9) and `Mem.message_box` leaves it out
(`h3mem.TOWN_GATE_VTABLE`: its rows' texts are no box's). A cancelled list writes the table at
the end (`spent` −1). A situation's hero at Advanced takes `secondary = [[17, 2]]` (Earth Magic).

**The right button's popups** (E24 L3, design-last §9.30 to §9.34): every `rpress` of a sequence that shows something
writes a `[[popup]]` table (`h3map.popup_toml`): its millisecond `at`, the mouse's `point`, the view's `cell` and one of
`monster`, `hero`, `town`, `garrison` (`Mem.popup`: a quick view's facts from its items), `text = { diggable }` (a box of
style 4 over the map or the panels: only whether GENRLTXT 331 stands in it, the rest the viewer lays out from the `[hover]`
facts), `skill` (over a level-up) or `picture = [type, subtype]` (over a message box, by its pictures' hidden frames,
`Mem.message_box`'s `frames`). A press that shows nothing writes none, and the viewer must show none there. After a visit
park the mouse on the panels before the box closes: the facts' reach is the start's, so the map's cursor under it differs.

**The scripted games** (E24 M4 T4a1, design §5.12): a sequence may carry `script`, the engine's
commands of the same game (a list of strings, each a command as `h3 adventure run --script` reads
it: `0 move 0 13,12,0 14,12,0`, `0 end-turn`; `frames` checks the list and plays the original from
the inputs alone). Its situation must be one the engine imports and starts alike: `explored =
"start"`, its heroes' armies in the map (`map_army`), `bonus = "gold"` with the engine's
`resources` shown by a second hero's selection (`select`, then `reselect` the first), and a town
for every player (the original banishes one without a town after seven days). A path's tiles in
the script are the original's walk (its recorded `hero` lines). Since T4a2 (design §5.13) the
viewer plays such a sequence from its engine record: `frames`' frame check and `drawn` make it
first (`scripted`: the situation's map gzip-compressed and the script's game recorded by the root
workspace's `target/debug/h3 adventure run` and `h3-server record`, `H3_ENGINE` another folder;
build them first) and pass `--record <r.jsonl> --record-map <map.h3m>` to `h3-map-view
sequences`, whose timeline must then differ from the original's by the gaps listed in
`timelines/<id>-gaps.txt` (its verdict "the record's n gaps as listed"; the run's own list in
`<out>/<id>/gaps.txt`). T4a1's three (`game-*`) are in `sequences.toml` since T4a2. Since E24 M4
T4b1 (design §5.14) a scripted sequence may carry `engine_seed` (a whole number; 1 without it),
the engine's seed `h3 adventure run --seed` plays its script under: one whose draws are the
original's under `seed` where both games draw at random (`game-level`'s level-up, 74: found by a
search over the engine's seeds against the recording's `[[level_up]]`).

**A computer player's scripted turn** (E24 M4 T4c, design §5.16): a scripted game's other
player's commands in its `script` are the original's computer's walk as recorded under the
sequence's `seed` (its `hero` lines in that turn; hero ids the engine's, the situation's `heroes`
in order), recorded first and the script written after; the viewer's record then holds the steps
Red sees (`game-ai`, `game-ai-boat`). A whole game's record without a recording: `h3-map-view
record <r.jsonl> --record-map <map.h3m>` plays it headless to its end (naming the battles it hands
over), `window --record` in the window (design §5.17), its battles in it (§5.20, E24 M4
T5b1); a golden replay's record comes from `h3-server record <replay.toml>
--packs-dir packs --root . --out <dir>`.

**A battle in a sequence** (E24 M4 T5a, design §5.19): a sequence's `battle` is a plan of
`h3adv.fight` (`"auto"`, `"retreat"`, a table: "Playing battles" above) or a list of them, one
per battle in the order they open; a battle without a plan stops the run, a plan left over too.
Where the battle's screen first shows whole (`h3adv.in_battle`, past its fade in), after that
millisecond's own reads, `frames` plays it with the clock running (`fight(…, close=False)`),
puts the pointer back where the sequence held it (`h3adv.PARK` or its last `pointer`/`click`),
freezes the clock at the result window and goes on as if the battle took no time: the next
millisecond is the result window's, so the result's OK (Enter) and every input after it are
given from the battle's millisecond on, read off a first run's `<ms> battle <winner>` line. The
palette's pending step (palette_tick_time) is written back as far ahead as it stood before the
battle. From the result window until the map is the active manager again (the adventure
manager's +0x34 is 1: through the battle's fade out) no screen is kept, no timeline line written
and no box read (they follow the battle's real-time run; the battle client's anyway); the live
part gets a `[[battle]]` table (`at`, `winner` 0 the attacker, 1 the defender, −1 none,
`retreated`, `surrendered` −1 or the side, the stacks `[side, creature, count, hex]` at its
`start` and `end`). A situation's battle must have one outcome however long it runs (a sure win
without losses, a retreat): the battle's own draws follow real time. A sound run's samples during
the battle are left out. Since E24 M5 T6b each turn a plan orders (`h3adv.play_turns`: `attack`, a
table) keeps its screen as the order is given, `<out>/turn<ms>-<k>-<side>.npz` (`<ms>` the
battle's millisecond, `<k>` the turn's number from 0, `<side>` 0 the attacker;
`h3adv.TURN_SCREENS`), apart from the kept frames and never compared: in a hot seat's battle of
two humans (`attack` or a table plays both sides; auto combat plays neither) the panel in the
acting side's colours. The hexes' attack mark a plan reads (+0x4A) is the one the last hover over
the field set (observed in `seat-human-hero`: a flyer's mark read at its turn was its reach from
its hex at its last order), so a target that came into reach is approached first and struck a
turn later: the same each run. T5a's sequences (`battle-*`) waited in `map/to-record.toml` until
T5b2 moved them into `sequences.toml` as scripted games (the file removed).

**A hot seat** (E24 M5 T5, design §5.31): a sequence's `hot_seat` (the humans' names from Red on,
two to eight, letters and digits: typed into the hot-seat dialog, `h3adv.to_hot_seat`; the
situation's other colours with a hero are computers) begins the map as a hot seat, its
`duration` (turndur.txt's record 0 to 10, 10 Unlimited: the advanced options' bar, its left
arrow pressed from 10 before Begin; `seed` set just before Begin) its turns' clock; `stage`
checks the humans, `begin_humans` and the game's duration (`check_hot_seat`) and stages Red's
first turn as a single scenario's (with sound after the start box's samples played out: its OK
holds the start while `NewWeek.wav` plays, and a click meanwhile is lost). A timed turn's clock
is paused through the staging (the timer's +0x10) and restarted at the sequence's 0, once the
clock stands there (a start ahead of the clock reads as expired). With `start = true` the
sequence's 0 is the first human's cover at the game's start instead (`stage_start`: the clock
frozen on the scenario list, Begin clicked, the map loaded and covered on the frozen clock; a
situation that stages nothing after the start, `start_staged`; the samples since Begin listed,
the cover's at −1; its frame at 0 compared by the frame check alone, the still at 0 not: since
E24 M5 T5 part three the viewer draws the cover; its live part holds the first human's selected
hero, lifted under the cover, on its record's tile: `Mem.lifted_standing`, and `frames` −1:
nothing drawn at the frozen clock since the steps were written 0). The timeline
has, a hot seat's only, `<ms> shown <colour>` (`shown_player` 0x69778C), `<ms> covered <0|1>`
(`covered_view` 0x699538: cleared before the cover's box, so never seen on the frozen clock)
and `<ms> timer <started> <paused>` (the turn timer's +4 and +0x10 set) where they change; in
each millisecond the colour shown changes the live part gets a `[[seat]]` table after the
`[[turn]]` tables (`seat_toml`: `at`, `shown`, `current`, `humans`, the shown colour's
`kingdom` and `explored` rows as memory holds them, what its start shows; since part three its
`selection`, the status window its selection shows when its start's date window first gives way
to it, none when the run ends before). A situation may give
the map's timed events (`events`, each `message`, `resources`, `players` by colour and `day`;
once, for humans) and since E24 M7 T6c2 a town's (a town's `events`, each as the map's, its
`message` optional, with `bits`, the map's building bits it builds, and `creatures` by level: the
town events' boxes at their owner's start, design-m7 §7.45; the viewer's since T6c3a from the
engine's build of the map's towns with events, §7.47: `h3-map-view sequences` reads the packs
for them). The hand-over's sequences are sound runs of `sequences.toml` since E24 M5 T5
part three (their timelines and samples kept by hand as `timelines/<id>.txt` and
`<id>-sounds.txt`; the viewer's `sequences` compares its samples with the second without the
channels). A computer's attack on a human here (E24 M5 T6b, design §5.34: `seat-defend-*`, in
`sequences.toml` since T6c) takes the lines there are: the walk out of the viewer's sight
takes no time, so the cover is the screen of the End Turn's millisecond and its box a
`[[message]]` table there (GENRLTXT 48, the defender's crest), `NewWeek.wav` a sample, the
battle a `battle` line and table (`battle = "auto"`: Auto Combat plays the human side), the
defender's level-up `[[level_up]]` tables (their `hero` the computer's selected one, not the
dialog's); `covered` never shows (cleared before the box) and `shown` does not change. Since T6b
each battle's result window is kept as `<out>/result<ms>.npz` (the screen as the clock froze at
it, `<ms>` the battle's millisecond: whose colours it takes; not a kept frame, never compared).

**The turn's clock** (E24 M5 T5 part four, design §5.32): a hot seat's timeline has too `<ms>
warning <next>` in each millisecond the turn timer gave a warning (its +0 moved, its start not;
`next` its +0xC, the time to the next warning, 0 none) and `<ms> chat <n> <drawn> ...` where the
screen chat changes (`Mem.chat`, `screen_chat` 0x69D7B0: its `n` lines oldest first, each by the
millisecond of its first draw, −1 until then); each line the chat takes appends a `[[chat]]`
table to the live part in its millisecond (`at`, `text` by its records as the boxes' texts are
kept, `system` 1 for a warning), before that millisecond's box. `frames --sparse` dumps the
screen only in a millisecond whose state read from memory differs from the one before (every
value of the state, the due times among them; the box, the level-up dialog and the status
window's kind on top) and in an input's millisecond and the next: the same screens at the same
times (`seat-hand-over-late` gave its recorded timeline, samples and frames), about 23 ms a
step on a still map instead of 55 to 75 (the clock's 500 reads and three acknowledgements; the
palettes' files are read once a run since); a sequence with a `battle` is refused. The clock's
sequences (`seat-clock*`), recorded with it, waited in `map/to-record.toml` until part five moved
them into `sequences.toml` (the file removed; a step sound's loop among a sound run's samples
compared since, its loops 0).

**The frame check** (E24 M2 T2, design §3.6): after each run `frames` has the viewer replay the
sequence without the original (`h3-map-view sequences <id> --frames <out>/<id> --live
<out>/<id>/live.toml`: the map's timeline from the situation, this run's live part at 0 and the
inputs, its frame at every time its own screen changed and at every time `frames/` holds one of
the original's, `ours/t<ms>.png`, its timeline `ours.txt`; it prints its verdict on the timeline
against the recorded one, every line, the `screen` boxes from its own frames included) and
compares each kept screen with ours outside the panels: `frames.txt`, a line `<ms> <differing
pixels>` per kept screen, `diff/t<ms>.png` for one that differs, against
`map/timelines/<id>-frames.txt` (`ok`, `CHANGED`, `new`: copied there by hand once a second run
gives the same, as the timeline). A walk's too since M2 T3b: `h3-map-view sequences` plays it
with the live part's selected hero and the paths its recorded timeline shows (T3a) and draws it,
the hero lifted at the view's middle and the view slid by the walk's offset (T3b). `--reuse` takes the original's screens, states and live
part from an earlier run under `<out>` and compares again (after a change to the viewer; the
original's frames stay only in the sandbox that recorded them). `h3-map-view sequences` alone
(no Wine; the assets only) checks every sequence's timeline; `drawn` covers the sequences too
(below).

**A game by hand in play** (E24 M5 T7b, design §5.39, *provisional*): `h3play.py run
<commands> [--map <map.h3m>] [--out <dir>] [--seconds <s>] [--upto <n>] [--keep]` plays a command
file of a player's mouse and keys in play's window under its own Xvfb (`:77`): the release
`h3-map-view play <map> --mute --scale 1 --check <s> --by-hand --records <out> --replay
<out>/game.toml` (default the shipped `Judgement Day.h3m`, out `clients/out/play`), its report in
`<out>/play.txt`; every view's frames read back and every change checked against the headless
loop (the window's `--check`), the battles taking the mouse (`--by-hand`: no unattended presses).
A line: `click x y`, `rclick x y` (the right button's, E24 M7 T5d2: a fort's row's hire), `rdown x
y` and `rup` (the right button held there, then released, E24 M7 T6b4: what a right press holds
open, shot in between; a `move` meanwhile moves with the button held), `move x y`, `drag x0 y0 x1 y1
n` (E24 L11: the left button held through n moves 10 ms apart: the minimap's drag), `key <name>` (held 0.3 s), `wait <s>`, `shot <name>`, `quit`
(Escape: play's end, the records and the replay written); `#` a comment. The kept game
`clients/map/games/judgement-day.window.txt` is `judgement-day.txt`'s, its replay the script's
(`h3 adventure verify` on it; `h3play.py same <out>/game.toml <the script's>`: since E24 L7 a
window's walk of two tiles and more is a `walk` with its host's `step`s, a script's one `move`).
The screens' games beside it (`*.window.txt`) each
name in their header the situation whose map they play and how to write it; among them
`book.window.txt` (E24 M6 T5c2: the spell book in play, the cast button's and the hero screen's,
on `map/book/book-poor.toml`'s map with `--drawn-cursor`; E24 M8 T6c's `quick.window.txt`,
Quick Combat's hidden battle in the hot seat, with `--quick-combat`: play's machine has the
setting on from the start, play lending no system options; E24 M6 T8's `turn-ends.window.txt`,
the turn's minute run out under a market window, Town Portal's list and an artifact held on the
hero screen, with `--duration 0`). To write one: `run … --keep` plays the file so far
and leaves play running, `h3play.py do <line> --append <file>` plays and keeps the next line,
`h3play.py shot <name>` looks; `h3play.py stop` ends both. Without `--keep` the run stops play
and the display itself, after play's end or a line that fails (E24 M5 T8), and exits with play's
status (1 when play outlasts `--seconds` and is killed); relative paths are the caller's. The
points: the view centred on the
selected hero, its tile at (304, 280), a tile (dx, dy) from it at (304 + 32 dx, 280 + 32 dy); a
walk two clicks (the reach asked and its path shown, then walked) and its steps' time (0.6 s a
step and 2 s); a tile at the view's edge 8 pixels in (not in the 16 pixels that scroll); End
Turn E, then Enter for the move reminder's question; each human's cover's box Enter, a new
week's box Enter too; a chest's gold its picture (337, 376), then its OK (399, 478); a battle's
command the point `mouse::click` gives it (the hex's point, `h3drive.py`'s, or a slot of the
target's hex toward where a strike comes from) and 17 s (a Harpy's strike and return about 10; 15 s fell short at T8's runs, a command clicked before its stack's turn); Auto Combat the panel's (179, 578) once
enabled, the result window's OK (582, 542) once shown: `await <x> <y> <rrggbb> <s>` waits for a
pixel's colour (`fff7de` the enabled button's, `e7cb6b` the OK's), where the file cannot time an
end (a press on the battle while Auto Combat plays stops it; one before a human's turn is
dropped).

**The town screen's games** (E24 M7): `clients/map/games/town-*.window.txt`, about a minute each, `town-game`
(`game-play`, two humans to day 9) about 25; each head names its situation of `map/town/situations/`, how to
write its map and its `--humans` (`0` a single game: `town-events`, `town-thieves`; `0,1`, one team:
`town-allies`, `town-ally-garrison`). One at a time (`--seconds 600` for a new one: the lane's TRAPS). The town
events' boxes at a turn's start are sequences of the adventure map: `h3map.py frames --only <id> --no-check` of
`seat-town-event`, `seat-town-many`, `seat-town-start` and `turn-town-visit` (three to eight minutes each under
Wine, nothing compiling beside), then `frames --reuse --only <id>` after a change of the viewer (seconds).

**Play against a recording** (E24 M6 T9, design-m6 §6.59): with `--frames <dir>` (and
`--drawn-cursor`) play writes each frame of its map as it shows (`t<ms>.xrgb`), and `h3play.py
against <dir> <the recording's folder> --at <original's ms>:<ours>` compares them with the screens
`h3map.py frames` kept, aligned at a millisecond of each (a window's close: the input's in the
recording, `close` in play: the map's first frame after its longest pause), at every change of
either after it. The flags' phase is the redraws' count's (eight a round): another phase alone reads
as a difference on them (`close+180` and on, or play again). What the map shows
once a hosted window closed (`dismiss.window.txt`, `hire.window.txt`) is compared so, since the
viewer's `sequences` host no window. A frame play passes over (a slow machine) reads as a
difference: look at the times, or play once more.

**A server's seat's window** (E24 M8 T5c3, design-m8 §8.34, *provisional*): `h3play.py run
<commands> --connect "<connect's arguments>" [--install <dir>] [--out <dir>] [--seconds <s>]`
runs `h3-map-view connect <arguments> --window --install <dir> --mute --scale 1 --check <s>` in
place of play (the arguments shell-split: the server's address, the game to create or join, the
seat, `--drop`, `--record`, `--pins`, `--packs`; `--humans` is play's alone), the same command
file's lines, its report `<out>/play.txt`. Its window opens once the seat's game runs (the other
humans joined) and shows black until then: await the view's frame first (`await 5 5 ad9252
300`). `type <word>` types a word into the focused window (the chat's text after `key Tab`).
`quit` (Escape, then Enter: the original's quit question and its OK) ends the window with the report, its check and the record's against the
server's. The kept run: `clients/map/games/judgement-day.online.window.sh [--keep]` (a local
`h3-server` in 1-minute turns, Red's seat by `judgement-day.online.window.txt`, Blue's headless,
its expectations checked; the days awaited by the status bar's date). Its battles are played by
hand under `--check` (the window's mouse and keys) unless the connect arguments hold `--pressed`
(E24 M8 T6a: the battle client's presser plays the seat's turns and closes the result, as play's):
`clients/map/games/battle.online.window.sh [--keep]` (Red's two battles against Peasants on the map
of `battle.online.toml`, the second begun late so that the server's minute runs out in it; the map
back awaited by the view's frame again). E24 M8 T6c's `clients/map/games/quick.online.window.sh
[--keep]`: Auto Combat by the battle's A (the enabled button's pixel awaited), Quick Combat turned
on by `connect --quick-combat <day>` (the seat's window lends no system options), two hidden
battles' result windows over the map and a retreat question's box (its Cancel's symbol awaited)
answered by Enter; `AGAIN=1` stops and starts the server with that question open, which the view opened
again asks (E24 M7's join). `clients/map/games/choice.online.window.sh` (the same join): a level-up left to
the server's time, the guards' battle's reward after it by Red's hand. Every command file ends with
`expect (<n> commands, day <d>,`, the report's replay line: a game's frames are exact out of step too.

**The town screen's stills** (E24 M7 T1b1, the map client's sub-lane `map-client-sub2`;
`docs/epics/E24-design-m7.md` §7.12): from `clients/`, after `cargo build --release -p
h3-map-client`,

```
python3 capture/h3map.py town [--only <id>] [--out <dir>] [--keep]   # clients/map/town/set.toml
```

A still (`map/town/set.toml`: its id, a situation of `map/town/situations/` and the anchor of
the town of Red's it opens) is staged as the map's `still` stages its situation (the map, the
game, the walks, the writes, the view); a town's buildings may be any of the map's built bits
(a situation's town's `bits`, `docs/formats/h3m.md`'s "Town buildings": the game builds what
its faction can, E09 survey §5.3). The town is selected from the town list (`h3adv.select_town`)
with the clock running, then the clock is frozen and its row clicked again (`town_open`): the
opening's fades wait on the clock (three 50 ms steps out, three in: design §7.9), so the clock
is stepped 10 ms at a time from the click until the town screen's first frame step has run;
the pointer is parked over the panel (`TOWN_PARK`, the panel's picture between the creature
panel and the bars) and moved off and back so that the screen's hover runs there (the status
bar emptied, no building hovered: the opening's "Town Screen" is the sequences', T1b2). Then
10 ms steps again to the first frame step at or past 1 000 ms after the click (deterministic:
the steps' times follow from the click's and the fades', 1 050 ms on every still so far): the
manager's state read just before it (the pieces' counters that step draws), the screen dumped
(`town.xwd`) and checked unchanged at the frozen clock, the live part written (`town.toml`,
numbers and labels only: the town's record, the pieces `[building, shown, frames, counter, x,
y]`, their counters after the step, the list's top and place, the cells' creatures, the bars'
armies by slot, the dialog's items from 0x64 `[id, state, frame, label]` (a DEF item's frame, -1
another's), the pointer; `Mem.town_screen`, `Mem.army_slots`). The screen's digest (the 5-6-5
screen's SHA-256, 16 digits) against the entry's `digest`: `ok`, `CHANGED`, `new`; as recorded
or new the live part is kept as `map/town/kept/<id>.toml`. A new still is recorded twice, the
second run `ok` (the first run's digest written into `set.toml` by hand). Since M7 T2a the live
part keeps the view's digest too (`view`, `town_view_digest`: the screen's with the panel's rows,
374 on, set to 0), and `drawn` draws ours from each kept live part (`h3-map-view town <kept>`,
which fails when its pieces before and after the still's step are not the ones the original
held; since T2b also when its panel's items are not, `h3_map_view::town::still`). Since T2b
ours is the whole screen (the view, the panel, the resource bar and the map's arrow cursor at the
kept pointer: the original's capture holds its cursor) and `drawn` compares its digest with the
live part's `digest` (`town <id>: exact`, else `not the original's` with the differing pixels
and their box when the still's capture is still in `out/town/<id>/town.xwd`) and with
`map/town/kept/drawn.txt` (`same`, `CHANGED`, `new`; `drawn --record` writes it). A still takes
about 25 seconds in a sandbox, the set of 28 about 13 minutes; the stills' draws
(the start's bonus, a standard set's level 2 dwelling, a multi-creature dwelling's creature) are
taken out by their situations (`docs/epics/E24-design-m7.md` §7.12).

**The hall's stills** (E24 M7 T4b1, `map-client-sub2`; `docs/epics/E24-design-m7.md` §7.25,
§7.26): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py hall [--only <id>] [--out <dir>] [--keep]   # clients/map/town/hall.toml
```

A still (`map/town/hall.toml`: its id, a situation of `map/town/situations/` and Red's town's
anchor; `hovers`, `slot`, `right`, `dialog_hovers`, `pointer`; `check_hall_entry` refuses the
rest) is staged and its town opened as a town still (above), then the hall opened by a click on
its building at the frozen clock (`h3adv.open_hall`: neither the hall nor the build dialog
animates, so the frozen clock is the still's). Each point of `hovers` is read: the pointer moved
there and the hall's status text (item 502) kept as a label (`hall_label`: `h3lod.label` with
HallInfo's lines and the buildings' names, `h3lod.label`'s `hall`, so that no other kept label
changes). With `slot` that building's slot opens its dialog (`h3adv.open_slot`, a left click),
its `dialog_hovers` read the same way (item 7); with `right` a right press held over the slot's
picture shows the popup, dumped while held and released after. The pointer then at `pointer`,
else parked off the slots (`HALL_PARK` (790, 300), the hall's background; `BUILD_PARK` (100,
300) beside a building's dialog), the screen dumped (`hall.xwd`) and checked unchanged, the live
part written (`hall.toml`, numbers and labels only: the town's standing and every-built sets,
its day's mark and boat spot, Red's resources, the hall's items and the dialog's in the dialog's
order `[id, state, frame, label, x, y, width, height]` (a DEF picture's or button's frame, -1
another's), the hovers `[x, y, label]`, the pointer). The digest (the whole screen's, as a town
still's) against the entry's: `ok`, `CHANGED`, `new`; as recorded or new the live part is kept
as `map/town/kept/hall-<id>.toml`. A new still is recorded twice, the second run `ok` (the first
run's digest written into `hall.toml` by hand). Ours draws each since M7 T4c1 (design §7.27):
`h3-map-view hall map/town/kept/hall-<id>.toml --out <png>` begins the still's situation by the
engine, takes the town's buildings and the hall's offer from it (checked against the kept sets),
the treasury, the day's mark and the boat spot from the kept part, plays the hovers and the slot's
dialog, checks both dialogs' items against the kept ones (shown, disabled, a DEF's frame, the box,
a literal text) and draws the screen; `drawn` (`drawn_hall`) runs every still so, as
`hall-<id>` (`drawn --only hall-<id>` for one), its digest against the kept part's (`exact`) and
ours' against `town/kept/drawn.txt` (`same`).

**The fort's and the guild's stills** (E24 M7 T5b, `map-client-sub2`; `docs/epics/E24-design-m7.md`
§7.31, §7.32): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py fort [--only <id>] [--out <dir>] [--keep]    # clients/map/town/fort.toml
python3 capture/h3map.py guild [--only <id>] [--out <dir>] [--keep]   # clients/map/town/guild.toml
```

A still (`map/town/fort.toml`, `guild.toml`: its id, a situation of `map/town/situations/` and
Red's town's anchor; `seed`, `opens`, `hovers`, `press`, `right`, `press_opens`, `pointer`;
`check_window_entry` refuses the rest) is staged (with `seed` the new game's: **the guild's spells
are the start's draw**, so every guild still has one) and its town opened as a town still, then
the window opened by a click on its building at the frozen clock (`h3adv.open_window`: the shown
one of 7 to 9 for the fort, of 0 to 4 for the guild, at a point where the screen's hover names it,
`hovered_point`), or with `opens = "message"` the guild's spell book offer over the town screen.
Each point of `hovers` is read (the status item: the fort's 138, the guild's 3; `window_label`:
`h3lod.label`'s `hall = "window"`, the hall's records with CastInfo's lines and the spells'
descriptions); `press` is a left click there (`right`: a right press held, released after the
dump) and what it opened is kept (`pressed`; checked against `press_opens` when given). The pointer
then at `pointer`, else the park (the fort's (400, 10), the title; the guild's (400, 525), its
background: both hover empty), the screen dumped (`window.xwd`) and checked unchanged, the live part
written (`window.toml`, numbers and labels only: the town's standing and every-built sets, its
available creatures and Portal, its guild's level, counts and slots, its heroes, Red's resources,
the window's items in its order `[id, state, frame, label, x, y, width, height]`, the fort's
creatures `[group, frame]` by row (its window's +0x68 to +0x84), the hovers, the dialog a press or
the offer opened (`over_kind`, `over`, `over_pictures`), the pointer). The fort's creatures step
on the clock (100 ms, from the click's time; design §7.31): a still dumps them before their first
step. The digest against the entry's: `ok`, `CHANGED`, `new`; as recorded or new the live part is
kept as `map/town/kept/<fort|guild>-<id>.toml`. A new still is recorded twice, the second run `ok`
(the first run's digest written into the set by hand). Since T5b a situation's town takes
`forbidden` (the map's forbidden bits, as `bits`: a guild level the map forbids shows no scrolls).
Ours draws each since M7 T5c1 (design §7.33): `h3-map-view fort map/town/kept/fort-<id>.toml --out
<png>` (`guild` alike) begins the still's situation by the engine, takes the town's buildings, the
fort's counts and Portal and the guild's counts from it (checked against the kept part), the
treasury and **the guild's spells** from the kept part (the original's draw of the start, which
the engine's generator does not repeat), plays the hovers and the press (the fort's hire is the
engine's, M6's recruit dialog; the guild's box an OK one, held for `right`), checks the window's
and the press's items against the kept ones and draws the screen (the default cursor over a box
or the hire); `drawn` (`drawn_windows`) runs every still so, as `fort-<id>` and `guild-<id>`
(`drawn --only fort-<id>` for one), its digest against the kept part's (`exact`) and ours'
against `town/kept/drawn.txt` (`same`). Since T5c2 (design §7.34) a still with `opens` (the
book's offer over the town screen) is drawn by the town sequence of its situation, town and seed
(`town_open` stops at the first frame step: that sequence replayed with its first click alone at
251 ms, the default cursor at the kept pointer).

**The Thieves' Guild's stills** (E24 M7 T6b2, `map-client-sub2`; `docs/epics/E24-design-m7.md`
§7.41, §7.42): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py thieves [--only <id>] [--out <dir>] [--keep]   # clients/map/town/thieves.toml
```

A still (`map/town/thieves.toml`: its id, a situation of `map/town/situations/`, `opens` and
`seed`; a Den's or a map Tavern's `step`, a Tavern's `town`; `hovers`, `press`, `right`,
`press_opens`, `pointer`;
`check_thieves_entry` refuses the rest) is staged with its seed (**the computers' tactics are the
new game's draws**, so every still has one) and the window opened: `opens = "den"` steps Red's one
hero by its arrow onto the Den of Thieves (its entrance is its anchor) and closes ADVEVENT 142's
box by Enter (the window at 99: every row and part); `opens = "tavern"` opens Red's town at `town`
as a town still, clicks its Tavern where the hover names it (`h3adv.hovered_point`) and the tavern
dialog's button 11 (the window at Red's Taverns' count; the tavern dialog is M6's, so the window
alone is compared); `opens = "map-tavern"` (E24 M6 T6c2b, `docs/epics/E24-design-m6.md` §6.36)
steps Red's one hero by its arrow onto a map Tavern's entrance (one left of its anchor) and clicks
the tavern dialog's button 11 (`thieves_guild_button`, the clip running): the window at Red's
Taverns' count too, which a map Tavern does not add to, so with Red's towns built without one
(chosen buildings: an owned town's standard set has a Tavern) the level is 0 (`map-tavern` on
`thieves-map-tavern`). The clock frozen once it shows (the window's own screen kind `thieves`,
`h3adv.THIEVES_VTABLE`; the Mage Guild's window keeps `guild`), the guild is read as it shows
(`h3adv.guild_state`: each row's places with their flags' colours **in the dialog's item order,
the reverse of their drawing**, the columns' colours, each column's best hero type, skills, tactic
label and best creature) with the players in the game (game +0x1F636), each point of `hovers`
read (the status item 41; `thieves_label`: `h3lod.label`'s `hall = "services"`), `press` given
(`right`: held until after the dump) and what it opened kept (`pressed`, checked against
`press_opens`: `thieves` nothing, `message` a skill's description, `hero` the own best hero's
screen held, `creature` the own best creature's dialog held). The pointer then at `pointer`, else
the park (400, 590) over the window's resource bar (its hover empty), the screen dumped
(`thieves.xwd`), checked unchanged, and the live part written (`thieves.toml`, numbers and labels
only: the viewer, the players, the guild, the window's items `[id, state, frame, picture, label,
x, y, width, height]` with each picture's DEF or PCX name, the hovers, the press's `over_kind` and
its items `over`, the pointer). The digest against the entry's: `ok`, `CHANGED`, `new`; as
recorded or new the live part is kept as `map/town/kept/thieves-<id>.toml`. A new still is
recorded twice, the second run `ok` (the first run's digest written into the set by hand). Ours
draws each since T6b3 (design §7.43): `h3-map-view thieves map/town/kept/thieves-<id>.toml --out
<png>` takes the engine's guild (every still's since E24 M7 T9, design §7.104; the map Tavern's since
E24 M6 T6c2b): its situation begun by the engine as the original's single game (`creature::single`:
Red the one human, every seat the gold bonus) under the still's `engine_seed`, Red's hero stepped onto
the Den (its events' guild) or the map Tavern, or its town's Tavern, the engine's answer to
`GameQuery::ThievesGuild`, made facts as play makes them; the level, the columns (hero, skills, kind,
creature) and the places must be the kept part's (the resource bar's amounts and date its items').
`engine_seed` is searched from 1 upward for the original's draws (each computer's kind, the order of
the gold); `drawn_rows` names the rows no search repeats, their places the kept part's (`den-eight`'s
gold). It plays the hovers and the right press (no
hover after it: the harness moves the pointer with the button held), opens what the press shows
(a skill's description held; the own best hero's screen and best creature's dialog from the
situation begun by the engine, the hero's experience the kept screen's), checks the window's items
in their order and the bar's and the press's by id against the kept ones and draws the screen (the
map's arrow at the kept pointer, none while a press is held); `drawn` (`drawn_windows`) runs every
still so as `thieves-<id>` (`drawn --only thieves-<id>` for one), against the kept digest
(`exact`) and `town/kept/drawn.txt` (`same`); seconds a still, no Wine.

**The town screen's sequences** (E24 M7 T1b2a, `map-client-sub2`; `docs/epics/E24-design-m7.md`
§7.13): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py town-frames [--only <id>] [--out <dir>] [--full]   # map/town/sequences.toml
```

A sequence (`map/town/sequences.toml`: its id, a still's situation and town, `ms`, `inputs`,
`outlines`) is staged as a still, the map's objects' phases written 0 and Town Outlines written
(`outlines`, 1 when left out: `h3mem.TOWN_OUTLINES`), the town selected with the clock running;
then the clock frozen, the map's frame steps 0, its palette tick and redraw made due at the
frozen time and run there, the mouse poll's grid from it, and the town's row clicked again
(`town_click`, fixed): that millisecond is the sequence's 0. Then 1-ms steps to `ms`, each
waiting for 500 clock reads, the inputs of a millisecond given after its step, each given 0.1 s
of real time to arrive (a busy machine once delivered a right press after the reads) and handled
before the next (500 reads more; since T1b2b, while the town dialog is the topmost and its frame
step is due, up to four rounds more until the game has run it: a switch's step at T+250 fell a
millisecond late in one run of two): `pointer`, `click`, `press`, `release` as the map's sequences', the
right button's `rpress` and `rrelease` (a held box), `keydown`/`keyup` of `Up`, `Down`, `space`,
`Return`, `Escape`. After each step the state (`town_state`) and, every millisecond up to 400 (the
opening's fades change the screen with nothing in memory) and later where the state changed or an
input came in that millisecond or the one before (`--full`: every millisecond; T1b2a's first
sequence agreed both ways), the screen. The timeline (`timeline.txt`, numbers and labels only,
one line per change): `top` (the topmost dialog's kind and vtable), `cursor`, `due` (the next frame
step's time after the click), `counters` and `shown` (the pieces', in the drawing order), `hovered`,
`list` (the list's top and the shown town's place), `split`; the town dialog's items whole at
their first millisecond (`items`, `<id>:<state>:<frame>`, then a `label` line per text, a record
label) and an `item` line per change after it; another dialog's (a held box, the quick view, an OK
box; since E24 M7 T4b2 the hall and a building's dialog, their DEF pictures' and buttons' frames
kept and their texts labelled as the hall's stills', an id two items share left out:
`hall_over_items`) `over` (its box) and `over-item` lines (every item, its label) at each change; `screen
x0 y0 x1 y1 <digest>` where the screen changed (the box, the whole screen's digest as a still's;
`-` until the town dialog is first the topmost: the map's screen and its fade out depend on the
map's palettes' phase, the load's real time). It is compared with `map/town/timelines/<id>.txt`
(`ok`, `CHANGED`, `new`); since T1b2b a sequence's `every` (spans `[from, to]` of milliseconds) dumps
every screen in them (a switch's and the closing's fades change the screen with nothing in memory),
the screens after the closing keep their boxes and `-` (the town screen's manager gone: its fade
out, then the map's, whose palettes' phase is the load's real time), and with `music = true` the
game runs with `H3MUSIC`: xdd.dll's 13. logs each call of `play_music` 0x59ACB0 to the clock's
`music` (`h3drive.music`), and the timeline gets `<ms> music <name> <loops> <stop>` for each from
the click on (what the game asks for: the captures keep the music's volume 0, so nothing plays,
and a request `play_music` drops is logged too); the live part at the opening's first frame step
(`live.toml`, a still's with that step's pieces; since E24 M7 T2c2b the town's available creatures
and the Mystic Pond's draw, `recruits` and `pond`) is kept as `timelines/<id>-live.toml` when as
recorded or new, and since E24 M7 T2c3 (design §7.19) again at the first frame step after each
change of the shown town or its heroes (a switch, Space: `town_facts_key`, the town's index, its
garrison hero and visitor and their armies; a switch at a step's millisecond waits for a step
whose screen shows the new town) as `timelines/<id>-live-<n>.toml`, n from 2 (the facts ours takes
there, as play takes the engine's view); the changed screens stay local
(`<out>/<id>/frames/t<ms>.npz`). A new sequence
is recorded twice, the second run `ok` (the first run's `timeline.txt` copied into
`map/timelines/` by hand). A millisecond takes
about 125 ms (2 500 ms of `dungeon-opening` about 5 minutes); run one `--only <id>` at a time from
a loop that marks each done (a VM restart costs one sequence). `<out>` defaults to
`out/town-frames`. Since E24 M7 T6e2 (design-m7 §7.70) a sequence's `tavern = true` writes the
engine's two tavern offers and its rumour (ours' `h3-map-view tavern <situation> --offers`) into
the original's game at the staging, so that a town's Tavern shows ours' (`town_tavern_offers`);
the tavern's clip needs `setup.sh` run with `H3_VIDEOS` naming `original-data/tavern-videos.vid`
beside the battle's and the shell's archives. Since E24 M7 T6e3 (design-m7 §7.74) `merchants = true`
writes the engine's seven of the Artifact Merchants (the `stock` line of ours' `h3-map-view market
<situation> --town <x>,<y>`: the town needs a visitor) into the original's game the same way
(`town_merchants_stock`), and the market window (`market`) keeps its shown items alone.

Since E24 M7 T2c1 (`docs/epics/E24-design-m7.md` §7.16) `drawn` replays the town's sequences
too, without the original: each sequence whose `drawn` is not false (`drawn = false`: one ours
does not draw yet; none since T2c3 but the hall's, drawn since T4c2) is played by ours from its kept live parts (since T2c3 the
ones after each change too), its situation and (since T2c2a, the growth boxes) the repository's
packs (`target/release/h3-map-view town-frames <id> --out <dir> [--packs <dir>]`, which fails when
the numbers its timeline holds are not the recorded ones: `due`, `counters`, `shown`, `hovered`,
`list`, `cursor`, `top`, Exit's item, since T2c3 `split` and `music`), and every frame it writes (each millisecond from the load where ours changed or the
timeline holds a screen, to the screen's end: `<dir>/ours/t<ms>.png`) is compared with the
recorded screen in effect then (`town-frames <id>: n screens exact`, else the milliseconds not)
and with `map/town/timelines/drawn.txt` (`same`, `CHANGED`, `new`; `drawn --record` writes it).
`drawn --only <id>` takes a town sequence too; the town's sequences alone (seconds, no map sets):
`python3 -c "import h3map; h3map.drawn_town_sequences(h3map.CLIENTS / 'out/drawn/town-frames',
None, False)"` from `capture/`. A sequence not exact is ours to fix; capture it again (`town-frames
--only <id>`) only to see the original's pixels (`out/town-frames/<id>/frames/t<ms>.npz`).
Since E24 M7 T4c2 (design §7.28) the hall's eight `hall-*` sequences are drawn too: a click on the
hall's building asks the replay for the hall's facts, which begins the situation's engine game (as
a window's ask does) and reads them as `h3-map-view hall` does (its town by the sequence's anchor; the treasury and the boat spot the first live
part's); Build plays `TownCommand::Build` there, the resource bar shows the treasury paid at once,
and the facts after it are play's (no live part is kept after a build) with the panel's picture and
the town list the screen's own.

Since E24 M7 T5b (design §7.32) a sequence's `seed` is the new game's (`stage`'s): the fort's
creatures draw their next groups from the game's generator and the guild's spells are the start's
draw, so the fort's and the guild's sequences take one. Over the town screen the fort's and the
guild's windows keep their items as the hall's (`window_over_items`, `window_label`), the fort's
creatures apart (`creatures`, group and frame by row, out of the `over-picture` lines: they step
every 100 ms), and the fort's frame step due is run before the state is read as the town screen's
(`town_overdue`). Ours draws them since T5c2 (design §7.34): the windows' facts the engine's, the
guild's spells a kept guild still's of the same situation and seed, the hire M6's recruit dialog
in the replay. The fort's rows draw their groups from the game's one generator, whose state at the
window the start's draws made: a fort sequence's `generator` (ours alone; the harness checks it
and passes it by) is a state that reproduces its recorded `creatures` lines, found by simulating
the rows' steps (`h3_ui::stats::Steps`, the window's rows in order, one step each 100 ms from the
opening) from each state upward until every recorded draw follows (a C loop over the 2^32 states
takes minutes; the first fit is kept: `castle-mixed`'s 203). Re-record a fort sequence and search
again; one with no draw needs none (`fort-portal`).

Since E24 M7 T6e1 (design-m7 §7.66) M6's Shipyard's boat dialog (`boat`) over the town screen
keeps its items as the services' with its boat's frame apart (`boat`, item 6, out of the
pictures; its deadline run as the Blacksmith's) and the University's (`university`,
`university_buy` with its purchase's page) by `hero_over_items` (its ids share the town
dialog's); a sequence through the ship's show takes its screens by `every`.
Since E24 M7 T6e4 (design-m7 §7.79) the Castle Gate's town list (`gate`) keeps its items with the
services' labels and a line `gate <first row's place> <selected or -1> <count>`; after its OK a
live part's `town` (the game's index), not its `place` (the list's own, left on the town gone
from), names the town shown.
Since E24 M7 T6a2 (design §7.38) the town's services' dialogs over the town screen have their
kinds: `smith` (the Blacksmith's and the Ballista Yard's, `h3adv.SMITH_VTABLE`) and `transformer`
(the Skeleton Transformer's): their items kept with the frames of their DEF pictures, slots and
buttons and labelled with `h3lod.label`'s `hall = "services"` (`service_over_items`: TCommand's
records, JKTEXT's lines and Help.txt's two fields beside the windows' set), the Blacksmith's
machine apart (`machine`, its item 6's frame, its deadline run as the fort's: its standing group
holds one frame, so it never shows a step). A situation whose town a visitor enters at the opening
holds no building whose visit shows a box then (the Hall of Valhalla's, the Stables'): the box
takes the first click. Ours draws them since T6a3 (design §7.39): the Blacksmith's facts and purchase
the engine's, the Transformer's targets the engine's and its facts after Cancel the kept live
part's, its held creature type's dialog M6's (`drawn = false` none of them). Since T6a4 (design
§7.40) the Transformer's Cancel asks the replay's host for its work (the engine's `Transform`, army
moves and splits, sent to its engine game): with `--engine` the facts after it are play's
(`played_town_sequences`: the three `transformer*` exact). The Blacksmith's four cannot be compared
so: their visitor carries the game's random starting army.

Since E24 M7 T6d3 (design §7.52, §7.53) M6's dialogs over the town screen are drawn too
(`hero-screen`, `hero-right`, `castle-upgrade`, `dungeon-levels`): a
portrait's hero screen M6's over the replay's engine game, driven by the sequence's inputs, the
facts after a move made in it the next kept live part; a portrait's frame's right press the hero's
quick view held at (320, 370), a stack's the creature dialog held with the town. The replay's
engine game (begun at the first window's ask, without `--engine`) takes the kept facts the
harness wrote into the original's game (the first kept part's bars' armies by hero type, the kept
hero screens' experience: `town_frames::heroes::kept_setup`) and the bars' heroes by the kept
part's types; with `--engine` play's. The creature dialog's Upgrade is offered against the kept
treasury (its price paid on it at the question's Yes, the facts after it the next kept live part;
with `--engine` since T8 the view's treasury and play's facts).
A sequence's `visit` lists a level-up's dialog after its Academy box (`{ kind = "level", hero =
<type>, level = <new> }`), its primary skill and offers the kept timeline's dialogs' in order
(`town_frames::levels::kept_levels`: the recording's draws at the sequence's `seed`).
Since E24 M7 T7c1 (design-m7 §7.59) a sequence's `build_visit` (the same entries) lists the
visit's boxes and level-ups a build from the hall shows (`town_build_effects` inside the build's
show: the garrison hero's, then the visitor's; the recording's own come by themselves): ours
shows them over the show's first draw, the dissolve from the last one's close; the replay gives
them at its `Ask::Build` without `--engine` (its engine game holds no garrison hero; with it
play's, from the build's events, since E24 M7's leftovers, design-m7 §7.83), its
level-ups' offers the kept dialogs' after the opening's, and keeps the bars shown before the build
(`TownShown::keep_bars`). `hall-build-scholars` and `hall-build-stables` hold one. A hero hired in
the town's Tavern needs no such list (E24 M7 T9, design-m7 §7.97): the hire is played on the replay's
engine game, whose events give its visit's boxes (`tavern-hire-visit`).

Since E24 M7 T3a2 (`docs/epics/E24-design-m7.md` §7.21) a sequence's `visit` lists the boxes of
the visit of the town's buildings ours shows at the opening (`kind` `vortex`, `stables`, `attack`,
`defense`, `power`, `knowledge`, `scholars` with its `points`; the recording's own come by
themselves), and **play's facts are compared with the recordings**: `python3 -c "import h3map,
sys; sys.exit(h3map.played_town_sequences(h3map.CLIENTS / 'out/played/town-frames', None))"` (an
id for `None`: that sequence alone; seconds, no Wine) replays each by ours with `--engine`
(`h3-map-view town-frames <id> --engine --out <dir>`: the situation begun by the engine, Red's
`Open` played, the facts from Red's view as play builds them and the boxes from its events, the
recording's inputs; since E24 M7 T8 the hall's, the fort's, the guild's book offer and the
Blacksmith's facts play's own, `played::hall`, `fort`, `book_offer`, `smith`, and the resource
bars the view's treasury, the guild's spells still the kept) and compares every frame with the
recorded screen; it names the facts of play's that are not the kept live part's (both written
whole beside the frames, `facts-play-<place>-<n>.txt` and `facts-kept-<place>-<n>.txt`; not the
status bar's text, a switch's list top, nor a part kept before T2c2b's creatures and pond), also
when the replay fails (its error's `notes:` line). Since E24 M7 T8 the run is gated: a sequence is
exact when every frame is and no fact differs; a sequence's `engine` key in `sequences.toml` names
why play's is known not to be the original's (`h3map.TOWN_ENGINE_REASONS`: the harness's written
heroes, its written treasury, the visitor's random starting army;
"; " between two). Each line ends in its outcome (`[exact]`,
`[expected: <reasons>]`, `[UNEXPECTED: …]`), the last lines count them (`played: <n> exact, <n>
expected, <n> unexpected`) and list each reason's sequences; the function returns the count
unexpected (the command's exit status): a sequence not exact without the key, exact with it (drop
the key), or a reason not in the list. 41 exact and 26 expected at E24 M7 T8 (R4-2); 42 exact
since `upgrade-panel-right` (T8, R4-4: the panel's held boxes, play's growth box among them, on a
situation without written heroes).

Since E24 M7 T3b1 (design §7.22) a situation's hero with a `walk` onto a town's entrance may take
`enter = true`: its last step goes on into the town's garrison (the game's own garrison hero, no
write; `walk` alone, no hero writes, facing or path). A sequence's `refused` lists the refusal's
boxes ours shows for a heroes' move (`at` the click's millisecond, `box` one of `no-room`
GENRLTXT 276, `heroes` 19, `empty` 20; play takes the engine's error). The bars' moves are asked
of the replay's host, which plays each in an engine game of the situation (begun at the first ask,
or at the opening with `--engine`; the creature and split dialogs laid out from its view and
driven over the screen as in play): with the kept facts a move's facts after it are the live part
kept after it and a refusal's box the sequence's `refused`; with `--engine` they are play's (Red's
view after the command, the box from the engine's error). A situation whose garrison hero walked
in during the staging (`castle-pair`) has facts no engine's map holds either.

**The creature dialog** (E24 M6 T1b1 part two, `map-client-sub1`; `docs/epics/E24-design-m6.md`
§6.1): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py creature [--only <id>] [--out <dir>] [--record] [--drawn]   # map/creature/set.toml
```

A recording (`map/creature/set.toml`: its id, a situation of that folder with Red's one hero and
its army, gear and primary skills in the map, so the engine's start holds them too; the army's
`slot`; `open`, `left` or `right`; `press`, `dismiss`, `morale` or `luck`; `differing`) is staged
as a still, the hero screen opened by a click on the hero, the clock frozen, the slot clicked
twice (the first selects it; the modal dialog) or right-pressed and held, the pointer parked off
the hero screen (790, 595); then the Dismiss clicked (its question) or a right press held on
morale's or luck's picture (its description). After each input the frozen clock is stepped 20 ×
10 ms: the original moves its drawn cursor only as its loop runs (the cursor stayed over the
dialog otherwise), and the creature steps with it, so its group and frame (item 201's +0x38,
+0x34) are read at the capture and ours draws them. Ours: `h3-map-view creature` (the situation's
map begun by the engine in-process with the repository's packs, Red's facts observed, the dialog
at (119, 20) in Red's colours, the original's profile, alone on black), its boxes printed. The
boxes must be the original's (the topmost dialog's box after each step) and the pixels inside them
differ by the entry's `differing` (`ok`, `CHANGED`, `new`); `--record` writes ours' digests and the
creature's frames to `drawn.txt`, `--drawn` (and `drawn` without `--only`) compares ours alone
with them, no Wine. A recording takes about 90 seconds; a new one is recorded twice.

**The split dialog** (E24 M6 T1b2, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.2): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py split [--only <id>] [--out <dir>] [--record] [--drawn]   # map/split/set.toml
```

A recording (`map/split/set.toml`: its id, a situation of that folder with Red's one hero and its
army in the map; `from` and `to`, the source's and the target's slots; `inputs`; `pointer`;
`differing`) is staged as the creature dialog's, the `from` slot selected on the hero screen, the
split button (127) pressed and the `to` slot clicked (the dialog, its vtable 0x63B8F8), the
pointer parked off the hero screen; then each input (`hover`, `click`, `press`, `move` a spot: an
item's name, `source`, `target`, `ok`, `cancel`, `background`, the bar's arrows `left` and
`right`, or `x,y` from the dialog's corner; `release`; `type` characters by xdotool's keys; `key`
a key's name), the frozen clock stepped 20 × 10 ms after each, as the creature dialog's. With
`pointer = "keep"` the pointer stays at the last spot (a hover's status line) and the cursor's
48-pixel square around it is masked from the comparison and the digest; else it is parked again.
Still open: the dialog's box must be ours' and the pixels inside it differ by `differing`; the
creatures' group and frame (items 2 and 3) are printed (group 2's frame 0: no idle tick). Closed
(its OK or Cancel): the hero's army read from the original (`slot:creature:count`) must be ours'
after the engine's command (`h3-map-view split`'s `army`). Ours: `h3-map-view split` with the same
inputs, their points from the original's dialog corner. `--record` writes ours' digests (the
pixels, or the army line once closed) with that corner and the kept pointer to `drawn.txt`;
`--drawn` (and `drawn` without `--only`) compares ours alone with them, no Wine. A recording takes
about 90 seconds; a new one is recorded twice.

**The army dialog** (E24 M6 T1c1, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.3): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py army [--only <id>] [--out <dir>] [--record] [--drawn] [--original]   # map/army/set.toml
```

A recording (`map/army/set.toml`: its id, a situation of that folder with Red's one hero and its
army in the map, beside an own mine or an event whose creatures find no room; `step`, the arrow
key that steps the hero onto it; `inputs`; `pointer`; `differing`) is staged as a still, the pointer
parked (790, 595), the hero stepped by the key; a message box before the dialog (an event's, with
no text) is closed by Enter until the army dialog shows (its vtable 0x643854), the clock frozen;
then each input (`hover` or `click` a spot: `upper:<slot>`, `lower:<slot>` (the slot's selection
frame, the item the hover tests), `portrait`, `crest`, `split`, `ok`, `background`, or `x,y` from
the dialog's corner; `down` and `up` a key held: `shift`), the frozen clock stepped 20 × 10 ms
after each, as the creature dialog's. With `pointer = "keep"` the pointer stays at the last spot
and the cursor's 48-pixel square around it is masked; else it is parked again, and ours is given
the park's hover too (the pointer off the dialog empties the status line). The dialog's box must
be ours' and the pixels inside it differ by `differing`. Ours: `h3-map-view army` (the situation's
map begun by the engine in-process, the hero stepped by the engine's `MoveHero`, the engine's
army dialog in Red's colours, the same inputs; alone on black, the original's profile; its box,
status line and mode printed). `--record` writes ours' digests with the original's corner and the
kept pointer to `drawn.txt`; `--drawn` (and `drawn` without `--only`) compares ours alone with
them, no Wine; `--original` shows the original's alone (each screen kept as `cap.png`, ours not
drawn). A recording takes about 60 seconds; a new one is recorded twice.

Since E24 M6 T1c2 (the moves) an input may also `press`, `move` and `release` a spot apart (the
split dialog's bar), `rpress` a spot (the right button held to the capture: the creature dialog
held; the pointer then not parked) and `rrelease`, `type` text (the split dialog's edit), press a
`key` (`enter`, `escape`, `backspace`) and `step` the hero by an arrow key (after the OK: the
clock run until the army dialog opens again, or 3 s, then frozen again: walked off the mine and
on again). A spot names the topmost box's items too (`ok` any box's OK, `dismiss`, `yes`, `no`,
`cancel`, `source`, `target`, the split bar's `left` and `right`; since T6h the creature dialog's
`morale` and `luck`, whose descriptions an `rpress` holds over it). A window over the dialog (the
creature dialog at (119, 20), its question, the split dialog, the held creature dialog) is
compared inside its box too: ours lists its boxes (the dialog's first, which must be the
original's (125, 102, 549, 392), the last the original's topmost), the creature dialog's picture
drawn at the group and frame the original shows at the capture (`--shown`, kept in
`drawn.txt`'s fifth field). An entry with `closed = true` ends with the OK: no pixels, the
armies after compared instead (the hero's from its record, an own mine's guards from the mines'
records against ours' at the OK), its digest the army lines'. Ours plays each move as the
engine's command in-process and the OK as the decision's `Close`, each listed (`command`,
`opened`, `army`).

Since E24 M6 T4a (design §6.15) a map garrison's exchange is recorded the same way: the hero
stepped onto the entrance of a garrison of its team (the situation's object of class 33 with its
`guards` and, for one that keeps its troops, `removable = false`), the exchange's vtable
0x643890 waited for as the army dialog's; a closed one compares the situation's one garrison's
army after (its record's, `mem.garrisons`) with ours' upper bar at the OK.

**The recruit dialog** (E24 M6 T2a, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.4): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py recruit [--only <id>] [--out <dir>] [--record] [--drawn]   # map/recruit/set.toml
```

A recording (`map/recruit/set.toml`: its id, a situation of that folder with Red's one hero below
a source, an own dwelling; `step`, the arrow key that steps the hero onto it; `inputs`;
`pointer`; `differing`) is staged as a still (its `resources` written, a town selected and the
hero chosen back so the bar shows them), the pointer parked (790, 595), the hero stepped by the
key; the hire question (a message box, vtable 0x63DB40) accepted by Enter, the clock frozen once
the dialog shows (its window's vtable 0x640C4C); then each input (`hover`, `click`, `press`,
`move` a spot: `max`, `recruit`, `cancel`, `amount` (the edit), `card:<i>` (a card's frame),
`background`, the bar's `left` and `right` arrows, or `x,y` from the dialog's corner; `release`;
`type` characters; `key` `backspace`, `home`, `end`, `enter`, `escape` or `m`), the frozen clock
stepped 20 × 10 ms after each. `pointer` as the army dialog's. Each card's creature's group and
frame are read at the capture (items 534 + i, +0x38 and +0x34) and given to ours (`--shown`, kept
in `drawn.txt`'s fifth field): the cards run their idle groups under the clock's steps. The box
must be ours' and the pixels inside it differ by `differing`. Ours: `h3-map-view recruit` (the
situation's map begun by the engine in-process at the difficulty whose start the situation's
`resources` are, the hero stepped by the engine's `MoveHero`, the hire question accepted, the
engine's hire in Red's colours, the same inputs; alone on black, the original's profile; its box
and `recruit <card> <amount> <most>` printed). `--record` and `--drawn` as the army dialog's. A
recording takes about 60 seconds.

Since E24 M6 T2b (the purchase) an input may also `rpress` a spot (the right button held to the
capture: a card's creature dialog held; the pointer then not parked) and `rrelease`, and click
`ok` (the OK of the box over the dialog: a card's creature dialog's, the no-room box's). A window
over the dialog (the creature dialog at (119, 32), the no-room box) is compared inside its box
too (ours lists its boxes, the dialog's first), the creature dialog's picture drawn at the group
and frame the original shows at the capture (`--type-shown`, kept in `drawn.txt`'s sixth field);
the cards' creatures are read from the dialog under it (they stand while it shows). An entry with
`closed = true` ends with the dialog closed (a source of one creature's purchase, Cancel,
Escape): no pixels, the hero's army and the treasury after compared instead (`army hero`,
`treasury`), its digest those lines'. An entry with `camp = true` (a Refugee Camp's) runs ours
first for the engine's creature and count drawn at the map's start (`card 0 <number> <count>`)
and writes them into the original's game after the staging (`h3mem.write_camp`: the entrance
tile's word and subclass). Ours plays Recruit as the engine's `HireAnswer::Buy` and Cancel as its
`Close` in-process, each listed (`command`, `refused`, `opened`).

**The University** (E24 M6 T6b, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.32): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py university [--only <id>] [--out <dir>] [--record] [--drawn]   # map/university/set.toml
```

A recording (`map/university/set.toml`: its id, a situation of that folder with Red's one hero
below a University's entrance; `step`, the arrow key that steps it on; `inputs`; `pointer`;
`differing`; `closed`) runs ours first for the engine's four skills (`h3-map-view university`'s
first line, `university <n> ...`: the engine draws its own at the map's start) and writes them
into the original's University (`h3mem.write_university`: the entrance tile word's bits 13 to 24
index the game's universities, game +0x4E3CC's array); then it is staged as a still, the pointer
parked (790, 595), the hero stepped by the key, the clock frozen once the dialog shows (its
vtable 0x643BD8); then each input (`hover`, `click`, `press`, `rpress` a spot: `ok`, `buy`,
`cancel`, `gold`, `chosen` the purchase's icon, `background`, `box` the OK of a box over the
dialog, `icon:<i>` a slot's icon, or `x,y` from the dialog's corner; `release`, `rrelease`; `key`
`enter` or `escape`), the frozen clock stepped 20 × 10 ms after each, `pointer` as the army
dialog's. Open: the boxes (the dialog's first, then a refused slot's box or a held popup) must be
ours' and the pixels inside them differ by `differing`. `closed = true`: the hero's skills
(`<number>:<level>` in its list's order) and the treasury after compared with ours' (`skills hero`,
`treasury`), its digest those lines'. Ours: `h3-map-view university` (the situation's map begun
by the engine in-process at the difficulty whose start its `resources` are, the hero stepped by
the engine's `MoveHero`, the engine's University in Red's colours, the same inputs, Buy and OK the
engine's `UniversityAnswer`s in-process; alone on black, the original's profile). `--record` and
`--drawn` as the army dialog's. A recording takes about 75 seconds. The situations pick a hero
whose class and skills give the engine's four the states wanted (the University's draw does not
move with the hero), and the poor one Impossible's zeros (the engine's treasury then the
original's).

**The start's combination** (E24 M6 T9, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.48; `h3start.py`):

```
python3 capture/h3map.py start [--only <id>] [--out <dir>] [--record] [--drawn]   # map/start/set.toml
```

A new game's artifact bonus that completes a combination asks before the map shows. A situation of
`map/start/` with `bonus = "artifact"` and `banned_artifacts` (every treasure but the missing part, so that
the bonus is that one) is begun as a single scenario with Red's bonus Artifact and the others' Gold pressed in
the advanced options (`h3drive.choose_starts`), the clock frozen at Begin. Open: the whole screen against ours
(`h3-map-view start`), the pointer's square masked, Enter held with `held`; with an `answer` the clock runs on
and what the hero wears once the map shows is compared.

**The Kingdom Overview** (E24 L10, `map-client-sub1`; `docs/epics/E24-design-last.md` §9.106;
`h3overview.py`): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py overview [--only <id>] [--out <dir>] [--record] [--drawn]   # map/overview/set.toml
```

A run (`map/overview/set.toml`: its id, a situation of that folder, `open` `button` or `key`, `steps`,
each shot's `why`) is staged as a still, the window opened by the panel's button or K, the clock
frozen once its fade in is over, the pointer parked (790, 595: over the resource bar, the window
covers the screen); then each step (`hover`, `click`, `press`, `rpress` a spot: `heroes`, `towns`,
`exit`, `flag-first` and the like, `mine:<r>`, `flag:<k>`, `resource:<r>`, a shown row's
`<row>:<name>` or `<row>:<name>:<k>` as `h3overview.ROW_ITEMS` and `ROW_INDEXED` name them, `#<id>`,
the topmost box's `ok`, `dismiss`, `upgrade`, `yes`, `no`, or `x,y`; `release`, `rrelease`,
`key:<name>`, `park`, `reopen` once it closed), the frozen clock stepped after each. **A run holds many
shots** (`shot:<name>`), one staging for all: the screen is compared whole, the cursor's square at the
pointer masked, a creature's picture drawn at the original's group and frame (`--shown`); a closed
window's shot compares where it left to (the map, or which town's screen). An item of a window hosted
over it (the hero's screen, the hire) is given by its point: ours finds ids in the overview and its own
boxes alone. `drawn.txt`: `<run>/<shot>`, the digest, the pointer, the picture's group and frame. Ours:
`h3-map-view overview`, the window play hosts over the engine's game in-process.

**The Hill Fort** (E24 M6 T6e, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.41; `h3hillfort.py`):
from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py hill-fort [--only <id>] [--out <dir>] [--record] [--drawn]   # map/hill-fort/set.toml
```

A recording (`map/hill-fort/set.toml`: its id, a situation of that folder with Red's one hero below
a Hill Fort (`AVXhilg0.def`, its entrance the anchor itself); `step`; `inputs`; `pointer`;
`differing`; `closed`) is staged as a still, the pointer parked (790, 595), the hero stepped by the
key, the clock frozen once the window shows (`h3mem.hill_fort`); then each input (`hover`, `click`,
`press`, `rpress` a spot: `ok` the topmost box's OK (a box's and the creature dialog's have the
window's id), `all`, `portrait`, `title`, `status`, a slot's `row:<i>` its button, `creature:<i>`,
`count:<i>`, `gold:<i>`, `second:<i>`, the sum's `sum:<r>`, or `x,y` from the window's corner;
`release`, `rrelease`; `key` `enter`, `escape`, `1` to `7`, `a`), the frozen clock stepped after
each. **A parked pointer empties the status line**, as the market's: a hover's recording keeps its
pointer. **A creature's portrait's centre lies above its count's box** (from 47 below the portrait's
top), whose press opens the same dialog and whose hover names nothing. Open: the boxes (the window's,
then a box's or a creature's dialog's over it), the rows' states and the whole's (ours' `rows` line)
must be ours' and the pixels inside differ by `differing`; a creature's dialog's picture is drawn at
the original's group and frame (`--type-shown`, kept in `drawn.txt`). `closed = true`: the hero's
army (`<slot>:<number>:<count>`) and Red's treasury after compared with ours'. Ours: `h3-map-view
hill-fort` (as the market's, the engine's `HillFortAnswer`s in-process). A situation's army takes
its slots from the first on (`map_army` leaves no gap). `--record` and `--drawn` as the army
dialog's.

**The quest log** (E24 L9, `map-client-sub1`; `docs/epics/E24-design-last.md` §9.94; `h3quests.py`): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py quest-log [--only <id>] [--out <dir>] [--record] [--drawn]   # map/quest-log/set.toml
```

A recording (`map/quest-log/set.toml`: its id, a situation of that folder whose `visits` are the quest
objects Red's heroes visited; `from`; `step`; `inputs`; `pointer`; `expired`; `differing`; `closed`) is
drawn by ours first: `h3-map-view quest-log` walks Red's heroes onto each visited object in the
engine (a hero beside its entrance: a Seer's Hut's is the tile west of its `at`, a Quest Guard's its
own) and prints each quest's text variant and seer, the engine's draws, which the harness writes into
the original's quests (its own differ). Then the original, staged as a still: `from = "panel"` steps
Red's first hero onto a quest object (**the harness's written bits do not light the button**, a real
visit's end does), closes its box and clicks the button, `"key"` presses Q, `"hero"` clicks the hero
screen's, `"meeting"` (`step` onto the other hero) the meeting's first hero's; the clock frozen, each
input given (`hover`, `click`, `press`, `rpress` a spot: `ok`, `row:<i>` or `x,y` from the box's corner;
`release`, `rrelease`; `key` `enter`, `escape`, `q`), the frozen clock stepped after each. Open: the box
(205, 32), 389 × 535, and the pixels inside, but for the background's clear ones (index 0, its torn
edge, where what lies under shows). `closed = true`: the original back on the screen it lay over.
`--record` and `--drawn` as the army dialog's; the checks without Wine: `python3 -m unittest
test_h3quests`.

**The market** (E24 M6 T6d1, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.37; since T6d2
a Freelancer's Guild's screen 4, §6.38; since T6d3a a Black Market's screen 2, §6.39; since T6d3b
a town's screen 3, §6.40): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py market [--only <id>] [--out <dir>] [--record] [--drawn]   # map/market/set.toml
```

A recording (`map/market/set.toml`: its id, a situation of that folder with Red's one hero below
a Trading Post (its entrance the anchor itself), a Freelancer's Guild (`avxfgld.def`, its
entrance one tile left of the anchor: `market-guild`, `market-lone`) or a Black Market
(`AVXmktb0.def`, its entrance the anchor: `market-black`), or since T6d3b a town of Red's with
its Marketplace and Artifact Merchants and Red's hero its visitor (`market-merchants`: `town` its
anchor in place of `step`; the town opened at the frozen clock as a fort's still opens it, its
Marketplace clicked (screen 0), then screen 0's button 18 and screen 2's 19: screen 3; ours'
`--town` and the two clicks before the inputs; no stock written); `step`; `inputs`; `pointer`;
`differing`; `closed`) runs ours first for the game's colours (`h3-map-view market`'s `before
<colour> ...` lines) and a Black Market's seven (its `stock` line: the engine's draw, which the
original's own never matches), then is staged as a still, **the map's one Black Market's record
written with ours' seven** (`h3mem.write_black_market`), the pointer parked (790, 595), the hero
stepped by the key, the clock frozen once the window's first screen shows (`h3mem.market`); each
player's treasury read; then each input (`hover`, `click`, `press`, `rpress` a spot: `trade`,
`max`, `ok`, `resources` and `transfer` the screens' buttons, `background`, `give:<r>` a left
frame, `take:<r>` a right one (screen 2's entry k's), `player:<k>` a recipient's frame,
`slot:<k>` screen 4's slot, `place:<p>` screen 3's place p's frame (0 to 17 the worn
positions, 18 to 22 the backpack's), `to-artifacts`, `to-sale`, `backpack-left`, `backpack-right`,
`bar-left` and `bar-right` the bar's arrows 8 in from its ends, or `x,y` from the window's corner;
`release`, `rrelease`; `key` `enter`, `escape`, `left` or `right`), the frozen clock stepped after
each; `told = true` an entry whose last box is screen 3's GENRLTXT 22 OK box over the window, or since
T6h the question of a purchase that completes a combination (`ok` its yes, `cancel` its no). **A parked
pointer empties the status line** (off the window the hint is none's): a hover's recording keeps
its pointer (`pointer = "keep"`). **A right press on screen 4's slot holds the creature dialog**
while the button is (the recording's last box the dialog's: the market is then no topmost
dialog); **on screen 2's entry its artifact's box** (`artifact_box`, a popup at y 28). Open: the
boxes must be ours' and the pixels inside them differ by `differing`. `closed = true`: Red's
treasury after compared with ours' and every colour's change (a computer's start may differ: the
change is the market's), at a guild the hero's army after too (ours' `army` line, the original's
hero's slots: `market_army`), at a Black Market and a town's screen 3 the hero's artifacts after (ours' `artifacts`
line, the worn ones' numbers sorted and the backpack's in order; the original's hero's positions
and backpack: `market_artifacts`), its digest ours' `before`, `stock`, `treasury`, `army` and
`artifacts` lines. Ours: `h3-map-view market` (the situation's map begun by the engine in-process at the
difficulty whose start its `resources` are, the engine's market in Red's colours, the creatures
by their original numbers (the battle's asset tables), the same inputs, Trade and OK the engine's
`MarketAnswer`s in-process, a right press on a slot the map's creature dialog held at (119, 20),
on an entry the artifact's box laid out as the hero screen's; alone on black, the original's
profile). `--record` and `--drawn` as the army dialog's. A recording takes about a minute (a
Black Market's about 20 to 40 seconds).

**The Altar of Sacrifice** (E24 M6 T6f, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.43 to
§6.45; `h3altar.py`): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py altar [--only <id>] [--out <dir>] [--record] [--drawn]   # map/altar/set.toml
```

A recording (`map/altar/set.toml`: its id, a situation of that folder with Red's one hero below an
Altar, its entrance the anchor; `step`; `inputs`; `differing`) is **one game with several shots**: the
hero stepped by the key, the clock frozen once the window shows, then each input (`hover`,
`click`, `press`, `rpress` a spot: an item's name (`h3altar.ALTAR_ITEMS`), `worn:<p>` the
original's worn position, `backpack:<i>`, `place:<k>` and `place-text:<k>` the altar's,
`slot:<s>` and `slot-text:<s>` the army's, `side:<s>` and `side-text:<s>` the altar's side's,
`bar-left`, `bar-right` or `x,y` from the window's corner; `release`, `rrelease`; `key` `enter`,
`escape`, `1` or `2`), the frozen clock stepped after each, and among them the shots: `shot` the
pointer parked at (790, 595) first (its line keeps its text: off the window no hover), `look` the
pointer left where it is (the cursor's square masked, a held artifact's 44 × 44 too). Each shot
is compared with ours drawn after the same inputs: the boxes (the window's, then what shows over
it) and the pixels inside them; **the facts** of the window while it is topmost (`h3mem.altar`: the
screen, the total, the artifact held, the slot selected, the bar's most, the status line, the
altar's places, the amounts) and of the hero (its worn artifacts, its backpack, its army, its
experience and level); the cursor (type 4: the artifact held). Closed: the hero's alone. A
level-up's draw is the original's own (`mem.level_up_box`), given to ours
(`--level-up <level>:<primary>:<left>,<right>`); its level is compared once its dialog closed (the
original counts it before, the engine at the answer). `drawn.txt` keeps the window's corner,
the level-ups and each shot's digest (`--record`, where every shot agrees); `--drawn` compares
ours alone (no Wine). A recording takes 30 to 90 seconds. **The game's disk check** (`h3drive`: it
ends the game when the free bytes modulo 4 GiB are few) is met on a full machine: free or fill the
disk a little. `altar-artifacts`' hero has eight skills at Expert so that no start's level
changes what it holds.

**The tavern** (E24 M6 T6c1b, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.34): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py tavern [--only <id>] [--out <dir>] [--record] [--drawn]   # map/tavern/set.toml
```

A recording (`map/tavern/set.toml`: its id, a situation of that folder with Red's hero below a
map Tavern's entrance; `step`; `inputs`, each `<ms>:<verb>[:<spot>]` at its millisecond after the
opening; `shots`; `missing`; `differing`; `closed`) runs ours first for the engine's two offers
(`h3-map-view tavern`'s `offer` lines) and writes them into Red's tavern (player +0x28, +0x2C;
`missing` makes one -1) and their heroes' records (experience, spell points, army: the original's
own draw differs); then it is staged as a still, hero speed 4 written, the pointer parked (790,
595) and the clock frozen; the arrow key held and the clock stepped one millisecond at a time
(each step waits for 500 clock reads) until the dialog shows (its vtable 0x643980); then the
clip's first change is found by the millisecond (130 to 136 ms on): the opening's 0 is 133 ms
before it (the dialog may show a millisecond after the clip began: the game held at the step's
millisecond, read a step late in most first runs). Each input (from 140 ms) and shot then at its
millisecond after the opening, the clock stepped there **one millisecond at a time** (the game's own clock's pace: the clip's frames come at their own
millisecond), an input given 0.4 s at the frozen clock before the next step. A shot dumps the
screen (`t<ms>.npy`) and reads the top dialog (the tavern's box, or a held hero screen's, vtable
0x63EAE8) and the status line's item 14 (the dialog's text, which the screen need not show:
MCL-Q224). The original's rumour (game +0x4E419) is found among RandTvrn.txt's rows and given to
ours (`--rumour text:<row>`); a rumour of another kind fails the recording (the situations' maps
have no rumours of their own; a leader's needs a later week). Compared: each shot's boxes and the
pixels inside them (the cursor's squares at every point the pointer visited masked: the original's
cursor may stay drawn where the pointer was while the clock stands), its status line; the closing
by the top dialog against ours' `answer`. `--record` writes ours' digests (`drawn.txt`) and the
rumours given (`rumours.txt`); `--drawn` ours alone against them, without Wine (`drawn` runs it
too). A recording takes about a minute (two for `wrap`, five seconds of steps).

**The hero screen** (E24 M6 T3b1, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.6): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py hero [--only <id>] [--out <dir>] [--record] [--drawn]   # map/hero/set.toml
```

A recording (`map/hero/set.toml`: its id, a situation of that folder; `hero`, Red's hero by its
place in the hero list, 0 the first; `open`, `map` or `list`; `differing`) is staged as a still,
the hero selected and its screen opened by a click on it on the map (`h3adv.open_hero_screen`) or,
once selected, on its portrait in the hero list; the clock frozen, the pointer parked off the
screen (790, 595) and the frozen clock stepped 20 × 10 ms; the screen dumped. The box (the
window's, (64, 7), 672 × 586) must be ours' and the pixels inside it differ by `differing`.
Ours: `h3-map-view hero` (the situation's map begun by the engine in-process, the hero's screen
from Red's view in Red's colours; alone on black, the original's profile; its box and the facts
it shows printed: the run keeps them in `facts.txt`). `--record` and `--drawn` as the army
dialog's. A recording takes about 50 seconds. A situation gives each hero its `experience` (a new
game draws it) and its artifacts in the map (`worn = []` none worn, the type's war machines off:
both games' heroes wear the Catapult alone, the engine's since E24 M6 T3b3, MCL-Q204);
a hero's `tight` is written into the original's record after the staging too (the original resets
every placed hero to loose, ADV-QUIRK-8). Since T3b2a (design §6.7) an entry's `inputs` move the
mouse in order (`hover:<x>,<y>`, a point from the screen's corner (64, 7)), the frozen clock
stepped 20 × 10 ms after each; then the pointer is parked off the screen again (the default, ours
given the park's move too: the status line emptied) or, with `pointer = "keep"`, kept at the last
point, the cursor's 48-pixel square masked from the comparison and the digest. Ours takes the same
points (`--input hover:<x>,<y>` on the screen) and prints the status line's text (`status <text>`
in `facts.txt`). Since T3b2b1 (design §6.8) a press may come last: `click:<x>,<y>` (the mouse
moved there, the frozen clock stepped, the left button clicked: its OK box; the pointer parked
after it, the box's cursor then off the boxes) or `rpress:<x>,<y>` (the right button pressed there
and held to the capture, released after the dump: its box without buttons, no cursor drawn); the
box it shows is waited for up to 3 s (none: the press shows nothing) and its box (the topmost
dialog's) compared beside the screen's, the pixels inside both counted. Ours takes the press
(`--input click:` or `rpress:`, no park after it: the box takes the move, the status line keeps
the press's hint) and prints the box's `box` line after the screen's; the digest covers both.
Since T3b2b2 (design §6.9) the topmost dialog a right press holds may be a dialog (the army's
creature dialog at (119, 20), a listed hero's quick view at (420, 370)) or a question's modal
yes/no box (a combination's in SoD), and `pointer = "keep"` masks the cursor's square after a
right press too: a question's box shows the cursor, as does a press that shows nothing (only a held
popup hides it).
Since T3c1a (design §6.10) a click may come anywhere in `inputs`, with Shift held through it too
(`sclick:<x>,<y>`), and a key (`key:<name>`: `enter`, `escape`, the hotkeys `l`, `t`, `b`, `d`,
`q`); only the right press stays last. The last input's box is waited for as before, each input's
top box kept as a stack (one closed drops those over it) and compared with ours' boxes (`box`
lines: the screen's, then each window over it); the modal creature dialog's picture's group and
frame read at the capture (item 201) and given to ours (`--shown <group>,<frame>`, kept in
`drawn.txt` after the digest). After the inputs the hero's army slot by slot and its flags (+0x48:
bit 0 tight, bit 1 tactics) are read and compared with ours' `army`, `formation` and `tactics`
lines (the engine's after its commands: `h3-map-view hero` plays each in-process); a difference is
`CHANGED`. Ours takes the park's move after any last input but a right press.
Since T3c2b1 (design §6.13) the right button may be pressed and released anywhere
(`rclick:<x>,<y>`: a combination's question stays, modal, for a click on its yes or no); while a
drop's question shows, the original's hero wears the dropped artifact already, and ours prints its
artifacts with the drop's move applied to a copy of the engine's state.
Since T9 (design §6.59) the left button may go down and up apart (`press:<x>,<y>`, `release:<x>,<y>`:
a press let go over another item), and an entry's `step` (an arrow) first steps the hero onto an
object beside it (an event's luck, a Spell Scroll), its boxes closed by Enter in the original.

**The meeting** (E24 M6 T4b1, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.16): from
`clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py meeting [--only <id>] [--out <dir>] [--record] [--drawn]   # map/meeting/set.toml
```

A recording (`map/meeting/set.toml`: its id, a situation of that folder; `hero`, Red's visitor by
its place in the hero list (the types' order), 0 the first; `step`, the arrow key onto another of
Red's heroes beside it; `inputs`; `pointer`; `differing`) is staged as a still, the visitor
selected, the pointer put at (790, 595) and the arrow key pressed: the exchange screen (its vtable
0x642428, the box the whole screen) waited for, the clock frozen, the frozen clock stepped 20 ×
10 ms. Each input (`hover:<x>,<y>`, a point on the screen) moves the mouse there, the frozen clock
stepped after it; then the pointer is parked at (790, 595) again, over OK (the line emptied), or
with `pointer = "keep"` kept at the last point. The cursor's 48-pixel square is masked where it
shows (the park's too: it lies over the screen). Ours: `h3-map-view meeting` (the situation's map
begun by the engine, the visitor stepped by the engine's `MoveHero` onto the other: its meeting;
the screen from Red's view; a line of facts per side, `status <text>`, kept in `facts.txt`),
given the same points and the park's move. `--record` and `--drawn` as the hero screen's. A
recording takes about 45 seconds. The pointer waits over OK as the screen opens and the screen
sends no hover of its own, so a first move over a skill place past the visitor's skills shows
the open's message buffer (the visited hero's last count, `hover-skill-open`).

Since T4b2a (design §6.17) `inputs` take the hero screen's verbs too: `click:<x>,<y>` (the left
button), `rpress:<x>,<y>` (the right button held to the capture: last alone), `rclick:<x>,<y>`
(pressed and released: a question stays) and `key:enter` or `key:escape`. The last press's box
is waited for (3 s; none: the press shows nothing) and the boxes are kept as a stack (the
screen's, then a box, the creature dialog at (119, 20) or a portrait's hero screen at (64, 7)),
compared with ours' in order. The pointer is parked after the inputs unless kept or held by a
right press (since T6h over the modal creature dialog too: its description, the third box): a
held box hides the cursor, so nothing is masked then, but a right press that shows
nothing keeps it where it is (`pointer = "keep"` masks it there, `rpress-quests`). Ours gives a
portrait's hero screen the inputs after its press until it closes (the hero screen's own
handling), then lays the meeting out again and moves the mouse over it at the pointer's place.

Since T9 (design §6.61) the chat's: `key:tab`, `key:f1`, `key:f2`, `type:<text>` (letters, digits
and spaces, one key each) and `wait:<ms>` (the frozen clock stepped: a line's 20 s). Ours takes them
through the map's own chat, the player's name empty as in the harness' single game.

Since T4b2b (design §6.18) `inputs` take Shift's click too (`sclick:<x>,<y>`), and after the
inputs both heroes' records are read (the visitor's and Red's other hero: the army slot by slot,
the worn artifacts by position in the original's order, the backpack) with the cursor
(`held_artifact`'s type 4 and frame), compared with ours' `left army`, `left artifacts`, `left
bag`, the same `right` lines and `cursor` (a difference is `CHANGED`; ours plays every command in
the engine in-process). Ours gets the pointer's place after the inputs (`--pointer`: the kept
point or the park) and draws an artifact held on the cursor there, so a held cursor is compared,
not masked; the modal creature dialog's picture is read at the capture (as the hero screen's) and
given to ours (`--shown`, kept in `drawn.txt` after the digest). An entry with `closed = true`
ends with the screen closed (OK's click or `key:enter`): no pixels, both heroes after it compared
alone, its digest those lines'.

Since T4b3b (design §6.19) the visited hero is the hero of any colour on the tile beside the
visitor that way (`meeting_visited`: Red's other, or an ally's, `meeting-ally`: Blue on Red's
team, Tan's hero of another team far off), its records read as Red's; ours shows an ally's hero
from Red's view while the meeting is open and reads its artifacts after OK's close in its owner's
view. The ally's combinations' questions (MCL-Q213, a deliberate deviation) are not recorded.


**A game that plays itself** (E24's last task, the soak, `map-client-sub1`; `h3_map_client::soak`): from `clients/`,
after `cargo build --release -p h3-map-client`,

```
target/release/h3-map-view soak [<map.h3m or a folder>]... [--from <i>] [--every <n>] [--days 28] [--seed 1]
    [--humans 1] [--computers fair|faithful|idle] [--quick yes|no] [--duration <0-10>] [--wide] [--seconds <n>] [--out out/soak] [--install <dir>]
```

plays the installation's maps (or those given) for some weeks each by play's own path: its session, timeline, window
loop, hosted windows and battles, in a window with no display whose clock moves only in its waits, so a day takes about
a second. A player drawn from the seed gives the mouse and the keys: two clicks onto what a hero reaches (at times
stopped, at times past the day), arrow keys, the panels, the lists, every window opened, pressed at where a press changed
it before and closed again, Escape and its question, Auto Combat or Quick Combat, End Turn. At rest it holds what the map shows against the seat's
view drawn afresh (tiles, objects, heroes, boats, lists, resources, Next Hero, each own hero's tile and facing) and that
against the engine; a finding is also a line of play's report that tells of a refusal or a failure, a walk the view
offered that did nothing, a pass of more than 400 ms of the thread's own time, a window or a map that does not come to
rest, an error, a panic. Each map's findings stand in `<out>/<map>-h<humans>-s<seed>.txt` with the command that plays it
again, the last lines of play's report by each finding and the steps, its replay beside it (`.toml`) and each human's record
(`.<colour>.jsonl`, for `h3-map-view record`; some megabytes: delete them after use); `--duration` is a turn's time as `play` has it (0: a minute); `--wide` presses the rarer keys too (N, L, T, P, I, D, and Escape in another's turn); `lines-*.txt` counts the kinds of the report's lines. The game is the
seed's to its end, whatever the machine's speed, so a mended fault is tried by the same command. No original file is
written; it needs the installation copy.

**The spell book on the map** (E24 M6 T5c1, `map-client-sub1`; `docs/epics/E24-design-m6.md`
§6.21): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py book [--only <id>] [--out <dir>] [--record] [--drawn]   # map/book/set.toml
```

A recording (`map/book/set.toml`: its id, a situation of that folder; `hero`, Red's hero by its
place in the hero list; `inputs`; `pointer`; `differing`) is staged as a still, the hero selected,
the pointer put at (790, 595) and C pressed: the cast button's book (kind 1), its vtable 0x641DCC
on top (`Mem.spell_book`), waited for, the clock frozen, the frozen clock stepped 20 × 10 ms. Its
inputs are the hero screen's verbs at points from the book's corner (90, 2) (`hover:`, `click:`,
`rpress:` held to the capture and last alone, `rclick:`) and its keys (`key:enter`, `escape`, `a`,
`c`, `left`, `right`, `up`, `down`; with the book closed `key:c` opens it again, waited for), the
frozen clock stepped after each; the last press's box waited for (3 s). The boxes are kept as a
stack (the book's (90, 2), 620 × 595, then a box over it) while the book shows: the topmost
dialog or one under it (H3API's lastDlg, +0xC) has the book's vtable; none once it closed. After
the inputs the pointer is parked at (790, 595) again (off the book: its hover over nothing empties
the status line), kept (`pointer = "keep"`: the cursor's square masked) or held by a right press
(no cursor). The book's places (its +0x7C, under a box too) are read and compared with ours'
`places` line, and a click that closed the book on a spell names it as `cast <spell>`: the
window manager's +0x38, or the spell whose target dialog is on top (Dimension Door's and Scuttle
Boat's set +0x38 to −1 as they open: `BOOK_TARGETS`). **The page turns** (E24 M6 T9, design-m6 §6.58):
an entry with `animated = true` turns the option Animate SpellBook on in memory (`setup.sh`'s registry
has it off) once the book shows, so a turn plays its clip (the run directory's `VIDEO.VID` needs
`battle-videos.vid`'s two); its clock is stepped by `wait:<ms>` alone, 10 ms a step (no settling after
an input), and `pointer = "hidden"` compares the whole box: the clip hides the cursor. Ours: `h3-map-view
book` (the situation's map begun by the engine in-process, the book of Red's hero from the
engine's `book_spells`; alone on black, the original's profile; its lines kept in `facts.txt`),
given the same points and the park's move; the pixels inside the boxes compared (the book's
shadow, outside its box, is not). A recording takes about 50 seconds. The hero screen's book
(kind 2) is recorded by `h3map.py hero`: the worn Spell Book's `click:567,325` among the inputs,
the book's box after the screen's, its places compared after the hero's lines; its keys are the
hero set's verbs too (avoid `key:enter` and `key:escape` there: the set reads them as the screen's
close).

**The adventure options and the puzzle map** (E24 L8, `map-client-sub1`; `docs/epics/E24-design-last.md` §9.80, §9.82;
`h3screens.py`): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py screens [--only <id>] [--out <dir>] [--record] [--drawn]   # map/screens/set.toml
```

A recording (its id, a situation of `map/screens/`, `window` `options` or `puzzle`, its `inputs`) is staged as a still,
the mouse parked, the clock frozen, then the window opened by its key (A or P). Before a puzzle's P the marks of Red's on
the map's first `visited` Obelisks are written (game +0x4E3E9), and the faction whose puzzle it is (+0x1F6B0). With an
uncovered piece the pieces dissolve in the original's own loop, which waits on the clock: 220 ms a step, `step` of them
for a still of it, eight for the whole. Ours (`h3-map-view options` or `puzzle`) is drawn from the original's live part
read then; its puzzle is the engine's, of the game the same map begins, after Red's hero walked onto as many Obelisks
(`script.txt`), so a recording compares the engine's pieces, view and pictures too. What the
engine never tells (decision 284) ours is given for the comparison alone: the cross on the Grail's tile and the view's
place on the map (for its objects' phases), reckoned from the situation's Grail (`origin`). The palettes' cycles and the
objects' frame step are read as the window opens, before the dissolve moves the clock. `--capture`, `--reuse`, `--record` and `--drawn` as the view of the world's.

**The view of the world** (E24 M6 T6g, `map-client-sub1`; `docs/epics/E24-design-m6.md` §6.46;
`h3world.py`): from `clients/`, after `cargo build --release -p h3-map-client`,

```
python3 capture/h3map.py world [--only <id>] [--out <dir>] [--record] [--drawn]   # map/world/set.toml
```

A recording (`map/world/set.toml`: its id, a situation of that folder, `spell`, `mastery`, `hero`,
`by`, `inputs`, `differing`) is staged as a still. With a spell the hero is selected and his book
opened by C (as the book's recordings), the clock frozen, the spell clicked; without one V opens the
plain view (`adventure_key`'s, no reveal) with the pointer already on the date (700, 580). `by = "flags"`
opens the plain view, writes the cast's six flags (0x6AAB68 to 0x6AAC30) and clicks x2 again: a
shipped map's hero needs no book, no skill and no points for it. The window is on top when the
topmost dialog's vtable is 0x643C54; the inputs (`click:`, `press:` held to the capture without a
`release`, `move:`, `key:`, `keydown:`; a button by its name, `map:<x>,<y>` from the minimap's
corner) are given at the frozen clock, which never steps: the palettes' tick and the objects' step
stand. The part of the map shown is read from the dialog (+0x6C the corner, +0x70 the columns, +0x74
the rows) and compared with ours' last `part` line, then the whole screen (800 × 600) with ours:
`h3-map-view world`, the still drawn from the original's live part read then and the window over
it, the reveals from the whole map (play draws them from the engine's facts, design-m6 §6.47). An
entry whose last input closes the window is compared as a still (`h3-map-view render`), with the
hero's spell points before and after and the explored tiles, which stay. The cursor is not drawn
again on the frozen clock: ours has it where the original's mouse manager holds it. A recording
takes about 15 seconds. `--capture` takes the original's side alone and `--reuse` compares ours with
it, so that a change of ours needs no Wine; `drawn` runs `--drawn`.

## The shell's screens

E27 M1 T2 (*provisional*; the catalogue: `docs/epics/E27-design.md` §2 to §5, each section's "For
T2's captures"). `h3shell.py` plays recipes from the game's start to the screens outside play
(the start's clips, the menus, the scenario screen, the options, the end of a scenario) and keeps
their shots, so M2 to M4 compare the shell's drawing with them. From `clients/capture/`:

```
python3 h3shell.py run [--group menus,start] [--only menu-main] [--record]   # each recipe twice
python3 h3shell.py play menu-main [--keep]       # one run; --keep leaves the game on its last screen
python3 h3shell.py learn menus load_game_menu --in 114,312,413,359   # probes, the display as it is
python3 h3shell.py list
python3 h3shell.py drawn [--group menus] [--only menu-main] [--record]   # the viewer's side, no Wine
```

- **A recipe** (`shell/<group>.toml`, `[[recipe]]`): `id`, `what` (the catalogue's section),
  `registry` (dwords over the base settings), `maps` (`"all"`, the default: the 160 shipped maps;
  or a list; since E27 M3 T2c `[[recipe.made]]` tables add maps of the harness's own: `file` (its
  name, listed in `maps`), `from` (the shipped map copied), `name` and `description` (the header's,
  ours), written by `made_map` into the run's `Maps/` at each run and into `drawn`'s folder, the
  viewer given their paths in `--maps`; never kept, never committed), `games` (files of
  `original-data/games/`), since E27 M4 T4a `makes` (a maker recipe's saves, left by the original
  in its run's `Games/` and copied to `clients/out/shell/games/<id>/`, local) and `made_games`
  (`[[recipe.made_games]]`: `by`, the maker, and `file`: the run's saves from there, the maker
  played first when they are missing or its recipe changed; a save's bytes differ from run to
  run, so none is kept or committed; since E27 M4 T4b1 `drawn` gives the viewer the client's saves
  of the same names, made by `h3-client save` (`h3-view save` until E27's shell crate) on the maker's first map with its `viewer` table,
  `difficulty` and `day`, left out of the maker's digest, into the run's own `--games` folder,
  empty without them), `tz` (the run's time zone, default UTC: Wine's local time is
  `TZ`'s, the load and save lists show a save's local time; a zone without daylight saving time,
  since the original converts by the present offset), `backgrounds` (the scenario screen's
  background as the original drew it at each opening, 0 or 1: the viewer's alone, E27 M3 T1a),
  `input_step` and `steps` (the docstring's
  `STEPS`: `until`, `check`, `step` (in increments: `step:<ms>:<by>`), `move`, `click`,
  `down`/`up`, `right`/`right-up`, `key`, `type`, `press`/`point` a dialog's button by its probes,
  `until-button`, `shot`, `clip`, `clip-until`; for a load, `settle` (the next input's real-time
  pause), `click-wait` and `wait`; `games-time` (the saves' file times, since E27 M4 T4a one file's
  with `games-time:<s>:<file>`); `key-hold:<key>:<s>` (E27 M4 T4a: a key held `<s>` seconds of
  real time with the display's auto-repeat on, 660 ms then 25 a second: a held key's repeats,
  their count by real time, so a recipe holds long enough that it no longer matters; each run
  otherwise starts with the auto-repeat off); `poke` (bytes into the
  game's memory, only to bring about what the original then shows itself: an end's condition
  met). Each run starts afresh: the settings key removed and written again from
  `setup.sh`'s `h3.reg` with `First Time` 0 and `Bink Video` 1 (the Bink copies of the start's
  clips; a recipe sets 0 for the Smacker ones), then the recipe's values; no `HiScore.dat`; the
  recipe's maps and saves; the pointer parked at (400, 300).
- **The clock** is frozen from the game's first read (`xdd.dll`'s `H3FROZEN`, at 1 000 000 ms;
  times are counted from it), so a run's every time is the same in each run: the main menu shows
  at 0 ms. Time passes only by the recipe: `until` steps it 10 ms at a time, `clip` keeps every
  changed screen while stepping it, and each input moves it on by `input_step` (default 100 ms):
  the game redraws its cursor at the pointer only on a later tick (a move shows no cursor until
  the clock moves on some 50 ms), the buttons' hover at once. A clip's frames are due from the
  last one shown, so their times depend on the step: the 3DO logo is recorded at 1 ms steps, the
  rest at 10 ms.
- **Twice:** `run` plays each recipe twice and compares every shot's pixels and time and every
  clip's frames (`differs`: the box and count of the pixels that differ; a recipe whose runs
  differ lacks a step, such as an input taken in real time). The shots stay in
  `clients/out/shell/<id>/run1/`, `run2/` (`<shot>.npz`, a clip's `<name>/t<ms>.npz` and
  `<name>.txt`; never in git). `--record` writes `shell/kept/<group>.txt`: per shot
  `<id> <shot> t<ms> <digest>`, per clip `<id> <clip> clip <frames>@<first>-<last> <digest>`;
  a later `run` says `ok`, `CHANGED` or `new` against it. Record again after a harness change that
  can alter the original's side (as point 4 above).
- **Probes:** a group's screens in `shell/<group>.screens.toml` (`learn`, h3drive's grid of 12
  points that kept their value; with the clock frozen every point does, so give `--in` a box that
  differs from every other screen: Load Game's menu is New Game's but for its title picture);
  `screens.toml`'s and the buttons' (`[button.ok]`, `[button.cancel]`) are shared.
- **Two instances:** `H3_RUN`, `WINEPREFIX` and `H3_DISPLAY` as for `h3drive.py` (each instance's
  `setup.sh` first); a run ends its own instance's wineserver at each start.
- **A Wine trace** (E24 M8 T7a): `H3_WINEDEBUG` gives the game Wine's debug channels (default
  none), written to the run's `wine.log`; `+dplay,+dpwsockx` showed why the network group
  (`shell/network.toml`) stops at what needs a session: Wine 9.0's TCP/IP provider lists and opens
  none (`docs/epics/E24-design-m8.md` §8.40, "Recordings (M8 T7a)"; the rest is a hand kit).
- **Before the first step** the run waits for the game's idle loop and for the first screen to
  stay unchanged for a second of real time (the main menu shows at 0 ms; a first step given before
  it was drawn showed it at 10 ms).
- **Sound** (E27 M2 T4): a recipe with `sound = true` runs as h3drive's sound runs (below,
  "Sound": Wine's ALSA driver over the null sink, the effects at volume 5, the samples on the
  virtual clock); each sample started is kept as `<id> sound<k> t<ms> ch<channel> <length>ms
  x<loops>` after the recipe's shots (`menu-sound`: the menus' presses). Since E27 M2 T6a `drawn`
  compares them with the viewer's `sample <file> t<ms> ch<k> <length>ms x<loops>` lines (the
  presses' samples on category 3's handles, numbered as `xdd.dll` numbers the original's:
  `h3_view::shell::samples`).
- **Masks** (E27 M2 T4): `mask:<x0>,<y0>,<x1>,<y1>` leaves its box (x1, y1 excluded) out of the
  digests of every later shot and clip, the original's and the viewer's (`drawn`), until
  `unmask`: what the machine draws, TCP/IP's address in `mp-tcp`. A mask changes the recipe's
  kept digests: record it again.
- **The viewer's side** (E27 M2 T4; from `clients/` after `cargo build --release -p
  h3-client`, `h3-battle-client` until E27's shell crate): `drawn` gives each recipe's steps (the
  masks left out) to `h3-client shell --steps <file> --frames <dir>` (`--no-intro` unless the recipe sets `Show Intro`; since M2 T5a
  `--video-quality low` for its `Bink Video = 0`), which plays
  them on the shell's own clock as `run` passes the original's (an input then 100 ms, `until` and
  clips in 10 ms steps) and writes each shot's 5-6-5 frame (`.565`); each shot and clip is then
  compared with the original's kept line (`exact`: the same digest at the same time; else the
  time, or the count and box of the pixels that differ when a `run`'s frames are in
  `clients/out/shell/<id>/run1/`) and with the viewer's own record, `shell/drawn.txt` (`same`;
  `CHANGED`, `new`, `GONE` fail; `--record` writes it). The viewer stops a recipe at a step it
  cannot take, and says which and why: the harness's own (`poke`, `freeze`; since E27 M4 T4b1 it
  takes `games-time`, its saves' times, and `key-hold`, the presses Xvfb's repeat gives in the
  hold: 1 under 660 ms, then one each 40 ms, `replay::held_presses`), a
  screen name it does not know, a screen not built yet, a press or a key on a screen built at
  rest (each names the task that builds it). Since E27 M4 T1b `press`, `point` and
  `until-button` find a button of an original's box the viewer shows (High Scores' Reset
  question) where the probes `[button.ok]` and `[button.cancel]` find it (their 66 × 33 and 66 ×
  32 from the button's frame, a pixel up and left of the button), and stop the recipe when it
  does not show (`no-button`). Its
  frames stay in `clients/out/shell-drawn/<id>/` (`frames/`, `steps.txt`, `verdicts.txt`). A
  change to the shell's drawing runs `drawn` and records it; `run` only when the harness's side
  changes or a recipe is added.
- **Into play** (E27 M5 T1c1, decisions 87, 88): at a begun game's black (Begin's loading screen
  faded out) the viewer plays the rest of the recipe in the map client's own play, in a window
  with no display (`h3_sdl::Window::headless`) on the recipe's clock: an input's events as
  `xdotool` gives them then 100 ms, `until`, `until-button` and clips each 10 ms, `step` its
  time; play's screens and buttons by `screens.toml`'s probes (`drawn` gives `--probes`: the
  `adventure` screen, `[button.ok]`), in its frames narrowed to 5-6-5, the cursor drawn in them.
  The shell's settings are the recipe's registry (E27 M5 T2b1: `drawn` writes setup.sh's
  values, the harness's and the recipe's, with the effects' volume `Game.start` writes, into the
  run's `settings.toml` as the client's `[battle]` and `[system]` tables, `--settings`); a poke of
  a setting (design §4.5's addresses) is the shell's setting as play's next dialog opens; a
  `games-time` the time Save's screen in play lists the saves at (E27 M5 T4b; Save writes into
  the run's `--games`, where it lists them again).
  It stops at a `game+` poke (the end's conditions) unless the recipe names its end facts after
  the last box (E27 M5 T6a, `over:lost:<x>,<y>`, a step the harness passes over: the game over,
  lost, the pointer where that box's OK left the original's; T6b's `over:won:<x>,<y>:<days>,<base>,
  <total>,<difficulty>`, won with the score the original's score screen showed): then play's steps
  from the poke to the facts are passed over (`drawn` prints "passed over"; an input's step moves
  the clock, a passed press moves play's pointer to the facts' point), and play ends there with
  the lost or won screen after its fade. It stops at
  play's end by the game over or its refusal before the recipe's (`play-ended`, `play refused`;
  play's end by a request goes on in the shell's replay, E27 M5 T3a: after the fade of play's
  last frame, T3b, a restart's loading screen and the game begun again with the next seed). A single game's first
  box (the map's timed events of day 1, which play does not show yet: `MCL-STUB-8`) is passed
  over: its OK's press finds no box before play's first input, so no input is given and the
  clock moves on by the input's step (`drawn` prints "passed over"); a hot seat's likewise after
  its first cover's input (E27 M5 T6b, decision 111). Every replayed game has the
  seed 0, so the engine's draws are not the original's, nor are the map's animated objects (the
  original draws each one's phase at the map's load): an in-play shot masks both (E27 M5 T1c2,
  `opt-first`'s `map`: measured against the original's frames, `run --once` then `drawn`, and a
  clip of the map's animation on both sides; `unmask` before shots the masks would hide, as a
  dialog over the map). Since E27 M5 T2a play fades a single game's map in after the black as
  the original (decisions 89, 90: two 50-ms steps, the map whole 100 ms after it, the cursor at
  Begin's click), so its shots fall at the original's times; its objects' redraws still run from
  its fade's end, the original's from the first box's close (`MCL-STUB-8`: masked). The
  original's waits on a sample (a hot seat's cover after its OK, `NewWeek.wav`) do not happen in
  these runs (no sound driver, the effects at 0). A change in the map client's window loop moves
  these shots too: `drawn --group options,scenario,advanced,end` after one.
- **Limits:** the loading bar's steps (`loadprog.def`), Restart's bar and the lost screen's 1.5 s
  wait run while the game reads no clock or by real time: a shot taken once it is idle shows the
  bar full, and a key inside the wait cannot be timed. The lost screen's wait moves the clock on
  a step while Wine has not drawn the end fade's black (E27 M5 T6a: at 10 ms steps every run, the
  black and the clip's first wait at the next step; the viewer's replay takes the same). `Game.start` writes `Sound Volume` 0 after
  the recipe's settings (`sound_settings`; 5 with `sound`): a recipe that needs another writes the game's setting
  in memory. TCP/IP's stage 2 shows the machine's address, masked in its digests (`mask`).
  The recorded groups and what they cover: `docs/epics/E27-design.md` §6.

## The random map's oracle

E14 T1b1 (*provisional*; the rmg lane's `docs/lanes/rmg/ORACLE.md` has the method and what it
showed). `h3rmg.py` runs as `h3shell.py`'s recipes run (a fresh start, the clock frozen) with
`H3TIME` set to the case's seed: `xdd.dll` (`xdd.c` section 9) points `Heroes3.exe`'s
`GetLocalTime` and `GetSystemTime` imports at that date, fixed (the C library's `time()`, whose
one caller is the generator's seeding, reads both; the runs' `TZ=UTC` makes `time()` the date's
seconds), and the ack's seventeenth field counts the two imports hooked. The driver makes the run
directory's `random_maps/` afresh (the shell's runs have none: Begin then fails with GENRLTXT 750),
presses the tab's choices (none Random; `adv-random`'s points), Begin, waits for a whole gzip
file there (2 to 3 s), checks the seed and choices its description names, and keeps it in
`clients/out/rmg/<case>/` (never in git). `--again` makes a second map in the same game (the
adventure map's System Options at (727, 309), Main Menu at (565, 437), the question's OK); the
tab shows two levels at each opening of the scenario screen.

The phase oracle (E14 T1b2, `--phases`): with `H3RMG` set as well, `xdd.dll` (`xdd.c` section
10) enters the C library's `rand` through its own copy, which logs every draw of the generator's
thread from its `srand` to `rmg_write_map`'s return with the call's address, and puts 18 of the
generator's calls through two thunks that mark the steps in the log and dump the generator's
cells after each step, into the run's clock folder (`rmg<g>.draws`, `rmg<g>-<step>.cells`; the
formats in `xdd.c`); the ack's eighteenth field counts the hooks placed (19). The driver waits for
the log's `end` line after the map, keeps the log's and the dumps' digests in `rmg/phases.txt`, and
`phases` sets the logs against survey §2.6's sites per step. The memory record `rmg<g>.memory`
(E14 T3a, T3c) adds the x87 control word, step 2's zone bytes (`rmg/zones.txt`) and the zone
generators after each step (`rmg/layout.txt` keeps step 1's); `h3-pack-rmg`'s tests compare the
port with `phases.txt` and `layout.txt`. Past the screen (E14 T7e, with or without `H3RMG`):
`H3RMGVERSION` (0 RoE, 1 AB, 2 SoD) and `H3RMGTOWN` (`<colour>:<town>`, comma-separated) put
`random_map_generate`'s call of `rmg_run` through a thunk that writes them into the parameters
(the ack's eighteenth field one more); a case's `version` and `towns`, `one --version --towns`.

```
python3 h3rmg.py one --seed <s> [--size M] [--levels 2] [--players 2] [--teams 0] [--computers 0] [--computer-teams 0] [--water normal] [--monsters normal] [--version roe|ab|sod] [--towns <c>:<t>,...] [--again] [--before "<step>;..."] [--phases]
python3 h3rmg.py corpus [--only <id>,...] [--twice] [--again] [--phases] [--record]   # rmg/corpus.toml against rmg/kept.txt (and rmg/phases.txt)
python3 h3rmg.py phases [--only <id>,...] [--runs]                                     # the logs per step against survey §2.6
python3 h3rmg.py read                                                                  # h3_map's reader over the corpus's maps
python3 h3rmg.py templates                                                             # each case's template from either rmg.txt
```

## The computer's trace (E31 T2k)

*Provisional* (the ai lane; `docs/epics/E31-design.md` §1, trace T-A). The original's computer
player plays a trace map's first days in hot seat while Red and Blue only end their turns
(`h3adv.end_turn`); its turn runs without waiting for the clock when no human sees its heroes, so
the memory cannot be polled during it. With `H3AI` set, `xdd.dll` (`xdd.c` section 12) puts 15 of
the turn's calls through a thunk on its own stack (each only where its bytes are the call the
table names; the ack's nineteenth field counts them): `ai_player_turn` (0x408BD8),
`ai_turn_start` (0x525F01), `ai_hero_turn`'s two passes (0x525F9F, 0x526194), `ai_turn_middle`
(0x525FCA), `ai_town_visit` (0x526262), `ai_hero_destination`'s search and the walk's replan
(0x526878, 0x430359), `ai_hero_walk` (0x5269D0), the noise's draw (0x42FBE9, below) and, since
E31 T4e2, `adventure_battle`'s quick battle (0x4AD5EE, below) and, since E31 T5h, the Grail's
(`player_puzzle_target` at 0x4298FE, its refresh at 0x4A9930 and 0x40F153, `hero_dig` at
0x42FFF2; "Trace T-B" below). Each
logs a line into the clock folder's
`ai.log` (`<event> <site> <fields> <hex dumps>`; the format in `xdd.c`): the player's, the
computer's (`ai_player_records` 0x692950 + 0x98 × colour) and the heroes' records raw, the
returned `ai_candidate` and the hero's +0x35 to +0x43. `h3mem.decode_hero`, `decode_player` and
`decode_ai_record` read the raw records as `Mem.hero` reads the live one (the hero's destination,
points beyond, must-go, patrol, done mark, threat and experience weight too).

**The noise forced** (part 2). `ai_candidate_score` 0x42F980 draws its noise from the game's
generator (`random_between(1, 25)` + 75 at 0x42FBE9), so after the first noise-bound choice the
two sides part. The hook at 0x42FBE9 logs each draw, `noise 42FBE9 <value> forced|real <tile>`
(the value as `random_between` returns it; the candidate's packed tile, read through the
caller's `ebp - 4`), before its search's `search-end`. With `H3AINOISE` naming a file (one value
a line) the call returns the file's next value instead of calling `random_between` (the
generator is not drawn from), logged `forced`; once the values are used up, and without
`H3AINOISE`, the real draw, logged `real`. `run --noise <engine trace.jsonl>` writes the
engine's draws (`h3 ai trace`'s searches' `draws`, every day in order) into `<out>/noise.txt`
and passes it: if the port draws as many values in the same order, every destination must then
be equal. The start state also keeps the 28 bytes at 0x6A8BB8 (`superseded_buildings`' first
row, which `building_cost` 0x5C1080 reads as the Conflux's Grail building's cost) as seven i32
(`before_sync.superseded_row`).

**The fights** (E31 T4e2). A battle with no human side is not fought: `adventure_battle` calls
`ai_quick_battle` 0x4270C0 at 0x4AD5EE (the simulated combat and two factor draws decide it), so
the hook there logs `battle <site> <attacker> <defender or -1> <attacker's record> <army>` before
and `battle-end <site> <attacker> <result> <attacker's record> <army>` after (the army the
defenders', seven ids then seven counts). `parse` makes them a `fight` event of the hero's turn
(the guards summed by creature, won, the army and experience before and after); `h3 ai trace`
fights the engine's battles as `h3_sim::computer::play` does (`h3_sim::computer::battle_command`)
and records each the same way, with its tile; `diff` compares each hero turn's fights (`.f<n>`
rows: the guards, the result, the army after, the experience gained). The engine numbers AB's
creatures after the base's 123 (a Peasant, the original's 139, is its 140): `diff` maps the
engine's ids to the original's from the core packs' `# original id` comments
(`original_creatures`). A beaten monster (class 54) counts as taken in the end state's objects.
T-A's guards are one-sided (AI-Q52): the heroes lose nothing in either battle.

`h3trace.py run` compiles the map when missing (`experiments/specs/E31-trace-a.toml`), runs `h3
ai trace` for the engine's side unless `--engine` names its lines (T-A for seven days since E31
T4e2, its four guards fought on days 2 to 5), starts the map in hot seat at
Normal (checked in memory) with every starting bonus Gold and the game's generator seeded
(`--seed`, default 1: two runs of one seed log the same turns, unseeded ones part at the first
noisy choice), reads the start state at Red's day 1 and makes the setup's draws the engine's:
Tan's heroes' primary skills and spell points (drawn by their levels at load, GAM-SET-002) and
the Treasure Chests' words (the engine's draw). Then each day Red's and Blue's turns are ended
and the state read again at Red's next turn. The log becomes `trace.json`: per computer turn the
start's records, each hero's turn with its searches and walks (ends, points, the treasury,
experience and army before and after), the town visits, the middle and the end state, in the
structure `h3 ai trace` prints. `diff` writes a table a day (`target/e31-t2k/diff.md`): the
start's records to the bit (the weights as f64 bit patterns on both sides), each hero's k-th
turn of the day against the other side's, each search's destination (noise-bound: the engine's
two best rates before the noise within 100/76, then only the original's destination among the
engine's candidates; with the original's draws all forced, in full: `equal (forced)` or
different), its draw count (`.draws`: a different count, or other tiles, means other candidates
were scored; the tiles one side alone scored are named), each walk's end, points and visit, the
end state; each different row's
class and reading from `notes.json`, else the earlier root it follows. `--no-grail-cost` is a
diagnostic: it zeroes the Grail building's cost in the original's table (T2k's first
difference), so that a comparison goes past it. The traces are original output: `target/`, never
git.

**Trace T-C** (E31 T3g, `--trace c`): the towns' map `experiments/specs/E31-trace-c.toml` at
Hard for seven days (Tan's Castle with a Tavern, its Tower with a Marketplace and the Artifact
Merchants, one hero, the gold short), `target/e31-t3g/`. The engine's start record also prints
each player's tavern offers (with each offered hero's experience, primary skills, spell points,
skills, spells and army), every town's guild slots and the merchants' stock, and `run` writes
them into the original with Tan's treasury (the engine starts every player on the human row);
each turn's end prints the towns' buildings standing (original ids) and creatures available, each
hero's kit (spells, worn, backpack; the garrison heroes too) and the offers, which `run` writes
into the original again before Tan's next turn (a hire draws the next offer on each side). The
original's side reads the towns from the turn's end log (`town-final`, sorted by the record's
index: the player's list +0x40 has its own order), the offers from `turn-end`'s player record (a
read at the next human turn comes after a new week's draws), the kits at Red's next turn. The
diff's rows: the middle's resources and its mean weight (+0x160: a payment with trades sets it
again, so it is the middle's, not the start's), each town's buildings and recruits, each hero's
kit (the artifacts worn by id, the Catapult every original hero wears left out: the two sides
number the positions apart), the offers kept or `drawn`; the engine's town and army commands of
each hero turn and of the middle as `info` rows for reading. A run takes about a minute and a
half.

**Trace T-B** (E31 T5h, `--trace b`; design §1 and §2's experiment X1): T-A's map with a Grail
at (3, 10) and Obelisks at (4, 5) and (30, 2) (`experiments/specs/E31-trace-b.toml`) at Expert
for seven days (five until the pieces' covered tiles, E31 T5h: the engine's Grail building then
stands on day 6), `target/e31-t5h/`. `run` checks the difficulty and the Grail's place in memory
(`h3mem.Mem.grail`, game +0x1F690: (3, 10, 0), present) and makes the same setup writes as T-A
(Tan's heroes' primary skills and spell points, the chests' words). Four more hooks log the
Grail: `puzzle 4298FE <colour> <seed before> <seed after> <seed set> <target> <visited>
<obelisks> <bonus> <grail>` after `ai_turn_start`'s `player_puzzle_target` 0x4BAE50, the same
fields as `refresh <site> ...` after `player_puzzle_target_refresh` 0x4BAED0 at a computer's
Obelisk visit (0x4A9930) and after `hero_dig` (0x40F153, once for each colour not out; `parse`
keeps the turn's player's), and `dig`/`dig-end` around `ai_hero_walk`'s `hero_dig` 0x40EC90
(0x42FFF2: the walking hero, the tile, the Grail's present byte before and after). The seeds
are the C runtime's (`crt_thread_data` 0x61D303's +0x14 through the TLS index at 0x6900C0)
before and after the call and `set_random_seed`'s global 0x67FB94; the target the player's
+0x39 (column 0x3FF none); the Obelisks the colour's bits in game +0x4E3E9 and the map's count
+0x4E3E8; the bonus the player's +0x38. `parse` makes them the start's `grail`, `grail` events
(after `obelisk` or `dig`) and `dig` events as `h3 ai trace` prints them, and `x1` (each call's
seeds). `diff` adds, per day: the start's target and Obelisks visited (`.start.grail`), each
refresh in order (`.grail<k>`), each dig (`.dig<k>`), the Grail building (26) standing at the
end (`.end.grail_building`), and **X1** (`.x1`, `.x1.r<k>` for the refreshes): the observed seed
after the call against the reading's, equal or different: below the difficulty's share
(`puzzle_ai_thresholds` 0x6822C8) or without a Grail present no reseed (the seed before); no
piece uncovered the reseed at 0x4BB072, colour × 424 909 + 423 869, and no draw; with pieces
uncovered `puzzle_origin` 0x4CEA70's reseed at 0x4CEAEF, row × 81 901 + column × 67 843 +
79 451 of the Grail's tile, then its two `random_between(-2, 2)`, one MSVC `rand()` each (seed
× 214 013 + 2 531 011 mod 2^32); nothing draws after them. `agreement` (with `--other`) leaves
the `x1` seeds out: a seed before the first reseed is the run's own. Above Hard the original
gives a computer's heroes +75 points a day, +50 more when its player's `ai_type` (+0x34, drawn
at the new game: a seed-dependent row) is 2 (`hero_max_land_movement` 0x4E4990 at 0x4E4B78);
the engine does not yet (ADV-MOV-001), so T-B parts on day 1. `--no-ai-bonus` (a diagnostic,
as `--no-grail-cost`) makes the test's `jle` at 0x4E4B85 a `jmp` before the first computer turn
(Tan's turn start sets the points again), and `diff --diagnostic` compares that run after the
first. A run takes about a minute (seven days, E31 T5h).

```
python3 capture/h3trace.py run [--trace a|b|c] [--engine ../target/e31-t2k/engine/trace.jsonl] [--out ../target/e31-t2k/original/seed1a] [--seed 1] [--no-grail-cost] [--no-ai-bonus] [--noise ../target/e31-t2k/engine/trace.jsonl]
python3 capture/h3trace.py parse <ai.log> [--out trace.json]
python3 capture/h3trace.py diff ../target/e31-t2k/original/seed1a/trace.json ../target/e31-t2k/engine/trace.jsonl --other ../target/e31-t2k/original/seed1b/trace.json [--diagnostic <trace.json>] [--notes notes.json]
cargo run --release -p h3-cli -- ai trace --map experiments/out/E31-trace-a.h3m --days 7 --difficulty 1 --out target/e31-t2k/engine/trace.jsonl   # from the repository's root
cargo run --release -p h3-cli -- ai trace --map experiments/out/E31-trace-c.h3m --days 7 --difficulty 2 --out target/e31-t3g/engine/trace.jsonl
cargo build --release -p h3-cli && target/release/h3 ai trace --map experiments/out/E31-trace-b.h3m --days 7 --difficulty 3 --out target/e31-t5h/engine/trace.jsonl
python3 capture/h3trace.py run --trace b --engine ../target/e31-t5h/engine/trace.jsonl --noise ../target/e31-t5h/engine/trace.jsonl --seed 1 --out ../target/e31-t5h/original/seed1   # and --seed 2 into seed2, --no-ai-bonus into seed1-nobonus
python3 capture/h3trace.py diff ../target/e31-t5h/original/seed1/trace.json ../target/e31-t5h/engine/trace.jsonl --other ../target/e31-t5h/original/seed2/trace.json --diagnostic ../target/e31-t5h/original/seed1-nobonus/trace.json --out ../target/e31-t5h/diff.md
```

A run takes about three minutes (T-A's seven days). The disk check (Traps) applies: in a cloud
sandbox with tens of GB free a ballast file outside the run directory (`fallocate`, the size the
error names) brings the free bytes into the original's 32-bit range.

## HotA

E34 M1 T1c (*provisional*; the hota lane, `docs/lanes/hota/TRAPS.md`, "The harness under HotA").
Plain HotA 1.8.1 (`h3hota.exe` with `HotA.dll`, without HD: E34's reference) runs in an instance
of its own, beside the GOG one: run directory `original-data/hota/wine/game`, prefix
`~/.wine-hota`. `hota-setup.sh` makes it: `setup.sh` for the instance (the GOG game is the base,
HotA's files go over it), then HotA's staged files (`docs/rules/surveys/E34-installation.md` §7,
with `binkw32new.dll`), their SHA-256 checked against the survey's, and in the run copy only
`h3hota.exe`'s import `DDRAW.dll` renamed `xdd.dll`, so the harness's DLL loads into it (`xdd.c`
section 11 also answers Wine 9's `VirtualProtect` with a NULL as Windows does: without it HotA
stops at its start). The recipes are `h3shell.py`'s, group `hota` (`shell/hota.toml`, probes in
`shell/hota.screens.toml`, digests in `shell/kept/hota.txt`):

```
clients/capture/hota-setup.sh
export H3_RUN=$PWD/original-data/hota/wine WINEPREFIX=~/.wine-hota H3_EXE=h3hota.exe H3_DISPLAY=:97
python3 clients/capture/h3shell.py run --group hota [--record]   # hota-map, hota-town, hota-battle
```

- **The instance:** `H3_EXE` names the executable `h3drive.py` starts (default `Heroes3.exe`); a
  recipe's `exe` must match it (a run of every group leaves out the others' recipes, `drawn` all
  of HotA's), and its `maps_dir` (under `original-data/`) replaces the shipped maps.
- **The recipes:** `hota-map` (a HotA map, `[HotA] Face To Face`, loaded with Bulwark's town and
  hero chosen in the advanced options), `hota-town` (Bulwark's town screen from the town list),
  `hota-battle` (a walk along the road, then the wandering monster north of it: Dhuin's Kobolds,
  Snow Elves and third stack against Pikemen), each run twice and identical (about a minute each).
- **The load moves with the game's clock:** HotA's loading screen advances only as the clock
  steps (on the frozen clock its bar stands still): `step:60000:500` after Begin; the map showed
  after some 40 s.
- **The animations' phase after the load differs from run to run** (the load's ticks): the
  river, the lake, the campfire and an animated building of the town; their box is masked
  (`mask:280,85,480,305`). The SoD map captures read such phases from memory (above, "The map's
  stills"); HotA's memory is not mapped yet.
- **HotA's main menu animates on HotA's own timer,** not the game's clock: no recipe shoots it.
- **The pointer** waits at (700, 560) on the adventure map: at (790, 300) the view scrolled east
  during the load.
- HotA keeps SoD's settings key (`setup.sh`'s `h3.reg` applies) and its scenario screen's layout
  (the advanced options' arrows as `shell/advanced.toml`'s); its own `HotA_Settings.ini` is the
  installation's.

## HD

E29 M1 T2, M2 T2 (*provisional*; the client lane; what HD changes: `docs/rules/surveys/E29-hd.md`). Plain HD 5.8.0 on the
SoD game, without HotA (E29's reference), runs in an instance of its own: run directory `original-data/hd/wine/game`,
prefix `~/.wine-hd`. `hd-setup.sh` makes it from `setup.sh`'s staging set and HD's files
(`original-data/hd/hd-5.8.0.tar`, 44 MB, on the user's computer in the repo's `original-data/hd/`; the script unpacks it
into `original-data/hd/install`), their SHA-256 checked. The recipes are `h3shell.py`'s, group `hd` (`shell/hd.toml`,
digests in `shell/kept/hd.txt`), each at four sizes, one size a call and a display a size:

```
clients/capture/hd-setup.sh
(cd clients && cargo build --release -p h3-client -p h3-battle-client -p h3-map-client)   # the recipes' own maps, the viewer
export H3_RUN=$PWD/original-data/hd/wine WINEPREFIX=~/.wine-hd H3_EXE='_HD3_Data\Heroes3.exe'
for s in 800x600:95 1024x768:96 1180x664:94 1920x1080:93; do      # about 6 minutes a size, each recipe twice
    H3_SIZE=${s%:*} H3_DISPLAY=:${s#*:} python3 clients/capture/h3shell.py run --group hd [--record]
done
env -u H3_EXE python3 clients/capture/h3shell.py drawn --group hd [--record]   # ours, no Wine: 800 x 600 until E29 M2 T1
```

- **The instance:** `H3_EXE` as above makes `h3drive.py` start HD as its launcher does, HD's own copy of SoD 3.2 with
  the pack's name as the argument, **without a network** (`unshare -n`, as root): HD's crash window offers to send a
  report, and nothing of ours goes there. `H3_SIZE` is the display's and HD's resolution; `run` takes the recipes of its size.
- **A recipe at several sizes** (M2 T2; `sizes`): it stands for one a size, `hd-map@1024x768`; `--only hd-map` names them
  all. Its points are the original's at 800 x 600 with the letter of what they stand on (`h3shell.py`'s `STEPS`: `c` a
  centred screen, `b` the battle, `g` the Thieves' Guild, `r` the side panel, `h` the map by the hero's tile), so a new size
  needs no new numbers; `tall:` before a step takes it from 664 lines on. The rules are the survey's §3, tested.
- **800 x 600 too:** there HD shows what it changes besides the size (its bars' art, the scenario screen's place), and the
  viewer compares today. **To tell HD's change from a fault of ours,** play the same recipe on the original: a copy of it
  without `exe`, `sizes = ["800x600"]`, in a scratch group (never committed), in the GOG instance. T2 did: ours is the original
  to the pixel in every window ours has but for four faults, which came out this way.
- **`shot` and `box`:** a `shot` is the whole screen, for the layouts; a `box` one window of it, whose digest is the same at every
  size where HD only moves the window (`test_h3shell.py` holds that), so a layout task can check a window before the map behind it.
- **The recipes' own map** (`map_situation = "hd.toml"`, `shell/maps/`; a map situation as the map client's, written by
  `h3-map-view situation`, compressed by the harness): every hero, town and army given, the start's bonus the one artifact
  the map leaves (`banned_artifacts`; Artifact chosen in the advanced options), the difficulty chosen (HD opens at Expert,
  the original at Normal), so nothing of a new game is a draw but the phase of the heroes' flags (masked).
- **Into play in small steps:** after Begin the recipes cross the map's fade in 50 ms steps. The viewer hands over to play
  at the end of the step that reaches the black: a long one there starts play's animations late, and every flag and pose differs.
- **The extras** that have a switch are off (`HD_EXTRAS_OFF`), as ours are not built (E29 M3); a recipe with `extras = true`
  has HD's defaults (`hd-battle-extras`, `hd-quick`). Those without one are masked, each named at the top of `hd.toml`.
- **Settings:** HD keeps the game's settings and its own in `_HD3_Data/Settings/sod.ini`, not in the registry. Each run
  writes it from HD's defaults with setup.sh's values, the harness's (`HD_SETTINGS`: the 16-bit DirectDraw renderer, one
  thread, the game's own frame rate and cursor, no update, no extra saves, **HD+ off**: the reference, E29's decision 8),
  the extras' (above) and the recipe's `hd` table. With HD+ on (`hd-quick`; E33's features) its quick combat has a switch of its own, `HD.QuickCombat`.
- **The clock** is `xdd.dll`'s, frozen from the first read as in the shell's recipes; a new game's draws follow from it.
  Every shot is the same twice.
- **The maps' file dates** are set to one time: HD's scenario screen shows them.
- **A shot that repeats another's digest is a stuck recipe:** M1 kept the Kingdom Overview as the spell book, the system
  options and the puzzle too (with HD+ off Escape does not close it, and the group was recorded again without a look at the shots).
- **A battle:** `situation = "grass.toml"` plays a map of the battle's captures (`h3-view situation`, the release build of
  `h3-battle-client`); its key, Right, steps into the battle. The walk and the load take real time: `wait` steps before the clock moves on (without
  them one run in six showed the idle poses a frame apart).
- **No memory reads:** `h3mem.py` and what builds on it (`h3adv.py`, `h3map.py`, `h3drive.py set`) know the GOG build's
  addresses, not 3.2's. The way there: the hota lane's `xmap.py` maps the code, a map of the data is missing.
- **Wine 9:** HD's patcher, like HotA's, passes VirtualProtect a NULL; `xdd.dll` answers as Windows does (`xdd.c`, 11.), so
  it must load before HD's core: hence `VERSION.dll`, the first import, renamed too. The access violation in
  `h3alloc.dll`'s load (in a trace) is swallowed, on Windows too.
- **A crash to know:** with HD+ on, the scenario list, Random Map, Advanced Options and PvP options opened one after the
  other and Begin crashed the game while it loaded (once, 2026-12-29); without the PvP options it starts.
- The disk check (above) is off under HD, so no ballast is needed.

## The recipes' coordinates (800 × 600)

| Where | Action | Point |
|---|---|---|
| Main menu | New Game | (640, 75) |
| New game menu | Single Scenario | (640, 75) |
| New game menu | Back | (640, 515) |
| Scenario list | Begin (the only map in `Maps/` is selected) | (497, 553) |
| Adventure map | park the cursor (an edge scrolls the map) | (700, 300) |
| Adventure map | step the selected hero east into the enemy | key `Right` |
| Battle | park the cursor over the panel, beside the log's item (M3 T4b-2b-1) | (618, 593) |
| Battle | a hex *h* (row r, column c): move, shoot, attack from the side the cursor points | (36 + 44c + 22 if r is even, 112 + 42r): `hex:<h>` |
| Battle | attack hex *h* from its right neighbour (M3 T1a) | its point + (18, 0): `click:x,y` |
| Battle | wait, defend | keys `w`, `d` |
| Battle | the hero's spell book (M3 T7a-2a) | key `c` |
| Spell book | its place *k* (0 to 11) | (246 + 86 (k mod 2) + 216 ⌊k / 6⌋, 123 + 96 ⌊(k mod 6) / 2⌋): `cast:<k>[:<hex>]` |
| New game menu | Multiplayer | (640, 185) |
| Multiplayer dialog | Hot Seat | (580, 152) |
| Hot-seat names | name *i* (0 to 7; the first has the focus) | (400, 186 + 30 *i*) |
| Hot-seat names | OK | (340, 444) |
| Any dialog | OK: found by `[button.ok]` | its corner + (33, 16) |
| Adventure map | the hero list's row *i* (0 to 4) | (638, 227 + 32 *i*) |
| Adventure map | the hero list's arrows: up, down (one row each) | (638, 203), (638, 379) |
| Adventure map | the surface or the underground (the level button) | (725, 211) |
| Level-up dialog | its two skills: left, right | the disabled OK's corner + (−150, −64), (−52, −64) |
| Adventure map | tile (x, y) in the view at (vx, vy) | (24 + 32 (x − vx), 24 + 32 (y − vy)) |
| Adventure map | the minimap (72 × 72 map): centre the view on (x, y) | (630 + 2x, 26 + 2y) |
| Adventure map | end the turn | key `e` |
| Adventure map | the selected hero's screen (E08 T37a) | a click on the hero's tile |
| Hero screen | the backpack's place *k* (0 to 4 from the left; its arrows not used) | (425 + 46 *k*, 387) |
| Hero screen | a worn slot: feet, misc 1 (the others in `h3adv.SLOT_PLACES`, not checked) | (537, 317), (405, 165) |
| Hero screen | close | key `Return` |
| Adventure map | park the cursor over the right panel | (700, 300) |
| Scenario list | the players' difficulty *i* (0 Easy to 4 Impossible) | (521 + 32 *i*, 478) |
| Any question | Yes, No: found by `[button.ok]`, `[button.cancel]` | their corner + (33, 16) |
| Battle | auto combat, retreat, surrender, defend | keys `a`, `r`, `s`, `d` |
| Battle's result window | OK: found by `[button.battle_ok]` | its corner + (32, 16) |
| Adventure map | System Options (E14 T1b1) | (727, 309) |
| System Options | Main Menu (then the question's OK) | (565, 437) |

## The clock

`xdd.dll` points `Heroes3.exe`'s one clock import, WINMM's `timeGetTime` (6 call sites; the
executable imports no other clock or timer), at a virtual clock; the executable's bytes stay as
they are. With `H3CLOCK` set to a directory (a Windows path; the driver uses `Z:` + its output
folder's `clock/`), it runs in real time until a command arrives in `ctl`, one line
`<seq> freeze | step <ms> | run`; a new `<seq>` applies once. Every 2 ms it writes `ack`:
`<seq> <time> <reads>`, the reads of the clock since the command (then the forced rolls'
three numbers, below; since E17 M5 T4b2b an eighth, 1 when `BINKW32.DLL`'s own `timeGetTime`
import points at the same clock: the result window's clip plays on the virtual clock, its reads
not counted as the game's; since E17 M5 T5b2 a ninth, the Miles imports hooked in a `sound`
run, below; since E17 M5 T8b1 a tenth, the sample calls the hooks could not follow, below;
since E27 M1 T2 an eleventh, 1 when `SMACKW32.DLL`'s `timeGetTime` points at the clips' clock too:
the start's 3DO logo and the end screens' clips are Smacker ones).
`Game.ack(need=True)`, which every check reads once, fails on an ack of fewer fields: a stale
`xdd.dll` (rerun `setup.sh`, which builds it). A game that keeps reading a stopped clock is idle
at that time: `Game.clock` waits for 20 reads (with sound the main thread's, growing over three
acknowledgements in a row, counted again from none when they go back), `Game.settled` for two
equal dumps (Wine may draw a moment later).

## The clips

E17 M5 T4b2b (`docs/epics/E17-design.md` §7.21): the run directory's `VIDEO.VID` holds the user's
`battle-videos.vid` (since E27 M1 T2 joined with `shell-videos.vid`: the start's, the score
screen's and the lost screen's clips, `SMACKW32.DLL` on the virtual clock too), so the result window plays its clip (`result-retreat`, `result-surrender`,
`end`, `defended`): frame 0 from the window's opening, frame k from ⌊1000 (k + 2) / 15⌋ ms, a loop's
first at the start's last decode. Since E17 M5 T8b1 (R7-2) `setup.sh` says which archive it
copied, a battle capture fails at its start when the ack's eighth field is not 1 (the clip's
clock not the virtual one), and one that reaches the result window (decided, or a side retreated
or surrendered: `sequence` always, `capture` when it reads the stacks, every `set` run) fails when
the run's `Data/VIDEO.VID` is the empty stand-in (`check_clips`). `binkprobe.exe` (beside the
game; Wine's prefix as the harness's) runs the DLL alone, its clock ours:

```
cd original-data/wine/game
wine binkprobe.exe frames Data/VIDEO.VID rtstart 3 rtstart.565   # every frame, surface type 3
wine binkprobe.exe frames Data/VIDEO.VID rtstart 7 rtstart.yuy2  # the DLL's own planes, YUY2
wine binkprobe.exe play Data/VIDEO.VID rtstart rtloop 3 4000 rt.play 100 2  # the window's
wine binkprobe.exe tables Data/VIDEO.VID rtstart rt.tables          # the dequantizers
```

`frames` writes each frame's pixels (the clip's size, little-endian words; YUY2 two bytes a
pixel) and `<out>.rects` (the DLL's rectangles); `play` opens the loop, then the start, at the
clock's 0, makes the `<redraws>` decodes the window's show makes at `<first>` (2 for the result
window), then ticks every millisecond: one line per frame drawn, `<ms> <clip> <frame> <rects>`
(clip 0 the start, 1 the loop), and `<out>.screen` the slot as the screen shows it. A clip of
every colour (`h3_bink::build` raw blocks, 256 frames of 256 × 256) in an archive of its own gave
the colour tables. The DLL's frames match `h3-bink`'s converted (`h3_view::clip::rgb565`), its
DCT's pixels too since E17 M6 T6c1 (CLT-Q30; `clients/scripts/bink-check.sh` compares the
planes). `frames` copies as the game does (`BinkCopyToBuffer` with the surface type alone, no
`BINKCOPYALL`), into one buffer for the whole clip, so its planes are what the game gets: only the
cells the DLL marked changed, the chroma's marks misfiled (E27 M2 T2b, CLT-Q122;
`h3_bink::Target` copies the same). `tables` writes the DLL's intra and inter dequantizers (16 × 64 binary32 each, 8 KiB).
The probe sets the game's x87 control word 0x27F first (mingw's startup leaves 0x37F;
`BINKPROBE_CW=37f` to compare): the DLL's DCT keeps intermediates on the x87 stack.

`smackprobe.exe` (E27 M2 T1, `smackprobe.c`, built beside the game by `setup.sh`) runs
`SMACKW32.DLL` alone the same way, opening a Smacker clip as the game does but with no sound track
(`docs/epics/E27-design.md` §7.2):

```
cd original-data/wine/game
wine smackprobe.exe frames 'Data\VIDEO.VID' HSLOOP 0 hsloop.pal8          # 8 bits a pixel
wine smackprobe.exe frames 'Data\VIDEO.VID' HSLOOP C0000000 hsloop.565    # the game's 5-6-5
```

Each frame (the ring frame too) as the buffer holds it after `SmackDoFrame`, then the 768 bytes of
the DLL's palette; `<out>.info` the frame's number and the new-palette flag. Wine maps names
ignoring case: an output named as an existing file of another case overwrites it.
`clients/scripts/smacker-check.sh` compares `h3-smacker` with it (`smacker-dll.py`).

`smackprobe rects` (E27 M2 T5a2, design §10) gives what the game's `video_show` reads from
`SmackToBufferRect`: the clip put at a place of a buffer of the game's type, then per frame
`SmackDoFrame` and the calls until one returns 0, each written as `<returned>:<x>,<y>,<w>,<h>`
(the handle's last rectangle after it), a line a frame (`h3_smacker::check::rects` the same):

```
wine smackprobe.exe rects 'Data\VIDEO.VID' H3INTRO C0000000 80 187 h3intro.rects   # H3Intro's place
```

### The clips' sound

E27 M2 T2 (`docs/epics/E27-design.md` §8.1): the probes write the clips' decoded sound, which the
captures never play.

```
cd original-data/wine/game
wine smackprobe.exe audio 'Data\VIDEO.VID' HSLOOP hsloop     # hsloop.<handle>.pcm, hsloop.log
wine binkprobe.exe sound 'Data\VIDEO.VID' NWCLOGO nwclogo.pcm # the first track's samples
wine binkprobe.exe sound-tables bink.tables                  # 256 scales, the twiddles
wine binkprobe.exe cdft 1024 in.f32 out.f32                   # the FFT alone (n values)
```

- `smackprobe audio` loads the stand-in Miles (`mss/MSS32.DLL`) by its path before
  `SMACKW32.DLL` asks for `MSS32.DLL`, opens the clip with its tracks (0xFE000) at the game's
  volume for the effects setting 9, plays every frame (the ring frame too) and pumps the DLL's
  Miles timer after each (up to 64 times, 256 at the end): `<out>.<handle>.pcm` holds each Miles
  sample's loads in order (one handle per track), `<out>.log` every Miles call. The stand-in's
  driver says preference 15 is 1 (the double buffers; the game's says 0, DirectSound) and every
  buffer free; its timers run only when pumped.
- `binkprobe sound` runs `BINKW32.DLL`'s decoder as `BinkDoFrame` does
  (`BinkAudioDecompressOpen`, then each frame's packet until its decoded size): 16-bit samples,
  the channels interleaved, 8-bit tracks as 16-bit (the DLL's playback converts them). The DLL's
  playback is not used: it drops what overflows its ring when Miles lags.
- `sound-tables` writes the 256 band scales and the FFT's twiddles for 1024, 2048 and 4096 values
  (binary32 bits, little-endian); `cdft` runs the DLL's FFT (0x1000C610, the sign −1) on each run
  of `n` binary32 values of its input in turn, one table for all.
- `smacker-dll.py` and `bink-dll.py` run them for `smacker-check.sh` and `bink-check.sh`, which
  compare `h3-view video`'s `<stem>.t<k>.pcm` and `<stem>.pcm`.

### The clips' sound clock

E27 M2 T5b1 (`docs/epics/E27-design.md` §11): with a track `SMACKW32.DLL` times a clip's frames
by the play cursor of its own DirectSound buffer (made on the DirectSound object Miles opened:
design §11.1), which Wine moves in real time, so a
capture with `sound = true` played a Smacker clip off the frozen clock (a test of the 3DO logo:
frames at 30, 40, 50 … ms against 350, 420, 490 … silent) until T5b2 put the same device into
`xdd.dll` (below, "The clips' sound on the game's run"). The probe runs the DLL on a stand-in:

```sh
wine smackprobe.exe wait 'Data\VIDEO.VID' 3DOLOGO 10 5 out\logo  # 10 ms steps, effects 5
```

- `vsound.h`: a DirectSound object whose `CreateSoundBuffer` makes buffers that play on the
  probe's clock: the play cursor where it stood at the `Play` (or the `SetCurrentPosition` after
  it) plus the clock's milliseconds since × the format's bytes a second / 1000, whole blocks,
  around the buffer; the write cursor the play cursor (an ideal device: no lead, no
  granularity). Each call that changes what plays goes to `<out>.wait` (`<clock> <call> <a> <b>`:
  `create`, `flags`, `play`, `stop`, `setpos`, `lock`, `unlock`, `volume`, `pan`, `release`),
  every byte the cursor passes, as the buffer then held it, to `<out>.played`.
- `smackprobe wait <vid> <entry> <step ms> <volume> <out>`: `SMACKW32`'s own `timeGetTime`,
  `timeSetEvent` and `timeKillEvent` imports pointed at the probe (its clock from 1 000 000 ms; the
  sound timer made, never fired: the service runs from the game's calls alone, as on the frozen
  clock), `SmackSoundUseDirectSound` with the stand-in (the game's Miles answers preference 15
  with 0 and goes this way), the entry opened with its tracks (0xFE000 | 0x1140),
  `SmackVolumePan` with 3640 × `<volume>`, `SmackToBuffer`; then at each reading `smacker_tick`
  (`SmackWait`, `SmackDoFrame`, `SmackNextFrame`, the last frame closed), again at one reading
  until `SmackWait` holds a frame back, the clock stepped by `<step>`. The log gets `frame <k>`,
  `open`, `timer`, `closed` lines too.
- `clients/scripts/smacker-dll.py` runs it at 1, 5, 7, 10 and 16 ms for a clip with a track and
  writes `<stem>.wait<step>` (times from the open: the volume as the index into `SMACKW32`'s
  table, `play`, each `frame`, `stop` with the bytes played; ` not-the-track` when they are not
  the track's first), compared with `h3-view video --smacker`'s model by `smacker-check.sh`.

### The clips' sound on the game's run

E27 M2 T5b2 (`docs/epics/E27-design.md` §12): in a `sound` run (`H3SOUND`) `xdd.dll`'s 7. plays
each clip's track on the virtual clock and logs its calls to `clock/clipsound`, one line each
`<time> <call> <a> <b>`:

- **Smacker:** the game's `SmackSoundUseMSS` import goes to `use_mss_hook`, which hands
  `SMACKW32.DLL`'s `SmackSoundUseDirectSound` the stand-in of `vsound.h` (its cursor on the
  virtual clock) in place of Miles' DirectSound object; the DLL then never loads Miles'
  functions and makes its sound timer with `timeSetEvent`, which (with `timeKillEvent`) goes to
  a stub that never fires, so its sound service runs from the game's calls alone, as in
  `smackprobe wait`. The log: `use`, `timer`, `create`, `flags`, `pan`, `volume`, `play`,
  `stop`, `release`, `timer-killed` (no `lock`, `unlock`: `vsound_brief`).
- **Bink:** `BINKW32.DLL`'s `GetProcAddress` import goes to `proc_hook`, which answers the 11
  Miles functions `BinkOpenMiles` takes by name: the real Miles makes, sets and releases the
  sample and gives the least buffer size, but never gets a buffer; the two buffers play on the
  virtual clock one after the other from the first load. The log: `bink-minimum <size> <rate>`,
  `bink-allocate`, `bink-volume`, `bink-load <buffer> <bytes>`, `bink-play` (the first load: the
  sound starts), `bink-dry`, `bink-stop`, `bink-resume`, `bink-release`.
- The ack's fourteenth field is the Smacker hooks in place (3), its fifteenth Bink's Miles
  functions answered (11, once the sound manager started); `h3shell.py` fails a sound recipe
  otherwise (`check_clip_sound`), and on any call the hooks could not follow (the tenth).
- `h3shell.py` keeps each clip's sound as `<id> voice<k> <smacker|bink> t<start>-<end>
  v<volume>` (`clip_voices`: a Smacker buffer from its first `play` to its `stop`, its volume
  the index of `SMACKW32`'s table; a Bink sample from `bink-play` to its pause or release, Miles'
  volume); `drawn` builds the same lines from the replay's `sound <file> t<ms> v<volume>`,
  `quiet` and `closed` lines and compares them as the shots.
- `binkprobe start <vid> <entry> <minimum> <out>` (the stand-in Miles, `MssMinimum` the game's
  least buffer, `MssHold`: a loaded buffer stays full, as Bink's service loads while Miles gives
  one) writes when the DLL loads Miles' first buffer: `threshold`, then per frame `<ms> frame <k>
  <ring> <loads>`; `bink-dll.py` runs it for each clip with a track and `bink-check.sh` checks the
  first load is in the first frame (`h3_view::shell::start`'s rule).

```sh
wine binkprobe.exe start 'Data\VIDEO.VID' NWCLOGO 4096 nwc.start  # in a prefix of its own while
                                                                   # a capture runs (WINEPREFIX)
```

## Sound

E17 M5 T5b2 (`docs/epics/E17-design.md` §8.3): every capture runs the original without sound
(setup.sh: no Wine audio driver, the effects' and the music's volumes 0), so it never waits for a
sample (`wait_for_sample` 0x59A4C0 and `sample_wait` 0x599EC0 do nothing without the sound
manager's driver; `play_sample` plays nothing at the effects' volume 0). A sequence with
`sound = true` (`h3drive.py`'s `Game(out, sound)`) plays them:

- before the game starts, `sound_settings` writes the effects' volume 5 (the music's stays 0) and
  Wine's driver `alsa` (a run without sound writes them back: 0 and none); the game's environment
  points ALSA at its null sink (`ALSA_CONFIG_PATH`: the system's `alsa.conf` and the run's
  `clock/null.conf`), so Miles opens its digital driver in a sandbox without a sound card, and
  sets `H3SOUND`;
- `xdd.dll` (its 6.) hooks the nine Miles imports that load a sample (`AIL_set_sample_file`),
  set its loop count, start, end, initialise (`AIL_init_sample`), pause, resume, serve and ask
  after one: a sample plays its WAV's `fact` frames at its rate times its loops on the virtual
  clock (the null sink mixes faster than real time; the game reads only the hooks' answers; a
  paused one answers stopped, 8, as Miles does), each start appended to `clock/sounds` as
  `<time> <channel> <length ms> <loops>` (the channel: the game's sample handle numbered in the
  order the hooks first saw it, in any hooked call, its file set as a rule); the ack's ninth
  field counts the imports hooked (9), its tenth the calls the hooks could not follow (a file not
  read as a RIFF WAVE with a `fmt ` rate and a `fact` count, the chunks walked as `h3-assets`'
  `wav.rs` walks them; a handle past the table's 32): a sound run fails when it is not 0;
- the adventure map's sounds play out first, the clock running (`sounds_settled`: hot seat's new
  day waits for its samples, and a key pressed meanwhile is lost once the clock stops; a sample's
  end is its start plus its length times its loops, one looping until ended counted once);
- the opening is the start sound's end (`after_start_sound`): the battle shows its battlefield,
  waits while `BATTLE0n` plays, then starts its clocks (0x463093), the viewer's time 0; the start
  sound is the last sample logged since the step into the battle that still plays at the show
  (a run fails without one, or when it loops until ended);
- the game's sound thread reads the clock and holds the sound manager's lock in real time, so only
  the main thread's reads count and `Game.clock` takes the game for idle only once they grow over
  three acknowledgements in a row (with 20 reads of any thread, `machines`' heal was read before
  its first frame was set: a millisecond late).

Since E17 M7 T1c (CLT-Q74) a situation of the set takes `sound = true` too: opened as a sound
sequence (the adventure map's sounds settled, the opening at the start sound's end), its
`samples` the samples started from the opening to its last frame, `[ms after the opening, length
ms, loops]` each, compared as its counts (`ok`, `CHANGED`, `new`); the effects' bar of the
options dialog then shows the run's volume 5, the viewer's the stills' 0 (`options-sound`,
`options-speed-sound`).

`machines` with sound records the silent timeline exactly (the heal's sound ends inside its
animation). The viewer waits only in a sequence with `sound` (`h3-view sequences`: the samples'
lengths from the installation's sound archives).

### The sound library alone

E24 M6 T9 (`docs/lanes/map-client/QUESTIONS-ANSWERED.md`, MCL-Q289 and MCL-Q78). A capture cannot
tell how long the original waits for a sample on Windows: the game asks `AIL_sample_status`, and in a
sound run `xdd.dll` (its 6.) answers. `mssprobe.exe` asks the game's own `MSS32.DLL` (Miles 5.0e)
instead, with the calls and settings of `sound_digital_start`, `play_sample` and `music_thread`, on a
device that plays in real time: ALSA's null sink plays faster, so `setup.sh` builds a `DSOUND.DLL`
and a `WINMM.DLL` of ours beside the probe, in `original-data/wine/mssprobe/` (never beside the
game), with copies of `MSS32.DLL` and `MP3DEC.ASI`. `WINEDLLOVERRIDES` says which one is used:

```sh
cd original-data/wine/mssprobe; unset TMPDIR; export WINEDEBUG=-all   # and the run's WINEPREFIX
WINEDLLOVERRIDES='dsound=n;winmm=b' wine mssprobe.exe status '..\game\Data\Heroes3.snd' NEWWEEK
WINEDLLOVERRIDES='winmm=n;dsound=b' wine mssprobe.exe status '..\game\Data\Heroes3.snd' NEWWEEK wave
WINEDLLOVERRIDES='dsound=n;winmm=b' wine mssprobe.exe music '..\..\install\MP3\WATER.MP3' \
    '..\..\install\MP3\COMBAT01.MP3'                                 # the staged copy's tracks
wineserver -k
```

- `status <snd> <entry> [wave]` (20 s): the status of a handle that never started, of the sample
  played once (each change with its milliseconds), ended, stopped, and of a handle started again
  while it played; `wave` in Miles' waveOut mode, where the game goes when DirectSound does not
  open or names itself "Emulated". Seen: `NewWeek.wav` (5 758 ms) 4 until 5 806 ms, with `wave`
  5 730; `FlySpell.wav` (1 251) 1 302; never started or ended 2; stopped 8; a handle started
  again 4 for the second start's length. The device's lead makes the few milliseconds.
- `music <mp3> <other mp3>` (26 s): the track left after 6 s, the other for 2 s, the track opened
  again at its place, then whole; what the device played (`played.pcm`, 44 100 Hz, 16 bits,
  stereo) is searched for the restart's sound. Seen, Water and Grass: one second after the restart
  the track is at 6 956 and 6 955 ms: it goes on where it stopped.
- It says what this library does. Another one does what it does: the HD mod brings its own.

## Forced rolls

*Provisional* (E17 M3 T7b-2b-1, the user's wish: the effects that need a roll of the original's,
reproduced at will). At its load `xdd.dll` redirects the call of each roll in its table
(`sites`; `docs/exe/map.toml`'s `*_draw` entries) to its own function, which draws as the call
would (`random_between` 0x50B230 or the C library's `rand` 0x617E5C: the generator's sequence
stays the original's) and returns that draw unless the harness forced it. Only a call whose bytes
are the one named is redirected; that and the clock's import slot are the only bytes of the
running copy that change, never a file. Commands in `ctl`: `<seq> roll <name> <value> <count>`
(the next `<count>` draws return `<value>`), `<seq> rolls <name> <value>` (every other draw does)
and `<seq> rolls <name> natural` (they are drawn again, as at the start). `ack` goes on with
`<forced> <pending> <sites> <refused>`: the draws forced so far, the forced draws still waiting,
the calls redirected and (E17 M4 T3a, the reviewer's R3-1 to R3-4) what `xdd.dll` refused: a
command it cannot read or for a roll it does not know, a count below 1, a list past 8 values, a
list over values of the roll's last list not drawn yet (the new list set), and a forced value
outside the range its `random(a, b)` call draws from (the call's own draw taken: the original
would run off its tables with it). `Game.roll` stops at once when its command was refused, and a
sequence fails at its end when any forced value was.

| Roll (`ROLLS`) | Draw (falls, fails) | Where, when |
|---|---|---|
| `good_morale` | `random(1, 24) <= morale` (1, 24) | 0x4649D3, after a walk, attack, shot or creature cast |
| `bad_morale` | `random(1, 12) <= -morale` (1, 12) | 0x464BC7, at a pick (none at the battle's first); a computer side's let-off draw is not forced: hot seat has none |
| `fear` | `rand() mod 10 = 0` (0, 1) | 0x464DF1, at a pick, beside Azure Dragons |
| `luck`, `shot_luck` | `random(1, 24) <= luck` (1, 24) | 0x441837 as a melee strike starts, 0x43F955 a shot; only with luck above 0: the hero's `effects = [{ kind = "luck", amount = 3 }]` (Expert Luck on the map, T7b-2b-2a) |
| `death_stare` | `random(1, 100) <= 10` (1, 100) | 0x440EE0, once per Mighty Gorgon: a creature killed each |
| `thunderbird` | `random(1, 100) <= 20` (1, 100) | 0x44119D, the Thunderbird's bolt |
| `acid` | `random(1, 100) <= 20` (1, 100) | 0x4414B7, the Rust Dragon's acid damage (its amount drawn after, not forced) |
| `poison` | `random(1, 100) <= 30` (1, 100) | 0x440839, the Wyvern Monarch's Poison |
| `stone_gaze` | `random(1, 100) <= 20` (1, 100) | 0x440780, the Medusas' and Basilisks' Stone Gaze (E17 M5 T5b1) |
| `death_blow` | `random(1, 100) <= 20` (1, 100) | 0x4439B9, the Dread Knights' Death Blow as a strike's damage is reckoned, a retaliation's too (E17 M6 T5d2a) |
| `wall_damage` | `random(1, 100)` against the chances for 0, 1, 2 (100, 1) | 0x445ED6, a wall shot's damage, drawn first (E17 M4 T2b) |
| `wall_hit` | `random(1, 100) <=` the target kind's chance (1, 100) | 0x445F25, its hit; a miss lands on the nearest other wall |
| `wall_miss_tie` | `random(1, 100) <= 50` the later (1, 100) | 0x445F6C, a miss between two walls equally near |
| `wall_retarget_tie` | `random(1, 100) <= 50` the later (1, 100) | 0x445E44, the next shot's target once its own fell |
| `catapult_tie` | `random(1, k)` (1, 1) | 0x473DA0, the Catapult's own aim: the k-th of the weakest walls (no draw for k = 1: `random_between` 0x50B230 returns an equal bound before drawing; the adventure lane's note of 2026-11-06) |
| `quake_target` | `random(1, k)` (1, 1) | 0x5A7DD8, Earthquake's target per hit: the k-th standing target with hit points left (E17 M4 T2c-2) |
| `week_chance` | `random(1, 4) = 1` (1, 2) | 0x4C87CE, at a week's start (`new_day_week_events`): the coming week a creature's; not drawn when the month's fourth week ends (E09 T23) |
| `week_creature` | `rand()` mod the eligible creatures' count (a value only) | 0x4C883E, its creature, the (r + 1)-th eligible from the top (E09 T23) |
| `month_kind` | `random(1, 10)`: 6 to 9 a creature's month, 10 the Plague (10, 1) | 0x4C8F5E, at a month's start (`new_month`, after the week's events; E09 T23) |
| `month_creature` | `month_creatures`[`random(0, 11)`] (a value only: 1 the Griffin) | 0x4C8FA5, a creature month's creature (E09 T23) |

**On the adventure map** (E09 T23, batch TWN-3): a recipe's `rolls = { <name> = <value> }` (at each
new game) and a step's `rolls` make every later draw of the roll return the value (`"natural"`:
drawn again), a step's `roll = { <name> = <value> | [<a>, <b>, ...] }` its next draw (or draws),
before the step plays; a refused one stops the batch. The week's and the month's kinds are drawn
when the week or the month starts, into the globals the towns' growth reads right after (survey
`E09-growth.md` §2, §3): writing them in memory before does nothing, so they are forced as draws.
xdd.dll also logs, unforced, a neutral town's garrison week (`garrison_chance_fort` 0x4C8E09 and
`garrison_chance` 0x4C8E1C, `random(0, 100)` below 80 or 40; `garrison_sum_1` to `_3` 0x4BF5E5,
0x4BF5F0, 0x4BF5FB, `random(0, n + 1)` each; `garrison_upgrade` 0x4BF74D, `random(1, 100)`) and
the Portal of Summoning's draws (`portal_dwelling` 0x5BD825, `random(0, n - 1)`; `portal_creature`
0x5BD86E, `rand()`), each line `name value` in its file `draws` (h3drive.LOGGED): a step's `draws`
(`draws:<prefix>`, e.g. `draws:garrison`) reads those its play logged, `turn_draws[:<prefix>]` those
of the batch's last end turn. A step's `date = [month, week, day]` writes the game's date (+0x1F63E)
before it plays: the week's last day, then two end turns, start the next week at once.

A sequence's action `roll:<name>` forces the roll's next draw to fall, `roll:<name>:fail` to fail,
`roll:<name>:<n>` to be n (E17 M4 T2b: the wall shots' rolls, whose draw picks among more than
two outcomes), each with `:<count>` after it for the next count draws (`roll:wall_hit::2`), and
`roll:<name>:<a>,<b>,...` the next draws a, b, ... in order (E17 M4 T2c-2: Earthquake's hits; at
most 8, `QUEUE`; `<seq> roll <name> <a>,<b>,... <n>` in `ctl`, before any count forced on that
roll; a count is at least 1);
its key `fail = ["<name>", …]` (`--fail <name>` for `sequence`) fails every other draw of those
rolls, so nothing falls the sequence did not ask for (the runs' differences in "Traps" among
them). Each draw is made for every stack at its moment whatever its morale or luck (a morale of 0
draws and never falls): a forced draw goes to the next stack that rolls, so `roll:` comes right
before the action it is for (a pick's: before the action that ends the turn before). A sequence
fails when xdd.dll redirected fewer calls than the table has, or when a forced draw was left
untaken at its end. The viewer's mouse (`pointer::inputs`) takes `roll:` as no input; the engine's
own rolls follow its `seed`. Checked at T7b-2b-1: the Champions' walk (`seq-walk.toml`) with
`roll:good_morale` got another turn and animation 20 at 2 592 ms, failed they gave the Marksmen
theirs; an Azure Dragon's fear (`rand`) forced over the Champions (animation 15) and failed;
`walk`, `strike`, `shot` and `resist` replayed with the redirected calls as recorded. Checked at
T7b-2b-2a: `seq-shot.toml` with Orrin's `effects` luck 3 and morale 2 (Expert Luck, Advanced
Leadership on the map): the original's Marksmen and Pikemen at luck 3 and morale 3 (the one town's
1 too; `h3mem`'s `luck`, `morale`), as the engine gives them; `roll:shot_luck` played good luck's
animation 18 over the Marksmen before their shot and its line, failed (with `good_morale`) the
shot's timeline was the recorded `shot`'s. Recorded at T7b-2b-2b (`sequences.toml`, each with
`fail` on the rolls it forces): `luck` (`strike` with Orrin's luck 3: a lucky melee strike after
the Archangel's flight), `morale` (`shot` with luck 3 and morale 2: the first shot lucky, good
morale after the second), `bad` (bad morale in an army of three towns, at the pick after the
Champions' defend) and `fear` (an Azure Dragon's Fear at the Champions' pick); about 3 to 5
minutes each. Their `seed`s were searched so the engine's own rolls fall as the forced ones did:
for each seed, `h3-view sequences <id>` and its record's events (`out/sequences/<id>.jsonl`:
`lucky` strikes, `GoodMorale`, `BadMorale`, `Frightened`), the first seed that matches kept. The
original's idle fidgets go on after a freeze (`bad`'s Goblins, `fear`'s Marksmen): the timeline
check leaves them out as any. Recorded at T7b-2b-3 (about 3 to 4 minutes each): `thunder` (the
Thunderbird's bolt, Life Drain on the strike back), `acid` (Acid Breath, the acid, Poison on
the strike back), `stare` (Death Stare on the strike back) and `lightning` (`bolt`'s round 1 in
`sequences.toml`). From column 1 the defender's column 15 is twelve hexes away for a two-hex
attacker (thirteen for a one-hex one): a slower striker flies within reach in round 1 while the
other side defends (`turn:`, `key:d`), then strikes in round 2. `hex:<n>` moves a two-hex
attacker's front to n, so its engine `Move` goes to n − 1 (its rear, the position). Each search
for an engine seed (a loop over `h3-view sequences <id>` with the release binary, about a
quarter second a seed) also matched the original's damage and kills where it could (its log in
the recording's last state).

## The original's state

`h3mem.py` opens the game's `/proc/<pid>/mem` (Wine maps `Heroes3.exe` at its image base, so the
map's addresses hold): the frame deadline and the idle step's time, the combat speed, the mouse
(its hex, the cursor's kind, type, frame and the point it is drawn at: M3 T6c-2), and per
stack its creature, hex, group, frame, facing, offsets, times, count, the count its box shows
(`shown`, M3 T5b), its morale and luck (M3 T7b-2b-2a) (`docs/exe/structs.toml`); the dialog
item the mouse last entered (`hovered_item` 0x6AAC68: its id, kind, dialog, box, state and hint;
M4 T3b), which every sequence's step records (`states.jsonl`, `frames.jsonl`; not in `kept/`). On
the adventure map (M2 T6): the current player, each player's selected hero, hero list and
resources, every hero's name, tile and points, the view's top-left tile, the tile under the
mouse and the selected hero's path (design §6.3); for the map's stills (E24 M1 T3b2) the cycling
DEFs' 16-bit palettes and the objects' frame steps. It only reads, but for the mouse poll's timer
a sequence's opening sets (M3 T6c-2), a siege's wall states (M4 T1b) and a map still's explored
tiles (E24 M1 T3b2), heroes' and boats' facings (T5a) and boarded boats' colours (T5b2). `python3 capture/h3mem.py`
prints the battle's state as JSON while a battle runs, `h3mem.py adventure` the adventure map's;
`Mem` is the library. How to read a battle's state (drawn now, shown at the next deadline):
design §7.1.

The back buffer, where everything is drawn before a rectangle of it is shown (design §7.11), can
be read too (E17 M6 T6b2, a scratch probe; no `Mem` method): the window manager's pointer at
0x699280, its picture at +0x40, that picture's width +0x24, height +0x28, pitch in bytes +0x2C
and 5-6-5 pixels +0x30. Read it at a frozen step beside the screen's dump (`Game.pixels`) when a
question is what a redraw left unshown, as `screen_save_rect` 0x602CC0 copies it (§7.25: after a
creature's cast it holds the background alone outside the caster).

## Traps

- The game's own disk check (E24 M4 T1a, E27 M2 T7): the main menu's first pass reads the drive's
  free bytes in 32 bits, signed, and ends the game below 5 MiB, so a disk whose free bytes modulo
  4 GiB lie outside 5 MiB to 2 GiB fails every run at the main menu. Since E24 M4 T6 `Game.start`
  checks it first and fails before the game starts, naming a ballast file's size that brings them
  to 1 GiB (`h3drive.disk_check_fault`; `H3_NO_DISK_CHECK=1` leaves it out); the free space
  changes with every build, so size the ballast again before a long run. In a sandbox shared
  with another worker no ballast (E10 T5a: a ballast sized at one moment grew to 8 GB as the other
  build freed space and starved it): a second instance (`H3_RUN`, `WINEPREFIX`; setup.sh, 15 s
  with the packages there) whose run directory is a small tmpfs (`mount -t tmpfs -o size=1536m
  tmpfs <H3_RUN>` before the setup, then its `Data` files made symlinks to the first instance's)
  reads that tmpfs's free space, about 1.5 GiB, and reserves no disk.
- A battle plan that ends in auto combat hands over at a human side's turn (E08 T120, batch E13's
  third run): the key `a` pressed during the computer's turn can be lost while the turn's own
  change looks like auto combat starting, and the battle then waits at the next human turn. A
  stack's state read after its action waits for another stack's turn, not for the active stack to
  change: it reads none while a shot plays, and the shots drop after the animation.
- The game draws its own cursor: the recipes park it (the battle's at (618, 593) since M3
  T4b-2b-1, beside the log's item, which the set compares), and probes stay clear of its picture
  where it rests (the battle's nearest, 34 px right on its row and 15 px above it).
- `machines`' timeline (M3 T3b) varies between runs: the automatic Ballistas' shots, and the
  heal after one, start 1 ms later than recorded in most runs (M3 T4b-2b-1, 8 runs, at either
  park point); a `CHANGED` there with only such shifts is that, not a change of the viewer.
- A kept frame's `before` (the heroes of the screen it replaced within its millisecond) can vary
  between runs: the harness reads the game's memory for both screens of that millisecond, and
  a hero's frame step can fall before either read (`raise` at 1 312 ms: the hero's defeat,
  frame 0 at T7c-3, 1 in both of T9a's runs). The frame check uses a `before` only where the
  frame's own hero is in the cast group (`h3-view sequences`, `Kept::before`), so elsewhere it
  changes no compared pixel: such a `kept/` change is that, not a change of the original's
  (M3 T9b-1).
- The battle panel's buttons change with whose turn it is: the `battle` probes are the ones equal
  in both states.
- A click's hover leaves the status line's hint in the log's item (`Attack Pikemen` over a
  target) until a log line replaces it or the mouse enters another panel item: the park point
  is the panel's picture (item 2000), entered once after the opening (a human turn's post or a
  move), so a later turn's post there writes nothing (M4 T3b, `hovered_item`); a line held
  there less than 3 000 ms keeps hints out but an attack's (design §9.8, §9.10, §10.2): the
  viewer follows the harness's mouse since M3 T6c-2.
- The game reads the mouse on a 33 ms grid of its clock and draws a new cursor frame where it
  last read it (design §9.10): the harness sets the grid's next time at a sequence's opening
  (`h3mem.Mem.align_mouse_poll`, a sequence's only write into the game's memory, a timer of the
  mouse manager); without it the frames kept where the cursor moves change their times between runs.
- At the frozen clock no move is read until the next poll, but a message box's opening reads the
  mouse: a box a `click:` opens shows its arrow at the click's point at 0 ms, at the parked point
  from the next poll (`options-no-sound`, E17 M6 T4a: 92 pixels at 0). Take such frames from
  100 ms (the `msg-*` boxes, `options-no-sound`).
- Entering a stack redraws only its new frame's rectangle: the old frame's pixels outside it
  stay until the next idle step (`hover`'s four frames of 1 and 13 pixels, design §9.10).
- The game draws its cursor at an even x (0x50CE04): at an odd point the canvas is a pixel
  left of the point less the hot spot (a drawing bug: the comparisons draw it so, the client
  does not; design §9.9).
- The game's memory can lag the screen by a step as a turn starts (below): the log's text read
  then may be the one before; the frame check lists the item only where its pixels differ too.
- A hero's reaction may be read a step late at its first frame: one of two runs of `strike`
  (M3 T5a) read the left hero standing at 3 730 ms while its screen showed its reaction (group 3)
  (2 400 pixels), one of two in T5b-1 its frame 0 while the screen showed frame 1 (2 152); run
  again, as recorded. A `CHANGED` with differences only on a hero at the frame its reaction
  starts is that, not a change of the viewer.
- The original's rolls can differ between runs (M3 T5b-2a, not explained: the scenarios hold
  morale and luck at 0): of three `strike` runs one left a Pikeman alive (9 killed, then their
  strike back) and one gave the Archangel good morale at 3 730 ms (magic 20); one `machines`
  run played magic 18 over the Archers as they shot; in one `climb` run the computer's stack
  walked at 2 396 ms. Run again: a `CHANGED` whose timeline shows such a roll or move is that,
  not a change of the viewer. A sequence's `fail` (M3 T7b-2b-1, "Forced rolls") keeps morale,
  luck and the abilities' rolls from falling; the damage rolls stay free. A hero's own numbers
  vary too (E17 M4 T3b-2, each gone at a rerun): `luck` stopped once with its forced draw
  untaken, memory reading every stack's luck 0 (Expert Luck's 3 expected), `morale` read luck 4,
  and `bolt`'s line showed Orrin's spell power 2 (Lightning Bolt 60, not 35). Likely the
  starting bonus: the recipes left the scenario list's at random, and a bonus artifact on the
  hero changes it for that run (E08 T32b2 saw one; not read in these runs). Stacks' `luck` and
  `morale` in `states.jsonl` show it. Since E17 M5 T8a the battle recipes (`capture`,
  `sequence`) set every player's bonus to Gold in the advanced options (`h3drive.gold_bonus`;
  `to_scenario` and `h3adv.to_hot_seat` take `gold`, off for the adventure batches and the map's
  stills, which keep the random bonus). Since T8b2 (R7-8) the choice is checked in memory
  (`h3mem.starting_bonuses`, the scenario list's dialog 0x69FBE8): a run whose rows do not read
  Gold for its players stops.
- An XWD file's colour map holds bytes the X server leaves unset: compare pixels, never files.
- The menus run in real time; only the battle runs on the stepped clock. Two runs still agree:
  the battle's setup does not depend on the clock (observed: the obstacles follow the tile).
- Display `:99` belongs to the driver; `setup.sh` uses `:98` for `wineboot`.
- **Two instances side by side** (E17 M5 T8a): `H3_RUN` (the run directory's parent, default
  `original-data/wine`), `WINEPREFIX` and `H3_DISPLAY` (default `:99`) choose another instance
  for `setup.sh` (one setup at a time: both boot on `:98`) and for `h3drive.py`; each run ends
  the games of its own prefix only, and `h3mem.game_pid` reads only its own prefix's game (at
  first it took the first `Heroes3.exe` found, the other instance's: reads and writes went to
  the wrong game). Since E17 M5 T8b1 (R7-3, R7-4) both refuse `H3_RUN` without `WINEPREFIX`
  (the default prefix is the other instance's: its game ended, its drive D: moved), `setup.sh`
  makes both paths absolute, `Game.start` fails unless the prefix's `dosdevices/d:` is the run
  directory, and the display's Xvfb is matched by its whole number. Give each instance other ids (`clients/out/<kind>/<id>` and
  `kept/` are per id), leave `drawn --record` to after both, and rerun a `CHANGED` alone before
  believing it (two games load both cores: the trap of a build beside a capture).
- A click at the frozen clock acts at once and the computer's reply too (the AI acts in the same
  millisecond); a sequence's timeline therefore also holds the computer's moves. A click on an
  enemy the active stack cannot reach may still end its turn (seen once with Angels): click
  reachable hexes.
- The combat speed lives in the prefix's registry (`Combat Speed`, 0 to 2, not set by
  `setup.sh`: 0); a run at another speed sets it with `wine regedit` and puts it back.
  Creature Info's level too (`Combat Army Info Level`, unset: 0): a situation's `army_info`
  sets it and `Game.stop` puts the prefix's back, also after a `key:F5` (E17 M6 T4b2b1); a
  capture of the original at another level than its `frames.toml` says differs on every hover.
- `setup.sh` sets `Show Route` (the game's default in a new prefix is 0: the first click on a
  tile walks at once). The game also walks on the first click when the hero's path already ends
  on that tile; `walk` notes it under "anything odd".
- On the adventure map a click on another of the player's heroes routes the selected hero to it
  (a meeting): heroes are selected from the hero list only. The list holds the heroes by their
  type's number, not in the map's order; with more than five the harness scrolls it to its top
  first, then down to the hero's row (H2).
- The panel's level button changes with the map (enabled on a two-level map) and the level shown:
  the `adventure` probes leave it out (H2).
- The game finds the tile under the mouse (adventure manager +0xE8) again only when the mouse
  enters another of the view's cells: after the view moved under a mouse that stays in the same
  cell, it keeps the tile it saw before (E08 T57, batch E7b's E7-23: a click there would act on
  the old tile). `hover` checks the tile and moves the mouse through the next cell when it is
  stale.
- The adventure panel takes the current player's colour: the `adventure` probes are the ones
  equal on Red's and Blue's turn (`adventure_map`, Red's, stays for the battle's recipes).
- A player without towns gets a message at the end of its turn and at the start of its next
  ("you have lost your last town"); `dismiss` and `end_turn` click every OK.
- The adventure map walks in real time (the clock runs); a walk is over when the hero, its points
  and its player's resources rest for 1.5 s. Keep heavy builds off the machine while a batch runs.
- Auto combat plays a human side's creatures only with the setting `Combat Auto Creatures` on
  (`setup.sh` sets it; a new prefix holds 0, and then the button only sets a flag and the turn
  still waits: 0x474CDF). The capture set never turns auto combat on. A sequence's
  `auto_creatures` and `auto_spells` set them for its run (E17 M6 T5b1).
- Auto combat does not play a battle between two human players in hot seat (E08 T32b1: neither
  its key nor its button did anything on a human stack's turn): a hero against another player's
  hero is played by `attack` or a plan.
- A game's first battle takes orders later than its later ones: a key before a stack's turn is
  lost (E08 T22a3: batch E3b stalled at its first battle in every run). `fight`'s auto combat
  waits for an active stack and presses again after a 10 s stall.
- A player left without heroes and towns is out, and with one human left the game is won: the
  Hall of Fame shows and the batch stops (`neither the adventure map, a battle nor a dialog`). An
  experiment map keeps each player a hero after its battles (the check gives Blue a second one).
- A player without towns gets "you have lost your last town" after each battle too.
- Days waited (`days`) cost every player's turn: batch E7a's third run (E08 T57), its heroes
  without Logistics, ended the turns into a sixth day and stopped at a turn's start on a screen
  `dismiss` could not pass (not identified; the display is now kept as `not-dismissed.xwd`). An
  experiment map's players hold no towns: keep a batch within a few days.
- The harness check's Gear battle (a plan between two heroes) stopped once in two runs (E08 T57):
  no attack cursor over the Archangel's hexes, the cursor's frame 6 at every point tried; the
  next run passed. Run the check again before suspecting a change.
- The dialog's text is read from the topmost dialog's text items (design §6.3), not from the game's
  message buffer (0x6973D8), which a dialog with a map's own text may not touch.
- The game's memory can lag its screen by a step: after an animation it starts the next turn in
  the same millisecond after the 20 clock reads the driver waits for (design §7.9). A state read
  then is one step behind; the frame check draws the viewer's own timeline for that reason.
- Inside an animation the memory holds the frame drawn, the screen the one shown (design §7.1):
  never render the memory's poses as the screen at that time.
- The battle runs one idle step for a clock step of 100 ms or more (its next time moves to now,
  0x496820), so a jump to a frame far on would show too few steps (the outline's pulse, the
  flags, a hero's idle motion): `capture` steps at most 100 ms at a time (M3 T3a).
- In a battle in progress (M3 T1a) the game names a striker the active stack again while it
  turns back after its attack, so `turn:` waits for the stack named, not for any active one; a
  click before the turn starts is lost, and `click:` parks the game's cursor afterwards (the game
  draws it into the frames). A plan's turns (`h3adv.play_turns`) read the turn again after their
  settle since E09 T3b: in batch TWN-1's 3b the Archangels' blow that killed a stack was read as
  their turn again, and the order went to the next stack's (the cursor's query over the target,
  frame 5 everywhere; `no attack cursor`).
- Under load (a build beside it) a sequence once read the computer's first frame a millisecond
  late (`melee`: 1919 for 1918, `CHANGED`): the turn's start ran after the 20 clock reads the
  driver then waited for. A sequence's steps now wait for 500 reads; still, run `sequences` and
  `frames` on an otherwise idle machine and rerun a one-line change before believing it.
- An agent's background shell job is stopped after 2 hours (the agent harness's limit, not the
  sandbox's; a process detached with `nohup … &` is stopped minutes after the agent's turn ends),
  and all 31 sequences take longer: T9a's first loop over every `frames --only <id>` was stopped
  inside `dispel`. Run them in batches of up to ten, one background job each, that start no new
  sequence after about 75 minutes (a sequence takes 2 to 18), and the next batch after it.
- A game started right after another stopped can dump no 5-6-5 screen for longer than
  `xwd_bytes`' five tries (M3 T9a: `set` stopped so twice, after 27 and 62 frames, and one
  `frames --only` at its start). Since M3 T9b-1 a game's menus (`Game.wait`) wait through it
  until their timeout, saying so on stderr (`came after an unreadable display`, with the
  dump's header), and a timeout names the fault; a whole `set` passed at once (8 minutes).
  Elsewhere `xwd_bytes` still stops after five tries (`Unreadable`, with the last fault).
- A game can crash on the new-game screen (E17 M5 T8b1, once in 37 sequences: a page fault in
  `rumour_pick_text` 0x4CCF8C, a null read, the first silent run after three sound runs in its
  prefix): Wine's crash dialog then fills the display (a dump of depth 24), and the screen's
  timeout names the crash from the run's `wine.log` (`Game.crash_note`). Run it again; the rerun
  passed.
- Two heroes of one name on a map (E09 T75, batch TWN-8c): an opponent hero without `name` in its
  spec takes the encounter's id, the encounter's own hero's name, so `select`, `hero[<name>]:`
  and `pool:<name>` stop (`2 heroes named …`). Name every opponent hero in the spec
  (`TWN-4-4x`, `TWN-8-6x`) before a batch's first run.
