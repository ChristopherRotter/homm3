# E24 log, M6: done tasks in full

The full record of E24 M6's tasks (the hero's screens; the sub-lane `map-client-sub1`, beside the lane's
[`E24-log.md`](E24-log.md): `docs/08-work-process.md`, "Sub-lanes"). **Not start-of-session
reading:** the epic file's M6 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M6 T0 — M6 refined with the user (2026-12-04)

On `map-client/e24-m6-t0`, stacked on the lane's `map-client/e24-sub-lanes` (#1398; the
sub-lanes' definition `shared/sub-lanes`, #1397), `master` at c655b07. Docs only; nothing built
or captured; the original's data not staged.

- **The plan before it** (the user, the same session): the lane keeps M5's rest, then M8; M6 runs
  on `map-client-sub1`, M7 on `map-client-sub2`. Its frictions told to the user and handled in
  the docs (the epic's "The parallel plan"): the dialogs both M6 and M7 show, the unrefined
  milestones, the one-agent rule, the files every agent appended to, M8's session underneath, the
  user's checks.
- **Read for the proposal:** `h3_map_view::notice` (the windows play closes with a notice: the
  hero screen, the spell book, a hire, a Shipyard, a market, an Altar, a Hill Fort, a meeting, an
  army dialog, and the unplaced University, map Tavern, garrison's exchange, kingdom overview,
  quest log, adventure options); `h3-protocol`'s `wire::game` (`Decision`'s windows, `Manage`:
  the army's moves, split and dismissal, formation, tactics, artifacts, combinations, Dismiss;
  `GameCommand::Cast`, E08 done with increment 15); `docs/exe/map.toml`'s readings of these
  screens (`hero_screen_proc` 0x4DD2D0, `split_dialog` 0x449E90, `creature_dialog` 0x4C6C50,
  `meeting_exchange_screen` 0x4AADF0, the Hill Fort's, `visit_shipyard`, `map_tavern_hire`);
  the client lane's `h3_view::book` (the battle's spell book; "the adventure map's book" not
  modelled) and `h3_view::stats` (the creature dialog's procedure 0x5F4850); MCL-Q61, Q65, Q66
  (the facts the hero screen lacks); the lane inbox's notes for M6.
- **The user's answers** (four questions, each the recommendation): the scope (the sketch plus a
  University, a map Tavern and a garrison's exchange; the kingdom overview, the quest log and the
  adventure options unplaced); the battle's book and creature dialog moved into `h3-ui` with the
  client lane (`cross-lane`, consented); the hero's facts added to the engine's view by this
  sub-lane (`cross-lane` into the adventure and server lanes' paths, consented: MCL-Q61, Q65,
  Q66 answered (a)); the dialogs the town shares first (T1 the army's parts, T2 the recruit
  dialog, T3 the hero screen, T4 the meeting and a garrison's exchange, T5 the book and the
  casts, T6 the other visit windows, T7 a whole game, T8 the closure), the parallel plan's owner
  of the shared dialogs confirmed.
- **Recorded and compared as M5** and the exit (the epic's M6 section): not asked, M5's way kept.
- **Handed on:** the lane inbox's eight entries for M6 (E09 T70's creature Upgrade, E10 T10b2's
  dismissal, E09 T59b1's University, E09 T58b's market, E08 T142a, T143a and T143b's casts, E08
  T134a's Altar) moved verbatim into this sub-lane's inbox; E08 T137b's (the Prison, the Market
  of Time, the cast) and T114b's (the garrison's popup) stay in the lane's, the map's.
