# Map client sub-lane 1 (`map-client-sub1`, E24 M6) — HANDOFF

Read after `docs/HANDOFF.md` and the lane's `docs/lanes/map-client/HANDOFF.md`, whose ownership,
autonomy contract, writer, engine side and checkpoints bind here. A temporary sub-lane
(`docs/08-work-process.md`, "Sub-lanes"; opened by the user 2026-12-04): the lane's paths,
branches (`map-client/e24-m6-<task>`), checks, scoped verify (`--scope map-client`) and consents;
one agent at a time. Tasks: `QUEUE.md` here. Traps: the lane's `TRAPS.md`. Budget and shape: the
lane HANDOFF's (three sessions).

## Current state

- **E24 M6** (the hero's screens: the epic's M6 section and "The parallel plan"): **refined**
  2026-12-04 at T0 with the user (the log's "M6 T0"); **T1a done** (#1406 merged: one message box
  and the creature dialog in `h3-ui`). **T1b** cut by the user at its start (2026-12-04): T1b1 the
  creature dialog on the map **with its facts** (the engine's view, `cross-lane` under T0's
  consent), T1b2 the split dialog; both recorded over the original's hero screen, the host masked.
  **T1b1 in progress** on `map-client/e24-m6-t1b1` (see "Recent sessions"); then T1b2, T1c, T2.
- **Beside it:** the lane (M5's T11b to T11d and closure, then M8) and `map-client-sub2` (M7).
  The dialogs the town screen shows too are this sub-lane's (confirmed at T0): tell `sub2/QUEUE.md`'s
  inbox each one's entry for a town when it merges.
- **Ids:** MCL-Q200 to Q299, MCL-STUB-100 to -199, MCL-QUIRK-100 to -199, in this sub-lane's
  blocks of `docs/OPEN-QUESTIONS.md` and `docs/stubs.toml`; next **MCL-Q200**, **MCL-STUB-100**.
  Done tasks in full: `docs/epics/E24-log-m6.md`; the design: `E24-design-m6.md` (§6).
- **The inbox:** other lanes write to the lane's `QUEUE.md`; take its entries for M6 into this
  queue's inbox in your next pull request.
- **Open pull requests:** none (T1a's #1406 merged 2026-12-04).

## Recent sessions

- **2026-12-04, M6 T1b1 (in progress)** (the PC's originals, MP3s and videos staged first; the
  setup's baseline stopped, `master`'s Clients run green; Wine set up). T1b cut with the user (two
  pieces, the dialog with its facts; recorded over the hero screen, masked). **Done:** the reading
  (design §6.1: `creature_dialog_create` whole, `hero_bonuses_to_stack`, the Dismiss button, the
  hero screen's call at (119, 20)); `h3_ui::stats::Form::Map` (no health left, Dismiss, Upgrade,
  the ability text without either; tests); the map's `[stats]` layout; **the engine's facts**
  (a worker; the user's consent at 17:54 to go `cross-lane` into the ai and battle lanes so that
  each rule has one derivation): `h3_game::hero_facts` (`facts.rs`, GAM-HER-004, GAM-HER-005; the
  computer's port of a stack's morale and luck moved there, `h3_battle::stack_stats` made public),
  `HeroInfo::facts` (protocol **v106** after #1408's v105), `MCL-STUB-100` the fold's gap; `master`
  merged. **Half-done:** the client part (a worker on `map-client/e24-m6-t1b1-facts`, worktree
  `/home/claude/wt-facts`, originals hard-linked in: `h3_map_view`'s builder of `Stats` and
  `Account` sharing the battle client's, the Dismiss's question and `ArmyCommand::Dismiss`, the hot
  seat's reader of the facts from `observe`); merge it into the task branch. **Next:** the PR (part
  one: facts and dialog, `cross-lane`); then, in a new session, the harness (a map sequence opening
  the original's hero screen with `h3adv`'s helpers, the frames masked but the dialog's rectangle,
  ours drawn from the engine's facts) and the recordings.

- **2026-12-04, M6 T1a** (the PC's originals, MP3s and videos staged first; the VM restarted once,
  the baseline replaced by CI's green Clients run on `master`). T1 cut with the user (three
  pieces; the message boxes made one rather than the map's grown). The boxes merged into
  `h3_ui::message` (on `h3_ui::input`), `h3_view::stats` moved to `h3_ui::stats`, both re-exported
  from `h3-view`; check.sh passed (coverage 100 %), both viewers' `drawn` as kept. The client
  lane's, the lane's and sub2's inboxes told.
