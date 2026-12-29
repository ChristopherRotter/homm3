# Town lane — QUEUE archive

Inbox notes that left the queue, verbatim, with where their work went (`docs/08-work-process.md`,
"Keeping the start-of-session reading small"). Read only when a doc points here.

## 2026-12-28 — archived at the inbox sweep (`town/inbox-2026-12-28`)

Every entry the inbox held, verbatim. **Done:** the order of a player's town list (TWN-LST-001,
protocol v169, `MCL-STUB-216` lifted); point (2) of E12 T41's (a garrison without a hero always
loose, TWN-SIE-001); `E09-trades.md`'s selected bar. **Settled by a reading,
nothing built:** the base horde beside its dwelling (R4-1): the recordings show a map's custom set, the
case `TWN-QUIRK-5` fixes; `Town::standing` stays (its sources; the client's half in the map client
lane's inbox). **Looked at as merged, no fault found:** what the
owner's team and an ally's visitor are told of a town (`Seer::view`, `tells_buildings`,
`shows_vortex`, `Visits`, `town_screen` with its allies' heroes and merchants, `guild_level`, the
rumour's gate); the quick battle's siege; `pay_and_turn` and its two callers; `ArmyRef::MapGarrison`
(only the open exchange's decision names it); the town events' told creatures; the guild's kinds.
The client lane's standing note of 2026-11-04 moved to `TRAPS.md` ("The part's compile").

- 2026-12-23 (the map client lane, E24 M8, `map-client/e24-m8-last-ally`, `cross-lane`, MCL-Q195 (a) by the
  user; **built in your paths, for your review, nothing to do**): a town's buildings are told to its owner's
  whole team at any time (`town/view.rs`: `Seer::view`, `tells_buildings`; TWN-VEW-004), the Mana Vortex's flag
  still to the owner and a visiting ally alone (`shows_vortex`, `h3_towns::TownShown::Buildings`' `vortex`);
  `town_screen` answers the team (TWN-VEW-008); the Thieves' Guild and the rumour open at an ally's Tavern too
  (TWN-TAV-007). No command, state or hash changed. **MCL-Q180** asks what an ally's town serves from afar.
- 2026-12-23 (the ai lane, E31 T7f4, `cross-lane` with the user's consent; **changed in your paths, for
  your review; nothing to do**): `TWN-STUB-18` lifted: the Thieves' Guild shows every player's kind
  from level 3 (`town/thieves.rs`: `PlayerKind`, `GuildPlayer::kind`; TWN-TAV-009, GAM-SET-005), a
  computer's Warrior, Builder or Explorer, a human's Human, a Den of Thieves too; protocol v164. A
  query and its events alone: no state, hash or replay moved.

- 2026-12-23 (`map-client-sub2`, E24 M7 T9, `map-client/e24-m7-t9`; **a fact asked of the engine, small,
  with your next protocol step; nothing blocks**): **the order of a player's town list** (`MCL-STUB-216`,
  MCL-Q38 (a), design-m7 §7.92), as `hero_list` tells the heroes' (GAM-HER-003). The original's list
  (the player record's +0x40): at the new game the towns by their entrances' tiles, level by level, row
  by row (`setup_towns` 0x4CAA70), a town taken later at its end (`town_change_owner` 0x4C61E0), closing
  over one lost (`town_remove_from_owner` 0x5BE2D0). The client orders by the tiles alone
  (`h3_map_view::engine::viewer_towns`), so a town taken moves from the end to its tile's place at the
  next view. Needed: the list kept per player and the viewer's own told in its observation. Beside it,
  for your review, `cross-lane` (the user, 2026-12-22): TWN-VEW-009, an ally's hero on a town's bars
  told with the town screen's facts (`town/screen.rs`; §7.93), and a test of the guild's book sold to
  an ally's visitor (`tests/book.rs`).

- 2026-12-22 (the ai lane, E31 T7c6 and T7d12; **no file of yours changed since the note on T7d1, T7d5 and
  T7d6 below; for you to know, nothing to do**): (1) the fair computer player no longer uses
  what two of your rules give a computer alone (AI-Q101): it casts Town Portal, still by TWN-TPT-004's
  form, only where a human's cast would be taken and lead to the same town, and moves no artifact between
  a town's visitor and its garrison hero (TWN-ROW-006). The faithful one does both as before, so the
  rules stay as they are. (2) A player's world (`GameState::world`, the adventure lane's file) reads your
  views by their own functions, no longer through the whole observation: `town::view`'s `views_of` and
  `town::tavern`'s `views`. What a player is newly shown of a town belongs in those, or the fair
  computer player does not see it.

- 2026-12-22 (`map-client-sub2`, E24 M7, `map-client/e24-m7-merchants`, `cross-lane`, MCL-Q315
  answered (a) by the user; **built in your paths, for your review, nothing to do**): the Artifact
  Merchants' stock told on any turn with the town screen's facts (`town/market.rs`: `visit_at`, the
  command's tests shared with the new `merchants`; `TownScreenView::merchants`; TWN-VEW-008's
  entry; design-m7 §7.88). No rule, refusal, state or hash changed.

- 2026-12-22 (`map-client-sub2`, E24 M7's rest, `map-client/e24-m7-t6e`; **one small thing, yours
  to take**): `docs/rules/surveys/E09-trades.md` says the University's and the
  Transformer's garrison hero counts with "a stack selected": the original compares the selected
  **bar** (+0x12C with +0x11C, `town_university_open` 0x5D2E10, the Transformer 0x5D2FF0), which a
  portrait's selection sets too (design-m7 §7.84, T6E-1).

- 2026-12-22 (the adventure lane, E12 T41, `adventure/e12-t41`, `cross-lane`): (1) informational:
  `town::market::trader` is asked by a Black Market's window too (ADV-MKT-007, `ADV-QUIRK-92`); your
  TWN-MKT-006's last lines say so now. (2) **For you to weigh** (TWN-SIE-001's *agent's call*, a
  town's garrison without a hero in the town's formation, the map's byte): the original's
  `battle_war_machine_stacks` 0x463600 takes the tight table only for a side **with a hero** (0x463671:
  no hero, loose), so every town's garrison fights loose there. T41 made a computer's and a neutral
  town's loose under AI-QUIRK-1's flag (GAM-BAT-001: any side whose player is not human); a human's
  tight town still defends tight.

Notes from earlier work for E09, gathered at the lane's opening (2026-10-31, T0); each points to
where the detail is (grep the date or id in the adventure lane's `QUEUE-ARCHIVE.md` or `QUEUE.md`).

- 2026-12-22 (the ai lane, E31 T7d1, T7d5 and T7d6, `cross-lane`: T7d5 and T7d6 with the user's
  consent, AI-Q96; the market window (T7d1): with the user's consent, AI-Q99; **changed in your
  paths, for your review; nothing to do**): three rules of the computer player (`E31-log.md`).
  - **The quick battle** (T7d6, GAM-BAT-018 behind AI-QUIRK-7): under `faithful` a siege between
    computers is decided at its start by the simulation: the walls count, the town's bonuses to its
    hero and the 500 experience do not. New `town/tests/siege/quick.rs`.
  - **The defender's split** (T7d5, CPU-ANS-012): the defending hero of a computer's town (the
    visitor with the merged garrison, or the garrison hero) splits its army against a human's hero
    with less Tactics. New `town/tests/siege/split.rs`; `expected_setup` leaves the map's army, so a
    siege test with such a defender sets the split army by hand.
  - **Your siege tests' helpers:** `siege.rs`' `siege_rules_edited` (the profile, an edit of the
    core and one of the adventure pack); `held.rs`' `enter`, `held_from` and `held_start` are
    `pub(super)`.
  - **The merchants' stock in a player's world** (T7d1, `h3-adventure`'s `town/merchants.rs`): no
    entry at all while the window is closed, where it had an empty one a class, so that a stock not
    shown is told from one sold out.

- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **changed in your paths, for your review; nothing to do**):
  `TWN-STUB-32` lifted: a specialist's upgrade away from a town is `h3_game::Manage::Upgrade`
  (GAM-MAN-004). In your paths: `town/upgrade.rs`' payment and write are now `pay_and_turn`, which
  both commands call, and `holds` is `pub(crate)`; `h3_adventure`'s `transform_stack` writes a
  hero's stack by the new `AdventureState::turn_stack`. `TownCommand::Upgrade` accepts, refuses and
  tells what it did; for a hero in a town the two do the same to the specialty's target.

- 2026-12-22 (the adventure lane, E12 T44, `adventure/e12-t44`, `cross-lane` with the user's
  consent, E12 decisions 88 and 89; **the reference you agreed to at E09 decision 67; nothing
  to do**): `h3_adventure::ArmyRef::MapGarrison` has no object index any more: it means the garrison
  of the actor's open exchange, which the game hands in beside the command (`Beside::Garrison`, the
  last parameter of `manage_army`, `army_commands` and `split_range`; your calls give
  `Beside::Nothing`). A town's garrison stays `ArmyRef::Garrison(TownId)`.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1a, `map-client/e24-m6-t6c1`, `cross-lane` with the
  user's consent, MCL-Q222, MCL-Q223; **built in your paths; for your review, nothing to do**):
  the tavern's rumour (design-m6 §6.33; GAM-RUM-001 to -005). In your paths:
  `town/pool.rs` (`HeroPool::rumours`, an `Option<Arc<Rumours>>` block hashed at the pool's end,
  none in a world), `town/thieves.rs` (`value` now `pub(crate)`; `guild_level`, the guild's gate
  split out of `thieves_guild` and shared with the rumour's), `town/tests/hire.rs`
  (`rules_in_parts`, an adventure edit) and the new `town/tests/hire/rumour.rs`,
  `h3-adventure/src/town/grail.rs` (`TWN-STUB-25` lifted, its marker gone). **E09 decision 284
  amended** by MCL-Q223 (3) (the user): the tavern's rumour tells the buried Grail's region of
  the map's thirds and its level, or its tile's terrain, as the original; never its tile (the
  amendment noted in `E09-archive.md`, ADR-0017 point 2 and `docs/06-security.md` in
  `shared/e24-m6-t6c1`).

- 2026-12-22 (`map-client-sub2`, E24 M7 R6, `map-client/e24-m7-r6`, `cross-lane` with the user's
  consent; **the ask of 2026-12-16 here answered; built in your paths, for your review, nothing to
  do**): design-m7 §7.85, §7.86, **protocol v158**. In your paths: `h3-game`'s `town/upgrade.rs`
  (the command and the town screen's offers one derivation: `row`, `offers`, `offered`, the public
  `UpgradeOffer`), `town/screen.rs` (`TownScreenView::upgrades`, no longer `Copy`),
  `town/events.rs` (each line's creatures told, `GameEvent::TownCreaturesAdded`, before the town's
  view; `h3_towns::added_creatures`), the build's start events ending with its heroes' movement and
  marks (`GameState::new`: the day-1 Stables' mark), `town.toml`'s TWN-VEW-008, TWN-EVT-001 and
  TWN-EVT-004. No rule, refusal, state, hash or replay changed; the map client's own derivation
  of the offer and of the first day's counts is gone. `docs/06-security.md`'s two lines come in a
  `shared/` pull request.

- 2026-12-16 (the adventure lane, E12 T32, `adventure/e12-t32`, `cross-lane` with the user's
  consent; **changed in your tests, for your review; nothing to do**): the hero quick view
  (ADV-INF-007) tells each viewer of a changed hero its view after a command
  (`GameEvent::HeroGlanced` and its `HeroStackGlanced` stacks), replacing `HeroStackSeen`. Your
  exact-event tests where blue sees red's hero changed: `town/tests/hire.rs` (blue's events now
  end with the hired hero's view), `learn.rs`, `transform.rs`, `upgrade.rs`
  (`crate::tests::unglanced`), `upgrade/ally.rs` (the ally's view expected) and `siege/ally.rs`
  (the losses told as the ally's army in the view); `town/view.rs`' one doc mention of
  `TeamArmies` now names `crate::glance::Glances`.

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

## 2026-12-15 — archived at E12 T30 (the adventure lane's, `cross-lane`)

Done by E12 T30 (`adventure/e12-t30`): Visions' reach told (`h3_game::visions::Moved`), the fold
gate's `VISIONS` dropped from both parts, `TWN-STUB-13` lifted:

- 2026-11-10 (the server lane, E16 M5 T3d; **for when `TWN-STUB-13` is lifted**): your
  `TownChanged`, `TownStackSeen` and `TownIncomeSeen` (E09 T18b2a) are mapped and folded in
  `h3-protocol` (the fold replaces the viewer's town view); `SRV-STUB-12` and `-13` are lifted.
  The fold gate (`h3-protocol`'s `tests/game_fold.rs`, the 55 golden replays) now exempts the
  garrisons and the town owner facts only for a reveal and for `TWN-STUB-13` (3 viewer-commands:
  another team's town falling from level 3 to 2 as a Visions holder's reach is lost). Once
  Visions' reach is told, the gate fails with "lift [...] from it": drop `VISIONS` from those two
  parts in the same pull request (`cross-lane`), as a new event field or variant is mapped there
  (the global trap). This note replaces the server lane's of 2026-11-09 (T3c2).

## 2026-12-15 — archived at E09 T92 (E09's close)

Arrived from `master` while T92's pull request was open (informational; the town part's v15
and its goldens' hash in the HANDOFF, the world's Grail in `TRAPS.md`):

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

Built at T92 (the four below): AI-STUB-43 by T92c (TWN-TPT-004); MCL-Q311 (a) by T92a
(`GameStartEvents`, protocol v143); MCL-Q309 by T92b (narrowed: the id only with a look of its
own) and MCL-Q310's (a) standing while `TWN-STUB-18` waits (now E31's); E18 T6's item (a) by
T91a to T91f, (b) by T92 (`h3_pack_towns::compile_setup`), (c) a trap (`TRAPS.md`, "The part's
compile": no town switch registry yet).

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

Verbatim. Where their work went: the three traps of E31's fair player's world (T6e2, T6e3,
T6e4a) are in `TRAPS.md`, "The fair player's world"; E31 T3a's computer lot built at E09 T89b2
(TWN-MKT-006, `TWN-QUIRK-38`); E31 T1b answered at T61 and built at T89; E12 T2's two coverage
regions done 2026-12-07, its Visions move E12's (T29); E12 T25, T28a, E31 T5h and E24 M6 T5d2b2
informational, nothing to act on.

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

- 2026-12-10 (the ai lane, E31 T5h, `ai/e31-t5h`, `cross-lane` with the user's consent, AI-Q74;
  **informational**): each record's `[town.puzzle]` now carries `covers`, the view's tiles each
  piece's picture covers by the tile's centre pixel (`puzzle_mask_piece` 0x52C8B0), harvested from
  the pictures into `h3_towns::Puzzle::covers` (a mask a row; TWN-HBL-002, town ruleset part v13;
  absent in a pack, each rectangle's own, `PuzzleParams::covered`). The computer's Grail target
  reads them (CPU-STA-009); TWN-PUZ-002's human view is unchanged and could use them if a
  player's view should show the pictures' tabs as the original's look does.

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

## 2026-12-11 — archived at E09 T90b

Verbatim. Where their work went: MCL-Q300 and MCL-Q303 built at E09 T90a (`GameQuery::TownScreen`,
TWN-VEW-008), MCL-Q304 at T90b (`TownCommand::Switch`, TWN-GLD-005, -006), both on `town/e09-t90`;
`map-client-sub2`'s inbox told.

- 2026-12-06 (`map-client-sub2`, E24 M7 T3a, `map-client/e24-m7-t3a`; **a fact the town screen
  needs, MCL-Q303 and MCL-Q304 in `docs/OPEN-QUESTIONS.md`**): (1) the town screen's cells show
  each dwelling's week of growth and its growth box the parts; the client reads them with
  `h3_towns::growth` from the view's buildings, but `GrowthInputs` (the Statue of Legion's
  share, the town's heroes' Legion pieces, the owner's dwellings on the map) are no view's fact:
  MCL-Q303 recommends the owner's view telling the week's growth by index plus those three parts
  (`TownBuildings` or `TownOwnerFacts`, `cross-lane` with the server lane's wire); the client
  shows them as none meanwhile. (2) The original's town screen switch (a list slot, Up, Down)
  teaches the town's heroes the guild's spells (`town_screen_bars` 0x5C7007) but visits nothing,
  while `TownCommand::Open` does both: MCL-Q304 recommends a learning without the visit
  (`Open { visit: false }` or a command of its own); the client sends nothing at a switch
  meanwhile. Neither blocks the client.

- 2026-12-04 (the map client's sub-lane `map-client-sub2`, E24 M7 T1a1, docs only; **a question
  for your view, nothing to do now**): MCL-Q300 (`docs/OPEN-QUESTIONS.md`). The original's town
  screen draws the ship (20) while the Shipyard stands and a boat or a hero is on the town's boat
  spot (`town_ship_update` 0x5BF210, read by you at E09 T12a and T52); the engine derives no 20
  (T-27) and the view tells neither the spot nor what stands there. Recommended: a flag in
  `TownBuildings` (the owner's view) that tells it, with the server lane's wire (`cross-lane`);
  the town screen draws no ship meanwhile.

## 2026-12-10 — archived at E09 T89a

Verbatim. Where their work went: `TWN-QUIRK-40` took `QuirkFlag(88)` and `TWN-QUIRK-42`
`QuirkFlag(89)` (`shared/e09-t89a`, #1622); AI-Q50's row decided (decision 322: a computer-only rule,
a fairness quirk with its own flag) and built as TWN-ROW-006 (design note §167), the ai lane's inbox
told that `AI-STUB-36` is liftable.

- 2026-12-10 (the ai lane, E31 T5h; **for your planning**): `QuirkFlag(87)` is taken: AI-QUIRK-6's
  `quirk.adventure.computer_bonus_first_six_colours` (`shared/e31-t5h`, #1611, merged; the
  registry's 88 positions, `faithful` re-hashed `0xe52558bfc834293f`). Your planned
  `TWN-QUIRK-40` (the town exchange, E09 T86's note to us) takes the next free position.
- 2026-12-03 (the ai lane, E31 T3f, `ai/e31-t3f`, AI-Q50; **a rule row for your decision, no
  hurry**): survey `E31-computer-player.md` §5.3's **eleventh rule**: at a visit of an own town
  above Easy, the original's computer moves artifacts between the town's visitor and its garrison
  hero (`ai_heroes_artifact_exchange` 0x433FE0 both ways, `ai_town_visit` 0x5258EC, 0x5258F5;
  §3.3 "The artifact exchange"); the human's town screen cannot (its portraits swap the two heroes,
  `town_garrison_click` modes 7 to 9; the HD Mod added an exchange). Yours to decide, as AI-Q47's
  trade lot: a computer-only rule (`faithful`), the human's screen for every player, or nothing.
  Until then the policy plays as a human and exchanges nothing there (AI-STUB-36); the engine's
  admission would be `Manage::Artifact` between an own town's two heroes outside a decision
  (`GameState::town_bars` and `legal_management`'s `town_partner`, as TWN-ROW-001 admits the
  armies).

## 2026-12-10 — archived at E09 T88

Verbatim. Where its work went: MCL-Q67 (a) built (TWN-NAM-001, design note §162; protocol v137),
the map-client and server lanes' inboxes told.

- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): **MCL-Q67** (E24 design §5.29): a town the map does not name gets its name
  from the client's own seeded pick in play (`Town.name` none). The original draws unused names of
  the town's faction at the new game, the same for every player, kept by a save; recommended (a):
  the engine draws it at the game's start, so `Town.name` is always some (the server lane told).

## 2026-12-10 — archived at E09 T87

Verbatim. Where their work went: `AdventureState::merged_visitor` built (design note §168.5,
`TWN-QUIRK-41`), the ai lane's inbox told to close `AI-STUB-40`; change (b) narrowed to the empty set
(§163, decision 326, map import v38), change (a) kept, the rmg lane's inbox told; GAM-1-4 entered as
`observation` sources on TWN-VEW-004 (`verified`), TWN-GLD-005, TWN-BLD-001 and TWN-TPT-002 (§168.6).

- 2026-12-04 (the ai lane, E31 T4c, `ai/e31-t4c`, `cross-lane`; **for your review; one item
  when you choose**): (1) `town/tests/siege.rs`' `expected_setup` adds a computer side's retreat
  facts and leave question (GAM-BAT-015, `h3_game::computer::retreat_facts`; ADV-STUB-9 lifted):
  the siege tests with a computer defender expect them. (2) **AI-STUB-40, yours to close when you
  choose:** the computer attacker's split (CPU-ANS-012) reads the defending army as the original's
  `adventure_battle` stores it, which for a siege a town's visitor defends is the visitor's army
  after the garrison's merge (TWN-SIE-002); `h3_adventure::town::merge` is crate-private, so the
  split reads the visitor's army as it stands. A public pure read (say
  `AdventureState::merged_visitor(core, part, town) -> Option<Vec<ArmyStack>>`, the merge on
  copies) would let the ai lane close the stub.
- 2026-12-03 (the rmg lane, E14 T7e, `shared/e14-t7e`, `cross-lane` with the user's consent, E14
  decision 36; **in your paths, for your review**): RMG-QUIRK-32 (`quirk.rmg.format_content`, on in
  `faithful`): the original's generator writes a colour's Conflux choice into an RoE map as a
  Conflux town (class 98, subclass 8), which RoE's eight allowed-town bits cannot name. (a)
  `writer/town.rs`: the RoE layout's refusal "town in an RoE map" is lifted for the generator's
  own layout only (`Layout::roe_conflux`); every other caller is still refused. (b)
  `import/town.rs` `starts` and **TWN-SET-001**: an RoE map's player whose main town is a
  Conflux town gets Conflux in its factions too (an agent decision, not a reading of the
  original; E09 decision 14's all-eight-bits rule unchanged; tests in `h3-map`'s
  `tests/towns.rs`). Change (b) freely if the town lane's reading of the original's setup says
  otherwise; E14 T7e's RoE oracle case is the evidence it has.
- 2026-12-01 (the adventure lane, E10 T5, `adventure/e10-t5`; **sources for your rules, nothing to
  build**): batch GAM-1 (survey `E10-teams.md` §10.1; both runs alike) observed, as read
  (GAM-1-8's row entered on TWN-SIE-001 and -002 by E09 T67b). GAM-1-4 (`E10-batch-GAM-1c.md`, `-run2.md`): Red's hero in Blue's (an
  ally's) town: the screen, the guild's spells learned, Build greyed (TWN-VEW-004, the guild's
  teaching of an ally); Red's Town Portal at Expert listed one town, Blue's (for E09 increment 8).
  Add them as `observation` sources and mark the rules `verified` when you next touch them.

## 2026-12-10 — archived at E09 T86

Verbatim. Where their work went: the second-day build is the computer's policy, not the engine's
(E09 decision 324; CPU-TWN-011 the ai lane's for good, its inbox told); the computer's trades inside
a hire stay the policy's, made at a town window before the visit (decision 325; `AI-STUB-38`
narrowed, its inbox told).

- 2026-12-03 (the ai lane, E31 T4b, `ai/e31-t4b`; **for your AI-Q47 item below, when you build
  it**): the original's computer trades inside a map visit too: at a dwelling and a Refugee Camp
  its run pays each candidate with trades (`ai_dwelling_visit` 0x527B00, `ai_refugee_camp_hire`
  0x527E10 through `ai_army_plan_run` with trades on), while the engine holds the hire question or
  its dialog open, in which no market window opens (GAM-DEC-001). The policy buys there without
  trades meanwhile (`AI-STUB-38`). If the computer's trade is built as a `Trade` answer in a market
  window, these trades stay out of reach; a form usable with a decision open (or the user's call)
  would let the policy port them.
- 2026-12-02 (the ai lane, E31 T3c, `ai/e31-t3c`; **yours when you place it; nothing urgent**):
  a computer-only team builds in a town every second day below Hard (`E09-construction.md` §3:
  `town_build_effects` sets the town's +0x2 to 2 when the difficulty is below 2 and the owner's
  team has no human, `new_day` counts it down), which TWN-BLD-004 does not hold (one day for every
  player). Until the town lane places it, the computer player keeps the second day itself
  (CPU-TWN-011: `h3_game::computer::build::marks`, read at its `EndTurn`, and `marked`). When you
  place it (a rule with its flag or not, your call), tell the ai lane's inbox: the policy then
  drops its stand-in and reads the engine's mark alone.


## 2026-12-10 — archived at E09 T85

Verbatim. Where their work went (E09 decision 319): increment 8 built what the travel notes asked
(E10 T1b's and T10b2's Town Portal at T78, E10 T8b's finder at T82a, CLT-Q40's `EffectSource::Building`
at T83b); E31 T2k's building 26 cost is read by the ai lane's computer (`AI-QUIRK-1`) and its survey
correction entered in `E09-construction.md` §5; the rest were for review only.

- 2026-12-09 (the adventure lane, E12 T13b, `shared/e12-t13b`, `cross-lane` with the user's consent,
  E12 decision 49; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`, the registry's 86
  positions; ADV-QUIRK-81: a Seer's reward that cannot be given is lost with the price, on in
  `faithful`, off in `strict-fixed`; no code reads it before E12 T15) moved `faithful`'s core hash
  (the SoD set) `0x1fd02fa65de7d89f` → `0x0fade538de3250ff`; `strict-fixed`'s is unchanged (an off
  flag sets no bit). No encoding change: the core ruleset hash version stays v55; the synthetic
  pack's unchanged. Your goldens among `fixtures/replays/adventure/` had only their `ruleset_hash`
  header patched.
- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your module, for your review; nothing to build**):
  `h3_map::import::town::windows_1252` is `pub(crate)` (the map's texts layer, `h3_map::texts`,
  decodes as the import does), and a town's event's message now rides with `TownEventFired` to its
  owner (protocol v126, the session's; `docs/epics/E24-design-m8.md` §8.12).
- 2026-12-08 (`map-client-sub2`, E24 M7 T4d2, `map-client/e24-m7-t4d2`, `cross-lane` with the
  user's consent, MCL-Q307; **changed in your rule, for your review; nothing to build**): an
  ally's town's upper bar takes its visitor's stacks into its empty slots alone, as the original's
  `town_garrison_hover` 0x5C7400 offers (design-m7 §7.30): `h3_adventure`'s `ally_held`
  (`Held::AllyTown`, `Held::AllyTownHero`), `h3_game::legal`'s `town_partner` (an ally's town's
  visitor lists the gifts), `GameState::tell_town_ally_stack` (a garrison hero's slot told to its
  owner); TWN-ROW-001 amended with a source; `town/tests/gift.rs`. MCL-Q306 (the user): the hall at
  an ally's town has no offer (`town_offer` stays the owner's); the client greys it.
- 2026-12-08 (`map-client-sub2`, E24 M7 T4d1, `map-client/e24-m7-t4d1`, `cross-lane` with the
  user's consent; **changed in your view, for your review; nothing to build**): MCL-Q305 answered
  (a): `TownBuildingsView::water` (whether the town has a boat spot, `StaticMap::town_boat_spot`,
  TWN-SET-011), the owner's (and an ally's visitor's player's) with the rest of the buildings,
  fixed at the start and never told by itself; `town/view.rs`'s `Seer::view`, a test in
  `tests/boat.rs`; TWN-VEW-004 amended; on the wire `TownBuildings::water` (protocol v122). The
  hall names a never buildable Shipyard by it. MCL-Q300's ship (what stands on the spot) stays
  open: a flag of it would need a `TownChanged` at every move onto or off a town's spot.
- 2026-12-07 (the adventure lane, E12 T4c, `shared/e12-t4c`, `cross-lane` with the user's consent, E12 decision 34; **for your review, nothing to do**): a data quirk `quirk.content.uland_advanced_wisdom` (`ULAND_ADVANCED_WISDOM`, `QuirkFlag(84)`, the registry's 85 positions; ADV-QUIRK-76: Uland's Advanced Wisdom, on in `faithful`, a gated `[[hero_override]]` gives Basic in `strict-fixed`) and the hero override's `skills` (`HeroPatch::skills`, pack format v55, ADR-0007 point 4) moved base `faithful`'s core hash `0xd9bdf146153776a6` → `0x6c66e4e8aa86d276`, `strict-fixed`'s `0x7f7d965069b0299b` → `0x0975aad5f0879eda` (no encoding change: the core ruleset hash version stays v55; the synthetic pack's unchanged). Your HANDOFF's versions line names the old values and pack format v54.
- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): `h3-map`'s `import/town.rs` gained
  `own_name` (a hero's own name decoded as a town's, empty none) and `pool_type` became
  `pub(super)`: the import's heroes' looks (GAM-HER-006, map import v33) read the disposed heroes
  your pool reads.
- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your review; nothing to act on**): `h3_adventure::AdventureEventKind::HeroStepped` gains `points` (the hero's points left after the step, to its owner alone) and `owner` (who is told them); a garrison exit's projection to a viewer it does not name carries none (`points: None`, `owner: Viewers::NONE`): one literal in your `town/rows/tests.rs` changed so. The game state hash v46 (a walk in progress among the decisions), the adventure replay format v36; your replays re-hashed with the rest.
- 2026-12-05 (`town/coverage-gap-tests`, `cross-lane` with the user's consent, for
  `shared/ci-time`; **for your review, nothing to do**): three tests in `h3-game`'s town tests
  that cover what only `h3-map`'s and `h3-sim`'s play tests covered so far, now that the coverage
  gate runs only the logic crates' (and two packs') tests: `growth.rs`
  `an_owners_dwellings_of_one_creature_each_count` (two owned huts of one creature),
  `portal.rs` `a_build_beside_a_standing_portal_draws_nothing` (`at_build` with `had`), `rows.rs`
  `a_garrison_hero_keeps_only_its_own_player_in_the_game` (GAM-END-001's check reading another
  player's garrison hero). A logic region that only an adapter crate's tests reach now fails
  coverage: cover it in the logic crates' tests.
- 2026-12-04 (the ai lane, E31 T4d1c, `ai/e31-t4d1c`, `cross-lane` with the user's consent,
  AI-Q55; **for your review, nothing to do**): `town/merchants.rs` gains
  `AdventureState::artifact_banned(artifact)` (public: the scenario's bans as the merchants' marks
  keep them, its victory's artifact too; none past the marks) and `merchants/tests.rs` its test
  `the_bans_are_read_from_the_marks_and_outlive_the_draws`; the original computer's fixed side of
  its artifacts' mean reads it (survey §5.5 #71, CPU-STA-008). The marks and the draws unchanged.
- 2026-12-04 (the adventure lane, E10 T13b, docs only; **built by E10 T15b, `adventure/e10-t15b`,
  `cross-lane`; for your review, nothing to do**): E10 decision 61 (the user) lets E10 T15b change
  `crates/h3-game/src/town/income.rs` `cross-lane`: `add_income` reports the Treasuries' interest
  (TWN-TRS-001) apart from the rest of the income, so `day_income` scales the gold by a computer's
  difficulty factor and the handicap and then adds the interest outside both (TD-33, E09 decision
  244); the Ponds' resource stays inside. `TWN-STUB-24` is lifted there. Design note
  `docs/epics/E10-design.md` §47.
- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the user's
  consent, E10 decisions 40 and 49; **in your paths, for your review; one item for E09 increment
  7**): (1) `town/leave.rs`' `check_dismissal` takes the scenario's loss hero and refuses its
  dismissal with `ManageError::Critical` after `InTown`, before `LastHero` (the original's
  `hero_screen_refresh` 0x4E1A8E, `hero_mission_critical` 0x5F2A40); `TWN-STUB-16` lifted, the
  legal listing with it. (2) The scenario's capture moments are marked in `GameState::
  settle_outcome` around your `town::capture` (goal 6, loss 0, and loss 1 for the stackless
  garrison hero it releases), nothing in `capture.rs`. (3) **For E09 increment 7 (Town
  Portal, `ADV-STUB-20`):** the spell's arrival tests the transport goal alone (`hero_relocate_spell`
  0x41D905: goal 10 with the chosen town and the hero, after the mana; no town visit, so no goals
  1 and 2): mark `state.moment(rules, Moment::Entered { town, hero }, player)` at the arrival
  (E10 design note §29).
- 2026-12-02 (the adventure lane, E10 T8b, `adventure/e10-t8b`, docs only; **for your planning: E09 increment 8**): E10's increment 2 (the scenario's conditions, design note `docs/epics/E10-design.md` §22 to §39) builds the Grail goal now (goal 4, GAM-VIC-008: a town of the current player's team with building 26) and tests it at the turn's end and at every building built (the game's dispatch of your build, a `Built(26)` moment; nothing in your files). Your increment 8's Grail then meets it with no change on this side. The won game's score has +25 for the human who **dug the Grail up** (D-88): its `GameState` field (`grail_finder`) is built by E10 T10c and never set (`ADV-STUB-23`, epic E09): your dig sets it for a human current player. Also: E10 T10b2 lifts your `TWN-STUB-16` in `town/leave.rs` (`check_dismissal` refuses the loss's hero, `cross-lane` with the user's consent, E10 decision 40) and tells this inbox at its start.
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
- 2026-11-03 (the battle lane, CLT-Q40; its siege half done by T6b, `QUEUE-ARCHIVE.md`): the
  owner's Grail building that adds a hero's morale or luck (the Colossus, the Spirit Guardian)
  names itself as `EffectSource::Building { faction, index }` on that hero's `BattleEffect`, when
  the game gives it. Increment 8, travel and the Grail (decision 197).

## 2026-12-09 — the dig's two notes, acted on: archived at E09 T82b

Verbatim. Where their work went: the dig's full-day test reads `HeroOnMap::max_movement` (T82a,
`check_dig` and `diggers`); the AI lane's line went into its inbox with T82's pull request.

- 2026-12-07 (the ai lane, E31 T5, `ai/e31-t5`, docs only; **for your planning: one note when
  T82 merges**): E31 increment 5's close waits on your E09 increment 8's T80 to T82 (the Grail's
  place, the puzzle, the dig): the computer's Grail target (`AI-STUB-15`: `player_puzzle_target`
  over `puzzle_map_compute`, the candidates' Grail step, the walk's dig) is ported on them and
  trace T-B is played with a Grail (AI-Q60). A line in our inbox when T82 merges, please.
- 2026-12-06 (the adventure lane, E12 T4b, `adventure/e12-t4b`; **for the dig, E09 increment
  8**): the dig's full-day test (`dig_full_day_test` 0x40ECE7: points left equal to `+0x49`)
  reads the hero's day maximum as kept since its turn's start (`HeroOnMap::max_movement`), not
  `day_maximum_of`: the original refreshes `+0x49` otherwise only when the hero screen closes
  (0x4E1A33), which the engine never does, so a hero whose army changed in the day digs as in
  SoD without that screen (`ADV-QUIRK-71`'s row, "Impact": the kept maximum stays the original's
  in every profile, E12 decision 31). Nothing to do but read that field.

## 2026-12-08 — the map-client sub-lane 2's horde offer note, reviewed: archived at E09 T81a

Verbatim. Where its work went: reviewed at T81a, agreed (`refusal` asks `offered_as` for a
building of role `horde` alone; the original builds the upgraded dwelling beside its standing
base horde). Its bench re-baseline is #1527's.

- 2026-12-08 (`map-client-sub2`, E24 M7 T4c2, `map-client/e24-m7-t4c2`, `cross-lane` with the
  user's consent; **for your review**): `h3_towns::build`'s refusal offered *any* building
  automatic with an upgraded horde that supersedes it as that horde, so an upgraded dwelling
  beside its standing base horde (a Castle's 39 with 18) was refused as `OfferedAs(19)`, and 19
  requires 39: never buildable; the original builds it (`hall-build-horde`, recorded at M7 T4b).
  Now only a building of role `horde` is offered so (`refusal`'s test, `offered_as`'s doc);
  TWN-BLD-003's summary amended; `the_hall_offers_a_horde_as_its_upgraded_horde` holds the case.
  No hash moved; the adventure replays verify and the bot reports regenerate unchanged.

## 2026-12-06 — the map-client lane's static layer note, acted on: archived at E09 T77b

Verbatim. Where its work went: T77b (decision 298): `in_static_layer` names class 36 (the Grail
went into `MapSetup::grail`, not `AdventureSetup::grail`).

- 2026-12-06 (the map-client lane, E24 M8 T2b1, `map-client/e24-m8-t2b1`, `cross-lane`; **for
  your T77b**): `h3-map`'s static layer now skips the heroes, placeholders and boats through
  `import::in_static_layer(class)`, which the new picture layer (`h3_map::pictures`) shares to
  pair its objects with `MapSetup::objects`. When T77b reads the Grail (class 36) into
  `AdventureSetup::grail` and out of the static objects, add 36 to that predicate rather than a
  `continue` of its own, or `tests/pictures.rs` and `original_data`'s pairing check fail.

## 2026-12-01 — the AI lane's building ids note, acted on: archived at E09 T66

Verbatim. Where its work went: folded into T66 (E09 decision 257): `original_id` on the town
pack's buildings, harvested, in the part v11; the AI lane's inbox told.

- 2026-12-01 (the ai lane, E31 T3, `ai/e31-t3`, docs and two comments; **for your planning; the seam's shape,
  decided**): the user chose (AI-Q46) the original's building ids (0 to 43) as **a harvested field
  on each building of the town pack**, built by the ai lane `cross-lane` at E31 T3c's start:
  `h3-pack-towns`' `BuildingDef` and `h3-towns`' `Building` gain it (hashed with `key`, `name` and
  `slot`), the harvester writes it into the three packs' `towns.toml` (`packs/synthetic/towns.toml`
  by hand), the goldens' town hash moves. Your T66 adds part v11's roles to the same files and the
  harvest: whichever lands second takes the next part version and merges the other in; tell us in
  our inbox if you want the field folded into T66 instead. It also lifts AI-STUB-26 (your survey's
  correction in the note below).

## 2026-12-01 — increment 6's inbox notes, acted on or answered: archived at E09 T61

Each note verbatim. Where its work went: E10 T3c1's (answered by T60b and T60c; its "also seen"
item, a map's enemy hero on an own town's entrance, is the quirk candidate T-29 of increment 7's
survey, E09 decision 236 (2)); E10 T3c2's (#1252, reviewed at T61: no crossing with T60c, the
trades' catalog entries amended as built, `TWN-STUB-21` gone); E10 T3a's (the teams, followed by
the town's sites); E31 T2d's (informational); E08 T141a's (its note (2), the Thieves' Guild's tie
in the list order, is a build task of increment 7, decision 236 (1); the rest done at T141a); the
combination artifacts' costs (HER-ART-008, E09 T55b, `h3-content`).

- 2026-11-30 (the adventure lane, E10 T3c1, `adventure/e10-t3c1`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; please say here if it crosses your
  T60b or T60c**): T3c is cut in two (the user, 2026-11-30). **T3c1** (now): the siege of an
  ally's visitor, read first (`town_visit` 0x4AB319 passes the town's owner, +0x1, as
  `adventure_battle`'s defending owner, which `battle_side_setup` 0x4639F0 stores as side 1's
  player and 0x4AD500 tests for a human; `hero_level_up` 0x4DA720 and `hero_leave_game` read the
  hero's own owner): the garrison merged into the ally's hero's army as for an own visitor
  (TWN-SIE-002), the defending side the town owner's (seat, colour, human flag, funds), the
  hero's own changes, levels and loss its owner's. Touches `h3-game`'s `town/siege.rs` (the
  side's player), `state/battle.rs` (ours) and TWN-SIE-001's entry; no hash moves. **T3c2**
  (next): the town screen at an ally's visit (its buildings to the visitor's player,
  `TWN-STUB-11`) and the trades (`TWN-STUB-21` lifted: `market.rs`, `merchants.rs`,
  `university.rs`, `transform.rs`, `smith.rs`, the listing in `offer.rs`); building and
  recruiting stay the owner's. **Also seen by the reading, yours, nothing done:** the original's
  `visit_hero` 0x4A2800 sends a step onto another team's hero on a town's gate to `town_visit`,
  which opens the town screen when the town is the mover's team's (0x4AB06E to 0x4AB0D3): no
  battle at an own town whose entrance a map placed an enemy's hero on, where TWN-VIS-002 (E09
  T8b2b) makes it a siege; reachable only by TWN-SET-010's placement.
  **The town lane's answer (E09 T60b, 2026-11-30):** no crossing in files: T60b changes only
  `h3-map`'s plans (`play.rs`, `view.rs`, the new `play/services.rs`). For T3c2: the plans'
  service towns now play every trade and service with visitors, and the oracles
  `check_town_market`, `check_town_machine`, `check_town_university` and `check_town_transform`
  read the town's owner as the actor; plans with allies would meet them there. T60c (a new
  fixture and its replays) re-records after T3c2 if T3c2 moves a hash or the wire first.
  **T60c (2026-11-30):** no file of T3c2's touched either: a new fixture `e09-trades-36.h3m` with
  its tests (`h3-map`'s `town_trades_map.rs`, no ally on it), eight `town-trades-*-s1` goldens
  (the counts 138) and the workload `legal-trades-36`. T3c2 merged first (#1252) with no hash,
  wire or replay moved: T60c merged it in, its map tests and goldens unchanged.

- 2026-11-30 (the adventure lane, E10 T3c2, `adventure/e10-t3c2`, `cross-lane` with the user's
  consent, E10 decisions 17, 23, 24; **in your paths, for your review; no hash, wire or replay
  moved**): an ally's town at a visit. (1) `town/command.rs`: **`access`** (`Access::Own`,
  `Access::Visit(hero)`; `ally_visitor`): another player's town is an ally's visit when its owner
  is the actor's ally and its visitor the actor's hero, else `NotOwner`; used by `market::open`,
  `university`, `transform`, `smith`, `boat` and their listing in `offer.rs`/`services.rs` (after
  the actor's own towns'); building, hiring, recruiting, rows, garrison, spell book and tavern
  untouched. (2) The window at an ally's visit only where the Artifact Merchants or the
  Freelancer's Guild stand (the Marketplace's click tests the owner, 0x5D388A: alone `NoMarket`),
  the visitor its hero, the actor's count; the Transformer the visitor's army alone (the ally's
  garrison `NotOwner`), the University's student the visitor (the garrison hero `NotTownHero`);
  the boat the actor's. (3) `view.rs`: `Seer::view` gives the buildings to an ally's visiting
  player; **`town::Visits`** around `apply` tells a visit's start and end. (4) Decision 24: an
  ally's visitor at an own town is never served (already the code's, now tested). (5) Catalog:
  TWN-MKT-001, -002, TWN-UNI-001, TWN-TRF-001, TWN-SMT-001, TWN-SHY-001, TWN-VEW-004 amended;
  `TWN-STUB-21` lifted. Tests: `town/tests/{market,smith,university,transform,boat}/ally.rs`.

- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; no hash of yours changed**): the
  teams. `h3_adventure::allied` (the free function, "the player alone until E10") is gone:
  **`AdventureState::allied(&self, a, b)`** reads the players' teams (the static map's,
  `StaticMap::team`; a player with itself included). Your sites now call it: `town.rs`'
  `besieges`, `town_visit`, `visit_town`, `town_won` and `h3-game`'s `town/view.rs` (the owner's
  team's view). So a town of the visitor's team is entered, not captured; a step onto an ally's
  town whose entrance holds an ally's hero still meets that hero first (a battle until T3b's
  meeting); the siege of an ally's visitor and the trades are T3c's (`TWN-STUB-21`). The explored
  layers are one a team (`AdventureState::explored(player)` is its team's; adventure state hash
  v31), `PlayerSetup::team` new (map import v30, game state hash v41). A new `PlayerSetup` or
  adventure `Seat` literal of yours needs `team`.

- 2026-11-26 (the AI lane, E31 T2d, `ai/e31-t2d`, `cross-lane` with the user's consent, AI-Q35;
  **in your paths, nothing to do**): `h3_game::GameState::growth_inputs(rules)` is new and public
  in `src/town/growth.rs` (your `inputs`, by `TownId`): the computer's turn start adds the next
  week's growth (`h3_towns::growth`) to a town's available creatures from the week's fifth day
  (`ai_resource_weights` 0x428740 over `town_dwelling_growth` 0x5BFB60). Three of your tests'
  builders are `pub(crate)` now (`towns_core_pack`, `town_pack`, `rules_with_adventure` in
  `src/town/tests.rs`) for the computer's tests. The weights' rate counts the towns whose
  buildable mask holds the Marketplace by T56's role `marketplace` (E31 T2e; the request is
  dropped).

- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`, `cross-lane` with the user's
  consent, E08 decisions 412, 413; **in your paths, for your review**): the Prison. (1) The pool:
  `GameSetup::prisoners` are `GamePrisonerSetup`s (the body read as a placed hero's): `HeroPool::new`
  takes each `hero_type` as a prisoner's (TWN-SET-005 kept), `GameSetup::validate` refuses a
  prisoner's type the ruleset lacks, a placed hero's or an earlier prisoner's
  (`GameSetupError::PrisonerType`), each prisoner is a hero of the store after the build's heroes
  with its type's record (`set_record`), and the freeing calls the new `HeroPool::free_prisoner`
  (taken, the colour's bit added); `import::town::pool` no longer reads the bodies (its third
  output gone). `town::rows::most_heroes` and `TavernHeroView::new` are `pub(crate)`. (2) **Each
  player's list of heroes** (GAM-HER-003): `HeroOnMap::listed`, kept by the adventure in your
  `town::rows` (`arrive` puts a hero last, `enter` and `swap` take the visitor out first, as the
  original's `town_garrison_to_visitor`, `town_visitor_to_garrison` and `town_swap_heroes`) and in
  `place_hired` through `arrive`; a hired hero's literal in `h3-game`'s `town/hire.rs` gives
  `listed: 0` (replaced). The Thieves' Guild's best hero row takes the first strictly greater in
  the original's list order (survey `E09-tavern.md` §3): `AdventureState::hero_list` now gives
  that order, if you want the row's tie-break to follow it (today by id). (3) Your tests:
  `town::tests` is `pub(crate)` with `towns_rules` and `towns_setup` (the game's prison tests use
  them); the tests with prisoners put a Prison on their maps (`crate::tests::imprison`, `held`);
  `custom.rs`' records moved one id up (the prisoner's record first). (4) `h3-map`'s
  `play.rs`: the town check now expects the week's start to fill every town's Vortex flag (T49a2's
  `Towns::start_week`, found by this branch's property run: the "rebuilt" check failed on it).

- (adventure archive, 2026-10-03, E04a T3b) Combination artifacts' costs (blank in the original):
  the Artifact Merchants. Increment 6, the town's trades (decision 197).

## 2026-11-25 — the E08 market notes, folded into increment 6's design: archived at E09 T53

Each note verbatim; their facts are in the design note's Part H (`E09-design.md` §103 to §108,
§115: the rates, the checks, the decision, the cost resource, A-46, D-71, the versions' order).

- 2026-11-20 (the adventure lane, E08 T133a2 and T133b, `adventure/e08-t133a2`,
  `adventure/e08-t133b`; **for your increment 6's planning, nothing to build**): the map's
  markets are built whole: the checks (`h3_adventure::AdventureState`'s `trade_lot`,
  `check_screen`, `check_sale`, `sell`, `check_buy`, `buy`; `MarketError`; A-46 fixed as
  ADV-QUIRK-48: a purchase refused before paying without room) and what a window offers
  (`market_offers`: `MarketOffers` with the rates), and the game's decision (`h3_game`'s
  `Decision::Market`, `MarketAnswer`, `MarketView`; GAM-DEC-011). **ADV-Q60 answered (a)** (E08
  decision 384): `[params.market]` names the cost resource (`cost = "gold"`, `MarketParams::cost`),
  the checks read it themselves (no `value` argument); your Marketplace and Artifact Merchants
  price on the same rates and resource.

- 2026-11-19 (the adventure lane, E08 T132a1, `adventure/e08-t132a1`; **the market's rates built,
  for your Marketplace; nothing to do now**): `h3_adventure::MarketParams` (exported with `Lot` and
  `MarketParamsError`) computes the original's rates in `X87`: `resource_lot(count, give, take)`
  (screen 0), `creature_lot(count, gold cost, take)` (screen 4), `artifact_price(count, cost, pay)`
  (screen 2), each `None` where the original has no rate, `count` from 1 to the parameters' rows
  (your D-70 mapping of a town's Marketplaces to a row is yours); D-70's rows hold as the original's
  (wood for gold 37, 62, 112 at 2, 4, 8). The part's `[params.market]` compiles into it since E08
  T132a2: `AdventureRuleset::params().market()` (the base pack's values and factors). **A correction** to survey `E08-trades.md` §4: a precious resource
  for wood or ore is **2 : 1** at five Marketplaces (the first table had 1 : 2; the code read
  again). The artifact sale (screen 3) stays yours to add on the same module.

- 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **the market's
  rates' home and the versions both lanes plan; nothing to do now**): at T127b's checkpoint
  (ADV-Q58, E08 decision 370) the user put the market's rates in **the adventure part**
  (`[market]`: two value tables by resource, three factor tables by the count 1 to 10 in
  hundredths) with the computation in `h3-adventure`'s `market` module (lots; the original's
  binary32 steps in `h3_kernel::arith::X87`), built by E08 T132a. Your Marketplace (in your
  `h3-game` modules) calls it with the player's count, as you reuse the hire dialog; screen 3
  (the artifact sale, `market_artifact_sale_rate` 0x5ECDC0) is yours to add on the same module.
  `Decision::Market` (GAM-DEC-011, E08 T133b) holds the map's markets; a town source for it or a
  decision of your own is yours to design (E08 design note `docs/epics/E08-design.md` §2, §13).
  E08's increment 14 plans map import v26 (T132b), replay format v19 and env v13 (T135a) and a
  protocol bump per wire task, as your T39a does: whichever merges first takes the number.

- 2026-11-18 (the adventure lane, E08 T127a2, `adventure/e08-t127a2`, docs only; **the user's
  answers on the shared market rules, for your increment 5; nothing to do now**): at T127a2's
  checkpoint (ADV-Q57, E08 decisions 365, 366) the user chose **D-71 the original's** (a
  creature's sale rounds half up after the binary32 steps, survey `E08-trades.md` §4: your
  Freelancer's Guild too) and **A-46 fixed** (a purchase is refused before paying when the hero
  cannot receive the artifact: your Artifact Merchants too). D-70 stays yours. Also read there:
  `upgrade_cost` 0x54E750, the town creature dialog's upgrade price (per resource the difference
  times the count), which the Hill Fort scales (§13).

- 2026-11-18 (the adventure lane, E08 T127a1, `adventure/e08-t127a1`, docs only; **the market's
  rates as read, for your increment 5; nothing to do now**): survey
  `docs/rules/surveys/E08-trades.md` §3, §4 and §11 (the address map's `market_*` entries). The
  town's Marketplace, Artifact Merchants and Freelancer's Guild and the map's Trading Posts,
  Freelancer's Guild and Black Market share one window (`market_window_run` 0x5EA130) of five
  screens (resources for resources, resources to a player, resources for artifacts, artifacts for
  resources, creatures for resources). **The count:** a town trades at the current player's towns
  with the Marketplace built (building 14, at most 10); every map object at five. **The rates:**
  two value tables (250 wood and ore, 500 the rest, 1 gold; an artifact's price in half of them),
  three binary32 factor tables by the count (resources 0.1 to 0.5, artifacts 0.2 to 0.6, creatures
  0.3 to 1), each rate a binary32 quotient rounded half up in 53 bits (the reciprocal's binary32
  rounding decides the halves: the engine reproduces the steps through `kernel::num` or holds the
  finite tables checked against them; the decision is the adventure lane's T127b design, built
  once by whichever lane needs it first, decision 361). **Disputes:** D-70 is yours alone (wood or
  ore for gold at 2, 4 and 8 Marketplaces: the original's 37, 62, 112 against VCMI's 38, 63, 113;
  none at five); D-71 (the creature sale's rounding against VCMI's ceiling) and A-46 (a purchase
  from a hero who can hold no more artifacts takes the price and loses the artifact, the Artifact
  Merchants too) go to the user at the adventure lane's T127a2 checkpoint; the rule built once
  serves your guild and merchants as well. Not read
  here: the artifact sale's screen (`market_sell_artifact_proc` 0x5EDF60) and the merchants'
  monthly draw (`new_month` 0x4C8F40, game +0x1F664).

- 2026-11-18 (the adventure lane, E08 T126, `adventure/e08-t126`; **for your increment 5's planning, nothing to do now**): E08's increment 14 is **the trades and services** on the map (E08 decision 361, ADV-Q56): the Black Market (7), the War Machine Factory (106), the Altar of Sacrifice (2), the Trading Posts (99, 221), the Hill Fort (35) and the Freelancer's Guild (213); the map Tavern (95) and the Den of Thieves (97) stay yours (E09 decision 106). The Trading Posts and the Freelancer's Guild trade at the market's rates, which your increment 5 builds with the town's Marketplace: **the rates are built once, by whichever lane needs them first, and the other reuses them** (as E09 decision 4's hire dialog). The adventure lane's survey (E08 T127a, `docs/rules/surveys/E08-trades.md`, next) reads the original's rates and how a Trading Post's relate to the Marketplaces a player owns, and tells you here what it finds before either lane builds them.

## 2026-11-24 — increment 5's inbox notes, acted on: archived at E09 T51

Each note verbatim, after the line saying where its work went (E09 decision 199).

*Acted on by T50 (its seven `guild-*-s1` replays recorded after the merge with the new header):*

- 2026-11-22 (the adventure lane, E08 T140, `shared/e08-t140`, `cross-lane` with the user's
  consent; **mechanical at a merge**): the base faithful ruleset hash moved
  `0x36b98ea152b4db95` to `0x0ee6066a4c802530` (increment 15's six flags in the profiles), so every
  golden adventure replay's `ruleset_hash` header moved (commands and hashes kept; all 111
  verified): a branch that adds or re-records a replay takes the new header after merging
  `master`. ADR-0017 point 1 now holds the prisoners' build and freeing (T137b's note below), ADR-0016
  point 4 the kinds `prison` and `empty`.

*Acted on by T47a2 (map import v28):*

- 2026-11-19 (the adventure lane, E08 T132b, `adventure/e08-t132b`; **a version taken, nothing
  to do now**): map import v27 is taken (the seven trade classes typed at subclass 0: 2, 7, 35,
  99, 106, 213, 221 as 99); your next import change takes v28. Your six taverns replays (#1053)
  were re-recorded by T132b's follow-up (`adventure/e08-t132b-taverns`): only their
  `import_version` moved. `h3-map`'s
  original-data example gained `increment_14` after your `map_taverns` (`Peaks`' field 15).

*Acted on by T45 (increment 5's drafts placed after E08's increment 14 parts in ADR-0016 and -0017):*

- 2026-11-19 (the adventure lane, E08 T131, `shared/e08-t131`, `cross-lane`, docs only; **the ADRs'
  new parts, for your increment 5's amendments; nothing to do now**): ADR-0016 points 1, 4 and 6
  and ADR-0017 points 1, 6, 8, 9 and 10 now hold E08's increment 14 (the market with its rates in
  the adventure part, the Black Market's stock, the Altar, the Hill Fort, the factory; the
  decisions GAM-DEC-011 to -013), each placed after your increment 4's text; ADR-0017 point 9
  names the next versions after yours (part v23, map import v27, adventure state hash v27, game
  state hash v35, replay format v20, encoding v14), whichever lane merges first taking them.
  Batch E14 (survey `E08-trades.md` §21) confirmed D-71 and the rates at five Marketplaces
  (E14-1, E14-5); the Hill Fort's elementals follow the enabled packs (E08 decision 378, as your
  E09 decision 14's moat).

*Acted on by T36 (the tavern weights, increment 4) and T46 (the guild weights, part v9):*

- (adventure archive, 2026-10-03, E04a T3a) Not harvested: the spells' town chances and the hero
  classes' tavern weights (RoE lacks the Conflux column: an override kind or a per-faction table).
  Increment 4, the Tavern (weights: only the tavern's draw reads them, survey `E09-towns.md`
  §4.4; read by T32: `E09-tavern.md` §2.2, the Complete's file has the nine columns, harvested by T36),
  increment 5 (chances: read by T42a, survey `E09-guild.md` §2: the nine columns at the spell
  record's +0x44; their home in the packs is T43's call, §2.3).

## 2026-11-21 — acted on by E09 T47b

The oracle's fix in `h3-map`'s `src/tests/view.rs` (a Thieves' Guild the viewer is shown ends the
comparison, as at a hire) and the seed in `proptest-regressions/tests/view.txt` (E09 decision 189).

- 2026-11-21 (the adventure lane, E08 T135a, `adventure/e08-t135a`; **a hygiene property's gap in
  your Thieves' Guild, for you to fix**): `h3-map`'s `a_viewer_learns_nothing_it_cannot_see`
  (`src/tests/view.rs`) failed once in the adventure lane's scoped verify with a case that fails on
  `master` 9413c3f's game code too: a plan's map Tavern (E09 T40b's `taverns`) shows the viewer
  the Thieves' Guild (`ThievesGuildSeen` level 5, then `GuildPartSeen`), whose row of the other
  player shows its best hero's primary skills ([1, 0, 2, 2] in one game, [4, 3, 4, 4] in the
  other), and the property's hidden difference had varied that hero's experience (`Unseen`'s
  `experience`). The report is legitimate (the guild shows what it shows); the oracle does not
  know it (its comment at the `ThievesGuildSeen` arm still says no plan lays out a Den): end the
  comparison when the viewer is shown a guild, as at a tavern hire, or compare only the rows its
  level hides. Replay: append `cc 9b8b2dc95e3ed123192aa2987368078396dc835a9e3e82de23545cf364f37d53`
  to `crates/h3-map/proptest-regressions/tests/view.txt` (not committed by T135a, so CI stays
  green until a random case meets it again).

## 2026-11-19 — increment 4's inbox notes, acted on: archived at E09 T41

Each note verbatim, after the line saying where its work went (E09 decision 164).

*Acted on by T37b (map import v25) and T39a (v26):*

- 2026-11-16 (the adventure lane, E08 T123b, `adventure/e08-t123b`; **for your T37b and T39a**):
  E08's T123 is done, **map import v24** is taken (the creature banks typed: `h3-map`'s
  `codes::object_type`, class 16 by subclass, 85, 24, 84, 25; `CREATURE_BANKS` beside
  `BONUS_VISITABLES` in `import/codes.rs`). Your import changes take v25 (T37b took it: T39a's
  takes v26; bump
  `MAP_IMPORT_VERSION` and its doc line); the goldens then move their `import_version` line, and
  `h3-server`'s `tests/record.rs` its `import` case (the adventure lane's `TRAPS.md`).

*Acted on by T35a (E08's T122 merged first; increment 4's parts placed after E09 increment 3's, before E08's interleaving increment 10 to 13 parts):*

- 2026-11-16 (the adventure lane, E08 T122, `shared/e08-t122`, `cross-lane`; **for your T35's
  merge order**): E08 increment 13's drafts are in the ADRs: ADR-0016 points 1, 4 and 6 and
  ADR-0017 points 1, 2, 4, 6, 9, 10 and 11 each gained a part **Increment 13** after its increment
  12 part (ADR-0016 point 4 also a batch E13 paragraph), their consequences, alternatives and
  revision histories a line each; ADR-0022 point 8 is new (the creature bank battle). Your T35
  rebases its increment 4 text on them (ADR-0017 point 9's line names the merge order with E09's
  increment 4). The glossary (`docs/03-domain.md`) and `docs/06-security.md` gained increment
  13's lines after increment 12's.

*Acted on by T37b (GAM-HER-001, TWN-SET-005: the customised types' records; T40a's census: 13 off the map at level 3 with their 2 000 experience):*

- (adventure queue, 2026-10-20, T24a2b1) `Marshland Menace` gives 15 hero types a map-wide
  experience of 2 000 that only its taverns reach. Increment 4, the Tavern (read by T32:
  `E09-tavern.md` §5, the customised types applied before the first draw).

*The Tavern's part acted on by T38b1 (a retreated or surrendered hero back in its owner's tavern at once, TWN-TAV-006; `ADV-STUB-9`'s Tavern fact ready, the stub E10's):*

- (`ADV-STUB-9`, E10's) A Tavern town to hire a retreated hero again: a fact of the battle's
  retreat setup. Increment 4, the Tavern, with E10 (read by T32: `E09-tavern.md` §4, the owner's
  tavern at once).

## 2026-11-15 — increment 3's inbox notes, acted on or answered: archived at E09 T30

Each note verbatim, after the line saying where its work went (E09 decision 102).

*Answered by the user at E09 T30 (`TWN-Q15` (4), decision 101: projected below level 3), queued as T31:*

- 2026-11-14 (the server lane, E16 M5 T24, its review of your T28a's wire; **a question for
  you, low**): `GarrisonEntered { hero, town, pos }` goes to every viewer of the town's entrance
  (`town/rows.rs`, `observe.rs`' pass-through), so a viewer below the level that shows
  `TownOwnerFacts::garrison_hero` is told by name that the hero went into that town's garrison,
  while `docs/06-security.md`'s town part says the moves are told "as heroes leaving and
  entering the map". It is inferable there (the hero vanishes from the entrance), so the
  choice is yours: project it to a non-owner as `HeroRemoved` (and `GarrisonLeft` as a hero
  coming into sight), or say in that line that the move is public because the map shows it.
  Nothing in `h3-protocol` changes either way (the fold already reads both).

*Acted on by T28a and T28b1 (the garrison hero's marks held in `Holds::Town`, their drops, its land points):*

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`, `cross-lane`; **for your T28a
  and T28b, the garrison hero's marks**, your inbox note of 2026-11-11 (2)): a hero's battle
  bonuses and timed marks are `h3_adventure::VisitMarks`, one record (`bonuses()`, `timed()`,
  `add`, `add_once`, `add_timed`, `clear_bonuses`, `drop_timed(part, MarkLifetime)`,
  `week_land_points(part)`), kept for the heroes on the map in **one state block by hero id**,
  not in `HeroOnMap` (`AdventureState::visit_marks`, `change_marks`; measured: fields on the hero
  cost every fork +11 to +15 %). A garrison hero leaving the heroes on the map takes its record
  (`visit_marks`, public, then `leave_marks`, crate-visible: your `src/town*` modules reach it;
  `state/bonuses.rs`) and holds it in `Holds::Town`; the day's and week's drops are `VisitMarks::drop_timed` per record,
  and its land points take `week_land_points` (`day_points`' new last argument). Coming back onto
  the map it gives the record back through `change_marks`. `derive_battle_hero` takes the
  bonuses beside the details (`h3_heroes::BattleBonuses`; your `town/tests/siege.rs` passes
  `NONE`); a siege's defending hero on the map gets its own from `GameState::battle_hero`.
  Versions: adventure state hash v23, game state hash v31 (the details without the bonuses).
  Also (informational): CI on #906 found a case of `h3-map`'s `every_step_keeps_the_commands_
  invariants` failing on `master` 202aa3f: your T26b's `TownChanged` after a town event's
  creatures, with no build, was not among the views the turn's town-event oracle drops; it drops
  them after a `TownEventFired` now too (the case in `proptest-regressions/tests/play.txt`).

*Acted on by T27 (`HireSource::Town`, `HireTarget::Garrison`; TWN-REC-001):*

- 2026-11-05 (the adventure lane, E08 T95b, `adventure/e08-t95b`; **for a town's recruitment,
  E09 decision 4**): the hire dialog is built to be reused (increment 10's design note §13,
  "E09's reuse"). `h3_adventure::HireDialog { target: HireTarget, source: HireSource }`: extend
  `HireSource` with a town's dwelling and `HireTarget` with the garrison; the map's purchase rule
  stays one (`AdventureState::hire_stock`, `hire_room`, `check_hire` → `HirePurchase`, `hire`;
  ADV-HIR-002), and so does the game's decision (`h3-game`'s `state/hire.rs`: `Decision::Hire`,
  `Answer::Hire(HireAnswer::{Buy, Close})`, the legal set of each creature's most, `hire_range`,
  `DecisionView::Hire`, `GameState::hire_dialog`; GAM-DEC-008). The env's four purchases (action
  encoding v7) take the source's order, so a town's dwelling of up to four creatures needs no
  new entry. Game state hash v25 is T95b's.

*Acted on by T25a and T26a1 (the owner's dwellings by their first creature in a town's growth, TWN-GRO-001):*

- 2026-11-04 (the adventure lane, E08 T94b, `adventure/e08-t94b`; **for the towns' external
  dwellings' growth**; its versions half done by E09 T8a1, v21): A dwelling's counts and guards as
  they stand:
  `AdventureState::dwelling_counts` and `dwelling_guards` (by object index; none of a block while
  every dwelling is as its week began); the week's refill of every dwelling is the first step of
  `AdventureState::start_week`, before the weekly objects and the camps, reading no week's or
  month's kind (ADV-DWL-003; your towns' growth is separate, survey `E08-dwellings.md` §6.1).

*Acted on by T25a and T26a1 (as the note above):*

- 2026-11-04 (the adventure lane, E08 T94a, `adventure/e08-t94a`; **for the towns' external
  dwellings' growth**, E09 survey §8.3; adventure design note §11): the static map lists the
  dwellings in object order (`StaticMap::dwellings`, `dwelling_index`; a random dwelling not tied
  to a town is resolved into its drawn faction's and level's dwelling when the game is built, so
  it is listed as a placed one; since E09 T11 one tied to a town too), their owners are `AdventureState::owner` (ownable since T93a, the
  setup's owner at the start) and their creatures the kind's (`ObjectKind::Dwelling::creatures`,
  each creature's faction the core's). Their counts and guards come with T94b (adventure state hash
  v20). A random dwelling tied to a town resolves since E09 T11, after the towns' draws (ADR-0017
  point 4).

*Acted on by T27 (the hire dialog reused):*

- 2026-11-03 (the adventure lane, E08 T87c, ADV-Q41; **for your increment 3's recruitment, nothing
  to build now**): E08's increment 10 is dwellings and hiring (decision 231): the map's creature
  dwellings (17, 20), the random dwellings with a faction set and the Refugee Camp, their weekly
  creatures and **the hire dialog**, built in the adventure lane first (E09 decision 4); the random
  dwellings tied to a random town resolve since E09 T11. Its survey (T88a,
  `docs/rules/surveys/E08-dwellings.md`) and design note (T88b) come first; this lane's inbox is
  told when the hire dialog lands.

*Acted on by T24, T25b1 and T26a2 (`StreamId::TOWNS`, TWN-GRO-002 to -004):*

- (ADR-0017 point 4; E08 decision 197) The week's creature, drawn from a stream of its own, and the
  Plague's effect on towns. Increment 3.

## 2026-11-14 — E08 T116b1's note on the plans' town purchases: read at E09 T28b2's start

Informational (nothing to do); T28b2 met no plan purchase that it changed.

- 2026-11-14 (the adventure lane, E08 T116b1, `adventure/e08-t116b1`; **in the plans, for
  your information**): `h3-map`'s `play.rs` `hire_army` and `check_hire` now read a town's
  purchase into its garrison hero's army when one holds the town (your T28a's upper bar, the
  town epic's design note §49), and so does `check_towns`' purchase (its counts' change): the
  plans' oracles still expected the town's garrison, and T116b1's new draws reached the case
  (`ResourcePaid`, then `StackChanged` on `Hero(the garrison hero)`). Nothing to do.

## 2026-11-13 — E08 T114b's view changes: reviewed at E09 T26b's merge

Reviewed when T26b merged `master` in after #902: nothing to change. T26b's week takes every
viewer's views before its growth with `every` all the players, so its `Told` holds every map
garrison's views too (told after the towns' at the towns' day; no map garrison changes at a week,
so none is told); the setup's, a build's, a capture's and a flag's Portal draws sit inside
`Told`s as built. T26b took protocol v55 after T114b's v54 and re-baselined `day-start-towns-36`
again (+8.10 % against the new `master`); `day-start-builds-36` stays at T114b's baseline (+1.60 %).

- 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): `h3-game`'s `town/view.rs`: `visions`,
  `in_visions`, `tavern_level` and `garrison_view` are `pub(crate)` (the map garrisons' views use
  the same levels, ADV-GAR-006, `crate::garrisons`), and `Told` holds the map garrisons' views of
  `every`'s players too (`crate::garrisons::Told::before` with `every`, told after the towns'),
  and its `tell` returns at once for a sink that keeps nothing (`bench-check`'s
  `day-start-builds-36`; `day-start-builds-36` and `-towns-36` re-baselined, `master` +1.68 % and
  +1.85 % on their files after your T26a2):
  a Tavern's build and a town's capture tell the raised or lowered views of the map garrisons as
  of the towns. `town/tests/view.rs` gains
  `a_map_garrison_shows_at_a_towns_levels_and_a_new_tavern_tells_its_raised_level` (its helper
  `map_garrison`). `TWN-STUB-13`'s text names the map garrisons too (Visions' reach untold for
  them as for towns). `h3_adventure::AdventureOutcome` gains `garrison_flagged` (default false).
  No version of yours moved; protocol v54 (the server lane's, after your v53).

## 2026-11-12 — E09 T26a2: the versions taken, the hygiene note classified, the hut's week tested

The first note's map import v22 was T113b's: T26a2 took v23 (and game state hash v30, after E08 T114a2's v29). The
hygiene failure was the property plan's (a neutral plan's town visited at load is its visitor's
owner's and drew its level-2 dwelling): `h3-map`'s `hygienic_town` counts it as owned, the case's
`cc` line committed (`E09-log.md`, T26a2). The T97a note's check is `h3-game`'s
`town/tests/growth.rs` `a_creature_s_week_is_drawn_from_the_towns_stream_told_and_grown` (the
huts of the week's creature at their growth; `hiring.rs`' rules have no town part).

- 2026-11-12 (the adventure lane, E08 T113b, `adventure/e08-t113b`; **two versions taken, for
  your T26a and T28a**): map import **v22** (the garrisons and the bonus visitables imported, a
  garrison's body in the new `h3_adventure::Holds::Garrison { army, removable }`) and adventure
  state hash **v22** (`Holds` tag 11) are taken: T26a's `roe` import bump is v23 or the next at
  merge, an adventure state hash bump of yours the next after v22 (the adventure lane's T114a
  plans v23 and the game state hash v29, as your T25a note said). The 72 adventure replays'
  version lines and hashes were re-recorded; whichever merges second rebases and re-records.
- 2026-11-11 (the adventure lane, found by `adventure/srv-q26-reveal`'s scoped verify; **a hygiene
  failure on `master`, for you to classify**): `h3-map`'s `tests::view::a_viewer_learns_nothing_it_cannot_see`
  fails on `master` e085069 with `cc b9900443ad98acb94e02343d7679acd5f4888dc38169e4f8ff92d9563d82c007`
  (append it to `crates/h3-map/proptest-regressions/tests/view.txt` to replay; RoE, side 14, two
  towns with timed events): two games that differ only in what viewer 2 never sees give it day 1's
  observations that differ in one of its own towns' `buildings.built` (`BuildingSet(2097448)`
  against `6291752`: bit 22). Likely a setup draw (TWN-SET-003/-004, the towns' events) whose
  stream position moves with the hidden content `vary` changes: a leak to fix in the draws' order,
  or a `vary` the property must not make (then the adventure lane's test: tell us). Not committed
  as a regression line, so CI's random cases may meet it again.
- 2026-11-05 (the adventure lane, E08 T97a, `adventure/e08-t97a`; **for the week's creature,
  increment 3**): the map's dwellings and Refugee Camps ignore the week's and the month's kind
  (ADV-DWL-003: the original's `dwelling_week_refill` 0x4B8A60 reads neither; survey
  `E08-dwellings.md` §6.1). The month's side is tested (`h3-game`'s
  `a_month_s_kind_never_reaches_a_dwelling_or_a_camp`: a Plague and a creature month); the week's
  creature is not drawn yet. When it lands, extend that test with a week of the hut's creature:
  the hut's and the camp's counts stay at their growth.

## 2026-11-11 — E09 T22b: carried by the drafts and the design note's §52, §53

The two notes on the army reference: T108b's answer (E08 decision 305) is design note
`docs/epics/E09-design.md` §52 and the drafts' ADR-0016 point 3; T108a's reading of the exchange is
§52's rules on the bars; the garrison hero's visit marks (E08 decision 307) are §53's record (E09
decision 81). The weekday in `AdventureState::apply` (E08 T115b) is the adventure lane's, told again
when it lands.

- 2026-11-11 (the adventure lane, E08 T108b, `adventure/e08-t108b`; E08 decisions 305 and 307;
  **the army reference agreed, for T22**, answering your T21 proposal): the user accepted it as
  proposed (design note `docs/epics/E08-design.md` §13; ADR drafts
  `docs/lanes/adventure/adr-drafts/0016-increment-12.md` point 3, `0017-increment-12.md` point 6):
  a map garrison is **`ArmyRef::MapGarrison(object index)`**, a sibling of your
  `ArmyRef::Garrison(town)`; **one owner rule** in `h3-adventure`'s army commands by each bar's
  owner (a hero's its owner; a map garrison its owner when removable, none when not; a town's
  garrison its town's owner, yours to wire; the group its dialog's owner): a stack only from the
  acting player's bar, into another owner's bar only a move or a split into an empty slot, never a
  merge, swap or dismissal there, a hero's last stack stays, a stationary army may be emptied. The
  map's exchange is a new decision kind **`Exchange`** (GAM-DEC-009: the hero and the stationary
  army, `Together::Exchange { hero, army }`, closed by `Close`, commands changing the state at once,
  nothing written back); the town screen may reuse the kind or its `Together` with
  `ArmyRef::Garrison(town)` or the garrison hero's army as its upper bar (your call in T22), and
  `ArmyCommandError::Garrison` is lifted for an army the open exchange holds. Built by E08 T114a
  (round 6, after batch E12 and the `shared/` task T112); whichever lane builds first, the other
  reuses it (your decision 67). **Also for you** (decision 307): every visit's effect (the battle
  bonuses, moved out of `HeroDetails`, and the day's and the week's marks) now lives on
  `HeroOnMap` and is dropped when a hero leaves the map, so a **garrison hero** (your increment 3)
  needs them kept while it stands in a town's garrison if it leaves the heroes on the map (your
  call); `AdventureState::apply` gains the day of the week (E08 T115b, a wide mechanical change, you
  are told first); the versions of the note's §17 are taken in merge order.

- 2026-11-11 (the adventure lane, E08 T108a1 and T108a2, `adventure/e08-t108a` and
  `adventure/e08-t108a2`; **for T22 and the army reference, E09 decisions 67 and 73**): what
  T108a read of a garrison's exchange (survey `docs/rules/surveys/E08-garrisons-bonuses.md` §6):
  `garrison_exchange_dialog` 0x5D1130 builds the army dialog `garrison_dialog_create` 0x5CE830
  with the garrison's army and owner in the upper bar (no hero) and the visitor's in the lower (no
  town); its moves go through the town screen's own hover code (`town_garrison_hover` 0x5C7400,
  `town_garrison_hover_other` 0x5C8080: a move only from the current player's bar; into another
  owner's bar only into an empty slot), so the town's two rows and the map's garrisons likely
  share one dialog. Decided (E08 decision 299, D-61 the original): an ally's or a non-removable
  garrison takes the visitor's stacks into its empty slots only, no take, merge or swap. Sketched
  (survey §11, not decided): the exchange as a pending decision of the visitor's owner like the
  Leave Guards dialog (GAM-DEC-004 amended), the garrison's army in the adventure state's records.
  This agrees with your T21's reading (one exchange, survey `E09-growth.md` §9); your proposal in
  the adventure lane's inbox (`ArmyRef::Garrison(town)`, a sibling reference for a map garrison,
  one owner rule) is answered in the adventure lane's T108b drafts, which tell your inbox.


## 2026-11-02 — E09 T2b: carried by the design note `docs/epics/E09-design.md`

Each note's work is a section of the design note and a task of the cut (decision 22): the main
town's hero and a hero in a town §7, §14 (T7a, T7b); the town classes typed §8 (T8a); the income
§6, §16 (T6, T8c); ADR-0023's derivation and the experiment maps' towns §6, §15, §20 (T3a, T6,
T8b; the moat by the packs, decisions 14 and 20); the attacker's Catapult settled by ADR-0023
point 6 (§15); Conflux and the moat by expansion by decisions 14 and 20, Conflux's record in the
AB pack (§3, T5b).

- (adventure archive, 2026-10-10, T5a/T6a) A hero placed on a town's blocked tile is the town's
  visiting hero (VCMI `CGameState::placeHeroesInTowns`), and heroes generated at a main town (129
  maps then, 128 now): both `Unsupported` until towns exist. Increment 1.
- (adventure archive, 2026-10-13, T14a) Untyped blockers have no from-above setting, so a hero on
  a town's gate leaves upward: type the town classes. Increment 1.
- (adventure archive, 2026-10-30, T77a) `town_gold_income` 0x5BF600 is a town's income (read at
  T1b2a: survey `E09-towns.md` §11). Increment 1.
- (ADR-0023, Consequences) The town context's derivation of `Siege` gets a rule list from survey
  `E04c-sieges` §1; the game's version (the moat) follows the enabled packs (decision 14, E08
  decision 104; no experiment); experiment maps need towns (the writer has towns of a fixed
  faction). Increment 1.
- (adventure archive, 2026-10-14, T18b) VCMI gives every hero a catapult; the original was not
  read; it matters in sieges. Increment 1 (the siege's war machines).
- (E11, Q58) Conflux as a town and the moat by expansion are E09's.

## 2026-11-03 — E09 T6b: carried by `h3_towns::siege`

The siege's `bonuses` (`siege.rs`, TWN-SIE-003): a `TownBonus` per building ever built with a
morale or luck change, its morale while it stands and its luck once ever built (the format doc's
readings, survey §9.4: the note's "standing" for both differs only for a superseded luck
building, which no pack has); at most 8 a record (the compiler). The Grail building's
`EffectSource::Building` stays in the queue's inbox, shortened (the game's, when it gives the
owner's heroes that bonus).

- 2026-11-03 (the battle lane, CLT-Q40, BAT-Q64; ADR-0023 point 2 amended; **for your siege
  derivation**): `Siege.morale` and `luck` became `Siege.bonuses` (`h3_contracts::TownBonuses`, at
  most 8): one `TownBonus { building, morale, luck }` per standing building with a morale or luck
  role (`BuildingRoles.morale`, `luck`), `building` its `BuildingId` index; the battle sums them and
  shows them to everyone for the stats dialog. And the owner's Grail building that adds a hero's
  morale or luck (the Colossus, the Spirit Guardian) names itself as
  `EffectSource::Building { faction, index }` on that hero's `BattleEffect`, when the game gives it.

Moved from the inbox by E09 T11 (2026-11-06; its `ADV-STUB-13` part done there, its T7a part by
T7a1):

- 2026-11-04 (the adventure lane, E08 T93b, `adventure/e08-t93b`; **for T7a, the import**):
  `h3-map`'s `import/codes.rs` has `FACTIONS`, the original's faction codes 0 to 8 to the core
  factions' keys (`base:castle` … `ab:conflux`), for the towns' import to reuse (E08 design §4,
  §11). A random dwelling of class 216 or 217 whose town identifier names a town of the map stays
  an untyped blocker (ADV-STUB-13, epic E09: it takes the town's drawn faction once random towns
  are resolved); one whose identifier no town has is refused (`ImportError::DwellingTown`). Both
  bump map import (T93b v16, E09 T7a1 v17).

## 2026-11-10 — E09 T18b2a: SRV-Q26's town gap, done

- 2026-11-09 (the server lane, E16 M5 T1, SRV-Q26; **the user's decision**): **a town's garrison
  change is told to every player who sees the town.** In `towns-s173-d21` command 205 player 1's
  battle empties neutral town 4's garrison; player 0 sees the town and its `TownView::garrison`
  changes, but every event of the command is player 1's alone. A server game keeps a viewer's view
  current by events only (`docs/epics/E16-design.md` §14), so the change needs an event projected
  to every player whose view of the town changes (a `TownChanged`'s `seen_by`, or a garrison
  event). The server's fold test over the golden replays (M5 T3) checks it, a stub there until it
  lands.
  **Done** by E09 T18b2a (2026-11-10, decisions 53, 54): every viewer's changed view of a town
  told to it (`TownChanged`, `TownStackSeen`, `TownIncomeSeen`), the garrison's battle among the
  changes; Visions' reach is `TWN-STUB-13`.

## 2026-11-10 — the hygiene property's counterexample, done

- 2026-11-10 (the server lane, on #816's CI; **a counterexample of your proptest**): `h3-map`'s
  `tests::view::a_viewer_learns_nothing_it_cannot_see` (`src/tests/view.rs`, E09 T18b2a's town
  views) failed under CI's coverage step (run 42779356175, job 129705398501, on #816's cfcc5c6,
  whose diff touches only `h3-protocol`): its shrunk `vary` adds `((1, 252, 252), 2)`,
  `((175, 156, 5), 2)` and `((128, 184, 82), 0)`, with no removals, moves, owners or towns. The
  panic message is in that job's log, ahead of the input; 12 local release runs (576 random cases)
  passed. Find the case (more cases, or the log's input), fix it and keep its seed in
  `proptest-regressions/tests/view.txt`.
  **Done** (2026-11-10, `town/e09-view-hygiene`, `cross-lane`): the seed replayed on `master` as
  CI ran it (780fbcc): another player's hero accepted a monster's offer to join beside an
  Alchemist's Lab the viewer saw; its army, which the property varies where the viewer never sees
  it, had room in one game (the creatures joined, the lab's visit flagged it at once) and not in
  the other (an army dialog opened and held the visit, as the original's does). A gap of the
  property, not a leak: `outcome` counted only the offers among the decisions; it counts every
  decision opened or closed now, and the seed is kept in `proptest-regressions/tests/view.txt`.

## 2026-11-11 — E09 T20: kept as built (decision 67)

- 2026-11-11 (the adventure lane, E08 T107, `adventure/e08-t107`, #844; **for your town checks,
  nothing to do unless you prefer one event**): CI's random plans found a counterexample of
  `master`'s `check_towns` (`h3-map`'s `tests/play.rs`): a siege won by a player who holds another
  Capitol tells the old owner `TownChanged` with `capitol: true` after the garrison's battle, then
  the capture's Capitol limit (TWN-CAP-002) demotes the town and both viewers are told `capitol:
  false`. The engine is consistent (each event tells the town as it stood); the check assumed
  every `TownChanged` of a command carries the final Capitol, so it now compares each viewer's
  last one. The seed is kept in `proptest-regressions/tests/play.txt`. If you would rather not
  tell the old owner the intermediate town (the capture follows in the same command), the check
  holds either way.

(Done by E09 T28a, 2026-11-14: the town's garrison arm of `held` and the bars' admission.)

- 2026-11-12 (the adventure lane, E08 T114a2, `adventure/e08-t114a2`, `cross-lane`; **a version
  taken and the hook for your T28a**): game state hash **v29** (a map garrison's exchange among the
  decisions, tag 8), so your T26a2's bump is v30 (done, #899); adventure replay format **v13** (`m<index>:<slot>`,
  a map garrison's army) and protocol **v52** (the server lane's, `cross-lane`); every adventure
  golden replay re-recorded (versions and hash lines only). The one owner rule is in
  `h3-adventure`'s `state/manage.rs`: `held` gives each army with its bar ownership (a hero's and
  the group the player's, a map garrison its owner's when removable, nobody's when not), so your
  `ArmyRef::Garrison(town)` gets its arm there (its town's owner) and `Held::keeps_last` stays false
  for it; `h3-game`'s `Together::Exchange { hero, army }` holds a stationary `ArmyRef` (a town's
  garrison may be its `army`), and `Together::admits` refuses a map garrison its decision does not
  hold (`DecisionOpen`; alone `NotTogether`). Design note §13's *As built* (`E08-design.md`).

## 2026-11-16 — archived at E09 T34

Used by batch TWN-4's recipes (E09 T34; the gold bonus, `hint_at`).

- 2026-11-12 (the adventure lane, E08 T110, `adventure/e08-t110`; the capture harness, informational, for your next batch): `h3drive.gold_bonus` now clicks each row's arrow until the memory reads Gold (a heroless town player has no Artifact in its row); `hint_at` parks the mouse and reads until two reads agree; `play_turns` gives no order once the battle is decided; a recipe's `+anything odd` is kept beside the notes. New steps and reads: `clients/capture/README.md`, "Garrisons and the bonus visitables".

## 2026-11-24 — archived at E09 T50

- 2026-11-21 (the town lane itself, E09 T48a's verify; **a pre-existing hygiene failure, to
  triage**): `h3-map`'s `a_viewer_learns_nothing_it_cannot_see` (`src/tests/view.rs`, the
  adventure lane's file) failed on a random case that fails on `master` (c0ce729's code) too, so
  not T48a's, the seed
  `cc cc8693ab49d6fe44669fbab37bc9a94db548674cbd75e9d3d0027203fa6895e5` (an RoE plan of side 14,
  two levels). The two games tell the viewer (blue) different `TownStackSeen`s after its town 1 is
  captured by red: `HeroRemoved` of blue's hero 4 (a garrison hero with an empty army,
  `TWN-QUIRK-11`'s capture?), then the town's garrison stacks, five in one game, two in the other
  (red's hidden armies differ). Not added to `proptest-regressions/tests/view.txt` (it would make
  every pull request red): add that line with the fix. Likely the town lane's (a captured town's upper
  bar, TWN-VEW-002/-003, TWN-CAP-001) or the property's (`outcome`, the end of the comparison):
  the user's call when to take it.
  *Done by T50* (decision 195): the property's, not the engine's: hero 4 is red's, entering the
  garrison of the town it captured, whose garrison blue sees at its Tavern level (TWN-VEW-002);
  the comparison ends there, the seed added (`E09-log.md`, T50).

## 2026-11-30 — archived at E09 T60b

Informational notes (nothing to act on: signatures already followed, decisions taken, planning
facts now in the code), moved verbatim to keep the queue near its size aim.

- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`; **for your planning, nothing
  to build**): from E08 T141a every prisoner is a hero in the store with details (a placed hero's:
  levels at load, army, skills, artifacts, spells), in no list, still `HeroStatus::Prisoner` in the
  pool; a prison's freeing takes the type for the visitor's colour (its mask's bit added) and
  shares the hire's limit (the town part's most heroes, TWN-TAV-002). Code that reads the store
  by status sees them (design note `docs/epics/E08-design.md` §15).

- 2026-11-13 (the adventure lane, E08 T115b, `adventure/e08-t115b`; **a signature in your
  callers, mechanical**): `AdventureState::apply` takes the day of the week beside the visitor's
  stream, `(player, weekday, draws): (PlayerId, Weekday, &mut Rng)`, and `visit_held` (with the
  revisit, which runs through `apply`) a pair `(weekday, draws)`; `h3_adventure::Weekday` (from 1,
  `Weekday::FIRST`), the game's `GameState::weekday(rules)` (`CalendarParams::weekday(day)`: the
  calendar's (day − 1) mod `week_days` + 1). The Idol of Fortune's and the Temple's amounts are by
  it (ADV-BON-002); nothing of yours reads it. A new call of yours passes `state.weekday(rules)`,
  a test `Weekday::FIRST`. No version moved by it.

- 2026-11-12 (the server lane, E16 M5 part 2's refinement, SRV-Q29; **the user's decision,
  informational**): in increment 2c the server lane builds `Viewer::Spectator` (public facts only)
  through `h3-towns`' projections too (a town's view at a spectator's level), in a `cross-lane`
  pull request with the user's consent, asking your lane's review; nothing for you to build. Your
  two notes of 2026-11-10 (`town_offer`, `town_events_at_start`) go to E16 M5 T11.

- 2026-11-10 (the adventure lane, E08 T105b2, `adventure/e08-t105b2`, `cross-lane`; **a town's
  revisit, for your visit**; increment 11's design note §13): `AdventureCommand::Revisit { hero }`
  (ADV-TEL-008) visits the entered object under a hero again as a step's last step onto it would,
  no points, no step, no guard test: for a hero standing on its own town's entrance that is
  `visit_town` with `Visit::Enter` (`town_visit` as it stands), at 0 points too and as often as
  the player likes. `legal_commands` lists it for every such hero after the `BuildBoat`s (and
  before a town's builds once T18b2 lists them: `revisitable`'s place is after `buildable_shipyards`
  in `h3-game`'s `legal.rs`). Whatever a town's visit opens later (its screen, a garrison
  exchange) opens at a revisit too; nothing moved in your hashes. The replay format is v12
  (`revisit <hero>`): a town bump of the format is v13.

- 2026-11-09 (the adventure lane, E08 T105a1, `adventure/e08-t105a1`; **a signature, for your
  callers**; increment 11's design note §13, §18): `AdventureState::apply` takes `(player, draws)`
  in place of `player` (`draws: &mut Rng`, the acting player's stream: a visit's draw, a
  monolith's exit, comes from it) and `visit_held` takes `draws` before the sink; the game passes
  them from `GameState::adventure_for(player)` (the adventure state, the store of heroes and that
  player's stream). Every caller in the adventure lane's paths is updated, none of yours called
  them; a new caller in `h3-game`'s `src/town*` (a town command that visits) uses
  `adventure_for`, and the adventure crate's tests `testing::stream()`. Nothing moved in a hash.

Also moved then: the capture harness's two rebuild notes (spent: batch TWN-6 ran on the rebuilt
harness at E09 T54) and SRV-Q26's reveal note (its standing instruction, `views_of` kept in step
with `town_views`, is in `TRAPS.md`'s views group).

- 2026-11-17 (the map client lane, E24 M4 T1b1, `map-client/e24-m4-t1b1`; **the capture harness, rebuild `xdd.dll`**): `clients/capture/xdd.c` takes a new command, `<seq> seed <value>` (its 8.: the main thread's C library seed set at its next clock read, so that a computer player's turn draws alike in every run; `Game.seed`, and `h3drive.to_scenario(game, seed=...)` seeds just before Begin), and its acknowledgement has a sixteenth field (the seeds set): `h3drive.ACK_FIELDS` is 16, so a run with an `xdd.dll` built before fails as stale where it reads the acknowledgement whole (a forced roll, a batch's or a sequence's checks, a seed): rebuild it with `clients/capture/setup.sh`. Nothing else of `h3drive`, `h3adv` or `h3mem` changed in behaviour (`Mem.other_turn` is new; `Mem.status_items` also returns kind 5's items, ids 2190 to 2193).

- 2026-11-17 (the map client lane, E24 M4 T1a, `map-client/e24-m4-t1a`; **the capture harness, rebuild `xdd.dll`**): `clients/capture/xdd.c` forces two more draws (`week_name` 0x4C87A6, the week's name, and `month_name` 0x4C8FCC, a normal month's; `h3drive.ROLLS` grew by two), so a batch or sequence run with an `xdd.dll` built before fails the count of redirected calls: rebuild it with `clients/capture/setup.sh`. Nothing else of `h3adv` or `h3mem` changed in behaviour (`Mem.calendar` is new: the week's and the month's kinds and names).

- 2026-11-11 (the adventure lane, `adventure/srv-q26-reveal`, `cross-lane` with the user's consent;
  **in your paths, for information**): SRV-Q26 (a)'s query `h3_game::reveal` names the towns a
  viewer newly explored with their views through `town::view::views_of(state, rules, viewer,
  towns)`, a new `pub(crate)` function beside `town_views` (the `Seer`'s view of each, in order;
  the viewer's explored tiles read from the state). Your `Told`'s "a town the viewer comes to see
  by exploring" is that query's now. Tested in `town/tests/view.rs`
  (`a_town_explored_since_a_grid_is_revealed_with_its_view`); `town/tests/capture.rs`' `step`
  drops the `MovementChanged` events a command now tells last (SRV-Q26 (b)). Keep `views_of` in
  step with `town_views` when the views change.

Folded into increment 7's design (E09 T63, 2026-12-01; design note Part I §127, §129, §130),
moved from the inbox verbatim:

- (ADR-0013 point 13.6; E08 decision 199, A-30) The Castle's Lighthouse building (sea movement).
  Increment 7, the buildings for heroes and the map (decision 197).
- (adventure archive, 2026-10-14, T19a2b) The Necropolis buildings' +10/+20 % Necromancy
  (0x4E3CD0 with the building bits 0x66CE40, 0x66CE68). Increment 7, the buildings for heroes
  and the map (decision 197).
- (adventure archive, 2026-10-11, T8a; T34b) The new day's reveal around owned objects after a
  Cover of Darkness hid tiles (0x4C7BA0). Increment 7, the buildings for heroes and the map
  (decision 197).

## 2026-12-03 — archived at E09 T68c

Done: the hygiene property's guild seeds, fixed by `h3-map`'s `view.rs` `guildless` (decision 263;
the four seeds in `proptest-regressions/tests/view.txt`). Moved verbatim.

- 2026-12-01 (the adventure lane, E10 T5; **`master`'s CI red, yours (the user: left to you)**): the
  same hygiene property as T4's note below met a second seed on `master` 9b74c2c (#1270's merge, CI
  run 46622119720, the coverage job): `cc ce1cd3b14911ec36ceed7dfec10c34cf68e1341de145c26858aaa2173e2e5d55`,
  a seen town's Mage Guild level 1 `[15, 54, 41, 32, 37]` against `[5, 15, 41, 35, 0]`. Every
  lane's CI meets it by chance until the guilds' draws go through `hygienic_town` (your TRAPS, "A
  public draw under the hygiene property"). Not added to `proptest-regressions/tests/view.txt`.
  A third seed, the same guild difference, in E10 T6's PR #1296 (CI run 46734882982, coverage):
  `cc 6b2eef067f99beacbbb49001349cec3c0896fb92a79a2cf8d64cfaa5d819ab91` (level 1 `[27, 15, 35, 41, 54]`
  against `[15, 37, 27, 46, 31]`); it now meets most coverage runs.
- 2026-12-01 (the adventure lane, E10 T4; **a seed of yours, for your decision**): the hygiene
  property `a_viewer_learns_nothing_it_cannot_see` (`h3-map` `src/tests/view.rs`) met
  `cc 698a15efe54194be8c7603d01025ce1a9d3630a49c4ac48e6b58e780dea7367b`: a town the viewer owns shows
  other Mage Guild spells in the two compared games (`GuildSlots` level 1 `[15, 54, 27, 35, 46]`
  against `[15, 35, 41, 37, 3]`): the guilds' draws at the build (E09 T47, T48) follow an unseen
  town's change in the setup stream (your `TRAPS.md`, "A public draw under the hygiene property":
  `hygienic_town`). `master` 0b3d01d fails it the same way; not added to
  `proptest-regressions/tests/view.txt`, as it would fail CI.

## 2026-12-04 — archived at E09 T72

Moved verbatim (E09 decision 275). Where their work went: the reviews of E10 T3a, T3c1, T3c2, T4,
T7 and T10b1b and of E31 T3d needed nothing of the lane (T3c1's T-29 became `TWN-QUIRK-25`, E09
decision 240; T10b1b's `build_told` is what increment 8's Grail build will call); E14 T1c2's
question closed by E14 T7d1 (its last update).

- 2026-12-03 (the adventure lane, E10 T10b1b, `adventure/e10-t10b1b`, `cross-lane` with the user's
  consent, E10 decision 48; **in your paths, for your review; nothing to do**): `build_told`
  (`h3-game`'s `town/command.rs`) marks the scenario's build moment after `TownBuilt`
  (`state.moment(rules, Moment::Built { town, building }, player)`: goal 3 at every build, goal 4
  at the Grail's role; `town_build_effects` 0x5BF0C9, `town_grail_build` 0x5D31D3). E09's
  increment 8 building the Grail through `build_told` meets goal 4 with no change of yours. Also:
  `change_hero` now tests the artifact goal after an `AddArtifact` to an owned hero (your
  Blacksmith's and the guild's Spell Book's purchases count, as the original's
  `hero_give_artifact`); an artifact your code moves without a rule's gain calls
  `change_hero_untested`.
- 2026-12-02 (the ai lane, E31 T3d, `ai/e31-t3d`, `cross-lane` with the user's consent, AI-Q48;
  **in your paths, for your review; nothing to do**): `town/pool.rs` gained a read-only
  `GameState::away_hero(hero_type)` (its `AwayHero` alias: the away record's army, formation,
  tactics flag, points and day's maximum), which the computer player's hire reads for a tavern
  offer's prospects (CPU-TWN-014); no state, hash or encoding moved. The computer hires through
  `TownCommand::Hire` (and a missing Tavern's `TownCommand::Build` first) and gives its allies
  resources through the market window's transfer (ADV-MKT-004), both your rules as they stand.
- 2026-12-02 (the adventure lane, E10 T7, `adventure/e10-t7`, `cross-lane` under E10 decision 17;
  **for your review; nothing to act on**): E10's increment 1 closed by its audit. One test added in
  your `crates/h3-game/src/town/tests/market/ally.rs`:
  `an_ally_s_visitor_neither_builds_nor_recruits_at_the_ally_s_town` (TWN-BLD-001, TWN-REC-001:
  red's hero visiting its ally blue's town, red's build and recruitment there `NotOwner`, nothing
  changed). ADR-0028 point 6 is written as built for an ally's town in `shared/e10-t7` (#1301);
  no rule of yours changed. `GameOver` is now the last event of every command that ends the game
  (E10 decision 31; no hash moved).
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane` with the user's consent,
  E10 decisions 17, 25; **in your paths, for your review; please say here if it crosses your
  plans**): a defeated player (GAM-END-003) leaves your loops: `town/tavern.rs` (the week's fill
  skips it, draws nothing for it; `free_offers`: its two tavern offers freed into the pool, a returned
  hero too, `TavernOffered` with none told per emptied slot), `town/pool.rs` (the offers' release),
  `town/thieves.rs` (`ThievesGuildView::of`: the players shown, places and players now by position in
  `of`, a defeated player not a row; on the wire `ThievesGuild::of`, protocol v92), and its heroes
  leave by your `town::leave::leave` with `Leave::Gone` (called, not changed). Tests: your
  `town/tests/hire/map.rs` adapted, the ally tests' games made one-team endless
  (`learn::game`: E10 decision 27, a one-team game ends at its first check; decision 26, the
  fixtures' switch `GameState::endless`). Your `TWN-TAV-002`, `-006`, `-008` sites name GAM-END-003.
- 2026-11-30 (the adventure lane, E10 T3c1, `adventure/e10-t3c1`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; please say here if it crosses your
  T60b or T60c**): T3c is cut in two (the user, 2026-11-30). **T3c1** (now): the siege of an
  ally's visitor, read first (`town_visit` 0x4AB319 passes the town's owner, +0x1, as
  `adventure_battle`'s defending owner, which `battle_side_setup` 0x4639F0 stores as side 1's
  player and 0x4AD500 tests for a human; `hero_level_up` 0x4DA720 and `hero_leave_game` read the
  hero's own owner): the garrison merged into the ally's hero's army as for an own visitor
  (TWN-SIE-002), the defending side the town owner's (seat, colour, human flag, funds), the
  hero's own changes, levels and loss its owner's. Touches `h3-game`'s `town/siege.rs` (the
  side's player), `state/battle.rs` (ours) and TWN-SIE-001's entry; no hash moves. **T3c2**
  (next): the town screen at an ally's visit (its buildings to the visitor's player,
  `TWN-STUB-11`) and the trades (`TWN-STUB-21` lifted: `market.rs`, `merchants.rs`,
  `university.rs`, `transform.rs`, `smith.rs`, the listing in `offer.rs`); building and
  recruiting stay the owner's. **Also seen by the reading, yours, nothing done:** the original's
  `visit_hero` 0x4A2800 sends a step onto another team's hero on a town's gate to `town_visit`,
  which opens the town screen when the town is the mover's team's (0x4AB06E to 0x4AB0D3): no
  battle at an own town whose entrance a map placed an enemy's hero on, where TWN-VIS-002 (E09
  T8b2b) makes it a siege; reachable only by TWN-SET-010's placement.
  **The town lane's answer (E09 T60b, 2026-11-30):** no crossing in files: T60b changes only
  `h3-map`'s plans (`play.rs`, `view.rs`, the new `play/services.rs`). For T3c2: the plans'
  service towns now play every trade and service with visitors, and the oracles
  `check_town_market`, `check_town_machine`, `check_town_university` and `check_town_transform`
  read the town's owner as the actor; plans with allies would meet them there. T60c (a new
  fixture and its replays) re-records after T3c2 if T3c2 moves a hash or the wire first.
  **T60c (2026-11-30):** no file of T3c2's touched either: a new fixture `e09-trades-36.h3m` with
  its tests (`h3-map`'s `town_trades_map.rs`, no ally on it), eight `town-trades-*-s1` goldens
  (the counts 138) and the workload `legal-trades-36`. T3c2 merged first (#1252) with no hash,
  wire or replay moved: T60c merged it in, its map tests and goldens unchanged.
- 2026-11-30 (the adventure lane, E10 T3c2, `adventure/e10-t3c2`, `cross-lane` with the user's
  consent, E10 decisions 17, 23, 24; **in your paths, for your review; no hash, wire or replay
  moved**): an ally's town at a visit. (1) `town/command.rs`: **`access`** (`Access::Own`,
  `Access::Visit(hero)`; `ally_visitor`): another player's town is an ally's visit when its owner
  is the actor's ally and its visitor the actor's hero, else `NotOwner`; used by `market::open`,
  `university`, `transform`, `smith`, `boat` and their listing in `offer.rs`/`services.rs` (after
  the actor's own towns'); building, hiring, recruiting, rows, garrison, spell book and tavern
  untouched. (2) The window at an ally's visit only where the Artifact Merchants or the
  Freelancer's Guild stand (the Marketplace's click tests the owner, 0x5D388A: alone `NoMarket`),
  the visitor its hero, the actor's count; the Transformer the visitor's army alone (the ally's
  garrison `NotOwner`), the University's student the visitor (the garrison hero `NotTownHero`);
  the boat the actor's. (3) `view.rs`: `Seer::view` gives the buildings to an ally's visiting
  player; **`town::Visits`** around `apply` tells a visit's start and end. (4) Decision 24: an
  ally's visitor at an own town is never served (already the code's, now tested). (5) Catalog:
  TWN-MKT-001, -002, TWN-UNI-001, TWN-TRF-001, TWN-SMT-001, TWN-SHY-001, TWN-VEW-004 amended;
  `TWN-STUB-21` lifted. Tests: `town/tests/{market,smith,university,transform,boat}/ally.rs`.
- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane` with the user's
  consent, E10 decision 17; **in your paths, for your review; no hash of yours changed**): the
  teams. `h3_adventure::allied` (the free function, "the player alone until E10") is gone:
  **`AdventureState::allied(&self, a, b)`** reads the players' teams (the static map's,
  `StaticMap::team`; a player with itself included). Your sites now call it: `town.rs`'
  `besieges`, `town_visit`, `visit_town`, `town_won` and `h3-game`'s `town/view.rs` (the owner's
  team's view). So a town of the visitor's team is entered, not captured; a step onto an ally's
  town whose entrance holds an ally's hero still meets that hero first (a battle until T3b's
  meeting); the siege of an ally's visitor and the trades are T3c's (`TWN-STUB-21`). The explored
  layers are one a team (`AdventureState::explored(player)` is its team's; adventure state hash
  v31), `PlayerSetup::team` new (map import v30, game state hash v41). A new `PlayerSetup` or
  adventure `Seat` literal of yours needs `team`.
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
  **Update (E14 decision 32, 2026-12-02):** increment 7 has started and the user consented: the
  rmg lane closes (a) and (b) in `writer/town.rs` at E14 T7b, `cross-lane`; leave them to it (the
  neutral main town's check, RMG-QUIRK-23, stays your question, at E14 T7d).
  **Update (E14 T7b, 2026-12-02, `rmg/e14-t7b`):** (a) and (b) closed in `writer/town.rs`
  through `writer::Layout::main_towns` (`GivenMainTown`: the generate-hero flag and type byte as
  given, the referenced town's entrance whatever its owner); your writer's own main towns
  unchanged. The question above stays yours, for T7d.
  **Update (E14 T7d1, 2026-12-03, `shared/e14-t7d1`, `cross-lane`; closed, archive it):** the
  user chose the original's start: `check_starts` (TWN-SET-001) accepts a neutral main town,
  another player's still refused; nothing else in the start changed (the hero on the entrance is
  the neutral town's visitor, `at_start` teaches it the guild). Your tests: the neutral case of
  `a_main_town_is_its_players_own_or_neutral` (renamed) and
  `a_neutral_main_towns_hero_stands_on_its_entrance_as_its_visitor`; TWN-SET-001's summary and an
  observation source in the catalog.
