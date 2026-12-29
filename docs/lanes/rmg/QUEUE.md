# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator): increments 1 to 6 are closed; the last by decisions 7 and 28 of
`docs/epics/E30-custom-map-generator.md`:

- **E30 increment 7 — simulated games.** Refined (decision 28; the epic's "The verdict"). Status: in progress, its games run (the lane HANDOFF, "Next").

## Inbox

- 2026-12-23 (the ai lane, E31's closure, T7f; **your increment 7's last prerequisite is there**): E31 is done
  (E10 since 2026-12-05). The games' player is the fair variant, the default of
  `h3_game::computer::Variant`; `h3_sim::computer::Host` plays every seat of a game, `h3 ai duel` makes its
  maps in-process (`base:faithful`, S, two players) and plays each twice with the colours swapped
  (`crates/h3-cli/src/ai/duel.rs`, its resumable runner `games.rs`). A game not over by day 112 is a draw
  there. The turns' cost: ADR-0030 point 13. Traps: the ai lane's `TRAPS.md`, "The duel".
