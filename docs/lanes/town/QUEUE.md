# Town lane — QUEUE

Pre-refined tasks of the town lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E09 is **done** (2026-12-15, T92; `docs/epics/E09-towns.md`, its increments in `E09-archive.md`,
every task in `E09-log.md`). No task is queued: the town lane's next work is the user's to name.

## Inbox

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
- 2026-11-04 (the client lane, E17 M6 T3c3, `client/e17-m6-t3c3`; **when you change
  `h3-towns`' or `h3-pack-towns`' public API**): the battle client's binary now compiles the packs'
  town part (`h3_pack_towns::compile`) and reads `TownRuleset::town`, `TownRecord::building` and
  `buildings`, `Building::key` and `slot` and `BuildingId::from_index` (a siege's buildings and a
  Grail building by key in the stats dialog, the original's map by slot; design E17 §12.11). CI's
  clients job watches both crates (#704): a change there runs `clients/scripts/check.sh`, locally
  `scripts/verify-once.sh clients --base origin/master`; a dependency change updates
  `clients/Cargo.lock`.
