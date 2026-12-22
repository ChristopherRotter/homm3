# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 to T5 done** (the army's parts, the
  recruit dialog, the hero screen, the meeting and a garrison's exchange, the spell book and the
  casts); **T6** (the other visit windows, cut by window 2026-12-16): **T6a to T6d done** (the
  Shipyard, the University, the map Tavern, the market). Each piece in the epic's M6 task list;
  this file's record of them until T6e in `QUEUE-ARCHIVE.md`.
- **T6e done** 2026-12-22 (the Hill Fort: `h3_ui::hill_fort`, `h3_map_view::hill_fort`,
  `crate::hill_fort_play`; no engine change; `MCL-STUB-7` narrowed; design §6.41). **MCL-Q229,
  Q230 and Q231 answered (b)** by the user 2026-12-22 and built: play shows none of the original's
  three oddities (the second price left behind, the item kept from the last window, the
  background's own blue), the recordings keep them. MCL-Q215 (the same blue at a meeting with an
  ally) is still open to the user.
- **T6g done** 2026-12-22 (the view of the world: `h3_map_view::world`, `crate::world_play`,
  `MCL-STUB-109` lifted, `MCL-STUB-120` the footprints on its minimap (the wire's, told to the
  adventure and server lanes), `-121` the puzzle map's button; design §6.46, §6.47). **MCL-Q245
  to Q247 (b) and Q248 (a) answered** by the user 2026-12-22: as built; **MCL-Q249 (b)** (an
  explored hero's tile under `strict-fixed`) queued ("The profiles' next pass").
- **T6f done** 2026-12-22 (the Altar of Sacrifice with its level-ups over it: `h3_map_view::altar`,
  `crate::altar_play`; no engine change; `MCL-STUB-7` narrowed, `MCL-STUB-115` the Spell Book pressed
  at the Altar; design §6.43 to §6.45). **MCL-Q235 to Q239 answered** by the user 2026-12-22 and
  built: (a) the bar's most, (b) everything's button by the worn ones too, (b) Escape is Done, (a)
  the moves after the leave, (a) the arrow at the creatures' screen.
- **In progress in parallel** (the user's instruction of 2026-12-21; a builder a branch, one
  integrator; the queue's T6 to T8): **T6h** the gain's combination question and the army dialog's
  right presses (`map-client/e24-m6-t6h`), **T7** the whole game (`-t7`), **the closure's fixes**
  (`-t8-host`, `-t8-map`). **Next:** their pull requests as they finish, then T8's rest (the
  closure).
- **Left for M7** (told in sub2's inbox): a Conflux's Marketplace has no button 18 in the original,
  ours shows it.
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q280**, **MCL-STUB-140**
  (the free numbers below them are the parallel branches'). Done tasks in full:
  `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the queue's done tasks:
  `QUEUE-ARCHIVE.md`.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** T6g's **#1779** (`map-client/e24-m6-t6g`) and, stacked on it, T6f's
  **#1783** (`map-client/e24-m6-t6f`, contains #1779), neither `cross-lane`: watch them until they
  merge, then correct this line (T6e's #1777 merged 2026-12-22).

## Recent sessions

- **2026-12-21 night to 12-22, M6 T6e, T6g and T6f** (in parallel with T6h, T7 and the closure's
  fixes, by the user's instruction; one VM, a worktree and a Wine instance each). **T6e:** one
  builder made T6e whole (the log's "M6 T6e"): 39 recordings exact twice, `hill-fort.window.txt` 36
  of 36 frames exact, three questions, no stub, no engine change. The integrator: their answers
  built (each (b)), `master` merged (#1763 to #1773; its one break: the Hill Fort's viewer writes
  through `h3_battle_client::writes`, E22 M4's gate), five traps, this file and the queue trimmed
  into `QUEUE-ARCHIVE.md`, the lane inbox's M6 entry taken, the pull request. **T6g:** one builder
  (the log's "M6 T6g"): 35 recordings, 32 exact, three off by the level button's 1 024 pixels
  (MCL-Q248), `world.window.txt` 102 of 102; the integrator: T6e and `master` merged, four traps,
  `MCL-STUB-120`'s need told, the pull request. **T6f:** one builder (the log's "M6 T6f"): 32
  recordings of 201 shots exact twice; the integrator: T6g merged, MCL-Q236 (b) and MCL-Q237 (b)
  built, `altar.window.txt` extended and exact, four traps, the pull request. The VM restarted once
  (13:42; nothing lost).

- **2026-12-21 evening, M6 T6d3b** (17:42 to ~23:00). The PC's originals staged first (the usual
  list, `games/`, `maps-installs/`, `shell-videos.vid`, `tavern-videos.vid`); #1736 found merged
  (`master` 4f98936); Wine set up with the three video archives. **T6d3b taken whole by the user**
  (three offered: whole, drawn first with the recordings next, whole with kind 0's screens 0 and 2
  from the town); **MCL-Q228 answered (a)**: SoD's fifth misc position not shown. One worker built
  it (~4 h over two runs: stopped by a server stop at ~21:39 after its checks, resumed at 22:15 for
  `master`'s merge, the verify and its report): 47 recordings exact twice, coverage 100 %,
  verify-once clients verified code 08f99c8 on d807b7d. The lead: six traps (one merged into "The
  sandbox's disk fills"), HANDOFF/QUEUE/epic line, the PR. A slip at the start: `git log` and
  `status` in the user's repo folder (no lock: checked at once; `.git/index` rewritten).

- **2026-12-21, M6 T6d3a** (from 08:58 to ~17:30, a stop between). The PC's originals staged
  first (the usual list, `games/`, `maps-installs/`, `shell-videos.vid`, `tavern-videos.vid`);
  #1735 found merged (`master` 13a850a); the clients baseline verified there (light gates); Wine
  set up with the three video archives. **T6d3 cut by the user by screen** (three offered):
  T6d3a the Black Market this session, T6d3b the town's screen 3 next. One worker built it
  (design §6.39, the log's "M6 T6d3a"): stopped mid-run by the account's usage limit and a VM
  restart (its work pushed), resumed with `SendMessage` for the checks. MCL-Q227 (its question)
  answered (a) by the user; five traps by the lead. A slip at the start: `git log` and `status`
  in the user's repo folder (no new lock: checked at once).
