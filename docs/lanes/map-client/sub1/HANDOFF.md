# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 done** (the army's parts: T1a #1406,
  T1b1 #1416/#1427, T1b2 #1438, T1c1 #1446, T1c2 #1456); **T2 done** (the recruit dialog: T2a
  #1463, T2b #1470); **T3 done** (the hero screen, 2026-12-06 to -08: T3a #1483 (protocol v114),
  T3b1 to T3b3 #1489 to #1519, T3c1a #1525, T3c1b #1530, T3c2a #1541, T3c2b1 #1550, T3c2b2 #1552:
  the moves in play, the held reads the `Host` seam's G read `MCL-STUB-106`); **T4 done**
  2026-12-09 to -10 (the meeting and a garrison's exchange, each piece cut with the user: T4a the
  exchange hosted as the army dialog; T4b1 #1569, T4b2a, T4b2b, T4b3a #1592 (protocol v133),
  T4b3b #1601 (`cross-lane`, MCL-Q212 to Q215), T4b4 #1605 the meeting in play (taken whole by the
  user: `crate::meeting_play`, the held reads of the hero dropped on, design §6.20); the log's
  entries, design §6.15 to §6.20). **T5** (the spell book and the casts on the map) **cut at its
  start with the user** 2026-12-10 into six (the queue's T5: T5a the move, T5b the book's facts,
  T5c the book drawn, T5d and T5e the casts recorded, T5f play; the information spells left to
  E12): **T5a done** #1610 (`h3_ui::book`, `cross-lane` into the client lane's `h3-view`, the
  battle unchanged); **T5b done** (the user's choice: a query asked as the book opens,
  `GameQuery::Book`, **protocol v135**, `h3_game::GameState::book_spells`, GAM-SPL-002;
  `cross-lane` into the adventure and server lanes', their inboxes told). **T5c** cut in two by
  the user (2026-12-10, design §6.21): **T5c1 done** (#1624: the book drawn from the cast button
  and the hero screen with its boxes, 32 recordings exact; the damage the engine's, the user's
  choice: `BookSpell::damage`, **protocol v138**, `cross-lane` into `h3-battle`, `h3-game`,
  `h3-protocol`, their inboxes told); **T5c2 done** (taken whole by the user: the book in play
  from the cast button and C and the hero screen's Spell Book through `Session::book`,
  `MCL-STUB-104` lifted; a cast closed and reported, `MCL-STUB-107`; one memory per play session,
  the battles' link `MCL-STUB-108`; design §6.22, `book.window.txt` 61 of 61 frames exact): **T5c
  done**. **T5d** cut in two by the user (2026-12-11, design §6.23): **T5d1 done**
  (every case that shows only the book's close and a box: Fly, Water Walk, Summon Boat's chance
  and refusals, the ground's; twelve recordings exact; `h3_map_view::casts` maps the engine's
  refusals and failures to the same boxes for T5f; the engine fixed, `cross-lane`, MCL-Q216:
  Summon Boat's 336 free after its draw). **T5d2** cut in two by the user (2026-12-11,
  design §6.24): **T5d2a done** (Town Portal's four refusals below Advanced, GENRLTXT 126, 125,
  136, 124, each a free OK box; four recordings exact; `casts::refused` maps the engine's
  `NoPoints`, `NoTown`, `InBoat`, `Occupied` for spell 9). **T5d2b** cut in two by the user
  (2026-12-14, design §6.25): **T5d2b1 done** (the landing: `hero_relocate` 0x41D930's drawing
  read, built, `cast-portal-lands` exact; the harness's `[[cast]]` `to` and `revealed`;
  MCL-Q219 found by the reading and confirmed by a run not kept: the traveller lands lifted and
  learns no guild spells at the landing, answered (a)); **T5d2b2 done** (taken whole by the
  user: the engine's fixes, `cross-lane`: the caster no obstacle to its own town, `h3-adventure`
  `state/portal.rs`, TWN-TPT-002; the traveller learns no guild spells at the arrival, `h3-game`
  `guild::learn_garrison`, TWN-TPT-003, TWN-GLD-005; `cast-portal-in-town` exact;
  `cast-portal-guild` not kept, the book's Escape close to T5f; design §6.26): **T5d done.**
  **T5e done** 2026-12-15 (taken whole by the user, built in two parts: Dimension Door's and
  Scuttle Boat's target dialogs, their cursors and boxes 732, 71, 339, 126, 338, eight
  recordings exact, design §6.27; Town Portal's town list from Advanced, `h3_ui::town_gate`
  shared with the Castle Gate (sub2's inbox told), the caster's own town listed, four
  recordings exact, design §6.28; the engine untouched). **T5f** (play) cut in two by the user
  (2026-12-15, by target): **T5f1 done** (the casts without a target through the session:
  `Session::cast`, `casts::played` turns the engine's answer into the loop's `live::Cast`,
  `Loop::add_cast`; Visions' 66, Disguise no box (the adventure lane told), View Earth and View
  Air a notice `MCL-STUB-109`; MCL-Q217 (b) built (`Bugs::Fixed` sets the adventure cursor, the
  comparisons keep the original's); the book's Escape close; `cast-visions`, `cast-disguise`,
  `cast-escape` exact; `book-casts.window.txt` 178 of 178 frames exact; `MCL-STUB-107` narrowed;
  design §6.29). **T5f2 done** 2026-12-16 (taken whole by the user: the casts with a target in
  play; the targets by `GameQuery::CastTargets`, the user's choice, protocol v145, its answer
  with the refusal the original shows before the dialog, `cross-lane` server; MCL-Q220 (a)'s
  engine change, `ADV-QUIRK-86` registered by the shared #1713, `cross-lane` adventure; the
  door's and the scuttle's dialogs and Town Portal's list from Advanced in play;
  `cast-door-own` exact; `book-targets.window.txt` 222 of 222 frames exact; `MCL-STUB-107`
  lifted; design §6.30): **T5 done.** **T6** (the other visit windows) **cut at its start with
  the user** 2026-12-16 by window, the four the town shares first (the queue's T6): T6a the
  Shipyard's boat dialog, T6b the University, T6c the map Tavern, T6d the market, T6e the Hill
  Fort, T6f the Altar of Sacrifice. **T6a and T6b done** 2026-12-16 (taken together by the user,
  branch `map-client/e24-m6-t6ab`; `h3_ui::shipyard`, `h3_ui::university`; MCL-Q221 (a) built,
  `cross-lane` into `h3-heroes`; design §6.31, §6.32). **Next: T6c** (the map Tavern: the tavern
  dialog 0x5D7EC0 shared with the town's, its Thieves' Guild button at level 0, the inbox's
  2026-12-10 entry); cut it at its start with the user if it grows.
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q222**, **MCL-STUB-110**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the
  queue's done tasks: `QUEUE-ARCHIVE.md` (T1 to T3 moved there at T4a, T4 at T4b4).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** none (#1720, T6a and T6b, merged 2026-12-16, `master` ff823d0).

## Recent sessions

- **2026-12-17 night, M6 T6c1 — in progress** (the PC's originals staged first, plus a one-clip
  `original-data/tavern-videos.vid` cut from the user's `VIDEO.VID`: `TAVERN.BIK`, 876 388
  bytes, sha256 0b7321cc…; Wine's `VIDEO.VID` joins it by `H3_VIDEOS`). #1720 found merged
  (`master` ff823d0; the clients baseline verified there, light gates; the VM restarted once).
  T6c cut with the user (MCL-Q222, the queue's T6 entry): T6c1 with the rumours modelled in the
  engine first, both parts this session; the skewed text pick fixed in both rulesets. Branch
  `map-client/e24-m6-t6c1`. Plan: one worker for T6c1a (the engine's rumours, `cross-lane`
  adventure and server), then one for T6c1b (the dialog). If the server stops, resume the worker
  with `SendMessage` to its id. A slip at the start: `git log` and `status` ran in the user's
  repo folder (no new lock: checked at once). To do at the close: the server lane's inbox told
  of the flaky `h3-server` test `tests::clock::a_side_whose_chess_clock_runs_out_is_the_computers_the_attackers_turn_timer_stopped`
  (#1720's first CI run).
- **2026-12-16 afternoon to night, M6 T6a and T6b** (the PC's originals staged first, then
  offline; #1714 had merged, `master` dddaeaf; the clients baseline verified there; Wine set up).
  T6 cut by window with the user (four offered for the session); **the Shipyard and the
  University taken together**, one worker each. Part A (~3.5 h): `h3_ui::shipyard`, eight
  recordings exact, `shipyard.window.txt` 157 of 157; Build disabled shows only in the town's.
  Part B: the server stopped twice (VM restarts at ~17:36 and ~21:30), the worker resumed once
  with `SendMessage`; it pushed its last commit and `master`'s merge before the second stop, its
  report lost (the log's "M6 T6b" holds the record): `h3_ui::university`, thirty recordings
  exact, `university.window.txt` 61 of 61; the side check: Escape over Town Portal's list and
  the target dialogs was play's quit, fixed. **MCL-Q221** (the University's two refusals' order)
  answered (a) here by the user: the lead changed `h3_heroes::university_slot` (`cross-lane`,
  the adventure inbox told). The disk filled twice (`clients/target/llvm-cov-target` and the
  `incremental` dirs deleted each time). A slip at the start: `git log`, `status` and `branch`
  ran in the user's repo folder (no lock left: checked at once).
- **2026-12-15 night to 12-16, M6 T5f2** (the PC's originals staged first, then offline; #1702
  had merged; the clients baseline from 23:05). **Taken whole by the user** (four offered:
  three, two by spell, the engine first, whole); the targets by a new `GameQuery` (three
  offered: the query, a `Host` read with the wire stubbed, the book's answer). One worker agent
  built it; the session's server stopped after 1 h 40 min overnight (the engine, play, the
  recording and the window game pushed; the docs on disk) and the worker was resumed from its
  transcript at 09:15 (about 3 h more, two `master` merges: the protocol v143 and v144 taken
  meanwhile, v145 kept). The quirk flag's registry is shared: a `shared/` pull request (#1713)
  beside the lane's. A slip at the start: `git log` and `status` ran in the user's repo folder
  (no lock left: checked at once).
