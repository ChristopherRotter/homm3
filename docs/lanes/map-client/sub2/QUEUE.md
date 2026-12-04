# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T0 — M7 refined with the user

- **Scope:** M7's scope, decisions, exit and task cut with the user, as M5 T0 (the lane's log,
  "M5 T0"), from the epic's M7 sketch and its parallel plan: the town screen play closes with a
  notice today (`h3_map_view::notice`, `MCL-STUB-7`: the selected town's picture, a town clicked
  on the map, a hero's entry into a town); the town lane's commands, offers and views (E09:
  `TownCommand::Build`, `Upgrade`, `TownOffer`; its lane HANDOFF says what is built) and the facts
  the view lacks for the screen; the lane inbox's entries for M7 (the town lane's: E09 T19c2's
  builds and the hall's offer, T63's and T70's creature Upgrade), taken into this inbox; the
  original's town screen's readings in `docs/exe/map.toml`; the order of the town's own parts
  (the town's view, the hall and its builds, the fort, the Mage Guild, the windows of the
  buildings only a town has) and where M6's shared dialogs come in (the parallel plan: M6's,
  confirmed here, with M6 T0's answer if it came first).
- **Acceptance:** the epic's M7 section refined (scope, decisions, exit, tasks); the first tasks
  in this queue; the log's "M7 T0" (`E24-log-m7.md`).
- **Depends on:** the lane's `map-client/e24-sub-lanes` (merged). **Status:** ready.

## Inbox
