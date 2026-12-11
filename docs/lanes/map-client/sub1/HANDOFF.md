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
  Summon Boat's 336 free after its draw). **Next: T5d2** (Town Portal below Advanced: the
  nearest town, `hero_relocate`'s drawing read and built (Dimension Door's at T5e too), its
  refusals GENRLTXT 124 to 126, 136; recorded and compared): offer the user its cut if it looks
  big (the reading first).
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q218**, **MCL-STUB-109** (MCL-Q217 open).
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the
  queue's done tasks: `QUEUE-ARCHIVE.md` (T1 to T3 moved there at T4a, T4 at T4b4).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T5d1's #1641 (`map-client/e24-m6-t5d1`, `cross-lane`; #1633
  merged 2026-12-10): watch it until it merges. `master` merged in 2026-12-11 after #1640, #1635
  and #1639 merged (two conflicts: `h3-map-client`'s `texts.rs` doc, the server lane's inbox;
  both sides kept; the casts' and the town events' sequences drawn the same).

## Recent sessions

- **2026-12-11 night, M6 T5d1** (the PC's originals staged first, then offline; Wine set up
  beside the baseline): T5d cut in two with the user (two of three offered); the reading by the
  session (design §6.23) found the survey's and the engine's charge of Summon Boat's 336 wrong:
  MCL-Q216 asked at once, the user had it fixed inside T5d1 (`cross-lane`). One worker agent
  built it (about 3.5 h, 330 tool uses: the engine's fix and two replays re-recorded, twelve
  recordings each twice, the viewer's boxes, `casts`' mappings for T5f, every check); the
  session wrote the log and these docs and opened #1641. The VM restarted after the worker's
  report (nothing lost: everything pushed). A 1.6 GB ballast file (`/home/claude/t5d1-ballast`)
  keeps the original's disk check happy for further Wine recordings in this sandbox. A slip at
  the start: `git log` and `status` ran in the user's repo folder (no lock left).
- **2026-12-10 late, M6 T5c2** (the PC's originals staged first, the shell videos too; the PC's
  checkout was behind GitHub: #1624 merged there; the setup's clients baseline verified already on
  T5c1's merge). Cut with the user: taken whole, a cast closed and reported, the memory the map's
  alone. Built by one worker agent (code, tests, `book.window.txt`, design §6.22, all checks);
  the session merged `master` and wrote the log and these docs. A slip at the start: `git log`,
  `status` and `branch` ran in the user's repo folder again (no lock left).

- **2026-12-10, M6 T5c1** (two sessions at once; the PC's originals staged first each time, the
  shell videos too). The first cut T5c with the user, read (design §6.21), built the engine's
  damage (v137 then) and gave the book to one worker agent (32 recordings exact, the design's and
  runbook's docs). The second, started meanwhile, asked the cut again before it found the branch
  on GitHub (the first cut kept: the user told), merged `master` (E09 T88 had taken v137: the
  bump now v138) and wrote the log and these docs; the worker merged that, and the first opened
  #1624. A slip at the second's start: `git status`, `log` and `fetch` ran in the user's repo
  folder (no lock left; `FETCH_HEAD` written): read the branch list on GitHub before cutting,
  never in that folder.
