# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 9, the inbox's other town rules and E09's last: refined
at T85, `TWN-Q51`, decisions 314 to 319; surveyed and designed at T86, `TWN-Q52`, decisions 320 to
331, Part K of `E09-design.md`); done tasks in `E09-log.md`; increments 1 to 8 (closed by
T10, T20, T30, T41, T51, T61, T72 and T85) in `E09-archive.md`. Each task's cut confirmed at its start; every entry's acceptance includes the
Definition of Done (`docs/05-testing.md`).

**E09 T92** (next; T91a to T91f done 2026-12-14 and -15: #1651, #1653, #1659, #1665, #1671,
#1679, #1687, #1690): the audit of increment 9's exit criteria (§175, §169's seven);
ADR-0028's amendment draft folded once the user accepts it
(`adr-drafts/0028-amendment-lines-and-steps.md`); increment 9 and E09 closed (the README's row,
`BACKLOG.md`, the archive).

## Inbox

- 2026-12-14 (the ai lane, E31 T6c2b, `ai/e31-t6c2b`, the ai lane's paths only, AI-Q80; **yours to
  decide, as the Castle Gate's at E09 T89b1**): the original computer's Town Portal is not the
  human's cast the engine has (TWN-TPT-001 to -003). Its walk (`ai_hero_walk` 0x42FEE0 at 0x4304DD,
  re-read at T6c2b) calls `hero_relocate` 0x41D930 itself, spends spell 9's mana on the hero's tile
  and takes 300 points (200 at Expert) at least 0: (1) no points minimum (the engine refuses below
  300 or 200); (2) no ground test (Cursed Ground and an anti-magic garrison refuse the engine's);
  (3) below Advanced the search's town, the hero owner's nearest on the hero's level
  (`pathfinder_town_portal` 0x56B18F..0x56B23E; the engine: the team's nearest, the level ignored);
  (4) no arrival: no guild learning, no goal 10 test (both are `hero_relocate_spell` 0x41D360's,
  0x41D867, 0x41D905). Survey `E31-computer-player.md` §3.6 rules row 9 (§1.10). Meanwhile the
  computer casts the engine's spell (CPU-WLK-014): its answer leaves out the jumps the cast always
  refuses or sends elsewhere (the ground; below Advanced a nearest town not the search's), a walk
  short of points waits a day, its heroes learn at the arrival (`AI-STUB-43`, epic E09). If you
  copy the computer's form (as TWN-CGT-002, under AI-QUIRK-1's flag for a non-human actor's own
  hero), lift `AI-STUB-43` in the ai lane's `plan/portal.rs` and `walk/portal.rs` (`cross-lane`)
  or tell the ai lane's inbox; if not, tell it to close the stub with the fixed sides standing.

- 2026-12-14 (`map-client-sub2`, E24 M7 T6c4; MCL-Q311 (a), the user; **for you to build, with the
  server lane**): the game's first day's start events are kept by the build's `StartSink`
  (`h3-game` `state.rs`) as `TownEventFired` alone (`town_events_at_start`), and the map's timed
  events of day 1 as `events_today`, so a client cannot show their boxes (the change made, the
  buildings, the creatures). Asked: keep day 1's start events whole for the session's `opening`
  (the server lane's inbox has the wire's side). `MCL-STUB-8` (the map client's) waits on it.

- 2026-12-10 (`map-client-sub2`, E24 M7 T6b1 and T6b2, `map-client/e24-m7-t6b`; **two questions
  for your guild's view, nothing blocks**): the Thieves' Guild window read (design-m7 §7.41).
  **MCL-Q309**: the original shows a column's best hero by its own portrait and name (a hero the
  map paints or renames), your `GuildHero` names its type only; recommended (b), the hero's id in
  `GuildHero` (protocol +1), the client reading its look from `hero_looks`. **MCL-Q310**: the
  tactic line (`TWN-STUB-18`): the client shows "Human" for a human player meanwhile, a computer's
  empty until you tell it. Both in `docs/OPEN-QUESTIONS.md`. T6b2 (same branch): the capture
  harness's screen kind of the Thieves' Guild's window is `thieves` now (`h3adv.THIEVES_VTABLE`;
  your batches' reads `guild`, `guilds` keep their names and output).

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "town": hard CT-66 to CT-78; soft CT-79 to CT-82, CT-84,
  CT-85; port CT-83; §3, **a town's dwellings are lines and steps** everywhere (O2 accepted,
  ADR-0031 point 7); L2, L3, L4. **CT-1** (`h3-content`'s `TOWN_GROWTH_LEVELS = 7`, shared) goes
  with CT-66 as a small `shared/` pull request. Fixed with your current work (Q60 decision 4).
  (b) **Profile-only compiles:** `h3-pack-towns`'s compile; `h3-towns/src/fixture.rs` (tests).
  `h3-files` now depends on `h3-towns` (E18 T4: it builds the town part on a core compiled once).
  The town part's `SwitchRegistry` (context `town`) comes with its first switch.

Notes from earlier work for E09, gathered at the lane's opening (2026-10-31, T0); each points to
where the detail is (grep the date or id in the adventure lane's `QUEUE-ARCHIVE.md` or `QUEUE.md`).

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
