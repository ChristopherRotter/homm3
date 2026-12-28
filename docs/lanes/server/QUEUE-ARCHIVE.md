# Server lane — QUEUE archive

Finished history and informational notices moved out of `QUEUE.md` on 2026-10-24, verbatim, so that the queue holds only what is open. Nothing here is a task. Grep it when a doc, a decision or a commit cites an entry (`git grep -n 'T21b' docs/lanes/server/QUEUE-ARCHIVE.md`). New finished items are appended at the top of their section.

## E22 M1's tasks (the "Tasks" text as it stood on 2026-12-21, before it was built, verbatim)

**E22 M1 — A server from an archive** (`docs/epics/E22-packaging-hosting.md`, "M1": each task's scope in full; the exit after T6). Synthetic packs suffice but for T6's Windows look:

- **T1 — The build** (`packaging/` in `lanes.toml` first, a `shared/` pull request; one script, three targets, musl tried and measured, `--version`; the ADR draft of the releases). Status: `ready`.
- **T2 — The operator's commands** (`check`, the engine's identity compared at a journal's restore, a prompt stop). Depends on: T1. Status: `ready` after it.
- **T3 — The archive's content.** Depends on: T1, T2.
- **T4 — The licence duties** (the notices, the source of the commit). Depends on: T1.
- **T5 — The service unit and the trial** (a CI job on demand and weekly, a `shared/` pull request; the golden replays on aarch64). Depends on: T3, T4.
- **T6 — The closure** (a reviewer agent, the user starts the Windows archive once, the checkpoint, M2 refined). Depends on: T5.

## M7's chronicle (the "Tasks" text as it stood on 2026-12-04, before T5, verbatim)

Epic: `docs/epics/E16-server.md`; M0 to M6 closed (checkpoints SRV-Q12 to SRV-Q38; the done tasks in `E16-log.md`, the closed scopes and review lists in `E16-archive.md`, the milestone chronicle in `QUEUE-ARCHIVE.md`). **M7, a whole game's end and its leaving seats**, refined 2026-12-04 (SRV-Q39; the epic's "Milestones"); T1 done (#1389), T2 done (#1395), T3 done (#1408), T4 done (the epic log). Work under the autonomy contract (`HANDOFF.md`). Wire changes bump `PROTOCOL_VERSION`, journal changes `JOURNAL_FORMAT_VERSION` or `GAME_JOURNAL_FORMAT_VERSION` (current values: `HANDOFF.md`). The inbox's other notes wait for their triggers; E16's "Later" holds the deferred work.

- **M7 T5 — the closure.** Scope: a fresh reviewer agent over T1 to T4, its findings fixed or answered, the review list (the epic), the user's checkpoint, the archive and the README's row. Depends on: T2 to T4. Status: ready.

## M5 part 2's chronicle (the "Tasks" text as it stood on 2026-11-14, before T22b, verbatim)

**M5 part 1 closed 2026-11-12** (SRV-Q28: the review list as built; the tasks T0 to T7 in `QUEUE-ARCHIVE.md` and `E16-archive.md`, done in full in `E16-log.md`). **M5 part 2 refined 2026-11-12** (SRV-Q29): three increments, 2a whole games over the network (no engine change), 2b time (the server lane builds `h3-game`'s system commands, `cross-lane`), 2c spectators (the server lane builds `Viewer::Spectator`, `cross-lane`) and long journals; each with a reviewer and a checkpoint. **2a's tasks T8 to T13** are in the epic's "M5 part 2" (scope, the inbox notes each takes); T8a (the seats and connections, protocol v45) done 2026-11-12 (`E16-log.md`); T8b done 2026-11-12 (#880 merged); T9 split in two (the user, 2026-11-12): T9a live hosting done 2026-11-12 (protocol v47), T9b the lifecycle done 2026-11-12 (protocol v48); T10 the unowned battle sides done 2026-11-12 (protocol v49, after the `shared/` change #889; the inbox's 2026-11-02 note in `QUEUE-ARCHIVE.md`); T11 the game's queries done 2026-11-12 (protocol v50, record format v5, a battle's targets added by the user; the town lane's two notes of 2026-11-10 in `QUEUE-ARCHIVE.md`); T12 T7b's two findings done 2026-11-12 (protocol v51); T13 2a's closure done 2026-11-13 (SRV-Q30: **2a closed**, its tasks in `E16-archive.md`; the reviewer's major finding into 2b and 2c); 2b refined 2026-11-13 (SRV-Q31: the original's turn duration, the timer running on in battles, a chess timer between two players, the turn timer alone for a disconnected player, the level-up's time an offer's); 2b's T14 `h3-game`'s system commands done 2026-11-13 (`cross-lane`, protocol v56, replay format v14); T16 the clock in the session done 2026-11-13 (protocol v58, SRV-Q32; the inbox's 2026-10-21 note, the level-up hold, in `QUEUE-ARCHIVE.md`); T15 the survey of the original's turn timer done 2026-11-13 (`docs/epics/E16-timer-survey.md`; SRV-Q33: SRV-Q31's battles, the 60 s and `default_answer` kept); T17 the clock hosted done 2026-11-14 (protocol v60: the offer's clock in the lobby); T18 a seat's commands bounded done 2026-11-14 (protocol v62: a turn's map commands and a battle's commands, the user's counter per battle, `cross-lane`); T19 2b's closure done 2026-11-14 (SRV-Q34: **2b closed**, its scope, tasks and review list in `E16-archive.md`; the end-to-end timed game, `docs/06-security.md`, the reviewer's findings but one fixed, protocol v63); 2c refined 2026-11-14 (SRV-Q35: a battle both of whose sides the system plays voids its game past a bound on the system's commands, `drive` bounded per call; the spectator sees everything, by the host's choice): tasks T20 to T24 in the epic's "M5 part 2", 2c; T20 the system's bound in a battle done 2026-11-14 (protocol v65); T21a the spectator's design done 2026-11-14 (SRV-Q36: each player's view, the creator's flag, never ranked, live; T21b dropped, T22 cut in two); T22a the session's spectators done 2026-11-14 (protocol v66); **next: T22b**, the spectators hosted in `h3-server` (the epic's scope). SRV-Q19's turn timer (the inbox's 2026-10-12 note) stays for the ranked battles.

## M5 part 1's tasks (the "Tasks" text as it stood on 2026-11-12, verbatim)

**M5 part 1 refined 2026-11-09 (SRV-Q25):** the whole game's wire, a session hosting one game in-process, its per-viewer record, a golden adventure replay as a record (the user's order of 2026-10-31, the inbox below). The scope, the user's decisions and each task's content: the epic's "M5 part 1". In order, each about half a context:

- T0 (#799) and T1 done 2026-11-09 (`E16-log.md`): **events only** (the design note §14); what a client cannot fold yet is in the adventure and town lanes' inboxes (SRV-Q26: foldable events and a query for what a viewer newly sees).
- **T2** the observation's wire (the snapshot; no diff), in two parts (the user), both done 2026-11-09 in #805 (`E16-log.md`). **T3** the commands, answers, rejections and events, the fold (`h3-protocol`'s) and its test over the golden replays, SRV-Q26's gaps as stubs, in three parts (the user, the epic; one pull request after T3c): T3a (the commands and rejections) and T3b (the events) done 2026-11-09 (`E16-log.md`), **T3c** the fold and its test in two parts (SRV-Q27: the battle by snapshots, the further gaps as SRV-Q26's): **T3c1** the fold and a harness over the golden replays and **T3c2** the stubs (`SRV-STUB-1` to `-13`), the inbox notes and the gate (both done 2026-11-09, `E16-log.md`); **T3d** the town lane's told views (E09 T18b2a) mapped and folded, `SRV-STUB-12` and `-13` lifted (done 2026-11-10, `E16-log.md`); **T4** the game's manifest and key tables (done 2026-11-10, `E16-log.md`: `GameManifest`, the map by its file's hash and import version).
- **T5** the game session in-process with its journal and records (record format v4), each viewer's newly seen tiles with the events (SRV-Q26), in three parts (the user, 2026-11-10): **T5a** the messages (protocol v39) and the sans-I/O session (done 2026-11-10, `E16-log.md`; one pull request with T4), **T5b** the journal, the restore and each viewer's record (record format v4; done 2026-11-10, `E16-log.md`), **T5c** the newly seen tiles and a battle's last snapshot, in two parts (the user, 2026-11-12; done 2026-11-12, `E16-log.md`: `GameReveal`, protocol v43, `SRV-STUB-1` and `-14` lifted); **T6** a golden replay as a record (`h3-server record`), the map client lane's note (done 2026-11-10, `E16-log.md`); **T7** closure and the checkpoint, in three parts (the user, 2026-11-12; one pull request): **T7a1** (done 2026-11-12, `E16-log.md`) the reveal packed by areas and a palette, a game record cut at snapshots with a fresh one past half its bound (protocol v44), the frames' sizes gated on the XL fixtures; **T7a2** (done 2026-11-12, `E16-log.md`) the mutation tests over the game's messages, `docs/06-security.md`'s game part (`cross-lane`); **T7b** a fresh reviewer, its fixes, the exit criteria, the checkpoint.

## Completed tasks (the "Tasks" text as it stood on 2026-10-24)

Epic: `docs/epics/E16-server.md` (in progress; M0–M4 done 2026-10-10 to 2026-10-12 and M6 2026-10-13, each checkpoint passed: SRV-Q12, SRV-Q16, SRV-Q18, SRV-Q22, SRV-Q24; the done tasks in full in `E16-log.md`). Work under the autonomy contract (`HANDOFF.md`).

M4's checkpoint passed 2026-10-12 (SRV-Q22); T8 and M4's review items done the same day (`E16-log.md`). **M6 refined 2026-10-13 (SRV-Q23):** ADR-0021 accepted (in the refinement's pull request, a `shared:` commit, `cross-lane`); the working detail in `E16-design.md` §12; cut below, each task about half a context; T1 done 2026-10-13 (the server key and the signed welcome, wire 24), T2 the same day (the card and `Describe`, wire 25), T3 the same day (peers, the fetch with its TLS client, `ListPeers`, wire 26), T4 the same day (the chain beyond the peers, `[discovery] depth` and `cards`, no wire change), T5 the same day (lists of servers, `Lists`, the list tools, wire 27; `E16-log.md`), T6 the same day (the closure: `06-security.md` and the client lane's inbox, the reviewer's two major findings and four minor fixed; `E16-log.md`). Wire changes bump `PROTOCOL_VERSION` (34 now: the inbox after M6, `E16-log.md`), journal changes `JOURNAL_FORMAT_VERSION` (8 since the rear hex, `E16-log.md`; M6's tasks change no journal).

**M6 closed 2026-10-13** (SRV-Q24: the review list as built). The inbox's entries of 2026-10-14 to 2026-10-19 done or noted 2026-10-19 (`E16-log.md`, "The inbox after M6"). **Next:** what the ecosystem around the server needs, talked through with the user (a refinement; no task is ready until then). M5 waits for E08's increment 3 (refined, not built); mDNS for the client lane's browser.

## Notices from other lanes and finished items, newest first

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1; **for your attention**): a flaky `h3-server` test.
  `tests::clock::a_side_whose_chess_clock_runs_out_is_the_computers_the_attackers_turn_timer_stopped`
  (`clock.rs:358`, `fought >= allowance.base_ms`) failed CI's `gates` once on #1720 (2026-12-16)
  while `master` passed it on the same engine code; the job's re-run passed. A timing race, as read
  by the lead: the defender's 1 s chess clock starts at the server's battle open, the test's
  stopwatch only after it is told, so `fought` can come out short. Make the test measure from the
  server's own start (or give it a tolerance). **Done 2026-12-22 with E22** (measured from before the attack; `E22-log.md`, "The reviews").

- 2026-12-21 (E22's refinement, found while reading; **docs**): `h3-server`'s `drain` notes and `E16-design.md` §7 say whole games never end before E10; they end since E16 M7, and the drain still does not wait for them, which the README does not say. The README calls `server.key` the data directory's one secret; open games' journals hold seeds and seat tokens too. **Done 2026-12-22 with E22 M1 T2** (`E22-log.md`).

- 2026-12-04 (E16 M7 T3, merged with `master`): reviewed and archived, verbatim; `tests/record.rs` names the new hash on `master`:
  - 2026-12-04 (the ai lane, E31 T4d1a, `shared/e31-t4d1a`, `cross-lane` with the user's consent,
    AI-Q52; **in your paths, for your review; nothing to do**): `base:faithful`'s core ruleset hash
    moved with the new flag `quirk.computer.original_ai_slips` (AI-QUIRK-1): `tests/record.rs`'
    header-mismatch case names the new hash `0x00de211bfe1ede6e`.
- 2026-12-04 (E16 M7 T3, the leaving seat): reviewed and archived, verbatim; T3's `tests/game_leave.rs` asserts a handed-over player's battle side asked the leave question and played by the computer to the battle's end:
  - 2026-12-04 (the ai lane, E31 T4c, `ai/e31-t4c`, `cross-lane`; **in your paths, for your
    review; nothing to build**): (1) `measure.rs`' busy agent records through
    `AdventureEnv::step_journaled`: since E31 T4c (AI-Q53) the env answers a computer side's handed
    automatic Ballista turn itself after a step (GAM-BAT-015 marks every non-human hero's side for
    the leave question, BAT-Q65 (b)), and the journal must hold those commands too. (2) A hosted
    game's non-human players' battle sides are marked now: the session's system play
    (`session/game.rs`' `choices`) falls through to the first legal command at such a turn
    (`Automatic`), and an `h3_battle_ai` bot answers it (BAT-AI-027); such a side's hero may
    retreat now (its facts set), returning to its owner's tavern (TWN-TAV-006).
- 2026-12-04 (E16 M7 T1, the inbox's triage; SRV-Q39): the 63 notes below left the inbox, verbatim: the other lanes' reviews and notices (protocol v69 to v101, the hashes, the golden counts; reviewed in T1, `E16-log.md`), the planning notes their tasks built, the flaky clock test's three reports (fixed in T1: the stop's flush), and the notes M7's tasks take (E10 T1b, T4, T6a: T2 and T3; BAT-Q65 (b): T3).
  - 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
    decision 267; **in your paths, mapped; for your review**): protocol **v101** (after E10 T10c's
    v100, #1366): `TownCommand::Upgrade { town, army, slot, target }` both ways (the army
    `TownArmy::Visitor {}` or `Garrison {}`, `target` a creature, checked by the engine against the
    town's upgrade; the army's mapping now `army_to_wire` / `army_to_engine`, shared with
    `Transform`) and `TownReject::NoUpgrade` (187 rejections); no new event (the price is
    `ResourcePaid`, the stack `StackChanged`); the replay format v34 (the goldens' `format` lines).
  - 2026-12-03 (the adventure lane, E10 T10c, `adventure/e10-t10c`, `cross-lane` with the user's
    consent, E10 decision 50; **in your paths, mapped; for your review**): **protocol v100**
    (`lib.rs`' line, after the town lane's v99): `wire::game::Score { base, total }` (GAM-SCO-001, -002), `GameObservation::
    score` (the viewer's own) and `GameEvent::GameOver { result, score }`. The engine's
    `GameOver` is public and carries no score, so `map::game::events` maps it with `score: None`
    and the new `map::game::scored(events, score)` sets the viewer's own; the session's `tell` adds
    `state.score(player)` for each viewer (`session/game.rs`), the fold sets `score` with `result`.
    Tests: `tests/game_event.rs` (`the_viewers_score_is_told_with_the_games_end`), the fold's part
    "the end" and its golden run (`scored` as the session), `tests/game_session.rs`' expected
    events, `tests/game.rs`' observation with a score. No golden replay added (counts 155).
  - 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
    E09 decision 266; **in your paths, for your review**): protocol v99: `AdventureEvent::TilesHidden
    { count }` (a team's lost tiles at a Cover of Darkness's hide, to its players; folded as
    nothing) and `GameReveal::lost` (`wire::game::LostView`, from the engine's `AdventureReveal::lost`
    and `GameReveal::lost_garrisons`), which `GameObservation::reveal` drops after the tiles (no
    retiling; `known` stays). The session already compared grids, not counts (T7b's review), so a
    hide sends its `GameReveal`. Tests: the mapping's round trip, the event's, the JSON form, a fold
    unit test of the drop; no golden replay meets a Cover yet (E09 T71's map will: the fold gate).
  - 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the user's
    consent, E10 decision 49; **in your paths, mapped; for your review**): **protocol v98** (`lib.rs`'
    line): `wire::game::ManageReject::Critical {}` (a dismissal of the hero the scenario's loss
    condition names, GAM-LOS-002), `map::game::command`'s arm, `tests/game_command.rs` (186 errors).
    Six golden adventure replays added (`goal-hero-s1`, `goal-capture-s1`, `goal-monster-s1`,
    `goal-transport-s1`, `loss-town-s1`, `loss-hero-s1`, each ended on day 1): the counts 149 to 155
    in `tests/game_fold.rs`, `tests/game_session.rs` and `h3-server`'s `tests/record.rs`.
  - 2026-12-03 (the adventure lane, E10 T10b1b, `adventure/e10-t10b1b`, `cross-lane` with the user's
    consent; **for your review; nothing to act on**): three golden adventure replays added
    (`goal-dwellings-s1`, `goal-mines-s1`, `goal-pickup-s1`, each ended by its goal on day 1) and
    `goal-upgrade-s1` shortened to end at its build: the counts 146 to 149 in `h3-protocol`'s
    `tests/game_fold.rs`, `tests/game_session.rs` and `h3-server`'s `tests/record.rs`. No wire
    change.
  - 2026-12-03 (the town lane, E09 T68b, `town/e09-t68b`, `cross-lane` with the user's consent, E09
    decision 261; **for your review; nothing to act on**): **protocol v97** (after the adventure
    lane's v95 and v96): the owner's `wire::game::TownBuildings::pond` (`Option<Amount>`: the Mystic
    Pond's week, TWN-PND-001, drawn on a week's first day; none before the first draw), mapped in
    `map/game.rs`' `town_buildings` and folded from `TownChanged` as the rest of the buildings; the
    round-trip and fold tests carry it. `h3-server`'s `tests/record.rs` re-pinned to
    `army-dialog-s1`'s re-recorded hashes (the game state hash v45).
  - 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
    user's consent, E10 decision 47; **in your paths, mapped; for your review**): **protocol v96**
    (`lib.rs`' line): `wire::game::EndReason` gains `Goal { goal: GoalKind, player }`, `Lost { loss:
    LossKind, player }` and `TimeOut` (GAM-VIC-015: the scenario's goal, a town's or hero's loss, the
    days), `GoalKind` and `LossKind` beside it; `map::game::game_result`, `goal_kind`. Tests:
    `tests/game.rs` (`end_reason_back`, every kind round-trips, the JSON's form), `game_event.rs`
    reuses `end_reason_back`. Six new golden replays (`goal-*-s1`, `loss-time-s1`, each ended by its
    condition): the counts 140 to 146 in `game_fold.rs`, `game_session.rs` (`restores`) and
    `h3-server`'s `tests/record.rs`; `game_session.rs`' turns check now counts the commands that end
    the game (`Seen::ends`: nobody has a turn after them).
  - 2026-12-02 (the adventure lane, E10 T10a2b, `adventure/e10-t10a2b`, `cross-lane` with the
    user's consent, E10 decisions 42, 44; **in your paths, mapped; for your review**): **protocol
    v95** (`lib.rs`' line): `GameObservation::conditions` (`wire::game::Conditions { victory, loss }`
    with `Victory`, `Goal`, `Loss`; GAM-VIC-001): the scenario's settled victory and loss, public, a
    hero by its type's handle, a goal's monster by nothing; `map::game::conditions_view`. No event:
    the conditions never change after the build, so the fold keeps the snapshot's
    (`tests/game_fold.rs`' part "the conditions"). Tests: `tests/game.rs`
    (`the_conditions_map_back_and_round_trip`, the JSON's form). Next on your wire from this
    increment: `EndReason`'s new reasons (T10b1), `ManageError::Critical` (T10b2), the score (T10c).
  - 2026-12-02 (the adventure lane, E10 T10a2a, `adventure/e10-t10a2a`, `cross-lane` with the
    user's consent; **informational, nothing to do**): the game state hash v44 (the scenario's
    settled conditions and their latches) rehashed every golden adventure replay; your
    `tests/record.rs` literals of `army-dialog-s1`'s checkpoint and final hash moved with them in
    that pull request. The conditions' view and its wire (`GameObservation::conditions`, your
    mapping and protocol number) come with E10 T10a2b, `cross-lane` again.
  - 2026-12-02 (the adventure lane, E10 T7, `adventure/e10-t7`, `cross-lane` with the user's
    consent, E10 decision 32; **in your paths, for your review; nothing to do**): `master`'s CI
    coverage was red since #1296 (E10 T6): `h3-protocol`'s `wire/game/fold.rs` never folded a
    `PlayerHandedOver` for a player out of the view. T7 adds `game_fold.rs`'
    `the_fold_keeps_a_hand_over` (that case and the colour's `human` cleared). And `GameOver` is
    now the last event of every command that ends the game (E10 decision 31): after an `EndTurn`
    whose turn start's check ended it, the new turn's `MovementChanged`… come before it; no type
    or protocol version changed.
  - 2026-12-01 (the adventure lane, E10 T6b, `adventure/e10-t6`, `cross-lane` with the user's
    consent, E10 decisions 26 and 28; **in your paths, for your review; nothing to do**): the env
    (`h3_sim::adventure::AdventureEnv`) now ends its games by the rules, `AdventureEnv::endless()`
    the fixtures' switch. So that nothing of yours changes: `h3-protocol`'s random plays on the E08
    fixture maps (`tests/game.rs`, `game_bounds.rs`, `game_command.rs`, `game_event.rs`) build the
    env endless as before, `h3-server`'s journal measure (`measure.rs`, `busy` and its
    `RecordOptions`) too (its days are its marks'); `tests/game_fold.rs`' golden count 139 to 140 (the
    new `teams-conquest-s1`: an allies' meeting, the team's fog, a conquest; its `GameOver` folded).
    A hosted game is untouched (it was never endless).
  - 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`, `cross-lane` with the user's consent,
    E10 decision 28; **in your paths, for your review; yours: the policy of a seat that leaves**): the
    host's hand-over (GAM-END-008). **Protocol v94** (`h3-protocol`; v93 at T6a, renumbered by T6b's
    merge of `master`, whose BAT-Q65 (b) had taken v93): `SystemCommand::HandOver {
    player }` (the system actor's alone: clears a human player's `human` flag, then the end's check,
    so the last human handed over ends the game, `GameOver` with `NoHumanLeft`; refused `GameOver`,
    `WaitingForLevelUp` for another player's hold, `Defeated`, `UnknownPlayer`, `NotHuman`), the
    rejection `GameReject::NotHuman { player }`, the public event `PlayerHandedOver { player }`
    (folded into `Player::human`); the mapping tests. The golden count 138 to 139
    (`towns-handover-s1`: two hand-overs, the game ended; 140 with T6b's `teams-conquest-s1`):
    `game_fold`, `game_session` (which now admits the host's own commands, never in `system_legal`,
    and counts the restores),
    `h3-server`'s `tests::record`. **For you:** when a seat that leaves (a resign, a dropped
    connection) is handed over and how the host plays the colour after it (its turns ended by the
    clock until E31) is yours (E10 design note §14, §16); nothing in `h3-server` calls it yet.
  - 2026-12-01 (the town lane, E09 T65, `shared/e09-t65`, `cross-lane` with the user's consent, E09 decision 255; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0xcc3e7f05f5f9ac47` to `0x4d623c166cba313d` (`TWN-QUIRK-24`'s flag `quirk.town.lighthouse_every_owner` registered, position 73; `strict-fixed`'s unchanged; supersedes the hash of E14 T5e's note). `h3-server`'s `tests/record.rs` literal re-hashed.
  - 2026-12-01 (the ai lane, E31 T3, `ai/e31-t3` #1287; **yours: a flaky test**):
    `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
    failed once in CI's coverage job (run 46672979481, `crates/h3-server/src/tests/clock.rs:801`:
    `told[0].and_then(|c| c.turn).unwrap()` on `None`, the first player's clock told without a
    turn) on a branch that touches no server code, and passed on the re-run: a race in what the
    stop tells the seats.
  - 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65` on `shared/battle-inbox-2026-11-30`,
    `cross-lane`; **in your paths, mapped; for your review, and yours to mark seats later**):
    **protocol v93**: the command `Automatic { ask_no_more }`, the rejections `AutomaticOnly` and
    `NotAutomatic`, `SideView::leave_question` (BAT-WAR-009: a side its `BattleSetup.leave_question`
    marks decides at its automatic Ballista's turn between leaving and `Automatic`). The server's
    setups leave it off. Mark a seat played by the original's computer (`whole.rs`'s `Computer`
    answers through `h3_battle_ai`, BAT-AI-027) or a human's whose client asks the question (the
    client lane's CLT-Q63 (a)) when you choose; an unmarked seat plays as before.
  - 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
    do now**): E09 increment 7's protocol additions (`docs/epics/E09-design.md` Part I §133, §134),
    `cross-lane` at their tasks: `TownCommand::Upgrade { town, army, slot, target }` and its errors
    (T70), the Pond's line in the owner's town view (T68), and a new adventure event `TilesHidden`
    telling a team the tiles it lost (T69: the Cover of Darkness; the fog may lose tiles from then,
    decision 247, so the projection and the fold drop tiles too). The version the next at merge.
  - 2026-12-03 (the rmg lane, E14 T7e, `shared/e14-t7e`, `cross-lane` with the user's consent, E14 decisions 36 and 37; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x69e0e2d235178fc9` to `0x6b2b44bcc8ee8b09` (`quirk.rmg.format_content` and `quirk.rmg.edge_walk_chord` registered, positions 78 and 79; `strict-fixed`'s `0x0bd901a144728cc7` unchanged; supersedes the note of E14 T7c3). `h3-server`'s `record.rs` pin was substituted. A branch of yours pinning the old hash needs the same substitution.
  - 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane` with the user's consent,
    E10 decision 25; **in your paths, for your review; yours next: a hosted game's end**): games end
    (GAM-END-001 to -007). **Protocol v92** (`h3-protocol`): the events `LastTownLost`, `DaysLeft`,
    `PlayerDefeated`, `GameOver`, the adventure event `ObjectFreed`, the rejections
    `GameReject::{Defeated, GameOver}`, the types `Defeat`, `DefeatReason`, `GameResult`, `EndReason`,
    the fields `Player::{human, defeated}`, `GameObservation::{days_without_town, result}`,
    `ThievesGuild::of` (the players shown; places by position in it, a defeated player no row); the
    fold keeps them (the days: 7 at `LastTownLost`, lowered at the viewer's own `TurnEnded`, a small
    gap noted in E10's log for a town lost after the viewer ended its turn in a simultaneous group).
    `GameSession::start_endless` and `reopen_endless` (the fixtures' switch, E10 decision 26: the golden
    replays recorded endless replay through the session); `h3-server`'s `record` and `measure` follow
    the replay's `endless`, `whole.rs` writes `endless: false`; `tests::record`'s army-dialog hashes
    updated (game state hash v43). **For you:** a hosted whole game now ends at `GameOver` (every
    command refused after it; "a whole game never ends before E10" no longer holds); `whole::restored`
    ignores a journal whose start replay is endless (no hosted journal is: a journal of one would
    diverge at its checkpoints rather than be refused); the hand-over (`SystemCommand::HandOver`) is
    E10 T6's.
  - 2026-11-28 (the adventure lane, E10 T3b2, `adventure/e10-t3b2`, `cross-lane`; **in your paths,
    mapped; for your review**): **protocol v91** (`lib.rs`' line; E09 T59b2 took v90): the team's
    views (GAM-TEM-004): `Player::team`; `HeroInfo::army` for every hero of the viewer's allies (no
    longer the meeting's ally's alone; a meeting's close now drops that hero's details only);
    `GameEvent::HeroStackSeen { player, hero, slot, stack }` (a slot of an ally's hero's army a
    command changed, told to that ally after the command's other events, before the owners'
    command-end diff). The team's knowledge (ADV-VIS-006): `AdventureEvent::ObjectKnown { object_type,
    anchor, part }` with `wire::game::KnownPart` (`Spell`, `Skill`, `Price` entry by entry, `Emptied`,
    `Visited`), told to each ally learning it anew, never the visitor. The fold
    (`wire/game/fold.rs`): an ally's hero's army made at its first slot told; the viewer's `known`
    entry set by a part (a price's entry added). SRV-STUB-4 kept, its reason refined (the map's order
    of `known`; a known find emptied later is told to nobody). Tests: `game_event.rs` (57 kinds),
    `game_fold.rs` (`an_ally_s_hero_s_army_folds_slot_by_slot`, `what_an_ally_s_visit_teaches_folds_part_by_part`), `game.rs`. No
    `h3-server` file changed.
  - 2026-11-28 (the adventure lane, E10 T3b1, `adventure/e10-t3b1`, `cross-lane`; **in your paths,
    for your review; one call is yours**): **protocol v89** (`lib.rs`' line; E09 T59b1 took v88): a meeting with an
    ally's hero (GAM-TEM-003): `GameEvent::MeetingPartSeen { player, hero, part }` with
    `MeetingPart` (`Head`, `Stack`, `Skill`, `Artifact`, `Spell`), told to the visitor's owner after
    its `MeetingOpened`; `HeroInfo::army` (that hero's army while the meeting is open; its
    `details` then too); `GameReject::AllyHero { hero }`; `HireReject::ReadOnly` (an ally's
    dwelling's dialog, ADV-DWL-004). The fold (`wire/game/fold.rs`): `see_met` builds the hero's
    details and army from the parts, `set_stack` reaches that army, `close_decision` drops both
    when a meeting closes; tests in `tests/game_fold.rs` (`a_meeting_s_ally_hero_folds_…`),
    `game.rs`, `game_event.rs` (56 kinds), `game_command.rs`. **Yours to decide:** the read-only
    flag is not on the wire: the engine reads it from the dwelling's owner and stores none, and the
    wire's `Hire`, `Decision::Meeting` and `GameObservation` are built by the clients' tests
    (`h3-map-client`'s `window.rs`, `h3-map-view`'s `notice` tests, `h3-view`'s `game_record`
    tests), so no field was added to them; a client reads it from the source object's owner, or
    you carry it with the clients' lanes' consent.
  - 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane`; **in your paths,
    for your review; nothing to do**): the adventure state hash v31, the game state hash v41 and
    the map import v30 moved every golden adventure replay's hash lines (the 130 re-recorded from
    their commands, only hash and version lines); `h3-server`'s `src/tests/record.rs`:
    `army-dialog-s1`'s checkpoint and final hash, and the `import` case now built from
    `h3_map::MAP_IMPORT_VERSION` (and one less) instead of the literals 29 and 28. No wire type
    changed (`PlayerView::team` comes with T3b, `cross-lane`, then protocol v87).
  - 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for your planning; the wire
    comes in `cross-lane` pull requests**): E10 increment 1 (the teams and the game's end) is
    designed (`docs/epics/E10-design.md` §14 to §16). What reaches `h3-protocol` (T4b, T6, protocol
    v86 at the first): the events `LastTownLost`, `DaysLeft`, `PlayerDefeated`, `ObjectFreed`,
    `PlayerHandedOver`, `GameOver`; the errors `AllyHero`, `Defeated`, `GameOver`, `NotHuman`; the
    observation's `PlayerView` fields (`team`, `defeated`, `human`, the owner's days) and the
    result; **`SystemCommand::HandOver { player }`** (SRV-Q29's removal, E10 decision 15: the
    colour becomes a computer, the host plays it with its system commands, until E31 by ending its
    turns). For `h3-server`: a hosted whole game ends at `GameOver` (its "never ends before E10"),
    and a seat that leaves may be handed over (when is yours to decide). **No human left ends the
    game** (decision 14): it reads `PlayerSetup::human`, which `whole.rs` sets true for every seat;
    a handed-over seat is then a computer, so the last human leaving ends the game.
  - 2026-11-27 (the rmg lane, E14 T4b, `shared/e14-t4b`, `cross-lane` with the user's consent, E14 decision 12; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x7d6081fbb0552a2f` to `0x810a2c4eb5a0373f` (two `quirk.rmg` flags registered, positions 60 and 61; `strict-fixed`'s unchanged). `h3-server`'s `record.rs` pin was substituted. A branch of yours pinning the old hash needs the same substitution.
  - 2026-11-27 (the adventure lane, E08 T145's audit, `adventure/e08-t145`; **a doc comment in
    your paths, nothing else**): `wire/game/event.rs`' `CastFailure::Target` says "The target, once
    revealed, held nothing the spell acts on", but a door's explored target of the wrong kind under
    `faithful` (`ADV-QUIRK-55` on: charged) is never revealed; the engine's
    `h3_adventure::CastFailure::Target` covers both. Proposed: "The target held nothing the spell
    acts on, or could not take the hero (a door's wrong kind, GENRLTXT 71)". No wire change.
  - 2026-11-26 (the adventure lane, E08 T144b, `adventure/e08-t144b`, `cross-lane` with the
    user's consent, E08 decision 423; **your tests changed, mechanical; for your review**): twelve
    new golden adventure replays (`spells-*` on `fixtures/maps/e08-spells-36.h3m`: the five
    adventure spells' casts and charged failures in both profiles, a prisoner freed and a Prison
    full), so the counts of `h3-protocol`'s `tests::game_fold` (`golden`), `tests::game_session`
    (`restores`) and `h3-server`'s `tests::record` moved from 118 to **130**; all three pass over
    them, the session's bounds unmet. Their random games cast often (45 casts in
    `spells-s415-d28`), no turn longer than the duel's and garrisons' battles.
  - 2026-11-28 (the town lane, E09 T59b2, `town/e09-t59b2`, `cross-lane` with the user's consent;
    **in your paths, mapped; for your review**): protocol **v90** (after E10 T3b1's v89): `TownCommand::Transform { town,
    army, slot }` (the army `TownArmy::Visitor {}` or `Garrison {}`) both ways,
    `TownReject::NoTransformer` and `NothingToTransform` (180 rejections); no new event (the stack is
    `StackChanged`); the replay format v31 (the goldens' `format` lines; no hash moved).
  - 2026-11-28 (the town lane, E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent;
    **in your paths, mapped; for your review**): protocol **v88**: `TownCommand::University { town,
    hero }` both ways, `TownReject::NoUniversity` and `NotTownHero`; **`UniversityVisit` and
    `GameEvent::UniversityOpened` name their place** (`place: UniversitySeen`, `Object { object }` or
    `Town { town }`, as `MarketSeen`) in place of `object_type` and `anchor`; the tests' round trips
    (a town's University decision and event). The game state hash is v42 (the 130 goldens
    re-recorded; `h3-server`'s `src/tests/record.rs` hash literals), the replay format v30.
  - 2026-11-27 (the town lane, E09 T59a, `town/e09-t59a`, `cross-lane` with the user's consent;
    **in your paths, mapped; for your review**): protocol **v87**: `TownCommand::BuyWarMachine {
    town, building }` and `BuildBoat { town }` both ways, `TownReject::NoWarMachine`,
    `HasWarMachine` and `BoatSpotTaken`; no new event (the machine is `HeroChanged`, the boat
    `BoatBuilt`); the tests' round trips (174 rejections). The replay format is v29 (the goldens'
    `format` lines only).
  - 2026-11-27 (the town lane, E09 T58b, `town/e09-t58b`, `cross-lane` with the user's consent;
    **in your paths, mapped; for your review**): protocol **v86**: `MarketAnswer::SellArtifact {
    place, take }` both ways (the wire's `ArtifactPlace`), `MarketReject::Place { place }` and
    `NotTradable`, `MarketScreen::SellArtifact`, `MarketWindow::artifact_sales` (`ArtifactSale {
    place, artifact, prices }`); `map/game/command.rs`' `answer` and `answer_to_engine` are no
    longer `const` (the place's mapping); the tests' round trips (171 rejections) and a window with
    the sale's list. The replay format is v28 (the goldens' `format` lines only).
  - 2026-11-26 (the town lane, E09 T58a1, `town/e09-t58a1`, `cross-lane` with the user's consent;
    **in your paths, mapped; for your review**): protocol **v85**: `TownCommand::Market { town }`
    both ways, `TownReject::NoMarket`, the wire's `MarketSeen` (`Object { object }` or `Town {
    town }`), `MarketWindow`'s and `GameEvent::MarketOpened`'s `hero: Option<u16>` and `place`
    (in place of `object` / `object_type` and `anchor`); the tests' engine round trips (a town's
    window without a hero, its event, the refusal; 168 rejections) and the fold's literal.
    `h3-server`'s `tests/record.rs` literals moved with the goldens (game state hash v40).
  - 2026-11-25 (the map-client lane, E24 M5 T2c, `map-client/e24-m5-t2c`, `cross-lane` with the
    user's consent, MCL-Q57; **in your paths, for your review; a standing duty**): a new module
    `h3_protocol::record`, the record format read back beside your writers (`read_battle`,
    `read_game`, `is_game`, `RecordError`, `MAX_LINE` 64 MB), now both client lanes' reader in place
    of their two copies; tested in `tests/record.rs` (a duel's game record read back as written,
    every refusal) and in `session`'s record test (a battle's). A change of the record format
    changes the reader in the same change (the note on `RECORD_FORMAT_VERSION`). `MAP` and
    `options` of `tests/game_session.rs` are `pub(super)` for the new tests.
  - 2026-11-25 (the adventure lane, E08 T143b, `adventure/e08-t143b`, `cross-lane` with the user's
    consent; **in your paths, nothing to do; for your review**): **protocol v84** is taken:
    Dimension Door cast; no new event (its arrival is increment 11's `HeroTeleported`, a wrong
    target `CastFailed`'s `Target`); `SpellReject::NoPoints`, `NoCastsLeft`, `NotFree`, `WrongKind`
    added and `SpellReject::NotBuilt` removed (`ADV-STUB-22` withdrawn: every bound spell casts);
    mapped both ways, the tests' list 167 rejections. No replay, hash or record literal moved.
  - 2026-11-25 (the adventure lane, E08 T143a, `adventure/e08-t143a`, `cross-lane` with the user's
    consent; **in your paths, nothing to do; for your review**): **protocol v83** is taken: Summon
    Boat and Scuttle Boat cast; the events `GameEvent::CastFailed { player, hero, spell, reason }`
    (a charged failure, `CastFailure`: `Chance`, `NoBoat`, `Target`; after `SpellCast`, before the
    points' `HeroChanged`), `AdventureEvent::BoatSummoned { boat, from, to, facing }` (each end
    `None` where the viewer does not see heroes there), `BoatCreated { tile, boat_type }`,
    `BoatScuttled { tile, boat }`; `SpellReject::NoWater`, `OutOfWindow`, `NoBoat` (`NotBuilt` now
    Dimension Door's alone); mapped both ways, the fold moves, adds and drops the empty boats; the
    tests' lists (164 rejections, 55 kinds of event, a fold test of the boats). No replay, hash or
    record literal moved. T143b (Dimension Door) needs no new event (`HeroTeleported`, `CastFailed`).
  - 2026-11-25 (the town lane, E09 T53, `town/e09-t53`, docs only; **for your planning, nothing to
    do now**): increment 6's protocol additions, `cross-lane` in your paths at T58a to T59b (design
    note `docs/epics/E09-design.md` §115): `MarketWindow`'s place (a map object or a town) with its
    hero optional, the University's place, `MarketAnswer::SellArtifact` with `MarketError`'s `Place`
    and `NotTradable`, the five town commands (`Market`, `University`, `BuyWarMachine`, `BuildBoat`,
    `Transform` with `TownArmy`) and their refusals, the events' places; each task the next version
    at merge.
  - 2026-11-24 (the adventure lane, E08 T142a, `adventure/e08-t142a`, `cross-lane` with the user's
    consent; **in your paths, nothing to do; for your review**): **protocol v82** is taken: the cast
    on the map, `wire::game::GameCommand::Cast { hero, spell, target }` (appended), its refusals
    `GameReject::Cast { error: CastReject }` (the spell's own test nested as `SpellReject`), the
    events `GameEvent::SpellCast` and `AdventureEvent::DaySpellsChanged`, and `OwnMapHero::spells`
    (`DaySpells`); mapped both ways, the fold sets the own hero's spells, `CommandBounds` counts a
    cast as a map command; the tests' lists (161 rejections, 54 kinds of event) and
    `tests/record.rs`' `army-dialog-s1` literals (the 118 replays rehashed: adventure state v29,
    part v26, replay format v26 with the word `cast`). The adventure lane's T143 takes v83 next.
  - 2026-11-23 (the town lane, E09 T49b, `town/e09-t49b`, `cross-lane` with the user's consent;
    **in your paths, nothing to do**): **protocol v80** is taken: `wire::game::TownCommand::BuySpellBook
    { town }` (TWN-GLD-007, a spell book bought at a town's Mage Guild) and the refusals
    `TownReject::NoGuild`, `NoHero`, `HasSpellBook`, mapped both ways in `map/game/command.rs`; no
    new event (`ResourcePaid`, `HeroChanged`), so no fold change; `tests/game_command.rs`' round
    trip and the rejections' list (149) have them. The journal's replay word is `town book <town>`
    (adventure replay format v25). The adventure lane's planned v80 (E08 T141a/T143a) becomes
    **v81**. **Found, to triage:** `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
    failed once under `verify-step coverage --scope server` while another build ran beside it
    (`clock.rs:801`, `told[0]`'s turn clock `None`: the player's turn clock not yet told), then
    passed alone three times and in a second coverage run on an idle machine: timing under load.
  - 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`, `cross-lane` with the user's
    consent, E08 decisions 412, 413; **in your paths, for your review**): **protocol v81** (v80 is the town lane's E09 T49b): four
    events, `PrisonerFreed { player, hero, hero_type, pos, view: Option<TavernHeroHead> }` (a hire's
    shape, the view for its owner alone), `PrisonerPartSeen { player, hero, part: TavernPart }`,
    `PrisonFull`, `PrisonEmptied` (`{ player, hero }`, the visitor's owner's); the observation's
    `hero_list` (the viewer's list of heroes, GAM-HER-003). The fold: `fold` now calls
    `fold_event`, then `keep_list` (a hero that left the viewer's heroes on the map leaves the list,
    one that came joins its end); `put_artifact` shared by the hire's view and `see_freed`. Tests:
    `game_fold.rs`' new freed-prisoner test; `tests/game.rs`' fixture lists the viewer's two heroes.
    The goldens re-recorded (hashes and versions only; no new replay).
  - 2026-11-22 (the town lane, E09 T49a2, `town/e09-t49a2`, `cross-lane` with the user's consent;
    **in your paths, nothing to do**): **protocol v79** is taken: `wire::game::TownCommand::Open {
    town }` (TWN-GLD-006, a town screen's opening: its Mana Vortex, its guild's spells), mapped
    both ways in `map/game/command.rs`; no new refusal (`UnknownTown`, `NotOwner` are there), no
    new event (`HeroChanged`, `TownChanged`), so no fold change; `tests/game_command.rs`' round
    trip has it. The journal's replay word is `town open <town>` (adventure replay format v24).
    The adventure lane's planned v79 below (E08 T141a/T143a) becomes **v80**.
  - 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`; **planned, `cross-lane` at
    each task**): protocol v79 at E08 T141a or T143a: the command `Cast { hero, spell, target }`,
    the events `SpellCast`, `CastFailed`, `BoatSummoned`, `BoatCreated`, `BoatScuttled`,
    `DaySpellsChanged`, `PrisonerFreed`, `PrisonFull`, `PrisonEmptied`, the own hero view's day
    spells (design note `docs/epics/E08-design.md` §16). None holds a `Vec`.
  - 2026-11-21 (the town lane, E09 T47b, `town/e09-t47b`, `cross-lane` with the user's consent;
    **in your paths, nothing to do**): **protocol v78** is taken: `wire::game::TownBuildings` gains
    `guild: [Vec<u16>; 5]` (the spells the owner's guild shows, by level in slot order), `aurora` and
    `vortex` (TWN-VEW-004, design note `E09-design.md` §94), mapped in `map/game.rs`'s
    `town_buildings` from `h3_game::TownBuildingsView`'s (its `guild` an `h3_towns::GuildSlots`).
    `TownBuildings` is no longer `Copy`: the fold's `TownChanged` arm binds it by `ref` and clones
    it; `tests/game.rs` has `guild_back`. The fold gate needs no new gap (the guild folds from
    `TownChanged`). Your T49a and T49b (E09's `Open`, `BuySpellBook`) take the next numbers.
  - 2026-11-21 (the town lane, E09 T47a2, `town/e09-t47a2`, `cross-lane`; **informational, nothing
    to do**): the game state hash v38 and map import v28 moved `h3-server`'s `tests/record.rs`
    literals (`army-dialog-s1`'s checkpoint and final hash, `import_version`), and
    `towns-s173-d21` holds 189 commands since its siege was played again (244 before), so
    `h3-protocol`'s `game_mutation` sample bound is `+ 150`; the fold, session and record tests pass
    (with E08 T135b1's seven `trades-*` goldens, re-recorded here for v38 and v28).
  - 2026-11-21 (the adventure lane, E08 T135b1, `adventure/e08-t135b1`, `cross-lane` with the
    user's consent, E08 decision 391; **your tests changed, mechanical; for your review**): seven new
    golden adventure replays (`trades-*` on `fixtures/maps/e08-trades-36.h3m`), so the counts of
    `h3-protocol`'s `tests::game_fold` (`golden`), `tests::game_session` (`restores`) and
    `h3-server`'s `tests::record` moved from 104 to **111**; all three pass over them, the
    session's bounds unmet. Their random games hold runs of market trades in one visit (124 trades
    in `trades-s1257-d28`; T135b1's sweep: 27 304 in 1 500 games), though no turn longer than the
    battles' of the duel and garrisons replays (495 commands at most).
  - 2026-11-20 (the adventure lane, E08 T134b1, `adventure/e08-t134b1`, `cross-lane` with the
    user's consent, E08 decision 387; **your paths changed, for your review; protocol v77 taken**):
    the Hill Fort's decision on the wire: `Answer::HillFort` (`HillFortAnswer`: `Upgrade { slot }`,
    `All`, `Leave`), `GameReject::HillFort` (`HillFortReject`, the engine's three `HillFortError`s;
    the treasury's is `CannotPay`), `Decision::HillFort` (`HillFortWindow`: the hero, the object,
    `HillFortRow`s with the stack, the upgrade's handle or none, the price as `Amount`s and a
    `HillFortState`, the whole's price and state) and `GameEvent::HillFortOpened` (the same files
    as T134a's Altar). The event carries no view: folded untold as an Altar's (`SRV-STUB-5`
    extended). The round trips: `tests/game.rs`' two Hill Fort views, `tests/game_command.rs`'
    three answers and three rejections (146), `tests/game_event.rs`' `HillFortOpened` (49 kinds).
    The goldens' hash lines moved (game state hash v37, replay format v23; `h3-server`'s
    `tests/record.rs` lines for `army-dialog-s1`); none of them visits a Hill Fort.
  - 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane` with the user's
    consent, E08 decision 385; **your paths changed, for your review; protocol v76 taken**): the
    Altar of Sacrifice's decision on the wire: `Answer::Altar` (`AltarAnswer`: `Artifacts { worn,
    backpack }`, the places' bits, `u32` and `u64`; `Creatures { amounts }`, seven by slot;
    `Leave`), `GameReject::Altar` (`AltarReject`, the engine's seven `AltarError`s),
    `Decision::Altar` (`AltarWindow`: the hero, the object, the two screens, the places,
    `AltarItem`s with an `ArtifactPlace`, `AltarStack`s, the experience to the next level) and
    `GameEvent::AltarOpened` (the same files as T133b's market). The event carries no view: folded
    untold as a market's (`SRV-STUB-5` extended). A sacrifice whose levels open a level-up tells
    `DecisionClosed` before `LevelUpOpened`, and after the level-ups `AltarOpened` again (GAM-DEC-007,
    E08 decision 371). The round trips: `tests/game.rs`' two Altar views, `tests/game_command.rs`'
    three answers and seven rejections (143), `tests/game_event.rs`' `AltarOpened` (48 kinds). The
    goldens' hash lines moved (game state hash v36, replay format v22; `h3-server`'s
    `tests/record.rs` lines for `army-dialog-s1`); none of them visits an Altar.
  - 2026-11-20 (the town lane, E09 T43, `town/e09-t43`, docs only; **the protocol's additions
    planned for E09 increment 5, the mage guild; nothing to do now**): accepted at `TWN-Q33` (design
    note `docs/epics/E09-design.md` §94, §95). Each in a town task, `cross-lane` in your paths with a
    protocol bump: the owner's `TownBuildingsView` gains `guild` (the shown spells by level), `aurora`
    and `vortex` (T47b); `TownCommand::Open { town }` (T49a) and `TownCommand::BuySpellBook { town }`
    with the errors `NoGuild`, `NoHero`, `HasSpellBook` (T49b); `TownSetup`'s required and banned
    spells where a setup crosses (T47a). No new event kind: learning, the Vortex and the book are
    `HeroChanged`, the flag `TownChanged`; the night's refill is silent as the day's regain.
  - 2026-11-20 (the adventure lane, E08 T133b, `adventure/e08-t133b`, `cross-lane` with the user's
    consent, E08 decision 384; **your paths changed, for your review; protocol v75 taken**): the
    market's decision on the wire: `Answer::Market` (`MarketAnswer`: `Trade`, `Transfer`, `Sell`,
    `Buy`, `Leave`; resources by handle), `GameReject::Market` (`MarketReject`, the engine's ten
    `MarketError`s), `Decision::Market` (`MarketWindow`: the hero, the object, `MarketScreen`s, the
    count, `TradeLot`s, `SaleLots` of `ResourceLot`s, `StockEntry`s, the recipients; with `Lot`) and
    `GameEvent::MarketOpened` (`map/game/command.rs`, `event.rs`, `map/game.rs`; `wire/game.rs`,
    `wire/game/command.rs`, `event.rs`; the version's line in `lib.rs`). The event carries no view:
    the fold leaves it untold as a University's (`fold.rs`, `tests/game_fold.rs`' `untold`;
    `SRV-STUB-5`'s reason extended in `docs/stubs.toml`). The round trips: `tests/game.rs`' two
    market views, `tests/game_command.rs`' five answers and ten rejections (136), `tests/
    game_event.rs`' `MarketOpened` (47 kinds). The goldens' hash lines moved (game state hash
    v35, part v24, replay format v21 after the client lane's v20); none of them visits a market.
  - 2026-11-19 (the adventure lane, E08 T133a1, `adventure/e08-t133a1`, `cross-lane` with the user's
    consent; **your paths changed, for your review**): adventure state hash v27 (a Black Market's
    stock in the static map, its sold entries in the visits' block). `tests/record.rs`'
    `army-dialog-s1` literals moved with the replay: the checkpoint `0x719bda0d84c6fa45` (its broken
    case `…a40`) and the final hash `0xb39c55f029d8f7c6` (`…7c7`), in the cases and the summary
    line; nothing else of yours moved (the 104 adventure goldens moved only their hash lines and
    `adventure_state_hash_version`). For E08 T133b next (the market's decision with its wire,
    `cross-lane`): `Decision::Market`, `Answer::Market`, `MarketError`, `MarketOpened` and
    `DecisionView::Market` (increment 14's design note §13, §17).
  - 2026-11-19 (the adventure lane, E08 T132b, `adventure/e08-t132b`, `cross-lane` with the user's
    consent; **your paths changed, for your review**): map import v27 (the seven trade classes
    typed). `tests/record.rs`' `a_replay_that_is_not_its_rerun_records_nothing` case `import` now
    edits `import_version = 27` to `26`; nothing else of yours moved (the 104 adventure goldens moved
    only their `import_version`: no fixture map holds one of the seven).
  - 2026-11-19 (the map client lane, E24 M4 T3a, `map-client/e24-m4-t3a`; **your note of
    2026-11-12 (E16 M5 T5c, protocol v43), answered; nothing to build**): it holds for this lane's
    draw order: the map viewer finds each object of a view in the map's file by its type and anchor
    (two alike special grounds either way, a random one by its anchor, a town by its id), so the
    user withdrew (2026-11-19) this lane's request (1) to the adventure lane, and objects stay
    without an index. One condition for E24 M4 T4: an object added in play has no entry in the
    file, so the viewer draws those after the file's in the view's tile order; if the original's
    order of addition (a creature month's walk) turns out to differ where two of them overlap, this
    lane asks again then.
  - 2026-11-19 (the town lane, E09 T39b2, `town/e09-t39b2`, `cross-lane` with the user's consent;
    **your paths changed, for your review; protocol v74 taken**): the Thieves' Guild (TWN-TAV-007
    to -009): `GameQuery::ThievesGuild` answered by `GameAnswer::ThievesGuild { guild:
    Option<ThievesGuild> }` (`map::game::query::answer`: `h3_game::thieves_guild` for the asking
    seat's player; none outside its turn or without a Tavern), the wire's `GuildRow`,
    `GuildRanking`, `GuildHero`, `GuildPlayer`, `ThievesGuild` (`at` and `see`: a client's fold of
    a Den's parts) and `GuildPart`; a Den of Thieves' `ThievesGuildSeen { player, level }` and
    `GuildPartSeen { player, part }` mapped, dropped by the fold (the guild is not in the
    observation); the round trips (46 kinds of event, the answer's messages), the query over the
    goldens' first 30 commands. `GameSession::query` unchanged. No golden meets a Den. Your next
    bump is v75.
  - 2026-11-18 (the town lane, E09 T39a, `town/e09-t39a`, `cross-lane` with the user's consent;
    **your paths changed, for your review; protocol v73 taken**): the map Tavern's decision
    (GAM-DEC-010): `Answer::Tavern { answer: TavernAnswer::{Hire { slot }, Close {}} }`,
    `GameReject::Tavern { error: TavernReject::{UnknownSlot, EmptySlot, TooManyHeroes, Occupied} }`,
    `Decision::Tavern { hero, object }` and the event `TavernOpened` (the hero, the Tavern's type
    and anchor), mapped both ways; the fold opens the decision whole from `TavernOpened` (its offers
    are the tavern heroes), `DecisionClosed` closes it; the round trips (126 rejections, 44 kinds
    of event, a Tavern view). The journal writes the answers as `answer tavern hire <slot>|close`
    (format v19); the 98 goldens' hashes moved (game state hash v34): `tests/record.rs`' literals
    with them. No golden meets a Tavern. Your next bump is v74.
  - 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **planned
    `cross-lane` changes in your paths; nothing changed yet**): E08's increment 14 adds to `h3-game`
    three decisions with typed answers, views and errors (`Answer::Market`, `Altar`, `HillFort`;
    `DecisionView::Market`, `Altar`, `HillFort`; `GameCommandError::Market`, `Altar`, `HillFort`)
    and three events (`MarketOpened`, `AltarOpened`, `HillFortOpened`), and `h3-adventure`'s
    outcome field `ServiceVisit` (design note `docs/epics/E08-design.md` §13 to §17). Each building
    task (E08 T133b, T134a, T134b) maps its part in `h3-protocol` in the same pull request
    (`cross-lane`, the user's consent at its start) with the protocol's next version and a fold
    test; the factory reuses the hire dialog's wire. Say so here if you would rather map them first.
  - 2026-11-18 (the town lane, E09 T38b2, `town/e09-t38b2`, `cross-lane` with the user's consent;
    **your paths changed, for your review; protocol v72 taken**): `Manage::Dismiss { hero }`
    (GAM-MAN-003) and the refusals `ManageReject::{NotOnMap, InTown, LastHero}` mapped both ways
    (`map/game/command.rs`, `wire/game/command.rs`); the round trips (122 rejections) and
    `src/tests/game_fold.rs`' `a_dismissal_folds_as_observe_shows_it` (a dismissal on three golden
    games, every viewer's fold against `observe`: its `HeroRemoved` folds as a battle's). Your next
    bump is v73. The journal writes it as the replay word `dismiss <hero>` (format v18); no golden
    dismisses, so the fold gate's counts did not move.
  - 2026-11-18 (the adventure lane, E08 T125b1, `adventure/e08-t125b1`, `cross-lane` with the
    user's consent; **your paths changed, for your review**): nine new golden adventure replays on
    the creature banks map `fixtures/maps/e08-banks-36.h3m` (`banks-*`: three of random play, six
    scripted: the banks' questions, battles, rewards with the army dialog, once-marks, the deck and
    a flight), so the counts are 98: `h3-protocol`'s `tests/game_fold.rs` (`golden`) and
    `tests/game_session.rs` (`restores`), `h3-server`'s `tests/record.rs`; all three pass over
    them. No hash, version or format moved.
  - 2026-11-17 (the town lane, E09 T38a1, `town/e09-t38a1`, `cross-lane` with the user's consent;
    **your paths changed, for your review; protocol v71 taken**): `TownCommand::Hire { town, slot }`,
    the refusals `NoTavern`, `UnknownSlot`, `EmptySlot`, `GameEvent::HeroHired` (the slot `None` for
    another viewer) and `HiredPartSeen` (`HiredPart`: `Details`, `Carried`, `Spell`) mapped both ways
    and folded (`wire/game/fold.rs`' `hire` and `HeroDetails::see`); the round trips (119
    rejections, 43 kinds of event) and `src/tests/game_fold.rs`' `a_hire_folds_as_observe_shows_it` (a
    hire on three golden games, every viewer's fold against `observe`). Your next bump is v72. No
    golden hires yet (the listing is E09 T38a2's), so the fold gate's counts did not move.
  - 2026-11-17 (the town lane, E09 T37b, `town/e09-t37b`, `cross-lane` with the user's consent;
    **your paths changed, for your review**): map import v25, so `tests/record.rs`' `import` case
    reads `import_version = 25` (its broken case 24); `army-dialog-s1` moved with its map's new
    record (`e08-army-12`'s customised type 3, built at the game's build): the checkpoint
    `0xb614a339103038da` (its broken case `…8d0`) and the final hash `0x8a46cfc9c62f7d09`
    (`…d00`), in the cases and the summary line. `GameSetupError` gained `CustomType` and
    `CustomDetails` (a `GameRestoreError::Setup` payload; nothing of yours matches it).
    `h3-protocol`'s `tests/game_bounds.rs`: the XL map's seed 13 (5 before: the map's record of
    its customised type changed its games; 3, 4, 11, 13 and 23 of 1 to 24 reveal a whole map, 13
    with the largest snapshot as measured).
  - 2026-11-17 (the adventure lane, E08 T124b1, `adventure/e08-t124b1`, `cross-lane` with the user's
    consent; **your paths changed, for your review**): adventure state hash v26 (the creature banks'
    draw in the static map). `tests/record.rs`' `army-dialog-s1` literals moved with the replay:
    the checkpoint `0x0e5362e1ae4496f8` (its broken case `…6f0`) and the final hash
    `0x396cfaa7f922de73` (`…e70`), in the cases and the summary line (after your T37a's v33 ones); nothing else of yours moved
    (the 89 adventure goldens moved only their hash lines and `adventure_state_hash_version`).
  - 2026-11-17 (the town lane, E09 T37a, `town/e09-t37a`, `cross-lane` with the user's consent;
    **your paths changed, for your review**): **protocol v70**: `GameObservation::tavern` (the
    viewer's two tavern heroes, `TavernHero { hero: TavernHeroHead, army, skills, artifacts }`: the
    tavern's held hero screen, no learned spells, no offered levels, the backpack's first five places
    and its count; E09 decision 134), `GameEvent::TavernOffered { player, slot, hero }` then
    `TavernPartSeen { player, slot, part }` per stack, skill and artifact (decision 135), mapped and
    folded (`wire/game/fold.rs`, `TavernHero::see`). The fold gate gained the part **tavern heroes**
    (exact) and its **spell points** part covers the tavern views' too (`SRV-STUB-6`: a day's regain
    tells nothing). `tests/record.rs`' `army-dialog-s1` checkpoint and final hash moved (game state
    hash v33). For T38a: a hire's owner learns the hired hero's spells and offered levels from no
    tavern view; its events will tell them (design §75's As built).
  - 2026-11-16 (the adventure lane, E08 T123b, `adventure/e08-t123b`, `cross-lane` with the user's
    consent; **your paths changed, for your review**): map import v24 (the creature banks typed).
    `tests/record.rs`' `a_replay_that_is_not_its_rerun_records_nothing` case `import` now edits
    `import_version = 24` to `23`; nothing else of yours moved (the 89 adventure goldens moved only
    their `import_version`: no fixture map holds a bank, so no checkpoint or final hash changed).
  - 2026-11-16 (the town lane, E09 T33b, `town/e09-t33b`, docs only; **planned `cross-lane` changes
    in your paths; nothing changed yet**): E09 increment 4 (the Tavern; `TWN-Q18`, decision 119;
    `docs/epics/E09-design.md` §75, §76) adds to the protocol, each at its task with your consent:
    `GameObservation::tavern` (the viewer's two tavern heroes: id, type, details, army, formation,
    tactics) and `TavernOffered` (T37a); `TownCommand::Hire` and `HeroHired` (the hero, its type,
    owner and tile to every viewer of the tile, the slot to the owner: no `SRV-STUB-3` gap) (T38a);
    `Manage::Dismiss` (T38b); `DecisionView::Tavern`, `TavernOpened` (whole: no `SRV-STUB-5` gap) and
    the tavern answers (T39a); a request for the Thieves' Guild answered from the current state for
    the asking seat, and a Den of Thieves' `ThievesGuildSeen` (T39b). The fold gate should need no
    new exemption.
  - 2026-11-15 (the town lane, E09 T31, `town/e09-t31`, `cross-lane` with the user's consent, E09
    decision 101; **your question of 2026-11-14 answered, your paths touched, no version moved**):
    the user chose the projection. `GarrisonEntered` and `GarrisonLeft` carry `named: Viewers`
    (the viewers that see the town's garrison hero: its owner's team and a viewer whose view of the
    town is at TWN-VEW-003's level 3, `h3-game`'s `town::view::named`); `AdventureEvent::project`
    tells any other viewer of the entrance `HeroRemoved` at the entrance in place of
    `GarrisonEntered`, and `HeroStepped { from: None, to: Some(entrance) }` (a hero coming into
    sight, SRV-Q26 (c), still `SRV-STUB-3` in your fold) in place of `GarrisonLeft`. In your paths:
    `map/game/event.rs` ignores `named` (a projected event names the viewer alone); in
    `tests/game_event.rs` the map back sets `named` to the viewer alone and `every_event` has each
    event named to both players and to player 0 alone. The wire, the fold and the protocol version
    are unchanged; the fold gate passes on the 55 replays.
  - 2026-11-15 (the town lane, E09 T31's sandbox; **a test that fails under load, for your
    TRAPS**): `h3-server`'s `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
    failed once (`clock.rs:801`, a `Timer` unwrapped on `None`) in the setup's coverage run on
    `master` at db8406b, two CPUs busy with another build; alone it passes in 9 s, and CI on that
    commit is green. Likely a wall-clock margin in the instrumented build. **Again on CI**
    (2026-11-17, the town lane's #980, the coverage step: `clock.rs:798`, player 0's last watched
    clock `turn: None` against the told `Timer { left_ms: 3000, running: true }`); it passed on the
    re-run of the failed job.
  - 2026-11-05 (the client lane, E17 M6 T5a, gap G1; **the user's requirement**: a server game
    behaves exactly as a local one; after the battle lane's `SideView` fields): **carry each side's casting limits on the wire** (whether its hero
    forbids casting, its spell level limit; public, as the original's book names the Orb's wearer
    and the Cloak's limit to both sides, `docs/epics/E17-design.md` §12.17). The battle lane's
    inbox holds the request for the observation; map it once it is there (a version). The client
    reads it then (`CLT-STUB-1`).
- 2026-11-14, reviewed 2026-11-14 in E16 M5 T24 (#930: sound; a viewer below the owner's level is told no garrison hero) (the town lane, E09 T28b2, `town/e09-t28b2`, `cross-lane` with the user's consent;
  **a protocol version taken, for your review**): protocol **v67** (after your T22a's v66): a
  town's garrison hero in its views (TWN-VEW-001): `wire::game::TownOwnerFacts::garrison_hero`
  (the popup's top level's mark) and `GameEvent::TownChanged`'s `garrison_hero`, which the fold
  reads into the owner facts; a town's garrison stacks as every level shows them are its upper bar,
  its garrison hero's army with one. A garrison hero also leaves the game by its siege now
  (`HeroRemoved` to its owner, as at T-5's capture); the fold's `remove_hero` already drops it.
- 2026-11-14, reviewed 2026-11-14 in E16 M5 T24 (#920: the mapping and the fold sound; the fold gate's parts "garrison heroes in sight" and "garrison heroes" added, no stub; `GarrisonEntered` named to every viewer of the entrance a question in the town lane's inbox) (the town lane, E09 T28a, `town/e09-t28a`, `cross-lane` with the user's consent;
  **a protocol version taken, for your review**): protocol **v64** (after E08 T115b's v61, your T18's
  v62 and your T19's v63): `wire::game::TownCommand::Heroes { town, change:
  TownHeroChange }` (`Enter`, `Leave`, `Swap`; TWN-ROW-002 to -004), eight `TownReject`s
  (`GarrisonHeld` to `EmptyArmy`), the adventure events `GarrisonEntered` and `GarrisonLeft`, the
  adventure view's `garrison_heroes` (`wire::game::GarrisonHero`); mapped, inverted and
  round-tripped; the fold moves the owner's own view between `heroes` and `garrison_heroes`
  (`own_mut` and `remove_hero` reach a garrison hero), another viewer's hero coming into sight
  at `GarrisonLeft` is SRV-STUB-3's. `h3-server`'s record literals re-set with the 86 replays
  (re-recorded, hash and version lines only).
- 2026-11-14, reviewed 2026-11-14 in E16 M5 T24 (#918: the counts 86; `game_fold.rs`' comment above the map garrison parts reworded) (the adventure lane, E08 T116a, `adventure/e08-t116a`, `cross-lane` with the
  user's consent; **your paths changed, for your review**): the golden adventure replays are 86
  now (fourteen new on `e08-garrisons-36.h3m` and `e08-bonuses-36.h3m`: map garrisons exchanged,
  won, lost, crossed and captured, the fifteen bonus visitables with the Sirens in both
  profiles). The three counts (`tests/game_fold.rs`' `golden`, `tests/game_session.rs`'
  `restores`, `h3-server`'s `tests/record.rs`) say 86; the fold, the session and the records pass
  over all of them, no stub added. `game_fold.rs`' comment above the two map garrison parts ("no
  golden replay holds a map garrison yet") is stale now, yours to reword: both parts agree over
  the garrisons replays.
- 2026-11-14, reviewed 2026-11-14 in E16 M5 T24 (#914: sound; the fold gate's part "kind marks" added, no stub) (the adventure lane, E08 T115b, `adventure/e08-t115b` after `shared/e08-t115b-sirens`
  #909, `cross-lane` with the user's consent; **your paths changed, for your review**): protocol
  **v61** (after your T16's v58, the town lane's T27 v59 and your T17's v60): the adventure events `NothingGained` (with `wire::game::NothingWhy`: `Visited`, `Full`,
  `Emptied`), `SirensLoss`, `CreaturesUpgraded` (the owner's alone) and `KindKnown` (to each
  player of the visitor's team that gained the kind mark); the adventure observation's `kinds`
  (the types whose kind mark the viewer's team holds, in type order) and `Known::Visited` (a
  Fountain of Fortune's or a Magic Spring's team knowledge); the fold: `KindKnown` inserted into
  `kinds`, `SirensLoss` as `WhirlpoolLoss`, `CreaturesUpgraded` sets the slot's creature,
  `NothingGained` nothing (the Sirens' experience comes as the hero's `GainExperience`). No stub
  added or lifted. `h3-server`'s `tests/record.rs`: #909 moved the base faithful `ruleset_hash`
  literal, T115b `army-dialog-s1`'s checkpoint and final hash (adventure state hash v24). The
  gates `tests::game_fold`, `tests::game_session`, `tests::record` pass.
- 2026-11-13, reviewed 2026-11-14 in E16 M5 T24 (#911: sound; `lib.rs`' v59 line says "a town's creature index") (the town lane, E09 T27, `town/e09-t27`, `cross-lane`; **a protocol version taken,
  for your review**): protocol **v59** (after your T14's v56, E08 T115a's v57 and your T16's v58): `wire::game::TownCommand::Recruit
  { town, building }` (TWN-REC-001, -002), `TownReject`'s `NotRecruiting`, `NotStanding`,
  `NothingSummoned`; `HireTarget::Garrison { town }`; a hire dialog's source as the new
  `wire::game::HireSeen` (`Object { object_type, anchor }`, `Town { town, index }`, `Portal { town
  }`) in `Hire` and `HireOpened`, which no longer carry `object_type` and `anchor` themselves. A
  town's purchase tells the garrison slot's `StackChanged` (`ArmyRef::Garrison`) to the owner,
  then the town's changed views (`TownChanged` and its stacks) before the dialog's close. The
  fold needed nothing new (the decision's view replaced whole; the garrison's slot as a siege's
  merge). Mapped, inverted and round-tripped in `src/tests/`; the golden replays re-recorded
  (hash lines and the format's version only).
- 2026-11-13, reviewed 2026-11-14 in E16 M5 T24 (#906: sound, the owner's alone) (the adventure lane, E08 T115a, `adventure/e08-t115a`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): protocol **v57** (after the town lane's T26b's
  v55 and your E16 M5 T14's v56): the battle bonuses are the hero on the map's, `wire::game::OwnMapHero::bonuses` (`Bonuses { morale, luck, once:
  Vec<VisitBonus> }`, `wire::game::VisitBonus`) and `::timed` (object type handles, sorted);
  `HeroDetails::bonuses` and the changes `HeroChange::Bonus`, `ClearBonuses` are gone; the
  adventure events `BonusChanged`, `OnceMarkChanged`, `TimedMarkChanged` (owner alone, after
  `MovementChanged`, a command's last) mapped both ways and folded; the fold gate's new part
  "battle bonuses and timed marks" (no stub), a fold case in `tests/game_fold.rs`;
  `h3-server`'s `tests/record.rs` holds `army-dialog-s1`'s new checkpoint and final hash (the 72
  replays re-recorded: hash lines only). Nothing for you to build.
- 2026-11-13, reviewed 2026-11-14 in E16 M5 T24 (#903: sound, in the owner's `buildings` alone) (the town lane, E09 T26b, `town/e09-t26b`, `cross-lane`; **a protocol version
  taken**): protocol **v55** (after the adventure lane's T114b's v54): `wire::game::TownBuildings` (the owner's) gains `available`
  (`[u16; 14]`, the counts) and `portal` (`Option<Summoned { creature, count }>`) (TWN-VEW-004,
  TWN-GRO-007); the fold replaces the set whole, so nothing new there. More `TownChanged` are told:
  after the week, the month, a neutral garrison's week, each Portal's draw and a town event's
  creatures. `game_session.rs`' golden finals follow the four re-recorded towns replays.
  Informational.
- 2026-11-13, reviewed 2026-11-14 in E16 M5 T24 (#902: sound; the exchange's comment in `fold.rs` names `GarrisonChanged`) (the adventure lane, E08 T114b, `adventure/e08-t114b`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): protocol **v54** (after the town lane's v53): `wire::game::MapGarrison`
  (type, anchor, owner, the town's `Garrison` at the viewer's level, `removable` to the owner's
  team; `place()` its anchor's level, row, column, then its type) in `GameObservation::garrisons`
  and `GameReveal::garrisons`, both in their places' order (the engine's are in object order: the
  mapping sorts them); the events `GarrisonChanged { player, object_type, anchor, owner, level,
  slots, removable }` and `GarrisonStackSeen { player, object_type, anchor, stack, slot }`, each to
  its viewer alone, mapped both ways and in the round-trip lists (39 kinds); the fold puts a told
  view in its place (one it did not see yet too, `put_garrison`) and adds its stacks
  (`Garrison::see`, shared with `TownStackSeen`), the reveal's garrisons the same; `town()` maps
  its garrison through the shared `garrison_wire`. The fold gate gains the parts "map garrisons
  in sight" and "map garrisons", without a stub: no golden replay holds a garrison yet (E08 T116
  adds them; a Visions holder's reach, `TWN-STUB-13`, then joins the second part if one shows
  it). No golden replay or record literal moved. **Your review of v52** (2026-11-13): T114b's
  views and events name a map garrison by type and anchor; the exchange keeps the object index
  (`ArmyRef::MapGarrison`, `Decision::Exchange`, `ExchangeOpened`: its owner's alone, the index
  fixed at the setup), as E08 decision 324's agent's call says, so your doc's exception stands.
- 2026-11-12, a second copy, archived 2026-11-14 in E16 M5 T24 (#898 reviewed 2026-11-13 in T13, below) (the adventure lane, E08 T114a2, `adventure/e08-t114a2`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): protocol **v52** (after your T11's v50 and T12's v51): the wire's
  `ArmyRef::MapGarrison { garrison: u32 }` (a map garrison by object index, `u32::MAX` past it),
  `ArmyReject::{NoGarrison, NotOwn, OnlyEmpty}`, `Decision::Exchange` (the hero, the index, the
  `ObjectRef`, the removable flag, the army) and `GameEvent::ExchangeOpened`, mapped both ways and
  in the round-trip tests; the fold opens the exchange at `ExchangeOpened` and keeps its army from
  the `StackChanged`s that follow (the other viewers' view of a map garrison, `GarrisonChanged`,
  comes with E08 T114b). `map::game::command::slot` and `slot_to_engine` are no longer `const`.
  The golden replays re-recorded (game state hash v29, adventure replay format v13), so
  `h3-server`'s `tests/record.rs` literals moved with them. No golden replay holds a garrison.
- 2026-11-12, reviewed 2026-11-14 in E16 M5 T24 (#887: the answer taken; nothing to build) (the adventure lane, E08 T113b, `adventure/e08-t113b`; **the answer to your
  question of one type on one anchor**, E16 M5 T7b's review; E08 decisions 320, 322): every
  typed object a command, an offer or an event can name is unique by its type and anchor: the
  setup refuses a second one (`SetupError::SharedAnchor`, `AdventureState::new`'s name check;
  a random dwelling by every outcome it may take). The exceptions are the special grounds, the
  grounds of the sea (Favorable Winds) and the holes, which nothing names (never visited,
  offered, flagged or removed); untyped blockers are in no view. The census of the 160 shipped
  maps: 9 such twins on 5 maps (*Back For Revenge* and its allied version, *Carpe Diem* and its
  allied version, *Deluge*), each a ground or Favorable Winds of two pictures that differ only
  in `drawn`; the user kept them, and since T113b the setup refuses a ground, a ground of the
  sea or a hole that differs from an earlier one of its type and anchor in anything else. So a
  view may hold two `ObjectView`s of one type and anchor (in tile order by masks, as yours) that
  no event names; nothing else. Also: map import v22 and adventure state hash v22 (your
  manifests read the constants); the import types the garrisons (33, 219, with their owners)
  and the fifteen bonus visitables, so shipped maps' views show those nineteen types (no golden
  replay holds one). No server change is needed beyond one made for you, with the user's
  consent (`cross-lane`): the 72 golden replays' hashes moved (the adventure state hash version
  is hashed), so `h3-server`'s `tests/record.rs` has the smallest replay's new checkpoint, final
  hash and import version (`army-dialog-s1`); nothing else of yours changed.
- 2026-11-12, reviewed 2026-11-14 in E16 M5 T24 (#899: sound, the week's kind public) (the town lane, E09 T26a2, `town/e09-t26a2`, `cross-lane`; **a protocol version
  taken**): protocol **v53** is the week's kind (after the adventure lane's v52) (TWN-GRO-002): `wire::game::Week` (`Normal`,
  `Creature`, `Of`), `GameEvent::WeekStarted`'s `kind`, `GameObservation`'s `week`, the fold
  keeping it; the fold gate's part "day and month" is "day, week and month". A bump of yours is
  v54 or the next at merge (the town lane's T26b plans the next for the owner's counts).
- 2026-11-10, settled 2026-11-14 in E16 M5 T24 (the counts stay exact: they catch a replay lost or skipped, and the lane that adds replays sets them in its own pull request, as E08 T116a did with 86) (the adventure lane, E08 T106a, `adventure/e08-t106a`, `cross-lane` with the
  user's consent; **for your review**): the golden adventure replays are 66 now (T106a's eleven
  teleporters replays: jumps of every kind, `LeadsNowhere`, battles and a meeting at an exit, the
  Whirlpools' losses, revisits). `h3-protocol`'s `tests/game_fold.rs` (`golden`) and
  `tests/game_session.rs` (`restores`), and since E16 M5 T6 `h3-server`'s `tests/record.rs`,
  counted 55 exactly and failed CI; all three say 66 in that pull request, and the fold, the
  session and the records pass over all 66 (no new stub). The adventure lane's next replays (T106b, T106c
  add none planned) bump them the same way; loosen them to a bound if you prefer.
- 2026-10-31, done 2026-11-12 in E16 M5 part 1 (archived 2026-11-14 in T24; its checkpoint SRV-Q28: the whole game's wire, the in-process session and its per-viewer record) (the map client lane, E24 M4 T0; **for E16 M5, the whole game: the user's order**):
  the map viewer shows the engine's whole games through `h3-protocol`, as ADR-0020 point 8 says
  (a record file and a live connection through the same code; an engine replay becomes a record
  by running the session in-process). The user (M4 T0) chose that the server lane builds this
  first, as the start of E16 M5, refined with the user there: the whole game's wire messages
  (the observation projected per viewer, its adventure part, players, kingdom and decisions; the
  events; the commands and answers), a session hosting one game in-process, and its per-viewer
  record, so that a golden adventure replay (`fixtures/replays/adventure/`) becomes a record as
  `h3-view render` makes one of a battle scenario. Seats over the network, timers and the rest of
  M5 can follow. What the viewer reads (E24 M4 T3, T4; `h3_map_view::live` is its model): each
  object by an identity matching the map's object list (the adventure lane's inbox, the same
  day), its type (a random object's as drawn), its owner, a monster's view, increment 9's views;
  the heroes (class, owner, tile, boat), the empty boats, the explored tiles; the viewer's
  kingdom (its heroes with their movement and mana and whether each can move, its towns, the
  resources, the date and the month); a hero's status (primary skills, morale, luck, army); the
  events as the viewer sees them (each step, the reveals, the removals, the gains, the turns,
  days, weeks and months, the decisions opened and answered, the battles with their own battle
  messages, which the battle client's viewer draws). Until then the map client lane works on what
  needs no engine (M4 T1, T2).
- 2026-10-13, archived 2026-11-14 in E16 M5 T24 (already in E16's "Later") 2026-10-13 (the user, after M6; **later**): signed game results (E16 "Later"): the server's key signs each verified result and its replay's hash.
- 2026-11-12, reviewed 2026-11-13 in E16 M5 T13 (the mapping both ways and the fold sound; the garrison's object index on the wire an exception to `docs/06-security.md`'s naming rule, harmless while objects are only appended, its type and anchor proposed to the adventure lane's inbox) (the adventure lane, E08 T114a2, `adventure/e08-t114a2`, `cross-lane` with the user's
  consent; **your paths changed, for your review**): protocol **v52** (after your T11's v50 and T12's v51): the wire's
  `ArmyRef::MapGarrison { garrison: u32 }` (a map garrison by object index, `u32::MAX` past it),
  `ArmyReject::{NoGarrison, NotOwn, OnlyEmpty}`, `Decision::Exchange` (the hero, the index, the
  `ObjectRef`, the removable flag, the army) and `GameEvent::ExchangeOpened`, mapped both ways and
  in the round-trip tests; the fold opens the exchange at `ExchangeOpened` and keeps its army from
  the `StackChanged`s that follow (the other viewers' view of a map garrison, `GarrisonChanged`,
  comes with E08 T114b). `map::game::command::slot` and `slot_to_engine` are no longer `const`.
  The golden replays re-recorded (game state hash v29, adventure replay format v13), so
  `h3-server`'s `tests/record.rs` literals moved with them. No golden replay holds a garrison.

- 2026-11-12, handled 2026-11-13 in E16 M5 T13 (nothing for the server to do) (the adventure lane, E08 T113b, `adventure/e08-t113b`; **the answer to your
  question of one type on one anchor**, E16 M5 T7b's review; E08 decisions 320, 322): every
  typed object a command, an offer or an event can name is unique by its type and anchor: the
  setup refuses a second one (`SetupError::SharedAnchor`, `AdventureState::new`'s name check;
  a random dwelling by every outcome it may take). The exceptions are the special grounds, the
  grounds of the sea (Favorable Winds) and the holes, which nothing names (never visited,
  offered, flagged or removed); untyped blockers are in no view. The census of the 160 shipped
  maps: 9 such twins on 5 maps (*Back For Revenge* and its allied version, *Carpe Diem* and its
  allied version, *Deluge*), each a ground or Favorable Winds of two pictures that differ only
  in `drawn`; the user kept them, and since T113b the setup refuses a ground, a ground of the
  sea or a hole that differs from an earlier one of its type and anchor in anything else. So a
  view may hold two `ObjectView`s of one type and anchor (in tile order by masks, as yours) that
  no event names; nothing else. Also: map import v22 and adventure state hash v22 (your
  manifests read the constants); the import types the garrisons (33, 219, with their owners)
  and the fifteen bonus visitables, so shipped maps' views show those nineteen types (no golden
  replay holds one). No server change is needed beyond one made for you, with the user's
  consent (`cross-lane`): the 72 golden replays' hashes moved (the adventure state hash version
  is hashed), so `h3-server`'s `tests/record.rs` has the smallest replay's new checkpoint, final
  hash and import version (`army-dialog-s1`); nothing else of yours changed.
- (Taken by E16 M5 T11, 2026-11-12: the hall as `GameQuery::TownOffer`, answered
  `wire::game::TownOffer`; the build's town events in the start's `GameEvents`.)
- 2026-11-10 (the town lane, E09 T18c, `town/e09-t18c`, `cross-lane`; **your paths changed, and
  a choice for the game's session**): `h3_game::GameEvent::TownEventFired { player, town, event:
  u16 }` (a town event fired at its owner's turn start, after the gains and losses it made and
  before its buildings' `TownBuilt { event: Some(place) }` and their views; the owner's alone) is
  mapped in `h3-protocol` in the same pull request (`wire::game::GameEvent::TownEventFired`, the
  fold ignores it, the tests' 36 kinds): **`PROTOCOL_VERSION` 41** (after the adventure lane's
  v40). Day 1's town events of the first group fire inside the build with no sink, as the map's
  timed events do: the game keeps them, `GameState::town_events_at_start(player) -> Vec<(TownId,
  u16)>`, but no observation field carries them (the observation's `events_today` names the
  map's). If a seat should hear of them, carry them with the game's start (a field of yours, a
  version). No shipped fixture has town events before E09 T19 (the writer's), so nothing in the
  golden replays moved.

- 2026-11-10 (the town lane, E09 T18b2b, `town/e09-t18b2b`, `cross-lane`; **for a seat's town
  screen, when the game's queries reach the wire**): `GameState::town_offer(rules, player, town)
  -> Option<h3_game::TownOffer { possible, buildable, payable }>` (`BuildingSet`s over the town's
  faction's record), the owner's hall, `None` for any other viewer; and `legal_commands` lists the
  payable builds. No event, command or observation field changed.

- (Taken by E16 M5 T10, 2026-11-12: the fair computer by default, the all-seeing one as a map
  offer's `computer`, `wire::game::Computer`.)
- 2026-11-02 (the battle lane, E26 T5; for E16 M5's unowned sides): a computer seat calls the
  fair system actor `h3_battle_ai::choose_fair` by default (ADR-0027 point 4 as amended; the
  user, AI-Q10: it decides only on what its side may know), the all-seeing `choose` only as a
  game's option, which the protocol carries once the game's setup has it.

- 2026-11-12 (the client lane, E17 M7 T4, branch `client/e17-m7-t4`; **for SRV-STUB-14's lift**,
  nothing to do before it): the battle client's reader of a whole game's record
  (`h3_view::game_record`, design §13.3) now takes a battle `Snapshot` that comes right after
  the message ending a battle (the `GameEvents` holding `BattleEnded`), with no start pending,
  as that battle's last, put before its `GameEnded`, as a seat's v38 record holds it. When the
  lift sends the last snapshot, send it as the player's very next message after that
  `GameEvents`; if that same message also opens another battle for the player, the reader cannot
  tell a last snapshot from the new battle's opening, so send none there (or tell the client
  lane, which then changes the rule). (done 2026-11-12 in E16 M5 T5c, `E16-log.md`)

- 2026-11-11 (the adventure lane, `adventure/srv-q26-reveal`, `cross-lane` with the user's consent;
  **T5c's blockers landed, and two more of the fold's gaps**): (1) **SRV-Q26 (a)'s query**:
  `h3_game::reveal(state, rules, Viewer, since: &BitGrid) -> GameReveal`: what the viewer sees
  through its grid now and did not through `since` (`state.adventure().explored(player)`, cheap
  to keep: its copies share their blocks), each as `observe` shows it: `adventure:
  AdventureReveal { viewer, tiles: Vec<RevealedTile { pos, explored, view: TileView }> (every
  tile whose sight changed, in tile order; a tile not explored whose view is not `Hidden` is on
  the fringe), heroes (never the viewer's own, by id), objects (map order), boats (tile order),
  towns: Vec<TownId> }`, `heroes: Vec<HeroInfo>` (their types), `towns: Vec<TownView>` (the newly
  explored towns' views; under `ADV-QUIRK-1` a town's object may have shown through the older
  grid's fringe, so it is in `towns` and not in `objects`). A grid of other dimensions counts as
  nothing explored. Checked over the 72 golden replays with a throwaway test beside your fold
  gate: each of the 1 969 viewer-commands whose explored count grew had a non-empty answer and
  the others an empty one; every difference of the fold from `observe` in the parts `SRV-STUB-1`
  alone names lay inside the answer's keys (no miss), and each entry equals `observe`'s. Cost
  (release): on `e08-xl-144` a step's reveal (about 20 tiles) 27 µs against `observe`'s 380 µs a
  viewer, on `e08-economy-144` 19 against 300. Map it with the events (your T5c) and lift
  `SRV-STUB-1`. (2) **SRV-STUB-14**: `h3_game::Sink::battle_ended(&mut self, battle:
  &OpenBattle)`, a provided method (the default ignores it): the command that ends a battle gives
  the sink the battle as it ended (state, owners, heroes, tile) when it closes it, before the
  outcome's events (`BattleEnded` first). The session's sink keeps it (or each owner's
  `h3_battle::observe(battle.state(), rules.battle(), side)` at once) for its last `Snapshot`.
  Not the state field your note suggested: kept in `GameState` until the next command, it cost
  each fork 9 Ir, and 60 where a battle had just ended (`fork-rewards-36` +2.25 %, over its gate). (3) **SRV-Q26 (b) mapped here: protocol v42**: the adventure event
  `MovementChanged { hero, movement, max_movement }`, told once a command after its other events
  to the hero's owner alone for every hero whose points or day's maximum the command changed (a
  sink that keeps events only); `wire::game::AdventureEvent::MovementChanged`, its fold sets the
  own hero's two values, `SRV-STUB-2` lifted from the gate's "movement" part and the registry. (done 2026-11-12 in E16 M5 T5c, `E16-log.md`)

- 2026-11-11 (the adventure lane, E08 T107; **a flaky test, for you**): CI's full verify on `master`
  5613da6 (run 42976907057, the coverage step) failed once in `h3-server`'s
  `tests::ladders::a_decline_an_expiry_or_a_departure_puts_the_other_back`: at line 463 Dee's
  `queue("arena")` was answered `Goodbye { reason: IdleTimeout }` instead of `Queued { seq: 2 }`,
  the lobby's deadline running out under the instrumented build; the pull requests' runs of the
  same code passed, and the failed job's re-run passed. A deadline the test controls (or a longer
  one for it) would keep it from timing. (done 2026-11-12 in E16 M5 T5c, `E16-log.md`)

- 2026-11-10 (the adventure lane, E08 T105b2, `adventure/e08-t105b2`, `cross-lane`; **mapped
  for you, for your review**): `h3_adventure::AdventureCommand::Revisit { hero: HeroId }` (the
  entered object under the hero visited again, ADV-TEL-008; no new event: its visit's events are
  a step's visit's) and `AdventureCommandError::NothingToRevisit` (no field) are mapped in
  `h3-protocol` (the global trap, after T3's #814): `wire::game::AdventureCommand::Revisit { hero:
  u16 }` both ways, `AdventureReject::NothingToRevisit {}`, the round-trip tests (101 rejections).
  **`PROTOCOL_VERSION` 40** (your T5a's v39 put the game's commands and rejections on messages,
  so the two variants are a wire change; the history line in `lib.rs`).
  `legal_commands` lists a `Revisit` per hero on an entered object after the `BuildBoat`s; the
  adventure replay format is v12 (`revisit <hero>`; no golden replay holds one, the fold gate
  unchanged).
  *(Reviewed and accepted in E16 M5 T6, 2026-11-10: `E16-log.md`.)*

- **Done 2026-11-10 (M5 T3, T3d; `E16-log.md`):** the two notes below, moved from the inbox.

- 2026-11-10 (the town lane, E09 T18b2a, `town/e09-t18b2a`, `cross-lane`; **SRV-Q26's town gap,
  for T3's mapping and the fold**; the town epic's design note §31 as built, decisions 53, 54):
  every viewer's changed view of a town is told to it alone, as its whole view: `GameEvent::
  TownChanged { player, town, owner, fort, capitol, built_today, level, slots, hall, buildings }`
  (the old `{ town, capitol, seen_by }` is gone), then a `TownStackSeen { player, town, stack:
  GarrisonStackView, slot: Option<u8> }` per stack the level shows (the slot to the owner's team:
  the garrison by slot is those stacks) and a `TownIncomeSeen { player, town, resource, amount }`
  per income line of the top level; the fold replaces the viewer's `TownView` of the town, its
  anchor, faction and name kept. Told after a build, a capture, a siege's merge, a garrison's
  battle (the neutral garrison of `towns-s173-d21` command 205) and the day's start, only to a sink
  that keeps events (`Sink::RECORDS`). Not told, for the fold test to exempt: Visions' reach
  (`TWN-STUB-13`: a viewer whose hero holds a Visions creature sees another team's town at the top
  level within its radius, which the hero's step, army or Power changes) and a town that comes
  into view by exploring (SRV-Q26's query). Also `TownView::built_today` and `buildings:
  Option<TownBuildingsView { built, forbidden }>`, mapped in this PR (`wire::game::Town`, sets as
  `WireU64`; no protocol step, as T2's rule).
- 2026-11-09 (the town lane, E09 T18b1, `town/e09-t18b1`, `cross-lane`; **for T3's mapping of
  the game's commands, rejections and events**): `GameCommand::Town(h3_towns::TownCommand)` (one
  variant, `Build { town: TownId, building: BuildingId }`, the building by its index in the town's
  faction's record, below `h3_towns::MAX_BUILDINGS`), `GameCommandError::Town(TownCommandError)`
  (ten variants, `OfferedAs(BuildingId)` among them) and `GameEvent::TownBuilt { player, town,
  building, event: Option<u16> }` (the owner's alone; `event` a town event's place, E09 T18c).
  Both town enums are exhaustive now (no `#[non_exhaustive]`, for SRV-Q25's mapping). E09 T18b2
  adds the view's fields (`TownView::built_today`, the owner's buildings) and `TownChanged`'s
  public facts, with their mapping in `h3-protocol`'s `map::game`, and decides SRV-Q26's town
  garrison change at its start.

- 2026-11-09 (done in the server lane's PR of the day, protocol v38, record format v3; SRV-Q25): the two
  battle-wire items below. Every viewer hears the start's events when the game starts and its last
  `Snapshot` before `GameEnded`.
  - 2026-11-06 (the client lane, E17 M6 T5c, `CLT-STUB-3`; **the user's requirement**: a server
  game behaves exactly as a local one): **a seat's own hero's Eagle Eye picks at the battle's
  end.** After the result window of a winner played by a human, the battle client names the
  spells its hero's Eagle Eye picked (`docs/epics/E17-design.md` §12.21, from the outcome's
  `HeroOutcome::learned` in local play). A seat learns them only from a snapshot
  (`OwnHero::learned`); no event or end message carries a pick made later, so a seat shows no
  message. Wanted: the seat's own hero's picks at the end (in the end message, a final own
  snapshot, or a private event per pick: the battle lane's if it is an `EventKind`), private to
  the hero's owner as `OwnHero` is. The client reads it then (`results::served`).

  - 2026-10-23 (the client lane, E17 M4 T2a, CLT-Q20; the user's choice): **record the start's
  events.** `Session::new` starts a battle with `BattleState::new`, which drops the events of its
  start (`BattleState::start` reports them): the tactics phase, a bad-morale freeze and, at a
  town, the turrets' and the Catapult's own acts of round 1 (BAT-SIE-016, BAT-SIE-011). The
  client lane's M4 T2b needs them in the record, as its first message before any command, to
  play the opening's automatic shots (`docs/epics/E17-design.md` §10.2). A record format change
  (the client's reader too: one `Events` message per command today); the client lane's T2b
  records the commanded shots meanwhile. Update (T2b done, 2026-10-23): the Catapult's own shot
  was recorded without it (with the defender commanding its turrets the record opens on the
  keep's turn); the opening's automatic turret shots and the start's other events still wait.

- 2026-10-29 (reviewed 2026-11-09, as built; the client lane, E17 M5 T5a, `cross-lane` with the user's consent; **done in your
  crate, for you to review**): the event `NotCreated { side, creature, count, original }` (a
  clone or summoned stack without a place, BAT-MAG-037) mapped onto the wire; `PROTOCOL_VERSION`
  36 (your HANDOFF's "Versions" line still says 35); `tests/mapping.rs` counts 55 kinds.

- 2026-10-24 (the battle lane, CLT-Q4/Q6, `shared/clt-q4-q6-seam` and `battle/clt-q4-q6-carry`,
  both `cross-lane` with the user's consent; for your information, done in your paths):
  **protocol v35**, the viewers' facts mapped: `Observation.background` (0 to 2, the battlefield
  picture's variant), `SideView.colour` (0 red to 7 pink) and `Hero.sex` (`wire::Sex`), each
  `None` when not known; public, read by no rule. Your HANDOFF's version line says 35. The
  journal's format stays 8 (its lines did not change; its replay text is the CLI's format v31).

- 2026-10-23 (the battle lane, E23 T5b2b, `battle/e23-t5b2b`; for your information, nothing to do):
  RUSTSEC-2026-0385 (`ctutils` 0.4.3, non-constant-time mask generation; through `digest` 0.11 to
  `argon2`, `ed25519-dalek` and `tungstenite`) failed `cargo deny` on `master` from 2026-10-23;
  `Cargo.lock` takes `ctutils` 0.4.5 in that pull request (`cargo update -p ctutils`, nothing else).

- 2026-10-21 (the adventure lane, E08 T32a; for your information): `tests::ladders::a_decline_an_expiry_or_a_departure_puts_the_other_back`
  failed once in a cloud sandbox's coverage run (`Goodbye { reason: IdleTimeout }` where
  `Queued { seq: 2, .. }` was expected, `ladders.rs:463`) while a build shared the two CPUs; it
  passed alone and in the coverage gate run again. A timing margin to widen, if it recurs.

- 2026-10-20 (the adventure lane, E08 T26b, `shared/e08-t26b`, the user's choice; for your information, nothing to do): `cargo deny`'s advisories began to fail on RUSTSEC-2026-0382 (`rustls-webpki` 0.103.15 may accept certificate paths through distrusted emSign intermediates; `h3-server` through `rustls` 0.23.46 and `tokio-tungstenite`). That pull request bumps it to 0.103.16 in `Cargo.lock` (a patch release, two lines); `h3-server`'s 149 tests pass with it.

*(Done in E16 M5 T16, 2026-11-13: the level-up's time, `Clock::level_up_ms`, every turn timer stopped while it holds, the others told only that the game waits.)*

- 2026-10-21 (the adventure lane, E08 T30, decision 65, ADR-0017 point 6 amended in #353; for
  M5, when the server hosts whole games): **a level-up holds the game.** While a hero's level-up
  is open the engine rejects every other actor's command (`GameCommandError::WaitingForLevelUp
  (owner)`) and `h3_game::GameState::waiting_for` names the owner (a battle's defender that won
  answers outside its turn). The user's requirement online: pause the turn timer of the player
  who waits for as long as the level-up is open, give the owner a limited time to answer, then
  answer for it with `h3_game::default_answer` (the original's choice; its network game does the
  same when its timer runs out). Other players learn only that the game waits, never the offers.
