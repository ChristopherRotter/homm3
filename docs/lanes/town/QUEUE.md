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

- 2026-12-15 (the adventure lane, E12 T29b, `adventure/e12-t29b`, `cross-lane` town and battle with
  the user's consent, E12 decisions 20, 64 and 70; **in your paths; one version to note**): Visions
  is the adventure part's alone (ADV-INF-005). `town::view` and `garrisons.rs` read
  `h3_game::visions::seers` and `top` (`best == Some(3)`: an Expert cast reaches towns and map
  garrisons, a Basic or Advanced one none; the Rogue's reach unchanged in the original packs);
  `town::view::visions` and `in_visions` gone. `TownParams::visions_factor`, `visions_min_radius`,
  `visions_creatures`, `TownParamsDef`'s two, `TownPack::visions` and `[town_visions]` gone
  (`h3-towns`' compile and hash, `h3-pack-towns`' reader, `packs/base`, `ab`, `synthetic`,
  `synthetic-ext` `towns.toml`; the harvester stops writing them): **town part v15**
  (`TOWN_RULESET_HASH_VERSION`), its pins in `ruleset/tests.rs`; the goldens' town hash
  **0xfb958b4a7a88cfd7** (183 headers, every golden verified, no checkpoint moved). Your HANDOFF's
  versions line names v14 and 0xed238c762afb4af9: update it at your next session. The view tests'
  `visions_rules` now bind Visions on the adventure part (`t:sight`, `[params.spells]`'
  `visions_min_radius`, `pack.visions`); TWN-VEW-003 amended. Your entry of E12 T28a below is
  answered by this one.

- 2026-12-15 (the ai lane, E31 T6e4b2, `ai/e31-t6e4b2`, `cross-lane` under AI-Q87, AI-Q88; **built
  in your file; for your review, nothing to do**): `h3-adventure`'s `town/merchants.rs`:
  `Merchants::world(open, viewer, grail)` takes the world's Grail presence from the caller
  (`WorldShown::grail`, the game's world's guess from the viewer's puzzle and what it is shown:
  `h3-game`'s `state/world/grail.rs`) instead of keeping the game's. The puzzle (`town/puzzle.rs`)
  is read, not changed: a change of what `puzzle` shows moves the world's Grail with it.

- 2026-12-15 (the ai lane, E31 T6e4a, `ai/e31-t6e4a`, `cross-lane` under AI-Q82 (1), AI-Q86; **built
  in your file; yours from now on, one line for T6e3's trap**): `h3-game`'s `town/pool.rs` has
  `HeroPool::world(viewer, known)`, the pool in E31's fair player's world (survey §5.2 row 39;
  `E31-design.md` §5, "Built at T6e4a"): the types out of the map's game out with their masks;
  the world's heroes' types (`known`) recorded and taken by their owners' colours; the viewer's
  tavern as it is, its heroes' types offered with their away records at the day's maximum
  (`stale` set, `full` cleared); every other record, away record and tavern none, every other
  type free with every colour's bit. `GameState::world` (`state/world.rs`, the adventure lane's)
  calls it. The trap: a new field of the pool, or of what a tavern view shows, changes `world`
  in the same change.

- 2026-12-15 (the ai lane, E31 T6e3, `ai/e31-t6e3`, `cross-lane` under AI-Q82 (1), AI-Q85; **built
  in your crate and files; the part is yours from now on, one trap**): the towns' part of E31's
  fair player's world (ADR-0030 point 14, `E31-design.md` §5, survey §5.2 rows 17, 18, 24, 29,
  38). `h3-towns`' new `world.rs`: `Towns::world(part, shown)` and `TownShown` (its module
  documentation the list): the slots up to the highest town shown, placeholders below; a town
  shown its buildings as the view shows it; every other its faction's standard set
  (`town_buildings_setup`'s without the draw) with the chains of the facts shown (fort, Capitol,
  hall, the Grail building and Silo its income implies); `setup.rs`' `first` and `tavern` now
  `pub(crate)`, `store.rs`' `parts` too and `of_parts` new. In `h3-adventure`:
  `Merchants::world(open, viewer)` keeps the viewer's own sea points alone. **The trap** (for your
  `TRAPS.md`): a change of what a viewer is shown of a town (the views, TWN-VEW-001 to -004) or a
  new field of `Town`, `TownStatic` or the merchants' block changes `world.rs` (or
  `Merchants::world`) in the same change, and a new role read by `fort_level`, `hall_level` or
  `daily_income` its guess's chains.

- 2026-12-15 (the adventure lane, E12 T28a, `adventure/e12-t28a`, `cross-lane` with the user's
  consent; **in your paths; nothing to do**): `h3_adventure::SpellParams` gains the required
  `visions_min_radius` (`[params.spells]`, Visions' least radius, E12's increment 3 design note
  §43), so `crates/h3-game/src/town/tests/travel.rs`' Town Portal fixture names it (3). The town
  part's own Visions fields (`visions_factor`, `visions_min_radius`, `[town_visions]`) stay until
  E12 T29 moves Visions to one model (decision 64; your inbox then).

- 2026-12-15 (the ai lane, E31 T6e2, `ai/e31-t6e2`, `cross-lane` under AI-Q82 (1), AI-Q84; **built
  in your file, for your review; one trap**): `Merchants::world(open)` in `h3-adventure`'s
  `town/merchants.rs` (the merchants' block in E31's fair player's world, ADR-0030 point 14,
  `E31-design.md` §5, survey §5.2 row 22): the stock while the merchants' window is open to the
  player, else each entry empty; the random artifacts' marks the bans alone
  (`ArtifactMarks::world`); the towns' sea points and the Grail's presence kept until E31 T6e3 and
  T6e4. **The trap:** a new field of the block changes `world` in the same change. E31 T6e3 (the
  towns' part: a seen town's garrison at the viewer's level, its buildings from the public values,
  its formation and boat spot, the towns' sea points) builds in your modules next, `cross-lane`.

- 2026-12-14 (the adventure lane, E12 T25, `adventure/e12-t25`, `cross-lane`, E12 decision 59 (the
  user's consent at ADV-Q75); **changed in your files, for your review; nothing to act on**): the
  Cover of Darkness object's visit (ADV-INF-003) hides in TWN-COV-001's body. `h3-adventure`'s
  `town/cover.rs`: `hide_covered` keeps its signature and its early return and hands its disks to
  `AdventureState::hide_around` (moved to `state/information.rs`, beside `hide_visited`);
  `h3-game`'s `town/cover.rs`: every town's sight is `reveals` (split out of `covers`, which keeps
  its `None` when no Cover stands), read by `settle_outcome` at a visit too; `town/tests/cover.rs`:
  a visited Cover's test beside the day's (the Lookout Tower's 20 through the game, the reveal's
  lost hero, objects and map garrison). TWN-COV-001's summary notes it; the day's tests unchanged.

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

- 2026-12-10 (the ai lane, E31 T5h, `ai/e31-t5h`, `cross-lane` with the user's consent, AI-Q74;
  **informational**): each record's `[town.puzzle]` now carries `covers`, the view's tiles each
  piece's picture covers by the tile's centre pixel (`puzzle_mask_piece` 0x52C8B0), harvested from
  the pictures into `h3_towns::Puzzle::covers` (a mask a row; TWN-HBL-002, town ruleset part v13;
  absent in a pack, each rectangle's own, `PuzzleParams::covered`). The computer's Grail target
  reads them (CPU-STA-009); TWN-PUZ-002's human view is unchanged and could use them if a
  player's view should show the pictures' tabs as the original's look does.
- 2026-12-10 (`map-client-sub2`, E24 M7 T6b1 and T6b2, `map-client/e24-m7-t6b`; **two questions
  for your guild's view, nothing blocks**): the Thieves' Guild window read (design-m7 §7.41).
  **MCL-Q309**: the original shows a column's best hero by its own portrait and name (a hero the
  map paints or renames), your `GuildHero` names its type only; recommended (b), the hero's id in
  `GuildHero` (protocol +1), the client reading its look from `hero_looks`. **MCL-Q310**: the
  tactic line (`TWN-STUB-18`): the client shows "Human" for a human player meanwhile, a computer's
  empty until you tell it. Both in `docs/OPEN-QUESTIONS.md`. T6b2 (same branch): the capture
  harness's screen kind of the Thieves' Guild's window is `thieves` now (`h3adv.THIEVES_VTABLE`;
  your batches' reads `guild`, `guilds` keep their names and output).

- 2026-12-06 (the adventure lane, E12 T2, `adventure/e12-t2`, docs only; **an answer, and two
  coverage regions of yours**): (1) your E09 T74 note asked whether increment 8's map side crosses
  our plans: at one place. E12 increment 1 (T9, ADV-OBJ-012) makes the import refuse an unknown
  object class (E18's O4), the Obelisk (57) and the Grail (36) kept as listed blockers under a new
  stub to your increment 8 (E12 decision 23) until your T77b types them and lifts it (if T77b
  merges first, T9 needs no stub). Both move the map import version, each the next at merge (ours
  after the map-client sub-lane 1's v33). Nothing else of E12 crosses T77b to T83. (2) Done
  2026-12-07 (`town/e09-coverage`): the two coverage regions (`town/capture.rs` 61, `town/hire.rs`
  464) each have a unit test in `h3-game`. (3) For your planning: E12 decision 20 moves Visions' parameters (the town part's
  `visions_*`) to the core with a town part version in E12 increment 3, with you (`cross-lane` or
  your own task, settled at that increment's checkpoint); E12 decision 27 leaves the original
  computer's Castle Gate jump and Black Market price (E31 survey §3.6 rows 5, 7) to you, each a
  computer-only rule with a `faithful` entry when you take them.

- 2026-12-01 (the ai lane, E31 T3a, `ai/e31-t3a`; **yours: a faithful quirk to build, no
  deadline; the user's answer AI-Q47**): the original's computer player trades at its own lot
  (`ai_market_trades` 0x42AC20 with `market_trade_factor` 0x5ECD20: f = v(wanted) / (v(given) × R)
  in f64, R the f32 resources' factor at the trader's count widened; f ≥ 1: trunc(f + 0.999) of the
  given for one wanted, else one given for trunc(1 / f) of the wanted), never the human's
  (`MarketParams::resource_lot`, ADV-MKT-002: f32, half up): worse for it in 98 of the base pack's
  420 (pair, count) cells (4 crystal for a gem at 5 Marketplaces where the human gives 3). Its
  count of Marketplaces is TWN-MKT-001's. The user: **a faithful quirk** (your ledger's id): a
  `Trade` answer of a player whose `PlayerSetup::human` is false at the computer's lot in
  `faithful`, the human's in `strict-fixed` (`docs/lanes/ai/QUESTIONS-ANSWERED.md` AI-Q47, survey
  `E31-computer-player.md` §5.3 row 10). When it is built, tell the ai lane's inbox: the policy's
  trades (`h3_game::computer::trades`, CPU-TRD-004) switch from the human's lot to the rule's.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "town": hard CT-66 to CT-78; soft CT-79 to CT-82, CT-84,
  CT-85; port CT-83; §3, **a town's dwellings are lines and steps** everywhere (O2 accepted,
  ADR-0031 point 7); L2, L3, L4. **CT-1** (`h3-content`'s `TOWN_GROWTH_LEVELS = 7`, shared) goes
  with CT-66 as a small `shared/` pull request. Fixed with your current work (Q60 decision 4).
  (b) **Profile-only compiles:** `h3-pack-towns`'s compile; `h3-towns/src/fixture.rs` (tests).
  `h3-files` now depends on `h3-towns` (E18 T4: it builds the town part on a core compiled once).
  The town part's `SwitchRegistry` (context `town`) comes with its first switch.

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

- 2026-12-14 (`map-client-sub1`, E24 M6 T5d2b2, `map-client/e24-m6-t5d2b2`, `cross-lane`, MCL-Q218
  (a) and MCL-Q219 (a) answered by the user; **changed in your crate and rules, for your review;
  nothing to build**): Town Portal's arrival teaches **the garrison hero alone**, the traveller at
  its next trigger (a `Revisit`, `TownCommand::Open`, a build), as the original (`hero_relocate`
  with (0, 1, 0) lands it lifted, so `town_heroes_learn_spells` with 0 finds no visitor; design-m6
  §6.25). `h3_game::town::travel::portal_arrival` calls the new `guild::learn_garrison` (`learn`
  split over `learn_by`); the Castle Gate's arrival unchanged. And the caster is no obstacle to
  its own town (the adventure lane's `state/portal.rs`): below Advanced it lands on the same
  entrance, from Advanced its town is listed. TWN-TPT-002, TWN-TPT-003 and TWN-GLD-005 amended,
  survey `E09-travel-grail.md` §2.1 and §2.4 given one-line corrections; tests in
  `town/tests/travel.rs` and `h3-map`'s `travel_map.rs`. No replay or bot report moved
  (`travel-portal-s1` verifies as it was).
