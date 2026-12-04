# E27 — archive: M1 to M5 (reading and captures, the start and the menus, a game's setup, around play, in play) with their review lists, and the decisions 9 to 117

Moved out of `E27-game-shell.md` on 2026-11-13 (M1 T3, M1's closure), verbatim: milestone M1's
task list and its review list, accepted by the user at T3 (decision 22). The build record:
`E27-log.md`; the readings and captures: `E27-design.md` §1 to §6.

### M1 — reading and captures (refined 2026-11-12, M0)

| Task | Scope | Status |
|---|---|---|
| T1a1 | The catalogue, part 1a: the start (the clips' order and skipping, the loading bar), the main menu, New Game's and Load Game's menus, Quit | done 2026-11-12 (design §2; CLT-Q84 to CLT-Q86) |
| T1a2 | The catalogue, part 1b: Multiplayer (its modes, decided as a `CLT-Q`) and the hot seat's names, High Scores, Credits | done 2026-11-12 (design §2.6 to §2.9; CLT-Q87 to CLT-Q89) |
| T1b1 | The catalogue, part 2a: the scenario screen's frame, its list and information panel in its three modes (new, load, save), the difficulty, Begin and Back (decision 11) | done 2026-11-12 (design §3; CLT-Q90, CLT-Q91) |
| T1b2 | The catalogue, part 2b: the advanced options (the players' setup to `GameSetup` or an E10 gap), the random map's tab, the game's begin | done 2026-11-12 (design §3.12 to §3.18; CLT-Q92 to CLT-Q95) |
| T1b3a | The catalogue, part 2c: the system options and the menu in play (decision 14) | done 2026-11-12 (design §4; CLT-Q96 to CLT-Q98) |
| T1b3b | The catalogue, part 2d: the end of a scenario (victory, defeat, their clips and messages, the win screen and its score, the high score's entry) | done 2026-11-12 (design §5; CLT-Q99, decisions 16, 17) |
| T2 | The shell's clips cut from the user's `VIDEO.VID` (on the user's computer, as `battle-videos.vid` was; done at T1a1 and T1b3a, design §1); the harness on every catalogued screen; the reference captures; the traps | done 2026-11-13 (design §6: 84 recipes, each recorded twice; CLT-Q100 to CLT-Q102; decision 18) |
| T3 | M1's closure: a fresh reviewer, the review list and the questions with the user, M2's refinement (M2 T0) | done 2026-11-13 (two fresh reviewers, 57 findings fixed or listed, design §6.4; every recipe but the two full starts recorded again, all as kept; CLT-Q100 to CLT-Q118; decisions 19 to 22; M2 refined) |

**M1's review list** (the agent's calls, *provisional*; rewritten at T3 after the fresh review so
that each item can be decided from its text; **accepted by the user, 2026-11-13**, decision 22):

1. Not built (T1a1, design §2.10): the CD status, its notices and the menus without Single,
   Campaign and Tutorial (the client has no CD; no installation of the user shows them); the free
   disk space check (GENRLTXT 708 below 5 MB, the menu then ends); a DirectPlay lobby's start; the
   single instance (a second client may start); F4's window mode (E29). A player sees none of them
   on a working installation.
2. T1a2 (design §2.10): the high scores in the client's own file, never the installation's
   `HiScore.dat` (not imported: the original's scores do not show), the defaults read from
   `CampHigh.txt`; **the player's name a client setting** (the original's registry value `Network
   Default Name`), empty by default, at most 21 characters (the hot seat's edits; the high score's
   entry takes 40): CLT-Q100 takes it for a single scenario's player, the colour's name when it is
   empty (without the setting, the colour's name always). The leftover `RMT*SC.BIN`'s deletion not
   built (the client leaves no such file).
3. T1b1 (design §3.10): not built: the scenario screen's network paths (the host's relays, a guest's
   wait, the chat: network play is E28's, decision 10); the busy cursor's helper thread (the client
   draws the same busy cursor from its own loop); the edition's format check (one edition,
   Complete, so every listed map is the edition's). The original's `.GM?` saves not listed
   (decision 8: a player's saves from the original do not show; the client lists its own records);
   the autosave keeps the original's name, `AUTOSAVE`, as its record's file name.
4. T1b2 (design §3.10): the advanced options' network paths and the random map's generator not
   built; the bonus, the handicap and the turn's duration drawn and chosen with their effects
   stubbed (a `CLT-STUB` each at M3); the hot seat's swap of CLT-Q94 in its detail (a taker without
   a colour, the computer after the last player) provisional until M3 builds it.
5. T1b3a (design §4.7): the system options' settings in the client's `settings.toml` beside the
   combat options' (one set: the volumes and Animate SpellBook shared by both dialogs, as in the
   original's registry), written whole at the close when anything changed. **Autosave:** the
   original has no item for it (its registry value alone); kept on, with no item (else: off; or an
   item in the client's own settings later, E29). The network paths and the tutorial's disabled
   boxes not built; the step sounds' reload and the second hero lift not copied (nothing visible).
6. T1b3b (design §5.8): the scores in the client's own file; GENRLTXT 116's unread text, the cheat
   flag, the typed codes and their "Cheater" land, the victory codes 11 and 12 (no map) and the
   map's animations under the score screen not built (nothing a player sees); the network's texts
   and messages (0x3FB, 0x3FC, 0x436) not built.
7. T2 (design §6, the runbook's "The shell's screens"): **the method**: the recipes on a clock
   frozen from the game's first read, each recorded twice, their digests kept per group
   (`clients/capture/shell/kept/`), the shots only in a sandbox (a session records them again:
   T3's runs gave the kept digests back, every shot); the ends reached by writing the game's memory
   (`poke`), the boxes and screens after it the game's own.
8. T2: **TCP/IP's stage 2 shots** show the sandbox's address, so their digests are the machine's:
   (a) accept (a `CHANGED` there expected and listed); (b) mask the address's box in their digests
   when M2's comparison is built (T4); (c) drop those shots. The agent's call: (a) until M2 T4,
   then (b).
9. T2: **`start-smacker`'s second run** shows its frames 10 ms earlier from `H3Intro`'s first frame
   (the same frames in the same order): (a) accept, both times kept; (b) record it again at 1 ms
   steps (about an hour more, a slower recipe). The agent's call: (a).
10. T3 (design §6.4): **no sound recorded**: the shell's recipes run without a sound driver
    (`Sound Volume` 0); the screens' sound sequences and the waits a real driver makes are recorded
    by the task that builds each screen, after h3shell gains h3drive's `sound` (M2 T4); else: all
    groups' sound recorded now, a harness task before M2's screens.
11. T3 (design §5.8, §6.4): **the boxes in play** (§5.1's eliminations, §5.2's conditions' texts)
    and the hand-over at a scenario's end are drawn over the map client's screen: which lane draws
    them is settled with the map-client lane at M4's T0.
12. T3 (design §6.4): the readings and recordings M2 to M4 still need (the fades, the edit field,
    the names' length, play's requests, the lost screen's first frame, `difficulty_names`, the
    High Scores' creatures, the score's boundaries, the states not reached) are each task's, as
    §6.4 lists them, not a reading task of their own.

## M2 (moved 2026-11-17, M2 T8)

Moved out of `E27-game-shell.md` on 2026-11-17 (M2 T8, M2's closure), verbatim: milestone M2's
task list and its review list, accepted by the user at T8 with the fresh reviewers' changes
(decisions 42, 43): items 2, 10, 15, 23, 39, 43, 57, 60 and 65 changed (fixed at T8, the log's
"M2 T8"), the rest kept, the stale wording corrected in place before the move.

### M2 — the start and the menus (refined 2026-11-13, M2 T0 at M1 T3)

Decisions 20 to 22 bind it: the dialogs' input shared with the battle's (20); the shell's code as
the battle's, `h3-smacker`, the clips' sound exact against the DLLs (21); the menus' buttons
redrawn whole, Enter pressing the names' OK (22). Each screen is exact against its group's shots,
recorded again in the sandbox (`h3shell.py run`), with the sound sequences its task records
(design §6.4). The loading bar is no part of the start (design §2.1): M3's begin builds it.

| Task | Scope | Status |
|---|---|---|
| T1 | The Smacker decoder: `h3-smacker` (decision 5), FFmpeg 6.1.1's `smacker.c` video ported (integer only), the `video` command reading `.smk`; checked frame for frame against `SMACKW32.DLL` under Wine (`smacker-check.sh`, as `bink-check.sh`) on the shell's seven Smacker clips and synthetic samples | **done** 2026-11-13 (decisions 23, 24; CLT-Q119): `h3-smacker` (`Clip`, `Reader`, `Decoder`, `Frame::written`), `video --smacker`, `smackprobe.exe`, `smacker-check.sh`; the shell's eight clips, AB's `Credits.smk` and the samples the DLL's byte for byte, 8-bit and 5-6-5; log "M2 T1", design §7 |
| T2 | The clips' sound (CLT-Q104): Bink's audio in `h3-bink`, Smacker's in `h3-smacker`, the floating point emulated as `h3-bink`'s inverse DCT; checked sample for sample against the DLLs under Wine where the harness reaches them (else against FFmpeg's, a `CLT-Q`); the samples into the window's audio | **done** 2026-11-14 (decisions 25 to 27; CLT-Q120, CLT-Q121): `h3_smacker::sound`, `h3_bink::audio` (Ooura's FFT, `fft`; `trig`), `h3_view::clip_sound`, `HostSound::play_clip`, `video` writing each clip's sound and `--play`; a stand-in Miles, `smackprobe audio`, `binkprobe sound`; every track the DLLs' byte for byte; log "M2 T2", design §8 |
| T2b | The shell's Bink clips' video as `BINKW32.DLL`'s (found at T2, design §8.4): `h3-bink`'s frames of `NWCLOGO`, `H3INTRO`, `LOSEGAME` and `H3X1intr` differ from the DLL's in the chroma (at most 3 levels at the first differences) while the battle's clips and the samples match; find the cause (a block type, a coding path or the DCT on these clips), fix it in `h3-bink`, every frame of the shell's Bink clips exact in `bink-check.sh` | **done** 2026-11-14 (decision 28; CLT-Q122): the decoding was right; the DLL's `BinkCopyToBuffer` copies only the cells its change mask marks, the chroma's misfiled: `h3_bink::Target`, `Decoder`'s mask, the samples' still cells, `Reading::Original` copied; every frame of the fourteen game clips and the samples the DLL's; log "M2 T2b", design §9 |
| T3a | The shell's frame (CLT-Q103, decision 29): the screens' state machine and the menu loop's requests (design §2.2) in `h3-view`, the `h3-view shell` command with a headless driver (a text client first, E17's pattern); the dialogs' input (a DEF button's own loop, a box's and a bar's press and release, the right press's help) moved from `h3_view::options` into `h3-ui`, the combat options on it unchanged (decision 20) | **done** 2026-11-14: `h3_ui::input` (`Input`, `Held`, `Did`), `h3_view::options` on it (its tests unchanged); `h3_view::shell` (`Shell`, `Screen`, `Ended`, `Request`, `Choice`, `Kind`, `PlayEnd`; the switches of §2.2 to §2.4, §4.3, §5.3), `shell::text` (the words), `h3-view shell [--script] [--no-intro]`; log "M2 T3a" |
| T3b | Start-up loading by the LODs' tables (CLT-Q2, decision 29): the archive set read by the tables at start and a batch's entries by their ranges (`h3_formats::lod::LodTable`), across `h3-battle-client`'s readers (`render`, `battle`, `sequences`, `text`, `gate`), `h3-view gate` measuring it (`lanes/client/NOTES.md`, "Assets and archives"); the four LODs staged | **done** 2026-11-14: `h3_battle_client::lods` (`Lod`, `Reader`, `Lods`: the tables from the heads, an entry by its range, a batch archive by archive in the ranges' order), every LOD reader of the crate on it; `h3-view gate`: the start 1.3 ms for the tables alone (1 250 KiB; 145 ms for the 212 MiB read whole before), a battle still's peak memory 243 → 28 MiB; log "M2 T3b" |
| T4 | The comparison: `h3shell.py drawn` (the shell plays a recipe's inputs at its times; its frames compared with the original's shots, as `h3drive.py drawn`); h3shell's sound (h3drive's `sound`); TCP/IP's address masked in its digests (review item 8); the main menu's first shot exact | **done** 2026-11-14 (decision 30): `h3_view::shell::replay` (a recipe's steps on the shell's own clock; `Stop`), `shell::look` and `clients/layouts/shell.toml` (the main menu at rest), `Built`; `h3-view shell --steps --frames` and `--window`; `h3shell.py drawn` (`exact` against the kept lines, `shell/drawn.txt`), `sound`, `mask`; `start-plain`'s and `menu-main`'s first shots exact; `menu-sound` recorded, `mp-tcp` again masked; log "M2 T4" |
| T5a | The start's pictures (design §2.1, decision 31): the clips in order, `H3Intro` framed in `introrim.pcx`, skipping, `Show Intro`, Video Quality's Smacker copies (CLT-Q96); what T2 left unsettled (§6.3: `NWCLogo`'s placement, the end-of-clip call, the screens between the clips) read; exact against `start`; every pixel of a Smacker clip through its palette (decision 24), every Bink clip's frame whole (decision 28; the comparisons through `h3_bink::Target`, what the game's buffer holds before a clip read, design §9) | **done** 2026-11-14 (decision 32; CLT-Q123, CLT-Q124): `h3_view::shell::start` (`Start`, `Picture`, `smack_wait`, `shown_union`), `h3_bink::rects` (`BinkGetRects`) and `copies`, the replay's start, `h3-view shell --video-quality`, `Videos`' shell stand-in; 11 of the `start` group's 12 lines exact (`start-bink`'s 2 519 frames among them), `start-smacker`'s clip 23 frames short of it (T5a2); log "M2 T5a", design §10 |
| T5a2 | The Smacker clips' rectangles (decision 32; design §10): `SMACKW32.DLL`'s `SmackToBufferRect` read (its list, 0x10007410, 0x10007680, the iterator 0x10012760 and the state `SmackDoFrame` fills) and ported into `h3-smacker`, the game's union over them for the comparisons (`shown_union`); `start-smacker`'s clip exact (its 23 frames of `H3INTRO.SMK`); checked against the DLL where the probe reaches it (`smackprobe`) | **done** 2026-11-15: `h3_smacker::Rects` (`SmackToBufferRect`, its filler, list and iterator) and `Frame::spans` (the decoder's map), as the DLL's on every call of every frame (`smackprobe rects`, `smacker-check.sh`); `Picture` shows their union under `Bugs::Original`; `drawn --group start` 12 of 12 exact; log "M2 T5a2", design §10 |
| T5b1 | The start's sound without the game's run (decisions 31, 33): the readings (the 3DO logo's sound path and volume, `game_samples_load`, a Smacker clip's end, the frames with sound), a stand-in DirectSound in the probes, the client's pacing with sound checked against the DLL; the clips' sound at the effects setting through `HostSound::play_clip` in the window | **done** 2026-11-15 (decision 34; CLT-Q125): `h3_view::shell::start::SmackSound`, `Start::with_sound`, `Op::Sound`, `Quiet`, `Closed`, `Replay::op_times`; `clip_sound::volume` the DirectSound path's; `h3-view shell --effects` and the window's sound; `smackprobe wait`, `capture/vsound.h`, `smacker-check.sh`'s `wait` lines: the six game clips with a track as the DLL's at 1, 5, 7, 10 and 16 ms steps; `game_init` read; log "M2 T5b1", design §11 |
| T5b2 | The start's sound on the game's run (decision 33; design §11.7): the stand-in DirectSound in `xdd.dll` for `SMACKW32` (its `timeSetEvent` and Miles' timer kept from firing), Bink's Miles sample calls on the harness's clock, each clip sound's Play, stop and volume logged; `binkprobe` on the same Miles stand-in; the `start` group's sound recipes recorded and compared (`drawn`: the replay's `sound`, `quiet` and `closed` lines; the frames exact) | **done** 2026-11-15: `xdd.dll`'s 7. (`clock/clipsound`, the ack's fields 14 and 15), `binkprobe start` and the stand-in Miles' `MssMinimum`, `MssHold`, `MssLoads`; `h3shell.py`'s voices, the replay's volume and `closed` lines; Bink's sound from Miles' first buffer read (its first frame), `bink-check.sh`'s `start` lines; four sound recipes recorded, `drawn --group start` 10 recipes, 30 lines exact; log "M2 T5b2", design §12 |
| T6a | The main menu and Quit's question (§2.3, §2.5; decision 35): hover, press, release off, the help popups, hotkeys, `button.wav`, `MAINMENU.MP3`; exact against `menu-main`, `menu-quit` and `menu-sound` up to New Game's menu, its sample compared | **done** 2026-11-15 (decision 36; CLT-Q126): `h3_view::shell::menu` (`MainMenu`, `Boxes`, `Did`), `shell::keys` (the table `[shell]`), `shell::samples` (category 3's handles as the harness numbers them); the replay's main menu and `with_sound`, `look` with the menu's state; the window's mouse, hotkeys, samples and music; `h3shell.py drawn` compares the samples; `menu-main` 26 of 26, `menu-quit` 7 of 7, `menu-sound`'s shot and `sound1` exact; log "M2 T6a", design §13 |
| T6b1 | New Game's and Load Game's menus (§2.4; decision 37): their hover, press, release off, popups, hotkeys and Back, the buttons redrawn whole (CLT-Q118); exact against `menu-new`, `menu-load` and `menu-sound` whole (`sound2`) | **done** 2026-11-15: `h3_view::shell::menu::Menu` for both kinds (`Kind`, `Menus`, `Stale`, `outside`; `MainMenu` gone), the keys' `Command::Choice` and `Context::GameType`, `look::MenuLayout` (`redrawn`, `titles`, `dialog_for`) and `Look`'s `stale` and `over`; the replay and the window on whichever menu shows; `menu-new` 27 of 27, `menu-load` 27 of 27, `menu-sound` 5 of 5 exact at the first run; log "M2 T6b1", design §14 |
| T6b2 | The stubs (decision 37): New Game's Campaign and Tutorial (decisions 7, 9), the main menu's High Scores and Credits until M4, each a message box in the client's own words, back to its menu; the client's language pack (`clients/text/en.json`, E17 design §9.2) and its loading | **done** 2026-11-16: `Built::Stub`; `shell::menu`'s `STUBS`, `Menu::screen`, the notice over the menu (`Menus::notices`, opened by the stub's screen), its OK the screen's end; the replay stops at a stub; `clients/text/en.json` (`shell.stub.*`), `text::own_pack` (`OWN_PACK`, `Pack::lacks`), the catalogue's order (the player's, the client's, the original's) in `log::catalogue` and `h3-view text`, the gate's check; every recipe as recorded, the four notices checked in the window; log "M2 T6b2", design §15 |
| T7 | Multiplayer's first stage (decision 10's stub, CLT-Q101) and the hot seat's names (§2.6, §2.7: the edit field read first, two 21-letter names recorded, Enter pressing OK, CLT-Q107), Load Game's multiplayer; the scenario screen a stub (M3); exact against `multiplayer` | **done** 2026-11-16 (decisions 38 to 40; CLT-Q127, CLT-Q128; CLT-STUB-6): `h3_ui::edit` (the edit's keys by scan code through the original's US table), `Draw::Edit`, `Draw::Fill`, `h3_render::text::draw_text_caret`, `h3_sdl::Window::scans`; `h3_view::shell::multiplayer` (`Multiplayer`, `HotSeat`, `Texts`), `menu::Front`, `menu::Hovers` (decision 40: the original's profile only), the scenario screen's stub, `Stop::Stub`; `edit-keys` and `hotseat-long` recorded (20 letters a name, never joined); the `multiplayer` group's 113 drawn shots exact; log "M2 T7", design §16 |
| T7b | The edits' typing as the keyboard prints (decision 39, CLT-Q127): SDL's text input in the window (`h3_sdl`: started while an edit has the focus, its text events), the characters kept to the font's code page; the edits' keys (Home, End, Left, Right, Delete, BackSpace; the hot seat's Tab, Shift and Tab, Up, Down, Enter) as commands of the shell's key table (Shift chords in `h3_ui::keys`: a `Shift+` chord now parses, a change for the map's table, its inbox told; the window's keys for Tab, BackSpace, Delete and the Shifts); the replay typing characters in the client's profile, the original's scan codes in its own; `drawn` as recorded, the window checked with a layout other than the US one | **done** 2026-11-16: `h3_ui::edit` (`Caret`, `Edit::caret_key`, `Edit::typed`, `typable`: Windows-1252's printable characters but the braces, counted in characters), `h3_ui::keys` (`Chord::shift`, `Shift+`, `Keys::chord_command`, `SHIFT`); `shell::keys` (`Context::Edit`, `Command::Edit`, `Command::Ring`, `command_for`, `shifted`), `Multiplayer::typing`, `contexts`, `typed`, `Front`'s, the replay's typed characters; `h3_sdl` (`Window::set_text_input`, `Window::typed`, `Key::Tab`, `BackSpace`, `Delete`, `LeftShift`, `RightShift`), the shell window's text input; `drawn` as recorded; the window typed under a German layout; log "M2 T7b", design §17 |
| T8 | M2's closure: a fresh reviewer, the review list, M3's refinement (M3 T0: the loading bar, the scenario list's maps, decision 8; §6.4's recipes for M3) | **done** 2026-11-17 (decisions 41 to 44; CLT-Q129 to CLT-Q136): two fresh reviewers over the 71 items (62 kept, 9 changed, stale wording corrected), their 17 findings fixed (part A: `Frame::copy_16`, `start::key_skips`, `message::Open` on `h3_ui::input`, `smack_wait`'s profile, `Start::keeps_input`; part B: the shell window's key file and music, `KeyScan` without `code`, the replay under the network notice, `Command::asked_together`, `Look::over`, `Did`'s constructors, the glyphs measured), 88 of the 91 recipes played again on the new `xdd.dll` as kept (`start-bink` in one of its two runs, the two full Smacker starts not played), `drawn` 91 recipes all exact; M3 refined (its table below); log "M2 T8" |

**M2's review list** (the agent's calls, *provisional*, for T8): (1) `h3-smacker`'s shape (T1):
the frames read in order by a `Reader` (the palette is cumulative), a frame's written blocks in
`Frame::written`, the trees walked bit by bit (H3INTRO's 2 426 frames in 4 s in release); (2) the
DLL's 16-bit copy kept in `h3_smacker::check` (`original_16`, the comparisons' only, decision 24)
rather than in `h3-view`; (3) the `video --smacker` outputs `<stem>.pal8` (indices, then the
palette) and `<stem>.565`; (4) the samples left within what the DLL reads as FFmpeg does (both
byte trees, no key frame mark: design §7.3), `MAX_WIDTH` × `MAX_HEIGHT` 800 × 600 as `h3-bink`'s. T2: (5) the
stand-in Miles (`capture/mss32.c`) answering preference 15 with 1, the double buffers' path; (6)
Bink's sound checked through the DLL's decoder (`binkprobe sound`), not its playback; (7) a clip's
whole track handed to the host at once (`HostSound::play_clip`), the DLLs' rings not modelled; (8)
an 8-bit Bink track's samples given with the low byte 0 (`ClipSound::bink`); (9) `h3_bink::fft`'s
functions generated from the DLL's reading (kept as generated: the DLL's order of operations).
T3a: (10) `h3_ui::input`'s shape: an `Input` beside the dialog's `Shown` (passed in with its
`Dialog`), the dialog's own effects left to it (`Did::pressed` names a picture's press for its
sample, `Did::clicked` the click; a button drawn up before its click is reported);
`h3_view::message::Open` and `stats::Open` keep their own loops (buttons and keys only) until a
task touches them; (11) the shell's screens one enum, its endings one enum checked against the
screen (`Refused`, the shell unchanged), the original's ids the discriminants of `Request` and
`Choice`; the lost and won screens and the High Scores after a won one in the frame; play's
request of High Scores or Credits refused (no writer of them); `Show Intro` the only start
setting; (12) the driver's words and the screens' names (`shell::text`), a script's refused word
exit 1, each screen naming the task that builds it. T3b: (13) the LOD set's shape
(`h3_battle_client::lods`): paths and tables held, no file handle kept (a file opened per lookup
and per archive of a batch, as `videos::Videos`); each head read up to `lod::MAX_TABLE_BYTES`
(312 KiB an archive, as `h3-formats` advises) rather than the used table alone; an asset a
checkpoint's batch lacks still loaded as it is drawn (`Battle::compose`, the cursors' DEFs), now a
read of its range; `sprite` needs all four archives; (14) `h3_assets::archive::inventory` takes a
`LodTable` (the common crate's one caller the gate). T4: (15) the replay's shape
(`h3_view::shell::replay`): the harness's step words read in Rust, the masks left to Python; the
probes' names mapped to the shell's screens (`replay::shown`), a name it lacks, a shot, a press,
a release or a key on a screen not `Built::Whole` (a stub's too since T6b2; `Built::AtRest` gone
at T6a, item 41) and the harness's own steps stop the replay (no shot drawn from a screen the
recipe did not reach); (16) the shell's layout
(`clients/layouts/shell.toml`): each built screen its background copied whole and an `h3_ui`
dialog, the cursor `crdeflt.def`'s frame 0 with its hot spot at the corner; (17) `drawn`'s two
comparisons: `exact` against the original's kept line (pixels and time), regressions against
the viewer's own record `shell/drawn.txt` (`CHANGED`, `new`, `GONE` fail), frames as raw
`.565`; (18) the window: SDL's hardware cursor when it makes one, the screens not built black,
the words from standard input, no key of its own; (19) TCP/IP's mask (180, 96) to (620, 124),
the dialog's width; (20) a sound recipe's samples kept as lines (`sound<k> t<ms> ch<c>
<length>ms x<loops>`), their names unknown (`xdd.dll` logs none). T5a: (21) the start's shape
(`h3_view::shell::start`): a timing (`Start`: the game's readings of its clock give `Op`s) and a
picture (`Picture`: the back buffer and the screen, the decoders streamed, `Source` borrowing the
caller's parsed clips), the replay keeping the ops' log for its caller (`Replay::ops`); (22) the
start's clips read from the video archives and `introrim.pcx` from the LODs at the command's
start, a clip missing or unreadable ending the sequence where it would play, as the original's;
`Videos` taking `shell-videos.vid` after `battle-videos.vid` (no `VIDEO.VID`); (23) the window's
start on `win.ticks_ns()` from the window's opening, a key, a left or a right press skipping
(the right one `h3_sdl`'s `Key::RightButton`; F4 too, unlike the original and the replay: T8's
review); (24) `--video-quality high|low` for the setting Bink Video, `drawn`
passing `low` for a recipe's `Bink Video = 0`; (25) a release with nothing held passes on the main
menu (`start-skip-right`'s right release; at rest until T6a, its menu's input since); (26) DirectDraw's stretch of
`NWCLogo` as Wine's nearest pixel in 16.16 fixed point (the captures' only reference). T5a2:
(27) `h3_smacker::Rects` the handle's fields as the DLL keeps them, one call a `next`, the
decoder's map in `Frame::spans` (kept from frame to frame); only the game's buffer types (not 1
or 2) and no interlaced or doubled clip ported; the DLL's faulting third join stopped instead;
(28) `smacker-check.sh`'s rectangles at two places, (0, 0) and (83, 187), compared line by line
(`<stem>.rects`, `<stem>.shifted.rects`, `smackprobe rects`' text); (29) `Picture` keeping a
`Rects` for each part (a Bink clip's unused). T5b1: (30) `SmackSound` the DLL's service, position
and wait on an ideal device (the cursor moves with the clock, no lead, whole samples; the write
cursor the play cursor), the ring, its refills and its underrun not modelled (no game clip runs
the buffer dry; the samples' wait lines left uncompared); (31) the probe's stand-in DirectSound
(`vsound.h`) given straight to `SmackSoundUseDirectSound`, not through a Miles stand-in, its sound
timer made and never fired; (32) a Bink clip's sound from its first frame (read at T5b2: Miles'
first buffer loads there, item 37); (33) `--effects` (the window's 5, the replay's 0), the window's tracks decoded on
threads at its start and taken at each clip's `Op::Sound`; with no sound device the clips play
silent and their Smacker frames keep `SmackWait`'s clock (the game opens no track without a
driver). T5b2: (34) `xdd.dll`'s Smacker device the probe's (`vsound.h`, an ideal device), handed
straight to `SmackSoundUseDirectSound` in place of `SmackSoundUseMSS`, so the DLL never loads
Miles' functions (its timer `timeSetEvent`'s, never fired; no `AIL_lock` around its calls: the
main thread alone makes them); (35) Bink's Miles sample on the clock as two buffers played back
to back from the first load (no device latency, no underrun's silence), the real Miles never
given a buffer; (36) a clip's sound compared as its voice (the codec, its start and end, its
volume), not its bytes (the tracks are the DLLs' since T2, the Smacker device's cursor since
T5b1); (37) Bink's first load in the first frame checked against the harness's Miles buffer
size alone (36 864 bytes), the client keeping the first frame. T6a: (38) `MainMenu`'s shape
(`h3_view::shell::menu`; `Menu` since T6b1, item 45): the boxes laid out by the caller once
(`Boxes`: their texts fixed at the start), what is open over the menu one enum (none, a help
popup, the question; a stub's notice since T6b2), `Did`'s three
fields (drawn again, the sample, the end); the hover taken again at a hold's end and at the
question's close (recorded, not read); a left press or release closing a help popup without
reaching the menu; (39) the shell's key table `[shell]` (`h3_ui::keys::VIEWERS` gains it): the
main menu's hotkeys and the box's OK and Cancel, no window keys of its own yet (their Escape is
Quit's here); the window takes the defaults alone, no user's key file read (`Keys::original`;
T8's review); (40) `samples::Samples`: category 3's eight handles, the next in turn's start and
step *inferred*, the effects' stop by a menu's music not modelled (a request for the track
playing is dropped), the press sample's length given by the adapter (`Replay::with_sound`); (41)
the replay's main menu (`Menus` and a `Front` since T6b1, T7) kept for the run and opened anew
each time it shows; `Built::AtRest` and
`Stop::AtRest` gone (a screen not built takes the pointer's moves only); (42) the shell's layout
gains `player_palette` and `[message]` (the battle's literals), the boxes framed in red
(`menu::BOX_PLAYER`); (43) the window: `MAINMENU.MP3` decoded on a thread, asked for each time the
main menu shows (each menu since T6b1, item 50), at the first run's music setting (no `--music` flag); each press's sample on a
stream of its own, removed once played; the host's sound opened whenever the effects are above
0 (with the intro only before); the hardware cursor hidden under a help popup; (44) `drawn`
compares a sound recipe's samples (`sound<k>`) with the viewer's `sample` lines. T6b1: (45) one
`Menu` for the main menu and the game type menus (`menu::Kind`; `Menus` the three as they open,
by screen; the stubs' notices and the Multiplayer dialog too since T6b2, T7), `Did::ended` the shell's `Ended`, `Boxes::question` an option (a main menu without it
quits at once, as a lobby's start); (46) the hover by `Dialog::item_at` (the title picture an item
too, as `dialog_item_id_at`), the five buttons' hover cleared by the kind's list; (47) CLT-Q118's
rows as layers: each button's state at its last whole show kept, the rows outside the layout's
`redrawn` rectangles drawn from it over the background by the adapter (`Look::stale`, between the
dialog and the box, `Look::over`), the button's box its layout rectangle; (48) the layout's
`[game_type]` (its items in the creation order, `redrawn`, `titles` by game; the main menu's
`redrawn` too), `MenuLayout::dialog_for` setting the title; (49) the keys' `Command::Choice`
(`single`, `multiplayer`, `campaign`, `tutorial`, `back` in `[shell]`) in `Context::GameType`;
(50) the window opens a menu at each screen change (a word or a menu's end) and asks for
"MainMenu" at each, the host dropping a request for the track playing. T6b2: (51) the stubs as
screens of their own (`Built::Stub`), each the menu it was chosen from opened anew under its
notice (`Menu::screen`, the box `Over::Notice`, `STUBS`, `Menus::notices`), not a box the menu
opens over itself (the shell's frame keeps the original's switches; the hover under the notice
lost); (52) the replay stops at a stub as at a screen not built (no menu opened on it); (53) the
notices' words (a title in the highlight braces, one sentence) and their keys by the driver's
screen names (`shell.stub.<screen>`); (54) the client's own pack beside the key catalogue
(`text::OWN_PACK`, English only), every key without an original form required in it
(`Pack::lacks`: `<key>` or a plural key's `<key>_other`), a fault an error at a client's start
and in the gate; (55) no player's pack in the windows yet (only `h3-view text --pack`). T7: (56) the
edit field in `h3-ui` (`h3_ui::edit`: `Edit`, its keys by scan code through the original's US
table, `scan_of` its inverse for the harness's typing), drawn as `Draw::Edit` over the dialog's
label of its box (`Edit::place`), not an item kind of its own (`Item` is matched whole in the map
client's crate); (57) the window's keys as the original reads them a side channel of
`h3_sdl::Window` (`scans`, one an event of a wait; `KeyScan`, `set1`), not a field of
`Event::Key` (matched whole in the map client's window; since T7b the window, always the
client's profile, reads only its Shift: T8's review); (58) the status lines' fill a
`Draw::Fill` before their label; (59) `menu::Front` (a menu or the Multiplayer dialog) the one
thing the replay and the window give the inputs to; the dialog holding the game type menu as it
ended (`Multiplayer::under`), the hot seat a part of it, the probe `hotseat_names` by it; (60) the
network modes' notice and the scenario screen's stub in the client's words
(`shell.stub.network`, `shell.stub.scenario`), the replay stopping under the notice
(`Stop::Stub`), the scenario's stub over the game type menu it is reached from (six `STUBS`, one
key); (61) the hot seat's names kept in the dialog after its OK (`Multiplayer::names`) for M3; the
dialog's name not kept as a setting (no `Network Default Name` yet), empty at each opening; (62)
the Multiplayer dialog's shadow in its layout (recorded; its constructor's flags are 0, how it
comes not read); (63) the hover taken again after a hold's end in both dialogs (recorded, as the
menus'); Enter with OK disabled moving on as the original's (decision 22 names an enabled OK);
(64) the menus' last items carried from menu to menu (`Hovers`), read by the original's profile
alone (decision 40); (65) the edits' own keys in a context of their own (`Context::Edit`, asked
before the dialog's: `Front::contexts`, `keys::command_for`), named `edit-*`, the ring
`hot-seat-next` and `hot-seat-previous` (T7b); (66) a Shift chord bound nowhere gives the key
alone (Shift and a hotkey still press its button); Shift chords in `h3_ui::keys` with `Shift+`
after `Ctrl+`, the chord parser's error text unchanged (the map client's tests read it); the
battle's and the map's windows read no Shift, so a `Shift+` chord in their tables parses but never
matches (the map-client lane's inbox told); (67)
`hot-seat-ok` with OK disabled moves on, whatever key it is bound to; (68) the typed text kept to
Windows-1252's printable characters but the braces, the text, caret and room counted in
characters; (69) a character's key down still reaching the key table while an edit types; (70)
the window's text beside its events (`Window::typed`, each character with the number of events
before it) rather than an `Event` of its own (the map client matches `Event` exhaustively), a
repeat's text left out with its key down; (71) the keypad's navigation keys unbound.

## M3 (moved 2026-11-19, M3 T7)

Moved out of `E27-game-shell.md` on 2026-11-19 (M3 T7, M3's closure), verbatim: milestone M3's
task list and its review list, accepted by the user at T7 with the fresh reviewers' changes
(decisions 67, 68): items 1, 4 (into 12), 9, 13, 16, 20, 21 and 22 reworded in place before the
move, items 23 and 24 and the "Not built" note added (fixed at T7, the log's "M3 T7", design §33),
the rest kept.

### M3 — a game's setup (refined 2026-11-16, M3 T0 at M2 T8)

Decisions 4, 6 and 44 bind it: the scenario screen fills the engine's `GameSetup` through the
engine's own functions (4); what the engine lacks is drawn and chosen, its effect a `CLT-STUB`
(6); every shipped map listed, each read whole, Begin's hand-over a notice until E24 M5, Options
M4's (44). Each screen is exact against its group's shots (`scenario`, `advanced`; recorded again
at M2 T8), with the sound sequences its task records; each of design §6.4's recipe fixes is
recorded by the task that builds its screen (`h3shell.py run --only <id> --record`). The
catalogue: design §3; the shell's frame, menus, edits and the hot seat's names: M2's
(`E27-archive.md`).

| Task | Scope | Status |
|---|---|---|
| T1a | The scenario screen's frame and its information panel (§3.1, §3.2, §3.5's drawing, §3.8; decision 45): the new-game mode of a single scenario, the list hidden; both backgrounds; the kept map's name, description, victory and loss, the flags, the size, the map's difficulty and the rating; the panel buttons (caption buttons), Begin and Back, their press, hold and popups; Back and Escape; the maps read whole; exact against `scn-new` but `list-shown`; M2's leftover (found met: `Key::Other`) | **done** 2026-11-17: `h3_view::shell::scenario` (`Scenario`, `Entry`, `Texts`, `sort`), `Front::Scenario`, `Menus::scenario`, `menu::Arrow` (CLT-Q137 (b), decision 46: the original's arrow for the comparisons only), `look::ScenarioLayout`, the replay's `with_backgrounds` (a recipe's `backgrounds`); `h3_ui::ui::Caption`; `h3-battle-client`'s `maps` and the shell's `--backgrounds`; the layout's `[scenario]`, `[adventure_cursor]`; the keys `shell.scenario.*`; `scn-new` 30 of 31 exact; log "M3 T1a", design §18 |
| T1b1 | The list (§3.3, §3.4; decision 47): its panel and the toggle (128), the rows and columns, the sort, the size filters, the list's keys and scroll bar, a row's press and double press; exact against `scn-new`'s `list-shown`, `scn-list-keys`, `scn-sort`, `scn-filter` (§6.4: `up-past-top` with Page Up first) | **done** 2026-11-17: `h3_ui::scrollbar` (`H3DlgScrollbar` read whole); the screen's list (`ListLook`, `sort_by`, `list_names`, `Scenario::clock`, `Front::clock`), the keys `Command::List`, the replay's Prior and Next, the viewer's `--maps`; CLT-Q138 (b), decision 48 (the original's partial redraw, for the comparisons); `scn-list-keys` recorded again; 59 of 67 exact, the 8 others the ties' order (decision 12); log "M3 T1b1", design §19 |
| T1b2 | The list's right press (§3.8; decision 47): the popups on the columns, the filters, the bar, a row (nothing), the labels and the texts, the flags' strip's teams dialog (387, 0x576540); GENRLTXT 503 in a shot (design §19.6); exact against `scn-right` | **done** 2026-11-17 (decision 49: whole): `HELPED` (the labels, the filters, the columns, the bar `BAR`), the teams' dialog (`TEAMS`, `TeamsLook`, `Teams`, the layout's `[scenario.teams]`, `h3_view::message::frame` public); `scn-right` 30 of 30 exact; GENRLTXT 503 found a network game's alone (design §20.3: to `CLT-STUB-6`, no shot); log "M3 T1b2", design §20 |
| T2a | The difficulty (§3.5; decision 50): the presses (107 to 111) and the rating, the opening's difficulty, the victory's text of goals 0, 4, 5 and 10; exact against `scn-difficulty` (`reopened` added), `scn-info` | **done** 2026-11-17: `OPENING_DIFFICULTY` (Normal at each opening: the record's +0x33C), `choose`, `maps::STANDARD_ALWAYS` (`victory_standard_set` 0x4BF780); `scn-difficulty` 9 of 9, `scn-info` 21 of 21 exact; log "M3 T2a, T2b", design §21.1 |
| T2b | The empty list and Begin's messages (§3.5, §3.6; decision 50): the empty list's panel, its teams' dialog, a difficulty's press over it, GENRLTXT 530; exact against `scn-begin-none` (its strip and a press added), `scn-begin-filter` up to its load, `scn-empty-filter` (new) | **done** 2026-11-17 (CLT-Q139 (b), decision 51): `show_empty`, `begin`, `Over::Notice` (the box's default arrow), `Texts::no_maps`, the key `shell.scenario.no-maps`; `scn-begin-none` 7 of 7, `scn-begin-filter` 6 of 6 up to its load, `scn-empty-filter` 5 of 5 exact; log "M3 T2a, T2b", design §21.2, §21.3 |
| T2c | The description's scroll bar (§3.5; design §18.1, §21.5; decision 50): `H3DlgScrollableText`'s path for a text longer than its box (0x5BA19E) read and built; no shipped map reaches it, so a map of the harness's own with a longer description (made from a shipped one) and a recipe of it; exact against that recipe | **done** 2026-11-17: `scenario::description` (`Description`, `DescriptionLook`, `[scenario.description]`), `h3_render::text::split_lines` (0x4B5B90), `h3_ui::scrollbar`'s keys (0x596230), `Scroll::Left`/`Right`; the kept map carried (`Menus::front`); the harness's `made` maps; `scn-long-text` 36 of 36 exact; CLT-Q140 asked; log "M3 T2c", design §22 |
| T3a | The advanced options' panel and rows, the town's and the bonus's arrows and popups (§3.12 to §3.15; decision 53: T3 cut in three by recipe): the panel, the headers, the duration's text and bar drawn; a row per colour that plays; the records (`GameSetup`'s choices at T6: `PlayerStart.choice`), the bonus a `CLT-STUB`; exact against `adv-single-town` | **done** 2026-11-18: `scenario::advanced` (`Advanced`, `AdvancedLook`, `AdvancedTexts`, `Record`, `Bonus`), `Scenario::records`, the layout's `[scenario.advanced]`, the seats' factions and flags, `h3_ui::scrollbar`'s horizontal draw, `CLT-STUB-9`; CLT-Q140 (b) built (decision 52); `adv-single-town` 27 of 27 exact, `adv-single-hero` and `adv-single-maps` exact but the hero's box; log "M3 T3a", design §23 |
| T3b1 | The hero's arrows and a hero's portrait and name (§3.14, §3.15; decision 54): the engine's offer from each map's import, the pick into the records, the heroes' small portraits, the main heroes' and the map's names, Random's popup, CLT-Q112's rows; exact against `adv-single-hero`, `adv-single-maps` but a hero's popup | **done** 2026-11-18: `scenario::Heroes`, `CustomHero`, `Entry::heroes`, `MainHero::portrait` (CLT-Q141 (b), decision 55), the options' hero list, step, show and name (CLT-Q142 (b), decision 56), Random's popup; `h3-battle-client`'s `maps::rules`, `maps::heroes` (`h3-files`, `h3-game` dependencies); the asset tables' `small_portrait` (the harvest's +0x30); `adv-single-hero` 26 of 28, `adv-single-maps` 11 of 13 exact (the four hero popups T3b2's); log "M3 T3b1", design §24 |
| T3b2 | A hero's own popup (§3.15, design §24.3: `scenario_hero_popup` 0x575A90 read whole: the name, the portrait, the class and level, GENRLTXT 78 and 79's headings, the specialty's picture and text); exact against `adv-single-hero`, `adv-single-maps` | **done** 2026-11-18: `advanced::own_hero_popup`, `HeroPopupLook` (`[scenario.advanced.hero_popup]`: 320 × 256 at (250, 172)), `AdvancedTexts`' `hero_popup`, `hero_line`, `hero_classes`, `specialties`; the keys `shell.advanced.hero-popup.*`, the family `hero-specialty`, `hero-class` listed by the battle client; the classes from the game's rules; `adv-single-hero` 28 of 28, `adv-single-maps` 13 of 13 exact; the harness without `TMPDIR` for Wine; log "M3 T3b2", design §25 |
| T3c1 | The flags' hover and press (single: `scenario_flag_click` 0x58B790, CLT-Q93), the handicap (single: shown, no press), the name's edit (353, `scenario_name_click` 0x58B620) (§3.13, §3.14; decision 57; the handicap a `CLT-STUB`, decision 6); exact against `adv-single-rest`'s first ten shots (`flag-hover-own` to `name-after-flag`) | **done** 2026-11-18: the flags' hover and press (`Advanced::hover`, `flag_click`; the screen's flags from the moved colour, `Scenario::team_flags`), the name's edit (`EDIT`, the layout's `edit`, `name_click`, its keys by scan code and by the key table and text input, `Scenario::typing`, `contexts`, `typed`), the handicap drawn up (`CLT-STUB-10`); the original's strip after a flag's press and the edit's piece as stale rectangles (CLT-Q143 (b), decision 58); `adv-single-rest`'s first twelve shots exact; log "M3 T3c1", design §26 |
| T3c2 | The duration's bar's input and texts (`scenario_duration_scrolled` 0x57C7F0), the items' hints (`HELPED`) (§3.13 to §3.15; decision 57; the timer a `CLT-STUB`, decision 6); exact against the rest of `adv-single-rest` (§6.4: `popup-hero-arrow` recorded again on row 2's arrow) | **done** 2026-11-18: `h3_ui::scrollbar`'s horizontal input (the press's thumb 16 wide), the duration's bar (`Advanced::bar_press`, `bar_moved`, `bar_release`, `scrolled`; no page: the layout's `step` 0), `Scenario::duration`, `CLT-STUB-11` (no timer); `HELPED`'s headers, label and bar, `COLOUR_HELPED`, the right press past an item not enabled; the keys `shell.scenario.help.*`; `popup-hero-arrow` after the row's town (its hero's arrows hide under Random); `adv-single-rest` 39 of 39 exact; log "M3 T3c2", design §27 |
| T4a | The hot seat's screen and advanced options as they open (§3.12 to §3.14; decision 59): the entry from the Multiplayer dialog's names (`Multiplayer::names`, M2's item 61), two to eight human records, the list of the maps two humans may play, each colour a human may play to the next name, the rows (the names, the handicap a caption button, the arrows by the hot seat's rules), the flags' strip from the first player's colour, Back; exact against `adv-hotseat`, `adv-hotseat-rows`' and `adv-hotseat-two`'s `panel` | **done** 2026-11-18: `Scenario::opened_hot_seat`, `hot_seat`, `Entry::first_human`, `Menus::front`'s hot seat; `Advanced::seated`, its human records (`Human`, the single player's the first), `seat_humans`, `row_items` (the handicap's caption), `takes` by the mode; `Screen::Scenario(New, Multiplayer)` built whole (no longer a stub); the layout's `handicap_caption`, the keys `shell.advanced.handicap.*`; `adv-hotseat`'s `backgrounds`; `adv-hotseat` 8 of 8, both panels exact (also `handicap-3`, `handicap-popup`, `flag-hover-green`; `hotseat-names`' and `hotseat-long`'s screen shots); log "M3 T4a", design §28 |
| T4b | The hot seat's presses (§3.6, §3.14, §3.15; decision 59): the handicap's (+1 modulo 3, `handicap_names`), the flags' cycle (CLT-Q94, decision 13: the client's; the original's `hot_seat_colour_cycle` for the comparisons), a hero another human record holds passed over and stepped on (`scenario_hero_step`, `scenario_heroes_unclash`), the name's press taking nothing, Begin's GENRLTXT 83 and 531; exact against the rest of `adv-hotseat-rows` and `adv-hotseat-two` | **done** 2026-11-18 (CLT-Q144 (b), CLT-Q145 (c): decisions 60, 61): `Advanced::cycle` (the original's, as recorded: the holder's index + 1, the colour pressed last and the kept one), `pass` (CLT-Q94's exchange), `step_handicap` (the client's caption the record's), `held_elsewhere`, `unclash`, `refusal` (`Refusal`), `seating`; the screen's Begin over a map (`Texts::unplaced`, `too_few`; the keys `shell.scenario.unplaced`, `too-few`), the box's close keeping the screen as it was; `adv-hotseat-rows` 12 of 12, `adv-hotseat-two` 7 of 7, `adv-hotseat-begin` 7 of 7 up to its begin exact; log "M3 T4b", design §29 |
| T5a | The random map's tab drawn and its left presses (§3.16; decision 62): the toggle (130) with the list and the options hidden, `RanMapBk.pcx` and items 280 to 335, the titles; every choice, the caps and disabled counts, the levels; the own record in the panel (GENRLTXT 741, 742, the flags), built again by the counts; the size mark (CLT-Q115 (b)); exact against `adv-random` from `tab` to `monsters-random` | **done** 2026-11-19: `scenario::random` (`RandomMap`, `Choices`, `Pressed`), the screen's `toggle_random`, `random_built`, `random_click`, `random_size_mark`, `shown_entry` (the panel, the game and the advanced options read a chosen random map's record), `Texts::random`, `random_showing`, `random_map`; the layout's 103, 280 to 335, 1040, 1041; the keys `shell.scenario.random-*`; the tab's hidden items out of the mouse's dialog; the record built at each opening in the client's profile (CLT-Q111 (b)); CLT-Q146 asked (built as the original's); `adv-random` 45 of 52 exact (the 44 and `show-hover`); log "M3 T5a", design §30 |
| T5b | The rest of the random map's tab (§3.16; decision 62; CLT-Q92): the items' right press and hints, Show Random Maps (335: the random maps' list, kind 1, empty), the tab toggled back after it (CLT-Q111 (b)), the list's showing over a chosen random map (design §30.4), Begin with a random map chosen (a stub's message); CLT-Q146's answer; exact against the rest of `adv-random` (§6.4: Begin after `tab-again`, recorded by this task with `h3shell.py run --only adv-random --record`) | **done** 2026-11-19 (kept whole; CLT-Q146 (b), CLT-Q147 (b): decisions 63, 64): `random::HELPED` (the keys `shell.scenario.help.random-*`), `RandomMap::heights`; the screen's list kind (`random_list`, `toggle_list(random)`), the panel over an empty list (`blank_panel`, `show_with`; `give_to_game` and `select` of none as the original's), `random_built` setting the description and flags, Begin's stub (`Texts::random_stub`, `stubbed`, `CLT-STUB-12`, `shell.stub.random-map`), the replay stopping under it; `adv-random` recorded with Begin (53), `adv-random-list` new (12); `adv-random` 52 of 53 exact (the replay stops at `begin` under the stub), `adv-random-list` 12 of 12; log "M3 T5b", design §31 |
| T6 | The game's begin (§3.17, §2.1; CLT-Q95, CLT-Q135): the setup built and validated by the engine (a refusal shown), the loading bar (`loadbar.pcx`, `loadprog.def`; the client's steps), the begin's notice (a `CLT-STUB`) and back to the menu, the setup kept for E24 M5 (the map-client lane's inbox); exact against `adv-begin` and `adv-hotseat-begin` up to the bar | **done** 2026-11-19 (kept whole: decision 65): Begin, Enter and a row's double press end the screen, `Scenario::begun` (`Begun`, `Advanced::begun`); `h3-battle-client`'s `begin` (`GameSetup` from the import and the records, `validate`, `begin::Game` kept for E24 M5); `h3_view::shell::play` (`Play`, `Front::Play`, `LoadingLook`, the layout's `[loading]`; `Screen::Play` built), `start::faded`; the keys `shell.stub.play`, `play-refused` (`CLT-STUB-13`); both recipes' `bar` clip (new: the full bar fading, 2 frames) exact, their shots up to it as before; log "M3 T6", design §32 |
| T7 | M3's closure: a fresh reviewer, the review list, M4's refinement (M4 T0: the saves' record and its extension, decision 8; Options with the menu in play, CLT-Q136; the load and save modes with §6.4's recipes for them) | **done** 2026-11-19 (kept whole: decision 66): three fresh reviewers (one per area, the shots as contact sheets); the review list accepted, 8 items reworded and 2 added (decision 67); the fixes (design §33.2: a held row or name under a box, the list's keys under a held button, the double press on the map pressed, Begin taking the open edit, CLT-Q93 (b), the begin's guard, a random map's seats and offers); CLT-Q148 to CLT-Q154 (decision 68, §33.3); every recipe played again under Wine (92, all as kept, three after a rerun alone); `adv-random-options` new (9 of 9 exact); M4 refined (decision 69: a new M5 in play, the save the engine's replay extended); log "M3 T7", design §33 |

**M3's review list** (the agent's calls, *provisional*, for T7): (1) the maps read whole
(`h3_map::read`) and, since T3b1, imported for the heroes' offers: the 159 `.h3m` files of `Maps`
(the 160th file is `Tutorial.tut`) in about 0.3 s at the shell's start (T7: the release shell's start 0.42 to 0.57 s with
them, 0.17 to 0.23 s with an empty `Maps`), no
header-only read in `h3-map`; read once, at the shell's start (the original at each opening); (2) T1a: what
the redraw draws itself (the name, the texts and marks) and the original's unnamed items (its
100s) as layout items of the client's own ids (1000 on, no hint or right press); (3) T1a: the
background's draw given to the replay by a recipe's `backgrounds` (the original's under the
harness), the window's from the system's randomness; (4) T1a: the description as one label of
width − 3 while it fits (design §18.1; merged into (12) at T7's review); (5) T1a: the caption buttons as a `caption` of
`h3_ui::ui::Button` (the foundation, additive); (6) T1b1: the list's rows drawn by the screen
from a row template (`[scenario.list]`), the bar a `h3_ui::scrollbar` beside the dialog (not a
dialog item: a new `ui::Item` variant would change the map-client lane's code), drawn after the
items; (7) T1b1: a row's double press timed on the shell's clock given by the window and the
replay (`Front::clock`, the screen's opening its first time); (8) T1b1: the original's partial
redraw reproduced from the items' order and a stale rectangle (design §19.4), not a screen kept
between frames; (9) T1b2: the teams' dialog's items under the client's ids (the original's −1:
the title 1, the names 2 on, the flags 10 on), over an empty list none in the client's profile (decision 51; the original's shows the game's
players: with no map ever shown, one team of the eight colours), the
list's bar's right press tested before the items' (design §20.1, §20.2); (10) T2a: the
header's read's standard victory (`victory_standard_set` 0x4BF780) applied by the client's map
reading (`maps::STANDARD_ALWAYS`), the game's rule left to E10; (11) T2b: the game's map kept as
the last entry shown (`Scenario::game`, a copy) for the original's leftovers over an empty list;
Begin's message a box of the screen's own (`Over::Notice`), its default arrow through `hovers`;
(12) T2c: the description as one label of the lines shown (a highlight closed at a line's end),
the fitting case through the split too (one
label 316 wide; the raw text one label only without the description's font); its bar drawn after the items; the key's step at once
(the original's 60 ms with the arrow pressed not drawn); a description cut at 300 bytes (the record's next
bytes not read) in the original's profile, whole in the client's (CLT-Q151 (b), T7; the name's
60 bytes likewise); the harness's own maps by path in `--maps`. (13) T3a: the
advanced options' items made by the code from a row template (`[scenario.advanced]`, the DEFs'
`{}` the colour's letter) and moved to their rows at each showing; what a row draws itself after
the dialog's items, its items drawn again over its bar (the original's order); the screen handing
the mouse a dialog without the options' hidden items (`mouse_dialog`) rather than the shared input
passing over hidden items; the records kept in the options and handed on by `Scenario::begun`
(`Advanced::begun`: as the next showing would make them; T7's review); the popups' pictures centred by the layout (`picture = [104, 60]`: 48-pixel
pictures); the horizontal scroll bar as read at T3c2 (§27.1; T7's review).
(14) T3b1: the offers computed at the shell's start from each map's import with the repository's
packs (`maps::rules`: base, ab, sod, `base:faithful`; a map that does not import offers none) and
kept in the entry (`Heroes`: 8 × 9 lists), not the setup itself (T6 imports the chosen map again);
the record keeps the hero type, not the original's index; the small portraits in the asset tables
by hero type (`small_portrait`), the campaign heroes' seven portraits not tabled (not drawn).
(15) T3b2: a hero type's class taken from the game's rules (`rules.core().hero_types()`, the
engine's class number into the catalogue's `hero-class`), not the asset tables; the popup's
"%s - %s" the catalogue's format resolved once with U+0001 and U+0002 for the name and the class
(`HERO_NAME`, `HERO_CLASS`), filled at the popup (the screen holds no catalogue); `un44.def`'s frame
the hero type (the original's modulo of its 156 frames not done: no type past them).
(16) T3c1: the name's edit an item of every colour (the original's constructor adds it single only:
the hot seat's T4 leaves it hidden); in the client's profile, while the edit is open, Begin's
command closes it as the original's Enter, Back's is the screen's, every other key the edit's; the
original's piece (CLT-Q143) and the flag press's strip as stale rectangles; the name kept in the
screen, not carried to the next opening (no settings: M4); the screen's flags read the options'
single player's colour while its rows are as made, else the map's; Begin pressed by the mouse
while the edit is open takes the edit's text in the client's profile (the original's not read,
§26.5; T7's review). (17) T3c2: one key a group
for the eight colours' hints (`COLOUR_HELPED`: the first colour's `Help.txt` record; the eight
records one text in both LODs), not one a record; the duration's bar drawn and pressed by the
options beside the dialog's items (as the list's, item (6)); the right press passing over an item
not enabled through `Advanced::takes` (a single player's handicap) rather than a state bit.
(18) T4a: the human records a list in the options (`Advanced`'s `humans`: the single player's the
first, the hot seat's the names'), the mode a flag of the options and of the screen; the hot
seat's list filtered at its opening from the list read at the shell's start (the original reads
the files at each opening); the handicap's caption the item's text, set at the showing where
none is (the press sets it: T4b); the hot seat's records new at each opening (as single's).
(19) T4b: the original's cycle reads the holder's +0x74 as its index (recorded; its writer not
found); its restore keeps the holder's town and hero type (the original's index into the new
colour's list not modelled: no recording reaches it); the client's exchange gives both movers a
Random town and hero; the clash's step built though unreachable; Begin's check before the first
showing reads the colours the showing will give; the client's caption set at each refresh of
the rows (`Advanced::refresh`); Begin's box closed without the screen drawn again whole.
(20) T5a: the tab's items in the layout one by one (`[scenario.dialog]`, not made by code: no
row template); the random map's record an `Entry` the screen builds (`RandomMap::build`), not a
header read; the screen reading it before the selection (`shown_entry`) wherever the original's
`scenario_to_game` and `scenario_entry_name` read +0x38C; the size mark of the client's profile
set from the choice at each press (no record built by a size's press); the tab's hidden items out
of the mouse's dialog (as the options', item (13)); the advanced options' records made again at
their next showing after a build (the original's `scenario_players_init` at once); the record's main hero none (*provisional*), its seats' generate flag (+0xB) set as read
(§30.2, *inferred*: a row shows Random for the hero) and each faction's free heroes offered
(recorded, `adv-random-options`; T7's review).
(21) T5b: the random maps' list a flag of the screen (`random_list`), the client's own random maps
none (no folder read); the panel's header and flags passed apart to `show_with` for the original's
list showing (CLT-Q147) rather than a game record kept apart from the entry shown; the client's
profile over any empty list showing no description (decision 51 extended: the random maps' list
leaves the random map's); Begin's stub over the screen as Begin's other messages (`Over::Notice`),
told from them by a random map chosen; the tab's 56 records one key each; the files' list shown
again gives the game its selection as a select does, the advanced options' rows made again at
their next showing (CLT-Q152 (b); T7's review).
(22) T6: the setup built by the adapter at play's start (`h3-battle-client`'s `begin`: the map read
and imported again, not kept from the list's read) in three steps of the bar, then the bar filled
at once; the map's read or import failing, or the engine's refusal (none on the shipped maps the
recipes play), shown after the fade as
play's notice in the client's words, its OK the main menu (the original has none: its load
failures' message, the tutorial's GENRLTXT 743, leads to its menu); play's stub the main menu
under its notice (`STUBS`), `Screen::Play { restart: false }` built whole and the replay stopping
under the notice (`Play::noticing`, as the random map's Begin); no busy cursor on the loading
screen; the kept game (`begin::Game`) in the window's state alone, printed as play's stub ends;
the replay builds no setup (its frames do not depend on it); a human record on a colour the
import makes the computer's refused by the adapter (the setup's `human` is the engine's only
may-be-human mark; T7's review). (23) T1b1 (added at T7's review): Page Up with the selection
above the top selects nothing in both profiles (the original selects a negative index;
*provisional*). (24) T1b1 (added at T7's review): the list's name order folds ASCII alone
(`caseless`, as `kept_row`; the original's compare not read; *provisional*). Not built (T7's
review, M4's): a file `h3_map::read` refuses is left out of the list (the original lists one of
an unknown format, GENRLTXT 431 and 506, Begin disabled; a map with no players 507; no shipped
file reaches it); the list's held keys' repeats not recorded (M4's load mode records them).

## M4 (moved 2026-11-21, M4 T6)

Moved out of `E27-game-shell.md` on 2026-11-21 (M4 T6, M4's closure), verbatim: milestone M4's
scope, task list and its review list, accepted by the user at T6 with the fresh reviewers'
changes (decision 78): items 7, 10, 19, 20, 38 and 41 changed and 9 and 36 reworded in place
before the move (fixed at T6, the log's "M4 T6", design §44), the rest kept.

### M4 — around play, outside it (refined 2026-11-19, M4 T0 at M3 T7)

Decisions 8 and 69 bind it: the screens around play that need no play (High Scores, Credits, Load
Game), a save the engine's adventure replay with the setup's choices and the client's own table
(CLT-Q156 (a)); what play reaches (the options, Save, Restart, the end of a scenario) is M5's
(CLT-Q155 (a)). Each screen exact against its group's shots, each of design §6.4's recipe fixes
recorded by the task that builds its screen. The readings: design §2.8, §2.9, §3.1 to §3.6 (the
load mode), §3.12 to §3.14 (a load's rows).

| Task | Scope | Status |
|---|---|---|
| T1a | High Scores (§2.8, §34; decision 70): the dialog, both tabs and their buttons and keys, the rows from `CampHigh.txt`'s defaults, the eleven creatures stepping (the adventure map's DEFs by `high_score_creatures`), M2's stub lifted, Reset a client's notice (CLT-STUB-14); exact against `scores-tabs` | done 2026-11-19 (`scores-tabs` 28 of 28 exact; CLT-Q157 (a)) |
| T1b | High Scores' Reset (§2.8, §35): its question (GENRLTXT 667) resetting both tables to the defaults, the client's own scores file (read at the start, written at Reset; never `HiScore.dat`), CLT-STUB-14 lifted; exact against `scores-reset` | done 2026-11-19 (`scores-reset` 10 of 10 exact, `scores-tabs` 28 of 28; CLT-Q158 asked) |
| T2 | Credits (§2.9): `Credits.fnt`, `Credits.txt`'s two records wrapped to 328 px, the scroll of 2 px ten times a second (CLT-Q88), the closing text's moment read from the kept frames, a key (but F4) or a press ending it, M2's stub lifted; exact against `credits-scroll`, `credits-end` | done 2026-11-19 (`credits-scroll` 5 of 5 exact, its scroll's 2 611 frames; `credits-end` 8 of 8; design §36) |
| T3a | The save file's engine part (decisions 69, 71; `cross-lane`): the adventure replay format v20, `Replay::players` (each player's human flag, faction's choice and hero's pick, recorded from the setup, set over the import by `Replay::setup` when verifying, none the import's), its `[[players]]` tables in `h3-files`' file, the 104 golden replays recorded again (only the version and the players' lines moved) | done 2026-11-20 (the adventure lane's inbox: its increment 14 takes v21) |
| T3b | The save file (decisions 69, 71): the client's own file, its table (the names, bonuses, handicaps, the turn's duration, the save's name) beside the engine's replay of T3a, written and read with its version; a load's setup rebuilt (`Replay::setup` over the map's import) and its commands replayed by the engine; tests, no screen | done 2026-11-20 (`h3-battle-client`'s `save`; design §37) |
| T4a | Load Game single's reading and recordings (§38; decision 72): the date's order, the load mode's name, Delete's end read; the original's saves of shipped maps made by maker recipes (the user's are a random map's), a pinned time zone, a held key's repeats (`h3shell.py`); `scn-load` recorded again (§6.4's fixes: a day above 12, three sizes, the held key), `scn-load-last` new (Delete of the last save) | done 2026-11-20 (25 and 9 shots, twice the same; `scn-load-none` as kept) |
| T4b1 | Load Game single's screen (§3.1, §3.3 to §3.6, §38, §39; decision 73): the load mode (title, no panel buttons or flags, Load, the save's difficulty on the disabled buttons and its rating), the client's saves listed (the folder `games`, `<name>.GM<n>`, the map's header from the map the replay names, a save it cannot list as a broken file, the file's local time), the keys and a held key's repeats (the viewer's `key-hold`, the window's), the sorts with CLT-Q138's stale buttons and rating, Load's and a disabled difficulty's popups, a right press without a popup redrawing nothing; the viewer given client saves made as the makers' (`h3-view save`, the makers' `viewer`) and `games-time`; Load and Delete the client's notice (CLT-STUB-15) | done 2026-11-20 (`scn-load` 19 of 25 exact: all but Delete's four, the load's clip and the map) |
| T4b2 | Delete's question (688) both ways and its end (the version sort in the last direction, the first selected, the stale buttons and rating), the notice with no saves (686, Load disabled), Load's end at play's stub (as M3's begin: `save::load`'s `Loaded` kept for E24 M5; a save the load refuses its call), CLT-STUB-15 lifted; exact against `scn-load`'s Delete shots, `scn-load-last`, `scn-load-none` (`scn-load`'s `load` clip and `map` are play's, M5's) | done 2026-11-20 (`scn-load` 23 of 25 exact, `scn-load-last` 9 of 9, `scn-load-none` 5 of 5; design §40; CLT-Q159) |
| T5a | Load Game hot seat's reading and recordings (§41; decision 75): the slots, the names' placing (the save's humans first; CLT-Q160), the begin after a load, the save's extension, the list's filter, the options in a load (the duration's bar and the handicap disabled), Random Map in a load (§6.4; CLT-Q161); two hot-seat makers (`Pair.GM2`, `Four.GM4`: every colour human with its choices), `adv-load` recorded again over them, `adv-load-more` new | done 2026-11-21 (19 and 2 shots, twice the same; CLT-Q160, CLT-Q161 asked) |
| T5b1 | Load Game hot seat's screen (§3.12 to §3.14, §41.4; decision 76): the hot seat's load mode over the Multiplayer dialog (the notice with no saves), the list's filter, the panel's buttons and the flags' strip (no Random Map in the client's profile: CLT-Q161 (b)), the advanced options from the save (the saved choices, no arrows, the handicap and the duration's bar disabled, the names placed: CLT-Q160 (a)); `h3-view save` for a hot seat, the makers' `viewer` tables; exact against `mp-load`, `adv-load`'s screen, options and list shots, `adv-load-more` | done 2026-11-21 (`mp-load` 6 of 6 exact, `adv-load` 14 of 19: all but the flags' two and the three after them, `adv-load-more` 2 of 2; design §42) |
| T5b2 | The hot-seat load's flags (decision 76; the presses that change nothing and the popups exact since T5b1): a flag's press among the save's humans (CLT-Q110 (b)), the name moving onto the colour's saved choices; exact against the rest of `adv-load` | done 2026-11-21 (`adv-load` 19 of 19 exact; design §43) |
| T6a | M4's reviews (decision 77): fresh reviewers by area (High Scores and Credits; the save file and the single load; the hot-seat load), every recipe played again under Wine against `kept/`, the findings and M4's review list to the user | done 2026-11-21 (35 items kept, 7 changed, 28 findings, CLT-Q162 to CLT-Q173; decision 78) |
| T6b | M4's closure (decision 77): the user's answers and their fixes, M4 to the archive, the README's row (`shared/`), M5's refinement once the shell hosts play (else its prerequisites recorded) | done 2026-11-21 (every finding fixed or handed on; design §44; M5's prerequisites recorded) |

**M4's review list** (the agent's calls, *provisional*, for T6a):

1. (T1a) High Scores' layout `[high_scores]`: the creatures' pairs as the executable's numbers,
   the columns by tab, `drawn` (the buttons' canvas for the original's stale edges).
2. (T1a) A press's stale edges (§34.2) taken as CLT-Q118's class (decision 22: the client draws
   the frame whole, the original's profile for the comparisons), not asked again.
3. (T1a) Exit's command (`scores-exit`: Enter and Escape) ends the dialog at its key down whatever
   key the user binds; C and S press their buttons as hotkeys.
4. (T1a) The creatures' DEFs loaded at the start for the tables' rows alone (T1b's file and M5's
   entry load what theirs need); a creature without a template shows none.
5. (T1a) Reset shows the client's notice until T1b (CLT-STUB-14), the replay stopping under it
   (lifted at T1b).
6. (T1b) The scores file (§35.3): `scores.toml` in the working directory (`--scores` names
   another), TOML with a version, both tables of 11 rows; a file the window cannot read stops it
   with the path and the reason, as the settings file; a name longer than the original's 40 bytes
   kept whole.
7. (T1b; changed at T6) A failed write of the scores file told on standard error and, in the
   window, by the original's `file_error_box` (GENRLTXT 11) over the dialog, its OK closing it.
8. (T1b) The close of Reset's question by a key runs the step due as the mouse's release does
   (§35.2; only the mouse recorded).
9. (T1b) The replay takes `press`, `point` and `until-button` on a front's original box alone
   (`Front::question`: High Scores' question, since T4b2 the scenario screen's boxes too), at the
   probes' point by the box's layout, not by a search of the frame.
10. (T2; changed at T6) The credits' clock (§36.4): one step a reading, the first 100 ms after the
    opening; in the original's profile each next 100 ms after the reading that ran the last (the
    original's on the harness's frozen clock), in the client's 100 ms after the last step's due
    time (CLT-Q129 (b)'s pattern: no drift in the window); the window waits 5 ms at a turn while
    they show (High Scores too since T6).
11. (T2) The background's key pixel (§36.3, (463, 553) black during the credits) taken as a
    drawing bug (E17's binding decisions, CLT-Q138's class), not asked: the client's profile
    draws the background whole, the original's for the comparisons only.
12. (T2) `h3_ui`'s two new draws, `Draw::Part` (the text's picture made whole at each draw, 328 ×
    4 774: no cache) and `Draw::Keyed` (the original's profile); a part's source rows past its
    picture not copied (the original reads past it: no caller does).
13. (T2) The text driver names the lost and won screens' task E27 M5 (decision 69's M5).
14. (T3a) A replay records every player's choices from the setup it was recorded from (the
    golden replays' import's included), not only the ones a scenario screen changed: the import a
    verifier is given then decides nothing of them; a replay naming none of them (the server's
    whole-game journals, a file before v20) is the import's.
15. (T3a) A choice of a colour the import has no player of, or of a colour twice, is refused as
    `ReplayError::Incompatible("players")` before the game is built; the game itself checks the
    rest (an unoffered pick, a faction outside the player's).
16. (T3a) The file names a faction's choice by the faction's index or the word `random`, a pick by
    the hero type's index; the server's journals and its measure write none (the server lane's
    inbox: its seats' choices are its to carry).
17. (T3b) The save's file (design §37.1): one file, the engine's replay text whole, then the
    client's table from the line `[save]` on (its version 1; eight `[[save.colours]]`, a name for
    a human's, the bonus by its word); the part before that line is an engine replay file. The
    date not kept (the file's last-write time, as the original's list), nor the map's header (the
    map the replay names, T4's).
18. (T3b) The replay names its map by the file's name in the installation's `Maps`: a save loads
    only over the same map's bytes and import version and under the same rules (the replay's
    header: the packs, the profile, the rules' hashes, the state hash versions), so every engine
    change of the rules or of a hash version leaves the saves before it refused, the field named
    (T4 lists them; the original lists a save of another version as a broken file, §3.3).
19. (T3b) The load applies the commands itself through `h3_game::apply` with `Replay::verify`'s
    checks in its order (the engine's `verify` keeps no state; no engine change: a `Replay`
    function returning the state, the adventure lane's file, would replace the client's loop;
    asked of the adventure lane at T6, the review's change).
20. (T3b) The load refuses a save making a colour human where the map lets none play (the
    import's mark, which the engine cannot check; the begin's rule of M3 T7) and a name for a
    colour no human holds; a save file is read whole up to 64 MiB, a larger one listed broken
    and refused before it is read (changed at T6; the settings and scores files unlimited).
21. (T4a) The load's recipes use saves the original made of shipped maps (three maker recipes,
    design §38.2: Middletown at Hard, Arrogance at Easy, Dawn of War's autosave at Expert on its
    second day) in place of the user's (a random map's, which no client's save can name); the
    makers run when their saves are missing or their recipe changed, no digest of a save kept
    (its bytes differ by a few heap pointers from run to run).
22. (T4a) After a sort in the load mode the partial redraw leaves the difficulty buttons and the
    rating stale too (the rating's text drawn over the last one; design §38.3), taken as
    CLT-Q138's class (decision 48: the client draws whole, the original's for the comparisons),
    not asked again.
23. (T4a) Every shell run's time zone pinned (`tz`, UTC by default; the load's recipes Asia/Kolkata,
    a zone without daylight saving time: the original shows a file's time by the present
    offset); the display's auto-repeat off at each run's start, on only for `key-hold`, whose
    repeats' count follows real time (a recipe holds a key until the list's end, so it does not
    matter).
24. (T4b1) The client's saves (design §39.1): the folder `games` in the working directory (the
    window's `--games` names another), a save's file `<name>.GM<n>` as the original's (the rows
    show the same names), up to 5 000 files of `*.gm?` read in their names' order; the folder read
    again at each opening of the load mode (the window), a replay's once.
25. (T4b1) A save the client cannot list (it does not read, its replay's header the rules
    refuse, its map missing or moved) shows as the original's broken file (GENRLTXT 431 and 505,
    no map's columns, difficulty Easy); the full load (the commands replayed) is Load's, T4b2's.
26. (T4b1) A save's date at the zone's present offset from SDL (`h3_sdl::local_offset`:
    `localtime_r`'s `TZ` on Linux, Windows' zone), as the original's `FileTimeToLocalFileTime`;
    no time-zone crate.
27. (T4b1) A right press without a popup redraws nothing (`dialog_right_click` 0x5FF790 read:
    the redraw follows a popup alone), but on the description's box (its scrolling text,
    `scn-long-text` right-bar) and on the players' items 362 to 385 (their own cases redraw);
    M3's "redrawn whole" for the others was an inference no recording told apart.
28. (T4b1) The shell's window takes a held key's repeats on the scenario screen alone (the
    original queues every key down everywhere; the other screens' keys were not recorded held);
    the viewer gives `key-hold`'s presses by Xvfb's rate (1 under 660 ms, then one each 40 ms).
29. (T4b1) The autosave known by its file's name: the panel's name GENRLTXT 77 where the file
    begins with that text, the name's sort's lead where it begins `AUTOSAVE.`, both any case (the
    original's compares' case not read).
30. (T4b1) The made saves (`h3-view save`, a maker's `viewer` table, left out of its digest): the
    single player's colour the map's, the advanced options untouched, seed 1, every player's End
    Turn until the day; the computers make no moves (the list shows no more of them).
31. (T4b2) Load's end: the save read and loaded by the engine at play's start (`save::load`, the
    loading screen's bar stepped by the read and the load), the game kept for E24 M5; play's
    notice in the client's words (`shell.stub.loaded`, or `shell.stub.load-refused` with the error
    on standard error) where the original plays. A save the list shows broken is loaded and
    refused there too (the original's load of a broken file not read).
32. (T4b2) Delete deletes a listed file of the client's own folder alone (`saves::delete`: a plain
    name of the pattern, a file); a failure is told on standard error and the entry leaves the
    list all the same, as the original's unchecked `DeleteFileA` (CLT-Q159).
33. (T4b2) A disabled button takes no hotkey on the scenario screen (recorded for Load: `scn-load-last`
    and `scn-load-none` enter; the other screens' disabled buttons not recorded).
34. (T4b2) The viewer's replay keeps the saves Delete left for the next opening (the original reads
    its folder again; the window lists its folder anew at each opening).
35. (T5a) The hot-seat load's saves made by the original from shipped maps with every colour
    human and its town, hero and bonus chosen by the arrows (`Pair.GM2`, `Four.GM4`), so the
    rows hold no random draw a client's save cannot repeat; a single game's save under two names
    (`adv-load-more`) with its rows' drawn cells masked instead.
36. (T5a; lifted at T5b1 by item 40) The hot-seat makers' `viewer` tables give the difficulty
    alone until T5b's `h3-view save` makes a hot seat's (`drawn` stops at the hot seat's load,
    before any shot, meanwhile).
37. (T5b1) A hot-seat load's row reads its colour's saved choices whoever holds it: a human record
    seated on a colour takes that colour's record (the original's rows read the game's player of
    the colour, inferred from `adv-load` and `adv-load-more`).
38. (T5b1; changed at T6) A Random choice of town or hero (a computer's or a human's) shows the
    game's draw, as the original's rows: the client's save keeps each colour's drawn town and
    first hero beside its choices (its table version 2, written from the game's state at the
    save); the bonus as chosen (the engine draws none yet, E10); `adv-load-more` masks the drawn
    cells (the client's draws are not the original's).
39. (T5b1) The names by colour handed on at Load (`Scenario::seated`), kept beside the loaded game
    for E24 M5, which makes the humans those (no engine command changes them yet).
40. (T5b1) `h3-view save`'s hot seat: `--player <colour>:<name>:<town>:<hero>:<bonus>` and
    `--duration`; the makers' `viewer` tables name the players by indexes.
41. (T5b2) CLT-Q110 (b)'s detail in the client's profile: in a load a flag's press is taken only on
    a colour the save holds as human (else nothing, as a colour no human may play), then passed
    on as CLT-Q94's exchange, past the last name on to the first (changed at T6, the review's C1:
    always an exchange, never to the computer); a colour a name holds through the seating's second
    pass (a computer's in the save, CLT-Q160 (a)) moves with that exchange.
42. (T5b2) In a load a record that moves by a flag's press takes its new colour's saved record
    whole (the town, the first hero, the bonus and the handicap), as item 37's rows; the handicap
    is not read from the original (a load's handicap takes no press, §42.1).

## Decisions 9 to 78 (moved 2026-12-01, M5 T0)

Moved out of `E27-game-shell.md` on 2026-12-01 (M5 T0: the epic past its 35 KB aim), verbatim:
the decisions of M1 to M4 (9 to 78) with their headers. Decisions 1 to 8 (M0) and 79 on stay in
the epic, with a pointer naming those M5 builds on.

The user, 2026-11-12 (M1 T1a1; `CLT-Q84` to `CLT-Q86`):

9. **T1a cut in two** (T1a1 the start, the main menu, New Game's and Load Game's menus and Quit;
   T1a2 Multiplayer and the hot seat's names, High Scores, Credits). **The tutorial** is drawn and
   leads to a stub until the engine has a tutorial mode (CLT-Q84; the flag's rules, about 45 sites,
   noted in BACKLOG's discovered work inbox). **No first-run case** (CLT-Q85): no `Testing` clip, the
   start's clips always skippable, Bink always (the Smacker copies of `NWCLOGO` and `H3INTRO`
   never play), `Show Intro` a client setting. **The menus' clip 33 draws nothing** (CLT-Q86: on
   Complete a 4 × 4 placeholder; AB's menus show a 68 × 52 animation, E11's). The reading also
   found that the loading bar is no clip (`loadbar.pcx`, `loadprog.def`) and `ProgressBar` a
   network transfer's (design §2.1), so decision 5's Smacker serves `3DOLOGO` and the high scores.

The user, 2026-11-12 (M1 T1a2; `CLT-Q87` to `CLT-Q89`):

10. **The network modes drawn, a stub** (CLT-Q87): Multiplayer's first stage is drawn as the
    original's with its six buttons; Hot Seat works; IPX, TCP/IP, Modem, Direct Connect and Online
    lead to one stub (a message) and the dialog stays on its first stage; the second stage (Host,
    Join, Search, the session list, their dialogs) and `ProgressBar`'s transfer are not built, and
    E28 decides how the project's network play enters the shell; Online never ends the client.
    **The credits' clock** (CLT-Q88): the client steps the credits ten times a second (Complete's
    placeholder clip's rate) with no clip. **Two oddities as the original's** (CLT-Q89): the
    Multiplayer Cancel's item 64 × 48 over its 64 × 32 picture; no check box in the hot seat's
    names (its assets unused). The reading also found that `HSANIM` and `HSLOOP` play at a won
    scenario's score screen (T1b), not in High Scores (design §2.8).

The user, 2026-11-12 (M1 T1b's start):

11. **T1b cut in three:** the scenario screen alone is about 80 KB of code in about 110
    functions (T1a2 read about 11 KB), one dialog for a new game, a load and a save (its mode 2,
    from play). T1b1 the scenario screen's frame, its list and information panel in the three
    modes (the saved games and the save's file name included), the difficulty, Begin and Back;
    T1b2 the advanced options (the players' setup, each choice to `GameSetup` or an E10 gap), the
    random map's tab (a `CLT-Q`) and the game's begin; T1b3 the system options and the menu in
    play, the end of a scenario (victory, defeat, their clips and messages, the win screen, the
    high score's entry).

The user, 2026-11-12 (M1 T1b1; `CLT-Q90`, `CLT-Q91`):

12. **The scenario list's order** (CLT-Q90): a stable sort by the column, then the name (as the
    name column compares it), then the file name; a capture whose list has ties may differ, each
    difference listed. **Its two oddities fixed** (CLT-Q91): the first press on the size column
    sorts ascending (the client records the key it sorted by), and a double click needs the same
    row twice; the original's rules are kept for the comparisons only.

The user, 2026-11-12 (M1 T1b2; `CLT-Q92` to `CLT-Q95`; T1b2 kept whole at its start):

13. **The random map's tab drawn, Begin a stub** (CLT-Q92): its choices as the original's; Begin
    with a random map chosen shows a stub's message; Show Random Maps lists the client's own
    `random_maps` (empty); no generator (the non-goals). **Three oddities fixed**, the original's
    rules kept for the comparisons only: single player on a map with a human-only colour, only
    the other human-only colours become the computer's and the player may return to its start
    (CLT-Q93; no shipped map has one); the hot seat's flag passes the colour to the next player
    after its holder in the slots' order, the two exchanging colours, after the last the
    computer's (CLT-Q94); a human's Random town stays Random, drawn by the engine at the build
    (CLT-Q95; the original takes the town drawn at the list's read). The reading also found that
    the bonus, the handicap and the turn's duration have no `GameSetup` field (design §3.9: the
    first two E10's, the timer the hot seat's, E24 M5).

The user, 2026-11-12 (M1 T1b3's start, and T1b3a; `CLT-Q96` to `CLT-Q98`):

14. **T1b3 cut in two** (about twice T1b2's code): T1b3a the system options and the menu in play
    (their buttons, every setting and where the original keeps it, the save from play, the
    restart); T1b3b the end of a scenario (`game_main` after play, victory and defeat, their clips
    and messages, the win screen and its score, the high score's entry).
15. **Video Quality honoured** (CLT-Q96): Low plays the Smacker copies where the original does;
    `shell-videos.vid` rebuilt with `H3INTRO.SMK`, `LOSEGAME.SMK` and `NWCLOGO.SMK` (design §1);
    CLT-Q85 stands for the first run. **The restart as the original's** (CLT-Q97): the first
    game's `GameSetup` with each Random town fixed to the one drawn, a new seed. **Restart asks
    inside the dialog** (CLT-Q98, an oddity fixed): its question (GENRLTXT 68) before the dialog
    closes, Cancel keeping it open, as Load, Main Menu and Quit; the original's order for the
    comparisons only.

The user, 2026-11-12 (M1 T1b3b's start and its reading; `CLT-Q99`):

16. **T1b3b kept whole** (about 12 KB of code; the cut offered at the screens after play against
    victory and defeat in play was declined).
17. **The high scores' eleventh row as the original's** (CLT-Q99): a won scenario's score is
    ranked among the first ten rows only; one that misses them always replaces the eleventh row,
    shown highlighted (design §5.6).

The user, 2026-11-13 (M1 T2's start):

18. **T2 kept whole** (the cut offered: the tool and the start with the menus, then §2's other
    screens, §3, §4 with §5), its recipe groups recorded by sub-agents, two at a time on their own
    Wine instances.

The user, 2026-11-13 (M1 T3's start; `CLT-Q100` to `CLT-Q102`):

19. **T3 kept whole** (the cut offered: the review and the questions, then the review list and
    M2's refinement in a session of their own), with sub-agents used efficiently: one recorded the
    groups again, two fresh reviewers (the catalogue but §3; §3 with the `scenario` and `advanced`
    groups' shots).
20. **T2's three oddities fixed**, the original's rules for the comparisons only: a single
    scenario's player takes the client's player name, the colour's name when that is empty
    (CLT-Q100); the multiplayer dialog's status line drawn again at a stage's change (CLT-Q101);
    the system options' boxes and bars act on a release over them alone, as the combat options'
    already do (CLT-Q102 as CLT-Q43 (2)), and **the code is shared, not built twice**: one
    implementation of a dialog's buttons, boxes and bars serves the battle's and the shell's
    dialogs.
21. **M2's T0's questions** (`CLT-Q103` to `CLT-Q106`): the shell's code as the battle's
    (CLT-Q103): its pure screens and state machine in `h3-view`, its element and adapters in
    `h3-battle-client` (the `h3-view` command line's `shell` the player's program until E24 M5
    hosts it), the Smacker decoder in `h3-smacker`, the dialogs' shared input in `h3-ui`; **the
    clips' sound exact against the DLLs** (CLT-Q104): Bink's and Smacker's audio ported, the
    floating point emulated as `h3-bink`'s inverse DCT, checked sample for sample against
    `BINKW32.DLL` and `SMACKW32.DLL` under Wine where the harness reaches them; **the won
    scenario's score is the engine's** (CLT-Q105: E10 computes and reports it, the shell shows
    it, a stub until then); **one victory box** (CLT-Q106: the first condition's alone, the
    original's two for the comparisons only).

The user, 2026-11-13 (M1 T3: the fresh reviews' oddities, `CLT-Q107` to `CLT-Q118`, each asked
alone; the review list; M2's cut):

22. **Fixed**, the original's rules for the comparisons only: Enter in the hot seat's names presses
    an enabled OK (CLT-Q107, against the recommendation); the save mode's description the game's
    own (CLT-Q108); Begin refused with GENRLTXT 531 while a named player has no colour (CLT-Q109);
    a hot-seat load moves colours among the save's humans only (CLT-Q110); the random map's record
    built at each opening of its tab (CLT-Q111); no popup over a hero None (CLT-Q112); GENRLTXT
    530 with no maps at all (CLT-Q114); the size mark following the random map's size, frame 4
    over an empty list (CLT-Q115); both drawing slips, the shadow and a cut name marked as cut
    (CLT-Q117, against the recommendation); New Game's and Load Game's buttons redrawn whole
    (CLT-Q118). **Copied:** Save's and Load's right press shows Begin's text (CLT-Q113). **The
    Random town's count** (CLT-Q116): the original's string with an override that puts in the
    number of town types the enabled content packs offer (packs adding factions raise it). **M1's
    review list accepted** (its twelve items, `E27-archive.md`) and **M2 cut in eight tasks**.

The user, 2026-11-13 (M2 T1; `CLT-Q119`):

23. **T1 kept whole** (the decoder, the `video` command and the check against `SMACKW32.DLL` in one
    task; the cut at the DLL's check offered should the DLL differ from FFmpeg in a way that needs
    its code read: it did not).
24. **The Smacker clips' 16-bit colours fixed** (CLT-Q119): `SMACKW32.DLL`'s 16-bit copy, the one
    the game shows, converts only the blocks a frame writes through its palette, so after a palette
    change the skipped blocks keep their old colours (`HSLOOP`, always played: 16 of its 46 frames;
    the Low quality copies of `NWCLOGO` and `H3INTRO`); the shell converts every pixel through the
    frame's palette, the DLL's copy (`h3_smacker::check::original_16`) for the comparisons only
    (`Bugs::Original`). Design §7.

The user, 2026-11-14 (M2 T2; `CLT-Q120`, `CLT-Q121`):

25. **T2 kept whole** (the cut offered: Smacker's sound, Bink's sound, the checks against the DLLs
    and the window's audio, one or two a session; all four in one, the long loops in narrow
    passes).
26. **Ooura's FFT ported** (CLT-Q120): `BINKW32.DLL`'s inverse FFT is Takuya Ooura's `fft8g.c`;
    `h3_bink::fft` ports it as the DLL compiled it, crediting Ooura and his terms in its header,
    under the project's GPL-2.0-or-later. Design §8.3.
27. **Every clip's sound at the effects setting** (CLT-Q121): the game plays Smacker clips at the
    effects setting and Bink clips (the start's) at full volume whatever it is; the client plays
    every clip at the setting, the original's full volume for the comparisons only
    (`Bugs::Original`, `h3_view::clip_sound::volume`). Design §8.3.

The user, 2026-11-14 (M2 T2b; `CLT-Q122`):

28. **The Bink clips shown whole** (CLT-Q122): `BINKW32.DLL`'s `BinkCopyToBuffer` copies only the
    cells its decoding marked changed and files the chroma's marks under other cells, so the
    original shows a chroma change a frame or a few late where the luma stood still; the client
    shows every decoded frame whole, the DLL's copy for the comparisons only (`h3_bink::Target`,
    `Reading::Original`, `Bugs::Original`). Design §9.

The user, 2026-11-14 (M2 T3's start):

29. **T3 cut in two** (the agent's recommendation): T3a the frame (the dialogs' input moved into
    `h3-ui`, the shell's state machine, `h3-view shell` with its text driver; no original data
    needed), T3b start-up loading by the LODs' tables (CLT-Q2: every archive reader of
    `h3-battle-client` on the tables and a batch's ranges, `h3-view gate` measuring it; the four
    LODs staged). T4 needs T3a only.
30. **T4 kept whole** (the user, 2026-11-14; the cut offered: the comparison and the main menu at
    rest, then the harness's sound and TCP/IP's mask, the window to T5): `h3shell.py drawn`, the
    main menu at rest exact, h3shell's `sound`, TCP/IP's address masked (M1's review item 8 (b))
    and the shell's window in one task.

The user, 2026-11-14 (M2 T5's start):

31. **T5 cut in two** (the agent's recommendation, at the picture and sound seam): T5a the start's
    pictures (the readings of NWCLogo's placement, the end-of-clip screen call, the screens
    between the clips and the buffer before a clip; the Start screen built: the clips in order,
    `H3Intro` in `introrim.pcx`, the skips, `Show Intro`, Bink Video 0's Smacker copies; `drawn`
    exact against the `start` group); T5b the start's sound (`game_samples_load`, the 3DO logo's
    sound path and volume, how much of a Smacker clip's queued sound plays at its end; the clips'
    sound in the shell at the effects setting with the window; the start recorded with `sound =
    true` and compared).

The user, 2026-11-14 (M2 T5a; `CLT-Q123`, `CLT-Q124`):

32. **The start's display fixed** (CLT-Q123, CLT-Q124; design §10): the client fades the screen as
    shown (the original fades its back buffer, where a skipped `NWCLogo` sits unstretched at the
    corner) and shows each clip frame's whole rectangle (the original shows the union of the
    DLLs' changed rectangles by an arithmetic that can leave part of a frame unshown for a few
    frames); the original's for the comparisons only (`Bugs::Original`). The SMACKW32 rectangles
    left for a task of their own (T5a2), the cut offered at T5a's end.

The user, 2026-11-15 (M2 T5b's start; `CLT-Q125`):

33. **T5b cut at the game's run** (the agent's recommendation, after the user first kept T5b whole:
    the reading found that with sound `SMACKW32.DLL` times a clip's frames by its DirectSound
    buffer's cursor, which runs in real time under Wine, so the start recorded with `sound = true`
    needs a sound device on the harness's clock first): T5b1 the readings, a stand-in DirectSound
    in the probes (`smackprobe wait`), the client's pacing with sound checked frame by frame
    against the DLL there, the shell's sound in the window; T5b2 the same device in `xdd.dll` for
    the game's runs (and Bink's Miles calls), the start recorded with `sound = true` and compared.
34. **A clip's last frame of sound played** (CLT-Q125; design §11.3): `SMACKW32.DLL` stops a
    clip's buffer at `SmackClose`, right after its last frame, so the last frame's sound never
    plays (66 ms at the start's clips, silence there; 100 ms at `HSANIM` and `LOSEGAME`,
    audible); the client plays the track out after its clip's end (`Op::Closed`), a skip still
    stopping it (`Op::Quiet`); the cut for the comparisons only (the replay's `closed` lines).

The user, 2026-11-15 (M2 T6a; `CLT-Q126`):

35. **T6 cut by screen** (the agent's recommendation; the cut offered: by screen, by pictures and
    sound, or whole): T6a the main menu whole and Quit's question (the menus' machinery: the
    menu's state, the dialogs' input in the replay and the window, the help popups, the message
    box, `button.wav`, `MAINMENU.MP3`; `menu-main`, `menu-quit` and `menu-sound`'s lines up to New
    Game's menu); T6b New Game's and Load Game's menus on it (CLT-Q118's rows for the
    comparisons), the Campaign, Tutorial, High Scores and Credits stubs, `menu-new`, `menu-load`
    and `menu-sound` whole.
36. **The main menu's buttons drawn in their order** (CLT-Q126; design §13.3): the original
    redraws a pressed or released button alone, so a pressed Load Game shows over High Scores'
    top two rows until a hover change redraws the five; the client draws them in their order
    always, the original's order for the comparisons only.

The user, 2026-11-15 (M2 T6b's start):

37. **T6b cut at the stubs** (the agent's recommendation; offered: the cut or whole): T6b1 New
    Game's and Load Game's menus on T6a's machinery (the reading, `menu-new`, `menu-load` and
    `menu-sound` recorded again and exact, CLT-Q118's rows for the comparisons); T6b2 the
    Campaign, Tutorial, High Scores and Credits stubs, each a message box in the client's own
    words: the client's first own strings, so its language pack (`clients/text/en.json`) and its
    loading come with them.

The user, 2026-11-16 (M2 T7's start):

38. **T7 kept whole** (the cut offered: the edit field, the 21-letter names recorded and
    Multiplayer's first stage first; the hot seat's names, Load Game's multiplayer and the
    scenario screen's stub second).

The user, 2026-11-16 (M2 T7; `CLT-Q127`, `CLT-Q128`):

39. **The edits type what the keyboard prints** (CLT-Q127 (b)): the window's text input in the
    system's layout (SDL's text events: Caps Lock and dead keys included), kept to the characters
    the font draws (code page 1252: accented letters typed), the edits' own keys (Home, End, the
    arrows, Delete, BackSpace; the hot seat's Tab, Shift and Tab, Up, Down, Enter) through the
    shell's key table; the original's US table by scan code for the comparisons only. Built at
    T7b.
40. **A menu opening anew takes the hover at its first move** (CLT-Q128 (b)): the original's
    statics (the item the pointer left the menu over is no change there) for the comparisons only.

The user, 2026-11-16 (M2 T8, M2's closure; `CLT-Q129` to `CLT-Q136`):

41. **T8 kept whole** (the cut offered: M2's closure first, M3's refinement in a later session),
    sub-agents used for the bounded jobs: the recordings, two fresh reviewers, the fixers.
42. **M2's review list accepted with the reviewers' changes, fixed in T8** (offered: the first
    M3 task, or split): the window's start skipped by F4 no more; `message::Open` on
    `h3_ui::input` (decision 20); one copy of the DLL's 16-bit frames; the shell window reading
    the user's key file; the music with the effects at 0; the replay stopping under the network
    notice; key conflicts across contexts asked together; the stale rows under the Multiplayer
    dialog; the shared `Did` helpers; the glyphs' widths measured; the stale headers and
    comments.
43. **The oddities the review found** (each as recommended): the silent Smacker clips' pace from
    their due times in the client's profile, `SmackWait`'s drift for the comparisons only
    (CLT-Q129 (b)); an input in `H3Intro`'s end fade reaches the main menu, as the original's
    (CLT-Q130 (a)); the caret not blinking, as the original's (CLT-Q131 (a)); no disk check in
    the client (CLT-Q132 (a)); the edit's two flaws that never show not built (CLT-Q133). Built
    in T8.
44. **M3 refined** (M3 T0): the scenario list shows all 160 shipped maps, as the original's
    (CLT-Q134 (a): all import and validate since E08 T97b1; the objects not yet built stay inert),
    each read whole (`h3_map::read`, 160 maps in about 0.15 s: no header-only read, no engine
    change; *provisional*); Begin builds and validates the engine's `GameSetup`, shows the loading
    bar, then a notice (a `CLT-STUB`) and back to the menu, the setup kept for E24 M5 (CLT-Q135
    (a)); Options move to M4 with the menu in play, one dialog over the map client's screen
    (CLT-Q136 (a)); M3's task table as proposed (below); the load and save modes are M4's, each
    of design §6.4's recipe fixes the task's that builds its screen.

The user, 2026-11-17 (M3 T1's start):

45. **T1 cut in two** (offered: T1a and T1b, T1 whole, or M2's leftover alone): the screen's
    shots show the kept map's information panel from the first, so **T1a** builds the frame with
    the panel (§3.5's drawing, T2's in the table before) and **T1b** the list; T2 keeps the
    difficulty's presses, Begin's messages and the description's scroll bar.
46. **The arrow after the scenario screen's busy cursor** (CLT-Q137 (b)): the client keeps the
    default arrow; the original's adventure map's arrow (`cradvntr.def`, until the menu loop's
    top) for the comparisons only. Built in T1a.

The user, 2026-11-17 (M3 T1b's start):

47. **T1b cut in two** (offered: T1b1 and T1b2, T1b whole, or a smaller first cut without the bar
    and the keys): **T1b1** the list itself (the toggle, rows, columns, sort, filters, keys, the
    scroll bar, a row's press and double press), exact against `list-shown`, `scn-list-keys`
    (§6.4's fix recorded), `scn-sort`, `scn-filter`; **T1b2** the right press on the list, the
    labels and texts, the teams dialog and GENRLTXT 503 in a shot, exact against `scn-right`.
48. **The list's partial redraw** (CLT-Q138 (b)): the client draws the scenario screen whole; the
    original's partial redraw (`scenario_select` with an unchanged selection: the size mark, the
    panel's edge over Begin, the flags' strip) for the comparisons only. Built in T1b1.

The user, 2026-11-17 (M3 T1b2's start):

49. **T1b2 whole** (offered: the popups and the teams dialog first with GENRLTXT 503's harness
    step after, T1b2 whole, or the popups alone): one task. GENRLTXT 503 then proved a network
    game's alone (design §20.3; the user told): no harness step, the item to the network modes
    (`CLT-STUB-6`).

The user, 2026-11-17 (M3 T2's start):

50. **T2 cut in three** (offered: T2a and T2b now with the scroll bar a task of its own, T2a
    alone, T2 whole, or the scroll bar a stub): **T2a** the difficulty's presses, the rating, the
    opening's difficulty and the victory's text (`scn-difficulty`, `scn-info`); **T2b** the empty
    list's panel, its teams' dialog and Begin's messages (`scn-begin-none`, `scn-begin-filter`, the
    new `scn-empty-filter`), both in one session; **T2c** the description's scroll bar, which no
    shipped map reaches (a map of the harness's own with a longer text).
51. **The empty list's leftovers** (CLT-Q139 (b)): over an empty list the client draws no flags
    and opens no teams' dialog (the original's keep the last map's players, or with no map at all
    one team of the eight colours) and always shows the chosen difficulty (the original's none with
    no map at all until a press); no rating, as the original's. The original's for the comparisons
    only. Built in T2b.
52. **The list's keys and a long description's bar** (CLT-Q140 (b), 2026-11-18): while the list
    shows, the client's description bar takes none of the list's keys (Up, Down, Page Up, Page
    Down), Left and Right always; with the list hidden the list's keys step it. The original's
    (the bar steps at the key's release after the list moved at its press) for the comparisons
    only. Built at T3a's start.
53. **T3 cut in three, by recipe** (offered: three by recipe, two by drawing and choices, two by
    recipe; the user, 2026-11-18): T3a the panel, the rows, the town's and the bonus's arrows and
    popups (`adv-single-town`); T3b the hero's arrows and popups, the computer's rows
    (`adv-single-hero`, `adv-single-maps`); T3c the flags, the name's edit, the handicap, the
    duration, the hints (`adv-single-rest`, §6.4's `popup-hero-arrow` recorded again on row 2).
54. **T3b cut in two** (offered at its start, the user, 2026-11-18): T3b1 the engine's offer (each
    map's import, `GameSetup::offer` by faction), the hero's arrows and pick, a hero's small
    portrait and name in the row, Random's popup, CLT-Q112's rows (`adv-single-hero`,
    `adv-single-maps` but the hero popups' four shots); T3b2 a hero's own popup
    (`scenario_hero_popup` 0x575A90 read whole).
55. **A main hero of its type's portrait shows that hero** (CLT-Q141 (b), the user, 2026-11-18):
    the original keeps the file's 0xFF as −1 and its row shows None (Random under a Random town),
    its name dropped (52 main heroes of the shipped maps); the client shows the type's portrait and
    the map's name, else the type's, its right press the hero's popup (T3b2); the original's for the
    comparisons only. Built at T3b1.
56. **A pick named by its own name** (CLT-Q142 (b), the user, 2026-11-18): with a flag and a named
    main hero the original names every pick by the main hero (no shipped map reaches it); the
    client names a pick by the map's customised name, else its type's; the original's for the
    comparisons only. Built at T3b1.
57. **T3c cut in two** (offered at T3b2's end, the user, 2026-11-18), at `adv-single-rest`'s own
    seam: T3c1 the flags' hover and press (single), the handicap (single: shown, no press) and the
    name's edit (the recording's first ten shots, `flag-hover-own` to `name-after-flag`); T3c2 the
    duration's bar's input and texts and the items' hints (the other 29).
58. **The name's edit drawn clean** (CLT-Q143 (b), the user, 2026-11-18): the original's opening
    of the single player's name's edit pastes the bar's piece at the bar's corner (the name box's
    frame doubled) and a row's draw shows the name again under the open edit; the client's name
    box stays clean and the name hidden while the edit is open, the original's for the
    comparisons only. Built at T3c1.
59. **T4 cut in two** (the agent's recommendation at T4's start, the user, 2026-11-18; offered:
    the cut, whole, or by recipe): the hot seat's path into the screen is Single's
    (`scenario_new` after the Multiplayer dialog) and M1 read every hot-seat branch, so T4 is
    building: T4a the screen as it opens (the entry from the names, two to eight human records,
    the list's filter, the rows, Back; exact against `adv-hotseat` and both panels), T4b the
    presses (the handicap's, the flags' cycle, a hero another player holds, the name's press,
    Begin's GENRLTXT 83 and 531; the other 17 shots of `adv-hotseat-rows` and `adv-hotseat-two`).

The user, 2026-11-18 (M3 T4b's start; `CLT-Q144`, `CLT-Q145`; T4b kept whole):

60. **The hot seat's handicap caption follows the player** (CLT-Q144 (b)): the original sets a
    colour's handicap caption only at its press, so a player a flag moves keeps its handicap while
    the rows keep the captions pressed there; the client's caption is the handicap of the record
    holding the colour, the original's for the comparisons only. Built at T4b.
61. **More names than colours: kept as is** (CLT-Q145 (c)): the hot seat lists every map two
    humans may play (the original's), and the client's Begin refuses while a named player has no
    colour (decision 22), so a map with fewer colours a human may play than names is listed but
    never begun in the client's profile.

The user, 2026-11-19 (M3 T5's start):

62. **T5 cut in two**: the random map's tab is five functions still to read and 52 shots plus a
    Begin to record, so T5a the tab drawn and its left presses (the toggle, the items, every
    choice with its caps, the levels, the own record in the panel, CLT-Q115's size mark; exact
    against `adv-random` from `tab` to `monsters-random`), T5b the rest (the right press and
    hints, Show Random Maps, the tab toggled back with CLT-Q111's record, Begin after `tab-again`
    recorded: a stub's message).

The user, 2026-11-19 (M3 T5b's start and reading; T5b kept whole):

63. **The random map's teams 1 and 2 taken 32 high** (CLT-Q146 (b), "fix if the button sprite is
    actually that large": their frames are buttons drawn to their 32nd row): the client's profile
    takes the mouse over the whole frame; the original's 24 rows for the comparisons only.
64. **The list shown after a random map gives the game its selection** (CLT-Q147 (b)): the
    client's list showing over a chosen random map, and the files' list back after Show Random
    Maps, show the selected map whole (its description, conditions and flags), where the
    original's keeps the random map's description or flags under the selection's name; the
    original's for the comparisons only.

The user, 2026-11-19 (M3 T6's start):

65. **T6 kept whole** (offered: T6a the setup and the stub, T6b the loading bar; or the bar
    first): one session and one pull request.

The user, 2026-11-19 (M3 T7's start):

66. **T7 kept whole** (offered: the closure now and M4's refinement in a later session; or the
    reviews and fixes first, the replay, the archive and M4 later): one session, as M2 T8.
67. **M3's review list accepted with the reviewers' changes, fixed in T7** (offered: bugs only,
    or the fixes as M4's first task): items 1, 4 (into 12), 9, 13, 16, 20, 21 and 22 reworded,
    Page Up's negative index and the list's ASCII fold added (`E27-archive.md`); the fixes of the
    three reviews in T7: a row or name held while a box opens let go without its click, the list's
    keys dropped under a held button (read: its own loop, 0x456341), a double press only on the
    same map, Begin taking the open edit's name, CLT-Q93 (b) built (decision 13), a random map's
    seats with the generate flag, the begin's guard on a computer-only colour, the window's
    `begin` word refused, the stubs' marker, the stale comments; a file `h3_map::read` refuses
    left out unlisted and the list's held keys unrecorded (M4's, its load mode's list).
68. **The oddities the review found** (each as recommended but CLT-Q151): the description's
    scroll kept while the map stays (CLT-Q148 (b)); Up and Down bring the page to the selection
    first (CLT-Q149 (b)); a row takes the press over its whole width (CLT-Q150 (b)); a map's name
    and description whole in the client's profile, the record's 60 and 300 bytes for the
    comparisons (CLT-Q151 (b)); the advanced options' rows made again whenever the map given to
    the game changes (CLT-Q152 (b)); a bonus kept across a map change, E10 told (CLT-Q153 (a)); the
    random map's count above its cap copied (CLT-Q154 (a)). Built in T7.
69. **M4 refined** (M4 T0 at M3 T7): M4 the screens around play but outside it, a new **M5 in
    play** (the system options and the menu in play, Save from play, Restart, the end of a
    scenario) refined once the shell hosts play (E24 M5), so decision 7's four milestones are five
    (CLT-Q155 (a)); a save is the engine's adventure replay extended with the setup's choices (each
    colour's human flag, town and hero pick: the adventure lane's format, its inbox told) and a
    table of the client's own (the names, bonuses, handicaps, the turn's duration) (CLT-Q156 (a));
    M4's task table as proposed (below).
70. **T1 cut in two** (offered at its start: the dialog drawn and pressed, then Reset's question
    and the scores file; or whole): T1a the dialog, both tabs, the buttons and keys, the rows from
    `CampHigh.txt`'s defaults and the creatures' steps, exact against `scores-tabs`; T1b Reset's
    question and the client's own scores file, exact against `scores-reset`. A score above the
    creatures' table (32 767) shows the last pair's creature (CLT-Q157 (a); the original reads
    past the table).
71. **T3 cut in two** (the user, 2026-11-20, at its start: the adventure lane had not built the
    format's extension of CLT-Q156 (a)): T3a the engine's adventure replay format v20 with the
    setup's choices, built by this lane `cross-lane` with the user's consent (the adventure lane's
    `h3-sim` `replay.rs` and `h3-files` format, its 104 golden replays; the AI and server lanes'
    literals); T3b the client's own save file and a load, on top of it.
72. **T4 cut in two** (the user, 2026-11-20, at its start, as offered): T4a the load mode's
    reading and recordings (the harness and the docs, no client code; design §38), T4b the
    client's load mode and saves exact against them.
73. **T4b cut at Delete** (the user, 2026-11-20, at its start, as offered): T4b1 the load mode's
    screen and the client's saves listed (the folder and the names, the map's header, the date,
    the save's difficulty and rating), the keys and a held key's repeats, the sorts, Load's and a
    disabled difficulty's popups, exact against `scn-load` up to `easy-pressed`; T4b2 Delete's
    question and its end, the notice with no saves, Load's end at play's stub, exact against the
    rest of `scn-load`, `scn-load-last` and `scn-load-none`.
74. **T4b2 kept whole** (the user, 2026-11-20, at its start; offered: whole, or cut after
    Delete).
75. **T5 cut in two** (the user, 2026-11-21, at its start, as offered): T5a the hot-seat load's
    reading and recordings (the harness and the docs, no client code; design §41), T5b the
    client's hot-seat load and saves exact against them, its cut confirmed at its start.
76. **T5b cut in two; a hot-seat load's names and its Random Map** (the user, 2026-11-21, at
    T5b's start, as offered and recommended): T5b1 the hot seat's load mode from the Multiplayer
    dialog, the list's filter, the panel's buttons and the flags' strip, the advanced options from
    the save with the names placed, `h3-view save` for a hot seat, exact against `mp-load`,
    `adv-load`'s screen, options and list shots and `adv-load-more`; T5b2 the presses that change
    nothing, the flags' presses and the popups, exact against the rest of `adv-load`. CLT-Q160
    (a): the names decide who is human after a hot-seat load, as the original's (the engine's
    part, the humans changed over the loaded game, E24 M5's). CLT-Q161 (b): no Random Map button
    in a load in the client's profile, the original's (shown, its press and key doing nothing)
    for the comparisons only.
77. **T6 cut in two** (the user, 2026-11-21, at T5b2's end; offered: the cut with T6a at once,
    the cut with T6a in the next session, or T6 whole): T6a fresh reviewers by area (High Scores
    and Credits; the save file and the single load; the hot-seat load), every recipe played again
    under Wine against `kept/`, the reviewers' findings and M4's review list to the user; T6b the
    user's answers and their fixes, M4 to the archive, the README's row, M5's refinement or its
    prerequisites. T6a in the next session (the original files staged again).
78. **T6 in one session; M4's review list accepted with the reviewers' changes; CLT-Q162 to
    CLT-Q173** (the user, 2026-11-21: T6a and T6b in one session, then at T6a's end): items 7,
    10, 19, 20, 38 and 41 changed as the reviewers proposed (36 superseded by 40), every finding
    fixed in T6b but those on other lanes' paths (the replay's error wording and two comments of
    `h3-files`, the `Replay` function of item 19, CLT-Q160 (a)'s and CLT-Q170 (a)'s hand-over:
    the adventure and map-client lanes' inboxes); CLT-Q162 (b), Q163 (a), Q164 (b), Q165 (a),
    Q166 (b), Q167 (a), Q168 (a), Q169 (b, built with M5's Save), Q170 (a, its hand-over built),
    Q171 (a), Q172 (a); CLT-Q173: a save made under other rules or hash versions refused for now,
    its reason told, the saves to be reworked later to be independent of the engine's version.

## Decisions 84 to 100 (moved 2026-12-03, M5 T4a)

Moved out of `E27-game-shell.md` on 2026-12-03 (M5 T4a: the epic past its 35 KB aim), verbatim:
the decisions of M5 T1 to T3 (84 to 100). Decisions 79 to 83 (M5 T0) and 101 on stay in the epic,
with a pointer naming those M5 T4 on builds on.

84. **T1 cut in three** (as recommended, after a measure of the code): T1a play's data hooks (the
    scenario's end with its result, the restart's setup with the draws fixed, a loaded game's
    entry), T1b the hosted dialogs' trait (the System Options button and its hotkey handing the
    frame and the input to the shell's element over the running map, the settings in and out, a
    stub element until T2), T1c the replay into play (the headless in-play loop, `drawn`'s in-play
    shots, the masks, the map-client lane told). Not chosen: the whole API in one task; the trait
    first.
85. **Restart keeps the drawn starting hero too** (CLT-Q178 (a); design §4.6: the original's
    restart copies each colour's faction and first hero back): the restart's setup fixes each
    player's Random town and its starting hero's draw (the engine's pick, where the offer still
    holds that type) as the first game drew them; the map's other draws new with the new seed.
    Not chosen: the towns alone, as CLT-Q97 (a) was worded.

The user, 2026-12-02 (M5 T1b's start):

86. **T1b whole, `cross-lane` in `h3-map-view` too** (as recommended): the System Options button's
    hook in the map-client lane's timeline (in play it asks the host for its dialog, as the
    timeline asks it for a walk, End Turn or a battle; outside play the button stays unbuilt),
    built by this lane with the label `cross-lane`, the map-client lane's inbox told; T1b in one
    pull request. Not chosen: play's window catching the button and its hotkey itself; the hook
    asked of the map-client lane and waited for; T1b cut in two.

The user, 2026-12-02 (M5 T1c's start):

87. **T1c cut in two** (as recommended, after a measure of the code): T1c1 the headless play (a
    window with no display in the common `h3-sdl`, its clock and inputs the recipe's; the shell's
    replay handing a begun game to play's own code at the loading screen's black; `drawn` listing
    and recording the in-play shots), T1c2 the measure under Wine (the original's in-play frames,
    a mask per shot where play's map cannot be the original's, the questions, the inboxes' T6c and
    T6d, the map-client lane told). A small `cross-lane` touch of play's code allowed in T1c1,
    the map-client lane's inbox told (none was needed). Not chosen: T1c whole; three parts.
88. **The first box play does not show is passed over** (CLT-Q179 (a)): the map's timed events of
    day 1 open a single game's first box in the original, which play does not show yet
    (`MCL-STUB-8`); the replay passes over an OK's press that finds no box before play's first
    input (no input given, the clock on by the input's step), listed as a `pass` line that
    `drawn` prints; dropped when the map-client lane lifts `MCL-STUB-8`. Not chosen: a stop there
    (no in-play shot before the stub's lift).

The user, 2026-12-02 (M5 T1c2):

89. **Play's map fades in at its start, built by this lane `cross-lane`** (CLT-Q180 (a)): the
    original fades a single game's map in after the loading screen's black (whole 100 ms after
    it, two 50-ms steps; its 180-ms redraws on a grid from Begin's time); play draws it whole at
    the black, so every in-play shot is 100 ms early. Built in play's start (`h3-map-client`,
    the label `cross-lane`) at T2's start, with play's start pointer (decision 90); the
    map-client lane's inbox told. Not chosen: asked of the map-client lane; no fade, 100 ms early
    taken as a match. *Corrected at T2a* (recorded `scr-start`): the redraws' grid runs from the
    first box's close, which play passes over (`MCL-STUB-8`), not from Begin's time; play's runs
    from the fade's end (the same in `opt-first`, its box closed there), and no grid was built.
90. **Play's own differences to the map-client lane** (CLT-Q181 (a)): the cursor at the
    harness's park until the first move (this lane's, with decision 89), Move Hero under a hot
    seat's first cover, the cover's wait without sound: the map-client lane's inbox (2026-12-02).
    Not chosen: this lane fixing all three when its tasks need them.

The user, 2026-12-02 (M5 T2a):

91. **T2 cut in two** (as recommended): T2a play's start (`cross-lane` in `h3-map-client`: the
    map's fade in, the window's pointer; `opt-first`'s `map` exact at t700), T2b the system
    options dialog (exact against `opt-first`, `opt-rows`, `opt-bars`; cut again at its start if
    it is large). Not chosen: T2 whole; T2a with the dialog's rows, boxes and bars, the popups
    and presses a T2c.

The user, 2026-12-02 (M5 T2b's start, T2b1):

92. **T2b cut in two** (as recommended): T2b1 the dialog drawn (its rows, boxes and bars on a
    release, the no-sound box in the original's profile, Return and Escape, Save; the settings in
    `settings.toml`, handed to play; exact against `opt-rows`, `opt-bars`, masked as `opt-first`'s
    `map` and recorded again), T2b2 the held presses with their samples, the right press's
    popups, `opt-first` whole and the recording in another colour than Red. Not chosen: three
    parts (the bars a part of their own); T2b whole.
93. **Play's own differences under the dialog fixed here, `cross-lane`** (CLT-Q182 (b)): the
    arrow over the dialog the adventure cursor's (`mouse_set_cursor(0, 1)`: design §4.1's reading
    corrected), the default cursor's under a box over it; at the dialog's close the screen drawn
    whole (the status bar's hint hidden) with the arrow at the mouse, at the close's millisecond
    (the timeline told it). The map-client lane's inbox told. Not chosen: the arrow here and the
    hint to the map-client lane's inbox (recommended); both to its inbox, masked meanwhile.

The user, 2026-12-03 (M5 T2b2's start and its first comparison):

94. **T2b2 taken whole** (the user, not the recommended split: the presses, the popups and
    `opt-first` first, the press samples over play and the other colour a T2b2b): the held
    presses, the right press's popups, `opt-first` masked around the dialog and recorded again,
    the press samples heard over play, a recipe in another colour than Red.
95. **Play's host under a hosted dialog, `cross-lane`** (as recommended; decision 93's class):
    the drawn arrow at an even x in the original's profile (its drawing bug, as play's own
    cursor: `Rules::drawn_at`), no cursor while a help popup shows (`popup_run_held`,
    `Dialog::hides_cursor`), the dialog's press samples played by play's audio as its own
    buttons' press (`Dialog::sounds`, `Cue::Effect`). The map-client lane's inbox told. Not
    chosen: the cursor here and the sound to the map-client lane's inbox; all three there, the
    arrow masked meanwhile.

The user, 2026-12-03 (M5 T3's start):

96. **T3 cut in two** (as recommended): T3a the questions (GENRLTXT 579 for Load, Main Menu and
    Quit by button and hotkey, OK, Cancel and Escape; Restart's 68 inside the dialog, the
    original's order for the comparisons) and the three ends (Load Game's menu, the main menu,
    the program's end), the hardware cursor under a box and a popup (`cross-lane` in play's host,
    the user's consent; decision 93's class), exact against `opt-questions`, `opt-load` and
    `opt-quit`; Restart's OK ends play with T1a's restart at once (a new seed, the drawn starts
    kept), `CLT-STUB-18` narrowed to its loading screen and fade. T3b Restart's loading screen,
    its fade and the hot-seat restart recorded (§6.4), exact against `opt-restart`. Not chosen: T3
    whole; the questions alone first; Restart's OK the stub's notice until T3b.
97. **Play's end fade to T3b** (as recommended; found at T3a's first measure): the original fades
    the screen out after every end of play (§5.3's 0x602C50 (1, 4, 0), `screen_fade_out`: shifts
    0, 1, 2 at 50 ms, then black) before the next screen; Restart's loading screen comes after the
    same fade. T3a is exact against `opt-questions`' in-play shots (21 of 22) and `opt-load`'s
    question; the fade and the three shots after play (`opt-questions`' `main-menu`, `opt-load`'s
    `menu`, `opt-quit`'s `ending`) are T3b's. Not chosen: the fade in T3a.

The user, 2026-12-03 (M5 T3b's start):

98. **T3b taken whole** (the user, not the recommended cut into T3b1, the end fade and the three
    shots after play, and T3b2, Restart's loading screen with the hot-seat restart recorded).
99. **Play shows the close's redraw before an ending close, `cross-lane`** (as recommended;
    decision 93's class): the original fades out the map as the close of the dialog that ended
    play draws it whole (the hint hidden, its arrow over it unfaded), which play's timeline
    already draws (`close_dialog`) but play returned without showing it; play now shows it once
    before it returns (`h3_map_client::window`), and the shell fades the window's last frame
    (`h3_sdl::Window::shown`, additive). The map-client lane's inbox told. Not chosen: the shell
    keeping the map under the dialog itself (the hint and the map's draws its own).
100. **The hint after a restart: the map-client lane's** (CLT-Q183 (a), as recommended; found
    under Wine at T3b, §4.11): the original keeps the adventure screen's last hovered button across
    a restart and shows no hint for it again; play's own (its mouse-over), to its inbox, the
    map-client lane deciding (fixed, the original's for the comparisons only); `opt-restart`'s
    `closed` masked at the status bar meanwhile. Not chosen: built here `cross-lane`; the client's
    hint kept with the shot not exact.

## M5 (moved 2026-12-04, M5 T7)

Moved out of `E27-game-shell.md` on 2026-12-04 (M5 T7, M5's closure and E27's), verbatim:
milestone M5's scope, task list and its review list, accepted by the user at T7 with the fresh
reviewers' changes (decision 115): items 3, 8, 9, 12, 13, 15 and 16 reworded in place before the
move (fixed at T7, the log's "M5 T7", design §47), the rest kept.

### M5 — in play (refined 2026-12-01, M5 T0)

Decisions 69 and 79 to 102 bind it: the screens play reaches (the system options, Save from play,
Restart, Load from play and a loaded game played) and the screens after play's end (the lost and
won screens, the score, the entry, High Scores). Play's own boxes, a scenario's end included, are
the map client's (decision 80). Each screen exact against its group's shots, now through play: the
shell's recipes replayed on into play (T1). The readings: design §3.6 (the save mode), §4 (the
system options, the save, the restart), §5.3 to §5.6 (play's end, the lost and won screens, the
entry); §6.4's leftovers recorded by the task that builds each screen (the system options in
another colour than Red, the hotkeys' press frames, a hot-seat restart, a 40-character name).

- **What it rests on:** the shell on top and Begin calling play (done 2026-12-01: `E27-log.md`,
  "Before M5: the shell's own crate", "Before M5: Begin calls play"); the engine's end (E10
  increment 1, protocol v92: `PlayerDefeated`, `LastTownLost`, `DaysLeft`, `GameOver { result }`);
  the save file (M4 T3b, its table v2), its name `.GM<n>` counting the humans at the begin
  (CLT-Q169 (b), built with T4's Save); High Scores and their entry's rows (M4 T1a, T1b; Reset's
  newest rows, CLT-Q162 (b)). The prerequisites as M4 T6 recorded them: `E27-log.md`, "M5 T0".
- **Not built here** (others' or later): play's boxes at a scenario's end and the settings'
  effects in play (the map-client lane's inbox; decision 80); the score's formula (the engine's
  since E10 T10c, its Grail's + 25 `ADV-STUB-23`; decisions 81, 109); the step that changes a loaded game's humans (the
  adventure lane's inbox, 2026-11-21; `CLT-STUB-13` narrowed meanwhile; decision 82); the
  computers' turns (E31, through the map-client lane's `MCL-STUB-5`); the starting bonus and the
  handicap (E10 increment 3: `CLT-STUB-9`, `-10`); saves independent of the engine's version
  (CLT-Q173, not refined).
- **Restart** (found at "Begin calls play"; built by T1a, T3a, T3b): play's `End::Restart`
  carries the restart's setup (each Random town and drawn starting hero fixed, CLT-Q97 (a),
  CLT-Q178 (a)); after play's end fade the shell shows the loading screen and its fade and begins
  it again with a new seed (§4.6, §4.11).
- **The recipes:** `options` (7), `end` (30: the after-play parts the shell's, the boxes the map
  client's), `scn-save`, `scn-save-none`, `scn-load`'s `load` clip and `map`.

| Task | Scope | Status |
|---|---|---|
| T0 | M5 refined with the user (decisions 79 to 83, CLT-Q174 to CLT-Q177) | done 2026-12-01 |
| T1a | Play's data hooks (decisions 80, 82, 84, 85; `cross-lane` in `h3-map-client`): `End::Over` with the engine's result, `End::Restart` with the restart's setup (`HotSeat::restarted`: each Random town and drawn starting hero fixed), `Game::played` (a loaded game restored by re-running its commands), `Loaded::for_play` | done 2026-12-01 |
| T1b | The hosted dialogs' trait (decisions 79, 84; `cross-lane` in `h3-map-view` too, the user's consent at its start): the timeline's System Options button and O ask play's host; play's `Dialogs`/`Dialog`, `Closed`, `Settings`; the run over the running map; Save's game (`HotSeat::saved`); the shell's notices (`CLT-STUB-17`) | done 2026-12-02 |
| T1c1 | The headless play (decisions 84, 87, 88): `h3_sdl::Window::headless` (a `Script`'s clock and inputs, the frames kept); the shell's replay's `Stop::Play` at a begun game's black, `h3_client::replay_play` playing the rest in play's own loop at the recipe's clock (`--probes` for play's screens and buttons; the settings' pokes; the first box passed over, `MCL-STUB-8`; a stop under `CLT-STUB-17`); `drawn` lists the in-play shots (3 recorded) | done 2026-12-02 |
| T1c2 | The comparisons measured (decisions 87, 89, 90): the in-play recipes under Wine (as kept); `opt-first`'s `map` masked (12 boxes: the engine's draws, the objects' random phases, the starting bonus) and recorded again, play's pixels the original's 100 ms early (the fade in, CLT-Q180); `end-score-press`'s `turn` and `message` play's own differences (CLT-Q181); the inbox's T6c, T6d placed; the map-client lane told | done 2026-12-02 |
| T2a | Play's start `cross-lane` (decisions 89 to 91): the map's fade in after the host's black, the map's clock from its end, the window's pointer (`h3_sdl::Window::pointer`); `opt-first`'s `map` exact at t700 | done 2026-12-02 |
| T2b1 | The system options dialog drawn (decisions 92, 93; §4.1, §4.2, §4.5, §4.7; CLT-Q102, CLT-Q182): over the map in the viewing player's colours, the rows, boxes and bars on a release (the client never refuses a bar, CLT-Q44 (c); the no-sound box in the original's profile), Return and Escape, Save; Load, Main Menu, Quit and Restart the stub's notice (`CLT-STUB-18`); the settings in `settings.toml` beside the combat options' (`[system]`), handed to play, the recipe's registry the viewer's; `cross-lane`: the arrow over the dialog, the close's redraw; `opt-rows`, `opt-bars` masked around the dialog and exact | done 2026-12-02 |
| T2b2 | The rest of the system options (decisions 92, 94, 95; CLT-Q74 observed): the right press's popups (`Help.txt` 320 to 325, 326 to 367 but 346 to 348), the press samples heard over play, `cross-lane`: the arrow at an even x, none under a popup, the samples played by play; `opt-first` masked around the dialog and exact (75 of 75), `opt-blue` (§6.4, the human Blue) recorded and exact (7 of 7) | done 2026-12-03 |
| T3a | The dialog's questions and ends (decision 96; §4.2, §4.3; CLT-Q98): GENRLTXT 579 for Load, Main Menu and Quit (buttons, hotkeys, OK, Cancel, Escape), Restart's 68 inside the dialog (the original's order, the dialog gone and Cancel back to the map, for the comparisons), Return and Escape; Load to Load Game's menu, Main Menu, Quit; Restart's OK T1a's restart at once (`CLT-STUB-18` narrowed to its loading screen and fade); `cross-lane`: the hardware cursor under a box over the dialog and hidden under a popup (decisions 93, 95); the shell's replay going on after play's end; exact against `opt-questions`' in-play shots and `opt-load`'s question (decision 97) | done 2026-12-03 |
| T3b | Play's end fade and Restart (decisions 96 to 100; §4.3, §4.6, §4.11, §5.3; CLT-Q97, CLT-Q178, CLT-Q183): play's last frame faded after every end of play (`Ending`; `cross-lane`: play shows the close's redraw first, `h3_sdl::Window::shown`), the next screen's default arrow; a restart's loading screen and fade, the game again from play's setup, a new seed (`CLT-STUB-18` lifted); `opt-quit` and `opt-restart` masked and exact (but `opt-restart`'s `map`: `MCL-STUB-8`), `opt-questions`' `main-menu` and `opt-load`'s `menu` exact; `opt-restart-hot` recorded (§6.4) | done 2026-12-03 |
| T4a | Save's screen over play (decisions 101, 102; §3.1 to §3.6, §45; CLT-Q108 (b)): the scenario screen's save mode (`h3_view::shell::scenario::save`: 16 rows, the name's strip and edit, Save, no flags, the game's panel with no save selected), rows to the name, the keys (the edit's; Up and Down nothing), Delete the edit's, the overwrite question (GENRLTXT 494) both ways, a new name, Back; hosted by play (`h3_client::in_play::save`), the name confirmed the client's notice (`CLT-STUB-17` narrowed to the write); `scn-save` over the made saves, both recipes parked at (700, 300) and re-recorded; exact against `scn-save`'s first ten shots, `scn-save-none` (3 of 3) | done 2026-12-03 |
| T4b | The save written (decisions 103, 104; §3.6, §4.4, §46; CLT-Q169 (b)): play's game recorded by the engine at Save's opening and written as the client's save (`<name>.GM<n>`: the humans at the begin, the original's profile those still playing; the begin's bonuses and handicaps), GENRLTXT 351 over the map, back to play; no room GENRLTXT 709 over the screen (*provisional*); the kept save (`scenario_last_save`) the load mode's and Save's, a save let go when the edited name no longer names it (`sub_57D0B0`); `games-time` and the original's typing in play; `scn-save` 17 of 17 exact (its four map shots masked, the status bar play's), the save loads; `CLT-STUB-17` lifted | done 2026-12-03 |
| T5a | A loaded game played (decisions 82, 105, 106; CLT-Q160 (a), CLT-Q170 (a)): Load Game's load into play through T1's entry (the loading screen and fade as a begin's; `save::Loaded::played_as`: the humans as saved, its seed the save's, a hot seat's names), a load's restart; a load whose names change the humans the notice until the engine's step (`CLT-STUB-13` narrowed); Load from play (T3) into it; the replay's load into play and a clip across play's start; `scn-load` 25 of 25 drawn (the `load` clip at the original's five times, the `map`), the begin recipes' in-play clips and maps drawn (`adv-hotseat-begin`'s `load` and `turn` exact) | done 2026-12-03 |
| T5b | The in-play maps' comparisons (decisions 105, 107, 108): the four recipes masked as measured (the engine's draws, the objects' phases; `adv-begin`'s gold bonus) and recorded under Wine; Move Hero under play's fade (`cross-lane`); `scn-load` 25 of 25 exact; the begins' `load` and `map` wait on `MCL-STUB-8` (the original's first box) | done 2026-12-03 |
| T6a | The end's path and the lost screen (decisions 80, 109, 110; §5.3, §5.4): play's game over lost by the window's players the lost screen (`h3_view::shell::lost`: `LOSEGAME.SMK` at (0, 0) through the start's picture, `UltimateLose` once, the 1.5 s of sleep, a key but F4 or a press ending it, the end's fade, the wait for the music, the main menu); the recipes' end facts (`over:lost:<x>,<y>`); `end-lost-week` and `end-lost-skip` split into a masked `fade` and the `lost` clip, re-recorded under Wine and exact (7 of 7) | done 2026-12-03 |
| T6b | The won screen, its score and the entry (decisions 111 to 113; §5.5, §5.6; CLT-Q99, Q100, Q105): play's game over with the day and the score (`cross-lane`, `play::Over`); `h3_view::shell::won` (clip 35 through `Picture::win`, the loop's ring frame, the ten texts, the entry's dialog, the fade), `Scores::enter`, High Scores with the new row; the end facts `over:won`; a hot seat's first box passed over; `end-conquest`, `end-score-press`, `end-eleventh` masked and recorded, their after-play shots exact | done 2026-12-04 |
| T7 | M5's closure and E27's (decisions 114 to 117; CLT-Q184 to CLT-Q187): fresh reviewers, M5's review list, every recipe played again under Wine, M5 to the archive, the README's and BACKLOG's rows (`shared/`); what stays stubbed named (`CLT-STUB-13` narrowed, `CLT-STUB-9`, `-10`, `-12`; the lines waiting on `MCL-STUB-8`: decision 107, `opt-restart`'s `map`) | done 2026-12-04 (taken whole, decision 114): three fresh reviewers, the review list accepted with four rewordings, 21 findings fixed with their tests (the map still under a hosted dialog and the first graphics option, Save's GENRLTXT 351 play's own box, `cross-lane`; design §47); `opt-restart-hot` masked (4 of 5 exact), `scn-save`'s bar compared (17 of 17); every recipe played again under Wine (102, all as kept, six after a second play); `drawn` 979 of 1 056 shots drawn, 963 exact; log "M5 T7" |

**M5's review list** (the agent's calls, *provisional*, for T7; gathered at T7 from the
decisions and the log's marks):

1. (T1a) The names `Over`, `DrawnStart`, `played`, `restarted`; `h3-content` a dependency of
   `h3-map-client` (the ids).
2. (T1a) A timed game's turn starts its whole time again at a load (the journal's elapsed time is
   not in a save).
3. (T1a; T7: told) A drawn starting hero outside the restarted player's offer left to the draw,
   a line on standard error saying so.
4. (T1b) The stub's id 17 (16 kept for the score, then unused: decision 109).
5. (T1b) A timed turn's clock runs under a hosted dialog, its expiry seen once it closed; the
   map's key repeats left on under it; the inputs after a close dropped.
6. (T1b) The composite under a hosted dialog drawn and uploaded whole (the map's partial uploads
   start whole again after it); the arrow drawn at the mouse, or the hardware cursor set to it.
7. (T1b) Save's screen a second element hosted as the system options are (its game `Game` with
   `played`, the shape a load gives back).
8. (T1c1; reworded at T7) The replay's play: seed 0 (`REPLAY_SEED`), the run's settings the
   recipe's registry (`--settings`, since T2b1) at the first play, at each later play the
   settings the last play left (its dialogs and pokes; T7, A6), a poke of a setting's address the
   dialogs' setting, reaching play when a dialog closes (later than the original's poke; every
   recipe's pokes come before a dialog).
9. (T1c1; reworded at T7) The replay's waits: a wait whose timeout is 0 takes the steps at the
   next (at most 8 in a row); play given the recipe's point from its start (`Steps::pointer`,
   since T2a); the keys `h3_sdl::Key` lacks `Key::Other` for hotkeys, a typed one into a hosted
   dialog a stop (decision 117).
10. (T1c2, T4a, T5b; decisions 102, 107) The in-play masks as measured: `opt-first`'s twelve
    boxes (the unicorn's to x 192 before a `load` clip), `adv-begin`'s gold number,
    `scn-save-none`'s `back` widened to its run's draws, none for a hot seat's begun map (under
    its box).
11. (T2a) The shell's music starts with the map's clock, 100 ms after the original's (inaudible
    in the comparisons).
12. (T2b2; changed at T7) The help popup's mouse point kept from every input, a box's
    included, the host's mouse given at the dialog's open (decision 115).
13. (T3b) A restart's play: the loading screen and its fade as a begin's (no menus' music: the
    map's track plays on, CLT-Q185), the next seed the last one's plus one (a replayed load's the
    save's plus one, T7).
14. (T4a; decision 102) The save recipes list the load's three made saves; on the map both park
    the pointer at (700, 300).
15. (T4b; decision 104; reworded at T7) No free-space check: a write failing for room gives
    GENRLTXT 709 over the screen, another failure is told on standard error and play goes on
    (CLT-Q186 (a)); GENRLTXT 351 play's own box after the screen's close and a whole redraw
    (decision 116: the bar emptied, the hint read again at the box's close).
16. (T5a; decision 106) A clip across play's start: the shell's frames to the black, play's from
    it, play's first frame checked for the screen, the clip's limit counted again from the black
    (said in the code at T7); a hot seat's load and its restart under the screen's names.
17. (T6a; decision 110) The end facts (`over:lost:<x>,<y>`, `over:won:…`): play's steps from the
    first poke to them passed over, the fade's map masked; the lost screen's 1.5 s sleep on the
    window's own clock, the replay's a step as the harness's.
18. (T6b; decision 112) The won screen's player and score: the last view's human's when scored,
    else the first scored human in colour order.
19. (T6b; decision 113) The won clip through the start's picture; frame 0 decoded again at the
    first due tick and `hsAnim`'s last frame never shown in the original's profile alone
    (CLT-Q31's class).
20. (T6b; decision 113) The entry: the layout's dialog, its status line's box filled black; a
    single scenario's name empty in the original's profile, its colour's name in the client's
    (CLT-Q100 (b)).
21. (T6b; decision 113) "Win Scenario" looping through the entry and High Scores, its track
    replayed at each pass in the window; High Scores loads every creature a score can earn;
    `high_score_newest` kept across openings; no cheat flag or percent in the scores file.

## Decisions 79 to 83 and 101 to 117 (moved 2026-12-04, M5 T7)

Moved out of `E27-game-shell.md` on 2026-12-04 (M5 T7, the epic's closure), verbatim: M5's
decisions but 84 to 100 (above, moved at M5 T4a).

The user, 2026-12-01 (M5 T0, once the shell hosts play; `CLT-Q174` to `CLT-Q177`):

79. **Play hosts the shell's dialogs** (CLT-Q174 (a)): play's API (`h3_map_client::play`) gains a
    small trait through which the shell hands play its in-play dialogs (the system options, Save's
    scenario screen) as elements play hosts over its running map, as it hosts a battle (the map's
    animations go on under them, `adventure_tick`, design §4.2; a misreading: the map stands still, decision 116); the dialogs' code is the client
    lane's, play's change built by this lane `cross-lane` in `h3-map-client` with the user's
    consent (the map-client lane's inbox told). Not chosen: play ending and resumed by the shell;
    the map-client lane building the dialogs from this lane's models.
80. **A scenario's end: the boxes play's, the screens after it the shell's** (CLT-Q175 (a); the
    original's split, design §5.1 to §5.3): every box in play (GENRLTXT 96, 6, 7, 8, 9, the
    conquest's 660, §5.2's conditions' texts once E10 increment 2 tells them) is the map client's,
    as `MCL-STUB-4`'s warnings already are; play then ends with the result (a new `End`, M5 T1)
    and the shell shows the lost or won screen, the score screen, the entry and High Scores. The
    `end` group's box shots are the map-client lane's to compare (its inbox). Not chosen: the
    shell drawing the boxes over play's last frame.
81. **The end screens built before E10's score** (CLT-Q176 (a)): the lost and won screens, the
    entry and High Scores built and compared now; the score's values the engine's once E10
    increment 2 reports them (CLT-Q105), a `CLT-STUB` until then (`CLT-STUB-16` planned at T6); M5
    may close with it named. Not chosen: the won screen waiting for E10; the formula in the shell
    meanwhile.
82. **A loaded game played in M5, its humans as saved** (CLT-Q177 (a)): play's entry for a loaded
    game (`save::Loaded`) built by this lane `cross-lane` in `h3-map-client` (T1), Load Game's load
    played from it (T5); a load whose names change the humans (CLT-Q160 (a), CLT-Q170 (a)) keeps
    the notice until the adventure lane's step (`CLT-STUB-13` narrowed). Not chosen: the task
    waiting for the engine's step; outside M5.
83. **M5's tasks in the order proposed; T1's cut at its start** (the user, as recommended for the
    order; T1's cut, offered as the API first and the replay into play second, or whole, left to
    T1's start after a measure of the code).

The user, 2026-12-01 (M5 T1a's start):

**Decisions 84 to 100** (M5 T1 to T3: the tasks' cuts and what their measures found) were moved
verbatim to `E27-archive.md`, "Decisions 84 to 100" (2026-12-03, M5 T4a: the epic past its size
aim); `git grep -n '^88\. ' docs/epics/E27-archive.md` finds one. Those T4 on builds on: 87 and 88
(the replay into play's headless window; a single game's first box passed over, `MCL-STUB-8`), 90
(play's own differences the map-client lane's), 93 and 95 (play's host under a hosted dialog: the
arrow, the hardware cursor, the samples), 99 (play shows the close's redraw before an ending
close).
101. **T4 cut in two** (as recommended, the user at its start): T4a the save mode drawn and
    pressed over play (16 rows over the name's strip and edit, a row's name into the edit, the
    keys, Delete the edit's, the game's panel with no save selected, CLT-Q108 (b), Back, Save's
    name and its overwrite question both ways; exact against `scn-save`'s first ten shots and
    `scn-save-none`'s three; the name confirmed shows the client's notice, `CLT-STUB-17` narrowed
    to the write); T4b the save written (`<name>.GM<n>` by the humans at the begin, CLT-Q169 (b)),
    the free space's check (GENRLTXT 709), GENRLTXT 351, back to play, the name kept for the next
    visit (`scn-save`'s last seven shots, the save loads, `CLT-STUB-17` lifted). Not chosen: T4
    whole.
102. **The save recipes over the client's saves, parked off the map's edge** (the agent's,
    *provisional*, M5's review list; found at T4a's first measure): `scn-save` lists the load's
    three made saves (`scn-load`'s makers) in place of the user's own of a random map, which no
    client's save can name; on the adventure map both save recipes park the pointer at (700, 300)
    as the options' (the runbook's table), since at (790, 300) play's edge scroll (16 pixels)
    scrolls the view under the dialog where the original under the harness does not. Both
    re-recorded under Wine (two runs alike); `scn-save-none`'s `back` masked as `opt-first`'s
    `map`, widened to this run's draws (the town, the hero, the 500 gold of the starting bonus).

The user, 2026-12-03 (M5 T4b's start):

103. **T4b taken whole** (the user; recommended: cut in two, the first save written and its box,
    then the second visit). Not chosen: the cut.
104. **The save's want of room, a failed save and the status bar** (the agent's, *provisional*, M5's
    review list; design §46.3): the client asks no free space (a dependency it has not got): a
    write failing for room gives GENRLTXT 709 over the screen, which stays, after the overwrite
    question where there was one; another failure is told on standard error, the screen closed
    and play going on (the original's failed save shows nothing). The status bar under GENRLTXT
    351's box (the original's full update empties it) and the hint after it with no move are
    play's: masked in `scn-save`'s four map shots, the map-client lane's inbox (decision 90's
    way).

The user, 2026-12-03 (M5 T5's start):

105. **T5 cut in two** (as recommended, the user at its start): T5a the load played (the window:
    a load that keeps the save's humans restored into play, its seed the save's, a load's
    restart; the notice kept for a load whose names change them, `CLT-STUB-13` narrowed; the
    replay: a load's play at the black; `scn-load`'s `load` clip and `map` drawn and measured);
    T5b the comparisons (`scn-load`'s `load` clip and `map` masked as `opt-first`'s `map`,
    re-recorded under Wine, exact). Not chosen: T5 whole.
106. **A clip across play's start; a hot seat's load's names** (the agent's, *provisional*, M5's
    review list; found at T5a's first measure): a `clip-until` for a screen of play's begun on the
    loading screen keeps the shell's frames up to the fade's black, where play goes on with the
    step (its first frame the black's, checked for the screen as the original's check after the
    tick that reached the black): every such clip at the original's frame count and times
    (`scn-load`'s `load` 5 800 to 6 000; `adv-begin`'s, `scn-begin-filter`'s;
    `adv-hotseat-begin`'s `load` and `turn` exact). A hot seat's load that keeps the save's
    humans plays under the screen's names (the original's records take them, CLT-Q160 (a)), a
    restart under them too.

The user, 2026-12-03 (M5 T5b, on its first measure):

107. **The begun games' first box waits on `MCL-STUB-8`** (as recommended): the original's `map`
    of a begun game, and its `load` clip's last frame, show the map's first box (its day-1 timed
    event: Arrogance's in `adv-begin` and `scn-begin-filter`, A Warm and Familiar Place's after
    the cover's OK in `adv-hotseat-begin`), which play does not show yet. The engine's draws are
    masked as measured (*provisional*, M5's review list: `opt-first`'s twelve boxes, the
    unicorn's 6 pixels wider; `adv-begin`'s gold bonus, `CLT-STUB-9`; none for the hot seat,
    whose map lies under its box) and recorded; those lines wait on the stub, as `opt-restart`'s
    `map` does. `scn-load` (a load: no first box) exact. Not chosen: closing the box first in the
    two single games (`press:ok`, the map shot after it, the box masked in the clip).
108. **Move Hero under play's fade, fixed here `cross-lane`** (as recommended): the original
    draws the fade's two frames before the start's selection sets Move Hero (its horseman shown,
    blank once the map is whole), as under a hot seat's first cover (E24 M5 T9b); play's fade
    (built by this lane, decision 89) draws Move Hero enabled (`window::fade_in`), the map-client
    lane told. Not chosen: the map-client lane's inbox, the clips waiting.

The user, 2026-12-03 (M5 T6's start):

109. **T6 cut in two** (the agent proposed three: the lost screen, the won screen, the entry and
    High Scores; the user chose two): T6a the end's path (play's game over to the shell's screens
    after play), the recipes' end facts and the lost screen, exact against `end-lost-week` and
    `end-lost-skip`; T6b the won screen with the engine's score (E10 T10c's `GameState::score`:
    `CLT-STUB-16` not needed, the Grail's + 25 the engine's `ADV-STUB-23`), the entry and High
    Scores, exact against `end-conquest`, `end-score-press` and `end-eleventh`. Not chosen: three
    tasks; the lost and won screens together.
110. **The recipes' end facts; the lost screen's sleep on the frozen clock** (the agent's,
    *provisional*, M5's review list; T6a): the end recipes poke the original's state, which the
    engine's game cannot take, so each names its end in a step of the viewer's alone,
    `over:lost:<x>,<y>` after the last box's OK (the harness passes it over): the replay's play
    passes over the steps from the first poke that is not a setting's (the boxes are the map
    client's, decision 80; an input's step moves the clock, a passed press moves play's pointer
    to the facts' point) and ends there, lost, at the last passed input's time; the fade's map is
    masked as `opt-first`'s `map` (the hero list's bars and the hint bar too). On the harness's
    frozen clock the lost screen's 1.5 s of real-time sleep end at the next reading, which shows
    the end fade's black and takes the clip's first wait (*recorded*: Wine draws nothing while
    the game sleeps, and the harness moves the clock on a step; every 10 ms run since M1 T2);
    the window sleeps its 1.5 s on its own clock. Not chosen: re-recording at 5 ms steps (one
    run of four had no step's lag: not stable).

The user, 2026-12-03 (M5 T6b's start):

111. **T6b taken whole; a hot seat's first box passed over** (the agent proposed two tasks, the
    won screen with its score, then the entry and High Scores; the user chose one): the replay
    passes over a hot seat's first box (its day-1 timed events, `MCL-STUB-8`) after its first
    cover's input as decision 88 a single game's (`h3_client::replay_play`: the first `press:ok`
    that finds no box while at most the covers' inputs were given, one in a hot seat), so
    `end-score-press` plays on to its end facts and `opt-restart-hot` past its first box; lifted
    with `MCL-STUB-8`. Not chosen: waiting for `MCL-STUB-8`; the cut in two.
112. **Play's game over carries the day and the score** (the user's consent, `cross-lane` in
    `h3-map-client`): `End::Over(Over)`, the result, the day (`GameObservation::day`) and the
    screen's player's colour and score (`GameObservation::score`, E10 T10c: the last view's
    human's when scored, else the first scored human in colour order, *provisional*); the
    window's won screen shows them with the setup's difficulty. Not chosen: a request in the
    map-client lane's inbox, the won screen on a placeholder meanwhile.

The agent, M5 T6b:

113. **The won screen as recorded** (*provisional*, M5's review list): clip 35's two parts
    through the start's picture (`Part::Win`, `Part::WinLoop`, `Picture::win`; the loop past its
    ring frame by `h3_smacker::Reader::ring_back`), the ten texts the caller's draws over the back
    buffer (`Op::Texts`); the open at the end fade's black's reading (frame 0, the texts, the
    whole screen); frame 0 decoded again at the first due tick and `hsAnim`'s last frame never
    shown (the loop's rectangles, none yet) in the original's profile alone (CLT-Q31's class:
    fixed in the client's); a key but F4, a press or a release ends it; the entry the layout's
    dialog (`[won.entry]`, its status line's box filled black, *recorded*), its name a hot
    seat's typed one, a single scenario's empty in the original's profile and its colour's name
    in the client's (CLT-Q100 (b): the client has no player name); the fade from the click's
    reading; the row entered as High Scores opens after it (`Scores::enter`, CLT-Q99) and written
    then, `high_score_newest` kept across openings (`Scores::keep`); "Win Scenario" looping
    through the entry and High Scores (no menus' music asked for there); the loop's track
    replayed at each pass in the window; High Scores loads every creature a score can earn; the
    end facts `over:won:<x>,<y>:<days>,<base>,<total>,<difficulty>`, the name and the land the
    game played's. Not chosen: the cheat flag and the percent in the client's scores file.

The user, 2026-12-04 (M5 T7's start):

114. **T7 taken whole, as M4 T6** (the agent proposed three parts: the reviews to the user's
    checkpoint; the fixes, the replay under Wine and the gates; the closure): fresh reviewers by
    area one after another (the system options and Restart; Save and Load in play; the end
    screens), the user's answers, a fixer, every recipe played again, M5 and E27 closed in one
    session. Not chosen: two or three parts; the reviews with the replay first.

The user, 2026-12-04 (M5 T7, at the reviews' end):

115. **M5's review list accepted with the reviewers' changes; every finding fixed in T7** (as
    recommended): items 8, 9, 12 and 15 reworded (12 a fix: the dialog given the host's mouse at
    its open), the others kept with their notes; the reviewers' findings A2 to A7, B1, B3 to B7,
    C1 to C7 fixed or written down here with their tests (design §47).
116. **The map under a hosted dialog: still as the original, a graphics option; the edge scroll
    stopped always** (CLT-Q184, the user's own answer): under the system options, Save's screen
    and their boxes play runs the tick alone in `faithful` (the default and the comparisons'
    setting); the first graphics option keeps the objects' step and the idle redraws going under
    them; the edge scroll and a turn's expiry wait for the close in every setting. Built
    `cross-lane` in `h3-map-view` and `h3-map-client` (A1), with the host giving the dialog its
    mouse at the open (A3, B4) and Save's GENRLTXT 351 shown as play's own box after a whole
    redraw (B2, the agent's reading of the answer); the end boxes' stillness the map-client
    lane's inbox. Design §4.2 and decision 79's "the map's animations go on" corrected. Not
    chosen: the original's stillness in both profiles with no option; the map-client lane's inbox.
117. **Typed keys, the music across Restart, a failed save, the lose screen's wait** (as
    recommended): the replay into play stops at a typed character `h3_sdl::Key` cannot name
    (B1, no silent drop); CLT-Q185 (a): no "MainMenu" at Restart's loading screen, the restart
    path's music read from the executable; CLT-Q186 (a) and CLT-Q187 (a): copied, as built.
