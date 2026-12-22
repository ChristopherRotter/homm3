# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increments 1 to 3** closed by T11, T20 and T35 (2026-12-08, -11, -21; `E12-archive.md`). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

Increment 4's design note is `docs/epics/E12-design.md` Part G (§54 to §72), its decisions 81 to 90 in the epic. Each rule is keyed on the server's mark of the seat, tested for a computer's and a human's seat in both profiles; `cross-lane` for T37 to T41 and T44 given (decisions 88, 89). T38 to T41 each bench `computer-turns-towns-36` once against `master` and sweep the maps their rule was met on. T45 last.

- **E12 T37** the drafts and the flags (`shared/e12-t37`, `cross-lane`; first). `adr-drafts/0016-`, `0017-e12-increment-4.md` into ADR-0016, -0017, -0030; §69's lines but the index's into `06-security.md`; the glossary (patrol, flight stop); `QuirkFlag(94)`, `(95)` or the next free (§68), `faithful` re-hashed: every golden's `ruleset_hash`, the bots' `engine.core`, the server's pin (as T23, `E12-log.md`; skill `homm3-rerecord-replays`); ledger rows `ADV-QUIRK-89` to `-93`, `-8`'s open point closed. **Status:** ready.
- **E12 T38** the computer's moves into the fog and its free Dimension Door (§55, §58; decisions 82, 84; ADV-MOV-015, ADV-SPL-007): `plan_move`'s check for such a seat, the listing and the reach unmoved; the Door's computer form as `town::travel::computer_portal`; `Walk::stretch`, `door`; `AI-STUB-25` closed, `-24` narrowed. **Depends on:** T37.
- **E12 T39** `AdventureCommand::FlyTo` (§56; decision 83; ADV-MOV-016): its plan's end as `walk_stopped`, protocol and replay format v42, the clients' matches, the walk's use and its `ending`; §57's test (no hero left in mid-flight); a golden; `AI-STUB-24` closed. **Depends on:** T37.
- **E12 T40** the patrol (§61; decision 86; GAM-HER-007): map import v42 (`HeroSetup`, `PrisonerSetup`; the model's comment on the byte is wrong: `0xFF` is none, `h3m.md`), the static map's table (hashed only when not empty), `OwnHeroView::patrol` and its wire, the player's world, the policy's five places; `adventures-of-jared-haret-s1` re-recorded; `AI-STUB-5` closed. **Depends on:** T37.
- **E12 T41** the ally's hero, the loose side, the Black Market's price (§62 to §64; decisions 85, 87): the ally's bar in `check_bar_owners` and `check_gift` with the listing, `Meeting::start`; `start_battle`'s formations; `Trader::Computer` at a Black Market alone; GAM-TEM-003's text on the split (decision 90); `AI-STUB-39` closed. **Depends on:** T37.
- **E12 T42** the layered step's tuning (§67; decision 29 (b); skill `homm3-bench-regression`, one narrow side task): the common cases of `expand_layered` inline, no replay moved; the aims in §67, under half of them closed with its numbers. **Depends on:** T38, T39.
- **E12 T43** small fixes (§66): the three seeds of the inbox's 2026-12-07 note; the four regions of `h3-game`'s `setup.rs` (the Catapult wear, the closure of a hero with custom artifacts) that only other crates' tests run: a test core with a catapult (a creature with `war_machine` and `catapult`, its artifact, the battle row). **Status:** ready.
- **E12 T44** the exchange without an index (§66; decision 88): `ArmyRef::MapGarrison` a unit, the index in the game's decision alone, handed to the adventure's `manage`; `DecisionView::Exchange`, `ExchangeOpened`, the wire, the replay's `m:<slot>` (format v43, nine goldens' files to look at), the policy's `Bar` and its memory's encoding, `choose_fair`'s mapping, the map client's `Whose`; `06-security.md`'s line. **Depends on:** T39.
- **E12 T45** the audit (§71): increment 4's and E12's exit criteria, the sweep over the 160 maps again, the ADRs and the security doc as built, both archived, the README and the backlog (`shared/`). **Depends on:** all.

## Inbox

- 2026-12-22 (the ai lane, E31 T7c2, T7c3, T7d1 and T7d3 to T7d8, `cross-lane`: the fight factors,
  the quick battle with its fix and the split with the user's consent, AI-Q96; the world's guesses
  (T7c2, T7c3), the selected hero in the search (T7d3) and the market window (T7d1): with the user's
  consent, AI-Q99; **changed in your paths, for your review; nothing to build, two numbers of T37
  to move**): the computer player's rules and its player's world before E31's full measurement
  (`E31-log.md` T7c2, T7c3, T7d1 to T7d8).
  - **The flags:** `QuirkFlag(94)` is taken (`quirk.adventure.computer_quick_battle`,
    `COMPUTER_QUICK_BATTLE`, AI-QUIRK-7; the registry's 95 positions; on in `faithful`, off in
    `strict-fixed`), so T37's two flags (§68: 94 and 95) are the next free, 95 and 96 today. Your
    reserved ids ADV-QUIRK-89 to -93 are untouched.
  - **The quick battle** (T7d6, GAM-BAT-018): under `faithful` a battle with no human side is
    decided at its start by the computer's simulation (`h3-game`'s new `state/quick.rs`).
    `end_battle` is a thin caller of the new `apply_outcome` (`state/battle.rs`): a new effect of a
    battle's end goes into `apply_outcome`, so both kinds get it. Helpers of
    `tests/{aftermath,banks,battles,events,garrisons,monsters}.rs` are `pub(super)`; new
    `tests/quick_battles.rs`. The spoils' direction is open (AI-Q97).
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
    0x34d5601679d5445b, `faithful`'s core 0x87cb52b5668c7788); every checkpoint reproduces.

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
  (13 s at `--profile fast-test` once built).
