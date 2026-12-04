# E27 — log (the game shell)

Done tasks in full, oldest first. Grep a task id (`## M1 T1a`); never read it whole once it grows.

## M0 — the refinement (2026-11-12)

On `client/e27-m0` (docs only) and `shared/e27-m0` (BACKLOG), with the user; `master` at `2baf95b`
(#866 and #867 merged that morning). No original data staged.

- **Read before the questions:** `h3_game::GameSetup` and `PlayerSetup` (`crates/h3-game/src/setup.rs`,
  `town.rs`'s `PlayerStart`): the human flag, the faction's choice, the hero's pick and its offer
  (TWN-SET-006), the difficulty, `validate`; no starting bonus, handicap or victory and defeat
  (GAM-RES-003: "a computer player's bonus and the handicap (E10)"); `h3-files`' adventure replay
  format (v12) as a save; the map-client lane's HANDOFF: 8 of the 160 shipped maps import whole.
- **The clips:** the table of the installation's `Data/VIDEO.VID` (173 entries) and
  `Data/H3ab_ahd.vid` (7) listed on the user's computer by a short script reading only the
  tables (`device_bash`, the installation read only); the result in `E27-design.md` §1.
- **Asked** (four questions at once) and **answered:** CLT-Q79 (the setup: `GameSetup`, E10 adds
  what it lacks, stubbed until then, no new crate), CLT-Q80 (FFmpeg's Smacker decoder ported),
  CLT-Q81 (the screens built, the effects stubbed), CLT-Q82 (four milestones, the campaign screens
  to E20); the agent's stated defaults kept (CLT-Q83).
- **Written:** the epic refined (decisions 4 to 8, the scope without campaigns, M1's tasks), the
  design note §1, M1's tasks in the lane's queue (the inbox's E27 entry to the archive), the
  adventure lane's inbox (E10's gaps), the map-client lane's (the hand-over, the system menu);
  BACKLOG's E27 in progress and E20 with the campaign screens (`shared/e27-m0`).

## M1 T1a1 — the catalogue, part 1a: the start, the main menu, New Game's and Load Game's menus (2026-11-12)

On `client/e27-m1-t1a1` (docs and the address map) and `shared/e27-m1-t1a1` (BACKLOG's tutorial
line), the user present; `master` at `35fc648` (#868 to #871 merged that morning). T1a cut with the
user at its start (decision 9: T1a1 here, T1a2 Multiplayer, the hot seat's names, High Scores and
Credits).

- **Staged at the start** (57 files: the four LODs one a call, the executables, the five DLLs,
  both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the 40 MP3s); then, while the
  computer was online, **`original-data/shell-videos.vid` made on the user's computer** from the
  installation's `VIDEO.VID` (read only: its ten shell entries in `VIDEO.VID`'s format and order,
  106 901 444 bytes, SHA-256 `f04fbb39…`; a first version with `h3ab_ahd.vid`'s `Credits.smk`
  rebuilt without it, the two names being one ignoring case) and staged. The computer went
  offline during the reading; nothing else was needed.
- **Read** (`E27-design.md` §2; 59 new map entries, 4 updated): `win_main` 0x4F7A30; `game_main`
  0x4EE3E0 (was `new_game_start_other`, E09's name from two sites) from its start to the menu loop
  and its cases; the full-screen and framed clip players (0x5972D0, 0x4EE1B0), Smacker's opener
  and lookup (0x598AF0, 0x598790), `videos_resume` (H3API's guess there wrong), `video_frame_ready`;
  the settings `Show Intro`, `First Time`, `Bink Video` and the speed test's three; the main menu
  (0x4FB2A0, 0x4FB6E0, 0x4FB710 whole), the game-type menu for New Game and Load Game (0x4D54C0,
  0x4D5910, 0x4D5940 whole), the tutorial's start, the loading screen (0x4ED350), `ProgressBar`'s
  only opener (0x557480); the clip table's 141 entries (it had six). Checked privately in the
  staged data (never committed): the clips' headers, the PCXs' and DEFs' sizes and frame counts,
  the placeholder clip's pixels against `GamSelBk.pcx`'s corner (`ffmpeg` decoded it), the text
  records' subjects (GENRLTXT, Help.txt).
- **Found:** the start's three clips run in sequence and a skip ends it; nothing skips on the first
  run; `NWCLogo` and `H3Intro` play from Bink only with `Bink Video` on (design §1 assumed always);
  `H3X1intr` plays at no constant index (E20's, presumably); the loading bar is a PCX and a DEF,
  `ProgressBar` a network transfer's (design §1 corrected); the menus open clip 33, a 4 × 4
  placeholder on Complete; New Game and Load Game share one dialog; without a CD only
  Multiplayer and Back.
- **Asked and answered:** CLT-Q84 (the tutorial: drawn, a stub; BACKLOG's line), CLT-Q85 (no
  first-run case), CLT-Q86 (the menus' clip: nothing drawn). The agent's calls (not built: the CD
  paths, the disk check, the lobby, the single instance, F4) on M1's review list.
- **Not done:** no harness run (the code was clear; T2 confirms the start's clips, §2.11). Gates:
  `scripts/exe.py check`, `cargo xtask check-exe-map`, `check-docs`, `check-lane`.

## M1 T1a2 — the catalogue, part 1b: Multiplayer, the hot seat's names, High Scores, Credits (2026-11-12)

On `client/e27-m1-t1a2` (docs and the address map), the user present; `master` at `a396c3f` (#873,
#875, #876 merged). Judged one task at its start (about 5 KB of code for Multiplayer, 5 for High
Scores, 1 for Credits); no cut needed.

- **Staged at the start**, the user's computer about to go offline: the four LODs one a call, the
  executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the 40
  MP3s, `shell-videos.vid`; besides, from the SoD folder (read only) its small `VIDEO.VID`,
  `H3bitmap.lod` and `Heroes3.exe`, and Complete's three manuals (unused). Complete's and SoD's
  `VIDEO.VID` tables listed on the computer: SoD's `CREDITS.SMK` and `.BIK` are a real clip (556 ×
  100, 12 frames at 6 a second), Complete's placeholders.
- **Read** (`E27-design.md` §2.6 to §2.9; 66 new map entries, 7 updated): `multiplayer_dialog_run`
  and `multiplayer_dialog_init` whole (the items, the two stages 0x50EFC0 and 0x50EEF0, the click
  handler 0x50F4E0 and its switch, the procedure 0x50F940); the default dialog procedure and its
  mouse move and right press (0x5FF820, 0x5FF6E0, 0x5FF790: H3API's names confirmed); the hot seat
  (0x511D40, the names dialog 0x511E20 whole, its edits' keys and ring, OK's rule, the names'
  record 0x69CA50); the network paths (TCP/IP, Host, Join, Search, the DirectPlay wrapper) only by
  their entry points, texts and pictures; `ProgressBar` a network game's save transfer
  (0x4CAFD0, 0x4CBD40). High Scores: the manager (its constructor, its load of `HiScore.dat`, the
  defaults from `CampHigh.txt`, `ResetScores`), the dialog, its draw and its procedure whole, the
  creature table 0x67F1FC. Credits whole (the scroll's three phases, its clock, `Credits.txt`'s two
  records, `video_playing`). Checked privately in the staged data (never committed): the PCXs' and
  DEFs' sizes, `Help.txt`'s and GENRLTXT's records' subjects, `CampHigh.txt`'s and `Credits.txt`'s
  layouts, the clips' headers.
- **Found:** the Multiplayer dialog has two stages (the six connection types; Host, Join, Search
  and a session list); Hot Seat only without the CD notice; Online runs `online\autorun.exe` and
  ends the game; the hot seat's OK needs two names and the names are packed; `HSANIM` and `HSLOOP`
  are a won scenario's (0x4F3F60, T1b), the High Scores screen plays no clip; the creatures are
  the adventure map's monster DEFs by score (a campaign's divided by 5), stepping every 200 ms; the
  scores live in the installation's `DATA\HiScore.dat`; the credits move 2 px per frame of the
  menus' clip and end at once without one; unused assets (`muhotchk.pcx`, `mudiaddr.pcx`,
  `mupuaddr.pcx`, `Help.txt` 558).
- **Asked and answered:** CLT-Q87 (the network modes drawn, a stub), CLT-Q88 (the credits ten
  steps a second, no clip), CLT-Q89 (Cancel's item and no check box, as the original's); decision
  10. The agent's calls (the scores' file, the name's setting, the leftover file) on M1's review
  list.
- **Not done:** no harness run (T2 confirms, design §2.11). Gates: `scripts/exe.py check`,
  `cargo xtask check-exe-map`, `check-docs`, `check-lane`, `check-stubs`, `check-rules`.

## M1 T1b1 — the catalogue, part 2a: the scenario screen, its list and information panel (2026-11-12)

On `client/e27-m1-t1b1` (docs and the address map), the user present; `master` at `21d6ba0`
(#881, #882 merged). **T1b cut in three with the user at its start** (decision 11): the scenario
screen alone is about 80 KB of code in about 110 functions, one dialog for a new game, a load and
a save; T1b1 the frame, the list and the information panel, T1b2 the players' setup, the random
map and the begin, T1b3 the system options, the menu in play and the end.

- **Staged at the start**, the user's computer about to go offline: the four LODs one a call, the
  executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the 40
  MP3s, `shell-videos.vid`; all checked by SHA-256 against the computer's. Besides, the
  installation's three saved games (`AUTOSAVE.GM1`, `AUTOSAVE.TGM`, `save1.GM1`, read only) copied
  into the user's `original-data/games/` and staged, for T2's load and save screens. The end's
  clips (`LoseGame`, `hsAnim`, `hsloop`) are already in `shell-videos.vid`; `Endgame` is a
  campaign's (E20), so T1b needs no clip beyond them.
- **Read** (`E27-design.md` §3; 76 new map entries, 1 updated; `structs.toml` `scenario_dialog`
  and `scenario_info`): the constructor's items and modes (a call summary per item: the creators'
  arguments, the conditions by mode), the run, the procedure and its keys, the click handler's
  cases 107 to 195, the right press's dispatch, the list's panel, build, header read, finish,
  sort and its six comparisons, filter, the rows' drawing, the information panel's draw,
  `scenario_select`, the flags, Begin's checks (to the load and the start), the save's name, the
  delete, the busy cursor's helper thread, the vcdesc and lcdesc loaders, the hints' table. Not
  read: the map and save header readers (0x513320, 0x4BC750), the load (0x58C290), the teams
  dialog, the library sort routines beyond their comparisons, and T1b2's parts (the slots, the
  players' rows, the random map, the start). Checked privately in the staged data (never
  committed): the PCXs' and DEFs' sizes and frames, GENRLTXT's, `ArrayTxt.txt`'s and `Help.txt`'s
  records' subjects.
- **Found:** a new game opens with no left-hand panel (a load and a save open the list); the files
  are read on the main thread with a helper thread moving the busy cursor; unusable maps and saves
  stay listed under GENRLTXT 431; the load and save rows show file names; the list starts sorted by
  the format then the name but records the size's column; four of the six keys leave ties to an
  unstable sort; a double click is any two row presses within 400 ms; the rating depends only on
  the chosen difficulty (80 to 200 %); a single load shows no allies' and enemies' flags; the save's
  extension counts the humans still playing (`.GM<n>`, `.CGM`); the original remembers the last
  map, save name and difficulty between visits (`Arrogance.h3m` and `NEWGAME` at the start).
- **Asked and answered:** CLT-Q90 (ties: a stable sort with the name, then the file name), CLT-Q91
  (both oddities fixed); decision 12. The agent's calls on M1's review list (item 3).
- **Not done:** no harness run (T2 confirms, design §3.11). Gates: `scripts/exe.py check`,
  `cargo xtask check-exe-map`, `check-docs`, `check-lane`, `check-stubs`, `check-rules`.

## M1 T1b2 — the catalogue, part 2b: the advanced options, the random map, the begin (2026-11-12)

On `client/e27-m1-t1b2` (docs and the address map), the user present; `master` at `9c1a048`
(#885 merged). **Kept whole with the user at its start** (about 23 KB of code beside the dialog's
network handlers, about 10 KB, only noted).

- **Staged at the start**, the user's computer about to go offline: the four LODs one a call, the
  executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the
  three saved games, the 40 MP3s, `shell-videos.vid`; all 61 checked by SHA-256 against the
  computer's. No clip beyond `shell-videos.vid` is needed.
- **Read** (`E27-design.md` §3.12 to §3.18; 38 new map entries, 16 updated; `structs.toml`
  `scenario_player`, 16 `scenario_dialog` fields, 3 `game` fields): the slots (new and load), the
  records and their initialiser, the version from the slots, the rows from the map, the record
  into the game, the advanced options' show and hide and their items in the constructor, the row's
  draw and its four helpers, the click cases 207 to 270 and 279 to 352, the flag's press single
  and in the hot seat, the name's edit, the hero's step and clash, the hover, the right press's
  popups (their items), the turn duration's bar and texts, the random map's items, toggle, tab
  state and clicks, Begin's random map to its generator, `new_game_start` and
  `scenario_dialog_begin` whole, the header's town draw. Not read: the generator and the random
  map's record in full, the popups' texts' fields, where the name's edit returns its text, the
  network messages. Checked privately in the staged data (never committed): `ArrayTxt.txt`'s,
  GENRLTXT's and `turndur.txt`'s records' subjects; the 159 maps' player blocks (no human-only
  colour; no colour with placed heroes and neither flag nor main hero).
- **Found:** the human records (any colour) and the computer records (by colour); a human's
  Random town takes the town drawn at the list's read (a computer's is drawn at Begin), which a
  single player's row shows first only on a map with a human-only colour (none shipped; CLT-Q95's
  question overstated it as the general case, corrected after the answer, which stands); single player cannot set a handicap; the hero arrows act
  for humans only and skip another human's hero (as the engine's `PickTaken`); the bonus skips the
  Artifact for a colour without a hero and the Resource under a Random town, its popups state the
  amounts (E10's); on a map with a human-only colour the single player is pinned from it on; the
  hot seat's flag press leaves the holder colourless; the turn's duration (1 to 30 minutes or
  unlimited) has no engine field; the random map's Random choices use the C library's `rand`.
- **Asked and answered:** CLT-Q92 (the tab drawn, Begin a stub), CLT-Q93, CLT-Q94, CLT-Q95 (each
  fixed, the original's for the comparisons); decision 13. The inboxes told: the map-client lane
  (the hot seat's hand-over and the turn's clock, for its M5), the adventure lane's E10 note
  amended (the bonus's details). The agent's calls on M1's review list (item 4).
- **Not done:** no harness run (T2 confirms, design §3.18). Gates: `scripts/exe.py check`,
  `cargo xtask check-exe-map`, `check-docs`, `check-lane`, `check-stubs`, `check-rules`.

## M1 T1b3a — the catalogue, part 2c: the system options and the menu in play (2026-11-12)

On `client/e27-m1-t1b3a` (docs and the address map), the user present; `master` at `c7f41ee`.
**T1b3 cut in two with the user at its start** (decision 14): the system options' constructor alone
is 6.3 KB; the end of a scenario is T1b3b.

- **Staged at the start**, the user's computer about to go offline: the four LODs one a call, the
  executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the
  three saved games, the 40 MP3s, `shell-videos.vid`; all 61 checked by SHA-256 against the
  computer's. The end's clips (34 `LoseGame`, 35 `hsAnim`) are in `shell-videos.vid`; 32
  `Endgame` is a campaign's (E20). Neither installation has a `HiScore.dat`; the GOG script sets
  only `First Time`. After CLT-Q96's answer, with the computer still online,
  **`shell-videos.vid` rebuilt there** with the three Smacker copies (13 entries, 184 001 948
  bytes, SHA-256 `825b64d8…`; the ten old clips byte for byte the same; the installation read
  only) and staged.
- **Read** (`E27-design.md` §4; 13 new map entries, 16 updated; `structs.toml`
  `system_options_dialog`, the player record's +0xE4): `system_options_open`, `system_options_create`
  (a call summary; its items recomposed over `SysOpBck.pcx` in the sandbox, every item in its
  box), `system_options_run`, `system_options_proc`, the destructor, `game_save_dialog`'s end, the
  restart in part (`game_main`'s case 107, `game_reload_reset`), `settings_read`'s pairs of names
  and globals, each setting's readers. Checked privately in the staged data (never committed):
  GENRLTXT's and Help.txt's records' subjects, the DEFs' frames.
- **Found:** the dialog's 59 items (the picture, six buttons, twenty volume bars, eleven speed buttons, two
  quality buttons, six boxes, thirteen texts); the six bottom DEFs hold the pressed look in frame
  0; a chosen speed shows as a disabled button; `battle_tactics_global` is the setting Quick
  Combat (renamed `option_quick_combat`; the player record's +0xE4 a network player's copy);
  five more settings named (Autosave, which has no item, Move Reminder, Video Subtitles, Town
  Outlines, Blackout Computer, the last set with Computer Walk Speed 5); Load, Main Menu and Quit
  ask inside the dialog, Restart after it; the settings are saved only when something changed;
  the restart keeps the players' setup and the towns as first drawn and reads the map again.
- **Asked and answered:** CLT-Q96 (Low honoured), CLT-Q97 (the restart as the original's),
  CLT-Q98 (Restart asks inside the dialog); decision 15. The map-client lane's inbox told (the
  settings' readers in play). The agent's calls on M1's review list (item 5).
- **Not done:** no harness run (T2 captures, design §4.8). Gates: `scripts/exe.py check`,
  `cargo xtask check-exe-map`, `check-docs`, `check-lane`, `check-stubs`, `check-rules`.

## M1 T1b3b — the catalogue, part 2d: the end of a scenario (2026-11-12)

On `client/e27-m1-t1b3b` (docs and the address map), the user present; `master` at `7f9107f`.
**Kept whole with the user at its start** (decision 16): the cut offered (the screens after play
against victory and defeat in play, about 4.5 and 7.5 KB of code) was declined.

- **Staged at the start**, the user's computer about to go offline: the four LODs one a call, the
  executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both tars, the
  three saved games, `shell-videos.vid` (21 files, the MP3s not needed for a reading); all checked
  by SHA-256 against the computer's. Neither installation has a `HiScore.dat`.
- **Read** (`E27-design.md` §5; 36 new map entries, 6 updated, ten struct fields):
  `scenario_condition_met`, `scenario_victory_test` (a summary per case: its texts, its branches
  on the network byte), `scenario_loss_test`, `game_main` from 0x4EF80B (the campaigns' path only
  noted), the lost and won screens, the score screen and both scores, `high_score_entry` with its
  items, procedure and edit, and the helpers (`video_stop_all`, `music_service`,
  `player_display_name`, `turn_timer_start`). Checked privately in the staged data (never
  committed): GENRLTXT's records' subjects, `HighName.pcx`'s and `mubchck.def`'s sizes, the clips'
  sizes and frame counts in `shell-videos.vid`.
- **Found:** 0x6972B8 is the scenario's end flag (`scenario_ended`; the adventure manager's
  procedure ends play on it), not a network client's: E08-economy §7.2's reading of `new_day`
  follows (the adventure lane's inbox told); the score is 200 − (days + 10) / (towns + 5), + 25 for
  the Grail dug up by the player, + 25 for the standard victory, times 0.8 to 2 by the difficulty;
  the score screen's five columns; the entry's dialog (no Cancel; an empty name refused); the
  eleventh row takes every score that misses the ten; GENRLTXT 116 is formatted at every end and
  read by no code; the victory codes 11 and 12 have the executable's own English texts. **A
  correction of T1b3a:** clip 34 `LoseGame` has its table's +8 clear, so its Smacker copy always
  plays (design §1, §4.7; CLT-Q96's entry annotated).
- **Asked and answered:** CLT-Q99 (the eleventh row: copied); decision 17. The agent's calls on
  M1's review list (item 6).
- **Not done:** no harness run (T2 captures, design §5.9). Gates: `scripts/exe.py check`,
  `cargo xtask check-exe-map`, `check-docs`, `check-lane`, `check-stubs`, `check-rules`.

## M1 T2 — the harness on every catalogued screen, the reference captures (2026-11-13)

On `client/e27-m1-t2` (the capture harness and docs), the user present at the start; `master` at
`9c61958`. **Kept whole with the user at its start** (decision 18; the cut offered: the tool with
the start and the menus, then §2's other screens, §3, §4 with §5). The user asked for sub-agents
used efficiently: the tool and the `start` and `menus` groups by the session, the other six
groups by three sub-agents, two at a time, each on a Wine instance of its own.

- **Staged at the start** while the user's computer was online: 61 files (the four LODs one a
  call, the executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, both
  tars, the three saves, the 40 non-campaign MP3s, `shell-videos.vid` alone), all checked by
  SHA-256 against the computer's; the computer went offline an hour in.
- **The harness:** `setup.sh` joins `battle-videos.vid` and `shell-videos.vid` into the run's
  `VIDEO.VID` (25 clips); `xdd.dll` puts `SMACKW32.DLL`'s clock on the virtual one, counts the
  clips' reads (in Bink's full-screen loop the game reads none itself), guards `BinkGetSummary`
  (its read speed overflowed on a frozen clock: "division by zero" at 0x100061C4, the game
  stopped at NWCLogo's end) and freezes the clock from the first read (`H3FROZEN`); its ack has 13
  fields. `h3drive.Game` takes `frozen`. `h3shell.py` (new): recipes by group under
  `capture/shell/`, `run` (twice, compared, `--record`), `play`, `learn`, `list`; the steps
  (`STEPS`), the agents' `settle`, `click-wait`, `wait`, `games-time` and `poke` among them;
  `test_h3shell.py` (no game).
- **Recorded** (design §6.1): 84 recipes in eight groups, 864 shots and 27 clips, every one the
  same in both runs but `start-smacker` (from H3Intro's first frame its second run's times 10 ms
  earlier, its 2 586 frames the same; listed). `start-bink` plays the whole start, 2 400-odd
  frames, in about an hour a run.
- **Found** (design §6.2, §6.3; traps into `TRAPS.md` and the runbook): the cursor drawn on a
  later tick; a step given while the game loads or before it took an input moves later times (the
  tool waits for its idle loop; a `settle` for an input that starts a load; the first screen drawn
  before the first step); a clip's frames due from the last one shown. Corrections of the
  readings: the credits' closing text only near the end (§2.9); the lost screen's 1.5 s wait in
  real time (§5.4); a single scenario's human has no name (§5.6). The victory and loss texts
  reached and not (§6.3).
- **Asked** (open, built as the original's): CLT-Q100 (a single scenario's player has no name),
  CLT-Q101 (the multiplayer dialog's stale hint), CLT-Q102 (the options' boxes and bars on a
  release off them). The agent's calls on M1's review list (item 7).
- **Not done:** the `scenario` and `advanced` groups' oddities (their agent's report was lost
  with a sandbox restart; its recipes' `what` lines hold its notes): T3's reviewer. The sandbox's
  VM restarted twice (the runs and agents ended, `--record` now keeps each recipe as it ends).
- **Gates:** the harness check (`h3adv.py batch capture/batches/harness-check.toml`),
  `test_h3shell`, `test_h3drive`, the scoped verify.

## M1 T3 — M1's closure: the fresh reviews, the questions, M2's refinement (2026-11-13)

On `client/e27-m1-t3` (docs only), the user present; `master` at `88ab663` (#900 merged). **Kept
whole with the user at its start** (decision 19; the cut offered: the review and the questions,
then the review list and M2's refinement), with sub-agents used efficiently: one recorded the
groups again, two fresh reviewers, one applied the doc fixes.

- **Staged at the start** while the user's computer was online: 64 files (the 61 of T2 and the
  installation's `README.TXT` and two `goggame` files), all checked by SHA-256 against the
  computer's. The sandbox's baseline (`verify-once.sh clients`) passed on `master`.
- **Recorded again** (`h3shell.py run`, a fresh sandbox, the harness set up anew): every recipe but
  `start-bink` and `start-smacker` (82 recipes), every shot and clip the same in both runs and as
  kept (TCP/IP's stage 2 included: the sandbox's address was the same). The VM restarted once, after
  the runs.
- **Reviewer 1** (the catalogue but §3 and its recipes; 35 findings): stale statements after T2's
  recordings fixed in place (the clip table's order, the loading bar only when a game loads, the
  credits' closing text, the hot seat's OK, the 151 guard as CLT-Q44's, the disabled state's bit);
  the Smacker copies' headers read from `shell-videos.vid` (design §2.1; `start-smacker`'s 9 s more
  are the 10 ms steps' 70 ms a frame, *inferred*); what M2 to M4 still read or record listed in
  design §6.4; the adventure lane's inbox told (E10: the hero's defeat by another team, the score).
  Its kind-4 oddities asked (CLT-Q106, CLT-Q107) or checked: the menus' redraw rectangle measured
  in `menu-new`, `menu-load` (CLT-Q118); a computer's name in its elimination is its colour's.
- **Reviewer 2** (§3 with the `scenario` and `advanced` groups' 383 shots as 76 contact sheets,
  the lost report's work; 22 findings): ten oddities asked (CLT-Q108 to CLT-Q117), seven readings
  corrected in §3 (the popups' sizes, Delete in the save mode, items 132 and 134, button 130 in a
  load, the handicap's popup, the name's edit, the list's scroll), the recipe fixes for M3 in §6.4.
- **The user's answers** (CLT-Q100 to CLT-Q118; decisions 20 to 22): CLT-Q102 as the combat
  options' CLT-Q43 (2), the dialogs' input one implementation (the user: "the code should be shared
  and not implemented twice"); the shell's code as the battle's; the clips' sound exact against the
  DLLs; the score the engine's (E10); CLT-Q107 and CLT-Q117 against the recommendation; CLT-Q116 a
  new option (the original's string, the number of town types from the enabled packs). M1's review
  list rewritten (twelve items) and accepted; M1 moved to `E27-archive.md`.
- **M2 refined** (M2 T0): eight tasks (the epic's M2 table, the queue), the loading bar moved to M3.
- **Change freely** (the agent's): the contact sheets and the crop tool (`/home/claude/tools/`,
  outside the repo); the review list's wording.

## M2 T1 — the Smacker decoder (2026-11-13)

On `client/e27-m2-t1`, the user present; `master` at `202aa3f` (#905 merged). **Kept whole with the
user** (decision 23).

- **Staged at the start**: the 64 files of M1 T3, all checked by SHA-256 against the computer's.
  The sandbox's baseline was lost to a VM restart (the coverage step running); CI's green run on
  `master` (`999bb0e`) stood for it.
- **`h3-smacker`** (pure, `no_std`, no dependency): `Clip` (the header, the frame table, the
  trees; FFmpeg's demuxer's checks), `Reader` (the frames in order: each palette change applied to
  the palette before, the audio packets skipped as FFmpeg skips a discarded stream's, a failed
  frame followed by the next from where its size ends it), `Decoder` and `Frame` (the trees, the
  cache, the four block types and `SMK4`'s two modes; `Frame::written`, the blocks a frame wrote),
  `build` (the writer: shapes, trees, palette operations, files, `Video`'s codes, `sample`),
  `check` (`frames`, `raw`, `hash`, `original_16`). 28 tests and three property tests; 100 % of
  lines and regions. FFmpeg's handling of malformed data kept (bits past a frame's end, a palette
  change failing midway, a size-0 palette change, audio packets' sizes); the `ffmpeg` command
  line's stop at a demuxer error and `avio_feof`'s end are not (the crate's header).
- **`h3-view video --smacker`** (`h3-battle-client`): a video archive's Smacker clips (default
  `shell-videos.vid`) and samples, written as `<stem>.pal8` and `<stem>.565`, compared with a
  reference. **`smackprobe.exe`** (`capture/smackprobe.c`, built by `setup.sh`), **`smacker-dll.py`**
  and **`smacker-check.sh`** (the shell's clips, AB's `Credits.smk` when staged, samples 1 to 8).
- **Checked:** against FFmpeg 6.1.1 (design §7.1); against the DLL, every frame, palette and
  5-6-5 copy of the shell's eight clips and AB's `Credits.smk`, the 5-5-5 copy of `NWCLOGO` and
  `HSLOOP`, and samples 1 to 150, byte for byte. The queue's "seven clips" were eight
  (`CREDITS.SMK`, 4 × 4, counted).
- **Found** (design §7): the DLL's 16-bit copy converts only the blocks a frame writes (CLT-Q119,
  asked and answered: fixed, decision 24); the DLL is `SMK2` only and fails on a byte tree left out
  and on a frame's key-frame mark, which the first samples had (the samples changed: every byte tree
  present, no mark); the trees' sizes are RAD's four bytes an entry plus three; the handle's palette
  at +0x6C is FFmpeg's levels.
- **The agent's calls** (*provisional*, M2's review list): items 1 to 4.


## M2 T2 — the clips' sound (2026-11-13 to 2026-11-14)

On `client/e27-m2-t2`, the user present at the start; `master` at `031a120` (#908 merged). **Kept
whole with the user** (decision 25).

- **The probes** (design §8.1): a stand-in Miles (`capture/mss32.c`, `.def`, `.rc`; built by
  `setup.sh` into the run directory's `mss/`) records every buffer a DLL loads into a sample and
  runs its timers when the probe pumps them; `smackprobe audio`, `binkprobe sound`, `sound-tables`
  and `cdft`; `smacker-dll.py` and `bink-dll.py` write `<stem>.t<k>.pcm` and `<stem>.pcm` beside
  the frames (a run helper that retries Wine's first start).
- **`h3_smacker::sound`**: FFmpeg 6.1.1's Smacker audio and PCM ported (`Samples`, `Codec`,
  `Track::{channels, bits, codec}`, `decode`); the reader hands each described track's packet
  (`Packet::audio`); `build::sound` and the samples carry a random track (a packet each frame but
  the last, so the DLL flushes); `check::sound`. The samples' hashes changed (re-checked against
  FFmpeg and the DLL).
- **`h3_bink::audio`**: the DLL's block decoder (`Track`, `Audio::new`, `Audio::decode`);
  `fft` (Ooura's `cdft` as the DLL compiled it: generated from a scratch symbolic run of the DLL's
  x87 code aligned with Ooura's C, then `makewt` by hand; CLT-Q120, decision 26); `trig` (cosines,
  sines and `pow10` correctly rounded in 124-bit fixed point); `Clip::tracks`, `Clip::audio`;
  `build::sound_block`, `sound_packet`, `sample_sound`; `check::sound`, `sound_tables`,
  `inverse_fft`. 100 % of lines and regions (`clients/scripts/check.sh`).
- **`h3_view::clip_sound`** (`ClipSound::bink`, `ClipSound::smacker`, `volume`; `h3-view` depends
  on `h3-smacker` now, the purity allowlist with it), **`HostSound::play_clip`** (a stream of its
  own, `clip_playing`, `stop_clip`), **`h3-view video`** writes each clip's sound, `--sound-tables`
  and `--play` (the clip's sound through the window's audio at the effects setting 9).
- **Checked** (design §8.2, §8.3): every track of the shell's clips, AB's `Credits.smk` (none) and
  the samples the DLLs' byte for byte; Bink's tables and 120 FFT runs on random values too.
- **Asked and answered:** CLT-Q120 (Ooura's code: ported with his credit, decision 26), CLT-Q121
  (the Bink clips' full volume: every clip at the effects setting, decision 27).
- **Found:** `h3-bink`'s video of the shell's four Bink clips is not the DLL's (the chroma, at
  most 3 levels at the first differences; design §8.4): queued as T2b, before T5. The game cuts a
  Smacker clip's queued sound at its last frame (T5).
- **The agent's calls** (*provisional*, M2's review list): items 5 to 9.

## M2 T2b — the shell's Bink clips' video as the DLL's (2026-11-14)

On `client/e27-m2-t2b`, the user present; `master` at `7573cd8` (#915 merged). One task, no cut.
The original data staged at once (64 files, checked by SHA-256 against the user's computer); the
setup's baseline (`clients/scripts/check.sh`) passed before any change.

- **Found** (design §9): the decoding was right. A scratch copy of `h3-bink` traced each block
  against the DLL's planes: the differing pixels were the decoded frame's one frame earlier, a
  whole block at a time. The game copies each frame by `BinkCopyToBuffer` without `BINKCOPYALL`,
  which copies only the 16 × 16 cells `ExpandPlane` marked changed (and the strips past the whole
  cells), and `ExpandPlane` files the chroma's marks under other cells (half a row of cells per two
  chroma block rows). A model of the copy made all fourteen game clips exact at once; the battle's
  clips are exact with it and without (no capture changes).
- **Built:** `Decoder`'s change mask (`changed`, `mark`: the DLL's indexing; `block_at` returns
  whether a block was of a type but 0), `h3_bink::Target` (`new`, `copy`, `frame`; its module doc
  the reading), `Plane::pixels_mut` and `Frame::planes_mut` (crate-internal), `check::frames_read`
  copying under `Reading::Original`, `h3-view video --original` writing the copied frames,
  `h3_view::clip::Video::decode` copying under `Bugs::Original`; `build::still_cells` (a quarter of
  the cells' luma skipped after the first frame, drawn first so the other blocks stay as they
  were) so that every sample checks the marks. `bink-check.sh` counts the shell's four clips' video
  now; the capture README's `frames` notes the copy.
- **Checked** (`bink-check.sh`, the VM restarted during its run, the rest run by hand on its
  outputs): the shell's four Bink clips (195, 2 426, 126 and 1 545 frames), the battle's ten and
  samples 1 to 8, every frame and track the DLL's; samples 1 to 3 at 256 × 120 through
  `bink-dll.py` by hand. The samples' hashes changed (the DLL's now); each sample's copied frames
  differ from its decoded ones.
- **Asked and answered:** CLT-Q122 (fix: every Bink frame shown whole, decision 28).
- **The agent's calls** (*provisional*, change freely): the names `Target`, `changed`,
  `still_cells`; a target starts at zeros as the probe's buffer; `Reading::Original` covers the
  copy as well as the residues (one switch for the comparisons); the samples' still cells one in
  four, from a source of their own.


## M2 T3a — the shell's frame: the dialogs' input shared, the state machine, `h3-view shell` (2026-11-14)

On `client/e27-m2-t3a`, the user present; `master` at `2e02c90` (#917 merged). T3 cut in two with
the user (decision 29): T3a here, T3b (start-up loading by the LODs' tables) next. The user's
computer left the bridge at the start and came back; the original data then staged at once (64
files, checked by SHA-256 against the user's computer); the setup's baseline
(`clients/scripts/check.sh`) passed before any change.

- **Built, `h3-ui`** (common: the map-client lane's inbox told): `input` (`Input`, `Held`, `Did`),
  the press, hold and release of a dialog's DEF buttons and DEF pictures and its button held by a
  key, the right release ending a button's own loop, the item a right press's help names, the let
  go of a popup's release; the original's profile clicks a picture at a release anywhere
  (CLT-Q43 (2), CLT-Q102), the client's over it alone. Moved from `h3_view::options` (decision
  20): the combat options keep their clicks, sounds and `Did`, their 20 tests unchanged and
  passing; `input`'s own 11 tests on an invented dialog.
- **Built, `h3-view`:** `shell` (`Shell`, `Screen`, `Ended`, `Refused`, `Request`, `Game`, `Choice`,
  `Kind`, `PlayEnd`): the menu loop's switches as read (design §2.2 the top and the main menu's
  switch, §2.4 New Game's and Load Game's, §2.6 and §2.7 the multiplayer dialog's close, §4.3 play's
  requests, §5.3 play's end: the lost screen, the won one, then High Scores); each screen names the
  task that builds it. `shell::text`: the screens' names, the endings' words, `describe`, `ending`,
  `answer`. 16 tests (every screen against every ending; a whole transcript).
- **Built, `h3-battle-client`:** `shell` (`Options`, `run`): `h3-view shell [--script <file>]
  [--no-intro]`, a word a line from standard input or a script (echoed; a refused word exit 1).
- **Checked:** `clients/scripts/check.sh` with the original data staged (the window's staged
  tests among it, the combat options' dialog in them), 100 % coverage of the pure crates; the
  command by hand on a script through the hot seat to a won game's High Scores and Quit.
- **The agent's calls** (*provisional*, M2's review list items 10 to 12): `Input` beside the
  dialog's `Shown`; `message::Open` and `stats::Open` keep their own button loops; the screens and
  endings as two enums checked together; the ids as discriminants; the words.

## M2 T3b — start-up loading by the LODs' tables (2026-11-14)

On `client/e27-m2-t3b`, the user present; `master` at `2996b51` (#921 merged). One task, no cut
(about a dozen files of `h3-battle-client`, one signature of the common `h3-assets`). The original
data staged at once at the start (64 files, checked by SHA-256 against the user's computer); the
setup's baseline (`clients/scripts/check.sh`) passed before any change.

- **Built, `h3-battle-client`:** `lods` (`Lod`, `Reader`, `Lods`; `SPRITES` and `BITMAPS` moved
  there from `render` and `sprite`): an archive listed from its head alone (`min(length,
  lod::MAX_TABLE_BYTES)` read once, `LodTable::parse`), an entry's stored bytes read by its range
  (`LodEntry::stored_range`) and inflated by `lod::read_entry`; `Lods::lookup` searches as
  `render::lookup` did (a DEF in the sprite archives, the rest in the bitmap ones, the base archive
  first); `Lods::batch` reads a batch's entries archive by archive in the order of their ranges,
  through one open file each, and gives them back in the names' order. The set holds paths and
  tables, no file handle (as `videos::Videos`). 3 tests on invented archives (the search lists, a
  batch's order, a missing archive, a bad table, an archive cut or gone after it was listed).
- **The readers switched:** `render::read_archives` and `render::lookup` gone. `render` (the
  still's batch by `Lods::batch`), `battle` (`Ground` holds the `Lods`, no longer the 212 MiB;
  `load_names` one batch, the clips from the video archives as before), `sequences` (the frames'
  batch), `motion` and `log` (`&Lods` for `&[(&str, LodArchive)]`), `text` (the bitmap archives'
  tables, `Lods::open_these`), `sprite` (the four tables; before, the archives read whole one after
  another until one held the entry), the binary's `situation` and `harvest` (`Lod::open` of
  `H3bitmap.lod`, then three and four text tables by their ranges). An asset a checkpoint's batch
  lacks is still loaded as it is drawn (`Battle::compose`, the cursors' DEFs): now a read of its
  range.
- **`h3-view gate`:** opens the archives as the client starts and prints it (each table's KiB of
  the archive's MiB and its µs; the total), then reads every entry by its range in the order of the
  ranges, the read, the inflation and the decoding timed apart; the duplicates compared through one
  reader an archive. `h3_assets::archive::inventory` takes a `LodTable` (common; the gate its one
  caller).
- **Measured** (release, the staged files, a warm cache; `master`'s binary built beside it): the
  start 145 ms for the four archives read whole (212 MiB) → 1.3 ms for their tables (1 250 KiB);
  every entry read by its range in 56 ms; `h3-view render scenarios/battle.toml`'s peak memory
  243 → 28 MiB, its wall time 346 → 201 ms, the same PNG byte for byte. The gate's other lines
  unchanged (11 981 entries, the 679 names, the 1 182 keys, the 1 232 sounds).
- **Checked:** `clients/scripts/check.sh` with the original data staged (the window's staged
  tests among it), 100 % coverage of the pure crates; `h3-view gate` on the staged files.
- **The agent's calls** (*provisional*, M2's review list items 13 and 14): the set's shape; each
  head read up to `MAX_TABLE_BYTES` (312 KiB an archive, as `h3-formats` advises) rather than the
  used table alone; `sprite` needing all four archives; `inventory` on a table.

## M2 T4 — the comparison, the main menu at rest, h3shell's sound, TCP/IP's mask, the window (2026-11-14)

On `client/e27-m2-t4`, the user present; `master` at `421b41b` (#923 merged). The cut offered
(the comparison and the main menu first, the harness's sound and mask next, the window to T5);
the user kept T4 whole (decision 30). The original data staged at once at the start (64 files,
checked by SHA-256 against the user's computer). The VM restarted during the setup's baseline
(files kept): CI's green run on `master` stood in for it.

- **Built, `h3-view`:** `shell::Built` (`Not`, `AtRest`, `Whole`; `Screen::built`: the main menu
  `AtRest`); `shell::look` (`ShellLayout`, `Menu`, `CursorLook`, `Look`; `parse_layout`, `look`,
  `names`) over `clients/layouts/shell.toml` (the cursor, the main menu's `GamSelBk.pcx` and its
  five DEF buttons from `main_menu_layout` 0x63FF28); `shell::replay` (`Step`, `ClipEnd`, `Input`,
  `parse`, `shown`, `Take`, `Stop`, `Replay`): a recipe's steps on the shell's own clock as
  h3shell's runs pass the frozen clock (an input then 100 ms, `until` and clips in 10 ms steps,
  `until` checked then stepped `limit / 10 + 1` times), each shot and clip frame handed to the
  caller; the harness's own steps, an unknown screen name, a screen not built and a press or a
  key on one built at rest stop it. 9 tests.
- **Built, `h3-battle-client`:** `shell` gains `--steps <file> --frames <dir>` (`Drawer`: the
  layout's assets in one batch by the LODs' tables, the background copied whole by `draw_image`,
  the dialog by `h3_ui::paint`, the arrow by `h3_ui::cursor`; each shot `<dir>/<shot>.565`, a
  clip's changed frames `<dir>/<clip>/t<ms>.565`, `replay.txt` with the stop) and `--window`
  (the built screens, the others black, the hardware cursor when SDL makes it, the words from
  standard input through a thread), `--install`, `--pointer`, `--input-step`, `--scale`.
- **Built, the harness:** `h3shell.py drawn [--group] [--only] [--record] [--out]` (no Wine):
  each recipe through `h3-view shell --steps`, every shot and clip against the original's kept
  line (`exact`; else the time, or the pixels' count and box when a `run`'s frames are there) and
  against the viewer's record `shell/drawn.txt`; a recipe's `sound = true` (h3drive's `Game(sound)`;
  each sample started kept as `<id> sound<k> t<ms> ch<c> <length>ms x<loops>`); the steps `mask`
  and `unmask` (a box left out of the later digests, the original's and the viewer's).
  `test_h3shell.py`: 5 more tests.
- **Recorded:** `mp-tcp` again with `mask:180,96,620,124` over its stage-2 shots (the sandbox's
  192.0.2.2 in rows 101 to 114; 18 lines changed, the rest `ok`); `menu-sound` (new): New Game's
  press and Back's each start a 151 ms sample at the press (t0, t100), and the menus' shots are
  the silent recipes' digests at the same times (`menu-new`'s `menu` t100, `back`): the presses do
  not wait for `button.wav`. `menu-main`, `start-plain`, `start-skip-key` and `scores-reset`
  played again with the changed `h3shell.py`: as kept. The adventure harness check not run:
  nothing it runs imports `h3shell.py`.
- **The comparison:** `drawn` over the 85 recipes: 4 shots drawn, 3 exact (`start-plain`'s,
  `menu-main`'s and `menu-sound`'s first: `GamSelBk.pcx`, the five buttons in frame 0 and the
  arrow at the parked pointer, at 0 ms, on the first build); `menu-main`'s `new-hover` drawn, not
  the original's (the hover is T6's); every other recipe stops at its first press (the main menu
  at rest, T6), at the start (T5) or at a harness step (`games-time`, `until-button`).
- **Checked:** `clients/scripts/check.sh` with the original data staged; `python3 -m unittest
  test_h3shell`; the window under Xvfb (SDL's software renderer: the main menu, then New Game's
  stand-in after its word).
- **The agent's calls** (*provisional*, M2's review list items 15 to 20): the replay's shape and
  its stops; the layout's format; `drawn`'s two comparisons and the raw frames; the window's
  stand-ins and cursor; the mask's box; the samples' lines.

## M2 T5a — the start's pictures: the clips timed and drawn, BinkGetRects, the fade (2026-11-14)

On `client/e27-m2-t5a`, the user present; `master` at `4be4d94` (#925 merged). T5 cut in two with
the user (decision 31: the pictures now, the sound in T5b). The original data staged at once at
the start (64 files, checked by SHA-256 against the user's computer). The sandbox's baseline
(`verify-once.sh clients`) died in its coverage step: CI's green Clients job on `master` stood in.

- **Recorded** (`h3shell.py run --once`, the `start` group, for the frames' times and pixels):
  every line as kept (`start-bink` in 25 min, `start-smacker` in 21 min: its second kept run's
  form). Not `--record`: nothing changed.
- **Read** (design §10; capstone over `Heroes3.exe`, `SMACKW32.DLL`, `BINKW32.DLL`): 0x44DD20
  (`NWCLogo` at the corner, the rest centred), the fade 0x602C50 → 0x6030E0 (three steps 50 ms
  apart, then black), `SmackWait` (frames due from the last let through: an unsigned comparison),
  `BinkGetRects` (a bounding rectangle cut in two up to 8 times, sorted top to bottom), the game's
  union of the rectangles in `video_show` (a later rectangle further left shortens it),
  `SmackToBufferRect` glanced at. The map: 0x44DD20 and 0x602C50 read, 0x6030E0 new, 0x5979D0's
  union.
- **Built, `h3-view`:** `shell::start` (`Part`, `Codec`, `Header`, `Pace`, `smack_period`,
  `smack_wait`, `Op`, `Start`, `Source`, `Picture`, `place`, `shown_union`); the replay's start
  (`Replay::new`'s start and its ops' log, `skips`; the start's end the main menu; a release with
  nothing held passing on a screen at rest); `Screen::Start` built whole. 13 tests.
- **Built, `h3-bink`:** `copies` (the DLL's copy of a pixel, `Target::copy` on it) and `rects`
  (`BinkGetRects`). 3 tests.
- **Built, `h3-battle-client`:** `h3-view shell` plays the start (`--video-quality high|low`; the
  replay under `Bugs::Original` with the DLL's reading, the window under `Bugs::Fixed` on
  `ticks_ns`); `Videos` reads `shell-videos.vid` after `battle-videos.vid` when the copy has no
  `VIDEO.VID`. The harness: `drawn` passes `--video-quality low` for `Bink Video = 0`.
- **The comparison** (`drawn --group start`): 11 of 12 exact; `start-smacker`'s clip differs in 23
  of 2 586 frames (`SMACKW32`'s rectangles, not built). Found on the way: a Bink comparison needs
  `Reading::Original` (two of NWCLogo's pixels); the union's arithmetic (43 of `H3INTRO.BIK`'s
  frames). `shell/drawn.txt` recorded (the start group's 11 lines new).
- **Asked and answered** (decision 32): CLT-Q123 (a skipped NWCLogo fades at the corner) and
  CLT-Q124 (the rectangles' union leaves parts of a frame unshown): both fixed, the original's for
  the comparisons. The SMACKW32 rectangles a task of their own (T5a2), the cut offered.
- **Checked:** `clients/scripts/check.sh` with the data staged; the window under Xvfb (the 3DO
  logo, NWCLogo stretched); `cargo xtask check-exe-map`.
- **The agent's calls** (*provisional*, M2's review list items 21 to 26).


## M2 T5a2 — SMACKW32's rectangles: SmackToBufferRect ported, the start exact (2026-11-15)

On `client/e27-m2-t5a2`, the user present at the start; `master` at `6b3087d` (#932 merged). Kept
whole (one task, as queued). The original data staged at once (64 files, checked by SHA-256
against the user's computer); the sandbox's baseline (`verify-once.sh clients`) green.

- **Read** (capstone over `SMACKW32.DLL`, `Heroes3.exe`; design §10): `SmackToBufferRect`
  0x100072D0, its filler 0x10007410, the list's join 0x10007680, the iterator 0x10012760 (some 90
  instructions, not 400: a walk over a byte map), `SmackDoFrame` 0x10005C70 (the filler's stage),
  the decoder 0x10011AB0 and its block routines' prologues (the map of changed spans, 16 blocks a
  byte), `SmackToBuffer` 0x10006B00 (the state allocated zeroed, the clip's place) and `SmackOpen`'s
  flags (interlaced and doubled clips); in the game, `video_show` 0x5979D0's Smacker reads (the
  first call's result unchecked) and the buffer type 0x69FE20 (0x5971F0, 0x598C11; map entry new).
- **Built, `h3-smacker`:** `Frame::spans` (the decoder's map, kept from frame to frame), `Rects`
  (`new`, `decoded`, `next`, `last`, `shown`), `check::rects`. 9 tests.
- **Built, `h3-view`:** `Picture` keeps a `Rects` per part at its place; a Smacker frame shown
  under `Bugs::Original` is the union of `Rects::shown` (`shown_union`), under `Bugs::Fixed` its
  whole rectangle as before (decision 32). 1 test; the Smacker copy test reads the back buffer
  for the original's.
- **Built, the harness:** `smackprobe rects` (`SmackToBuffer` at a place, every frame's calls);
  `smacker-dll.py` runs it at (0, 0) and (83, 187); `h3-view video --smacker` writes
  `<stem>.rects` and `<stem>.shifted.rects` and compares them line by line.
- **The comparisons:** every call of every frame of the shell's eight Smacker clips, AB's
  `Credits.smk` and the eight samples (`smacker-check.sh`) at both places as the DLL's at the first
  run (`H3INTRO.SMK` meets the palette-only frame twice and 97 frames
  without changes); `drawn --group start` 12 of 12 exact (`start-smacker`'s clip line now
  `e5023928774ec68b`, recorded).
- **Found** (design §10; all within CLT-Q124's fix, decision 32, so no new question): the iterator
  reads a word for a byte (an unchanged span joins a run before a changed one); a palette-only
  frame gives an empty rectangle at (0, 0) and then an earlier frame's run (the union from the
  buffer's corner); the box's bottom is the latest run's; a third join of one rectangle would
  make the DLL's copy fault (unreachable from the filler's order; `Rects` stops there).
- **The agent's calls** (*provisional*, M2's review list items 27 to 29).

## M2 T5b1 — the start's sound without the game's run: SMACKW32's frames by its sound, the probes' DirectSound (2026-11-15)

On `client/e27-m2-t5b1`, the user present; `master` at `8026f16` (#937 merged; #936, T5a2,
merged before it). The original data staged at once (64 files, checked by SHA-256 against the
user's computer); the sandbox's baseline (`verify-once.sh clients`) green. **The cut:** offered at
the start (the readings and the build, then the recording), the user kept T5b whole; the first
experiment (`h3shell.py run` of the 3DO logo with `sound = true`: frames at 30, 40, 50 … ms
against 350, 420, 490 … silent) showed `SMACKW32`'s frames following a real-time sound cursor
under Wine, and the user cut it at the game's run (decision 33).

- **Read** (design §11): `smacker_open_in_dialog`'s tracks and volume (0x69FE58; the 3DO logo
  on the same path), `video_open_in_dialog`'s unread 0x694D58, `sound_digital_start`'s
  `SmackSoundUseMSS` and `BinkSetSoundSystem`; in `SMACKW32` the DirectSound path (preference 15
  0 with the game's Miles), the track's buffer, the sound service, the position, `SmackWait` with
  a track, `SmackClose`'s stop, the volume table (`2000 log10(i / 127)`); in `BINKW32` `BinkWait`
  (the clock and the pause flag only) and the Miles functions `BinkOpenMiles` loads; `game_init`
  (`game_samples_load` renamed: the game's initialisation). The map: 0x4ED650, 0x5997D0 rewritten,
  0x694D58 and 0x69FE58 new.
- **Built, the harness:** `capture/vsound.h` (a stand-in DirectSound on a given clock, its log and
  its played bytes), `smackprobe wait` (`SMACKW32`'s WINMM imports at the probe's clock, its timer
  never firing, `smacker_tick` at each reading); `smacker-dll.py` runs it at 1, 5, 7, 10 and 16 ms
  steps (`<stem>.wait<step>`), `h3-view video --smacker` writes the model's and compares them line
  by line; `h3shell.py drawn` passes `--effects 5` for a `sound` recipe.
- **Built, `h3-view`:** `shell::start::SmackSound` (`new`, `wait`, `frame`, `played`,
  `heard_by`), `Start::with_sound`, `Op::Sound`, `Op::Quiet`, `Op::Closed`, `Replay::op_times`;
  `clip_sound::volume` the DirectSound path's (one lower from the setting 5). 4 tests.
- **Built, `h3-battle-client`:** `h3-view shell --effects <0..9>`; the window opens the host's
  sound (none: silent, the Smacker clips on `SmackWait`'s clock), decodes each clip's track on a
  thread, plays it at `Op::Sound`, stops it at `Op::Quiet` (and at `Op::Closed` under
  `Bugs::Original` only); the replay lists `sound`, `quiet` and `closed` with their times.
- **The comparisons:** `smacker-check.sh`: every `wait` line of the six game clips with a track
  (`3DOLOGO`, `NWCLOGO`, `H3INTRO`, `HSANIM`, `HSLOOP`, `LOSEGAME`) at the five steps as the
  DLL's at the model's first run; the played bytes the track's first at every step; the synthetic
  samples' tracks run the DLL's buffer dry (its underrun path, not modelled): their wait lines
  are not compared. The window under Xvfb with SDL's disk driver: the 3DO logo's sound from 0.2 s
  after the device opens, NWCLogo's after the fade.
- **Asked and answered:** CLT-Q125 (the last frame's sound cut at a clip's close: the client
  plays the track out, decision 34).
- **The agent's calls** (*provisional*, M2's review list items 30 to 33).

## M2 T5b2 — the start's sound on the game's run: xdd.dll's devices, Bink's first buffer (2026-11-15)

On `client/e27-m2-t5b2`, the user present at the start; `master` at `ba827cc` (#945 merged). The
original data staged at once (64 files, checked by SHA-256 against the user's computer). The
sandbox's VM restarted during the baseline's coverage step: CI's green `Clients` run on `ba827cc`
stood in. **The cut:** offered in two (Smacker, then Bink), the user kept T5b2 whole.

- **Read** (design §12): `SmackSoundUseMSS` whole (Miles' 24 functions loaded at its first call,
  preference 15, the DirectSound path) and the DirectSound open's timer (Miles' with `AIL_lock`
  loaded, else `timeSetEvent(75, 25)`); `BinkSetSoundSystem` (the open called at once),
  `BinkOpenMiles` (20 Miles functions by name) and its sound system (two buffers of Miles' least
  size, volume 127, no `AIL_start_sample`), the sound service (while the ring holds more than a
  buffer and Miles gives one), its callers (`BinkDoFrame` before and after the audio,
  `BinkCopyToBuffer`, `BinkWait`, Bink's thread), `BinkDoFrame`'s audio into the ring.
- **Built, the harness:** `xdd.dll`'s 7. (`vsound.h` handed to `SmackSoundUseDirectSound` in
  place of `SmackSoundUseMSS`, `SMACKW32`'s `timeSetEvent` and `timeKillEvent` stubs; Bink's 11
  Miles functions answered through its `GetProcAddress` import, the buffers on the virtual
  clock; `clock/clipsound`; the ack's fields 14 and 15), `-static-libgcc` for it (`vsound.h`'s
  64-bit divisions would import `libgcc_s_dw2-1.dll` and the game never start); `vsound.h`'s
  cursor without a played file and its brief log; the stand-in Miles' `MssMinimum`, `MssHold`
  (its always-free buffers loop Bink's service for ever), `MssLoads`; `binkprobe start`;
  `bink-dll.py`'s `<stem>.start` and `bink-check.sh`'s check (the first load in the first frame,
  at the harness's 36 864 bytes); `h3drive.py`'s 15 fields; `h3shell.py`'s voices
  (`clip_voices`, `check_clip_sound`, `kept_line`'s `voice`, `drawn`'s from the replay), 3
  tests; the recipes `start-bink-sound`, `start-smacker-sound`, `start-skip-key-sound`,
  `start-skip-left-sound`.
- **Built, the client:** the replay's `sound` lines with the volume (`clip_sound::volume` of the
  clip's format) and its `closed` lines; `h3_view::shell::start`'s Bink sound from its first
  frame no longer *provisional* (design §12.2).
- **The comparisons:** every new recipe exact at its first recording, its two runs the same:
  `start-smacker-sound` (2 586 frames, the main menu at 180 420 ms; three Smacker voices),
  `start-skip-key-sound`, `start-skip-left-sound` (NWCLOGO.BIK's sound from 5 500 to the press
  at 12 000), `start-bink-sound` (the logo's 69 frames closing at 5 343 ms, NWCLOGO.BIK 5 493 to
  18 430, H3INTRO.BIK 18 580 to 180 250, the menu at 180 400); `drawn --group start` 10 recipes,
  30 lines exact. `smacker-check.sh` as before (110 comparisons, the 30 `wait` files);
  `bink-check.sh` every frame and track as before and the four game clips with a track
  (`NWCLOGO`, `H3INTRO`, `LOSEGAME`, `H3X1intr`) loading Miles' first buffer in their first
  frame (67 200 bytes of sound there; the game's Miles buffer 36 864 for 16-bit stereo, half
  taken for `H3X1intr`'s 8-bit track, *provisional*). `check.sh` and the scoped verify with the
  original data green.
- **Found:** `H3X1intr`'s 8-bit track doubles Bink's threshold, so at a 16-bit track's Miles
  buffer it would never load (design §12.2; to read where AB's intro plays, §6.4); a Bink clip's
  last bytes under a buffer never reach Miles (NWCLOGO's last 0.12 s; §12.4): the original's
  sound ends with its clip either way, and decision 34's fix (the client plays the track out)
  covers it, so no new question.
- **The agent's calls** (*provisional*, M2's review list items 34 to 37).

## M2 T6a — the main menu taking its inputs: hover, press, hotkeys, help popups, Quit's question, the press samples (2026-11-15)

On `client/e27-m2-t6a`, the user present at the start; `master` at `396f6f8` (#953 merged). The
original data staged at once (64 files, checked by SHA-256 against the user's computer). The
sandbox's VM restarted in the baseline's coverage step (CI's green `Clients` run on `396f6f8`
stood in) and again in `check.sh`'s, one build job; the coverage then passed as CI runs it (the
staged-data tests skipped) and those tests on their own (TRAPS). **The cut:** T6 offered by
screen, by pictures and sound, or whole; the user took the cut by screen (decision 35).

- **Read** (design §13): `main_menu_proc` 0x4FB710 whole (the right press's popup, the commands,
  Quit's question, the hover, the redraw of the five and its rectangle, the end), the DEF
  button's loop 0x456328 to 0x4564D3 (every message to the mouse manager first, the moves off
  and on, the release returned as it is off the button), `button_press` 0x456860 (`button.wav`
  at volume 0x40, once, category 3).
- **Recorded** (the harness's `menu-main`, `menu-quit`, `menu-sound` played again, every kept
  line as kept; their frames compared with the viewer's): the hover taken again after a hold's
  release and the question's close; the popup over the hovered button, the cursor hidden; the
  boxes framed in red; the cursor at an even x (E17's 0x50CE04); a pressed Load Game over High
  Scores' top two rows (CLT-Q126).
- **Built, pure** (`h3-view`): `shell::menu` (`MainMenu`: the dialog's input through
  `h3_ui::input`, the hover, the help popups and the question over it, `Boxes`, `Did`, the
  original's draw order behind `Bugs::Original`), `shell::keys` (the table `[shell]`: N, L, H, C,
  Escape; the box's Enter and Escape; `h3_ui::keys::VIEWERS` gains it), `shell::samples`
  (category 3's handles, the harness's numbers); the replay's main menu (the harness's inputs as
  the game gets them, `with_sound`, `samples`), `look` with the menu's state and the cursor's
  show; `Built::AtRest` and `Stop::AtRest` gone; the layout's `player_palette` and `[message]`.
- **Built, the adapters** (`h3-battle-client`'s `shell`): the boxes laid out from the user's
  tables (`shell.main-menu.quit`, `shell.main-menu.help.*` in `keys.toml`), the frames with the
  menu's state and the cursor's even x for the comparisons, the replay's `sample` lines; the
  window's mouse, right button and hotkeys, each press's sample, `MAINMENU.MP3` (decoded on a
  thread, asked for at each main menu), the hardware cursor hidden under a popup. `h3shell.py
  drawn` compares the samples with the original's `sound<k>` lines; one test.
- **The comparisons:** `menu-main` 26 of 26 exact, `menu-quit` 7 of 7, `menu-sound`'s `menu` and
  `sound1` (New Game's press at 0 ms, channel 0, 151 ms); its `new`, `back` and `sound2`, and
  `menu-new`, `menu-load`, `menu-tutorial`, are T6b's (New Game's menu not built). Recorded in
  `shell/drawn.txt`. The window checked under Xvfb (the hover, a popup, the question by Escape,
  Enter ending it). Tests: `h3-view` 660, `h3-ui` 100, `h3-battle-client` 184 with the data staged; coverage 100 %.
- **Asked and answered:** CLT-Q126 (fixed: the five drawn in their order; decision 36).
- **The agent's calls** (*provisional*, M2's review list items 38 to 44).

## M2 T6b1 — New Game's and Load Game's menus taking their inputs: one menu for both kinds, the stale rows (2026-11-15)

On `client/e27-m2-t6b1`, the user present at the start; `master` at `f8ad850` (#958 merged; CI's
`Clients` and engine runs green). The original data staged at once (64 files, checked by SHA-256
against the user's computer: one digest of the sorted lists). The setup's baseline failed in its
coverage step on "H3sprite.lod: not found" (the clone had only the engine's files: the lane's
step 3, `cp -rn`, comes after the setup) and the VM restarted later; CI's green run stood in.
**The cut:** T6b offered whole or cut at the stubs; the user took the cut (decision 37).

- **Read** (design §14): `game_type_menu_proc` 0x4D5940 whole again (no 0x602C50 call; the hover
  by `dialog_item_id_at`, the title included; the redraw of 100 to 105 in the dialog's order and
  its two rectangles; the right press's records 10 to 14; every command ending it),
  `game_type_menu_create`'s item order (title, Single, Campaign, Tutorial, Multiplayer, Back) and
  its title a 16-bit picture.
- **Recorded** (`menu-new`, `menu-load`, `menu-sound` played again: every kept line as kept,
  frames compared): the menu opening with none hovered under the pointer; Single's rows 4 to 6 and
  Back's 567 to 569 keeping the frame the button's own loop last showed whole (66 and 105 pixels).
- **Built, pure** (`h3-view`): `shell::menu::Menu` for both kinds (`MainMenu` gone: `Kind`,
  `Menus`, `Did::ended` the shell's `Ended`, `Boxes::question` an option), the original's stale
  rows as `Stale` layers (`Menu::stale`, `outside`), `dialog_draws` and `box_draws`; the keys'
  `Command::Choice` in `Context::GameType` (S, M, C, T, Escape: `single` to `back`); `Choice::of`;
  `look::MenuLayout` (`redrawn`, `titles`, `dialog_for`), `Look::stale` and `over`; the replay
  opening whichever menu its screen is; the layout's `[game_type]` and the main menu's `redrawn`.
- **Built, the adapters** (`h3-battle-client`'s `shell`): the three menus' boxes
  (`shell.game-type.help.*` in `keys.toml`: `Help.txt` 10 to 14), the stale rows copied over the
  frame, the window's events to whichever menu shows (opened at each screen change, the music asked
  for at each).
- **Found:** the window never got N or L (`h3_sdl::Key` lacked them: T6a's window check tried
  Escape and Enter only); `Key::L` and `Key::N` added (the foundation, additive).
- **The comparisons:** `menu-new` 27 of 27 exact, `menu-load` 27 of 27, `menu-sound` 5 of 5
  (`sound2`: Back's press at 100 ms on channel 1), all at the first run; every other recipe as
  recorded. Recorded in `shell/drawn.txt`. The window checked under Xvfb (New Game's menu by the
  mouse, a help popup, Escape back, the hotkeys once focused by a click).
- **No new question.** **The agent's calls** (*provisional*, M2's review list items 45 to 50).

## M2 T6b2 — the stubs and the client's own pack: Campaign, Tutorial, High Scores and Credits as notices over their menus (2026-11-16)

On `client/e27-m2-t6b2`, the user present at the start; `master` at `f6dd6d3` (#964 merged; CI's
`Clients` and engine runs green). The original data staged at once (64 files, checked by SHA-256
against the user's computer: one digest of the sorted lists), `cp -rn` into the clone right after
the setup started; the setup's baseline stopped before its coverage step (TRAPS: coverage with the
data staged restarts the VM), CI's green run on the same commit standing in. Kept whole (a small
task on T6a's and T6b1's machinery).

- **Nothing read:** the stubs are the client's own (decision 37; design §15).
- **Built, pure** (`h3-view`, `h3-ui`): `shell::Built::Stub` (the campaigns' selection, the
  tutorial, High Scores and Credits); `shell::menu::STUBS` (each stub's screen, the menu under it,
  its OK's ending), `Menu::screen`, the notice as a box over the menu (`Over::Notice`: the box's
  inputs as Quit's question, its OK the stub's end), `Menus::notices` and `Menus::opened` by the
  stub's screen; `look::look` by the menu's screen and kind; the replay opening a menu only on a
  screen built whole and stopping at a stub; `h3_ui::text::pack::Pack::lacks`.
- **Built, the adapters** (`h3-battle-client`): the client's own pack `clients/text/en.json`
  (`shell.stub.campaigns`, `.tutorial`, `.high-scores`, `.credits`; their keys in `keys.toml`
  without original forms), `text::OWN_PACK` and `text::own_pack` (beside the key catalogue,
  checked: entries, placeholders, every own key given), the catalogue's order (the player's, the
  client's own, the original's) in `log::catalogue` and `h3-view text`, the gate's line for it;
  the shell's notices laid out at the start (style 1, red).
- **The comparisons:** `h3shell.py drawn`: 89 recipes, every one as recorded (122 shots drawn,
  all exact); `menu-tutorial`, `scores-*` and `credits-*` stop where they did (`not-built`), so
  `shell/drawn.txt` is unchanged. The window checked under Xvfb: each notice over its menu (New
  Game's for Campaign and Tutorial, the main menu's for High Scores and Credits), its OK by the
  mouse and by Enter back to that menu opened anew, the hotkeys T and H.
- **No new question.** **The agent's calls** (*provisional*, M2's review list items 51 to 55).

## M2 T7 — the Multiplayer dialog's first stage and the hot seat's names: the edit field, the network's notice, the scenario screen's stub (2026-11-16)

On `client/e27-m2-t7`, the user present at the start; `master` at `fcc19e7` (#967 merged; CI's
runs green). The original data staged at once (64 files, checked by SHA-256 against the user's
computer: one digest of the sorted lists), `cp -rn` into the clone right after the setup started;
the setup's baseline stopped by a watcher as it reached coverage (fmt, clippy, the doc tests and
deny passed), CI's green `master` standing in. The cut at the dialogs offered (T7a, T7b), kept
whole (decision 38).

- **Read** (design §16): the edit whole (`edit_create` 0x5BA920, its vtable 0x642D40, `edit_proc`,
  `edit_key`, the input manager's table and translation 0x4EC8C0 and 0x4EC6F0, the character's
  filter, `edit_text_store`, `edit_refuses_key`, `edit_draw`) and the text drawer's caret
  (`text_draw`, `text_draw_line`); the dialogs' texts' arguments (the status lines' fill, their
  last argument 8 not the state's bit 8), `dialog_item_at`, `dialog_item_enable` (0x20, not 8);
  the menus' hover statics' only writers.
- **Recorded** (`h3shell.py run --group multiplayer --record`): the group's eight recipes as kept,
  both runs the same; two added, `edit-keys` (21 shots: the caret, the keys, the US table, the
  limit, no blink, the name not kept) and `hotseat-long` (5: two 21-letter names hold 20 each,
  shown apart in the advanced options). One run failed on the game's own disk check (the free
  space read as a signed 32-bit number: TRAPS), a 3 GiB ballast file then.
- **Built, pure** (`h3-render`, `h3-ui`, `h3-view`): `text::draw_text_caret`; `h3_ui::edit`
  (`Edit`, `Scan`, `character`, `scan_of`), `Draw::Edit` and `Draw::Fill`;
  `h3_view::shell::multiplayer` (`Multiplayer`, `HotSeat`, `Texts`: stage 1, the hover and the
  status line, the popups, the network's notice, the hot seat's ring, OK by two names, Enter by
  decision 22), `menu::Front` (a menu or the dialog), `menu::Hovers` (CLT-Q128), the scenario
  screen's stub (`STUBS`' six, `stub_name`), `keys::scan` and the dialogs' hotkeys
  (`Command::Dialog`, `Context::Multiplayer`, `Context::HotSeat`), the replay through `Front`
  (scan codes for keys and typed text, `hotseat_names`, `Stop::Stub`), `Built` for the dialog
  and the scenario screen, the layout's `[multiplayer]` and `[hot_seat]`.
- **Built, the adapters:** `h3_sdl::Window::scans` (`KeyScan`, `set1`); `h3-battle-client`'s
  shell: the texts from the key catalogue (`shell.multiplayer.*`, `shell.hot-seat.*`; the own
  `shell.stub.network`, `shell.stub.scenario`), the window's loop through `Front` with the scans.
- **The comparisons:** `drawn --group multiplayer`: 113 shots drawn, all exact (the rest where the
  replay stops by design: the network's notice, the scenario's stub, the harness's own steps);
  every other group as recorded. Fixed on the way: the dialog's shadow, the status lines' fill and
  colour, the hover after a hold, the menus' statics.
- **Questions:** CLT-Q127 (typing by the original's US table), CLT-Q128 (the menus' hover kept from
  their last opening), asked in the session and both answered (b), fixed (decisions 39, 40):
  CLT-Q128's fix built here (the statics in the original's profile alone), CLT-Q127's queued as
  T7b (SDL's text input, the edits' keys in the key table). CLT-STUB-6 (the network modes),
  commented in `docs/stubs.toml` as the lane's others. **The agent's calls** (*provisional*,
  M2's review list items 56 to 64).

## M2 T7b — the edits typing as the keyboard prints: SDL's text input, the edits' keys in the key table (2026-11-16)

On `client/e27-m2-t7b`, the user present at the start; `master` at `929ef3c` (#972 merged; CI's
`Clients` and engine runs green). The original data staged at once (64 files, checked by SHA-256
against the user's computer: one digest of the sorted lists), `cp -rn` into the clone right after
the setup started; the setup's baseline stopped by a watcher as it reached coverage (fmt, clippy,
the doc tests and deny passed), CI's green `master` standing in. Kept whole (the seam offered,
the pure part and the window, not needed).

- **Nothing read** (decision 39; the original's side is §16.1's). `smalfont.fnt`'s glyph widths
  read from the LOD: every byte from 0x20 to 0xFF has a glyph of some width.
- **Built, pure** (`h3-ui`, `h3-view`): `h3_ui::edit::Caret`, `Edit::caret_key`, `Edit::typed`,
  `typable` (the text, caret and room in characters; `Edit::key` through them); `h3_ui::keys`'
  Shift chords (`Chord::shift`, `with_shift`, `Shift+` and `Ctrl+Shift+`, `Keys::chord_command`,
  `SHIFT` refused alone); `shell::keys`' `Context::Edit`, `Command::Edit`, `Command::Ring`, the
  tables `EDIT` and `RING`, `command_for` (Shift's fallback), `shifted`; `Multiplayer::typing`,
  `contexts`, `typed`, the client's profile taking commands (`HotSeat::edit_command`, OK disabled
  moving on) and the original's scan codes (`HotSeat::edit_key`, CLT-Q107's Fixed branch gone
  from it); `Front::contexts`, `typing`, `typed`; the replay's `Given::Typed` and Shift chords.
- **Built, the adapters:** `h3_sdl::Window::set_text_input` and `typed` (a repeat's text left
  out), `Key::Tab`, `BackSpace`, `Delete`, `LeftShift`, `RightShift`; the shell window turning
  text input on while an edit types, the characters merged with the events (`shell::merged`), the
  keys' commands with Shift as held.
- **The comparisons:** `drawn`: 91 recipes as recorded (235 shots drawn, all exact). The window
  under Xvfb with a German layout: `zyüöäß`, `"`, `é` by the dead acute, a capital by Caps Lock,
  the caret keys, the hot seat's ring and Enter (design §17.3). This sandbox's Xvfb ignores
  every keymap change at run time (setxkbmap, xmodmap, xkbcomp): the layout was its default by a
  copied `xkb` directory (TRAPS).
- **Gates:** `check.sh --no-coverage` with the data staged (`RUST_TEST_THREADS=1`), the coverage as
  CI runs it (100 %: two regions found and closed, `Chord`'s `Display` and the original's Escape
  in the hot seat), the scoped verify.
- **No new question.** **The agent's calls** (*provisional*, M2's review list items 65 to 71).

## M2 T8 — M2's closure: two fresh reviews, their fixes, every recipe played again, M3 refined (2026-11-16 to 17)

On `client/e27-m2-t8`, the user present; `master` at `a1d2c71` (#973; T7b's #974 merged; CI
green). Staged at once while the user's computer was online: the 64 files (one digest of the
sorted lists, the same on both sides) and the four manuals and two help files. The setup's
baseline stopped by the watcher at coverage (fmt, clippy, the doc tests and deny passed), CI's
green `master` on the same commit standing in. **Kept whole** (decision 41; the cut offered: the
closure, then M3's refinement in a later session), sub-agents for the bounded jobs: two fresh
reviewers, two fixers in a worktree (`client/e27-m2-t8-fixes`, merged).

- **Played again** (`h3shell.py run`, every recipe twice against `kept/`, on the town lane's new
  `xdd.dll`: `setup.sh` run anew, its inbox note archived): 88 of the 91 recipes the same in both
  runs and as kept (`end-score-press`, the first after a VM restart, 10 ms apart between its runs
  once, a cold start, and as kept at its rerun); `start-bink` as kept in its second run, its first
  showing one frame of the 3DO logo 1 ms late (5578 against 5577, the same picture; coverage and
  a build ran beside it: TRAPS); `start-smacker` and `start-smacker-sound` not played (the two full
  Smacker starts, about 50 minutes each, as M1 T3 left the full starts: the harness's change
  cannot reach the start's clips, and `drawn` compares their every frame). Nothing recorded anew.
  The game's disk check (TRAPS) kept off by a ballast file sized before each recipe.
- **Reviewer 1** (items 1 to 37): 33 kept, 4 changed (2, 10, 15, 23); its findings: F4 skipping
  the start in the window, `message::Open`'s own input loop (decision 20), the DLL's 16-bit copy
  twice, stale headers and comments; two oddities (CLT-Q129, CLT-Q130). Wording fixed in place:
  items 15, 23, 25, 32; design §7.1, §7.5, §8.1, §10, §11.3.
- **Reviewer 2** (items 38 to 71): 29 kept, 5 changed (39, 43, 57, 60, 65); its findings: no user
  key file in the shell window, the music needing the effects, the window's unused scan codes,
  the replay feeding the dialog under the network notice, conflicts across contexts asked
  together, the stale rows' order, duplicated helpers, the glyphs' widths unmeasured, two stubs
  unregistered (CLT-STUB-7, -8 added), the T7b row's "additive"; three oddities (CLT-Q131 to
  CLT-Q133). Wording fixed: items 38, 39, 41, 43, 45, 57; design §15.1, §16.3, §17.2.
- **The user's answers** (decisions 42 to 44): the fixes in T8; CLT-Q129 (b), CLT-Q130 (a),
  CLT-Q131 (a), CLT-Q132 (a), CLT-Q133 not built; CLT-Q134 (a), CLT-Q135 (a), CLT-Q136 (a); M3's
  table as proposed.
- **The fixes, part A:** `h3_smacker::Frame::copy_16`, the one 16-bit copy (the DLL's written
  blocks or every pixel), `check::original_16` and the start's picture on it;
  `h3_view::shell::start::key_skips`, the start's one skip rule (every key but F4), the window's
  `skips_start` on it; `message::Open` holding an `h3_ui::input::Input` (two invisible
  differences: a click draws the button up before the box closes; `let_go(None)` lets go no held
  button, no caller passes it); `smack_wait` taking the profile (CLT-Q129 (b): the client's dates
  each silent Smacker frame from the last one's due time, the original's keeps the DLL's drift);
  `Start::keeps_input` (CLT-Q130 (a), *provisional*: an input during a fade no clip follows
  reaches the main menu as it opens, in order, moves not kept; the replay's and the window's
  `kept`); the decoders' headers and descriptions, `x87`'s range note (the audio's scales to
  about 10^17), the harness's comments, Smacker's own DirectSound buffer.
- **The fixes, part B:** the shell window reads the user's key file as the battle window
  (`--keys` or `keys.toml`, `[shell]`, `window::load_keys` now generic) and opens its sound device
  for the effects or the music; `h3_sdl::KeyScan` keeps only `shift` (`code` and `set1` gone);
  the replay stops at any input but a move under the network notice (`Stop::Stub`);
  `h3_ui::keys::Command::asked_together` (a provided method; the shell's `Edit` asked with
  `Multiplayer` and `HotSeat`); the Multiplayer dialog drawn in `Look::over`, after the stale
  rows; `Did::of_box`, `Did::box_press`, `Did::held` shared by the menu and the dialog; the
  dialogs' own search kept (it differs from `Dialog::item_taking` only at the hot seat's disabled
  OK, whose hint and popup the original keeps); `smalfont.fnt` measured: no glyph from 0x20 to
  0xFF wider than 'M' (13 px), so 20 of any fit the 281 px box. The map-client lane's inbox told.
- **M3 refined** (M3 T0): the census (`h3-map`'s `original_data`): 160 of 160 shipped maps import
  and validate, and each one's game builds at the census's seed; `h3_map::read` of the 160 in 139 to 181 ms in release
  (a throwaway timer outside the repo); the loading bar read at M1 (design §2.1), M3 T6's; M3's
  table T1 to T7 and its review list; the hand-over and Options in the map-client lane's inbox;
  fixer A's gap (a key without an `h3_sdl::Key` variant reaches no window) into M3 T1.
- **The comparisons:** `drawn` with the fixed viewer: 91 recipes, 235 shots drawn, all exact, as
  recorded.
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` with the data staged: every gate passed;
  the coverage as CI runs it (`H3_INSTALL` empty): 100 % lines and regions once a dead guard in
  `Replay::ended` was dropped (its region only); `cargo xtask verify --scope client --summary
  --with-original-data`: no failing step (exit 2).
- **The sandbox:** the VM restarted twice (about 23:17, under the Wine runs beside a parallel
  `cargo test` and rustc on 7 GB, and again at 00:46), and the disk filled once (the two
  checkouts' debug artifacts in one target, 14 GB, beside a coverage target of 5.7 GB): TRAPS.
- **Change freely** (the agent's): the census and font tools (`/home/claude/tools/`, outside the
  repo); the review list's wording.

## M3 T1a — the scenario screen's frame and information panel: a new single scenario's, the list hidden (2026-11-17)

- **The cut** (decision 45): T1 as the M3 table had it could not be exact without T2's panel (the
  screen shows the kept map's information from its first shot), so T1a is the frame with the
  panel, T1b the list.
- **Read** (design §18): the caption button (0x456A50, drawn by 0x456CA0), the scrolling text
  (0x5B9FB0), the constructor's labels, flags, panel buttons, difficulty's buttons, Begin and
  Back, the redraw's name (alignment 0, §3.5 corrected), texts and marks; `difficulty_names` as
  ArrayTxt.txt 142 to 146 (§6.4's item); the busy cursor's stop on the adventure map's arrow
  (CLT-Q137, asked and answered (b): decision 46).
- **Built:** `h3_view::shell::scenario` (the screen: `Scenario`, its `Entry` and `Texts`, `sort`,
  the panel's texts, marks and flags from the entry, the chosen difficulty selected, the buttons'
  hold, Back's ending, the hotkeys, the right press's popups), `Front::Scenario`,
  `Menus::scenario`, `menu::Arrow` (carried in `Hovers`; the menu loop's top resets it at the
  main menu), `look::ScenarioLayout` and `Look::arrow`, the replay's `with_backgrounds`;
  `h3_ui::ui::Caption` (a button's caption, additive in the foundation); the keys' context
  `Scenario` (S, R, A, Enter, Escape); `h3-battle-client`'s `maps` (the installation copy's
  maps read whole at the shell's start, the list's order: 159, the `*.h3m` of the copy's 160
  files, the 160th the tutorial's `Tutorial.tut`) and the shell's `--backgrounds`, the
  second arrow drawn and as the hardware cursor; the layout's `[scenario]` and
  `[adventure_cursor]`; the keys `shell.scenario.*` (VCDESC and LCDESC new tables); `h3shell.py
  drawn` passes a recipe's `backgrounds` (`scn-new`: 0, 0, 1).
- **Compared:** `scn-new` 30 of 31 exact (`list-shown` T1b's), every other recipe as recorded;
  `scn-new` and `scn-list-keys` played again under Wine as kept. The window (the client's
  profile) checked under Xvfb: the screen, Escape back to New Game's menu.
- **M2's leftover** found met: a key without an `h3_sdl::Key` variant reaches the window as
  `Key::Other` (E17 M5 T8b2), which skips the start (7 and Insert skip it, F4 not, in the window
  under Xvfb); a test asserts it; no `h3_sdl` change, no inbox note.
- **The sandbox:** the PC's 64 files staged at once (digest `0a71d131…`); the setup's baseline
  stopped before coverage, but `cargo-llvm-cov` outlived the watcher's kill (TRAPS); the VM
  restarted once during the setup (files kept).

## M3 T1b1 — the list: its rows, sort, filters, keys and scroll bar (2026-11-17)

- **The cut** (decision 47): T1b as queued had a widget not yet in `h3_ui` (the scroll bar, its
  code unread), the list and its right press with the teams dialog (unread); T1b1 the list itself,
  T1b2 the right press, the teams dialog and GENRLTXT 503 in a shot.
- **Read** (design §19): `H3DlgScrollbar` whole for a vertical bar (create, art, draw, procedure,
  press, release, drag, value, ticks, reset; the vtable's +0x34 to +0x40); the filters' and
  columns' creation (the name column 33 high); the rows' draw (the redraw's list part), the keys
  (Page Down nothing in one page, the selection keeping its signed distance), the toggle (the bar
  reset at each showing), `scenario_find_by_name`, the row's click (`text_item_message`: at the
  release anywhere), the sort's and the filter's redraws, `scenario_select`'s partial redraw and
  `scenario_team_flags`' kept strip (CLT-Q138).
- **Built:** `h3_ui::scrollbar` (additive in the foundation); in `h3_view::shell::scenario` the
  list (`ListLook`, `sort_by`, `list_names`, `Entry::players` and `humans`, `Format::mark`, the
  toggle, the build, the rows' draws, the columns, the filters, the keys, the bar, the rows'
  press and double press on the shell's clock, the partial redraw in the original's profile with
  `stale_draws`); `Front::clock`, the window's and the replay's clock; `keys::Command::List`
  (`scenario-up`, `-down`, `-page-up`, `-page-down`: Up, Down, PageUp, PageDown); the replay's
  xdotool Prior and Next as the adapter's PageUp and PageDown; the viewer's `--maps <file>` and
  `h3shell.py drawn` giving a recipe's `maps`; the layout's list items and `[scenario.list]`; the
  keys `shell.scenario.title`, `sizes`, `players`, `size.*`; ten map entries (`scrollbar_*`,
  `players_count_format`) and five updated.
- **Recorded:** `scn-list-keys` again (§6.4: seven Page Ups to the first row, `page-up-first`,
  `up-at-first`; 16 shots, both runs the same); `scn-sort`, `scn-filter`, `scn-info`,
  `scn-difficulty`, `scn-begin-none`, `scn-begin-filter` played as kept. `drawn` recorded for the
  `scenario` group and `adv-single-maps` (they show the list now); `menus`, `multiplayer` and the
  rest of `advanced` as recorded.
- **Compared:** 59 of the 67 shots of `scn-new`, `scn-list-keys`, `scn-sort`, `scn-filter` exact;
  the 8 others (`scn-sort`'s size, players, victory and loss sorts) differ only in their ties'
  order (decision 12; each row's key column the original's, checked row by row). Before CLT-Q138's
  reproduction 49: the partial redraw's size mark and strip.
- **Questions:** CLT-Q138 asked and answered (b) (decision 48: the client draws whole, the
  original's partial redraw for the comparisons; built so).
- **Found on `master`:** the client workspace did not build (#982's `Button::caption` against
  #983's `h3_ui::message`): fixed in #988, merged first; `check-exe-map` lists six addresses of
  E24's design note and `turn.rs` unmapped (the map-client lane's inbox).
- **Gates:** `check.sh --no-coverage` passed with the data staged; coverage 100 % of lines and
  regions with `H3_INSTALL` empty; the scoped verify passes but `check-exe-map` (`master`'s E24
  citations alone, above).
- **The sandbox:** the PC's 64 files and the manuals staged at once (digest `a8cd97a7…`, the
  sorted `sha256sum` lines without their paths' column); the setup's baseline stopped at coverage
  by the watcher (clippy over the workspace passed with #988's fix); the VM restarted once (files
  kept).

## M3 T1b2 — the list's right press and the teams' dialog (2026-11-17)

- **The cut** (decision 49): T1b2 whole, as the user chose; GENRLTXT 503's part fell away
  (below).
- **Read** (design §20): `scenario_dialog_right_click`'s 387 and default cases, the teams'
  dialog whole (`scenario_teams_dialog_new` 0x5764D0, `scenario_teams_dialog` 0x576540,
  `scenario_teams_group` 0x576930, `scenario_popup_proc` 0x575430, the base 0x48FE60), which item
  a right press finds (134 over 132, the bar over the panel, the strip over the flags), the hint
  records of the labels, filters, columns and bar; the toggle's 503 path to its flag's writers.
- **Found:** GENRLTXT 503 shows only after a network game's message 1015 (`scenario_list_reread`
  0x58B120): `scenario_slots_new` builds the list at the opening and sets +0x1864 (design §3.3
  and §19.6 corrected, §20.3). Found by a harness hold built first (xdd.dll's call of
  `scenario_list_build` at 0x5810DB redirected, `hold` and `release` steps, a viewer's reading
  state): the hold was armed and never reached; all of it removed again, nothing of it committed.
  The user told; the item to `CLT-STUB-6`.
- **Built:** `HELPED` to 27 items (105, 132 to 134, 137 to 141, 190 to 195, the bar `BAR` 337,
  checked before the items while the list shows); the teams' dialog (`TEAMS`, `Over::Teams`,
  `TeamsLook`, `Teams`, `teams_names`; the cursor shows; a press, a move, a key change nothing;
  the right release closes it with the whole redraw), `Texts::teams`, the layout's
  `[scenario.teams]` and `ScenarioLayout::teams`, `h3_view::message::frame` public (the frame's
  names as arguments); the keys `shell.scenario.help.*` (16 new), `shell.scenario.teams.title`
  and `.team`; seven map entries new, three updated.
- **Recorded and compared:** `scn-right` played again (both runs as kept); `drawn` 30 of 30
  exact (15 before), recorded; the `scenario` group otherwise as recorded.
- **The sandbox:** the PC's 64 files and the three manuals with `HEROES3.HLP` staged at once,
  each checked against the PC's `sha256sum` (all as on the PC); the setup's baseline stopped at
  coverage by the watcher; CI's green `master` stood in.

## M3 T2a, T2b — the difficulty, the empty list and Begin's message (2026-11-17)

- **The cut** (decision 50): T2 in three, T2a and T2b in this session, the description's scroll
  bar T2c (no shipped map reaches it: the longest of the 159 descriptions fill the box's 7 lines).
- **Read** (design §21): `scenario_difficulty_click` whole; the opening's list build and
  `scenario_list_finish`'s +0x33C (each opening Normal: T1a's kept difficulty corrected);
  `scenario_difficulty_show` 0x586060 and its constructor's call; `scenario_info_draw`'s early
  return over an empty list; the filter's size mark (0x585EFB); `victory_standard_set` 0x4BF780
  (the header's read sets the standard victory of goals 0, 4, 5 and 10; VCMI 1.7.5 compared);
  `message_box_build`'s cursor kept and the default arrow set for its loop.
- **Recorded:** `scn-difficulty` `reopened` (Normal after Impossible), `scn-begin-none` the
  strip's right press (one team of the eight colours) and Hard pressed (selected, no rating),
  `scn-empty-filter` new (the last map's teams over an emptied list, a press, All); both runs alike.
- **Asked:** CLT-Q139 (the empty list's leftovers), answered (b): decision 51.
- **Built:** `OPENING_DIFFICULTY` (was `KEPT_DIFFICULTY`; `opened` no longer carries the choice),
  `choose`, `show_empty`, `begin`, the fields `chosen` and `game`, `Over::Notice` (its inputs as the
  menus' boxes, the context `Question`, the default arrow through `hovers`), the flags hidden at
  the build, the filter's size mark, the teams' dialog of the game's players
  (`Texts::no_maps`); `h3-battle-client`: `maps::STANDARD_ALWAYS`, the box laid out from
  `shell.scenario.no-maps` (GENRLTXT 530). Two map entries new, four updated.
- **Compared:** `scn-info` 21 of 21 (19), `scn-difficulty` 9 of 9 (3 of 8), `scn-begin-none` 7 of
  7 (0 of 4), `scn-begin-filter` 6 of 6 up to its load (3), `scn-empty-filter` 5 of 5; the
  `scenario` and `advanced` groups otherwise as recorded.
- **The sandbox:** the PC's 63 files of `original-data/` and `MP3DEC.ASI`, the four manuals and
  three help files staged at once, each checked against the PC's `sha256sum`; `MP3DEC.ASI` is not
  in the PC's `original-data/install` (from the installation: the HANDOFF's staging line). The
  setup's baseline stopped at coverage by the watcher (its tests run under coverage: none ran);
  CI's green `master` stood in.

## M3 T2c — the description's scroll bar (2026-11-17)

- **Whole** (the user: a couple of small tasks or one bigger one; T2c taken as one, the fallback
  cut reading-and-recording against the viewer named at the start, not needed).
- **Read** (design §22): `H3DlgScrollableText` whole (`scrollable_text_create` 0x5B9FB0, the
  vtable 0x642D0C: added 0x5BA2E0, its procedure 0x5BA4C0, `scrollable_text_set` 0x5BA6E0,
  `scrollable_text_scroll` 0x5BA600; the bar's subclass 0x642CC8, +0x40 0x5B9FA0);
  `font_split_lines` 0x4B5B90 (words, braces counted, a long word cut byte by byte);
  `scrollbar_key_step` 0x596230 (at a key's release; 60 ms with the arrow pressed); the list
  record's `strncpy` of 300 (`scenario_header_read`); `scenario_select` and `scenario_list_sort`
  calling `scenario_to_game` (every select resets the description; the sort before its redraw);
  `scenario_dialog_proc`'s keys at their press (nothing for Left and Right).
- **The harness** (additive): a recipe's `[[recipe.made]]` maps (`made_map`: a shipped map's copy,
  its header's name and description ours, written at each run and for `drawn`, never kept);
  `drawn` gives their paths in `--maps`, the viewer reads a name with a `/` as a file.
- **Recorded:** `scn-long-text` (new; Jihad, Arrogance and "Arrogance Retold", 36 shots; both runs
  alike): the key's press and release apart, the arrows, the track, a drag, the selected row again
  (the partial redraw leaving the lines and thumb as drawn), Page Up over the list, a whole redraw
  scrolled, the keys with the list hidden, Jihad's 300 bytes, the reopening.
- **Asked:** CLT-Q140 (the list's keys at their press and the bar's at their release: Down onto a
  long description shows it from its second line).
- **Built:** `h3_render::text::split_lines`; `h3_ui::scrollbar::KeyStep`, `takes_key`, `key`;
  `h3_view::shell::scenario::description` (`Description`, `DescriptionLook`,
  `description_names`, `DESCRIPTION_BYTES`), `Texts::description_font`, the layout's
  `[scenario.description]`, `ScenarioLayout::description`; `Scenario::new` takes the description's
  look beside the list's; `select` (every select: the kept map, `give_to_game`, the panel) apart
  from `show` (a difficulty's press and the list's showing reset nothing); the description out of
  the partial redraw's own (`redrawn`); a right press with no popup redraws whole (but a row's);
  `Scroll::Left` and `Right` (`scenario-left`, `scenario-right`); `Scenario::keep` and
  `Menus::front(&mut self)` carry the kept map to the next opening (it stayed Arrogance before);
  `h3-battle-client`: the font's metrics (`metrics`), `maps::named` reads paths, the description
  cut at 300 bytes. Eight map entries new (one a global), four updated.
- **Compared:** `scn-long-text` 36 of 36 exact (30 at the first build: the difficulty's press
  reset the scroll; then the kept map); the `scenario` group otherwise as recorded (`scn-sort` 5
  of 13 again once the sort's `scenario_to_game` came before its redraw without the size mark),
  `advanced`, `menus`, `multiplayer` as recorded.
- **The sandbox:** the PC's 63 files of `original-data/` (with `MP3DEC.ASI`, now in its
  `install/`), the four manuals and three help files staged at once, each checked against the
  PC's `sha256sum`; the setup's baseline stopped at coverage by the watcher; CI's green `master`
  stood in.

## M3 T3a — the advanced options' panel, rows, town and bonus (2026-11-18)

- **Cut** (the user, decision 53): T3 in three by recipe (offered: three by recipe, two by drawing
  and choices, two by recipe); T3a whole this session. CLT-Q140 answered (b) at the start (decision
  52) and built first (`Scenario::key`: the bar takes no list key while the list shows, Left and
  Right always).
- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (one digest of the sorted hashes each side). The VM restarted once
  (nothing running); the setup's baseline stopped at `check.sh`'s coverage by a watcher (fmt,
  clippy, doc tests, deny passed).
- **Read** (design §23): the advanced toggle's showing and per-colour loop, the constructor's colour
  loop (the right arrows' frames 1 up and 0 pressed), the row's draw but the hero's portrait, the
  town's and the bonus's arrows, the three popups whole, the right press's bonus texts, the
  horizontal bar's art.
- **Built:** `h3_view::shell::scenario::advanced` (`Advanced`: the records, the rows, the
  showing, the arrows, the popups, the draws; `AdvancedLook`, `AdvancedTexts`, `Record`, `Bonus`,
  `Pictured`, `PopupLook`, `TownPopupLook`, `CreatureRow`); `Seat`'s factions, flags and main hero
  (`MainHero`), `Texts::advanced`, `Scenario::records`, `advanced_showing`, `Over::Popup` (the
  teams' dialog's, renamed), `mouse_dialog`, the list's showing hiding the options; the layout's 102,
  headers, own labels 1030 to 1032 and `[scenario.advanced]`; the keys `shell.advanced.*` and five
  `shell.scenario.*` labels (TURNDUR the catalogue's eighteenth table); `h3_ui::scrollbar`'s
  horizontal draw; `h3-battle-client`: `maps::seat`, `shell::advanced_texts` (the creatures' names
  by original id). `CLT-STUB-9` (the bonus).
- **Compared:** `adv-single-town` 27 of 27 exact (the first build: the labels' keys, the flag
  selected, the handicap disabled, the right arrows' frames, the panel's width); `adv-single-hero`
  3 and `adv-single-maps` 6 exact, every other shot differing in the hero's box alone (T3b);
  `scenario` as recorded after `mouse_dialog` (the hidden headers had taken the columns' and
  filters' presses: `scn-sort`, `scn-filter`, `scn-info`, `scn-begin-filter`, `scn-empty-filter`);
  `multiplayer` as recorded; `drawn.txt` recorded for `advanced`.

## M3 T3b1 — the hero's offer, arrows, portraits and names (2026-11-18)

- **Cut** (the user, decision 54): T3b in two (offered: two, the hero's own popup apart); T3b1 this
  session.
- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (one digest of the sorted hashes each side, `619ed1bc…`). The setup's
  baseline stopped at `check.sh`'s coverage by a watcher (fmt, clippy, doc tests, deny passed).
- **Read** (design §24): the step, the hero arrows' clicks, `scenario_shown_hero` and
  `scenario_shown_hero_name` whole, the row's hero draw, the right press's hero areas, the
  constructor's 163 portraits. Two oddities asked and answered: CLT-Q141 (b) (a main hero of its
  type's portrait shows none; decision 55), CLT-Q142 (b) (a pick named by the main hero; decision
  56).
- **Built:** `scenario::Heroes`, `CustomHero`, `Entry::heroes`, `MainHero::portrait` an `Option`;
  `advanced::Map` (the options' seats, heroes and local colour), `Advanced`'s `hero_list`,
  `step_hero`, `shown_hero`, `hero_name`, `hero_popup` and its profile (`bugs`);
  `AdvancedTexts::hero_names`, `portraits`, `random_hero`; the keys
  `shell.advanced.random-hero.*`; `h3-battle-client`: `maps::rules`, `maps::heroes` (the import
  and the offer by faction; `h3-files` and `h3-game` dependencies), the shell's portraits in its
  batch, `menus` taking the tables; the harvest's `small_portrait` (+0x30) and the asset tables'
  156 (base 128, ab 28; the gate checks both portraits now).
- **Compared:** `adv-single-hero` 26 of 28, `adv-single-maps` 11 of 13 exact (only a hero's own
  popup differs: T3b2), `adv-begin`'s panel exact; every other group as recorded; `drawn.txt`
  recorded for `advanced`.

## M3 T3b2 — a hero's own popup (2026-11-18)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (one digest of the sorted hashes each side: `25d4cb3e…`, the
  manuals `41b14d5a…`). The setup's baseline stopped at `check.sh`'s coverage by a watcher (fmt,
  clippy, doc tests, deny passed).
- **Wine** would not start (wineboot's segfault in i386 libc, then `free(): invalid pointer`): the
  sandbox sets `TMPDIR=/tmp`, which Wine 9's 32-bit loader does not survive (found by halving the
  environment). `setup.sh` unsets it, `h3drive.env()` drops it (the harness, common; a trap in
  `TRAPS.md`). `adv-single-hero` and `adv-single-maps` then played once, every shot as kept.
- **Read** (design §25): `scenario_hero_popup` whole and its call: the dialog 300 × 256 rounded
  to 320 × 256, GENRLTXT 78, the shown small portrait, "%s - %s" of the row's name and the type's
  class, GENRLTXT 79, `un44.def` at the type's frame (156 frames), the specialty's short name
  (HeroSpec.txt's first column, recorded). No oddity.
- **Built:** `advanced::own_hero_popup`, `HeroPopupLook` (`[scenario.advanced.hero_popup]`),
  `AdvancedTexts`' `hero_popup`, `hero_line` (`HERO_NAME`, `HERO_CLASS`), `hero_classes`,
  `specialties`; the keys `shell.advanced.hero-popup.title`, `.specialty`, `.name` (`EXE:0x66033C`),
  the family `hero-specialty` (HEROSPEC, by hero), the battle client's entries of `hero-class`
  (18); `menus` loads the game's rules once (the maps and the classes).
- **Compared:** `adv-single-hero` 28 of 28, `adv-single-maps` 13 of 13 exact (the four hero
  popups at the first build); every other group as recorded; `drawn.txt` recorded for the two.
- **Cut** (the user, decision 57): T3c in two at `adv-single-rest`'s seam (T3c1 the flags, the
  handicap and the name's edit, the first ten shots; T3c2 the duration's bar and the hints);
  the session stopped there.

## M3 T3c1 — the flags, the handicap and the name's edit (2026-11-18)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (one digest of the sorted hashes each side: `25d4cb3e…`, the
  manuals `41b14d5a…`). The setup's baseline stopped at `check.sh`'s coverage by a watcher (fmt,
  clippy, doc tests, deny passed). `adv-single-rest` played once under Wine: every shot as kept.
- **Read** (design §26): `scenario_flag_click` and `scenario_name_click` whole, the hover's
  branch of the screen's procedure, the row draw's end, the name's edit's vtable 0x641C14 (its own
  key 0x57CDC0 and loss of the focus 0x57CEE0, both read whole: the text returns to the record and
  to `network_default_name`), the showing's move of the edit, `dialog_set_focus`. The flag's
  press is followed by `scenario_dialog_redraw` alone: the strip's colon stays without its shadow
  (CLT-Q138's mechanism). New in the address map: 0x57CDC0, 0x57CEE0, 0x641C14.
- **Asked and answered:** CLT-Q143 (the edit's opening pastes the bar's piece at the bar's
  corner, the name's frame doubled; a row's draw shows the name again under the open edit): the
  user (b), decision 58; built so in the client's profile, the original's for the comparisons.
- **Built:** `advanced::EDIT`, `AdvancedLook::edit` (the layout's `edit`), `Advanced::hover`,
  `flag_click`, `name_click`, `close_edit`, `edit_key`, `edit_caret`, `edit_typed`, `piece`,
  `place_edit`, `local_colour`; the screen's `hover`, the name's press and release (CLT-Q43 (2)'s
  rule), `key` taking the scan code, `typing`, `contexts`, `typed`, `team_flags`, `piece_draws`,
  the strip after a flag's press (`strip`); `Front`'s typing and keys to the screen; the look's
  second stale rectangle; `CLT-STUB-10` (the handicap's effect). The piece's rectangle is the
  recorded one (the bar shifted 5 left and 2 up, seen from the edit's corner, 92 × 15), fitted
  first as the reading's (57, 128, 97, 17): 232 pixels off on `name-edit` and `name-typed`.
- **Compared:** `adv-single-rest`'s first twelve shots exact (decision 57's "ten" counted twelve
  by name), and `hidden`; its other 26 T3c2's (the duration and the hints); every other group as
  recorded (93 recipes, 490 shots exact); `drawn.txt` recorded for `adv-single-rest`.

## M3 T3c2 — the duration's bar and the hints (2026-11-18)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (every hash line equal; the PC's shell dropped about 45 minutes in,
  the staging done by then). The setup's baseline stopped at `check.sh`'s coverage by a watcher (fmt,
  clippy, doc tests, deny passed).
- **Read** (design §27): the scroll bar's press, release, drag, move and draw for their
  horizontal branches (the rules on x; the press's thumb 16 wide, not the button), the duration's
  bar's creation (11 ticks, blue, no page, no keys), `scenario_duration_scrolled` whole (the
  duration, a host's message, the whole redraw), `dialog_item_at` (shown and enabled) and
  `dialog_right_click`. The hints of 104 to 344 (record id − 83) for the options' items: one
  text for the eight colours of each group in both LODs.
- **Recipe:** §6.4's `popup-hero-arrow` on row 2's arrow showed none (the hero's arrows hide under
  a Random town, as on row 0, a computer's); the recipe presses the row's town arrow first. Played
  twice and recorded: the seven shots from `popup-hero-arrow` to `hidden` changed.
- **Built:** `h3_ui::scrollbar`'s horizontal input (`axis`, `length`, `offset`, the press, move,
  release and drag on the bar's axis, `HORIZONTAL_THUMB`, the arrows drawn pressed on x);
  `advanced::BAR`, `Advanced::duration`, `on_bar`, `bar_held`, `bar_press`, `bar_moved`,
  `bar_release`, `scrolled` (`CLT-STUB-11`: no timer); the screen's duration bar in `press`,
  `moved`, `release`, `right`, `right_release`, `key` (`duration_held`, `duration_scrolled`: the
  whole redraw), `Scenario::duration`; `HELPED` with the headers, the label and the bar,
  `COLOUR_HELPED` (one key a group for the eight colours), the right press passing over an item
  not enabled (`Advanced::takes`); the keys `shell.scenario.help.*` (15); the layout's duration
  bar without a page (T3a's `step = 1` was a guess).
- **Compared:** `adv-single-rest` 39 of 39 exact; every other recipe of the `advanced` and
  `scenario` groups as recorded; `drawn.txt` recorded for `adv-single-rest`.

## M3 T4a — the hot seat's screen and advanced options as they open (2026-11-18)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (64 of 64 equal). The setup's baseline stopped at `check.sh`'s
  coverage by a watcher (CI's green `master` stands in).
- **Cut** (decision 59): the hot seat's path into the screen read first (0x4EED13: the Multiplayer
  dialog, then Single's `scenario_new`); every hot-seat branch was read at M1, so T4 is building:
  the user took the cut in two (T4a the screen as it opens, T4b the presses).
- **Read** (design §28): the constructor's handicap by the mode (a caption button in the hot seat,
  0x57B0D3), the toggle's single-only disable and edit (0x58164A, 0x58170E), the row's bonus
  arrows and edit (0x58DE46, 0x58DEE5), the list's filter (0x582D41: the record's +8, the list's
  "/" figure, at least 2).
- **Built:** `Scenario::opened_hot_seat` (the shared `open`), `Scenario::hot_seat`,
  `Entry::first_human` (the flags' strip before the options show), `Menus::front` from the
  Multiplayer front's names; `Advanced::seated`, the human records (`Human`: a name and a record;
  the single player's the first, `local`, `local_held`, `human_of`), `seat_humans`, `row_items`
  (the hot seat's handicap a caption button), `takes` by the mode, the hero's arrows a human
  record's, the bonus's every colour's in the hot seat, no name's press there; the screen built
  whole and out of `STUBS`; the layout's `handicap_caption`, `AdvancedTexts::handicaps` and the
  keys `shell.advanced.handicap.0` to `.2` (ArrayTxt 210 to 212). A hot-seat flag's press moves no
  colour until T4b. Tests: `advanced/tests/hot_seat.rs` (seven).
- **Recipe:** `adv-hotseat` played under Wine (both runs as kept): only the background differed,
  at its third, fourth and seventh openings; its `backgrounds = [0, 0, 1, 1, 0, 0, 1]`.
- **Compared:** `adv-hotseat` 8 of 8 exact; `adv-hotseat-rows` `panel`, `handicap-3`,
  `handicap-popup`, `flag-hover-green` and `adv-hotseat-two` `panel` exact (the other 17 shots
  T4b's); `hotseat-names`' and `hotseat-long`'s new `scenario` and `advanced` shots exact; every
  other recipe of every group as recorded. `drawn.txt` recorded for the `advanced` group and
  those two recipes.

## M3 T4b — the hot seat's presses (2026-11-18)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (71 of 71 equal). The setup's baseline stopped at `check.sh`'s
  coverage by a watcher (fmt, clippy, the doc tests and deny passed; CI's green `master` stands
  in).
- **Kept whole** (the agent's call: five small presses on the reading M1 left, the T4 cut's
  second half). **Asked at the start:** CLT-Q144 (the handicap's caption stays with the colour
  while the player moves: (b), the client's follows the player, decision 60) and CLT-Q145 (more
  names than colours never begin in the client's profile: (c), kept, decision 61).
- **Read** (design §29): `hot_seat_colour_cycle` 0x577AE0 whole, the flag's hot-seat branch (no
  clash step, no highlight cleared outside network play), the handicap's press 0x58706A,
  `scenario_hero_step` and `scenario_heroes_unclash` whole with the showing's loop and the town's
  arrow, `scenario_begin_tail`'s 531 and 83, the hiding's +0x1824. **Played** `adv-hotseat-rows`,
  `adv-hotseat-two` and `adv-hotseat-begin` under Wine (every shot as kept) and read their rows:
  the cycle's search starts after the holder's index (+0x74, which M1 had read as −1 at its
  start; its writer not found), so M1's description (the colour to the first player) was wrong;
  §3.14 corrected.
- **Built:** `Advanced::cycle` (the original's: the holder's index + 1, the colour pressed last
  `pressed`, the kept one `kept`, `pressed` forgotten at the hiding), `pass` (CLT-Q94: the next
  player, the two exchanging), the hot-seat branch of `flag_click`; `step_handicap` (+1 modulo 3,
  the caption) and the client's caption from the record at each `refresh` (CLT-Q144 (b));
  `step_hero` passing over `held_elsewhere`, `unclash` after a town's arrow and at the showing;
  `seating` (shared by `seat_humans`), `refusal` and `Refusal`; the screen's Begin over a map
  (`Texts::unplaced`, `too_few`; the keys `shell.scenario.unplaced` GENRLTXT 531 and
  `shell.scenario.too-few` GENRLTXT 83); Begin's box closed without the screen drawn again
  whole (the original keeps a stale strip: `closed-1`). Tests: `advanced/tests/presses.rs`
  (ten).
- **Compared:** `adv-hotseat-rows` 12 of 12, `adv-hotseat-two` 7 of 7 and `adv-hotseat-begin` 7 of
  7 up to its begin exact (`closed-1` of both first differed by the strip's colon, 2 pixels: the
  box's close); every other recipe of every group as recorded (93 recipes). `drawn.txt` recorded
  for the three.
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` passed (4 minutes); `h3-view`'s
  coverage 100% of lines and regions but `book.rs`' known per-crate lines (the hot seat's flag of
  a computer-only colour is hidden, so its press is tested by a direct call); the real-asset
  `gate` passed; the scoped verify with original data passed every step (`check-exe-map` after a
  site for Begin's players' checks, 0x58C11F).

## M3 T5a — the random map's tab drawn and pressed (2026-11-19)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (71 of 71 equal); the PC's clone was behind `master` (#1006), the
  session worked from GitHub. The setup's baseline stopped at `check.sh`'s coverage by a watcher
  (fmt, clippy, the doc tests and deny passed; CI's green `master` stands in).
- **Cut** with the user at the start (decision 62): T5a the tab drawn and its left presses, T5b
  the rest.
- **Read** (design §30): `random_map_toggle` and `random_map_tab_draw` whole, the items'
  arguments (the counts' frames, the constructor's choices: the computer only players 0), the
  presses' cases (the counts' presses build the record, Random teams not), `random_map_info_build`
  whole (the header's fields, the record into the game), what the panel and `scenario_entry_name`
  read, the toggles' calls. **Played** `adv-random` once under Wine (52 of 52 as kept) for the
  original's frames.
- **Built:** `scenario::random` (`RandomMap`: the choices, the tab shown, a random map chosen, the
  own record; `states` as `random_map_tab_draw`, `click`, `build`; `Choices`, `Pressed`); the
  screen's `toggle_random`, `random_built`, `random_click`, `random_size_mark`, `shown_entry` (the
  panel, the game's map and the advanced options' seats read a chosen random map's record first),
  the list's toggle hiding the tab and unchoosing, the options' hiding it; `Texts::random`,
  `Scenario::random_showing`, `random_map`; the layout's 103 (`RanMapBk.pcx`), 280 to 335 (one by
  one), 1040 and 1041 (739, 740); the keys `shell.scenario.random-*` (GENRLTXT 739 to 742, 753 to
  759); the tab's hidden items out of the mouse's dialog. Asked **CLT-Q146** (the teams' 1 and 2
  are 24 high: open, built as the original's). Tests: `random/tests.rs` (twelve).
- **Compared:** `adv-random` 45 of 52 exact: `tab` to `monsters-random` (44) and `show-hover`, at
  the first build; the popups, `random-maps`, `tab-again` and `tab-hidden` are T5b's. Every other
  recipe of every group as recorded (93 recipes); `drawn.txt` recorded for `adv-random`.
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` passed; `h3-view`'s coverage 100% of
  lines and regions but `book.rs`' known per-crate lines (a difficulty's press over the tab covers
  the press that is no choice); the real-asset `gate` passed; the scoped verify with original
  data passed every step.

## M3 T5b — the random map's tab: the right press, Show Random Maps, Begin (2026-11-19)

- **Staged** from the PC at once: the 64 files and the seven manuals and help files, each checked
  by SHA-256 against the PC's (71 of 71 equal); #1031 (T5a) had merged. The setup's baseline
  stopped at `check.sh`'s coverage by a watcher (fmt, clippy, the doc tests and deny passed; CI's
  green `master` stands in). The sandbox's apt took about 25 minutes (Wine at about 150 KB/s).
- **Kept whole** with the user; **CLT-Q146** answered at the start ("fix if the button sprite is
  actually that large"): `RanNum1` and `RanNum2.def`'s frames decoded, every one an opaque 30 × 32
  button drawn to its last row: (b), decision 63.
- **Read** (design §31): `scenario_list_toggle`'s kind path, `scenario_to_game`'s and
  `scenario_info_draw`'s empty-list tests (before +0x37F), `scenario_select`'s select of none,
  `scenario_begin`'s random map path, `scenario_dialog_click`'s 128 and 335, the right press's
  dispatch (`dialog_proc_default`). CLT-Q111's recording read anew: the record is built again at
  the tab's reopening; the panel draws nothing over the random maps' empty list.
- **Recorded** under Wine, twice each, the same: `adv-random` with Begin after `tab-hidden` (the
  original's generation fails under the harness: "Cannot create Random_Map.H3M in data
  directory.", no `random_maps` folder) and `adv-random-list` (new, 12 shots: the teams' 1 lowest
  rows, a choice over its cap, a disabled count's and a label's popups, the list over a chosen
  random map, the tab again, Show Random Maps, the files' list back). Found: a disabled count shows
  its popup (the right press is the item's own message); the list's showing after a random map
  mixes two maps (**CLT-Q147**, asked and answered (b), decision 64).
- **Built:** `random::HELPED` (the tab's 56 popups, the keys `shell.scenario.help.random-*`,
  Help.txt 197 to 252), `RandomMap::heights`, `SHORT`, `COUNT_HEIGHT`; the screen's `random_list`,
  `toggle_list(random)`, `relist` and `sort_list` by the kind, `give_to_game` nothing over an empty
  list, `select` of none emptying the description, `describe`, `show_with` (the header and the
  flags apart), `blank_panel`, `show_empty` (the client's no description), `random_built` setting
  the description and flags itself, Begin's stub (`Texts::random_stub`, `stubbed`, the key
  `shell.stub.random-map`, `CLT-STUB-12`), the replay stopping under it (`noticing`), the battle
  client's stop line naming it; T5a's test of a screen without maps corrected (the original's
  panel draws nothing there). Tests: `random/tests.rs` (ten new), `replay/tests.rs` (one).
- **Compared:** `adv-random` 52 of 53 drawn, all exact, the replay stopping at `begin` under the
  stub; `adv-random-list` 12 of 12 exact; every other recipe of every group as recorded (94
  recipes); `drawn.txt` recorded for both.
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` passed (after the own pack's key list took
  `shell.stub.random-map`); `h3-view`'s coverage 100% of lines and regions but `book.rs`' known
  per-crate lines (an unreachable branch of `random_built` removed: `RandomMap::build` returns the
  record); the real-asset `gate` passed; the scoped verify with original data passed every step.

## M3 T6 — the game's begin (2026-11-19)

- **Start:** the PC's 64 files and the manuals staged (SHA-256 checked against the PC's), the two
  `random_maps` files too; the setup's baseline stopped at the coverage step (every earlier step
  passed), the capture setup beside it; CI's green `master` (8930a1b). T6 offered cut in two (the
  setup and the stub; the loading bar), kept whole by the user (decision 65).
- **Read** (design §32): `loading_screen_open` and `load_progress_step` whole, the free
  (0x4ED450, play's inline free), the begin's steps (more than 20: the bar full before play), the
  adventure manager's start: the loading screen again and the fade out (1, 4, 1), the map faded in.
- **Recorded:** `adv-begin` and `adv-hotseat-begin` played under Wine: their `load` clips were the
  full bar's screen at shifts 1 and 2 (the same two digests in both), then the map's or the turn
  dialog's fade in. Both recipes gained `clip:bar:90` (the two faded frames) and were recorded
  again twice each, every other shot as kept.
- **Built:** `Scenario::begin` ends the screen over a map passing its checks (Begin, Enter, a row's
  double press), `Scenario::begun` (`Begun`) and `Advanced::begun` (the records as shown or as the
  next showing makes them, `remake` shared with `show`); `h3-battle-client`'s `begin` (`map_path`,
  `read`, `setup`, `validated`, `game`, `Game`, `STEPS`) and the window's begin (`begun_game`: the
  bar stepped as the work goes, the game kept or the refusal shown, the fade on the window's clock,
  its 5 ms wait); `h3_view::shell::play` (`Play`, `LoadingLook`, `STEPS`), `Front::Play`, `STUBS`'
  play entry (the main menu under `shell.stub.play`), `Screen::Play { restart: false }` built,
  `Look::shift`, the layout's `[loading]`, `start::faded` (the start's fade's pixels, shared), the
  replay's load at once and stop under the notice; the keys `shell.stub.play`, `play-refused`
  (`CLT-STUB-13`). Tests: `play/tests.rs` (four), the begun ones (`advanced/tests.rs` two,
  `random/tests.rs` one), `replay/tests.rs` (one, and three changed: a double press, Begin and
  the not-built example now begin), `begin`'s two (the recipes' choices validate; a hero no offer
  has is refused).
- **Compared:** `adv-begin` 2 of 4 drawn, `adv-hotseat-begin` 8 of 11, every one exact, the new
  `bar` clips included (the replay stops at `load`: the adventure screen, E24's); the scenario,
  advanced, menus and multiplayer groups and the start's recipes as recorded; `drawn.txt`
  recorded for both.

## M3 T7 — M3's closure: three fresh reviews, their fixes, every recipe played again, M4 refined (2026-11-19)

On `client/e27-m3-t7`, the user present; `master` at `9deacd0` (#1041; CI green). Staged at once
while the user's computer was online: the 64 files and the four manuals and three help files, each
checked by SHA-256 against the PC's (the PC's tools went away about 25 minutes in). The setup's
baseline stopped by a watcher at coverage (fmt, clippy, the doc tests and deny passed), CI's green
`master` on the same commit standing in. **Kept whole** (decision 66; offered: the closure now and
M4's refinement later, or the reviews and fixes first), sub-agents for the bounded jobs: three
fresh reviewers one after another (one per area, the shots as contact sheets: 181, 143 and 82
shots in 31, 24 and 14 sheets), one fixer in the clone (never in `clients/capture/`, which the
replay read).

- **Played again** (`h3shell.py run`, every recipe twice against `kept/`, one at a time by a
  runner of the sandbox's, `/home/claude/tools/replay-all.sh`: the disk check's ballast sized
  before each recipe, a recipe's frames deleted once it played as kept; the start group first,
  `start-smacker` and `start-smacker-sound` left out as at M2 T8): the 92 others, 89 the same in
  both runs and as kept; three with one run a step off, the same pixels (`adv-hotseat-begin`'s
  load clip ended 10 ms later and its two shots after it with it; `end-conquest`'s score clip one
  frame longer, so the entry over it showed the next frame; `end-v4-lost`'s shot 10 ms late), each
  as kept in both runs when played again alone. Nothing recorded anew.
- **Reviewer 1** (the screen, its list and panel; items 1 to 12): 9 kept, 3 changed (1, 4, 9);
  its findings: a held row's release under a box (A1), the name's 60 bytes (A3), the list's keys
  under a held button (A4), the off-page keys (A5), the double press after a sort (A9), the files
  `h3_map::read` refuses (A2), the held keys' repeats (A6), Page Up's negative index and the fold
  missing from the list (A7, A8), the thumb's drag (A10), two stale notes (A11, A12); four
  oddities (CLT-Q148 to CLT-Q151).
- **Reviewer 2** (the advanced options; items 13 to 19): 5 kept, 2 changed (13, 16); its findings:
  the rows not made again after a sort or a filter that keeps row 0 (B1), Begin by the mouse
  losing the open edit's name (B2), CLT-Q93 (b) never built (B3), `Scenario::records` test-only
  (B4), stale comments (B5), `bonus_choosable`'s dead terms (B6); two oddities (CLT-Q152, CLT-Q153).
- **Reviewer 3** (the random map's tab and the begin; items 20 to 22): 3 changed; its findings: the
  files' list shown again after the tab keeping the random map's records (C1), a random map's
  hero cell None (C2), stale comments (C3), the stub's marker (C4), `map_path`'s unused argument
  (C5), the window's typed `begin` (C6), Enter's paths untested (C7), a computer-only colour made
  human by the adapter (C8); one oddity (CLT-Q154).
- **Read** (design §33.1): the DEF button's own loop drops keys (0x456341 to 0x45641C), so A4 is
  a plain fix; `scenario_select` compares the index alone (0x585574), so B1 is the original's too
  (CLT-Q152).
- **The user's answers** (decisions 67 to 69): the review list accepted with the reviewers'
  wording, Page Up's negative index and the ASCII fold added, A2 and A6 recorded as M4's; every
  fix in T7; CLT-Q148 (b), CLT-Q149 (b), CLT-Q150 (b, after a picture of the rows), CLT-Q151 (b,
  against the recommendation), CLT-Q152 (b), CLT-Q153 (a), CLT-Q154 (a); M4 refined: CLT-Q155 (a),
  a new M5 in play; CLT-Q156 (a), a save the engine's replay extended; M4's table as proposed.
- **The fixes** (the fixer, design §33.2, §33.3): `Scenario::release` lets go of a row or name a
  box opened over; the list's keys dropped while a button is held; `caseless` folds ASCII alone;
  the double press on the map pressed (the client's: selected first, then begun); the advanced
  rows made again when the map given to the game changes (`options_map`, `sync_options`); Begin
  takes the open edit's text; `seats_of` (CLT-Q93 (b)); the random seats' generate flag; the
  begin's guard (`begin::setup`); the typed `begin` refused (`refused_word`); the cuts in the
  original's profile alone (`NAME_BYTES`, `kept_name`, `kept_description`, `sort_by(.., bugs)`);
  the description's scroll kept (`described`); `bring` (CLT-Q149); `row_at` (CLT-Q150); the
  stub's marker, the comments; the tests mostly in `scenario/tests/review.rs`. The fixer's calls:
  a double press selects the pressed map before it begins it (a key between the presses moved the
  selection); the original's CLT-Q93 path leaves a colour no human may play as the map has it
  (*inferred*); CLT-Q152's map is the one the options read (over an empty filter the rows stay).
- **Recorded** (new, `h3shell.py run --only adv-random-options --record`, both runs alike):
  `adv-random-options` (the `advanced` group, 9 shots: the tab, the options over the random map,
  the hero's popup and arrows, a town, the files' list, the options again). Its first `drawn` 6 of
  9 exact: the original's hero arrow on a random map's row steps to Orrin, Castle's first, so the
  empty offer T5a had left *provisional* was wrong (`scenario_hero_lists` 0x583890 over the game
  `random_map_info_build` resets: each faction's first 16 hero types of its classes); built
  (`maps::random_offers`, `Scenario::with_random_offers`, kept by each opening anew), then 9 of 9.
  Its `options-again` shows the original keeping the random map's rows over Arrogance
  (CLT-Q152's oddity recorded, the original's profile as it).
- **M4 refined** (M4 T0): the epic's M4 table (T1 High Scores to T6 its closure), M5 in play; the
  measure of review item 1 (the release shell's start 0.42 to 0.57 s with the 159 maps, 0.17 to
  0.23 s with an empty `Maps`); the adventure lane's inbox (the replay's setup choices for M4 T3;
  CLT-Q153's bonus for E10), the map-client lane's (the dialogs in play now E27 M5).
- **The comparisons:** `drawn` with the fixed viewer, by group (the start group a recipe at a time,
  the frames deleted between): every one of the 95 recipes as recorded, 637 shots drawn, 629
  exact (`scn-sort`'s other 8 the ties' order, decision 12; the options', scores' and end's
  recipes stop where play or M4's screens begin); `adv-random-options`' lines into `drawn.txt`.
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` with the data staged: every gate passed
  (after the fixes, niced beside the captures, and again after `master`'s merge); the coverage of
  `h3-view` as CI runs it (`H3_INSTALL` empty): 100 % of lines and regions on every shell file
  (`book.rs` 138 to 143 per crate only, as noted); `cargo xtask verify --scope client --summary
  --with-original-data` after the merge: no failing step (exit 2); `h3-battle-client gate`: passed.
- **The sandbox:** the VM restarted once (about 16:20, under the replay's `start-bink-sound` and
  the fixer's first debug build), the runner resumed from its summary (a recipe's line written at
  its end) and the fixer from its log; the debug and release builds beside the captures ran as
  `CARGO_BUILD_JOBS=1 nice` (TRAPS). `start-bink` and `start-bink-sound` took 53 and 55 minutes
  (the 3DO logo at 1 ms steps).
- **Change freely** (the agent's): the contact sheets and crop tools, the replay's runner and the
  text tool for loose-whitespace edits (`/home/claude/tools/`, outside the repo).

## M4 T1a — High Scores: both tables, their buttons and keys, the creatures' steps (2026-11-19)

On `client/e27-m4-t1a`, the user present at the start; `master` at `33efd6c` (#1050, #1051
merged; CI's `Clients` and engine runs green). The original data staged at once (64 files, the
four manuals and three help files, checked by SHA-256 against the user's computer), `cp -rn` into
the clone; the setup's baseline stopped by a watcher at coverage (fmt, clippy, the doc tests and
deny passed), CI's green `master` standing in. **Cut in two at the start** (decision 70): T1a the
dialog, T1b Reset's question and the client's scores file.

- **Read** (design §34.1): the creatures' templates (`game_init` fills the game's map's class
  lists from `objects.txt`, 0x505DA0, now `map_templates_load` in `docs/exe/map.toml`), the
  creature's lookup and its unbounded loop (CLT-Q157), the defaults' fields, the draw's order, the
  texts' boxes, a creature item's drawer by its DEF's type (a map object's: the plain drawer's
  encoding 3), the timer's messages, the buttons' arguments.
- **Recorded:** `scores-tabs` played again under Wine (both runs as kept). The viewer's replay found
  the press's stale edges and the hold's rules (§34.2).
- **Built, pure** (`h3-view`): `shell::scores` (`Scores`, `ScoresLook`, `Tables`, `Record`,
  `Pictures`, `Texts`, `atoi`), `Front::Scores`, `Menus::scores`, `Screen::HighScores` built whole
  (the stub's notice gone from `STUBS`), the key table's `Context::HighScores` and `SCORES`
  (`scores-campaign` C, `scores-standard` S, `scores-exit` Enter and Escape), `look`'s High Scores
  (its stale edges in the original's profile), the replay's notice under Reset; the layout's
  `[high_scores]`.
- **Built, the adapters** (`h3-battle-client`): `scores_tables` (`CampHigh.txt`'s defaults, the
  creatures' DEFs from `OBJECTS.TXT`'s last template of class 54), `creature_pictures` (each DEF's
  group 0 count from the batch), the headings' keys `shell.high-scores.*` (GENRLTXT 434 to 437,
  673, 76), the own key `shell.stub.scores-reset` (`shell.stub.high-scores` gone), the window's
  clock stepping the creatures.
- **The comparisons:** `drawn --group scores`: `scores-tabs` 28 of 28 exact; `scores-reset` stops at
  Reset's notice (CLT-STUB-14, T1b); every other group as recorded. The window checked under Xvfb:
  High Scores by the mouse and by H, both tabs by the mouse and by C and S, the creatures stepping,
  Reset's notice and its OK, Escape and Exit back to the main menu.
- **Questions:** CLT-Q157 (a score above the table), asked and answered (a) in the session
  (decision 70). The press's stale edges taken as CLT-Q118's class (review list item 2).
  CLT-STUB-14 commented in `docs/stubs.toml`. **The agent's calls** (*provisional*: M4's review
  list items 1 to 5).

## M4 T1b — High Scores' Reset: its question, the tables reset, the client's scores file (2026-11-19)

On `client/e27-m4-t1b`, the user away after the start; `master` at `b73bdbb` (#1055 merged; CI's
`Clients` green on `b8b9e2a`). The original data staged at once (64 files, the four manuals and
three help files, checked by SHA-256 against the user's computer), `cp -rn` into the clone; the
setup's baseline stopped by a watcher at coverage (fmt, clippy, the doc tests and deny passed),
CI's green `master` standing in. Kept whole (a small task).

- **Read** (design §35.1): `high_scores_proc`'s Reset branch: the question (GENRLTXT 667, style
  2, its own modal loop), OK's reset, `HiScore.dat`'s write and its failure's box, every creature
  item's DEF and frame 0 with the counters kept (CLT-Q158), no redraw; `dialog_def_set_frame`
  (the frame modulo its group's count) and `dialog_def_set_def`.
- **Recorded:** `scores-reset` played once again under Wine (as kept). The viewer's replay against
  its 10 shots found the step the box's closing release runs (§35.2): first 6 of 10 exact (the
  creatures one frame behind from `reset` on), then 10 of 10.
- **Built, pure** (`h3-view`): `shell::scores`: Reset's question (`question`, `Scores::question`),
  Cancel and OK (the defaults kept beside the tables, `set_creatures` with frame 0, the step due
  at the close), `Scores::with_tables`, `keep`, `take_save`; `Tables::read` and `write` (TOML,
  `FILE_VERSION` 1, `quoted`); `Menus::front` keeps the tables High Scores leaves with;
  `Front::question`; the replay's `Step::Button` (`press`, `point`), `Step::UntilButton`,
  `Stop::NoButton`, `button_point` (the probes' 66 × 33 and 66 × 32 from the button's frame, a
  pixel up and left of the button: checked by `ok-hover` and `cancel-hover`); `noticing` gone
  from High Scores.
- **Built, the adapters** (`h3-battle-client`): `--scores <file>` (the window's; else
  `scores.toml` here), `scores_text`, `Drawer::load`'s file (its tables over the defaults, the
  creatures' DEFs of both), the question laid out (`shell.high-scores.reset`, GENRLTXT 667, style
  2), the window's write at the OK (`window::write_whole`, a failure told on standard error),
  `stopped`'s `no-button`; the own key `shell.stub.scores-reset` gone, CLT-STUB-14's comment gone
  from `docs/stubs.toml`.
- **The comparisons:** `drawn --group scores`: `scores-reset` 10 of 10 exact, `scores-tabs` 28 of 28;
  every other group as recorded (`drawn` whole). The window checked under Xvfb: Reset's question,
  Enter and a click on OK, the file written with the defaults; a file edited by hand (a name with
  quotes and Ö, a score of 9000: its creature) read at the next start and reset again; a file of
  version 2 stops the window with its path and reason.
- **Gates:** `h3-view`'s coverage 100% of lines and regions but `book.rs` 138-143 (as before);
  `check.sh --no-coverage` all gates passed; `gate` ok; `drawn` whole (95 recipes, 675 of 1011
  shots drawn, 667 exact) every recipe as recorded but `scores-reset`, then recorded; `master`
  merged (#1056, #1059: no shell path); the scoped verify with the original data no failing step
  after `docs/exe/map.toml` took the four runtime addresses §35.1 cites (`c_open`, `c_write`,
  `c_close`, `string_data_folder`).
- **Questions:** CLT-Q158 (the creatures' frame 0 after Reset, the counters kept), asked, built as
  the original's (recommended (a)). **The agent's calls** (*provisional*: M4's review list items 6
  to 9).


## M4 T2 — the credits: the scroll, the closing text, the ends (2026-11-19)

On `client/e27-m4-t2`, stacked on T1b's #1060 (open, green); the user present at the start, then
away. The original data staged at once (64 files, the four manuals and three help files, checked
by SHA-256 against the user's computer), `cp -rn` into the clone; the setup's baseline stopped by
a watcher at coverage (fmt, clippy, the doc tests and deny passed), CI's green #1060 standing in.
Kept whole (no seam needed).

- **Read** (design §36.1): `credits_screen` again (its three counts, the step's copies, the closing
  text's test in the leaving phase: rows under 435) and `pcx16_copy_rect` whole (its arguments,
  its cuts, its key: the save of the background skips the key's pixels).
- **Recorded:** `credits-scroll` and `credits-end` played once again under Wine (as kept); every
  frame of both compared with a model of the reading (the text's picture drawn by the client's
  text drawer, the copies by their rules): all equal (§36.2: the first step 100 ms after the
  opening, the 12th the first change; the end's step shows the main menu). One pixel of
  `mainmenu.pcx` is the key's colour and shows black from the first step (§36.3).
- **Built, pure** (`h3-view`): `shell::credits` (`Credits`, `CreditsLook`, `Texts`, `laid`),
  `Front::Credits`, `Menus::credits`, `Screen::Credits` built whole (its stub gone from `STUBS`),
  `Context::Credits`, `look`'s credits, `Front::clock` returning a `Did` (the replay's tick ends
  a screen by it); the text driver's lost and won screens named E27 M5's; the layout's
  `[credits]`. `h3-ui` (common, additive): `Draw::Part` and `Draw::Keyed`.
- **Built, the adapters** (`h3-battle-client`): the catalogue's `shell.credits.text` and
  `.closing` (`CREDITS:1`, `CREDITS:2`), `Credits::laid` in `Credits.fnt`, the window's clock
  stepping and ending the credits (a 5 ms wait while they show); the own key
  `shell.stub.credits` gone.
- **The comparisons:** `drawn --group scores`: `credits-scroll` 5 of 5 exact (its scroll's 2 611
  frames), `credits-end` 8 of 8, `scores-tabs` 28 of 28, `scores-reset` 10 of 10; `drawn` whole
  (95 recipes, 688 of 1011 shots drawn, 680 exact) every other recipe as recorded; both credits
  recipes recorded. The window checked under Xvfb: C opens the credits, F4 goes on, the scroll
  to its closing text and the main menu at its end, Space, a left and a right press end it.
- **Gates:** `h3-view`'s and `h3-ui`'s coverage 100% of lines and regions but `book.rs` 138-143
  (CI's first run found a region the local one did not list: the `?` of a stub without its
  notice, its test's screen the credits; the test takes the tutorial now); `check.sh
  --no-coverage` all gates passed; `gate` ok; the scoped verify with the original data no failing
  step; T1b's #1060 merged meanwhile, the branch rebased onto `master`.
- **Questions:** none new. **The agent's calls** (*provisional*: M4's review list items 10 to
  13; the key's pixel taken as a drawing bug, CLT-Q138's class).

## M4 T3a — the adventure replay format v20: the players' choices (2026-11-20)

- **Start:** the PC's 64 files and the manuals staged (SHA-256 checked); the setup's baseline of
  `clients/` stopped at its coverage step (fmt, clippy, the doc tests and deny passed; CI's run on
  `master` green). The adventure lane's inbox still held the format's extension (CLT-Q156 (a),
  2026-11-19): the user had this lane build it `cross-lane` and cut T3 in two (decision 71).
- **Built (`h3-sim`'s `adventure/replay.rs`, the adventure lane's):** `PlayerChoices` (a player's
  colour, human flag, faction's choice, hero's pick) and `PlayerChoices::of` (every player's of a
  setup); `Replay::players`, recorded from the setup by `record_random` and `record_commands`;
  `Replay::setup` (the import at the replay's difficulty with each choice set over the player of
  its colour; a colour no player has, or a colour chosen twice, `Incompatible("players")`);
  `verify` building its game from it; `REPLAY_FORMAT_VERSION` 20.
- **Built (`h3-files`' `adventure/`, the adventure lane's format):** a `[[players]]` table each
  (`colour`, `human`, `faction` an index or `"random"`, `hero` an index; the last two absent
  without one); a file without them reads none (the import's); a faction word other than `random`
  is malformed; the module's docs (v20, the example's tables).
- **The other lanes' lines:** `h3-server`'s `whole.rs` start replay and `measure.rs`' record write
  none (each verifies against its offer's setup, as before), `prefix` keeps its replay's;
  `h3-sim`'s four test literals none, `tests/hiring.rs`' version 20; `h3-cli`'s file test at
  format 20. The adventure lane's HANDOFF versions line (v20; increment 14's next v21).
- **The golden replays:** the 104 recorded again from their own headers and commands (`h3
  adventure run --script`, release; a scratch script outside the repo classifying every changed
  line): 104 version lines and 1 040 lines of `[[players]]` tables, nothing else (no hash moved).
- **Tests:** `h3-sim`'s `a_replay_keeps_the_players_choices_over_the_import` (the town map: red's
  hero picked, blue's faction drawn and its human flag turned; recorded, verified against the
  plain import; without the choices the import's game, a hash mismatch; a stranger colour, a
  colour twice, an unoffered pick refused); `h3-files`'
  `the_players_choices_round_trip_through_the_file` (every kind of choice, a file verified with
  them, a file without them, a bad word).
- **Gates:** `h3-cli`'s golden replays (`adventure_replays`) and adventure tests, `h3-files`,
  `h3-sim`'s adventure tests, `h3-protocol`'s game tests (`game_fold`, `game_session`, …),
  `h3-server`'s `record`, `whole`, `clock` and `measure` tests, clippy of the five crates with
  `-D warnings`, fmt; `cargo check --workspace --all-targets`, `check-lane --cross-lane`, the
  client scope's verify with the original data, `clients/`' check.
- **Questions:** none new. **The agent's calls** (*provisional*: M4's review list items 14 to 16).

## M4 T3b — the save file and its load (2026-11-20)

- **Start:** the PC's 64 files and the manuals staged (SHA-256 checked); the setup's baseline of
  `clients/` stopped at its coverage step (fmt, clippy, the doc tests and deny passed; CI's run on
  `master` green, `f4c21af`). Kept whole (one module and its tests).
- **Built (`h3-battle-client`'s `save`, design §37):** `Save` (the save's name, each colour's
  name, bonus and handicap, the turn's duration, the engine's `Replay`), `Save::of` (a begun
  game's table and its replay), `Save::write` and `Save::read` (the replay's text, then the
  `[save]` table of `VERSION` 1 and its eight `[[save.colours]]`), `read_file` and `write_file`
  (whole or not at all, `window::write_whole`), `map` (how a replay names an installation's map:
  its file in `Maps`), `load` (the header against the rules, the map by its name, hash and import
  version, the import, the may-be-human check, `Replay::setup`, a name only for a human's colour,
  the commands applied through `h3_game::apply` with `Replay::verify`'s checks) into `Loaded` (the
  `begin::Game` and the `GameState`).
- **Elsewhere:** `h3-sim` a dependency of the client crate (a workspace entry in
  `clients/Cargo.toml`, additive; the lockfile's one line); `h3_view::shell::scenario` exports
  `UNLIMITED` (the duration's bound); the crate's docs name `maps`, `begin` and `save`.
- **Tests** (CI runs them: the committed `fixtures/maps/e08-duel-36.h3m` in a test installation):
  `a_save_writes_reads_and_loads_its_game` (a begun game, a human with a name of a quote, a
  backslash and a control character, gold, a mild handicap, the other colour the computer's at
  Hard; the random agent's 60 commands recorded; written, the replay's part the engine's text
  whole, read back equal, with CRLF too, loaded into the same `Game`, its state's hash and day the
  replay's; the file written and read; a missing, an unwritable and a foreign file refused);
  `a_save_s_table_is_read_strictly` (no line, another version, none, a key unknown, a table
  after it, not TOML, a duration past unlimited, a bonus word, a handicap, seven colours, the
  replay's part malformed or with a key of the table's; unlimited read); `a_load_refuses_a_save
  _that_does_not_fit` (other rules, a missing map, a path outside `Maps`, the map's hash and import
  version, a colour twice, a name for the computer's colour, a difficulty the engine refuses, a
  command of another actor, a checkpoint, their count, the final hash and day, the map's file
  changed; a map written for the test whose second colour is the computer's alone, a save making
  it human refused before its commands run).
- **Gates:** clippy of the workspace with `-D warnings`, `RUST_TEST_THREADS=1 clients/scripts/check.sh
  --no-coverage`, the client scope's verify with the original data.
- **Questions:** none new. **The agent's calls** (*provisional*: M4's review list items 17 to 20).

## M4 T4a — Load Game single: read and recorded again (2026-11-20)

- **Start:** the PC's 64 files and the manuals staged (SHA-256 checked); the setup's baseline of
  `clients/` stopped at its coverage step (fmt, clippy, the doc tests, deny passed). `master`'s
  Clients job red since #1070 (T3b): `save::tests::a_save_s_table_is_read_strictly` replaced
  `format = 20`, which the adventure lane's #1069 (replay format v21, merged while #1070 was
  open) left unmatched; fixed in the test (the replay's own number, the edit asserted) and sent
  ahead as #1073 (its commit also on this branch). T4 cut in two at its start (decision 72).
- **Read** (design §38.1): `scenario_info_draw`'s date (month/day/year - hour:minute of the local
  time, by the zone's present offset), the load and save modes' name (0x583F20,
  `scenario_saved_name`), `saved_game_delete`'s end (the sort in the last sort's direction, the
  whole redraw with none left); a held key's repeats from `input_key_message`.
- **The harness** (`h3shell.py`, design §38.2): `makes` and `made_games` (the original's saves
  of shipped maps made by maker recipes, made again when a maker's recipe changes; a save's bytes
  differ run to run by three heap pointers after its file's name, so none is kept), `tz` (Wine's
  local time follows `TZ`; UTC by default), `games-time:<s>:<file>`, `key-hold` (the display's
  auto-repeat on for its real-time hold; off at each run's start: a second `xdotool keydown` of a
  held key gives no X event), `drawn` gives the viewer the recipe's zone; `h3-view`'s replay stops
  at `key-hold` as the harness's own; two tests (`test_h3shell`: 21).
- **Recipes** (`shell/scenario.toml`): three makers (`Week_one.GM1` Middletown at Hard,
  `small.GM1` Arrogance at Easy, `AUTOSAVE.GM1` Dawn of War at Expert on its second day: End Turn
  with Autosave on, none written on the first day); `scn-load` on them (Asia/Kolkata, each file's
  own date with a day above 12, three sizes and formats, a held key short and long, both sorts
  flipped, the popups, Delete both ways, the load); `scn-load-last` (Delete of the last save, the
  empty list, the notice on reopening). Both recorded twice, the same (25 and 9 shots);
  `scn-load-none` as kept. A name with a space broke the kept lines (`Week one.GM1`): the made
  saves' names have none (a test).
- **The zone's pin** changed `scn-save` (9 shots) and `adv-load` (8), each showing a save's date:
  replayed once under Europe/Berlin (this session's `TZ`) both were as kept, so the earlier
  sessions' zone was the only difference; recorded again under UTC.
- **Found:** the date's order and local conversion; the autosave named `AUTOSAVE` on the panel;
  a single load shows no panel button and no flags; Load's popup is Begin's; a disabled
  difficulty's popup shows; after Delete the version sort keeps the last sort's direction; after a
  sort the difficulty buttons and the rating are stale too (CLT-Q138's class, review item 22).
- **Gates:** `test_h3shell`; `h3shell.py drawn --group scenario` and the load recipes as recorded
  (the load's stop at `games-time` until T4b); `cargo xtask check-exe-map`; the client scope's
  verify with the original data.
- **Questions:** none new. **The agent's calls** (*provisional*: M4's review list items 21 to 23).

## M4 T4b1 — Load Game single's screen and the client's saves listed (2026-11-20)

- **Start:** the PC's 63 files of `original-data/` (its `install/MP3` holds 39 non-campaign
  tracks, not the HANDOFF's 40) and the manuals staged, SHA-256 checked against the PC's; the setup's
  baseline stopped at coverage (fmt, clippy, the doc tests, deny passed); `master`'s Clients job
  green. T4b cut at Delete at its start (decision 73). The original's `scn-load` played once
  under Wine (the makers first): as kept, its frames for the comparisons.
- **Built** (design §39): `h3_view::shell::scenario`'s load mode (`Scenario::loading`,
  `is_load`, `set_entries`, `set_time`; `load`'s `Saved`, `DATE`, `local`, `is_autosave`,
  `sorts_first`; `Entry::saved`; `Texts`' `load_title`, `autosave`, `date`, `load_stub`;
  `KEPT_SAVE`, `ALLIES_LABEL`), the stale buttons and rating of the partial redraw, a right
  press without a popup redrawing nothing (read: §39.3), a hidden button taking no key;
  `Menus::load` and its front (a single load `Built::Whole`, `Screen::task` of the other loads);
  `keys::Command::Delete` (`scenario-delete`); the replay's `Step::GamesTime` and
  `Input::KeyHold` (`held_presses`); `h3_ui::text::message`'s `%02d`; `h3_sdl::local_offset`;
  the battle client's `saves` (`entries`, `entry`, `listed`, `Broken`, `made`, `h3-view save`)
  and the shell's `--games`, the load's texts, the folder read at each opening, the window's
  repeats on the scenario screen; the catalogue's `shell.scenario.load-title`, `autosave`,
  `date`, `broken-name`, `broken` and `shell.stub.load` (en.json); the layout's `load_begin` and
  the date's item 1015; `h3shell.py`'s `client_save` (`drawn --games`) and the makers' `viewer`
  tables; CLT-STUB-15 (commented in `docs/stubs.toml`).
- **Compared:** `scn-load` 19 of 25 exact at the first build (all but Delete's four shots, the
  load's clip and the map); `scn-load-last` 1 of 9, `scn-load-none` 0 of 5 (T4b2's); the
  `scenario`, `advanced`, `menus`, `multiplayer`, `end`, `options` and `scores` groups as
  recorded (the right press's change moved no recording). `drawn --record` for the three.
- **Gates:** `check.sh --no-coverage`, the coverage of `h3-view` and `h3-ui`, the real-asset gate
  (the date's key read with `%02d`), `test_h3shell`, the client scope's verify with the original
  data.
- **Questions:** none new. **The agent's calls** (*provisional*: M4's review list items 24 to 30).

## M4 T4b2 — Delete, the notice and Load's end (2026-11-20)

- **Start:** the PC's 63 files of `original-data/` (and `Lose Campain.mp3`), the manuals and the
  help files staged, SHA-256 checked against the PC's; the setup's baseline stopped at coverage
  (fmt, clippy, the doc tests, deny passed); `master`'s CI green (#1082). Kept whole at its start
  (decision 74). The original's `scn-load`, `scn-load-last` and `scn-load-none` played twice
  under Wine (the makers first): as kept.
- **Read** (design §40.1): Delete's end (`saved_game_delete`: the unchecked `DeleteFileA`, the
  sort's arguments), the select of none (Begin disabled over an empty full list), the opening
  with no saves (`scenario_buttons_show`: Load disabled before the notice).
- **Built** (design §40.2): `scenario`'s `load` (`Asking`, `FILE`, `Asked`; `ask_delete`,
  `closed`, `delete`, `no_saves`, `load`, `take_deleted`, `loaded`), `Texts`' `delete` and
  `no_saves` (`load_stub` gone), `Scenario::question` and `Front::question`'s scenario screen, a
  disabled button taking no hotkey, `keep`'s saves; `Play::notice` (was `refused`); the battle
  client's `saves::delete`, the shell's Delete and Load (`loaded_game`, `PlayNotices`), the
  catalogue's `shell.scenario.delete`, `no-saves`, `shell.stub.loaded`, `load-refused`
  (`shell.stub.load` gone); `scn-load-last`'s `backgrounds`; CLT-STUB-15 lifted.
- **Compared:** at the first build `scn-load` 23 of 25 exact, `scn-load-last` 7 of 9 and
  `scn-load-none` 3 of 5 (Load enabled under the notice: the original's is disabled at the
  opening; the second opening's background); then 23, 9 and 5 exact. The other groups as
  recorded. `drawn --record` for the three.
- **Gates:** `check.sh --no-coverage`, the coverage of `h3-view`, the real-asset gate, the client
  scope's verify with the original data.
- **Questions:** CLT-Q159 (Delete's failure unchecked). **The agent's calls** (*provisional*: M4's
  review list items 31 to 34).

## M4 T5a — Load Game hot seat: read and recorded (2026-11-21)

- **Start:** the PC's 64 files of `original-data/` (the 40 non-campaign tracks), the manuals and
  the help files staged, SHA-256 checked against the PC's (one hash of each side's sorted list);
  the setup's baseline stopped at coverage (fmt, clippy, the doc tests, deny passed); T4b2's
  #1085 merged. T5 cut in two at its start (decision 75).
- **Read** (design §41.1): `scenario_slots_load`'s hot seat (one slot per name),
  `scenario_players_init`'s two passes of a hot-seat load (the save's humans to the names in
  colour order, a name left over to the next colour a human may play, a saved human past the
  names without a record), `scenario_load_begin` (read but its network paths: the begin after the
  game's load sets the human flags from the records), the save's `.GM<n>` (from play the humans
  still playing, the autosave's `begin_humans` 0x699274), the list's filter over saves, the
  advanced options in a load (the duration's bar not enabled, the handicap disabled),
  `random_map_toggle` in a load. The map: `begin_humans`, `game_load` 0x4BF330 new;
  `scenario_slots_load`, `scenario_players_init`, `scenario_load_begin` extended.
- **Recipes** (`shell/advanced.toml`): two hot-seat makers, every colour human with its town,
  hero and bonus chosen by the arrows and 20 minutes (`adv-load-make-two` `Pair.GM2`, A Warm and
  Familiar Place at Impossible; `adv-load-make-four` `Four.GM4`, Arrogance at Easy); the map's
  message hides the adventure probes (A Warm and Familiar Place), so the makers wait for its OK
  (`until-button:ok`) before `until:adventure`. `adv-load` recorded again over them (the user's
  random-map saves gone from it; 19 shots); `adv-load-more` new (T4a's `Week_one.GM1` under two
  names, the rows' drawn cells masked; 2 shots). Both twice the same. A first take pressed y 210
  for a third row: past the list (rows at y 135 + 25 *k*), and the single save first in the list
  gave its random draws to every shot: hence the two recipes.
- **Found:** the hot-seat load's screen has the panel's buttons and the flags (the single's has
  none); the rows are the save's with no arrows, the saved humans past the names "Computer" (kind
  Human or CPU), a name left over on a computer's colour; the arrows', the duration's and Random
  Map's presses (and its key R) change nothing; the handicap's right press shows nothing; a flag's
  press moves a name among the colours (here both the save's humans); the list's toggle as a new
  game's.
- **Gates:** `test_h3shell`; `h3shell.py drawn --group advanced` (the hot seat's load not built:
  `adv-load` and `adv-load-more` stop before their first shot, as recorded); `cargo xtask
  check-exe-map`; the client scope's verify with the original data.
- **Questions:** CLT-Q160 (the names, not the save's humans, decide who is human after a
  hot-seat load), CLT-Q161 (Random Map shown in a hot-seat load, doing nothing). **The agent's
  calls** (*provisional*: M4's review list items 35, 36).

## M4 T5b1 — Load Game hot seat's screen (2026-11-21)

- **Start:** the PC's 64 files of `original-data/` (the 40 non-campaign tracks), the manuals and
  the help files staged; the PC's shell did not start, so the 71 sizes were checked against its
  listing and the four LODs and both executables against `installation.md`'s SHA-256. The setup's
  baseline stopped at coverage (fmt, clippy, the doc tests, deny passed); T5a's #1089 merged,
  `master`'s CI green. T5b cut in two at its start, CLT-Q160 (a), CLT-Q161 (b) (decision 76).
  The original's `adv-load` and `adv-load-more` played once under Wine (the makers first): as
  kept.
- **Read** (design §42.1): a load's duration bar dimmed (`scrollbar_enable` skipped, the redraw's
  `dialog_item_darken` over a shown and disabled item); a load's handicap not enabled (drawn up).
  The map: `scrollbar_enable`, `scrollbar_keys_on`, `scrollbar_keys_off`, `dialog_item_darken`
  new; `dialog_item_message` extended.
- **Built** (design §42.2): `scenario`'s hot seat's load (`set_load`'s hot seat, `Texts::list_saved`,
  the flags' local colour from the save, Random Map nothing in a load, `seated`), `advanced`'s load
  (`Map::saved`, `set_load`, `remake` and `seating` from the save, no arrows, the handicap and the
  bar taking no press, the bar's `Draw::Darken`), `Saved` grown (humans, records, duration),
  `Menus::front` and `Screen::built` for Load Game's Multiplayer (its stub gone from `STUBS`);
  the battle client's `saves::saved`, `made_with`, `Player`, `Seated`, `h3-view save --player
  --duration`, the window's relisting and `seated` at Load; the catalogue's
  `shell.scenario.list-saved`; `h3shell.py`'s `client_save` with the `viewer` players, the two
  hot-seat makers' `viewer` tables.
- **Compared:** at the first build `mp-load` 6 of 6 exact, `adv-load` 5 of 19 (the options: the
  handicap drawn disabled, the bar not dimmed), `adv-load-more` 1 of 2; then `adv-load` 14 of 19
  (the flags' two and the three after them: T5b2), `adv-load-more` 2 of 2. The other groups as
  recorded. `drawn --record` for the three.
- **Gates:** `check.sh --no-coverage`, the coverage of `h3-view` and `h3-ui`, the real-asset gate,
  the client scope's verify with the original data; `cargo xtask check-exe-map`.
- **The agent's calls** (*provisional*: M4's review list items 37 to 40).

## M4 T5b2 — Load Game hot seat's flags (2026-11-21)

- **Start:** the PC's 64 files of `original-data/`, the manuals and the help files staged; the
  PC's shell did not start ("Workspace unavailable"), so the 71 sizes were checked against its
  listing and the four LODs and both executables against `installation.md`'s SHA-256. The setup's
  baseline stopped at coverage (fmt, clippy, the doc tests, deny passed); T5b1's #1092 merged,
  `master`'s Clients run green. Kept whole (small; no seam offered).
- **Read** (design §43.1): Random Map's case 130 draws every item and redraws after its toggle,
  in a load too; a moved record's choices inferred from the shots.
- **Built** (design §43.2): `Advanced::flag_click` in a load (the saved record taken by every
  moved record, `take_saved`; the client's profile's press only on a saved human's colour),
  `Scenario::toggle_random`'s whole redraw in a load. Two tests in `hot_seat_load.rs`.
- **Compared:** at the first build `adv-load` 16 of 19 (random, random-key, random-popup: the
  stale strip kept); then 19 of 19. The other groups as recorded. `drawn --record` for
  `advanced`.
- **Gates:** `check.sh --no-coverage`, the coverage of `h3-view` and `h3-ui`, the real-asset gate,
  the client scope's verify with the original data.
- **The agent's calls** (*provisional*: M4's review list items 41 and 42).
- **The user** (at the end): T6 cut in two, T6a in the next session (decision 77).

## M4 T6 — M4's closure: three fresh reviews, their fixes, every recipe played again (2026-11-21)

On `client/e27-m4-t6`, the user present at the start and at T6a's end; `master` at `0e6a840`
(#1094; its Clients run green). **T6 in one session** (the user; decision 78), sub-agents for the
bounded jobs: three fresh reviewers one after another, one fixer in the clone (never in
`clients/capture/`, which the replay read).

- **Start:** the PC's 64 files of `original-data/`, the manuals and the help files staged at once;
  the PC's shell did not start ("Workspace unavailable"), so the 71 sizes were checked against its
  listing and the four LODs and both executables against `installation.md`'s SHA-256 (the PC's
  tools went away about 25 minutes in). The setup's baseline stopped by a watcher at coverage
  (fmt, clippy, the doc tests, deny passed).
- **The reviews** (the viewer's frames of M4's recipes as contact sheets, six a sheet at half
  scale, each exact against the kept digests: 67, 37 and 27 shots in 12, 7 and 5 sheets;
  `/home/claude/tools/sheets.py`): reviewer 1 (High Scores, Credits; items 1 to 13) 11 kept, 2
  changed (7, 10), findings A1 to A7, two oddities; reviewer 2 (the save file, the single load;
  items 14 to 34) 18 kept, 3 changed (18, 19, 20), findings B1 to B11 (B1 a bug: Delete's version
  sort leaving the old key current), five oddities; reviewer 3 (the hot-seat load; items 35 to
  42) 6 kept, 2 changed (38, 41), findings C1 to C10 (C1 a bug: a flag's press past the last
  name gave a saved human's colour to the computer), four oddities.
- **The user's answers** (decision 78): the review list accepted with the changes, every finding
  fixed or handed on; CLT-Q162 to CLT-Q172 as recommended; CLT-Q173 refused for now, the saves to
  be reworked later to be independent of the engine's version.
- **The fixes** (the fixer; design §44): 24 items, each with its test; the reading of Delete over
  the advanced options (§44.1: the original allows it). The fixer's calls (*provisional*): the
  scores error box names the written path; the selection after Delete the sort's first row; the
  options hidden (not rebuilt) after a Delete over them; the first hero the setup's hero choice
  (TWN-SET-008, else TWN-SET-009); the current player of a single load the first acting player.
- **Handed on:** the adventure lane's inbox (a `Replay` function returning the state; the
  players' error wording; two "format v4" comments; the engine step that changes a loaded game's
  humans), the map-client lane's (the load's hand-over for E24 M5).
- **The sandbox:** the VM restarted once (about 13:03, under the replay's `start-bink-sound`); the
  runner resumed from its summary, the fixer (outside the VM) carried on; the three start-sound
  recipes moved to the replay's end so the fixer's builds could run beside the rest.
- **Played again** (`h3shell.py run`, every recipe twice against `kept/`, one at a time by a
  runner, `/home/claude/tools/replay-all.sh`: the disk check's ballast sized before each recipe to
  1.5 GiB modulo 4 GiB, a recipe's frames deleted once it played as kept; `start-smacker` and
  `start-smacker-sound` left out as at M2 T8 and M3 T7; the three start-sound recipes last, with
  nothing else running): 95 recipes, 1 032 shots and clips, 92 the same in both runs and as kept;
  three with their first run a step off, the same pixels, the second as kept (`adv-hotseat-begin`'s
  load clip 10 ms longer and its two shots after it; `adv-begin`'s load clip; `end-conquest`'s
  score clip a frame shorter and the shots over it), each as kept in both runs played again alone
  (`adv-begin` at once, the other two at the third play: a first run after a while away from a
  map's load read its files cold). Nothing recorded anew. `start-bink-sound` 51 minutes.
- **The comparisons:** `drawn` with the fixed viewer, by group (the start group a recipe at a
  time, the frames deleted between): every recipe as recorded, 748 of 1 039 shots drawn, 740 exact
  (`scn-sort`'s 8 the ties, decision 12; the options', end's and the loads' play shots M5's).
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` with the data staged (niced beside the
  replay): every gate passed; the coverage of `h3-view` and `h3-ui` as CI runs it (`H3_INSTALL`
  empty, no capture running): 100 % of lines and regions on every shell file (`book.rs` 138 to
  143 only, as noted); `h3-view gate`: passed; `cargo xtask verify --scope client --summary
  --with-original-data`: no failing step (exit 2).
- **Change freely** (the agent's): the contact sheets' tool, the replay's runner, its pause and
  finish scripts (`/home/claude/tools/`, outside the repo).
- **After merging `master`** (#1097's map import v28 and game state hash v38, #1100, #1101):
  `check.sh --no-coverage`, `drawn` of the scenario, advanced, multiplayer, menus and scores
  groups (as recorded), the gate and the client scope's verify with the original data passed
  again.

## Before M5: the shell's own crate, `h3-client` (2026-12-01)

- **The task:** the first half of E24 M5 T2b's ask of this lane (the queue's inbox of 2026-11-25,
  archived verbatim in `QUEUE-ARCHIVE.md`: the shell out of `h3-battle-client` into a crate of its
  own on top, calling play), cut by the user in two at the session's start: the crate now, Begin
  calling play next (the queue's task "Begin calls play"). The crate's and the program's name
  `h3-client` the user's (the agent's recommendation was `h3-shell`); *provisional*.
- **Built:** `clients/crates/h3-client`, a library and `src/main.rs`, its binary `h3-client` the
  player's program. `shell`, `begin`, `save`, `saves` and their tests moved as they were (git
  renames), their `crate::` paths into the battle client's modules now `h3_battle_client::`
  (`maps`, `window`, `videos`, `text`, `log`, `lods`, `audio`, `assets`). `maps` stays in the
  battle client: the map client's play reads `maps::rules`. Made public for the shell:
  `maps::MAPS`, `window::load_keys`, `window::write_whole`, `audio::clips`, `audio::mp3`.
  `h3-view`'s `shell` and `save` commands are `h3-client`'s, their usage text as it was; what
  they print says `h3-client shell`/`h3-client save` (the window's title too); a save's header
  comment and the scores file's are kept as they were (a file's bytes do not change with a
  crate's name). `h3-battle-client` no longer depends on `h3-sim`. The workspace's members, the
  coverage gate's exclusions (`check.sh`: the new adapter crate left out as the battle client
  is), `h3shell.py` (`H3CLIENT`, the release `h3-client`), the runbook's two lines, the README's
  crates table and the shell's command, `TRAPS.md`'s two lines, `CLT-STUB-13`'s note.
- **The inbox's small fix** (the map-client lane, 2026-11-23): the combat options dialog's press
  sample, `[options] sound = "button.wav"` in `layouts/battle.toml`, was looked up as
  `BUTTON.WAV` while the archives name it `BUTTON`, so its buttons pressed silently (hosted and in
  `h3-view window`); now `audio::stem` (upper-cased, `.wav` left out, as the map client's
  `sounds::stem`); the test `the_button_sample_is_looked_up_by_the_archives_name`.
- **Gates:** clippy over the workspace's every target clean; the tests of `h3-client`,
  `h3-battle-client` and `h3-view` with the data staged (`RUST_TEST_THREADS=1`): all pass
  (`h3-client` 22, the battle client 195); `drawn` with the release `h3-client` by group (the
  start's a recipe at a time): every recipe as recorded, 748 of 1 039 shots drawn, 740 exact, as
  at M4 T6 (`scn-sort`'s 8 the ties; the options', end's and the loads' play shots M5's); the
  real-asset gate passed; `cargo xtask verify --scope client --summary --with-original-data`: no
  failing step (exit 2); `check.sh` as CI runs it (`H3_INSTALL` empty): every gate passed, the
  coverage 100 % of lines and regions.
- **The sandbox:** `sandbox-setup.sh` copied the engine's staged files only (the two bitmap LODs,
  the text tables): the battle client's staged-data tests failed on a missing `H3sprite.lod` until
  the staged `original-data/.` was copied in with `cp -rn`, as the lane HANDOFF's staging line
  says.

## Before M5: Begin calls play (2026-12-01)

- **The task:** the second half of E24 M5 T2b's ask (the queue's task, archived verbatim in
  `QUEUE-ARCHIVE.md` with the four inbox entries it acted on: the map-client lane's of 2026-12-01
  (T7a), 2026-11-28 (T5), 2026-11-25 (T3a) and 2026-11-24 (T0)). One session; the PC staged the
  64 files (sums checked) and went offline after.
- **Built:** `h3-client` depends on `h3-map-client`. `begin::Game::for_play(install, seed)` makes
  play's `Game` (the installation's `Maps/<file>`, the validated setup, the names by colour, the
  duration: `CLT-STUB-11` lifted; the bonuses and handicaps stay the shell's, E10's). The window
  (`shell::in_window`): at the loading screen's black (`Play::noticing`) a begun game is handed to
  `h3_map_client::play::play` (`hosted`: the shell's rules, `Folders::new(install)` with the
  shell's `--keys` and drawing, a seed from `getrandom::u64`, else the window's clock; the window
  and the `HostSound` lent) before the notice is drawn; play's `End` becomes the shell's ending
  (`play_ended`: `MainMenu` the main menu, `Load` Load Game's menu, `Restart` play again, `Quit`
  the end, through `Shell::end` as the loop's top takes play's requests); an `Err` the notice
  `shell.stub.play-refused` (the error on standard error). After play the cursor is set again
  (`cursor_stale`; the key repeats and text input at the loop's top as before), the screen drawn
  whole. A restart (`Screen::Play { restart: true }`, which opens no front) plays the kept game
  again at once with a new seed (*provisional*: its loading screen, §4.6, and CLT-Q97's Random
  towns fixed as drawn wait for M5: play hands back no drawn factions; the epic's M5 section).
  The load keeps its notice (`CLT-STUB-13`, narrowed to Load: `docs/stubs.toml`, the markers and
  docs in `h3-view`'s `play.rs`, `menu.rs`, `scenario.rs`, `advanced.rs` and `keys.toml`'s comment).
  The replay and the words stop at play as before (no capture of play's screens).
- **Tests:** `a_begun_game_is_handed_to_play_whole` (a committed map, no data) and the staged
  recipe test's `for_play` check (`begin`); `play_s_ends_are_the_shell_s` (`shell`). `h3-client`'s
  tests 24 (22 before).
- **By hand under Xvfb** (the acceptance): the release `h3-client shell --window --no-intro
  --scale 1` (`SDL_RENDER_DRIVER=software`, `SDL_AUDIODRIVER=dummy`) driven by `xdotool` at
  `adv-begin`'s points (New Game 643,70; Single 649,65; Begin 497,555): Arrogance begun (4
  players), played (play's report: the adventure map of colour 0's view, 140 frames in 25 s, the
  music Dirt decoded), Escape held 0.3 s back to the main menu, the words' `quit` the end (exit
  0); shots of each stage looked at.
- **Gates:** `check.sh --no-coverage` with the data staged: every gate passed (the shell's crate
  is left out of the coverage gate; `h3-view`'s changes are its docs only); `drawn` with the
  release `h3-client` by group (the start's a recipe at a time): every recipe as recorded, 748 of
  1 039 shots drawn, 740 exact, as before (the replay stops at play); `cargo xtask verify --scope
  client --summary --with-original-data`: no failing step (exit 2).

## M5 T0 — M5 refined with the user (2026-12-01)

- **The task:** the lane HANDOFF's next step once the shell hosts play (#1298 merged 2026-12-01):
  M5's refinement. One session, docs only; the PC staged the 64 files first (sums checked against
  the PC's `sha256sum`) for the next task.
- **Read for it:** the epic's M5 prerequisites (below, verbatim), design §4 and §5, the recipe
  groups `options` (7), `end` (30) and `scenario`'s `scn-save`, `scn-save-none`; play's API
  (`h3_map_client::play`: `Game`, `Folders`, `End` with `MainMenu`, `Load`, `Restart`, `Quit`; the
  System Options button `unbuilt` in play's timeline, `panels::id` 10); E24 M5's state (T7b done,
  T8 next); E10 (increment 1's end on the wire since T4, protocol v92; increment 2, the special
  conditions and the score, and increment 3 not started); the adventure lane's inbox (the step
  that changes a loaded game's humans, asked 2026-11-21, not built).
- **Asked and answered** (each as recommended): CLT-Q174 (a) play hosts the shell's dialogs
  through a trait in its API, `cross-lane` in `h3-map-client` (decision 79); CLT-Q175 (a) the
  boxes in play the map client's, the screens after play the shell's (decision 80); CLT-Q176 (a)
  the end screens built now, the score a `CLT-STUB` until E10 increment 2 (decision 81); CLT-Q177
  (a) a loaded game played in M5 with its humans as saved (decision 82). Then the task list in the
  order proposed, T1's cut (API first, the replay into play second, or whole) left to T1's start
  (decision 83).
- **Written:** the epic's M5 section (scope, what it rests on, what is not built here, the
  restart's open points, the recipes, T0 to T7); decisions 9 to 78 moved verbatim to
  `E27-archive.md` (the epic was 51 KB against its 35 KB aim; a pointer names those M5 builds
  on); the queue's tasks T1 to T7; the map-client lane's inbox (the API change it will review, the
  boxes at a scenario's end and the settings' effects in play theirs); the HANDOFF.
- **The prerequisites as M4 T6 recorded them** (moved verbatim from the epic, with its heading):

### M5 — in play (not refined: its prerequisites, recorded at M4 T6)

Decision 69: the system menu in play and Options (one dialog, decision 44), Save from play,
Restart, the end of a scenario's screens; refined with the user once the shell hosts play. Its
prerequisites:

- **E24 M5** (the map-client lane): the shell hosts play, taking the game from Begin (**done**
  2026-12-01, below) and from Load (`save::Loaded` with `save::Humans`: the hot seat's names by
  colour, CLT-Q160 (a); a single load's current player alone, CLT-Q170 (a); `CLT-STUB-13`: play's
  entry for a loaded game); the map-client lane's inbox (2026-11-21).
- **The engine** (the adventure lane's inbox, 2026-11-21): a step that changes a loaded game's
  human flags (the two answers above); a `Replay` function returning the state for the load
  (review item 19); E10 for victory and defeat (the end screens), the starting bonus and the
  handicap; E13 for the computers' turns behind the end screens' recipes.
- **The shell's own crate** (E24 M5 T2b's ask; cut by the user in two on 2026-12-01): the crate
  `h3-client` on top of the battle client, its binary the player's program, **done** 2026-12-01
  (`E27-log.md`, "Before M5: the shell's own crate"); Begin calling the map client's play
  **done** 2026-12-01 (`CLT-STUB-11` lifted, `CLT-STUB-13` narrowed to Load; `E27-log.md`,
  "Before M5: Begin calls play"). **The shell hosts play: M5 can be refined with the user.**
- **For M5's Restart** (found at "Begin calls play"): play's `End::Restart` begins the kept game
  again with a new seed, at once (*provisional*): the restart's loading screen (§4.6) and CLT-Q97's
  Random towns fixed as the engine drew them both wait for M5 (play hands back no drawn factions
  yet: play's `End::Restart` would carry them, or the setup with them fixed).
- **What M5 builds on:** the recorded groups `options` (7 recipes), `end` (30) and `scn-save`,
  `scn-save-none` (CLT-Q155's 37 recipes, every one through the adventure screen); the save
  file (T3b, its table v2 since T6) written by Save from play, its name `.GM<n>` counting the
  humans at the begin (CLT-Q169 (b)); High Scores' entry after a won scenario (Reset's newest
  rows since T6, CLT-Q162 (b)); the saves to be reworked to be independent of the engine's
  version later (CLT-Q173), not M5's unless the user says so.

## M5 T1a — play's data hooks (2026-12-01)

- **The task:** M5 T1, cut at its start (decision 83) by the user in three (decision 84): T1a play's
  data hooks (this entry), T1b the hosted dialogs' trait, T1c the replay into play. `cross-lane`
  in `h3-map-client` (decisions 79, 82: the user's consent). The PC's 64 files staged first (sums
  checked against the PC's `sha256sum`).
- **Asked and answered:** CLT-Q178 (a), the restart keeps the drawn starting hero too (design §4.6:
  the original copies each colour's faction and first hero back), decision 85.
- **Built** (`h3_map_client::play`, `hot_seat`):
  - `End` is no longer `Copy`: `End::Over(GameResult)` (the game over, its result as every seat's
    view was told it: `HotSeat::result`; play's loop ends with it where no human's turn runs,
    `without_turn`, else the main menu as before), `End::Restart(Box<GameSetup>)` (the restart's
    setup; nothing produces it before T3's dialog). `GameResult` and `EndReason` re-exported.
  - `DrawnStart` and `drawn(setup, state)` (each player's faction and first hero as the game drew
    them: E27 M4 T6's `save::drawn` moved here, the save's table now made from it),
    `restarted(setup, drawn, rules)` (each player's Random choice fixed to its drawn faction, then
    its pick to its drawn hero where the engine's offer holds it and no earlier player picked it;
    the map's own Random towns stay Random), `HotSeat::drawn`, `HotSeat::restarted`.
  - `Game::played` (the commands played already, each with its actor): `HotSeat::start` restores a
    loaded game by `GameSession::restore` over `GameEntry::Command`s (the host keeps no
    checkpoints, so the re-run's entries are the commands alone), every seat told the restored
    game afresh, its record beginning at the load; a rejected command is the start's error.
  - The shell (`h3-client`): `Loaded` keeps the save's seed and commands, `Loaded::for_play` (play's
    game of a loaded one; Load Game plays it at T5); the restart takes play's setup into the kept
    game; `End::Over` the main menu until T6; `begin::Game::for_play` gives no commands.
- **Agent decisions** (*provisional*): the names (`Over`, `DrawnStart`, `played`, `restarted`); a
  timed game's turn starts its whole time again at a load (the journal's elapsed time is not in a
  save); a drawn hero outside the restarted player's offer left to the draw; `h3-content` added
  to `h3-map-client`'s dependencies (the ids).
- **Tests:** `hot_seat`'s duel ends with its result (`Over`, the winner's team, every view's), a
  loaded game restored from its commands and played on (the same state, turn and names; each
  record from the load; the whole game's replay after), a rejected command refused; `play`'s
  restart over `fixtures/maps/e09-towns-36.h3m` (Blue made Random between Stronghold and Fortress,
  Red's random hero: both fixed, nothing else moved, a game from it with other seeds drawing them
  so while the first setup's draws move; the offer's and the earlier pick's refusals); the shell's
  `play_s_ends_are_the_shell_s` with `Over` and `Restart(setup)`; `save`'s loaded game restored by
  play's host to the load's state. `check.sh --no-coverage` (the two crates are outside the
  coverage gate).
- **The inbox:** E10 T4's and T6a's end facts placed (T1a's `End::Over` carries the result; the
  screens after play read it at T6; the boxes and the hand-over's chat line in play the map
  client's, decision 80): both moved to `QUEUE-ARCHIVE.md`. The map-client lane's T6c and T6d notes
  stay for T1c. The map-client lane's inbox told of the API change.
- **Next:** T1b, the hosted dialogs' trait.

## M5 T1b — the hosted dialogs' trait (2026-12-02)

- **The task:** M5 T1's second part (decision 84). The PC's 64 files staged first (sums checked
  against the PC's `sha256sum`) before it went offline. Asked at its start (decision 86): the
  System Options button's hook in the map-client lane's `h3-map-view` too (`cross-lane`, the
  user's consent), T1b whole in one pull request.
- **Built in `h3-map-view`** (`cross-lane`): `panels::id::SYSTEM` (10); `Hosted::dialogs` (the host
  takes the system options) and `Hosted::closed` (the closes by the millisecond asked: none asked
  again); the timeline's command 10 (`Loop::system_options`): in play with `dialogs` the dialog
  asked (`Loop::dialog_asked`, the first ask kept until the close), else unbuilt as before;
  `Loop::close_dialog`, `Replay::dialog_asked`, `Replay::close_dialog` (every kept loop told, no
  run again: nothing on the map changes).
- **Built in `h3-map-client`** (`cross-lane`): the module `dialogs`, its types re-exported by
  `play`: `Dialogs` (the host's: `settings`, `system_options(colour, now)`, `save(game, colour,
  now)`), `Dialog` (`input`, `tick`, `changed`, `draw` over the map's 565 screen, `types`,
  `closed`), `Input` (an event with its Shift, or a typed character), `Closed` (Return, Save,
  Load, Main Menu, Restart, Quit: design §4.3's ids), `Settings` (§4.5's twelve, a first run's
  by default); the run `dialogs::host`: the map's clock on under the dialog (its changes and
  cues as they come: `adventure_tick`, §4.2), the composite (the map's screen without its cursor,
  the dialog, the default cursor's arrow, `mouse_set_cursor(0, 0)` §4.1) presented whole when the
  map's change, the dialog or the drawn arrow changed, the inputs on the frame to the dialog, the
  window's close play's Quit. `play::play` takes `Option<&mut dyn Dialogs>` (none: the button
  unbuilt, `h3-map-view play`'s); the window's `Session` gains `dialogs`, `system_options`,
  `save`, `dialog_closed`, `settings`; play's view opens Save's screen after the options' Save
  (§4.3's order) with `HotSeat::saved` (the game with `played` the journal's commands: a load
  of it plays on), ends play on Load, Main Menu, Quit and Restart (`End::Restart` with
  `HotSeat::restarted`'s setup), reads the host's settings at its start and after each dialog
  (kept in `Kept`; their effects the map client's). `Painter::cursor_onto`, `Painter::widen`.
- **Built in `h3-client`:** `in_play::InPlay` (the shell's `Dialogs`): each dialog a notice in the
  client's words (`shell.stub.system-options`, `shell.stub.save`, the catalogue's new keys) laid
  out in the viewer's colours, its OK (a click, Enter, the right button's release over a held
  OK) closing it with Return: `CLT-STUB-17` (`docs/stubs.toml`, commented as the lane's others)
  until T2 and T4. The window's settings (a first run's until T2's `settings.toml`) handed to
  play and read back.
- **Agent decisions** (*provisional*, M5's review list): the names; the stub's id 17 (16 stays
  the score's, decision 81); a timed turn's clock runs under the dialog, its expiry seen once it
  closed; the map's key repeats left on under the dialog; the composite drawn and uploaded whole
  (the map's partial uploads after it start whole again); the arrow drawn at the mouse, or the
  hardware cursor set to it; the inputs after a close dropped; Save's screen a second element
  hosted the same way (its game `Game` with `played`, the shape a load gives back).
- **Tests:** the timeline's (`timeline::tests::dialogs`: O's down presses, its up asks; a second
  ask keeps the first; the close lists it and a run from before it does not ask again; no host,
  a host without dialogs, a recording's refusal; the replay's pass-throughs), play's
  (`dialogs::tests`: the inputs' order with the typed characters, the points on the frame, the
  window's close and redraw, nothing after the close, the arrow, the first run's settings;
  `play::tests::a_view_opens_the_host_s_dialogs_and_ends_play_as_they_close`; `saved` in T1a's
  load test), the shell's (`in_play::tests`, the staged archives: drawn, Enter and the mouse on
  its OK close it).
- **By hand under Xvfb** (the acceptance): the release `h3-client shell --window --no-intro
  --scale 1` (`SDL_RENDER_DRIVER=software`, `SDL_AUDIODRIVER=dummy`), Arrogance begun at
  `adv-begin`'s points; O (down, up) opened the notice over the map (the flags animating under
  it), Enter closed it; a click on the System Options button (727, 308) opened it again, a click
  on its OK (400, 349) closed it, the status bar's hint the mouse's again; Escape held 0.3 s back
  to the main menu. Play's report: `the host's system options hosted, 11 frames shown, closed:
  Return` and 12 for the second.
- **Next:** T1c, the shell's replay into play.

## M5 T1c1 — the headless play (2026-12-02)

- **The task:** M5 T1's third part (decision 84), cut at its start by the user in two (decision
  87): T1c1 the headless play (this entry), T1c2 the measure under Wine. The PC's 64 files staged
  first (sums checked against the PC's `sha256sum`). Asked during it: CLT-Q179 (a), the first box
  play does not show passed over (decision 88).
- **Built in `h3-sdl`** (common, additive): `Window::headless(width, height, now, script)`, a
  window with no display whose clock moves only in its waits and whose waits a `Script` answers
  (`Waited`: the clock after it, the events with their `KeyScan`s, the typed characters); what it
  presents kept whole (the parts over the frame before) and given to the next wait, read back at
  scale 1; no SDL call (the hardware cursor refused, so play draws its cursor in the frame; vsync,
  fullscreen kept; the focus never moves). `Window::is_headless`.
- **Built in `h3-view`** (the shell's replay): `Replay::begun` (the scenario screen's choices kept
  at its Begin, none after a load's); `Stop::Play`: at a begun game's black every step stops the
  replay, not taken; an `until` for a name the shell does not know (play's `adventure`) during the
  fade steps the clock to the black first. A load's play stays the notice (`CLT-STUB-13`, T5).
- **Built in `h3-client`:** `replay_play` (`played`, `Steps`, `Probes`): at `Stop::Play` the shell's
  `--steps` replay sets the game up as Begin does (`begun_game`), seed `REPLAY_SEED` (0,
  *provisional*), and runs play's own code (`h3_map_client::play::play`, unchanged) in a headless
  800 × 600 window from the replay's clock and pointer, the shell's dialogs lent (`InPlay`, a first
  run's settings). Each wait runs the steps due at its clock as the harness's frozen clock runs
  them: an input's events (`xdotool`'s: a click a move, a press and a release; a key its down with
  Shift and up; a typed text a key a character, the character while the window types) then the
  input's step; `until`, `until-button` and a clip's frames each 10 ms; `step` its time; a wait
  whose timeout is 0 has a frame due, so the steps wait for the next (at most 8 in a row). Play's
  screens and buttons by the harness's probes (`--probes`, `capture/screens.toml`: `adventure`,
  `[button.ok]`) in the frame narrowed back to 5-6-5. A poke of a setting's address (design §4.5)
  is the dialogs' setting (*provisional*); other pokes, `freeze`, `games-time` stop. Under the
  client's notice in place of a dialog (`CLT-STUB-17`) a shot, a wait, a clip, a press or an input
  but a move stops (the shell's stubs' rule). The first box's OK passed over before play's first
  input (decision 88), a `pass` line. Play's end before the recipe's a `stop … play-ended` line;
  play's refusal a `stop … play refused` line.
- **Built in the harness:** `h3shell.py drawn` gives the viewer `--probes` (h3drive's
  `screens.toml`) and prints a `pass` line as "passed over"; the runbook's "The shell's screens".
- **Measured** (`drawn --group options,scenario,advanced,end --record`): every recipe as before
  but three new in-play shots: `opt-first map t600` (the original's t700: its `until:adventure`
  matched 100 ms later; T1c2's), `end-score-press turn t1000` and `message t1100` (a hot seat:
  the cover's box, then the map without the timed event's box: its `press:ok` stops, the cover's
  Return being play's first input). Every options recipe passes the first box and stops at the
  dialog under `CLT-STUB-17` (T2); the end group's at its `game+` pokes (T6); `end-v4-won` and
  `-lost` at play's refusal ("no hero selected"); the scenario group's saves at Save's notice (T4).
  A second run as recorded.
- **Agent decisions** (*provisional*, M5's review list): the seed; a first run's settings at
  play's start (the recipe's registry for the dialog is T2's); the wait for a due frame; a pointer
  play does not know until the recipe's first move (as a real window's); the key names (`B` and
  the keys `h3_sdl::Key` lacks are `Key::Other`, as the window gives them).
- **Tests:** `h3-sdl`'s `a_window_with_no_display_runs_on_its_script`; the replay's
  `begin_shows_the_full_bar_fading_then_play_s_notice_stops_the_replay` (now `Stop::Play` at the
  black, the clock and pointer kept) and `an_until_for_play_s_screen_steps_the_fade_to_its_black`;
  `replay_play::tests` (the probes, the narrowing, the pokes, the keys, the steps' clock and
  stops, the inputs, the clips, the first box passed over, the stub's watch); the shell's
  `--probes` option.
- **Next:** T1c2, the measure under Wine.

## M5 T1c2 — the comparisons measured (2026-12-02)

- **The task:** M5 T1c's second part (decision 87): the original's in-play frames under Wine,
  play's map against them, the masks, the questions; the inbox's T6c and T6d placed. The PC's 64
  files staged first (sums checked against the PC's `sha256sum`). Asked and answered during it:
  CLT-Q180 (a), the map's fade in at play's start (decision 89); CLT-Q181 (a), play's own
  differences to the map-client lane (decision 90).
- **Played under Wine** (`h3shell.py run`): the `options` group twice (`--record`), every shot as
  kept but `opt-first`'s `map` (its masks); `opt-first` and `end-score-press` once more with
  their frames (`--once`, as kept). The scenario group's saves stop at Save's notice in the
  viewer (T4) and show no in-play shot before it: not played.
- **Scratch recipes** (a group of the session's, not committed): `scr-start` (Begin to the map,
  a clip), `scr-anim` (2 s of the map after the first box), `scr-hot`, `scr-hot-sound`,
  `scr-hot-mute` (a hot seat's cover to its start, 5 to 6 s: no sound, sound at volume 5, sound
  with the effects poked to 0).
- **The map's start** (`scr-start`, Begin's release at 200): the loading screen's fade at 300 and
  350 the viewer's exactly, then the original's black with the map's first fade-in step at 400, a
  second at 450, the map whole at 500 (design §32.2's 0x6032E0); play's map whole at 400. So
  `opt-first`'s `until:adventure` matches 100 ms later in the original and every later shot is
  100 ms later: CLT-Q180, decision 89.
- **The map's animation** (`scr-anim`, both sides from the first box's close): both redraw every
  180 ms, the original at 740, 920, … (a grid from the load at Begin's 200: 380 and 560 fell in
  the fade and under the box), play at 580, 760, … (from its start at 400). The objects' frames
  match no constant shift: the original draws each object's phase at the map's load
  (`random_between(0, 255)`, 0x504470; E24 design §1.6), so an animated object can match only by
  chance. Masked, not asked (the original's draws).
- **`opt-first`'s `map` against the original's** (the same map, the shot after `move:700,300`):
  28 878 pixels differ, every one in the engine's draws (seed 0: the random town, another faction than
  the original's; the starting hero, Tiva against Sephinroth, the hero at the gate, the hero
  list's portrait, the town list's picture, the hero panel; two random monsters), the objects'
  phases (the unicorn and the resources' glints, three more) and the sulfur's 15 against 10 (the
  original's random starting bonus, Dungeon's rare resource: `CLT-STUB-9`). Twelve masks
  (*provisional*, `options.toml`'s comment): outside them the two shots are the same and the two
  clips' frames are the same in every pairing, but for the pointer (below). `drawn`: "the
  original's pixels at t600, not t700". `unmask` right after the shot: the dialog's shots keep
  their digests; T2 masks what the map shows around the dialog.
- **`end-score-press`** (a hot seat, Ann and Bob): `turn` (t1000, the time the original's: a hot
  seat's start shows the cover at the black, no fade) differs in 668 pixels: play's cursor at
  `paint::PARK` (700, 300; `played_start`) where the original's is at Begin's click (497, 555),
  and Move Hero, whose horseman the original shows under the first cover (blank once the map
  shows) and play leaves blank. `message` (t1100): the original's map with the day-1 box, play's
  cover: play starts the turn 4 s after the cover's OK (5 010), the original at once (1 100):
  its wait (`wait_for_sample`, E24 design's "After OK") holds only while `NewWeek.wav` plays;
  the shell's runs have no sound driver and the effects at 0, so none plays. With sound
  (`scr-hot-sound`, volume 5) the original starts at 5 000, as the map-client lane's `seat-start`;
  with sound and the effects poked to 0 (`scr-hot-mute`) no sample and no wait. CLT-Q181,
  decision 90: the three to the map-client lane's inbox, the pointer this lane's with the fade.
  No mask for these two shots (play's own differences, not draws); `message` will need the first
  box's (`MCL-STUB-8`) and the draws' masks once play starts the turn at once.
- **Also seen** (for T2 and T6): the replay's play has a first run's settings (effects 5) where
  the original's non-sound runs have the effects at 0 (`h3drive.Game.start`): once play follows
  the sample, the replay must hand play the run's volume (T2's "the recipe's registry to the
  viewer's settings"). Play's start in the replay came at 5 010, 10 ms after the original's rule
  (OK at 1 000 + 4 000): not looked into (the wait goes for these recipes).
- **The inbox:** the map-client lane's E24 M5 T6c and T6d notes placed (`CLT-STUB-4`, `-5`
  lifted there: the HANDOFF's and the queue's lists drop them; T6c's trap into `TRAPS.md`), moved
  to `QUEUE-ARCHIVE.md`. The map-client lane's inbox told (the masks, CLT-Q180's coming
  `cross-lane` change, CLT-Q181's three).
- **Checked:** `drawn --group options,scenario,advanced,end`: every recipe as recorded but the
  one line recorded again (`opt-first map`).
- **Next:** T2, play's start first (decisions 89, 90), then the system options dialog.

## M5 T2a — play's start (2026-12-02)

- **The task:** M5 T2's first part, cut at its start by the user in two (decision 91): T2a play's
  start (`cross-lane` in `h3-map-client`, decisions 89, 90), T2b the system options dialog. The
  PC's 64 files staged first (sums checked against the PC's `sha256sum`).
- **Measured under Wine** (scratch recipes, not committed: Begin on Arrogance, then the frames;
  `scr-fine` by the millisecond, `scr-start` by 10 ms with the map's animation after the first
  box, `scr-until`): Begin's release at 200; at 400 the map's first draw with each channel shifted
  down 2 bits, at 450 by 1, at 500 the map whole and the day-1 box in one frame (`until:adventure`
  matches at 500); no cursor in the fade, at 500 the cursor at Begin's click. The fade's picture
  is the shifted whole but for Move Hero, whose horseman it shows (the original's first draw
  before the start's selection sets its state; blank at 500): the same oddity as under a hot
  seat's first cover (decision 90, the map-client lane's), told to it. **The redraws' grid** runs
  from the first box's close, not from Begin's time: the box closed at 800, the redraws at 1 160,
  1 340, … (980 before the clip); T1c2's 740, 920 were its close at 560. Play passes the box over
  (`MCL-STUB-8`), so its grid runs from its own start; decision 89's reading corrected, no grid
  built.
- **Built** (`cross-lane` in `h3-map-client`; `h3-sdl` common, additive; `h3-client` the lane's):
  `h3_sdl::Window::pointer` (the last point a wait gave, a move's or a button's; none before any
  and once it left; a headless window's script's start before any, `Script::pointer`, provided
  method); `h3_client::replay_play`'s `Steps` gives the recipe's pointer where the shell's replay
  left it. In play's window: each view's start pointer and mouse the lent window's
  (`host_mouse`, clamped to the frame; none known the park, as before); `window::fade_in` for
  `Options::fade_in` (set by `play::play`, kept by `played` for the first view of a game with one
  human: a hot seat shows its cover at the black): the timeline's first draw shown through
  `timeline::Switch`'s map fade (shift 2, then 1, 50 ms apart, no cursor), the window's events
  meanwhile kept for the loop's first turn (a close ends the fade), the map's clock started at its
  end. `h3-map-view play`'s own window does not fade (no host's black). The shell's music starts
  with the map's clock, 100 ms after the original's (*provisional*, inaudible in the comparisons:
  no sound run plays in play). The dialog's stub notes say T2b.
- **Compared:** `drawn` of the scratch recipes against the Wine frames: the fade's two frames the
  original's outside `opt-first`'s masks but Move Hero (470 pixels in (681, 261) to (709, 291));
  the whole map at 500 the original's outside the box and its cursor (the box's default arrow);
  the animation every 100 ms over 2 s the original's outside the masks. `drawn --group
  options,scenario,advanced,end`: 72 recipes, 449 shots exact (one more), as recorded but
  `opt-first`'s `map` (exact at t700, recorded) and `end-score-press`'s `turn` and `message`
  (recorded again: the cursor at Begin's click; `turn` now differs from the original only in Move
  Hero, 494 pixels; `message` the cover's wait, decision 90's).
- **Next:** T2b, the system options dialog.

## M5 T2b1 — the system options dialog drawn (2026-12-02)

- **The task:** M5 T2b, cut at its start by the user in two (decision 92): T2b1 the dialog drawn
  against `opt-rows` and `opt-bars`, T2b2 the presses, the popups, `opt-first` and another
  colour. The PC's 64 files staged first (sums checked against the PC's `sha256sum`).
- **Built** (the lane's): `h3_view::shell::system` (the layout's `[system_options]`: the
  background in the viewer's colours, the six buttons, the 20 bars, the speeds', scroll speeds'
  and qualities' buttons, the six boxes, 13 texts; `Open`: the fill from the settings, each row's
  chosen button disabled; the shared input's presses, releases and keys; the clicks as
  `system_options_proc`'s, Return and Save closing, Load, Main Menu, Quit and Restart asking;
  the no-sound box in the original's profile without the audio device; `Settings` read and
  written: the volumes and the spell book's animation `[battle]`'s, the rest a `[system]` table,
  Autosave among them; Blackout Computer written as Computer Walk Speed 5 says), the shell's
  key table's `Command::System` (L, S, R, M, Q, Escape), the catalogue's `shell.system.*`
  (GENRLTXT 569 to 578, 21, 395, 396, 151). `h3_client::in_play`: the dialog hosted over play,
  the box over it (the no-sound box; the stub's notice for the four that ask, `CLT-STUB-18`),
  the settings read again from the file as it opens and written at its close after a change;
  the shell's `--settings` (else `settings.toml` here in a window). The battle window's writes
  keep the file's other tables (`options::Settings::write_over`). The replay: the settings
  file's, the pokes made the host's as a dialog opens, the stub's flag the host's.
  `h3shell.py drawn` writes the recipe's registry (setup.sh's, the harness's, the recipe's; the
  effects 0 unless a sound recipe) as the viewer's settings file.
- **Found under Wine and built `cross-lane`** (CLT-Q182 (b), decision 93): over the dialog the
  original shows the adventure cursor's arrow (`mouse_set_cursor(0, 1)` at 0x41AC38, frame 0 of
  `cradvntr.def`; the design's "(0, 0)" was a slip), the default cursor's under its no-sound box
  (the box's own, its close puts the dialog's back); play's host drew the default cursor's
  (`dialogs::arrow`, now by `Dialog::boxed`, a provided method). At the close the original's
  screen is drawn whole: the status bar's hint gone ("Adventure Options" from the hover before),
  the arrow at the mouse's point at once; play kept the hint and moved the cursor 100 to 200 ms
  later (the mouse given again at its next pass). Now play tells the timeline the close's
  millisecond and point (`Hosted::closes`, `Loop::close_dialog(t, closing)`, `Replay` running
  again from it) and the loop's run at it draws the lists (the hint hidden in the original's
  profile) with the adventure arrow at the point (`Loop::dialog_gone`).
- **Recorded again under Wine:** `opt-rows` and `opt-bars` with the masks of `opt-first`'s `map`,
  cut at the dialog's edge while it shows (seven boxes; all twelve once it closed): both runs the
  same, 58 lines changed (the masks).
- **Compared:** `drawn --only opt-rows,opt-bars`: 58 of 58 exact. `drawn --group
  options,scenario,advanced,end`: 72 recipes, 507 shots exact (449 before); `opt-first` draws on
  past its map (74 new lines, not exact: its dialog's shots are T2b2's), `opt-questions` to its
  first question (the stub's notice); the options group recorded in `drawn.txt`.
- **Next:** T2b2.

## M5 T2b2 — the rest of the system options (2026-12-03)

- **The task:** M5 T2b's second half (decision 92), taken whole by the user over a proposed split
  (decision 94). The PC's 64 files staged first (sums checked against the PC's `sha256sum`); the
  baseline `check.sh` green to its coverage step, CI green on `master`.
- **Already there from T2b1:** the held presses (a DEF button's press frame, off it and back, the
  release off it nothing; a box or bar held) through the shared input: `opt-first`'s 24 press and
  left shots exact once its masks were right.
- **Built** (the lane's): the right press's help (`h3_view::shell::system::help_key`,
  `Texts::help`, `Open::help_at`; the catalogue's `shell.system.help.*`, `Help.txt` 320 to 325 and
  326 to 367 but 346 to 348, 45 keys): in `h3_client::in_play` a popup of style 4 in the dialog's
  colours while the right button is held, the moves and keys dropped, a left press or release or
  the right release closing it (what the mouse holds let go, as the combat options'); the mouse's
  point kept from the inputs (*provisional*: none before the first move). The press samples: a DEF
  button's own, a box's `button_sample`, a box's OK over the dialog going down, each the layout's
  `button.wav` once (CLT-Q74: High and Low once).
- **Built `cross-lane`** (decision 95, the user's consent; the map-client lane's inbox told): in
  play's dialog host the drawn arrow at an even x in the original's profile
  (`dialogs::drawn_at`, `Map::bugs`), none while `Dialog::hides_cursor` (new, provided), and
  `Dialog::sounds` (new, provided) drained after each pass's inputs and played by play's `Player`
  as its own buttons' press (`Cue::Effect`; the callback `dialogs::Serve`).
- **Found under Wine** (design §4.9): the original hides the cursor under a help popup; presses at
  an odd x draw the arrow a pixel left (E17's 0x50CE04), as play's own cursor already did. An
  observation run with sound (a recipe added for the run, not kept: play writes no `sample` lines
  and the original's log holds the map's loops, `TRAPS.md`): Low, High, a box, a speed and Load
  one `button.wav` each, a bar and a right press none; the map's two loops start again at the
  dialog's close (the map-client lane's inbox).
- **Recorded under Wine:** `opt-first` with its dialog's shots masked as `opt-rows`' (seven boxes
  while the dialog shows, all twelve once closed): both runs the same, 74 lines changed. New
  `opt-blue` (§6.4): Arrogance's human Blue by the advanced options' flag, the scenario's message
  closed, the dialog alone compared (the map around it masked: the computer Red's first turn,
  which play's computers do not take, MCL-STUB-5): the dialog, Load's press and its release off
  it, a help popup, the no-sound box and its close, in Blue's colours; both runs the same.
- **Compared:** `opt-first` 75 of 75 exact, `opt-blue` 7 of 7. `drawn --group
  options,scenario,advanced,end`: 73 recipes, 588 shots exact (507 before), nothing else moved;
  the options group recorded in `drawn.txt`.
- **Next:** T3 (the dialog's ends and Restart; the hardware cursor under a box and a popup).

## M5 T3a — the system options' questions and ends (2026-12-03)

- **The task:** M5 T3, cut at its start by the user in two (decision 96): T3a the questions and
  the three ends, T3b Restart. The PC's 64 files staged first (sums checked against the PC's
  `sha256sum`); the baseline `check.sh` green to its coverage step, CI green on `master`. At the
  first measure the user moved play's end fade and the three shots after play to T3b (decision
  97).
- **Built** (the lane's): `h3_view::shell::system::Texts::question` (the catalogue's
  `shell.system.question`, GENRLTXT 579, and `shell.system.restart-question`, 68); in
  `h3_client::in_play` the stub's notice replaced by the questions (style 2 in the viewer's
  colours, over the dialog; the box's OK and Enter, Cancel and Escape, each going down sounding):
  the OK closes the dialog with play's end by the button (`Closed::Load`, `MainMenu`, `Quit`,
  `Restart`), Cancel leaves the dialog; Restart in the original's profile closes the dialog first
  (its window no longer drawn, the box over the map) and its Cancel is back to the map (CLT-Q98's
  order for the comparisons), in the client's it asks inside the dialog. Restart's OK is T1a's
  restart at once (`CLT-STUB-18` narrowed to its loading screen and fade, marked at the shell's
  restart). The shell's replay goes on after play's end by a request (`Replay::play_ended`;
  `replay_play::Played::resume`: the clock the last input left, its pointer, the next step), so
  the shots after play are drawn (the stop `play-ended` is now a restart's or a game over's
  alone). The stub's key `shell.stub.system-options` left the catalogue.
- **Built `cross-lane`** (decision 96, the user's consent; the map-client lane's inbox told):
  play's dialog host sets the hardware cursor every pass as the drawn arrow (the default cursor's
  under a box, hidden under a popup; `window::hardware` shared, `Map::hardware` the loop's `hw`).
- **Found under Wine** (design §4.10): Restart's question over the whole map with the hint kept;
  every end of play fades the screen out first (`opt-quit`'s `ending` the fade's second step); the
  main menu after play 110 ms later than at once; another arrow on Load Game's menu after play.
- **Recorded under Wine:** `opt-questions` and `opt-load` with the in-play masks of `opt-rows`
  (Restart's two question shots: the twelve boxes cut around the box and its shadow, but an
  animated object's under the shadow's lower edge); `opt-questions`' kept runs agreed (two
  earlier recordings had a run 10 ms late, the same pixels).
- **Compared:** `opt-questions` 21 of 21 in-play shots exact, `main-menu` the original's pixels
  110 ms early (the fade, T3b); `opt-load`'s `question` exact, its `menu` 38 pixels off in the
  arrow (T3b).
- **Not ours, seen:** with the installation staged `h3-map-client`'s
  `judgement_day_s_game_plays_to_day_8_and_is_the_engine_s_replay` still fails on `master`'s
  pinned hash (the map-client lane's inbox since T2b1).
- **Next:** T3b (play's end fade, Restart).

## M5 T3b — play's end fade and Restart (2026-12-03)

- **The task:** M5 T3b, taken whole by the user (decision 98, not the recommended cut into the
  end fade and Restart). The PC's 64 files staged first (sums checked against the PC's
  `sha256sum`); the VM restarted during the setup's baseline (at its doc tests): CI's green run
  on `master` (ad9341e) stood in.
- **Built** (the lane's): `h3_view::shell::play::Ending` and `Front::Ending`: play's last frame
  faded (shifts 0, 1, 2, each 50 ms of the clock after the last began, the first reading at or
  past it), play's request taken at the black; the arrow over the fade the one play left (the
  adventure map's in the original's profile), the next screen's the default one (the menu loop's
  top). The shell's window takes play's last frame from the window (`Window::shown`) after every
  end of play, a restart's included; a restart's play is the loading screen and its fade as a
  begin's (`Screen::Play { restart: true }` built, its stub's notice `shell.stub.play` as a
  begin's), then the game again from the setup play handed back with a new seed. The shell's
  replay: `Replay::play_ended` opens the fade from play's end (the window's clock) at the
  replay's clock, keeps the game begun through a restart's request; `replay_play::Resume`
  carries play's end, its last frame and a restart's setup, the next play's seed the last one's
  plus one (*provisional*). `CLT-STUB-18` lifted.
- **Built `cross-lane`** (decision 99, the user's consent; the map-client lane's inbox told):
  play shows the close's whole redraw (its timeline's `close_dialog`) before an ending close
  returns, uploaded whole (`texture.held = None`: the dialog's frames went past play's texture);
  play's report names a restart's end instead of printing its setup. `h3_sdl::Window::shown`
  (additive, the foundation): the frame shown last, a display's kept as a copy.
- **Found under Wine** (design §4.11): the fade's picture is the map as the close draws it, the
  cursor over it unfaded (the adventure arrow at the even x); after play the next screen shows
  the default arrow (Load Game's menu: 43 of 43 against the default arrow under a box; §4.10's
  "to be checked" settled); the original keeps the adventure screen's last hovered button
  across a restart, no hint for it again (CLT-Q183, a check run hovering another button first;
  the user: (a), the map-client lane's, masked meanwhile); a hot seat's restart shows the first
  human's cover again, its names kept.
- **Recorded under Wine:** `opt-quit` (masked as `opt-first`'s `map`), `opt-restart` (the
  question as `opt-questions`' `restart-question`, the fade as `opt-first`'s `map`, the restarted
  map with two masks widened for a new seed's monsters, `closed`'s status bar), new
  `opt-restart-hot` (§6.4; a `settle` before its Begin: without it one run was 10 ms late from
  the question on). `opt-load` as kept (one run 10 ms late once, the harness's).
- **Compared:** `opt-questions` 22 of 22 (its `main-menu` at the original's 3 900), `opt-load` 2
  of 2 (its `menu` at 1 200 with the default arrow), `opt-quit` 1 of 1, `opt-restart` 3 of 4
  (its `map` shows the restarted day's event box, which play does not show yet: `MCL-STUB-8`);
  `opt-restart-hot` stops at the day's box after the first cover (`MCL-STUB-8`: the pass-over
  takes a single game's first input only), as `end-score-press`. The four groups: 74 recipes, 616 exact of 627 drawn
  (588 at T2b2), the rest as recorded; after the merge of `master` (the map-client lane's E24 M5
  T9b: a hot seat's turn at the cover's OK, Move Hero under the first cover) 617
  (`end-score-press`'s `turn` exact, its `message` recorded: the inbox's entry done), the T3b shots
  as recorded; `drawn.txt` recorded.
- **Checked by hand** (Xvfb, the software renderer, the release client): Begin, play, Restart's
  OK (the client's profile: its question inside the dialog), the fade, the loading screen and
  its fade, play again, Quit's OK, the fade and the program's end.
- **Next:** T4 (Save from play).

## M5 T4a — Save's screen over play (2026-12-03)

- **The task:** M5 T4, cut in two by the user at its start (decision 101, as recommended): T4a
  the save mode drawn and pressed over play, T4b the save written. The PC's 64 files staged
  first (sums checked against the PC's `sha256sum`); the setup's baseline green (the clients'
  gates whole, coverage 100%).
- **Read** (design §45.1): the constructor's strip, edit and bar in the save mode; the
  procedure's base procedure first (the focused edit's keys), Up and Down skipped, Enter's
  `save_name_confirm`.
- **Built** (the lane's): `h3_view::shell::scenario::save` (`Scenario::saving`, `saving_over`,
  `is_save`, `save_name`, `save_text`; `Playing`: the game's header, difficulty and extension):
  16 rows over the strip (388) and the edit (160, room 61), the bar 428 high, Save's DEF on
  Begin, no panel buttons or flags, the difficulty's buttons disabled with one selected; the
  kept name (`NEWGAME`) in the edit, its file's save selected else none; with none the game's
  panel (the original's description the first save's, the client's the game's own: CLT-Q108
  (b)); a row's file's name cut at its first full stop into the edit, no double press; the edit's
  keys (the original's every key but Escape, Tab and Enter by scan code; the client's own keys,
  the typed text, the page keys the list's), Up and Down nothing; Save and Enter:
  `save_name_confirm` (empty nothing, an existing file of the name and extension, any case,
  GENRLTXT 494 with the name, its OK the end, its Cancel back), Back the end with no name. The
  overwrite question's answer through the load mode's `Asked` (`Overwrite`). The layout's
  `save_begin`, items 388 and 160 (hidden but in the save mode); the catalogue's
  `shell.scenario.save-title` (ArrayTxt 231) and `shell.scenario.overwrite` (GENRLTXT 494).
  `h3_view::shell::look::scenario_look` (the screen's look alone); the replay's `saves` and
  `backgrounds`. `h3_client::in_play::save`: `Saves` (the new game's screen, the saves listed at
  each opening: the window's folder, the replay's load mode's list with its `games-time`; the
  background's draws; the zone's offset) and `SaveScreen` (play's `Dialog`: the inputs as the
  shell's window gives a screen, the original's scan codes by `keys::scan`, drawn by
  `shell::paint`, the box's default arrow, the help popup's hidden cursor, the press samples);
  Save's name confirmed shows `shell.stub.save` over the map (`CLT-STUB-17` narrowed to the
  write). `.GM<n>` counts the humans at the begin in both profiles (*provisional*; the original's
  counts those still playing: T4b). No `cross-lane` change: play's `Dialog::types` was there.
- **Recorded under Wine:** `scn-save` over the load's three made saves (decision 102; the user's
  own two saves of a random map no client's save can name), then both save recipes again parked
  at (700, 300) on the map (found at the first measure: play scrolls at (790, 300), the original
  does not; TRAPS); two runs alike each. `scn-save-none`'s `back` masked as `opt-first`'s `map`,
  widened to this run's draws (all 30 713 differing pixels inside: the original's taller town,
  its hero, the town list's portrait frame, the hero's movement bar, 500 gold of its starting
  bonus).
- **Compared:** `scn-save` 10 of 10 drawn exact (it stops at the client's notice before `saved`,
  `CLT-STUB-17`), `scn-save-none` 3 of 3; the groups the change touches as recorded (scenario
  223 exact of 231, the 8 others `scn-sort`'s ties; advanced 238 of 238; options 168 of 169,
  `opt-restart`'s `map` as at T3b); `drawn.txt` recorded.
- **Next:** T4b (the save written).

## M5 T4b — the save written (2026-12-03)

- **The task:** taken whole by the user at its start (decision 103; the cut recommended: the first
  save and its box, then the second visit). The PC's 64 files staged first (58 against the sums of
  2026-11-25, the six others against the PC's `sha256sum`). The VM restarted during the setup's
  baseline: CI's green Clients run on `master` stood in.
- **Read** (design §46.1): `game_save_dialog`'s end (the full update, the save, GENRLTXT 351 style
  1), `save_name_confirm`'s end (`scenario_last_save` the name with the extension),
  `scenario_select` in the save mode (the kept file cut; a select of none leaves it), the save
  name's own key `sub_57D0B0` (the edit's text against the kept save, a row let go).
- **Built** (the lane's; no `cross-lane`): `h3_client::save::recorded` (play's game at Save
  recorded by the engine and replayed: `Replay::record_commands`, the load's checks),
  `Recorded::save` (the begin's bonuses and handicaps, the draws), `humans_playing` (the
  original's `.GM<n>`), `write_save` and `Unwritten` (a want of room told apart);
  `h3_client::in_play::save`: `Saves` lists the saves' folder at each opening (`Folder`; the
  replay's `Times`), records the game at the opening, keeps the kept save; `SaveScreen` writes
  `<name>.GM<n>` at Save, then GENRLTXT 351 over the map (`shell.scenario.saved`), no room
  GENRLTXT 709 over the screen (`shell.scenario.no-room`, `Scenario::refuse_save`), another
  failure on standard error (decision 104). `h3_view::shell::scenario`: the kept save passed to
  the save mode and kept at Save with the extension, `kept`, `keep_save` (the load mode's), the
  load mode's prototype `NEWGAME` until a visit, `save_edited` (a save let go), `bugs`,
  `save_extension`; the replay's `kept_save`, `keep_save`. `replay_play` takes `games-time` in
  play (the dialogs' `Times`), the stub's stops gone; the window and the replay hand Save the
  begin's table and the kept save, and the load mode takes it back after play. The catalogue's
  `shell.stub.save` removed; `CLT-STUB-17` lifted (`docs/stubs.toml`).
- **Found at the first measure:** `screen-2` over `gamselb1.pcx` (the recipe's `backgrounds`
  `[0, 0, 1]`, TRAPS); `name-cleared` with no row selected (the save name's own key, read then:
  §46.1); the original's typing in play (`type:T2 name`) needed nothing (`Key::Digit2`, `Space`).
- **Recorded under Wine:** `scn-save` (its makers first), the four map shots masked
  (`scn-save-none`'s `back` masks clipped round GENRLTXT 351's box frame, its shadow, the status
  bar `10,555,598,574`; measured: no pixel differs outside them), two runs alike; the four
  digests moved, the 13 others as kept.
- **Compared:** `scn-save` 17 of 17 exact, `scn-save-none` 3 of 3; the groups the change touches
  (scenario, options, advanced, end: 74 recipes, 637 exact of 647 drawn) as recorded but
  `scn-save` (recorded): `scn-sort`'s 8 ties, `opt-restart`'s `map`, `end-score-press`'s stop as
  before. The status bar's two differences (decision 104) in the map-client lane's inbox.
- **Next:** T5 (a loaded game played).

## M5 T5a — a loaded game played (2026-12-03)

- **The task:** T5 cut in two by the user at its start (decision 105: T5a the load played and
  measured, T5b the comparisons). The PC's 64 files staged first (SHA-256 checked against the
  PC's `sha256sum`); the VM restarted during the setup's baseline: CI's green Clients run on
  `master` (c94e72f) stood in.
- **Built** (the lane's; no `cross-lane`): `h3_client::save::Loaded::played_as` (play's game when
  the load's humans are the save's: a hot seat's names on the save's human colours, under the
  screen's names; a single save loaded single; none told; else none, `CLT-STUB-13`); the window
  plays it at the loading screen's black (`restored` beside the begin's `game`: Save's table, a
  restart's setup), its seed the save's, `hosted` taking play's game and the table; a load whose
  humans change keeps the notice (`shell.stub.loaded`'s words narrowed). The replay
  (`h3_view::shell::replay`): `ToLoad`, `Replay::loaded` (the save and the hot seat's names kept
  like a begun game, a restart keeping it), `Stop::Play` at a load's black; a `clip-until` for
  play's screen during the fade keeps the shell's frames to the black (`Replay::crossing`), and
  the adapter's play goes on with it (`replay_play::Start::going_on`: its first frame checked,
  found by `adv-hotseat-begin`'s `turn`, 10 ms late before); `replayed_play` loads the save from
  the run's `--games` (a load whose humans change: the stub's stop line). `CLT-STUB-13` narrowed
  (`docs/stubs.toml`, the code's marker).
- **Compared:** `drawn` 104 recipes, 931 exact of 948 drawn (929 of 939 before); new lines recorded
  (`drawn --record`): `scn-load`'s `load` clip (5@5 800-6 000, the original's frame count and
  times) and `map` (`small.GM1`, Arrogance, Alamar's turn); `adv-begin`'s and
  `scn-begin-filter`'s `load` and `map`, `adv-hotseat-begin`'s `load` and `turn` (exact) and
  `map` (at the original's t3100). The maps and their fade-in frames differ by the engine's draws
  (T5b's masks); everything else as recorded.
- **Gates:** `check.sh`, the client scope's verify with the original data.
- **The agent's calls** (*provisional*, decision 106: M5's review list): the crossing clip; a hot
  seat's load under the screen's names.
- **Next:** T5b (the in-play maps masked and recorded under Wine).

## M5 T5b — the in-play maps' comparisons (2026-12-03)

- **The task:** decision 105's second part. The PC's 64 files staged first (SHA-256 checked
  against the PC's `sha256sum`); the setup's baseline stopped for the captures (CI's green
  Clients run on `master`, b089bdf, stood in); the VM restarted once mid-session (the ballast's
  watcher with it; nothing lost).
- **Measured** (`h3shell.py run --once` of scratch copies of the four recipes, not committed,
  each with `clip:anim:2000` after `map`; `drawn` of the same; the frames compared with numpy,
  the differences and both sides' animation grouped into boxes): `scn-load` (`small.GM1`,
  Arrogance) differs only where `opt-first`'s `map` did (Sephinroth against Alamar, two random
  monsters, the hero panel, the hero list's portrait, the sulfur bonus, the objects' phases), but
  for 25 pixels of the unicorn's frames past x 186 and Move Hero in the fade's two frames.
  **Found:** the begun games' `map` (and their `load` clip's last frame) show the map's first box
  in the original (Arrogance's day-1 event; A Warm and Familiar Place's after the cover's OK, the
  day's window frozen under it), which play passes over (`MCL-STUB-8`): T5a had taken the whole
  difference for draws. The arrow over that box is the default cursor's (38 pixels at the
  click's point). `adv-begin`'s gold differs by the bonus (20 700 against 20 000, `CLT-STUB-9`).
  **Found:** the original's fade shows Move Hero's horseman (blank at the fade's end), play's
  blank: the map-client lane's T9b fix covers a hot seat's cover only (`Loop::hand_over`); the
  client lane's T2a note had expected it to cover the fade.
- **Asked and answered** (the user): decision 107 (the begun games' first box waits on
  `MCL-STUB-8`; the draws masked and recorded), decision 108 (Move Hero under the fade fixed here,
  `cross-lane`).
- **Built** (`cross-lane`, `h3-map-client`): `window::fade_in` draws its two frames with Move Hero
  enabled, as the adventure dialog was built (the map's loop then shows the start's choice).
  No unit test (a `Change` takes a 44-field `Draw`); the recordings check it: every fade frame
  of `scn-load`, `adv-begin` and `scn-begin-filter` now the original's.
- **Masks** (*provisional*, decision 107): `opt-first`'s twelve boxes with the unicorn's to x 192
  before the `load` clip of `scn-load`, `scn-begin-filter` and `adv-begin`, and `adv-begin`'s
  gold number (538, 579) to (598, 593); none for `adv-hotseat-begin` (its map under its box).
  Outside them `scn-load`'s map and fade frames and 2 s of the map's animation on both sides are
  the same; the two begins' differ only by the box and its arrow.
- **Recorded:** `run --record` of the four (each twice; the makers' saves kept from the scratch
  run): the three masked recipes the same in both runs; `adv-hotseat-begin`'s first run a step
  off (TRAPS, "A run a step off"), its second as kept: its lines kept as they were, then played
  again alone, as kept. `drawn --record`: 104 recipes, 933 exact of 948 drawn (931 before):
  `scn-load` 25 of 25; `adv-begin` 2 of 4 and `scn-begin-filter` 6 of 8 (their `load` and `map`,
  `MCL-STUB-8`); every other recipe as recorded.
- **Gates:** see the pull request.
- **Next:** T6 (the end of a scenario after play).

## M5 T6a — the end's path and the lost screen (2026-12-03)

- **The task:** T6 cut in two by the user at its start (decision 109; the agent had proposed
  three). The PC's 64 files staged first (SHA-256 checked against the PC's `sha256sum`); the
  setup's baseline stopped for the captures (CI's green Clients run on `master`, 5e2f90e, stood
  in).
- **Read** (`scenario_lose_screen` 0x4EE2B0 whole, `video_play_in_dialog` 0x597570,
  `screen_fade_out` 0x6030E0, `wait_until` 0x4F82F0, the end's path 0x4EF840): as design §5.4 has
  it. `LOSEGAME.SMK` decoded by `smackprobe frames`: frames 0 to 5 and 117 to 125 are black, so
  §6.3's "first frame 700 ms before the second" was the open's black and frame 0's; frame k
  shows at 1 110 + 100 k in `end-lost-week` (the first wait at 1 010), the last decoded at 13 610,
  the fade from it, the main menu at 13 760.
- **Measured** (a scratch recipe at 5 ms steps, then `run --record` of both recipes at 5 ms): the
  end fade's black is due at 1 000 (its third step at 950, `screen_fade_out`'s reading), yet the
  10 ms runs show the third step until 1 010 and the clip's first wait reads 1 010; at 5 ms one
  run of four showed the black and the first wait at 1 000, three at 1 005. So the harness takes
  the game for idle during the lose screen's 1.5 s of `Sleep` (its `music_service` reads the
  clock), keeps the screen Wine has not redrawn yet and moves the clock on a step (TRAPS). The
  5 ms recipes were not kept (not stable); the 10 ms recipes and their kept lines stand, and the
  replay takes the frozen clock's sleep as ending at the next reading (decision 110).
- **Built:** `h3_view::shell::lost::Lost` (the open, the sleep on either clock, the clip ticked as
  the start's with `smack_wait` or `SmackSound`, the skips, the end's fade, the wait for the
  music), `Front::Lost`, `Menus::lost`, `Screen::Lost` built; `start::Part::Lose` (clip 34) and
  `Picture::lose` (the clip at (0, 0) through the start's picture); the replay's `Step::Over`
  (`over:lost:<x>,<y>`), `Replay::play_ended` taking a `PlayEnd`, the lost screen opened at the
  end fade's black's reading; `h3_client::replay_play`'s passing over to the end facts (a `pass`
  line each step, a passed press moving play's pointer to the facts' point so that play draws its
  cursor there in the step, play closed at the facts with `Resume::end` the game lost); the
  window: `play_ended` with `lost_by` (no team won, or the winning team holds none of the named
  humans; the setup's humans without names), the clip's picture and sound, `UltimateLose` once
  (decoded beside the window), the wait for it after a clip that ran out; the harness: `over` a
  step of the viewer's alone (`h3shell.py`).
- **Recipes:** `end-lost-week` and `end-lost-skip` gained their facts (the OK's middle from the
  original's box shots: (400, 382) and (400, 350)) and their clip split in two: `fade` (900 to
  1 010, masked as `opt-first`'s `map`: its twelve boxes, the hero list's box from x 610 for the
  movement bar, and the hint bar's text (248, 559) to (358, 572), where play hints the map under
  the pointer and the original's mouse moved over the box) and `lost` from 1 010, unmasked.
  Re-recorded under Wine (`run --record`, both the same in both runs); `drawn --record`: 7 of 7
  drawn exact (the box shots `red-8` and `red-96` the map client's); every other recipe as
  recorded (104 recipes).
- **Found:** `begin_shows_the_full_bar_fading_then_play_s_notice_stops_the_replay`'s debug frame
  is 1.3 MB (a `Replay` is 45 KB, each temporary its own slot): with the lost path's assertions
  in it the test overflowed the test thread's 2 MiB stack; they moved into a test of their own
  (TRAPS).
- **Gates:** see the pull request.
- **Next:** T6b (the won screen, its score, the entry and High Scores).

## M5 T6b — the won screen, its score and the entry (2026-12-04)

- **The task:** taken whole by the user at its start (decision 111: the agent had proposed the
  won screen with its score, then the entry and High Scores), with a hot seat's first box passed
  over in the replay and play's game over carrying the day and the score (`cross-lane`, decision
  112). The PC's 64 files staged first (SHA-256 checked against the PC's `sha256sum`); the setup's
  baseline stopped for the captures (CI's green Clients run on `master`, 141ebc4, stood in).
- **Read** (`scenario_win_screen` 0x4F3F60 and `scenario_score_screen` 0x4F3AB0 whole,
  `smacker_tick` 0x598EB0 again, the clip table's entry 35, `screen_fade_out` 0x6030E0's first
  step): clip 35 `hsAnim`/`hsloop` with its flags all clear (no first frame decoded at the
  hand-over, no screen call); `video_play_in_dialog` playing on, not shown; the score screen's
  redraw decodes frame 0, its loop checks the input before the frame (a key down but F4, a left or
  right press or release, 8, 0x10, 0x20, 0x40), each ready frame gets the ten texts then
  `video_show`; at the start's last frame the start closes and the loop takes over (its first
  `SmackWait` at the same reading), the loop's last frame followed by `SmackNextFrame`'s ring
  frame; after the entry `mouse_show` and the fade (1, 4, 0) from the back buffer.
- **Recorded** (`end-conquest`, `end-score-press`, `end-eleventh` under Wine): play's end fade at
  the victory box's OK + 50 (as T6a's), its half at + 100, the quarter + 150, the black and the
  score screen whole at + 200 (1 300); frame 0 again at 1 400 (nothing new), frame *k* at 1 300 +
  100 (*k* + 1); `hsAnim`'s last (14 800) never shown; the loop's frame 0 at 14 900, its ring frame
  after its 45th; no cursor over the score screen; the entry with the cursor, an 8-pixel shadow,
  its status line's box black; OK's release starts the fade at its reading, half + 100, quarter +
  150, High Scores at + 200 with the cursor unfaded over the fade.
- **Built:** `h3_view::shell::won` (`Won`, `WonLook`, `Victory`; the clip's ticks on
  `smack_wait`/`SmackSound`, the original's frame 0 again and last frame unshown, the inputs, the
  entry over the layout's `[won.entry]` dialog, the fade), `Front::Won`, `Menus::won`,
  `Screen::Won` built; `start::Part::Win`, `Part::WinLoop`, `Op::Texts`, `Picture::win`,
  `Picture::back_mut`; `h3_smacker::Reader::ring_back`; `Scores::enter` (CLT-Q99) and `keep`
  carrying the newest rows; `scores::creature_of`; `Context::Entry` with `entry-ok` (Enter);
  `Replay::won_by`, `Step::Over`'s `won` (`replay::WonFacts`); `h3-client`: the won screen's
  picture and texts in the replay and the window, "Win Scenario" looping, the parts' sound (the
  loop's track again at each pass), `victory` (the name and the land of the game played), the
  scores file written as High Scores opens after the entry, every creature's DEF a score can earn;
  `replay_play`: the end facts' victory, a hot seat's first box passed over after its cover's
  input; `h3-map-client` (`cross-lane`): `play::Over` (the result, the day, the screen's
  player's colour and score). Keys `shell.won.*` (GENRLTXT 439 to 442, 677, 97).
- **Measured:** the three recipes gained their end facts (`over:won:400,350:…`, the pointer from
  the fade's cursor) and their clip split in two (`fade` from the OK's + 100, masked as T6a's;
  `end-score-press`'s hero sprite and info panel wider: the engine's draws of Red's Random town
  and hero) and re-recorded under Wine (both runs the same). First `drawn`: fade and score exact;
  the entry's status line black in the original (fixed: its box filled, as the Multiplayer
  dialog's); High Scores' new row's creature missing (its DEF not loaded: fixed). Then every
  after-play shot exact (20 of 21 drawn; `end-score-press`'s `message` play's first box,
  `MCL-STUB-8`). `drawn` after merging `master`: 104 recipes, 960 exact of 979 drawn, recorded;
  `opt-restart-hot` now plays past its first box, its `question`, `fade`, `map` and `closed`
  differing by the hot seat's draws (T7 measures their masks).
- **Gates:** see the pull request.
- **Next:** T7 (M5's closure and E27's).

## M5 T7 — M5's closure and E27's: three fresh reviews, their fixes, every recipe played again (2026-12-04)

On `client/e27-m5-t7`, the user present at the start and at the reviews' end; `master` at
`8d556f5` (its Clients run on `14773c8`, the same clients code, green). **T7 in one session** (the
user; decision 114: the agent proposed three parts), sub-agents for the bounded jobs: three fresh
reviewers one after another, two fixers one after another in the clone (never in
`clients/capture/`, which the replay read).

- **Start:** the PC's 64 files staged at once and checked against the PC's `sha256sum` (the PC's
  tools went away about 40 minutes in, as the user said they would); the setup's baseline stopped
  by a watcher at coverage (fmt, clippy, the doc tests, deny passed). M5's review list gathered
  from the decisions' and the log's *provisional* marks (21 items).
- **`opt-restart-hot`** (the queue's item): measured against the original's frames, its
  `question`, `fade` and `closed` masked as `opt-restart`'s with `end-score-press`'s hot-seat
  widths (the town's box to x 324 once the first box closed), `closed`'s status bar as
  `opt-restart`'s (CLT-Q183); recorded under Wine (two runs alike): 4 of 5 exact, `map` the
  original's first box (`MCL-STUB-8`).
- **The reviews** (the viewer's frames as contact sheets, six a sheet at half scale, the masks
  outlined, the original's frame beside a shot that differs, `/home/claude/tools/sheets.py`): 34,
  16 and 13 sheets. Reviewer 1 (the system options, Restart; items 1 to 6, 11 to 13): 8 kept, 1
  changed (12), findings A1 to A7, four oddities; reviewer 2 (Save, Load, the begun maps; items
  7 to 10, 14 to 16): 4 kept, 3 changed (8, 9, 15), findings B1 to B7, seven oddities; reviewer 3
  (the end screens; items 17 to 21): 5 kept, findings C1 to C7, two oddities. Found by all three:
  the original's map stands still under its dialogs and boxes (its in-dialog shots: 0 changed
  pixels outside the dialog; the client's 520 to 651, every one under the object masks).
- **The user's answers** (decisions 115 to 117): the list accepted with the changes, every
  finding fixed; CLT-Q184 the user's own answer (the stillness a graphics option, `faithful`
  still; the edge scroll stopped always; `cross-lane`); B1 a stop; CLT-Q185 to CLT-Q187 as
  recommended.
- **The fixes** (design §47): fixer 1 `cross-lane` (A1, A3, B2, B4: the timeline's
  `under_dialog`, `[graphics] animated_map_under_dialogs`, the host's mouse at a dialog's open,
  `Closed::Saved` and play's own GENRLTXT 351; 4 timeline tests, 2 more); fixer 2 the lane's (A2,
  A4 to A6, B1, B3, B5 to B7, C1 to C5, C7 and two small ones; 14 tests) and CLT-Q185's reading
  (§47.1: the map's track plays on across Restart). Mine: `scn-save`'s bar mask dropped and
  recorded again (17 of 17 exact), design §4.2, §34.1, decision 79 corrected, the ADR-0020
  amendment draft (graphics options), TRAPS, the map-client lane's inbox. The agent's calls
  (*provisional*): the option's name and table; `reach::Closing`; `Told::Hosted`'s look again
  after the box's OK (recorded, not read); `Won::entry_name`, `Scenario::save_file`,
  `Replay::list_saves`; both volumes 0 at the window's start keep its sound off (C3's edge).
- **The sandbox:** the VM restarted once (about 09:56, under the replay's `hotseat-names`); the
  runner resumed from its results file, fixer 1 (outside the VM) carried on. After the restart
  the harness's Xvfb had no other client and reset whenever `wineserver -k` ended the last game:
  five recipes failed at their first `xdotool` ("Can't open display"), each as kept played again;
  `h3drive.py` and `h3shell.py` start Xvfb with `-noreset` since (TRAPS).
- **Played again** (`h3shell.py run`, every recipe twice against `kept/`, one at a time by a
  runner, `/home/claude/tools/replay-all.sh`: the disk check's ballast sized before each recipe,
  a recipe's frames deleted once it played as kept but M5's; HotA's group and `start-smacker`,
  `start-smacker-sound` left out as at every closure; the four long start recipes last, with
  nothing else running): 102 recipes, every one as kept in both
  runs; 93 at their first play, six at a second (`opt-load` a run a step off, the same pixels;
  five failed at the display's reset, above), `opt-restart-hot` and `scn-save` recorded anew
  for their masks; `start-bink` and `start-bink-sound` 51 and 52 minutes. Nothing else recorded
  anew.
- **The comparisons:** `drawn` with the fixed viewer, by group (the start group a recipe at a
  time, the frames deleted between): every recipe as recorded, 979 of 1 056 shots drawn, 963
  exact (`scn-sort`'s 8 the ties, decision 12; the begun maps' `MCL-STUB-8` lines; the end
  group's boxes the map client's, passed over).
- **Gates:** `RUST_TEST_THREADS=1 check.sh --no-coverage` with the data staged: every gate passed;
  the coverage as CI runs it (`H3_INSTALL` empty): 100 % of lines and regions over the
  workspace's covered crates (`h3-map-view`'s timeline included); `h3-battle-client gate`:
  passed; `cargo xtask verify --scope client --summary --with-original-data`: every step but
  `check-lane`, which passes with `--cross-lane` (the branch's label), and `cargo check
  --workspace --all-targets`.
- **Change freely** (the agent's): the contact sheets', ballast's and runner's scripts
  (`/home/claude/tools/`, outside the repo).
- **After merging `master`** (#1384 to #1388: the map client's window, the battle's pointer and the
  mouse's track): `check.sh --no-coverage` with the data staged, the release viewer and `drawn` of
  the options, scenario, advanced and end groups passed again (every recipe as recorded). The
  README's and BACKLOG's rows: `shared/e27-closure` (#1390).
