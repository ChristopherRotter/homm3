# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E30 (the custom map generator): increments 1 to 4 are closed; the rest by decisions 18 to 26 of
`docs/epics/E30-custom-map-generator.md`, in this order:

- **E30 increment 6 — the fairest of several maps** (`e30/fairest`). Status: in progress.
- **E30 increment 5 — the obstacles** (`e30/thicket`). Depends on: increment 6 for its last part. Status: in progress.
- **E30 increment 7 — simulated games.** Depends on: E31 and E10's game end. Status: `blocked`.

## Inbox

- 2026-12-23 (the ai lane, E31's closure, T7f; **your increment 7's last prerequisite is there**): E31 is done
  (E10 since 2026-12-05). The games' player is the fair variant, the default of
  `h3_game::computer::Variant`; `h3_sim::computer::Host` plays every seat of a game, `h3 ai duel` makes its
  maps in-process (`base:faithful`, S, two players) and plays each twice with the colours swapped
  (`crates/h3-cli/src/ai/duel.rs`, its resumable runner `games.rs`). A game not over by day 112 is a draw
  there. The turns' cost: ADR-0030 point 13. Traps: the ai lane's `TRAPS.md`, "The duel".
