# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E12 is cut** (2026-12-06, T2, ADV-Q70: `docs/epics/E12-map-objects.md`, decisions 10 to 30, four increments; T1's survey `docs/rules/surveys/E12-objects.md`, the records `E12-log.md`). **Increments 1 to 3** closed by T11, T20 and T35 (2026-12-08, -11, -21; `E12-archive.md`). E10 and E08 are done (`E10-archive.md`, `E08-log.md`); F1 to F5 done (`QUEUE-ARCHIVE.md`). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`). Check first that a seed still fails on `master`: another lane's change may have moved it.

Increment 4's design note is `docs/epics/E12-design.md` Part G (§54 to §72), its decisions 81 to 90 in the epic. Each rule is keyed on the server's mark of the seat, tested for a computer's and a human's seat in both profiles; `cross-lane` for T37 to T41 and T44 given (decisions 88, 89). T38 to T41 each bench `computer-turns-towns-36` once against `master` and sweep the maps their rule was met on. T45 last.

- **E12 T39** `AdventureCommand::FlyTo` (§56; decision 83; ADV-MOV-016): its plan's end as `walk_stopped`, protocol and replay format v42, the clients' matches, the walk's use and its `ending`; §57's test (no hero left in mid-flight); a golden; `AI-STUB-24` closed. **Status:** ready (T37 done).
- **E12 T40** the patrol (§61; decision 86; GAM-HER-007): map import v42 (`HeroSetup`, `PrisonerSetup`; the model's comment on the byte is wrong: `0xFF` is none, `h3m.md`), the static map's table (hashed only when not empty), `OwnHeroView::patrol` and its wire, the player's world, the policy's five places; `adventures-of-jared-haret-s1` re-recorded; `AI-STUB-5` closed. **Status:** ready (T37 done).
- **E12 T42** the layered step's tuning (§67; decision 29 (b); skill `homm3-bench-regression`, one narrow side task): the common cases of `expand_layered` inline, no replay moved; the aims in §67, under half of them closed with its numbers; T38 left `passage` about 1 Ir a call dearer (`Side::sees_every_tile`). **Depends on:** T39 (T38 done).
- **E12 T44** the exchange without an index (§66; decision 88): `ArmyRef::MapGarrison` a unit, the index in the game's decision alone, handed to the adventure's `manage`; `DecisionView::Exchange`, `ExchangeOpened`, the wire, the replay's `m:<slot>` (format v43, nine goldens' files to look at), the policy's `Bar` and its memory's encoding, `choose_fair`'s mapping, the map client's `Whose`; `06-security.md`'s line. **Depends on:** T39.
- **E12 T45** the audit (§71): increment 4's and E12's exit criteria, the sweep over the 160 maps again, the ADRs and the security doc as built, both archived, the README and the backlog (`shared/`). **Depends on:** all.

## Inbox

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
    0x34d5601679d5445b, `faithful`'s core
    0x65618d9da75fd099); every checkpoint reproduces.
  - **Beside your T38 and T41** (merged 2026-12-22, `POLICY_VERSION` 35): the exchange with an ally's
    hero shows the visitor on its tile as with an own one (CPU-WLK-015); what it puts on a hero, in
    the visitor's turn or in an ally's, completes no combination (CPU-ART-015); a computer's side
    a human attacks is split first and stands loose (CPU-ANS-012, `ADV-QUIRK-92`).

- 2026-12-22 (the map-client lane, E24 M8 T9 fm1, `map-client/e24-m8-t8a2`, **#1770**; **a gap, yours to
  fix; nothing changed in your crates**): an ally's hero that comes out of its town's garrison never
  reaches the viewer's observation, so it stays off its map until something shows it anew (seen by
  a probe: Red's view without hero 1 after its ally's `town heroes 0 leave`). `h3_adventure`'s `leave`
  and `swap` (`town/rows.rs`, `sighted_out`) tell `HeroSighted` only to the viewers **not** named by
  `GarrisonLeft`, and an ally is named; the protocol's fold places a hero of `GarrisonLeft` only from
  the viewer's own garrison heroes. Needed: a named viewer that is not the owner is told the
  `HeroSighted` and `HeroStepped` the others are (design-m8 §8.51, "A gap of the engine's facts"); the
  map client takes them as it is.
