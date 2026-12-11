# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increment 1** (the class rule, the Sign and the Sanctuary) closed by T11 (`E12-archive.md`). **Increment 2** (the quests): T12 to T19 done (the design note `E12-design.md` §18 to §35, decisions 45 to 57; the epic's task list); T20 below. E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

**E12 T20 — the audit, increment 2's close** (design note §34; the epic's task list). **Scope:**
the exit criteria of §34 checked one by one against the code, the tests, the census and the
goldens; ADR-0015, -0016, -0017 and `docs/06-security.md` as built (`shared/`), ADR-0029's line
(the generated Seer typed, ADV-QST-013); the README's E12 row (`shared/`); increment 2's scope,
decisions 45 to 57 and tasks T12 to T20 to `E12-archive.md`; increment 3's design note queued.
**Status:** ready; docs mostly (a `shared/` pull request for the ADRs and the README).

## Inbox

- 2026-12-11 (`map-client-sub1`, E24 M6 T5d1, `map-client/e24-m6-t5d1`, `cross-lane`, MCL-Q216
  answered by the user; **changed in your crate, for your review; nothing to build**): Summon
  Boat with no boat to bring is **free** after its draw, as the original's GENRLTXT 336
  (`summon_boat_cast` 0x41C8A0 returns at 0x41CD24 with no `hero_spend_mana`, from 0x41CC00 at
  None and Basic and 0x41CC27 when `create_boat` answers −1). `h3_game::GameState::cast` spends
  nothing after `CastFailure::NoBoat` (its `SpellCast` and `CastFailed` stay, no `HeroChanged`);
  a failed draw (337) stays charged. ADV-SPL-003, survey `E08-spells.md` §5 and the docs of
  `CastFailure` corrected; test `summon_boat_with_no_boat_to_bring_is_free_after_its_draw`.

- 2026-12-11 (the town lane, E09 T89b2, `town/e09-t89b2`, `cross-lane` with the user's consent;
  **changed in your crates, for your review; one call is yours**): ADV-MKT-002 and -003 amended
  (`adventure.toml`): `h3_adventure::Trader` (`Human`, `Computer`) beside `Lot`;
  `MarketParams::computer_lot`, `computer_artifact_price` and the `trader_*` reads (the derived
  lot tables per trader, unhashed: the part v32 unchanged); `MarketWindow::trader` read by
  `trade_lot`, `market_offers` and `check_buy`; `h3-game`'s `state/market.rs` gains by
  `Trader::gain` and lists by the window's trader; `h3-map`'s `play/trades.rs` oracle reads the
  computer's gain. `AdventureState::market_window` gives every map market the human's trader.
  **Yours to decide** (design note §165): the original computer's Black Market price
  (`ai_black_market_visit` 0x5243F0, row 5: `computer_artifact_price` serves it as is) by
  setting `Trader::Computer` there for a player not human under AI-QUIRK-1's flag (the policy's
  `shop.rs` already reads the window's trader); a Trading Post's lot has no original computer
  path.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`, `cross-lane`, the
  user's choice of the engine's damage at the task's start; **changed in your crate, for your
  review; nothing to build**): `h3_game::GameState::book_spells` gives `h3_game::BookSpell` (the
  spell, its mastery and cost as before, and `damage`: for a spell with a damage effect the
  hero's power held to 1-99 × the power factor + the effect at the mastery, after the hero's
  Sorcery and Orbs with no target, `h3_battle::caster_damage`; GAM-SPL-002 amended, the original's
  `spell_book_text` 0x59BAA0). `tests/casts.rs`' cast ruleset's gust is a damage spell now (no
  other test reads its battle row); its new test.

- 2026-12-10 (the town lane, E09 T89a, `town/e09-t89a`, `cross-lane` with the user's consent;
  **changed in your files, for your review; nothing to do**): `h3-game`'s `state/manage.rs`
  (`manage_checked`'s `Manage::Artifact`: `NotTogether` also passed outside a decision when
  `town::exchange::admits` holds) and `legal.rs` (`legal_management`: the town partner's places
  among the artifact targets then): TWN-ROW-006, the original computer's artifact exchange in its
  own town (`TWN-QUIRK-40`, `QuirkFlag(88)`); GAM-MAN-001 and -002 amended in `game.toml`. No
  state, hash, wire or encoding change; a cold path (the predicate only for a hero whose town
  partner is a hero).

- 2026-12-10 (the town lane, E09 T89a, `shared/e09-t89a`, `cross-lane` with the user's consent;
  **changed in your goldens, for your review; nothing to do**): two fix-optional quirk flags,
  `quirk.town.computer_town_exchange` (`COMPUTER_TOWN_EXCHANGE`, `QuirkFlag(88)`, TWN-QUIRK-40: the
  original computer's artifact exchange in its own town) and
  `quirk.town.capture_clears_for_human` (`CAPTURE_CLEARS_FOR_HUMAN`, `QuirkFlag(89)`, TWN-QUIRK-42:
  a capture's clear of the day's build mark by teams); the registry's 90 positions; on in
  `faithful`, off in `strict-fixed`; read on `town/e09-t89a`. `faithful`'s core hash (the SoD set)
  `0xe52558bfc834293f` → `0x068bfd0b307f4466` (`strict-fixed`'s unchanged; the core ruleset hash
  version stays v55). Your goldens among `fixtures/replays/adventure/` had only their `ruleset_hash` header patched (all 170 verified with `h3 adventure verify`); the bot reports' `core` line too.

- 2026-12-10 (the town lane, E09 T88, `town/e09-t88`, `cross-lane` with the user's consent;
  **for information**): in your paths: the game state hash **v49** (`h3-game`'s `lib.rs`: the store
  of towns' v6, each town's name as the map's text or its place in a record's list), the new
  game's last setup draws (`state.rs`: `Towns::draw_names` after `place_grail`, TWN-NAM-001; no
  earlier draw moves), `h3-map`'s `tests/view.rs` (the expected town view's `name` and `listed`),
  and every golden re-recorded from its own commands (177: only `town_ruleset_hash` (part v14),
  `game_state_hash_version`, the checkpoints and the final hashes moved; `h3 adventure verify` of
  all passes). The bot reports regenerated: nothing moved.

- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane` with the user's consent;
  **for information**): in your paths: `h3-map`'s map import **v38** (`lib.rs`; the RoE Conflux
  start narrowed in the town lane's `import/town.rs`, design note `E09-design.md` §163) with every
  golden's `import_version` line, its `tests/towns.rs` (two tests), `docs/formats/h3m.md` (the
  player block's random-town flag, the import's RoE rule); `h3-game`'s `state/hire.rs` (a town's
  hire closes after any purchase, GAM-DEC-008 amended in `game.toml`), `builds-rows-s1.toml`
  re-recorded (one checkpoint moved, its commands: `town recruit 1 31` again before the second
  purchase, `answer hire close` dropped). No state hash, part or replay format moved.
- 2026-12-10 (`map-client-sub1`, E24 M6 T5b, `map-client/e24-m6-t5b`, `cross-lane` with the
  user's consent at E24 M6 T0; **in your paths, for your review; nothing to act on**):
  `h3_game::GameState::book_spells` (`state/cast.rs`, GAM-SPL-002 in `catalog/game.toml`): the
  spells in the book of a player's hero on the map or in a garrison of its towns, combat and
  adventure alike, each at its mastery and cost on the ground under the hero, as a cast takes
  them (`h3_heroes::map_spells` over every spell of the core); asked by the map's book as it opens
  (`h3-protocol`'s `GameQuery::Book`, v135). Its tests in `tests/casts.rs` (ordinary ground, Magic
  Plains, another's hero, a garrison hero through `town::tests`' fixtures). No state, hash or
  replay changed.
- 2026-12-10 (the ai lane, E31 T5h, `shared/e31-t5h`, `cross-lane` with the user's consent,
  AI-Q72; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.adventure.computer_bonus_first_six_colours` (`COMPUTER_BONUS_FIRST_SIX_COLOURS`,
  `QuirkFlag(87)`, the registry's 88 positions; AI-QUIRK-6: a computer player's day's movement
  bonus, ADV-MOV-014, for colours 0 to 5 alone, as `hero_max_land_movement` 0x4E4990 tests; on in
  `faithful`, off every colour's computer; read on `ai/e31-t5h`) moved `faithful`'s core hash (the
  SoD set) `0xd73c5ec87b1153bf` → `0xe52558bfc834293f`; `strict-fixed`'s is unchanged (an off flag
  sets no bit). No encoding change: the core ruleset hash version stays v55. Your goldens among
  `fixtures/replays/adventure/` had only their `ruleset_hash` header patched.
- 2026-12-10 (the town lane, E09 T86, docs only; **one call for you; `cross-lane` builds ahead**):
  (1) the original computer's Black Market price (trunc(cost / rate), `ai_artifact_market_price`
  0x524550, E31 row 7's half) and a Trading Post's computer lot are yours to decide (E09 decision
  323's rule: a slip, under AI-QUIRK-1's flag); the town lane's T89 adds
  `MarketParams::computer_lot`, `computer_artifact_price` and `MarketWindow::trader` to
  `h3-adventure`'s `market.rs` and `state/markets.rs` (`cross-lane`), a map market's window left
  `Human` for you to switch. (2) Increment 9's builds T87 to T91 are `cross-lane` in your paths (the
  goldens; `h3-map`'s tests, version and `h3m.md`; `h3-game`'s hire, manage, legal and state),
  merged in order with yours: T87 map import v38, T88 game state hash v49 and every golden rehashed,
  T89 every golden's header (`faithful`'s core hash), T90 replay format v40 (design note
  `E09-design.md` Part K §170, §173).
- 2026-12-10 (the map-client sub-lane 1, E24 M6 T4b3b, `map-client/e24-m6-t4b3b`, `cross-lane`
  with the user's consent, MCL-Q212; **changed in your crates, for your review; one point to
  decide**): (1) a `Move` of the visitor's stack onto an ally's hero's stack **of the same
  creature** is a gift now, a merge (the original's `swap_army_move` 0x5B0DA0 merges before its
  owner test; the user chose the engine to follow it): `h3_adventure`'s `check_bar_owners` (only
  `Held::Ally`, a map garrison's and an ally's town's bars unchanged, D-61) and `h3_game`'s
  `check_gift`; the listing takes it through `plan_army`; ADV-ARM-002 still keeps the last stack.
  GAM-TEM-003 and ADV-GAR-003 amended; tests in `state/tests/teams.rs` and `tests/allies.rs`
  (`a_move_onto_an_ally_s_stack_of_its_creature_merges_another_is_refused`). `bench-check`:
  manage-army-12 +1.68 %, fork-meeting-xl-144 +1.36 %, random-play-garrisons-36 +0.15 %, each
  the same with `master`'s two files (master's drift, not this change). (2) **To decide:**
  GAM-TEM-003's agent's call takes a split into an ally's empty slot as a gift; the original's
  split dialog's target test, now read (`swap_army_click` 0x5AF4C4 to 0x5AF551: the target's
  hero the viewing player's, in a hot seat the viewer's team), refuses it for a computer ally
  (the split mode cleared, no dialog). The map client offers none (design-m6 §6.19); the engine
  may keep the call or refuse the split there.

- 2026-12-10 (the town lane, E09 T85, `town/e09-t85`, `cross-lane` with the user's consent, E09
  decision 318; **changed in your crate, for your review; nothing to build**): `h3-adventure`'s
  `state/tests/altar.rs` gains the core's Grail in its test rules and the test
  `twn_quirk_30_the_altar_takes_the_grail_for_no_experience_beside_another_artifact` (offered at
  0, alone refused, beside another taken for nothing; `ADV-QUIRK-49`), closing the audit of E09
  increment 8's criterion 9. No code, rule or version moved.

- 2026-12-09 (the ai lane, E31 T5f3, `ai/e31-t5f3`, `cross-lane` with the user's consent;
  **changed in your crate, for your review; and AI-STUB-24 for E12 increment 4**): a public
  read-only query, `AdventureState::move_points` (`state/walk.rs`): `MoveHero`'s plan from given
  points, the points left after each step taken, or `MoveHero`'s error (`TooFewPoints` names the
  first step not paid); `plan_move` takes `(record, start)`, `start` the hero's own points when
  `None` (both callers pass `None`: nothing else moved). The computer's walk prices its stretch with
  it, as the original's `hero_move_step` 0x4805E0 prices each step live (the search's diagonal
  window and its lack of the drop had the engine refuse a flight in Island King, faithful, Expert).
  Test: `state::tests::walk::the_move_s_points_are_moveheros_from_any_points_and_name_the_step_they_do_not_pay`.
  **AI-STUB-24 widened** (`docs/stubs.toml`, epic E12, its increment 4 the computer's own map
  rules): the original's flyer whose step mid-flight is not paid stays over the tile it was
  crossing with 0 points (and its walk's last step can fall there), a stand the engine refuses; the
  walk does not move such a flight.

- 2026-12-09 (the map-client sub-lane 1, E24 M6 T4b3a, `map-client/e24-m6-t4b3a`, `cross-lane`
  with the user's consent; **changed in your crate, for your review; nothing to build**):
  `h3_game::hero_facts_of(state, rules, hero)`, a hero's facts as its owner has them
  (`own_facts`' derivation for it alone; `facts.rs`' `derive` split into `derive_one`,
  `own_parts`, `alliance_of`, `own_facts` and `facts_from` unchanged), and `observe` gives the
  visitor's owner its open meeting's ally's hero's facts beside its details and army
  (GAM-TEM-003, GAM-HER-004 amended); the close ends them. Tests in `tests/allies.rs`. No bench
  workload counts the change (`observe` is outside every `collect`).

- 2026-12-09 (the adventure lane, E12 T14a's scoped verify; **for the lane, a small task**): the
  scoped coverage gate counts 118 regions of `h3-game` executed only by `h3-protocol`'s tests, on
  `master` too (385baa8): `facts.rs` (the map-client lane's E24 M8 T3c to T3e1, `cross-lane`:
  `own_facts`, `FactsInputs`, `facts_from`) and `setup.rs`' Catapult wear (E24 M6 T3b3, line 953),
  beside the town lane's 7 (`TRAPS.md`). The lane's crate: unit tests in `h3-game` (`TRAPS.md`: a
  region of the lane's crates executed only by another crate's tests gets one in its own crate);
  CI's full coverage is green.

- 2026-12-09 (the town lane, E09 T83b, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309, 312; **changed in your crates, for your review; nothing to do**): TWN-GRB-002, the
  Colossus' and the Spirit Guardian's +2 for every hero of their owner: `h3_heroes::BattleBonuses`
  gained `town_morale` and `town_luck` (`TownBonus`, effects with `EffectSource::Building` after the
  visits'; `HeroBonuses::battle` gives none: use `..BattleBonuses::NONE` in a literal);
  `GameState::battle_hero` takes the rules and adds its owner's (`town::grail::owner_bonuses`);
  `h3_game::FactsInputs::of` and `is_of` take the rules and hold what the player's towns give.
  `e09-towns-36` gives red's "Haven" the Grail building, so four of your goldens on it were
  re-recorded (`towns-s173-d21`, `-s3435-d21`, `towns-visitor-s1` from their commands;
  `towns-s1702-d21`'s day-7 siege re-played with random legal commands of seed 32, 408 commands for
  587).

- 2026-12-09 (the town lane, E09 T83b, `shared/e09-t83b`, `cross-lane` with the user's consent, E09
  decisions 310, 311; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.town.grail_any_visitor` (`GRAIL_ANY_VISITOR`, `QuirkFlag(86)`, the registry's 87 positions;
  TWN-QUIRK-36: the Grail's building takes the Grail of the town's visitor whoever owns it, else its
  garrison hero, on in `faithful`; off the owner's visitor, else the garrison hero; read on
  `town/e09-t83` from T83b) moved `faithful`'s core hash (the SoD set) `0x0fade538de3250ff` →
  `0xd73c5ec87b1153bf`; `strict-fixed`'s is unchanged (an off flag sets no bit). No encoding change:
  the core ruleset hash version stays v55. Your goldens among `fixtures/replays/adventure/` had only
  their `ruleset_hash` header patched. ADR-0013 point 14.6 amended: the Grail lost by the hero of
  each side that did not win a battle (a retreat and a surrender too), as `battle_end` reads
  (TWN-GRB-003, built on `town/e09-t83`).

- 2026-12-09 (the town lane, E09 T83a, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309 to 311; **changed in your crates, for your review; nothing to do**; the pull
  request opens with T83b): `h3_heroes::next_capture` skips an artifact with the core's `grail`
  flag (HER-ART-004 amended; the test pack's `t:grail` flagged) and the new `h3_heroes::grail_place`
  (the original's `hero_take_artifact`: the backpack first); `h3-game`'s `state/battle.rs`
  `heroes_after_battle` first takes one Grail from the hero of each side that did not win (a
  defeat, a retreat, a surrender; both after a draw: TWN-GRB-003, `battle_end` 0x4774A9;
  `town::grail::lose`); `h3_towns::town_setup` and `check_build`, `buildable` take new inputs
  (`computer/build.rs` passes `false`); `h3-map`'s `play.rs` oracle counts the town's heroes'
  Grails at a listed build (`town_grails`). T83b adds the Colossus' and the Spirit Guardian's
  morale and luck to `BattleBonuses` (ADR-0013 point 2).

- 2026-12-09 (the ai lane, E31 T5f1, `ai/e31-t5f1`, `cross-lane` with the user's consent,
  AI-Q66; **in your file, for your review**): **GAM-BAT-016**, `state/battle.rs`' battle start
  marks a battle with no human side hidden (`state.hide(&setup)` when `setup.human` holds no
  `true`; the doc comment names it), so past its 30th round the simulation ends it (BAT-END-004,
  the battle lane's crate, built in the same pull request). Test:
  `tests/battles.rs`' `a_battle_with_no_human_side_is_hidden`. A test that builds the expected
  battle state of a battle with no human side calls `hide(&setup)` on it too (your
  `expected_setup` tests all have a human side; none changed). The open battle's hash takes the
  hidden part only for such battles; no replay of yours moved.

- 2026-12-09 (the map-client lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**):
  `h3_game::FactsInputs::details` (each own hero's details with the hero, in the state's order:
  T3c's inputs already held them). The server's session tells each player its heroes' details
  after a command when they changed (protocol v130, `GameDetails`, design-m8 §8.15), so a day's
  regain needs no `SetSpellPoints` for an own hero, `AddArtifact` no place and `LevelGained` no
  offered levels for a client's fold (`SRV-STUB-7`, `-8` lifted; SRV-Q27 (2)'s items for them are
  done this way). `SRV-STUB-6` stays for a tavern's heroes (a pool's hero back below its
  maximum), `SRV-STUB-10` for a flagged object's production and boat tile.

- 2026-12-09 (the map-client lane, E24 M8 T3d, `map-client/e24-m8-t3d`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**):
  `h3_game::FactsInputs::armies` (each own hero's army with the hero, in the state's order: T3c's
  inputs already held them). The server's session tells each player its heroes' armies after a
  command when they changed (protocol v129, `GameArmies`; `SRV-STUB-9` lifted, design-m8 §8.14),
  so `CreaturesJoined` and `CreaturesRaised` need no slot and `BattleEnded` no survivors for a
  client's fold (SRV-Q27 (2)'s item for them is done this way).

- 2026-12-08 (the town lane, E09 T82a and T82b, `town/e09-t82`, `cross-lane` with the user's
  consent, E09 decisions 307 and 308; **changed in your crates, for your review; nothing to do**;
  the pull request opens with T82b): the dig (TWN-DIG-001; `h3-adventure`'s and `h3-game`'s `town/dig.rs`
  are the town lane's). In your paths: `AdventureCommand::Dig`, the errors `NotFullDay`,
  `BackpackFull`, `Water`, `NotDiggable`, `AdventureEventKind::Dug` and its projection
  (`command.rs`, `observe.rs`, `apply`'s arm); the dug Hole an added object (`occupancy.rs`:
  `Added::push` marks a drawn tile, `added_live` sets the live tile's `hole`, `check_added` takes a
  Hole); `h3-game`'s `legal_commands` lists the digs after the revisits, `command.rs` asks
  `town::dig` before and after the outcome, `set_grail_finder` no longer test-only; twelve tests'
  exact listings name the digs (`tests::dig`); the events' property exempts the dig on the
  event's tile (`TWN-QUIRK-35`: the original's tile class 26 refuses it, as a landing's;
  ADV-FOG-007's summary amended); `h3-map`'s plans list and check the digs (`diggers`,
  `check_digs`) and `view.rs` folds `Dug`; `h3-files`' word `dig <hero>` and the replay format
  **v39** (every golden's `format` line, nothing else moved).
  T82b (2026-12-09): the dug Holes in grids of their own (`occupancy.rs`' `Added`: `tiles` every
  tile an added object covers or lies on, `covers` what one blocks or is visited from, read by the
  searches, the visit's lookup and `added_live`'s walk, `covering`, `holes` the live tile's hole;
  `AdventureState::added_at` for the observation and the dig): with the random agent digging, the
  walk over the added objects on every Hole's tile cost random play up to +57 %.

- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; one item for E12**): `h3_map::texts`
  (a new module beside `pictures`: the static objects' own texts, the timed events' and the towns'
  events' messages, by what the engine names them; `import::windows_1252` re-exported
  `pub(crate)`), `AdventureState::question_guards` (a guarded artifact's or scroll's question's
  first standing stack, ADV-PIK-007) and `h3_game::DecisionView::Offer { offer, guards }` with
  `GuardsSeen` (MCL-Q84 (a); the stored offer and the state hash unchanged). **For E12:** a quest's
  texts (a Seer's Hut's and a Quest Guard's first, next and done texts) are no fact of any event
  or offer yet; when E12 names them, the session tells them as the others
  (`h3_protocol::session::game::texts`, a `TextKind` of their own; `docs/epics/E24-design-m8.md`
  §8.12): say so in the map-client lane's inbox.
- 2026-12-08 (the map-client lane, E24 M8 T3c, `map-client/e24-m8-t3c`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**): `h3_game::facts`
  gives `own_facts(state, rules, player)` (the own-heroes list `observe`'s `hero_infos` held
  inline, moved out, read in place as before, sorted by hero), `FactsInputs` (`of`, `is_of`: each
  own hero's details, bonuses on the map and army, compared in place) and `facts_from(rules,
  inputs)`; `alliance_worn`'s test of a hero factored out (`wears_alliance`), behaviour unchanged.
  The server's session tells each player its heroes' facts after a command when they changed
  (protocol v127, `GameFacts`; `MCL-STUB-100` lifted, design-m8 §8.13). If a hero's facts come to
  depend on more of the state (a town, the ground), `FactsInputs` must hold it too: the facts are
  derived from it alone (`facts_from`), so the compiler leads there.

- 2026-12-08 (`map-client-sub2`, E24 M7 T4d2, `map-client/e24-m7-t4d2`, `cross-lane` with the
  user's consent, MCL-Q307; **changed in your crate, for your review; nothing to build**):
  `state/manage.rs`'s `Held` has `AllyTown` and `AllyTownHero` (an ally's town's upper bar, named
  only as a command's target through `ally_held`, never its owner's bar: the one owner rule's
  gifts), so a visitor gives stacks into an ally's town's empty slots (TWN-ROW-001 amended). The
  bench gate: manage-army-12 +1.69 % (inside 2 %), legal-heroes-36 +0.03 %.

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c2a, `map-client/e24-m6-t3c2a`, `cross-lane` with the
  user's consent at the task's cut; **in your paths; for your review, nothing to do**):
  `GameState::artifact_off(rules, hero, place)` (h3-game, `state.rs`, additive): a copy of the game
  with the artifact at `place` taken off the hero by the hero model's `RemoveArtifact`, for the
  hero screen's read while its owner holds that artifact on the cursor (the original shows the
  hero's facts without it); never played, no hash or replay moves. Its test:
  `tests::manage::a_copy_without_an_artifact_gives_a_screen_s_facts_while_it_is_held`.

- 2026-12-08 (the map-client lane, E24 M8 T3a, `map-client/e24-m8-t3a`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**): `h3_game::decision`
  (`observe.rs`), the builder of `GameObservation::decision` that `observe` held inline, moved out
  unchanged and exported; the server's session tells each player its result after a command
  (protocol v123, `GameDecision`; `SRV-STUB-5` lifted, design-m8 §8.11). SRV-Q27 (2)'s request that
  the events carry the decision views (the server lane's note of 2026-11-09) is void.

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b3, `map-client/e24-m6-t3b3`, `cross-lane` with the
  user's consent; **in your paths; for your review**): every hero record wears the Catapult
  (GAM-HER-001 amended, MCL-Q204 (a)): `h3_game::setup::hero_details` wears the artifact of each
  Catapult (`h3_heroes::catapult`, new: a war machine with the catapult flag; `moves` and
  `lost_war_machine` use it) at its position where none is worn, before the starting army's
  machines, a map's own artifacts or not (the original's `hero_reset` 0x4D896D, `load_hero_body`
  0x502612); `h3_heroes::war_machines` (HER-WAR-001) leaves it out (the siege's is the battle's).
  Game state hash v48 (the content only); your 169 replays re-recorded from their commands (hash
  lines only); three `h3-map` test literals and `every_hero_record_wears_the_catapult`. For the
  speed gate (the same results): an artifact without effects takes no entry in `derive`'s
  `worn_types` and `sourced_artifact_effects` sets, `positions::first_free` skips the slots'
  count without locks; five of your day-start workloads re-baselined (+0.97 to +3.63 % on
  `master`: one more worn artifact per hero; their descriptions say so).

- 2026-12-07 (this lane, found by E12 T8a's scoped verify; **a latent failure of `master`, to
  fix**): `h3-map`'s property `views_move_as_the_events_say` (`tests/view.rs`) failed at line 2719,
  `HeroView { id: HeroId(0), owner: PlayerId(0), pos: (10, 2, 0), .. } shows untold`: a hero
  entered the viewer's view without a step or an allowed reveal. The same seed fails identically
  on `master` 9b8d539 (T8a not in it): RoE, side 15, two computer players, towns, teleporters,
  garrisons, then many end turns, jumps, Legal steps and casts (Town Portal's E09 T78 is a
  suspect: a relocation the oracle does not count as a reveal, or one the viewer is not told).
  Reproduce: append `cc aac79f7c0d05e1a335a1e98ab62d4ef9446dc7cfe658d71fb523407d23beb5db` to
  `crates/h3-map/proptest-regressions/tests/view.txt` and run the test (`--profile fast-test`, 23
  s); commit the line only with the fix (CI replays it). If the cause is the town lane's, move
  this to its inbox. **A second one** (E12 T18a's scoped verify, 2026-12-10): `h3-map`'s property
  `every_step_keeps_the_commands_invariants` (`tests/play.rs`, the macro at line 15119), `HeroId(17)
  jumped from Pos { x: 3, y: 8, level: 1 }, no teleporter`: an AB map of side 10, two levels; the
  same seed fails identically on `master` d4e200b (T18a not in it). The same suspect (a jump the
  oracle does not know: Town Portal, E09 T78, or the town lane's later relocations). Reproduce:
  `cc 755f43bd8e4d90a587ed785044894c594feb109a70f66f4fedce9220a8ce6e25` in
  `crates/h3-map/proptest-regressions/tests/play.txt` (45 s at `--profile fast-test`). **A third**
  (CI on #1619, the same property): `[#180] at crates/h3-map/src/tests/play.rs:13029` (a hero's
  timed marks joined on a new day), RoE, side 15, two levels; fails identically on `master` d4e200b:
  `cc 642435f4d325af2a9bdb1bff915c30d083415243c719a749491cc095769a72b4`. **A fourth** (E12 T18b's
  scoped verify, the same property): `[HeroStepped …, ObjectFreed …] at
  crates/h3-map/src/tests/play.rs:5012` (a step's events past its allowed shapes: three
  `ObjectFreed` after `HeroId(5)`'s last step), AB, side 15; fails identically on `master`
  b544cd8: `cc f04b866f46f339867537c54e85c77fb58f64c9765833b35693d17d13ea65acfd` (108 s at
  `--profile fast-test`). **A fifth** (E12 T19's scoped verify, the same property): `HeroId(1)
  jumped from Pos { x: 3, y: 5, level: 0 }, no teleporter`, AB, side 9, two levels, no quest
  object; fails identically on `master` b6f3b34: `cc
  5084e40cf5be73632de758648d4ce1542add0c2e753ad4e37c4168f908046fe4` (58 s at `--profile
  fast-test`). Not bisected (`master`'s own runs draw other seeds and pass); the random
  games' recent changes are the town lane's.

- 2026-12-10 (the ai lane, E31 T5h, `ai/e31-t5h`, `cross-lane` with the user's consent, AI-Q72;
  **informational, nothing to do**): the 2026-12-07 note (the computer's kind and its movement
  bonus) is built: the kind's draw GAM-SET-005 (`h3_game`'s `start::run`,
  `AdventureState::set_kind`), the bonus ADV-MOV-014 (`AdventureState::computer_points`, the
  difficulty rows' `computer_movement`, part v33; adventure state hash v35, the kinds in the static
  map, the seats' human flag set by the hand-over and take-over, which a map event's computer flag
  reads too), ADV-MOV-001 amended; the colour limit AI-QUIRK-6
  (`quirk.adventure.computer_bonus_first_six_colours`, on in `faithful`).
