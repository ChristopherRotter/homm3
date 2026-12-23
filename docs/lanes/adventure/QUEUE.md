# Adventure lane — QUEUE

Pre-refined tasks of the adventure lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

None queued. **E12 is done** (closed 2026-12-22, T45; `docs/epics/E12-map-objects.md`, `E12-archive.md`, `E12-log.md`), as E08, E10 and F1 to F5 before it (`E08-log.md`, `E10-archive.md`, `QUEUE-ARCHIVE.md`); the lane's next work is the user's to name. Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`).

## Inbox

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`, `cross-lane` with the user's consent;
  **for your review, nothing to do**): `h3_game::HeldArtifact::lifts` (`HeldLift`; `held.rs`), the positions of
  the player's own other hero that take a held artifact by two moves, what they hold going to a backpack's end
  first since it does not fit back (`MoveError::CannotReturn`; the original's swap leaves it on the cursor,
  `docs/epics/E24-design-m6.md` §6.57). A read, no rule, state or hash changed. The ledger's `ADV-QUIRK-94`
  (MCL-Q285 (a)): a dismissed hero's visits' morale and luck end with its service, as your decision 307 has it.
- 2026-12-22 (`map-client-sub1`, E24 M6 T8; **one line of your survey, when you are next in it**):
  `docs/rules/surveys/E08-army.md`'s Scholar paragraph leaves its message's texts (GENRLTXT 140 to 143, 148
  and 149) to "batch E6"; `meeting_scholar` 0x4A2940 is read to its end now, the box with them:
  `docs/epics/E24-design-m6.md` §6.54.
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

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **a difference
  from the original for you to weigh; nothing changed in your crates**): in SoD the original's
  **computer heroes build a completed combination at once at every gift with the question's flag**
  (`hero_give_artifact` 0x4E3070: a hero whose player is a computer and whose equipped part
  completes a combination gets `hero_build_combination` 0x4DBF30, every time, the player's asked
  bit not tested): pickups, guarded artifacts, banks, rewards, a beaten hero's spoils, the
  computer's own purchases (the callers: design-m6 §6.48). The engine never does: a gain assembles
  nothing (`E08-rewards.md` §8.3), and only `Manage::Assemble` builds.

- 2026-12-22 (`map-client-sub1`, E24 M6 T6g, `map-client/e24-m6-t6g`, **#1779**; **a fact the view of
  the world lacks, for you with the server lane; nothing changed in your crates**): play now shows
  View Earth's and View Air's window (`MCL-STUB-109` lifted). Its minimap in the original
  (`minimap_redraw` 0x412BC0 with the cast's flags) colours **every tile an unexplored mine,
  abandoned mine or town is recorded on**; `WorldSight` (`h3_adventure`, ADV-INF-010, -011) names the
  entrance, the kind and the owner alone, so ours colours one tile (`MCL-STUB-120`). Needed:
  `WorldSight` of `SightKind::Mine`, `AbandonedMine` and `Town` with the object's **blocked and
  visitable masks and its anchor**, as `FlatObject` has them (nothing for a pile, an artifact or a
  hero). Then the client colours them and lifts the stub. Read: design-m6 §6.46.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-facts`, `cross-lane` with the user's
  consent of 2026-12-22; **changed in your paths, for your review; nothing to do**): whether a hero can
  still move, **ADV-MOV-017** (the original's `hero_can_move` 0x4E5F30): `movement::can_move`, the drop's
  own price (ADV-MOV-006, `ADV-QUIRK-17`) without a `Pricing`, held to `Pricing::left_by` by a test over
  every kind of tile; `OwnHeroView::can_move` and `MovementChanged::can_move`, the event told too when
  it alone changed. So `AdventureState::observe`, `own_heroes` and `OwnHeroes::tell` take the game's
  store of details (`&[]` in your tests). `h3-game`: `PlayerView::faction` (the viewer's own alone,
  TWN-SET-001: the hygiene property leaves it out, a Random choice being a draw of the seed) and
  `HeroFacts::alliance` (GAM-HER-004, -005). `h3-map`'s `play.rs` checks `can_move` against each reach.
  No state, hash or replay changed.
