# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell: done** (2026-12-04, M5 T7; `docs/epics/E27-game-shell.md`, its open
threads in "Placed at the closure"). **Next: E28 M1** (from T2 or T3 on), **E32 M1** beside it or after
it, and what remains of **E22 M4**; E29 (refined
2026-11-30) after E24. The original files: stage them from the user's `original-data/` (one large
file per staging call; the user's computer must be online; the HANDOFF's list); never from the
installation. The client's gates: `clients/scripts/check.sh`, the real-asset gate `cargo run -p
h3-battle-client -- gate` from `clients/`; the harness's runbook: `clients/capture/README.md`.

**E28 M1 — The account and the ladders in the window** (`docs/epics/E28-ranked-play.md`, "M1": each
task's scope in full, with its "Sounds:"; the exit after T7):

- **T2 — The online model, pure** (`h3_view::online`, a headless driver). Synthetic data suffice.
  Status: `ready` (T1, the player's folder, is done with E22 M4).
- **T3 — HotA's lobby scouted** (a table from public pages and the user's screenshots; the user
  picks). No files needed. Status: `ready`.
- **T4 — The look, by stills, then the user.** Needs the user's files. Depends on: T3.
- **T5 — The frame and the login.** Tests synthetic, the look needs the user's files. Depends on: T2,
  T4, and E24 M8 T7c's merge in the same dialog.
- **T6 — Ladders and leaderboards.** As T5. Depends on: T5.
- **T7 — The closure** (a reviewer agent, a hand-test kit, the checkpoint, M2 refined). Depends on: T6.

**E22 M4 — The clients' package** (`docs/epics/E22-packaging-hosting.md`, "M4"; T1 to T5 and T7 built
2026-12-22, `E22-log.md`; no sounds):

- **T6 — The user's Windows machine**: the epic's five steps (the package's zip from
  `packaging/client/archive-client.sh x86_64-pc-windows-gnu`, or from a dry run's artifact `release`), then the
  checkpoint. Needs the user, their installation. Status: `ready`.

**E32 M1 — The modern shadow in battle** (`docs/epics/E32-graphics-options.md`, "M1"; no sounds):

- **T1 — The options' home** (`Graphics` to `h3-ui`, `cross-lane`; the option and its key). Synthetic
  data suffice. Status: `ready`.
- **T2 — The look, by stills, then the user.** Needs the user's files. Status: `ready`.
- **T3 — Built** (the soft mask, the coverage plane, the cost measured). Depends on: T1, T2.
- **T4 — The closure.** Depends on: T3.

**From the inbox sweep of 2026-12-28** (each stands alone; the entries they come from are in the archive's first
block):

- **CLT-S1 — A random map at the shell's Begin (`CLT-STUB-12`); a proposal, not to be started.** The engine has
  the original's generator (E14, ADR-0029); the path, the refusals and the original's Begin are in the archive
  (2026-12-03, E14 T7f; survey `E14-generator.md` §1). *Scope:* the client workspace takes `h3-rmg` and
  `h3-pack-rmg` (its lockfile and, for the second, `clients.yml`'s two path lists: a `shared/` change); `h3-client` draws the
  Random choices from a seed, generates **off the window's loop** under the original's progress window, keeps the
  gzipped map, starts it as any map; GENRLTXT 750 to 752 for the failures; Show Random Maps lists what is kept;
  Save, Load and Restart find such a map again. *To settle first, with the user:* where the maps are kept (the
  original writes `random_maps\` in the installation, which we never do: the player's folder), whether a save
  holds its map, and whether E30's custom generator shows here too. A network host's panel (`MCL-STUB-50`) is a
  second task. *Sounds:* the progress window's sites in the ledger, to be read. *Needs* the user's files for the
  look. Status: `waiting` (the user plans it).
- **CLT-S2 — A load whose names change the save's humans is played (`CLT-STUB-13`).** `Loaded::played_as` answers
  with a game in every case: after the save's commands a `SystemCommand::HandOver` for each saved human without a
  name and a `TakeOver` (GAM-END-009) for each named colour that was the computer's, in the colours' order, both
  in the game's commands so that its next save replays them; a refusal (a defeated colour) keeps the notice.
  *Mind:* the take-overs come first, or a game whose last human is handed over ends; Restart begins with the
  save's own humans; a save made after it loads again. *Tests:* synthetic saves, single from a hot seat, fewer
  and more names. *Sounds:* none. No files needed; the look of two loads with them. The computer's colours stay
  idle until `MCL-STUB-5` is lifted. Agree with the map-client lane first: `save.rs` is changed by E24 too. Status:
  `ready`.
- **CLT-S3 — The load's screen shows the bonus drawn.** The original's load shows the game's bonus
  (`E27-design.md` §3.14, +0x1F864), ours the choice, so a Random one stays Random: `save::Drawn` takes the
  engine's (`GameState::bonus`, E10 T15a), an older save without it reads as before. *Sounds:* none. No files
  needed. The same file as CLT-S2, so together with it. Status: `ready`.

- **CLT-S4 — A human's side is asked at its automatic Ballista's turn in a whole game and at a server's duel
  (`CLT-STUB-19`, CLT-Q63 (a), BAT-Q65 (b)); `cross-lane`: adventure, server, map-client.** A battle fought in the
  client asks since 2026-12-28 (`h3-battle-client`'s `live.rs`; the flow: `E17-design.md` §12.19, the archive,
  2026-11-30). *Scope:* `h3-game`'s `state/battle.rs` (`asked`) marks human heroes' sides too; the host decides a
  handed turn (`BattleState::automatic_turn`) with Auto Combat off as well: the retreat test, `GameAsked`, Cancel
  `Automatic { ask_no_more: true }`, no `Automatic { ask_no_more: false }` (`h3-protocol`'s `session/game/auto.rs`,
  `h3-map-client`'s `host.rs`, `GameSeat`). *Mind:* `h3-sim`'s env's own answer (AI-Q53), the turn clock's run-out.
  It changes the state hash of every visible battle with a human hero: the adventure replays move, the three of
  `fixtures/replays/adventure/original/` too, which need the user's maps. *Sounds:* the box's buttons. Status:
  `ready`, with the user's consent to the cross-lane change.

## Inbox

Other lanes add entries here, the newest first. The client lane turns each into a task, or moves its detail into
[`NOTES.md`](NOTES.md) and keeps one line here while the work waits. The sweep of 2026-12-28 closed the rest
(`QUEUE-ARCHIVE.md`, its first block).

- 2026-12-29 (the hota lane, E34 M2 T2e; **M5, HotA in the client: art, town screens, battle**; **not to start before the user releases it at M2's checkpoint**):
  checked against plain HotA under Wine (E34 decision 6; the capture harness runs it, M1 T1c).
  - **Decoders first** (HT-67; `E34-installation.md` §4): `HotA.lod`'s hashed directory (`h3_harvest::hota::lod`
    reads it), 265 `P32F` pictures, 25 `D32F` DEFs, 30 DEFs whose frame `size` counts the header.
  - **Town screens** of Cove, Factory and Bulwark (HT-68): the drawing order is a table of 44 bytes a town
    (0x10646250), changed for Castle, Inferno and Conflux too; the places 0x10646204 (survey §2, "Read at
    M2 T2d1"); `HotA.dat`'s `Castles` files have coordinates and DEFs.
  - **Battle:** the creatures' sprites, three battlefields (HT-68), the shooters' melee button (HT-70, with
    the battle lane's HT-51), bad luck's sound and animation (`HotA.dll` 0x10142C06).
  - **The rest:** general and help texts (HT-49), quest log and keys (HT-70), main menu and loading screen
    (HT-71), HD's features on HotA's content with E29 (HT-72). `HotA.dll` skips parts of the game's music
    and volume code (`skip` in `hota-map.toml`: `play_music`, `music_fade_out`, `effects_stop_all`).
  - Each item is one of the survey's (`docs/rules/surveys/E34-hota.md` §6 names them, §1 to §3 hold what is known, "Read at …" what was read in code); the data are in `packs/hota/`, `docs/exe/hota-map.toml` names what `HotA.dll` changes in each function, and `docs/lanes/hota/TRAPS.md` says how to read it.
- 2026-12-29 (E33's refinement, ADV-Q82; **for E29's M1 T1**): E33 surveys its features itself, now
  (`docs/epics/E33-simultaneous-turns.md`, M1): simultaneous turns, the timers, the Tournament Rules, the PvP start
  options. E29's survey leaves them out, and its epic's words for them change when M1 starts: decision 1 (they come
  from E29's survey) and "What differs by mode" (HD+ under plain HD only). By the names in the 5.8 files the
  competitive timer and the contact checks of simultaneous turns are in `HD_HOTA.dll` alone, most tournament options
  in `HW_SOD.dll`, a few of them in `HW_HOTA.dll` too; the casual timer is in both.
- 2026-12-28 (the sweep): **a Windows run of the `net` tests in CI** is one commit on `shared/clients-windows-net`
  (a job of `clients.yml`, and `docs/05-testing.md`): it waits for the user's approval (SRV-Q44).
- 2026-12-28 (the sweep): **to see with the original's files**, since all was built on synthetic data: the lists in
  `E17-log.md` ("The inbox's battle window"), `E17-design.md` §12.21 and `E24-design-m6.md` §6.22, §6.48, §6.58;
  `h3drive.py drawn` and `h3shell.py drawn` first.
- 2026-12-28 (the sweep): **the next Windows hand test** looks at the shell's hand-over of its window at Begin: a
  focus lost and regained in play's first lines (E24 M5 T10a; the music was mended around it, design §5.48); the
  menus' music behind another window, on the scenario screen and after play ended with an error; the list's wheel.
- 2026-12-28 (the sweep; **for E29**): HD's menu is still to show and write the setting `wait_for_sounds`
  (`settings.toml`'s `[sound]` table; built, on by default; the archive, 2026-12-23, E24 M6 T9).
- 2026-12-28 (the sweep): **a spectator's screen** for whole games, if one is planned (E28's "Later"): the wire has
  it since v66 and v68 (the archive, 2026-11-14 and -15, E16 M5 T21a and T24).

- 2026-12-22 (the ai lane, E31 T7e, AI-Q100; **for your planning with the map-client lane's
  `MCL-STUB-5`; nothing blocks**): the computer player has two variants
  (`h3_game::computer::Variant`): the fair one, the game's default, which plays on what its
  player may know, and the faithful original, a game's option, which reads what the original
  reads, partly through the fog (AI-Q22, decision 3). The shell gives every colour no human holds
  to the computer (`begin.rs`) and names no variant, since the hot seat plays none yet. When it
  does, the option needs a home in the shell (a system option or the scenario's setup: the
  original has neither, so its place is yours and the user's) and in the save, fixed for the
  game's life. `h3-battle-client`'s `--sight` is fair by default already.
  *Its host: `h3_sim::computer::Host` (the archive, 2026-12-08, E31 T5c).*

- 2026-12-21 (E21's refinement; the ground laid by E22 M4 T4, 2026-12-22): E21 M2 needs `open <link>` on the
  command line (allow a browser's key; play a match by account), refusing a server key other than the
  pinned one; the links' form is E21's, your dialogs over it E28 M3. `h3-client open` takes and checks a
  link and answers "not yet" (`h3-client/src/link.rs`): what gives it work shows the player the server first,
  reads `accounts.txt` and `pins.txt` through `folder::own` alone, never in the working directory, which a
  browser chooses (`docs/06-security.md`), and needs `account` in `h3-client` (only `h3-view` has it).

- 2026-12-21, reworded 2026-12-22 (E28's refinement; E22): the TCP/IP path is built by the map-client lane
  (T7c to T7e, T8b), and `CLT-STUB-6` (`docs/stubs.toml`), narrowed to the other modes, leaves **Online** to E28; it
  needs no stub of its own. **What E28 builds makes the release's texts false**: they say that "Online", accounts and
  ranked play are not there yet (the changelog, `packaging/release/collect.sh`, `packaging/client/README.txt`,
  `crates/h3-server/README.md`). `packaging/tests/test_release.py` names them once the stub's reason no longer has
  Online, or `h3-client` has `account` (which only `h3-view` has today). By hand: the lists around that sentence, and
  `anonymous` in `packaging/server/server.toml`, whose comment says to leave it `true`.
  *Since E24 M8 T7c Online's hook into `multiplayer.rs` can be built (E28 M1 T5); `seats.toml`, the kept seats'
  tokens, lies beside `pins.txt` in the player's folder.*

**E17's leftovers** (placed at its closure, M7 T4, with the user): each waits for the work named;
the battle client's code is this lane's, so the lane builds it then.

- **CLT-Q4**, the background variants 0 and 1 (read from the wire since M7 T3b1): recorded once a battle has trees,
  mountains or dead vegetation around it (NOTES, "Battlefields and boats").
- **After a hidden battle's window** (Quick Combat) neither Eagle Eye's nor the captured artifacts' boxes show
  (`CLT-STUB-22`), nor is a combination asked before it (`MCL-STUB-125`, the map-client lane's stub): the timeline's
  `Hidden` takes the boxes, for both at once, with the map-client lane.
- **Waiting on other lanes** (their inboxes, 2026-11-05 and 2026-11-10): CLT-Q65 (b) (a whole game's
  learned spells), CLT-Q69 (a) (the start split: the engine's half is built, the server's hold of the session
  and the start marked on the wire are not); the client's side follows each. (CLT-Q63 (a): CLT-S4.)
- **The battle screen's unbuilt gaps** (read in part, not recorded; NOTES, "The battle screen"):
  the other pending spells of a melee strike, regeneration, the mana drain, Death Blow and
  Poison's damage, the Faerie Dragon's draw line, Fire Wall's burn and Land Mine's blast, the
  shot cursor's half damage, the "no free hex" message (an engine event first); taken when a
  recording needs one.
- **E29** (refined 2026-11-30,
  `docs/epics/E29-hd-mod.md`): the HD mod's content, after E27, split with the map-client lane by
  screen at its M1 checkpoint; M1 T1 (the survey) first.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
