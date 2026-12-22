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

- 2026-12-22 (`map-client-sub2`, found by E24 M7 R6's scoped verify; **a latent gap of `h3-map`'s
  oracle, to fix**): `every_step_keeps_the_commands_invariants` (`tests/play.rs`, the hire's
  `held(rest)`) failed on a new random seed: a dwelling's purchase of creature #144, which closes
  the dialog, is followed by another player's town told at its top level (`TownChanged` level 3
  with its income), which the oracle does not allow there: a Visions creature joining flips it
  (E12 T30, TWN-VEW-003). No event of R6's in it. Reproduce: append `cc
  903e72c0ccb9db72260f09d4df4bbd08943709cff4becd8608ac2aff722eac26` to
  `crates/h3-map/proptest-regressions/tests/play.txt` (left out of the branch: it fails there, and on `master` 22eb535ee's code the same).

- 2026-12-22 (`map-client-sub2`, E24 M7 R6, `map-client/e24-m7-r6`, `cross-lane` with the user's
  consent; **changed in your paths, for your review; nothing to do**): `h3-game`'s
  `GameEvent::TownCreaturesAdded` (a town event's creatures, one per line, the owner's alone:
  TWN-EVT-004) and its projection; `GameState::new` keeps last in `start_events` what day 1's
  events' visits changed of the players' own heroes' movement and marks (`OwnHeroes::tell`, as
  after a command: the Stables' week mark). `h3-map`'s turn-start oracle reads the new event
  (`play.rs`' `check_added`). No state, hash or replay changed (design-m7 §7.86).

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
- 2026-12-22 (the map-client lane, E24 M8 T9 fm1, `map-client/e24-m8-t8a2`, **#1770**; **a gap, yours to
  fix; nothing changed in your crates**): an ally's hero that comes out of its town's garrison never
  reaches the viewer's observation, so it stays off its map until something shows it anew (seen by
  a probe: Red's view without hero 1 after its ally's `town heroes 0 leave`). `h3_adventure`'s `leave`
  and `swap` (`town/rows.rs`, `sighted_out`) tell `HeroSighted` only to the viewers **not** named by
  `GarrisonLeft`, and an ally is named; the protocol's fold places a hero of `GarrisonLeft` only from
  the viewer's own garrison heroes. Needed: a named viewer that is not the owner is told the
  `HeroSighted` and `HeroStepped` the others are (design-m8 §8.51, "A gap of the engine's facts"); the
  map client takes them as it is.
