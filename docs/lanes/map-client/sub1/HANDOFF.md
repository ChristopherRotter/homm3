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
  **v166**): the chat, the facts of the engine and the wire (§6.66, §6.67), the held artifact on both screens, the
  waits' switch, the held button, the book over the Altar, the own Shipyard from afar, each gain's question at its
  gift and a new game's over the loading screen, MCL-Q249 (b); merged as #1820.
- **T9's third**, `map-client/e24-m6-t9-swap` (`cross-lane` adventure and server, protocol **v167**, replay format 46):
  a swap with both backpacks full by one command (`MCL-STUB-142`, MCL-Q264; §6.68), a network host asked of its
  start's combination (`MCL-STUB-148`, MCL-Q265; §6.69). Built: **T9 done**.
- **The hand test of the kit `m6b` passed** (2026-12-23, 22:32; the log's "M6 T9's hand test"), with one decision: the
  start's combination is asked in the game, first thing in each player's own first turn (MCL-Q265 amended,
  `MCL-QUIRK-100`; §6.70), `map-client/e24-m6-start-question` (`cross-lane` client). **M6 closes upon the last merge** (the
  user, 22:40).
- **The specialists' Upgrade away from a town** (GAM-MAN-004; §6.71), found on no list at the closure:
  `map-client/e24-m6-specialist-upgrade` (`cross-lane` client for `Game::loaded` alone).
- **Next:** M6 archived (`QUEUE.md`), prepared on `map-client/e24-m6-close` and `shared/e24-m6-close`.
- **Stubs of M6 left**, none M6's to build (the epic's "The last task" takes them): `MCL-STUB-7`, `-102`, `-103`,
  `-108`, `-121`, `-125`, `-146`, `-152`.
- **Left for M7** (told in sub2's inbox): a Conflux's Marketplace has no button 18 in the original,
  ours shows it.
- **Beside it:** the lane (M8); M7 closed 2026-12-23, its sub-lane ended. The dialogs the town screen shows too
  are this sub-lane's (confirmed at T0): tell the lane's `QUEUE.md` each one's entry for a town
  when it merges (T1c2's, T2b's and T3a's facts told).
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q292**, **MCL-STUB-154**, **MCL-QUIRK-101** (free below them: Q266 to Q269). Done tasks in full:
  `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6); the queue's done tasks:
  `QUEUE-ARCHIVE.md`.
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** `map-client/e24-m6-start-question` (`cross-lane` client, #1828), the specialists' Upgrade,
  then the closure's two.

## Recent sessions

- **2026-12-23, M6 T9's third pull request** (one builder; the VM restarted twice, nothing lost that was committed). Ask first
  whether a case can arise: the trade's message had learnt the steps before it was clear that two artifacts one hero
  wears always change places, so that nothing is ever left in hand there; taken out again.

- **2026-12-23, M6 T9's second pull request** (several builders in worktrees; the VM restarted now and then, nothing lost). Its engine and wire
  part is this file's branch's (the log's "M6 T9 (facts)" and "(the second pull request)"). Two things to know: a stub's
  text named the wrong function (`minimap_draw` is 0x412C40), so read the site again before building to a stub; and an
  answered question's way can turn out not to reach its aim (MCL-Q264): try the hardest case on paper before the code.
  Protocol numbers were taken twice by others' merges: mine were settled last, on the lines `master` does not have.

- **2026-12-22 evening to 12-23, M6 T9** (a lead, six builders, a worktree and a Wine instance each; the
  server stopped once, nothing lost). The join: the held artifact's read had moved behind the wire on one
  branch while another computed two moves of the state, so the read carries them now (v162); #1800's rule that a
  box shows the mouse did not know the popup the right button holds. Tests where the parts meet:
  `play/tests/hosted.rs` (a listed hero's artifact held over the meeting, the held reads and the turn's end over a
  server, the popups and V over a server), `timeline/tests/sounding.rs` and `popups.rs` (a player's line, the
  turn's time and a kept message beside a spell's wait and a popup). Two registered late: `MCL-STUB-148`, `-149`.
