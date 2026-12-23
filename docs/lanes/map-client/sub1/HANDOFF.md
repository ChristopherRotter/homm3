# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1 to T6 done** (the army's parts, the
  recruit dialog, the hero screen, the meeting and a garrison's exchange, the spell book and the
  casts, the other visit windows). Each piece in the epic's M6 task list; this file's older record
  in `QUEUE-ARCHIVE.md`.
- **T7 done** 2026-12-22: a hot-seat game that opens every window of M6, by a script and by hand in the
  window (`clients/map/games/windows-game*`; design §6.55). **T8, the closure**: seven reviewers' 65
  findings fixed, asked or stubbed, every branch merged (`map-client/e24-m6-closure`; §6.50 to §6.54,
  §6.56; the log's "M6 T8"). No engine change.
- **The hand test of the kit `m6a` passed** in all six parts (2026-12-22; the log's "M6 T8's hand test").
- **T9, the review list's known differences made the original's** (the user, 2026-12-22; `cross-lane`): five
  parts joined 2026-12-23 on `map-client/e24-m6-t9`: the windows (§6.57), the spell book, the casts and the
  view of the world (§6.58), what was never compared (§6.59), the network game's meeting and gifts (§6.60,
  §6.61; merged on its own as #1802) and `MCL-STUB-126` (§6.49). Engine: `h3_game::HeldArtifact::lifts`; wire:
  **v162**; merged as #1808.
- **T9's second pull request**, `map-client/e24-m6-t9-second` (`cross-lane` adventure, server and town, protocol
  **v165**): the chat, the facts of the engine and the wire (§6.66, §6.67), the held artifact on both screens, the
  waits' switch, the held button, the book over the Altar, the own Shipyard from afar, each gain's question at its
  gift and a new game's over the loading screen (`MCL-STUB-148` narrowed), MCL-Q249 (b). Built; its pull request is
  the coordinator's to open.
- **Next:** `map-client/e24-m6-t9-swap` (`MCL-STUB-142`) once MCL-Q264's open part is answered; then M6
  archived (`QUEUE.md`).
- **Stubs of M6 left** (the review list tells each): `MCL-STUB-7`, `-102`, `-103`, `-108`, `-121`, `-125`,
  `-142`, `-146`, `-148`, `-152`.
- **Left for M7** (told in sub2's inbox): a Conflux's Marketplace has no button 18 in the original,
  ours shows it.
- **Beside it:** the lane (M8) and `map-client-sub2` (M7). The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s inbox each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q292**, **MCL-STUB-154** (Q256, Q257, Q285, Q286, Q289 to Q291 used at T9). Done tasks in full:
  `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the queue's done tasks:
  `QUEUE-ARCHIVE.md`.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** none of this branch yet: the lead opens T9's (`cross-lane`: adventure, server) once the
  gates below are green.

## Recent sessions

- **2026-12-22 evening to 12-23, M6 T9** (a lead, six builders, a worktree and a Wine instance each; the
  server stopped once, nothing lost). The join: the held artifact's read had moved behind the wire on one
  branch while another computed two moves of the state, so the read carries them now (v162); #1800's rule that a
  box shows the mouse did not know the popup the right button holds. Tests where the parts meet:
  `play/tests/hosted.rs` (a listed hero's artifact held over the meeting, the held reads and the turn's end over a
  server, the popups and V over a server), `timeline/tests/sounding.rs` and `popups.rs` (a player's line, the
  turn's time and a kept message beside a spell's wait and a popup). Two registered late: `MCL-STUB-148`, `-149`.

- **2026-12-22, M6 T7 and T8** (a lead, seven reviewers, five fixers, one builder of T7 and of the
  merge; the server stopped once, nothing lost). T7's game found nothing new. The merge put the Hill
  Fort, the Altar and the view of the world through the fixers' shared pass, and every window game was
  played again on it: one script (`hero-screen`) fell to M8 T8b's last town box, answered now, its
  sibling `hero-artifacts` too. MCL-Q215 (b) and MCL-Q255 (a) answered by the user.

- **2026-12-21 night to 12-22, M6 T6e to T6h** (in parallel with T7 and the closure's fixes, by the
  user's instruction; one VM, a worktree and a Wine instance each). **T6e:** one builder made T6e
  whole (the log's "M6 T6e"): 39 recordings exact twice, `hill-fort.window.txt` 36 of 36 frames
  exact, three questions, no stub, no engine change. The integrator: their answers built (each
  (b)), `master` merged (#1763 to #1773; its one break: the Hill Fort's viewer writes through
  `h3_battle_client::writes`, E22 M4's gate), five traps, this file and the queue trimmed into
  `QUEUE-ARCHIVE.md`, the lane inbox's M6 entry taken, the pull request. **T6g:** one builder (the
  log's "M6 T6g"): 35 recordings, 32 exact, three off by the level button's 1 024 pixels
  (MCL-Q248), `world.window.txt` 102 of 102; the integrator: T6e and `master` merged, four traps,
  `MCL-STUB-120`'s need told, the pull request. **T6f:** one builder (the log's "M6 T6f"): 32
  recordings of 201 shots exact twice; the integrator: T6g merged, MCL-Q236 (b) and MCL-Q237 (b)
  built, `altar.window.txt` extended and exact, four traps, the pull request. The VM restarted once
  (13:42; nothing lost). **T6h:** one builder (the log's "M6 T6h"): thirteen recordings exact,
  `gain.window.txt` new; the integrator: T6f merged, three traps, four lanes told, the pull
  request.
