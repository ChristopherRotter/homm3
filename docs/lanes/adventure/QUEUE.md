# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increments 1 to 3** closed by T11, T20 and T35 (2026-12-08, -11, -21; `E12-archive.md`). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

- **E12 T36b** the rest of increment 4's design note, and the ADR drafts (docs only; T36a, 2026-12-21, wrote the movement rules, `E12-design.md` Part G §54 to §59; what is left: its §60): the patrol radius (row 6, `AI-STUB-5`), the exchange with an ally's hero (`AI-STUB-39`), a computer's side always loose, an explorer's 50 points (ADV-MOV-014 has them since E31 T5h: confirm and close), the Black Market's computer price (row 7, the inbox's two notes); the inbox's other calls; the versions, the ids, the security lines, decision 29 (b)'s tuning task (`reach-lifted-xl-144`, `random-play-duel-36`, `random-play-sea-36`), the cut, the exit criteria (increment 4's and E12's own). Each rule computer-only, keyed on `human`, with a `faithful` configuration entry (decision 27). Survey §4.1, §5.3. The user's checkpoint ADV-Q76: the cut, the drafts and the four calls of §55 to §58. Acceptance: Part G whole, the drafts in `docs/lanes/adventure/adr-drafts/`, the task list in the epic, the record in `E12-log.md`.

## Inbox

- 2026-12-21 (this lane, E12 T36a's look at `master`'s CI; **to classify first: it may be a
  leak**): CI on `master` a01932e (#1745) failed in `h3-map`'s hygiene property
  `tests::view::a_viewer_learns_nothing_it_cannot_see` (`view.rs:4114`, the teleporter visit's
  comparison): the same move of the viewer's own hero (from (0, 9, 1), RoE, side 13, two levels)
  tells twelve steps in one twin game and two in the other, though both show the viewer the same.
  CI passed on the next commit (434e721), so it is a random case, not reproduced locally yet:
  `cc d20612efb7456bf5037fbeb5abda7b8408786e5286b514c8dc30b35a23b0efc0` in
  `crates/h3-map/proptest-regressions/tests/view.txt`. Either the walk's stop tells something
  hidden, or the test lacks an exemption (an event nobody sees also ends a move).

- 2026-12-21 (this lane, E12 T35; from the ai lane's E31 T6e4a note, archived with its trap in
  `TRAPS.md`; **one observation, for increment 4 or a small task**): `DecisionView::Exchange` names
  its garrison by `garrison: u32`, an object index, beside its type and anchor; ADR-0016 point 6 and
  `docs/06-security.md` keep indices out of a view (the player's world numbers the objects anew, so
  E31's property 1 states it as a gap). Dropping the field (the wire's too, `cross-lane` server)
  closes it.

- 2026-12-21 (the map-client lane, E24 M8 T7b1's CI on #1743, which touches no engine crate;
  **for you to fix; a latent engine bug a random case found**): `h3-map`'s
  `tests::end::random_play_to_the_end_keeps_the_ends_invariants` failed at `end.rs:222` (E12 T9b's
  invariant: a take-over after the game's first check tells `PlayerTakenOver` alone). The case: a
  computer player without a town past the days' limit taken over by a human, the take-over's
  check then defeating it at once and ending the game (`[PlayerTakenOver(1),
  PlayerDefeated(1, DaysOut), HeroRemoved, TavernOffered ×2, GameOver(Conquest)]`, 6 events, 1
  expected). Reproduces on `master` 020b576's engine (append the line to
  `crates/h3-map/proptest-regressions/tests/end.txt`): `cc
  498df3e0f044be055a3e59ddf3e27a206612aa5e82da92c2385ff4d2a8e5d942`. Either the take-over must not
  run the days-out defeat (GAM-END-009 with the townless days' rule) or the invariant must allow
  it; the case is yours to classify.
- 2026-12-21 (the ai lane, E31 T7a, `ai/e31-t7a`, `cross-lane` with the user's consent, AI-Q94;
  **changed in your file, for your review; nothing to do**): the player's world
  (`state/world.rs`, `landing_mark`) now keeps an event lying on a coast tile the viewer's team
  explored, as an event on those tiles that fires for nobody, gives nothing and has no guards, so
  that a landing there is refused in the world as in the game (ADV-SEA-003: the path's fact;
  AI-STUB-45 lifted); every other event stays out of a world. The world's `put` marks a kept
  event's tile among the events (`StaticMap::put`'s `event` flag). Test:
  `state/tests/world.rs`' `a_world_keeps_the_landings_its_viewers_explored_coast_refuses` (the
  world tests' rules gained `t:event`, last). No rule of yours changed; no replay or hash moved.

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

- 2026-12-09 (the adventure lane, E12 T14a's scoped verify; **for the lane, a small task**): the
  scoped coverage gate counts 118 regions of `h3-game` executed only by `h3-protocol`'s tests, on
  `master` too (385baa8): `facts.rs` (the map-client lane's E24 M8 T3c to T3e1, `cross-lane`:
  `own_facts`, `FactsInputs`, `facts_from`) and `setup.rs`' Catapult wear (E24 M6 T3b3, line 953),
  beside the town lane's 7 (`TRAPS.md`). The lane's crate: unit tests in `h3-game` (`TRAPS.md`: a
  region of the lane's crates executed only by another crate's tests gets one in its own crate);
  CI's full coverage is green. **2026-12-11 (E12 T20):** 4 regions left on `master` c4da3de, all
  the Catapult wear's (`setup.rs` line 968, the closure of a hero with custom artifacts): the test
  pack has no catapult, so its test needs a core with one (a creature with `war_machine` and
  `catapult`, its artifact, the battle row).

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
  `crates/h3-map/proptest-regressions/tests/play.txt` (45 s at `--profile fast-test`); **no
  longer fails on `master` dff60b7** (2026-12-14: the plans' draws moved; dropped). **A third**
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
  fast-test`); **fixed** 2026-12-14 (`adventure/play-castle-gate`, found by CI on #1660 with the
  seed `fb3e44d5…`, RoE, side 15, two levels): the jump is a human's `TownCommand::CastleGate`
  (E09's Castle Gate), whose arrival is a `HeroTeleported` with no teleporter; `check_jumps` now
  accepts a jump between two own towns' entrances (the computer's walk takes the gate too since
  E31 T6c2a); both seeds committed. The first, third and fourth remain (not bisected; the random
  games' recent changes are the town lane's). The third met again by CI on #1700 (2026-12-15, E12
  T29b): `[#180] at crates/h3-map/src/tests/play.rs:13150`, RoE, side 16, two levels; fails
  identically on `master` 11faddd: `cc fdeb5789672f0582cd2598affdfe40096954a5a3372e783f5f01b5a35725b03c`
  (13 s at `--profile fast-test` once built). **A sixth** (E12 T27a's scoped verify,
  `tests::end::random_play_to_the_end_keeps_the_ends_invariants`, `end.rs:222`): a take-over
  after the game's first check told 7 events, not 1 (`PlayerTakenOver`, then player 2's
  `PlayerDefeated` by `DaysOut`, an `ObjectFreed`, a `HeroRemoved`, two `TavernOffered` and
  `GameOver`: a check ran in the take-over), RoE, side 7, one level, three players; the plans'
  kinds hold none of T27a's classes and it fails identically on `master` 65b99d5: `cc
  e8535873c13ae1167605ad441863faea7aeb81ff354457090f8a6707327e78d7` (0.4 s at `--profile
  fast-test` once built). Not committed (no fix).
