# E24 log, M7: done tasks in full

The full record of E24 M7's tasks (the town screen; the sub-lane `map-client-sub2`, beside the lane's
[`E24-log.md`](E24-log.md): `docs/08-work-process.md`, "Sub-lanes"). **Not start-of-session
reading:** the epic file's M7 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M7 T0 — M7 refined with the user (2026-12-04)

On `map-client/e24-m7-t0`, `master` at d5bb064 (the lane's `map-client/e24-sub-lanes` merged;
M6 T0's `map-client/e24-m6-t0` read on its branch, merged as #1400 before this one, then merged
in). Docs only; nothing built or captured. From the user's machine (its bridge up at the start):
the original data staged for the milestone (the four LODs, the executables and DLLs, both
`.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, `shell-videos.vid`, `maps.tar`, `extracted.tar`, the
40 non-campaign MP3s).

- **Read for the proposal:** `h3_map_view::notice` (the town's notice from the selected town's
  picture, the town clicked on the map and a hero's entry; `MCL-STUB-7`); `h3-protocol`'s
  `wire::game` (`TownCommand`: `Build`, `Recruit`, `Heroes`, `Hire`, `Open`, `BuySpellBook`,
  `Market`, `BuyWarMachine`, `BuildBoat`, `University`, `Transform`, `Upgrade`; the view's `Town`
  with `TownBuildings`: the built and forbidden sets, the available creatures, the Portal, the
  guild's spells, the Aurora, the Vortex, the Pond; `TownOwnerFacts`; the garrison by slot;
  `GameQuery::TownOffer` and `ThievesGuild`; `Manage::Army` with `ArmyRef::Garrison` for the
  bars); the town lane's HANDOFF and E09's epic (increments 1 to 7 closed: every service but the
  Castle Gate and the Grail's building, which increment 8 builds); `docs/exe/map.toml`'s town
  screen (`town_screen_open` 0x5BE210, `town_screen_init` 0x5C63C0, `town_dialog_create` 0x5C34D0
  read at its start only, `hall_dialog_fill` 0x461190, `hall_dialog_proc` 0x461AB0, the recruit
  dialog's and the Transformer's readings, `town_building_name` 0x4610E0); the harness's town
  reads (`h3adv`'s `town_screen`, the hall's clicks: `clients/capture/README.md`, "Towns"); M6
  T0's answers on its branch (the shared dialogs M6's, confirmed; its order: the army's parts, the
  recruit dialog, the hero screen, ...; the Thieves' Guild not in its scope); M5's facts audit
  (design §5.29: the view reading the engine's `GameRuleset`, on M5's review list).
- **The user's answers** (four questions, each the recommendation): the scope the full town (the
  screen, the hall, the fort, the guild, the town-only windows, the Thieves' Guild's window, the
  town events' boxes, M6's dialogs hosted; the Castle Gate, the Grail's building, the Kingdom
  Overview and a siege left); the static facts from the engine's ruleset, no client table and no
  engine change; faithful first (read and recorded, drawn, in play; then the hall, the fort and
  the guild, the town-only windows with the hosting, a whole game, the closure); T1 cut in two,
  T1a the code reading in this session after T0. Asked again at T1a's start (its size: the view
  about ten functions, the panel's `town_dialog_create` 9 KB of code with its updaters): T1a cut
  into T1a1, the town's view, and T1a2, the panel (the recommendation).
- **Recorded and compared as M5** and the exit (the epic's M7 section): not asked, M5's way kept.
- **Handed on:** the lane inbox's entries for M7 (E09 T19c2's builds and the hall's offer, E09
  T63's planning note) moved verbatim into this sub-lane's inbox; E09 T70's creature Upgrade is in
  `sub1/QUEUE.md`'s (M6 T0, #1400), the creature dialog being M6's.
