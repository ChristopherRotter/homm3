# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E09-towns.md` (increment 7: the buildings for heroes and the map with the
town's creature upgrade, refined at T61, `TWN-Q38`, decisions 233 to 237, designed by T62 and T63,
decisions 238 to 254; travel and the Grail
are increment 8, decision 197); done tasks in `E09-log.md`; increments 1 to 6 (closed by T10,
T20, T30, T41, T51 and T61) in `E09-archive.md`. Each task's cut confirmed at its start; every
entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

**E09 T64** (queued, increment 7's second round; design note §136, §138; decision 251; its cut
confirmed at its start): batch TWN-7, the survey's nine rows (`E09-hero-buildings.md` §14 but
TWN-7-10): the specs `experiments/specs/E09-batch-7*.toml` and templates, the harness's reads (a
hero's primary skills, experience and points, the sea points, the explored tiles, the raised
counts, the treasury), the recipes, the runs, the scoring. Needs the original data and the client
lane's harness (`cross-lane` in `h3-experiment` and `docs/experiments/README.md` with consent).

**E09 T65** (queued, after T64): `shared/` (`cross-lane`): the five drafts
(`docs/lanes/town/adr-drafts/*-increment-7.md`) applied with T64's verdicts, the glossary (the
marks, the visit, the towns' sea points, the hide), `docs/06-security.md`'s lines (a team's lost
tiles), `TWN-QUIRK-24`'s flag once row TWN-7-6 confirms it (the quirk flags 56).

**E09 T66** (queued): the town part v11 (TWN-HBL-001; §122): the roles and parameters, the packs,
the harvest where it writes them (`cross-lane`, the battle lane told).

**E09 T67** (queued; `cross-lane`): T67a the town's buildings' visit (`town::buildings::visit`,
§121 call 1) with the buildings visited once (TWN-ONC-001, E08's object marks) and the Stables
(TWN-STB-001) at the Vortex's triggers; T67b T-29's refusal and fallback (TWN-SET-010,
TWN-VIS-002, TWN-SIE-001, `TWN-QUIRK-25`) and the Thieves' Guild's tie (TWN-TAV-009).

**E09 T68** (queued; `cross-lane`): the Treasury (TWN-TRS-001, `TWN-QUIRK-27`, `TWN-STUB-24`),
the Pond (TWN-PND-001, the town state v5, the view; the replays re-recorded where it draws), the
Lighthouse (TWN-LHT-001, `TWN-QUIRK-24`, the adventure's towns' sea points, v32).

**E09 T69** (queued; `cross-lane`): the Lookout's reveal at the build (TWN-SGT-001), the Cover
(TWN-COV-001: the fog's hide, `TilesHidden`, the re-reveal, the protocol and the projection; the
bench), the Necromancy's towns part (TWN-NEC-001).

**E09 T70** (queued; `cross-lane`): `TownCommand::Upgrade` (TWN-UPG-001, `TWN-QUIRK-26`,
`TWN-STUB-23`): the command, the listing, the env's 14 entries (v27), the wire, the word.

**E09 T71** (queued): the hero buildings' map and its scripted replays, the census, the plans'
properties (with the war machines' count, T61's note), the benchmarks, `--with-original-data`
(§136). **E09 T72** (queued): the audit against §139's criteria; increment 7 closed; increment 8
(travel and the Grail) refined.

## Inbox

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
