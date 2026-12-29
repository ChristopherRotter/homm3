# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E33 M1, the survey and the measurement** (`docs/epics/E33-simultaneous-turns.md`; its decisions 1 to 17 bind; docs only but T5). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). The survey is `docs/rules/surveys/E33-hd-multiplayer.md`; HD's DLLs are read as `HotA.dll` was (E29 decision 5, `docs/exe/README.md`), staged from `D:\Heroes3\HoMM 3 HotA` into `original-data/`, their sizes and SHA-256 written down; never a listing or a text of HD's.

- **T1 — HD's simultaneous turns, read.** *Scope:* the epic's T1; start at the names of the contact checks in `HD_HOTA.dll` and the heroes' pools (`HeroesEnabledForSimTurnsPools`, also in `HotA.dll`). *Acceptance:* each place where HD tests contact, with its address and what counts; the setting's range; computers' place in the day; whatever cannot be found named as open. *Depends on:* nothing. *Status:* ready.
- **T2 — The timers, read.** *Scope:* the epic's T2; `HD_HOTA.dll`, `HD_SOD.dll`. *Acceptance:* a table of the two timers' parts with their ends, beside `docs/epics/E16-timer-survey.md` §10; the server lane's inbox told. *Depends on:* nothing. *Status:* ready.
- **T3 — The Tournament Rules and the start options, read.** *Scope:* the epic's T3; `HW_SOD.dll` first. *Acceptance:* a row per rule: condition, numbers, adapter, owner, form. *Depends on:* nothing. *Status:* ready.
- **T4 — What two players can both write.** *Scope:* the epic's T4; `h3-game`'s and `h3-adventure`'s commands and turn steps. No original file. *Acceptance:* a row per command kind and step, checked against the enums; each write outside the bound with a proposal. *Depends on:* nothing. *Status:* ready.
- **T5 — The waiting, measured.** *Scope:* the epic's T5; a prototype in `h3-cli`'s `src/adventure/`, the games by `h3 ai sweep`'s runner (`ai/games.rs`, the ai lane's: used as it is, or changed `cross-lane` with the user's consent). *Acceptance:* the four variants' numbers per day, player count and map size in the survey, reproducible by one command. *Depends on:* T4. *Status:* blocked (T4).
- **T6 — The checkpoint with the user.** *Scope and acceptance:* the epic's T6. *Depends on:* T1 to T5. *Status:* waiting (for the user, after T5).

E12 and every epic before it are done (`docs/epics/E12-archive.md`, `E12-log.md`, `E08-log.md`, `E10-archive.md`; F1 to F5: `QUEUE-ARCHIVE.md`).

## Inbox

- 2026-12-28 (the map client lane, E24 M8, MCL-Q189 (a), `cross-lane` with the user's consent; **changed in your
  paths, for your review; nothing to do**): **`MoveHero` and `Walk` take a path whose last step alone the points left
  do not pay** (ADV-MOV-006): the hero walks the steps before it and his points are 0, as the original's walk
  (0x480864). `state.rs`'s `plan_by` and `end_move`, `PlanEnd::Unpaid` (`state/walk.rs`; a held walk's end, a new tag in
  the hash of such a walk alone), `AdventureOutcome::dropped` 1. A flyer's and a water walker's path is refused as
  before but for a move of one step. `Reach`, `legal_commands` and `move_points` are unchanged, and no replay, hash or
  bench moved. Tests: `state/tests/unpaid.rs`, `events.rs`, `h3-game`'s `tests/walks.rs`; `h3-map`'s play property knows
  such a step.
- 2026-12-23 (the ai lane, E31 T7f6, `cross-lane` with the user's consent, AI-Q104; **changed in your
  paths, for your review; nothing to do**): **a computer's kind is the map's where the map sets one**
  (GAM-SET-005, `ADV-QUIRK-95`: the original's bug, fixed in every profile). `h3-game`'s
  `PlayerStart::kind` (`ComputerKind`), set by the import from the colour's AI tactic; `start::run`
  makes its draw all the same and drops it, so no later draw moves. **Map import v43**: every
  golden's header line, and the hashes of `original/adventures-of-jared-haret-s1`, re-recorded from
  its commands (one of the 17 shipped maps that set a tactic).
- 2026-12-23 (the ai lane, E31 T7f5, `cross-lane` with the user's consent, AI-Q103; **changed in your
  paths, for your review; nothing to do**): **ADV-STUB-8 is lifted.** `h3-game`'s `legal.rs`:
  `default_answer` answers a level-up by the computer's choice (CPU-SKL-004,
  `computer::unvalued_level_up`) on a hero and an owner no computer's turn valued, as the original when
  the dialog's time runs out (HER-LVL-006, GAM-DEC-002); before, by the setup's inputs. A recorded
  game that holds a default answer to a level-up (`answer default`) may choose the other offer when
  replayed; no golden replay holds one. ADR-0017 point 6's "until E10" is then history.
- 2026-12-23 (the ai lane, E31 T7f5, `cross-lane`, AI-Q103; **changed in your paths, for your review;
  nothing to do**): `h3-heroes`' `derive.rs` gains `necromancy_share`, the share before its cap
  (HER-NEC-001), read by the computer's artifact values alone (CPU-ART-005); `necromancy`, the rule's,
  is unchanged.
- 2026-12-23 (the ai lane, E31's closure, T7f; **two small differences of the computer player from the
  original that wait for a rule of yours; no hurry**; the stubs are E13's now, `docs/stubs.toml`):
  - **`AI-STUB-30`:** the original joins a computer's reward one stack at a time in slot order, a stack
    without room settled before the next one's room is tried (`grant_rewards` 0x49FA90, 0x4A09D4); the
    engine joins every stack with room first and opens one dialog with the rest (ADV-RWD-001). They
    differ where an earlier stack's join replaces the stack a later one would have merged into.
  - **`AI-STUB-41`:** the import keeps no original class for a decoration (its scenery alone), which the
    computer's Grail target compares (CPU-STA-009, AI-Q69). Lifted when the static map keeps each
    object's class.
  `AI-STUB-37`'s moment, inside the gain's command, stays as the entry of 2026-12-22 below says.
- 2026-12-23 (the map client lane, E24 M8 T10, `cross-lane`, protocol v163; **for you to know**): heroes keep the way
  they last moved (ADV-MOV-017; `state/facings.rs`, in the heroes' visit marks' block, not in the state's hash;
  `HeroTurned` comes before a visit from beside); an ally is told `HeroSighted` before a garrison's exit. MCL-Q58 is
  done with it. The fork workloads stood at about +1.8 % of their 2 % gate before this change and pay nothing for it: one
  more byte on `HeroOnMap` or one more pointer in the state breaks the gate, so a re-baseline is due when you next touch it.

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`, `cross-lane` with the user's consent;
  **for your review, nothing to do**): `h3_game::HeldArtifact::lifts` (`HeldLift`; `held.rs`), the positions of
  the player's own other hero that take a held artifact by two moves, what they hold going to a backpack's end
  first since it does not fit back (`MoveError::CannotReturn`; the original's swap leaves it on the cursor,
  `docs/epics/E24-design-m6.md` §6.57). A read, no rule, state or hash changed. The ledger's `ADV-QUIRK-94`
  (MCL-Q285 (a)): a dismissed hero's visits' morale and luck end with its service, as your decision 307 has it.
- 2026-12-22 (the ai lane, E31 T7f2; nothing to do): `build-banks-xl-144` and `build-trades-xl-144`
  re-baselined (-2.1 %, -2.5 %): the same work, laid out differently by the compiler since T7c6's
  change of `state.rs` (the entry below).
- 2026-12-22 (the ai lane, E31 T7c6, `cross-lane` with the user's consent, AI-Q99 and its addition of the
  same day; **changed in your paths, for your review; nothing to do**): a player's world costs a third
  to a sixth of what it did (`E31-log.md` T7c6). No world, hash value, encoding or version changed.
  - **`h3-game`'s `state/world.rs`, `state/world/grail.rs`:** `GameState::world` no longer builds the
    observation; it asks the functions that build its parts (`views_of`, `garrison_views`,
    `quick_view`, `tavern::views`, `decision` while a market is open). So a fact a player is shown that
    `observe` alone adds does not reach the world: put it into the part's own function, or into the
    world too.
  - **`h3-adventure`'s `state/world.rs`:** `Sight` keeps, beside each plane, the anchors whose window holds
    a tile seen and those whose window is all seen, so one bit answers for most objects; the world's tiles,
    objects and terrain shares are filled in runs (`put_all`, `finish_world`: what `StaticMap::put` and
    `finish` come to mark has its line there as well). New and public: `AdventureState::ground_known(viewer)`,
    whether a player knows a tile's ground (ADV-FOG-004, -005).
  - **`state/world/contents.rs`:** a kept object is built field by field, not from a copy, so nothing hidden is
    ever copied; the open offer's object is looked up once a world.
  - **`state.rs`:** `StaticMap`'s private `hash` is an `Option<u64>`. A game's build stores it as before; a
    player's world leaves it out and `StaticMap::content_hash()`, no longer a `const fn`, computes it
    when asked. If a field that changes after the build ever goes into `StaticMap`'s `hash_into`, a
    world's hash would read it at the time of asking.
  - **Two tests, from the batch's merges with your T37 to T45** (2026-12-22): `h3-map`'s `tests/play.rs`
    reads the points of a hero that a battle decided in its command may have ended as 0; `h3-game`'s
    `tests/battles.rs` tests that a computer's split army stands loose (CPU-ANS-012, GAM-BAT-001).
  - **`state/world/grail.rs` once more** (T7c9; the user's consent of 2026-12-22 for this change alone): the
    scan leaves a tile that can no longer change the Grail's place at its first known one. The place, so
    the world, is the same.
  - **The search** (T7d13, AI-Q102; the user's consent of 2026-12-22 for this change alone):
    `SearchAsks::teleporter_closed(pos)`, no by default, asked in `Search::teleport` before the entrance's
    guard: a teleporter its caller closed leads nowhere, on the path and from the start's own tile
    (CPU-PTH-006). Only the computer's planning answers it (CPU-PLN-012). Every other search is as
    before, the seven `reach-*` workloads equal to the instruction. A new passage through a teleporter
    in the search has to ask it too.

- 2026-12-22 (the ai lane, E31 T7c2, T7c3, T7d1 and T7d3 to T7d8, `cross-lane`: the fight factors,
  the quick battle with its fix and the split with the user's consent, AI-Q96; the world's guesses
  (T7c2, T7c3), the selected hero in the search (T7d3) and the market window (T7d1): with the user's
  consent, AI-Q99; **changed in your paths, for your review; nothing to build**): the computer player's rules and its player's world before E31's full measurement
  (`E31-log.md` T7c2, T7c3, T7d1 to T7d8).
  - **The flags:** T37's two keep 94 and 95; the quick battle's is `QuirkFlag(96)`
    (`quirk.adventure.computer_quick_battle`, `COMPUTER_QUICK_BATTLE`, AI-QUIRK-7; the registry's 97
    positions; on in `faithful`, off in `strict-fixed`). Your ids ADV-QUIRK-89 to -93 are untouched.
  - **The quick battle** (T7d6, GAM-BAT-018): under `faithful` a battle with no human side is
    decided at its start by the computer's simulation (`h3-game`'s new `state/quick.rs`).
    `end_battle` is a thin caller of the new `apply_outcome` (`state/battle.rs`): a new effect of a
    battle's end goes into `apply_outcome`, so both kinds get it. Helpers of
    `tests/{aftermath,banks,battles,events,garrisons,monsters}.rs` are `pub(super)`; new
    `tests/quick_battles.rs`. The winner takes the spoils (AI-Q97).
  - **A hero a jump's exit shows** (T7d6's fix): `BattleStart::newly`, the players that see the
    defending hero only since the jump that met it (`state/jumps.rs`; none in every other battle).
    The quick battle tells them `HeroSighted` first (`AdventureState::tell_seen`), since the hero
    may leave the map in the same command. A fought battle's events did not change: its start still
    names a hero no view has shown until the command ends (on `master` too; found by reading). Asked
    of the server, client and map-client lanes, whose humans' games a `HeroSighted` there would
    change.
  - **`h3-map`'s random plans** (T7d6's fix, `tests/play.rs`, `tests/view.rs`): the oracles follow a
    battle decided in its command (`decided_battles`, `from_battle`), the fought ones keep theirs;
    five tests count decided battles, won and lost. `the_plans_capture_and_besiege_towns` plays 1344
    cases for 768 and counts its rarest case, a market's window at a count of two or more, only
    after case 1280: the next change of its games may need more cases or a plan of its own.
  - **The defender's split** (T7d5, CPU-ANS-012): `start_battle` gives a computer's defending hero
    with the better Tactics a human's attack with its army merged and split
    (`computer::defending_split`), and it keeps the army so; GAM-BAT-001 says it in one sentence. A
    new kind of defending hero gets it by itself, a guard never.
  - **The fight factors** (T7d4, CPU-SIM-014): a table `[class_aggression]` in
    `packs/base/adventure.toml` and `packs/ab/adventure.toml`, compiled in `ruleset/starting.rs`,
    read by `AdventureRuleset::class_aggression` and hashed: **adventure ruleset part v38** (your
    HANDOFF's version line). Only the computer's fight estimate reads it. A pack that adds a hero
    class adds its entry (without one it counts 1.00); the original-data gate checks the 18 classes.
  - **The search** (T7d3, CPU-WLK-015): `SearchAsks::lifted` (`h3-adventure`'s `search.rs`, default
    none): one more hero read as off its tile, the player's selected one. No other caller sets it;
    your `reach-*` benches were not run after it.
  - **The world** (T7d1): in a player's world the Artifact Merchants' stock has no entry while their
    window is closed, where it had empty ones (built in the town lane's `town/merchants.rs`; in your
    `state/world/contents.rs` the documentation, in `state/tests/world_contents.rs` the test). A
    Black Market's was so already.
  - **The world, a count known by its word** (T7c2, CPU-TRN-007): the word's middle count,
    `MonsterParams::count_middle`, which replaces `count_floor` (gone): monsters, guards, garrisons
    at two Taverns, another hero's army in its quick view. A new fact shown by a count word uses it.
  - **The world, a garrison known by its creatures alone** (T7c2): a week's growth of each, one of
    each before (`state/world/contents.rs`, `TOWN_WEEKS`).
  - **The world, a map garrison nobody owns** (T7c3): manned as maps man them where the viewer's
    level shows nothing of it (`posted`: three stacks of three weeks' growth of the core's first
    creature of level 3), three weeks' growth of a creature shown without its word (`POSTED_WEEKS`).
    No rule of the game, view or encoding changed by the three.
  - **The replays:** the headers of the golden games re-recorded for the two hashes (adventure
    0x34d5601679d5445b, `faithful`'s core
    0x65618d9da75fd099); every checkpoint reproduces.
  - **Beside your T38 to T44** (merged 2026-12-22, `POLICY_VERSION` 39 after your T47's 38, `Memory` v23): the exchange with an ally's
    hero shows the visitor on its tile as with an own one (CPU-WLK-015); what it puts on a hero, in
    the visitor's turn or in an ally's, completes no combination (CPU-ART-015); a computer's side
    a human attacks is split first and stands loose (CPU-ANS-012, `ADV-QUIRK-92`); a `FlyTo` lifts
    the hero off its tile as any move (CPU-WLK-015); a patrolling hero of the fair variant explores
    only what lies inside its patrol, and tries no teleporter into the unknown (GAM-HER-007). Your
    `moves_map.rs` plays Blue's turn on two streams now: since a hero's fight factor is drawn
    (CPU-SIM-014), Adela flies past her Gnolls only with a high one (0.75 up; it was 1.0 before),
    else she goes round. The map and `moves-flight-s1` are as they were.

- 2026-12-22 (`map-client-sub1`, E24 M6 T8; **one line of your survey, when you are next in it**):
  `docs/rules/surveys/E08-army.md`'s Scholar paragraph leaves its message's texts (GENRLTXT 140 to 143, 148
  and 149) to "batch E6"; `meeting_scholar` 0x4A2940 is read to its end now, the box with them:
  `docs/epics/E24-design-m6.md` §6.54. *(2026-12-23, M6's closure: and the reference of MCL-Q222 in
  `docs/rules/catalog/game.toml` names the sub-lane's `sub1/QUEUE.md`: M6's entries of it are in
  `docs/lanes/map-client/QUEUE-ARCHIVE.md`, "The sub-lane `map-client-sub1`".)*
- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **facts the client needs from
  your crates, the user's answers of the day: "as the original's"**; each decision in
  `docs/lanes/map-client/QUESTIONS-ANSWERED.md`). For E24 M8 T10: a hero's facing in the state and the view
  (MCL-Q58). For E24's last task: `NothingGained` at a once-per-hero object's second visit and a reason for the
  Library's refusal (Q42); an ordinary week's and month's name, drawn on a stream of its own (Q40); the stack a
  gold offer names, creature and count (Q63); a flagged abandoned mine's resource (Q48); whether another team's town
  or garrison in sight is defended, and a visited bank's guards to the visitor's team (Q37); both tiles of a step
  seen by one end (Q44, amends ADR-0016 point 6); with the ai lane's `h3_game::computer`: each computer hero's turn's
  start to those who see him (Q45), the hero who takes an object beside him (Q46), the hourglass's level, no
  numbers (Q43, with the server lane). Nothing for you to build: that lane builds each `cross-lane` when it takes the
  task, for your review (your E12 decision 28). MCL-Q85 (a bank's strongest guard) is **not** wanted any more.

- 2026-12-22 (`map-client-sub2`, E24 M7 R6, `map-client/e24-m7-r6`, `cross-lane` with the user's
  consent; **changed in your paths, for your review; nothing to do**): `h3-game`'s
  `GameEvent::TownCreaturesAdded` (a town event's creatures, one per line, the owner's alone:
  TWN-EVT-004) and its projection; `GameState::new` keeps last in `start_events` what day 1's
  events' visits changed of the players' own heroes' movement and marks (`OwnHeroes::tell`, as
  after a command: the Stables' week mark). `h3-map`'s turn-start oracle reads the new event
  (`play.rs`' `check_added`). No state, hash or replay changed (design-m7 §7.86).

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **a difference
  from the original for you to weigh; nothing changed in your crates**): in SoD the original's
  **computer heroes build a completed combination at once at every gift with the question's flag**
  (`hero_give_artifact` 0x4E3070: a hero whose player is a computer and whose equipped part
  completes a combination gets `hero_build_combination` 0x4DBF30, every time, the player's asked
  bit not tested): pickups, guarded artifacts, banks, rewards, a beaten hero's spoils, the
  computer's own purchases (the callers: design-m6 §6.48). The engine never does: a gain assembles
  nothing (`E08-rewards.md` §8.3), and only `Manage::Assemble` builds. (The ai lane, the same day: the computer's
  turn now builds them itself after every gain with `Manage::Assemble`, E31 T7d2, CPU-ART-015; what is
  left is the moment, inside the gain's command: AI-STUB-37. Nothing asked of the engine.)

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-facts`, `cross-lane` with the user's
  consent of 2026-12-22; **changed in your paths, for your review; nothing to do**): whether a hero can
  still move, **ADV-MOV-018** (the original's `hero_can_move` 0x4E5F30): `movement::can_move`, the drop's
  own price (ADV-MOV-006, `ADV-QUIRK-17`) without a `Pricing`, held to `Pricing::left_by` by a test over
  every kind of tile; `OwnHeroView::can_move` and `MovementChanged::can_move`, the event told too when
  it alone changed. So `AdventureState::observe`, `own_heroes` and `OwnHeroes::tell` take the game's
  store of details (`&[]` in your tests). `h3-game`: `PlayerView::faction` (the viewer's own alone,
  TWN-SET-001: the hygiene property leaves it out, a Random choice being a draw of the seed) and
  `HeroFacts::alliance` (GAM-HER-004, -005). `h3-map`'s `play.rs` checks `can_move` against each reach.
  No state, hash or replay changed.
  The second pull request adds your inbox's request of T6g: `WorldView::marks` (`WorldMark`, ADV-INF-010, -011), the
  tiles and owners the original's minimap colours, computed when the view is built; `h3-game`: `MeetingTaught`
  (HER-SPL-007) and `book_with` (GAM-SPL-002).
  The third (`map-client/e24-m6-t9-swap`, `cross-lane`): **HER-ART-009**, `h3_heroes::held_changes` and `Manage::Held` (a
  held artifact's steps, all or none, MCL-Q264; never listed; so `Manage` is no longer `Copy`), `held_artifact`'s
  `steps`, `GameState::bonus_artifact` (GAM-BON-004, not hashed); replay format 46. No state or hash changed.
