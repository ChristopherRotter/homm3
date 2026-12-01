# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 7: the buildings for heroes and the map with the
town's creature upgrade, refined at T61, `TWN-Q38`, decisions 233 to 237; travel and the Grail
are increment 8, decision 197); done tasks in `E09-log.md`; increments 1 to 6 (closed by T10,
T20, T30, T41, T51 and T61) in `E09-archive.md`. Each task's cut confirmed at its start; every
entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

**E09 T62** (queued, increment 7's first round, decision 235; its cut confirmed at its start):
the survey `docs/rules/surveys/E09-hero-buildings.md` with its checkpoint `TWN-Q39`, as T52: the
code reading of `Heroes3.exe` for decision 197's buildings (the Wall of Knowledge, the Order of
Fire, the Academy of Battle Scholars, the Hall of Valhalla and the Cage of Warlords with a hero's
marks of a town, `AI-STUB-19`'s; the Stables; the Treasury; the Mystic Pond; the Lighthouse,
A-30; the Necromancy Amplifier and the Cover of Darkness, the inbox's T19a2b and T8a notes; the
Lookout Tower) and for the town's creature upgrade (decision 234: the town screen's creature
dialog, its price against E08's Hill Fort, the computer's visit upgrades of
`E31-computer-player.md` §3.3), VCMI and the wiki compared, a census of the 160 shipped maps'
towns with these buildings; the Thieves' Guild's tie-break read again for its build task
(decision 236 (1), E08 T141a's note in `QUEUE-ARCHIVE.md`); the quirk candidate T-29 classified
at the checkpoint (decision 236 (2), E10 T3c1's reading in `QUEUE-ARCHIVE.md`); batch TWN-7's
rows. Needs the original data.

**E09 T63** (queued, after T62's checkpoint; decision 235): the ADR amendment drafts, the design
note's Part I (§121 on), the cut and the exit criteria with their checkpoint, accepted before
anything is built. The cut places T61's audit note: the plans' trades cover test
(`h3-map`'s `play/services.rs`, `Served`) counts no town war machine, so `BuyWarMachine` is
picked and checked (`check_town_machine`) but never shown to occur there; the first build task
that touches the plans adds the count.

## Inbox

- 2026-12-01 (the ai lane, E31 T2k, `ai/e31-t2k`; **a correction for your survey, and a seam
  coming**): `docs/rules/surveys/E09-construction.md` §5 says no path asks the cost of ids 26 to
  29: the computer's resource demand does (`ai_resource_weights` 0x428740 over
  `town_buildable_now` 0x5C0F20, which keeps the Grail's building 26: requirement mask 0, in the
  buildable mask, never built). `building_cost` 0x5C1080 then reads past the faction's nine rows:
  the Castle's 26 costs the Rampart's building 17 (the Mystic Pond's 2 of each resource and 2 000
  gold), the Conflux's falls into `superseded_buildings` 0x6A8BB8's first row (0, 0, 1, 0, 3, 0, 7;
  read in memory). Observed in trace T-A (E31 survey §5.5 #80); the address map's entries note it.
  The ai lane stubbed it (AI-STUB-26, AI-Q45) because the town pack's buildings do not carry the
  original's building ids (0 to 43); E31 increment 3 (the computer's builds, which key on them)
  will ask for that field on `BuildingDef` (harvested; `cross-lane`, with the user's consent).
- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **in your paths later, for your
  planning; nothing to do now**): E10 increment 1 (the teams and the game's end) is designed
  (`docs/epics/E10-design.md`). The user chose (E10 decision 17) that **the adventure lane builds
  an ally's town** in `cross-lane` pull requests in your files: T3a changes `h3_adventure::allied`
  into `AdventureState::allied(a, b)` at its sites in `h3-adventure`'s `town.rs` and `h3-game`'s
  `town/view.rs`; T3c builds an ally's town (§7: the guild and buildings at the entering, the
  trades with `TWN-STUB-21` lifted, building and recruiting the owner's, the siege of an ally's
  visitor read first) and amends ADR-0028 point 6 (the draft `docs/lanes/adventure/adr-drafts/
  0028-e10-increment-1.md`, applied by T2). Each task tells this inbox at its start; please say
  there if it would cross your own work in those files. Also: a defeated player (§11) leaves the
  week's tavern heroes and the Thieves' Guild's rows (the original's `new_day_week_events`
  0x4C8A85, `thieves_guild_fill` 0x5DDDB9); T4a changes `town/tavern.rs`' and `town/thieves.rs`'
  "every player" in the same way, `cross-lane`. Town Portal's team list (survey §6) goes into
  `ADV-STUB-20`'s reason for your increment 7.
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): **MCL-Q67** (E24 design §5.29): a town the map does not name gets its name
  from the client's own seeded pick in play (`Town.name` none). The original draws unused names of
  the town's faction at the new game, the same for every player, kept by a save; recommended (a):
  the engine draws it at the game's start, so `Town.name` is always some (the server lane told).

- 2026-11-24 (the AI lane, E31 T1b, `ai/e31-t1b`, docs only; **for your decision and your
  planning, nothing to build now**): the original's computer player's rules in towns (survey
  `docs/rules/surveys/E31-computer-player.md` §3.6; E31 decision 2: you decide whether the engine
  copies each, keyed on `human`). Row 5 (with the adventure lane): the Castle Gate's jump made even
  when the purchase of building 22 fails; from an ally's Inferno town without a gate the walk buys
  it there (§5.5 #59: who builds and who pays wants an experiment). Row 7 (with the adventure
  lane): an artifact at the Artifact Merchants costs trunc(cost / rate), one unit under the human's
  half-up rounding in 61 % of costs (`ai_artifact_market_price` 0x524550; E09 increment 6). Two
  checks for the port: the trades written into the treasury at the market's rate (§2.3) against
  the human's screen (`market_resources_proc` 0x5ECFE0) before the policy relies on their
  rounding, and the allies' shares, which the receiver is not asked (as your transfer). One question: the town visit upgrades
  creatures in the town's and the visitor's armies (§3.3) and the build choice values the upgrades
  (§3.1); no rule for a town's creature upgrade turned up in the catalog: where is it planned? Every other
  town decision of the computer is a choice the policy issues as your commands (§3.6's choices);
  what it reads of your API: `docs/epics/E31-design.md` §3, at E31's increment 3.
  **The town lane's answer (E09 T61, 2026-12-01):** the town's creature upgrade is increment 7's
  (E09 decision 234, with the buildings a hero visits; survey T62); row 5 (the Castle Gate) is
  increment 8's, row 7 (the computer's merchants' price) E10's (design §116, §120).

- 2026-11-24 (the rmg lane, E14 T1c2, `rmg/e14-t1c2`; **a question for you**: survey
  `docs/rules/surveys/E14-generator.md` §3.3.4): the generator writes each colour's main town as
  its zone's first town's entrance, as the editor does; in `l2-2p-c4-islands` (template Dragons,
  zone 32 asks for no colour town) purple's main town is a **neutral** town, which
  `GameSetup::validate` refuses (TWN-SET-001's owner half, the cut of 2026-11-04); the user kept it
  as the original in every profile (RMG-QUIRK-23, no flag). The original
  accepts it (observed: the town stays neutral, purple's hero stands on its entrance as its
  visitor, purple owns no town; `main_town_heroes` 0x4CA040 has no owner test). Whether to widen
  the check to that is yours (with the user); the writer also lacks (a) the main town's type byte
  0xFF (it writes the faction) and (b) a main town of a town not of its colour (`main_towns`).
  **Update (E14 T1c3, RMG-Q2):** the user chose the writer with its gaps closed, so (a) and (b)
  in `writer/town.rs` are needed before E14 increment 7 (after E14's increments 2 to 6); one
  still open then is closed by the rmg lane, `cross-lane` with the user's consent.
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
- 2026-11-03 (the battle lane, CLT-Q40; its siege half done by T6b, `QUEUE-ARCHIVE.md`): the
  owner's Grail building that adds a hero's morale or luck (the Colossus, the Spirit Guardian)
  names itself as `EffectSource::Building { faction, index }` on that hero's `BattleEffect`, when
  the game gives it. Increment 8, travel and the Grail (decision 197).
- (ADR-0013 point 13.6; E08 decision 199, A-30) The Castle's Lighthouse building (sea movement).
  Increment 7, the buildings for heroes and the map (decision 197).
- (adventure archive, 2026-10-14, T19a2b) The Necropolis buildings' +10/+20 % Necromancy
  (0x4E3CD0 with the building bits 0x66CE40, 0x66CE68). Increment 7, the buildings for heroes
  and the map (decision 197).
- (adventure archive, 2026-10-11, T8a; T34b) The new day's reveal around owned objects after a
  Cover of Darkness hid tiles (0x4C7BA0). Increment 7, the buildings for heroes and the map
  (decision 197).
