# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E09 is **done** (2026-12-15, T92; `docs/epics/E09-towns.md`, its increments in `E09-archive.md`,
every task in `E09-log.md`). No task is queued: the town lane's next work is the user's to name.

## Inbox

Notes from earlier work for E09, gathered at the lane's opening (2026-10-31, T0); each points to
where the detail is (grep the date or id in the adventure lane's `QUEUE-ARCHIVE.md` or `QUEUE.md`).

- 2026-12-16 (the map-client lane, E24 M7 T8, `map-client/e24-m7-t8`, R4-1; **informational, a
  question**): the original keeps a dwelling standing beside its base horde (the town's +0x150:
  `clients/map/town/timelines/town-hire-horde-live.toml` has the Griffin Tower 32 and the Griffin
  Bastion 18 both standing); the packs' base hordes (`horde = [n, 0]`, 11 records in `base` and
  `ab`) `supersede` their dwelling, so `Town::standing` drops it. An upgraded horde takes its
  dwellings down in both (`castle-all`). The client now keeps the dwelling standing where only a
  base horde supersedes it (`h3_map_view::town::played::standing`); the engine is unchanged, so
  its `recruit_source` still refuses the dwelling there (`NotStanding`; play hires through the
  standing horde of its line and step instead). Should `Town::standing` (or the base hordes'
  `supersedes`, which `h3_towns::build`'s offers also read, TWN-BLD-003) say so too?
- 2026-11-10 (the server lane, E16 M5 T3d; **for when `TWN-STUB-13` is lifted**): your
  `TownChanged`, `TownStackSeen` and `TownIncomeSeen` (E09 T18b2a) are mapped and folded in
  `h3-protocol` (the fold replaces the viewer's town view); `SRV-STUB-12` and `-13` are lifted.
  The fold gate (`h3-protocol`'s `tests/game_fold.rs`, the 55 golden replays) now exempts the
  garrisons and the town owner facts only for a reveal and for `TWN-STUB-13` (3 viewer-commands:
  another team's town falling from level 3 to 2 as a Visions holder's reach is lost). Once
  Visions' reach is told, the gate fails with "lift [...] from it": drop `VISIONS` from those two
  parts in the same pull request (`cross-lane`), as a new event field or variant is mapped there
  (the global trap). This note replaces the server lane's of 2026-11-09 (T3c2).
- 2026-11-04 (the client lane, E17 M6 T3c3, `client/e17-m6-t3c3`; **when you change
  `h3-towns`' or `h3-pack-towns`' public API**): the battle client's binary now compiles the packs'
  town part (`h3_pack_towns::compile`) and reads `TownRuleset::town`, `TownRecord::building` and
  `buildings`, `Building::key` and `slot` and `BuildingId::from_index` (a siege's buildings and a
  Grail building by key in the stats dialog, the original's map by slot; design E17 §12.11). CI's
  clients job watches both crates (#704): a change there runs `clients/scripts/check.sh`, locally
  `scripts/verify-once.sh clients --base origin/master`; a dependency change updates
  `clients/Cargo.lock`.
