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
  builds and the hall's offer, T63's creature Upgrade; T70's is in `sub1/QUEUE.md`'s inbox, the
  creature dialog being M6's), taken into this inbox; M6 T0's answers (the epic's M6 section:
  the shared dialogs M6's, confirmed; M6's order, its army's parts and recruit dialog first); the
  original's town screen's readings in `docs/exe/map.toml`; the order of the town's own parts
  (the town's view, the hall and its builds, the fort, the Mage Guild, the windows of the
  buildings only a town has) and where M6's shared dialogs come in.
- **Acceptance:** the epic's M7 section refined (scope, decisions, exit, tasks); the first tasks
  in this queue; the log's "M7 T0" (`E24-log-m7.md`).
- **Depends on:** the lane's `map-client/e24-sub-lanes` (merged). **Status:** ready.

## Inbox

- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`; **for your town screen**):
  the battle's and the map's message boxes are one (`h3_ui::message`: `layout` now takes
  `(layout, (medium, small), text, style, picture, (player, bugs))`, and `Style::Popup` for a
  right-click's popup) and the creature dialog is `h3_ui::stats` (the battle's, unchanged). Its
  Dismiss and Upgrade come at M6 T1b; its seam for the town's Upgrade (protocol v101) is told
  here then.
