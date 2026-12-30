# Client lane — QUEUE

Pre-refined tasks of the client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E27, the game shell: done** (2026-12-04, M5 T7; `docs/epics/E27-game-shell.md`, its open
threads in "Placed at the closure"). **Next: E28 M1** (from T2 or T3 on), **E32 M1** beside it or after
it, and what remains of **E22 M4**; E29 M2 (below; T2 done
2026-12-29) after E24's last task. The original files: stage them from the user's `original-data/` (one large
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

**E29 M2 — The layouts at HD's sizes** (`docs/epics/E29-hd-mod.md`, "M2": each task's scope, dependencies and acceptance; the
facts: `docs/rules/surveys/E29-hd.md` §3; no new sounds):

- **T0 — `drawn`'s in-play recipes recorded again:** the inbox's entry of 2026-12-29 (the map client's integrator: 20 recipes, each with its cause; T2 found
  the same 20). *Acceptance:* as recorded, and exact where it was: the base of T1's acceptance. Needs the user's files. Status: `waiting` (what is
  left of E24's last task moves play again).
- **T1 — The size a value.** Status: `waiting` (for E24's last task, `map-client-sub1`; E29 decision 10), then after T0. Its `--size` ends
  `h3shell.py`'s leaving out of the larger sizes (`drawn_command`).
- **T3 — The full-screen class**, **T4 — The battle**, **T7 — HD's art**, **T8 — The closure.** Depend on: T1. The
  map-client lane's T5 and T6 (its inbox) after T3.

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

- 2026-12-30 (the map-client lane, E24 M8's close, `map-client/e24-m8-close`, `cross-lane` with the user's consent; **changed in your crates,
  for your review; nothing to do**): the Multiplayer dialog's stage 2 in the client's profile (MCL-Q122, Q123, Q125, Q127, each (b);
  design-m8 §8.71): "Server:" and the address, each time; a long list to its last game; a refused Host's boxes, 456 and the reason
  (`Told::NotHosted`, `Reason::Games`, `Reason::Hosts`). The original's profile, in which `net-*` and `mp-*` are drawn, is unchanged.

- 2026-12-29 (the map client's integrator, E24's last task): **`h3shell.py drawn` has 20 recipes not as recorded, 19 of them by `master` since your record of
  2026-12-04** (`opt-first`, `-rows`, `-bars`, `-questions`, `-load`, `-restart`, `-restart-hot`, `-quit`; `scn-begin-filter`, `-load`, `-save`, `-save-none`; `adv-begin`,
  `-hotseat-begin`; `end-conquest`, `-eleventh`, `-lost-skip`, `-lost-week`, `-score-press`). Nine recorded once more under Wine, the original's as kept, and compared: (1) outside
  the masks 34 pixels, the wood's and ore's digits, 0 elsewhere: the replays' seed draws another town now (a computer's kind is drawn first since 2026-12-10, GAM-SET-005),
  whose bonus is wood and ore; your masks cover only the old one's sulfur. Mask the whole resource bar, then record. (2) The first day's box shows in play since E24 M7
  T6c4: in `opt-restart`, `-restart-hot` and `scn-begin-filter` the object under the pointer keeps its hint in the status bar below the box, the original's is empty (222 to 231
  pixels). (3) `scn-load`'s `map`: a save made before any command shows that box again when loaded, the original's does not. (4) The 20th, `opt-blue`, is E24 L6's (the
  epic's log, "The first pull request"). The whole family writes 13 GB of frames: run it by `--group`, delete between.
- 2026-12-29 (the map client's sub-lane 1, E24's last task, second half, `map-client/e24-last-b`, `cross-lane` with the user's consent; **changed in your crates, for
  your review**): (1) **the music is decoded as it plays** (`h3_battle_client::tracks`: the map's, the battle's and the shell's; it began about 180 ms late); each battle draws its own
  start sound and track. (2) The scenario screen has an in-play mode, the scenario information (`h3_view`'s `shell/scenario/informing.rs`, `in_play/informing.rs`). (3) A box's pictures hold
  their texts over every screen (`h3_ui::message::Open::with_helps`), and a held text ends at either button. (4) A Host the server refuses says why in a box. (5) `settings.toml`:
  `road_step_sounds`, off by default; `--wait-for-sounds` lies over the file's word alone. (6) A recipe's replay plays the computers in the call.
- 2026-12-29 (the map client's sub-lane 1, E24's last task, `map-client/e24-last`, `cross-lane` with the user's consent; **changed in your
  crates; for `CLT-S2`, which can begin**): `MCL-STUB-5` is lifted, so "idle until `MCL-STUB-5`" no longer holds. The save keeps the computers and their
  memories (`Save::computers`, `play::Game::computers`; an older save loads): where a human takes a computer's colour, drop that colour's memory. Load
  still runs the commands twice. The computer variant is `settings.toml`'s `[game] computer`, edited by hand. A key file that binds P, I or D on the map
  now conflicts with the puzzle map, the options and the dig.

- 2026-12-29 (the hota lane; **released by the user**, E34 decision 13, HTA-Q5; **batch C, start now or after E28 M1, as the user says**): HotA's art and battle, C1 to C5 of
  `docs/epics/E34-hota.md`, one checkpoint at its end. **C1 first and merged early** (the map-client lane waits for it). C5
  waits for the battle lane's B2. The three town screens are **not** yours (the entry of T2e said so by mistake): the
  map-client lane's. Known already: bad luck's sound and animation 0x10142C06; `HotA.dll` skips parts of the game's music
  and volume code (`skip` in `docs/exe/hota-map.toml`). Before it: the epic's "Working side by side", `docs/lanes/hota/TRAPS.md` (reading `HotA.dll`), HotA's staging set (`docs/rules/surveys/E34-installation.md` §7).
- 2026-12-28 (the sweep): **a Windows run of the `net` tests in CI** is one commit on `shared/clients-windows-net`
  (a job of `clients.yml`, and `docs/05-testing.md`): it waits for the user's approval (SRV-Q44).
- 2026-12-28 (the sweep): **to see with the original's files**, since all was built on synthetic data: the lists in
  `E17-log.md` ("The inbox's battle window"), `E17-design.md` §12.21 and `E24-design-m6.md` §6.22, §6.48, §6.58;
  `h3drive.py drawn` and `h3shell.py drawn` first.
- 2026-12-28 (the sweep): **the next Windows hand test** looks at the shell's hand-over of its window at Begin: a
  focus lost and regained in play's first lines (E24 M5 T10a; the music was mended around it, design §5.48); the
  menus' music behind another window, on the scenario screen and after play ended with an error; the list's wheel.
- 2026-12-28 (the sweep; **for E29 M3**, HD-70): HD's menu is still to show and write the setting `wait_for_sounds`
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


Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
