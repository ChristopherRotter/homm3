# Map client sub-lane 1 — QUEUE (E24 M6)

Tasks of `map-client-sub1` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M6 T0 — M6 refined with the user

- **Scope:** M6's scope, decisions, exit and task cut with the user, as M5 T0 (the lane's log,
  "M5 T0"), from the epic's M6 sketch and its parallel plan: the screens and windows play closes
  with a notice today (`h3_map_view::notice`, `MCL-STUB-7`: the hero screen, the spell book, a
  hire, a Shipyard, a market, an Altar of Sacrifice, a Hill Fort, a meeting, an army dialog; the
  unplaced ones placed or left: a University, a map Tavern, a garrison's exchange, the kingdom
  overview, the quest log, the adventure options); the engine's decisions and commands behind
  them and the facts the view lacks for them (MCL-Q61, Q65, Q66 among them); the lane inbox's
  entries for M6 (the hero screen's dismissal, protocol v98; the creature dialog's Upgrade, v101;
  the visitables' notes), taken into this inbox; the original's screens' readings in
  `docs/exe/map.toml`; what the client lane's crates already draw that these screens reuse; the
  shared dialogs' owner confirmed (the parallel plan), with M7 T0's answer if it came first.
- **Acceptance:** the epic's M6 section refined (scope, decisions, exit, tasks); the first tasks
  in this queue; the log's "M6 T0" (`E24-log-m6.md`).
- **Depends on:** the lane's `map-client/e24-sub-lanes` (merged). **Status:** ready.

## Inbox
