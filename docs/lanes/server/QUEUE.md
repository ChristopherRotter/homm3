# Server lane — QUEUE

Pre-refined tasks of the server lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E16-server.md`; M0 to M6 closed (checkpoints SRV-Q12 to SRV-Q38; the done tasks in `E16-log.md`, the closed scopes and review lists in `E16-archive.md`, the milestone chronicle in `QUEUE-ARCHIVE.md`). **M7, a whole game's end and its leaving seats**, refined 2026-12-04 (SRV-Q39; the epic's "Milestones"). Work under the autonomy contract (`HANDOFF.md`). Wire changes bump `PROTOCOL_VERSION`, journal changes `JOURNAL_FORMAT_VERSION` or `GAME_JOURNAL_FORMAT_VERSION` (current values: `HANDOFF.md`). The inbox's other notes wait for their triggers; E16's "Later" holds the deferred work.

- **M7 T1 — the inbox's triage.** Scope: the review of the other lanes' changes in the lane's paths (protocol v69 to v101) by one reviewer agent, its findings fixed or recorded; the stop's flush (a connection sends the frames its game queued before the stop's goodbye: the flaky `tests::clock` reports of 2026-11-15, -11-23, -12-01); `CastFailure::Target`'s comment (E08 T145's audit); the record reader's duty into `TRAPS.md`; SRV-Q39, SRV-Q40 recorded; 63 notes archived. Acceptance: the Definition of Done. Depends on: nothing. Status: done in #1389 (open at the session's end; this entry leaves the queue once it merges).
- **M7 T2 — a hosted whole game's end.** Scope: at `GameOver` (E10 T4, GAM-END-001 to -007; the archived note of 2026-12-01) the game's thread finishes the game as `game::finish` a battle's: the journal verified by its re-run against its hashes, the replay archived as the CLI's file (`archive::write`), the journal removed; the lobby's `Phase::Over`; every seat and spectator told and unbound after the last events; `FetchReplay` answered for a whole game (the session's "not here yet"); a journal whose game ended is never restored (a stop between the end and the archive: restored, then finished at once). Acceptance: the DoD; an end-to-end test of a golden game that ends (`goal-*-s1` or `loss-*-s1`, `teams-conquest-s1`) played by two clients to its archive and download, and one stopped between its last command and its archive. Depends on: T1. Status: ready.
- **M7 T3 — the leaving seat.** Scope: SRV-Q39 (a): a seat's resign message (a protocol step) hands its colour over at once (`SystemCommand::HandOver`, journaled as the system's; refused `GameReject`s told); a seat whose connection is away longer than a configured grace (`[limits]`, *provisional* default; counted on the server's clock, kept across a restart as the clock's time is) is handed over by the host; re-taking the seat before then keeps it; after the hand-over the seat is released (its connection told and unbound; whether it may watch on as a spectator, given an ally still playing, is the task's call for the review list), and the host ends the colour's turns at once until E31 (`MCL-STUB-5`'s model) and plays its battle sides by its computer; a handed-over colour's battle sides carry BAT-Q65's `leave_question` (the archived note of 2026-11-30), as the server's own computer sides; the last human handed over ends the game (T2's end). Acceptance: the DoD; end-to-end tests of a resign, of a grace that runs out (and one that does not: the seat re-taken), each through a restart. Depends on: T2. Status: ready.
- **M7 T4 — E18's setup on the wire.** Scope: ADR-0031 point 6, the inbox's E18 T6 note (b): an offer's configuration names its packs' ranking and its game options; the server compiles every game's ruleset through `Ruleset::compile_setup` (`game.rs`, `whole.rs`, `record.rs` through `ReplayDoc::setup()`), a `CompileError` refusing the offer at start; the manifest and the lobby record the ranking (the packs' load order) and only the options off their defaults; a client's content check compares them (`docs/06-security.md`, "Hosted games"). Acceptance: the DoD; an offer with a non-default option played and its replay verified; a refused one. Depends on: T1. Status: ready.
- **M7 T5 — the closure.** Scope: a fresh reviewer agent over T1 to T4, its findings fixed or answered, the review list (the epic), the user's checkpoint, the archive and the README's row. Depends on: T2 to T4. Status: waiting (T2 to T4).

## Inbox

- 2026-12-04 (the ai lane, E31 T4d1a, `shared/e31-t4d1a`, `cross-lane` with the user's consent,
  AI-Q52; **in your paths, for your review; nothing to do**): `base:faithful`'s core ruleset hash
  moved with the new flag `quirk.computer.original_ai_slips` (AI-QUIRK-1): `tests/record.rs`'
  header-mismatch case names the new hash `0x00de211bfe1ede6e`.
- 2026-12-04 (the ai lane, E31 T4c, `ai/e31-t4c`, `cross-lane`; **in your paths, for your
  review; nothing to build**): (1) `measure.rs`' busy agent records through
  `AdventureEnv::step_journaled`: since E31 T4c (AI-Q53) the env answers a computer side's handed
  automatic Ballista turn itself after a step (GAM-BAT-015 marks every non-human hero's side for
  the leave question, BAT-Q65 (b)), and the journal must hold those commands too. (2) A hosted
  game's non-human players' battle sides are marked now: the session's system play
  (`session/game.rs`' `choices`) falls through to the first legal command at such a turn
  (`Automatic`), and an `h3_battle_ai` bot answers it (BAT-AI-027); such a side's hero may
  retreat now (its facts set), returning to its owner's tavern (TWN-TAV-006).
- 2026-12-03 (the rmg lane, E14 T7f, `rmg/e14-t7f`, E14 decision 39; **yours, when you plan it: a
  game offered on a random map**; replaces the rmg lane's note of 2026-11-21): E14 is done. The
  engine generates the original's random maps (ADR-0029), the same map per template table, choices
  and seed. A whole game's map is a `[[map]]` offer today, a file pinned by its content hash
  (`whole::MapOffer::load`: `h3_files::adventure::read_map`, `h3_map::read`, `h3_map::import`).
  **The engine's path** for a generated one, as `h3-cli`'s `rmg::generate` runs it
  (`crates/h3-cli/src/rmg/mod.rs`): `h3_pack_rmg::compile_with_core` (the core and rmg parts of the
  offer's packs and profile), `h3_rmg::resolve_random` (the Random choices from a seed),
  `h3_rmg::generate` (the map from the settings and a seed), `h3_map::generated::write` (the bytes),
  then the read and the import as for any map. **To settle with the user** (E14 decision 39 leaves
  the form to you): (1) how a replay names a generated map, which has no file (`MapRef` is a path
  and a content hash): (a) the server keeps the bytes as a map file in its data folder and names
  them as any map, or (b) the replay records the provenance (the packs, the profile, the resolved
  settings, the seed, `RMG_GENERATOR_VERSION`, the rmg part's hash) and regenerates the map (the
  same bytes while the version and the hash hold); (2) who chooses the settings: the offer's
  configuration, or the creating client within bounds (a protocol change: `CreateMapGame` names a
  fixed offer today); (3) **the seed is a secret** like the game's own (`docs/06-security.md`,
  "Secrets stay on the server"): with it and the settings a client regenerates the whole map through
  its fog, and the map's description names it (RMG-WRT-010, the original's text), so neither reaches
  a client before the game ends; (4) the cost: the generation is pure and deterministic but takes
  about 0.3 to 0.7 s for an extra-large two-level map in release (`benches/rmg/generate-xl.toml`),
  so it runs off the connection's task and is bounded as any costly request. Refusals are typed
  (`h3_rmg::SettingsError`, `GenerateError`). Questions to the rmg lane's inbox. **Settled 2026-12-04: SRV-Q40** (`QUESTIONS-ANSWERED.md`).
- 2026-12-02 (the map-client lane, E24 M5 T8's checkpoint, MCL-Q87; **for your planning; the
  user's direction, nothing blocks**): a hero's walk stopped by the player mid-way, as the
  original's (a key or a click stops it after the current step). The user's direction: the walk
  one command with a tick rate (the walking speed); the server streams each step's result to the
  client as it comes due (its points and reveal, MCL-Q39 (a)) and the client may cancel the rest
  at any time; the user rejected a walk sent a tile at a time (it stutters under network
  latency). The engine's side is the adventure lane's (its inbox, the same day); yours: the
  streaming on the session's clock, the cancel's place among the commands, a record and a replay
  that keep both.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "server": hard CT-109; soft CT-110 to CT-118; §3 (the
  wire addresses a dwelling by line and step, O2). Fixed with your current work (Q60 decision 4).
  (b) **The protocol's part of ADR-0031 point 6:** a game's setup carries the packs' **ranking**
  and the **game options**; the manifest and the lobby (`h3-protocol`) record the ranking (as the
  packs' load order) and only the options that differ from their defaults; the server validates
  a setup through `Ruleset::compile_setup` (its `CompileError`s refuse it). `h3-server` compiles
  with a profile only: `record.rs:77` (a replay: use `h3-files`' `ReplayDoc::setup()`),
  `game.rs:288` and `whole.rs:116` (new games).
- 2026-11-28 (the map-client lane, E24 M5 T6a, `map-client/e24-m5-t6a`; **a request, for your
  planning; nothing blocks**): MCL-Q75 is answered by the user (2026-11-28): a hot seat's clock as the
  original's, every battle pausing the turn's timer and giving its time back, with no battle clock,
  between two humans too (`docs/epics/E16-timer-survey.md` §6, §7; the level-up after a battle
  untimed, as the session's level-up hold already does). Asked: a `GameSession` clock option for it
  (`session::game::clock`; your online games keep SRV-Q31's and Q33's model), so that a hosted hot
  seat needs no host's hold. Meanwhile play's host holds the clock it feeds the session from a
  battle's hand-over to its return (`h3_map_client::play::Kept`, *provisional*).
- 2026-11-27 (the map-client lane, E24 M5 T4c, `map-client/e24-m5-t4c`; **for your planning,
  nothing blocks**): the facts audit of play (E24 design §5.29) asks for wire fields the view
  lacks: **MCL-Q61** (`HeroInfo`'s name and custom portrait), **MCL-Q62** (a map text in its event
  or offer, projected for its viewer), **MCL-Q63** (the stack a monster's offer names),
  **MCL-Q64** (a team per player in `GameObservation.players`), **MCL-Q65** (a hero's derived
  primary skills, morale and luck in `HeroDetails`), **MCL-Q66** (each level-up offer's level in
  `LevelUpView` and `LevelUpOpened`). A mine's income stays the client's until `SRV-STUB-10` folds
  `ObjectFlagged`'s production. Each recommends (a).
- 2026-11-26 (the map-client lane, E24 M5 T4b, `map-client/e24-m5-t4b`; **for your planning,
  nothing blocks**): the map client's hot seat asks a visit's question from the engine's open
  decision, read through `observe` in-process because the fold keeps no offer's or choice's view
  (`SRV-STUB-5`; **MCL-Q60**). A networked client needs the frames to carry it: when `SRV-STUB-5`
  lifts, the hot seat reads the folded view instead.
- 2026-11-25 (the adventure lane, E08 T144a1, `adventure/e08-t144a1`; **for your planning, no
  change in your paths**): `h3_game::legal_commands` now lists each hero's casts on the map
  without a target (`GameCommand::Cast { target: None }`: Summon Boat, Fly, Water Walk), so a
  `GameTurn`'s legal list carries them; Scuttle Boat's and Dimension Door's targets are **not
  listed** (up to 323 each per hero; E08 decision 422) but given per hero by
  `h3_game::legal_cast_targets(state, rules, actor, (hero, spell))`, as `legal_moves` gives the
  moves. A client that wants the door's and the scuttle's cursors needs a query on the wire, as
  the battle's `Query::CastTargets` (the map client lane's cursors, E24): yours to plan. No
  protocol, event or error changed.
- 2026-11-24 (the map-client lane, E24 M5 T0, `map-client/e24-m5-t0`, docs only; **for your
  planning, after the adventure lane's events**): the user's rule at E24 M5 T0 (MCL-Q54): **the
  engine and the server are the only authority for a client**; reading a game's facts from files
  at run time is phased out (facts first; the map's pictures later, by an ADR amending ADR-0020
  point 8, so that a generated map reveals its contents only as discovered: the wire would carry
  them). The wire needs, once the adventure lane tells them: a hero coming into sight with its
  owner, type and boat (MCL-Q53 (a), `SRV-STUB-3`), a flagged mine's production (MCL-Q55 (a),
  `SRV-STUB-10`). E24 M5 hosts `h3_protocol::session::game::GameSession` in-process for the hot
  seat (a seat per human, `GameOptions::clock` for the turn's duration, `GameSession::record`
  per seat); a computer colour's turn is ended at once by the host until E31 (`MCL-STUB-5`). M5 T2
  may move a record reader beside your writer (`h3_server::record`): agreed with you then.
- 2026-11-20 (the map client lane, E24 M4 T4c, `map-client/e24-m4-t4c`; **MCL-Q43, for your
  planning; the user's answer first**): kind 5's hourglass in another player's turn needs that
  player's heroes' points (the sum of their maximum at the turn's start, the points left as the
  turn goes), which a viewer's record does not hold (E24 design §5.16); recommended: both told to
  every viewer, with the adventure lane's events. Also new and informational: `h3-map-view record
  <r.jsonl> --record-map <map.h3m>` plays a player's `h3-server record` file headless to its end
  (and `window --record`), the golden replays' among them.
- 2026-11-20 (the map client lane, E24 M4 T4b1, `map-client/e24-m4-t4b1`; **MCL-Q41 and MCL-Q42,
  for your planning; the user's answers first**): a record's visits played (E24 design §5.14):
  SRV-STUB-5 shows in a chest's choice (MCL-Q41: its box shows both parts, the record neither until
  the answer's gain); MCL-Q42 asks the fold to keep the hero's once-per-hero `marks` (none is
  folded after the snapshot) beside the adventure lane's event for a refused visit.
- 2026-11-20 (the client lane, E27 M4 T3a, `client/e27-m4-t3a`, `cross-lane` with the user's
  consent; **three literals in your files, then for your planning**): the adventure replay format
  v20 gives `Replay` the players' choices (`players: Vec<PlayerChoices>`: each colour's human flag,
  faction's choice and hero's pick; none: the import's, which `Replay::setup` builds from). Your
  `whole.rs` start replay and `measure.rs`' record write `players: Vec::new()` (their behaviour as
  before: each verifies against the offer's setup), `measure.rs`' `prefix` keeps its replay's. For
  your planning: a whole game seats every player human (`whole.rs`, E16 M5 2a) while
  `record.rs`' check builds the import's flags; the journal can now carry the seats' choices
  (and a lobby's, E28). The goldens' count is unchanged (104; only their format line and players
  moved).
- 2026-11-19 (the map client lane, E24 M4 T4a1, `map-client/e24-m4-t4a`; **MCL-Q39, for your
  planning; the user's answer first**): a walk's `GameReveal` comes once, after the command's
  events, with every tile the walk explored, but the original reveals around each step's
  destination before the step's animation (`hero_move_step` 0x4805E0, `reveal_disk` at
  0x48106B; E24 design §5.12), so a viewer cannot lift the shroud step by step. Recommended
  (MCL-Q39 (a)): the reveal per step, in the steps' order (with the adventure lane's points per
  step). Nothing to build before the user answers.
- 2026-11-19 (the map client lane, E24 M4 T3b2, `map-client/e24-m4-t3b2`; **MCL-Q37, for your
  planning; the user's answer first**): the map viewer draws a record's hover (E24 design §5.11)
  and lacks the cursor's facts: the selected hero's path costs over several days (a `Moves` answer
  gives today's, and a record holds no answer), the tiles a monster guards, whether another team's
  town or garrison holds an army at the viewer's level 0; and a visited creature bank's guards.
  Recommended (MCL-Q37 (a)): once the adventure lane gives them in the view (or a `Moves` answer
  extended to days and attacks), the record keeps what a viewer's client would ask for its
  cursor. Nothing to build before the user answers MCL-Q37.
- 2026-11-19 (the map client lane, E24 M4 T3b1, `map-client/e24-m4-t3b1`; **MCL-Q36, for your
  planning; the user's answer first**): the map viewer draws a record's start on the whole screen
  (E24 design §5.10) and lacks two facts of a viewer's own hero: its morale and luck as the
  adventure's status window shows them, and whether it can still move today (the original's
  `hero_can_move` 0x4E5F30; the reach answers it only to a `Moves` query, which a record does not
  hold). Recommended (MCL-Q36 (a)): once the adventure lane derives them, `OwnMapHero` carries them
  to the owner (a protocol version, the viewer's `engine` reads them). Nothing to build before
  the user answers MCL-Q36.
- 2026-11-15 (the battle lane's inbox session, `battle/inbox-2026-11-15`, `cross-lane`; **for you
  when you take CLT-Q69 (a)**): (1) **the engine's half of CLT-Q69 (a) is built.**
  `BattleState::setup(ruleset, setup, seed, sink)` sets a battle up (the obstacles, the armies, a
  town's hidden land mines, reported to its sink); `begin(&mut self, ruleset, sink)` plays the
  start (the tactics phase or the first activation, with everything before the first command;
  a second call does nothing); `has_begun()` tells them apart. `start` is the two in a row, with
  the same events. A battle only set up refuses every command with `NotYourTurn` and is left
  unchanged; its observation has no active stack and no result. The session's hold, the wire's
  mark of the start and the record's step are yours (your 2026-11-10 entry). (2) **G1's wire part
  is done** in the same pull request (your 2026-11-05 entry, to archive): `SideView`'s
  `forbids_casting` and `spell_level_limit`, mapped from the observation's new arrays; protocol
  **v69** (after your v68).
- 2026-11-10 (the client lane, E17 M6 T7c; **the user's answers, for you when you take them**):
  (1) **CLT-Q69 (a)** with T7b's R12-3: once the battle lane splits `BattleState::start` into the
  setup and its first activation (its inbox), the session holds the battle before its start
  until every seat is held: a join's `Snapshot` before the game starts shows the battle before
  the start, the start's `Events` then plays on it (a late joiner's snapshot after it, as
  today), and the start is marked on the wire, so a reader need not find it by the kind of its
  first event (`h3_view::record::opens` does now); a protocol step and a record format step. (2)
  T7b's R6-2 (low priority): the army info windows list a stack's active spells in the
  observation's order (by spell handle), the original in cast order (the stack's +0x420): the
  cast order on the wire, a field or the list's order (the battle lane's first if the engine
  keeps no order).
- 2026-11-04 (the client lane, E17 M6 T4b2a, CLT-Q46; **the user's request**, when online play
  needs it): **the attack and shot previews on a seat's wire.** With Creature Info on, the battle
  client's status line shows an attack's or a shot's damage range (`docs/epics/E17-design.md`
  §12.14); a local battle takes it from `h3_battle::preview` (BAT-DMG-011), but a server's seat
  holds no battle state (ADR-0018 point 10), so it shows the hint without the damage. Send the
  acting seat, with each turn's legal commands, the preview (least and greatest damage) of each
  attack and shot it may give (a protocol version step; the client lane then reads it).
- 2026-10-13 (the user, after M6; **with E21**, the web portal): **the operator role.** The user's concern: on a public web surface anyone could try to log in. The lane's proposal for E21's refinement (an ADR then): (1) operator powers come from a random Ed25519 key (`h3-server operator-key`, made as `list-key` makes a list's) that the configuration lists (`[[operator]] key`), never from a password, so there is nothing to guess; (2) each admin request is signed over the connection's challenge and the action after its own purpose (`h3-admin-v1`), checked strictly, never replayable nor relayable to another server; (3) admin requests are accepted only from configured networks, loopback by default (`[admin] from`), so the internet cannot even try (an SSH tunnel or a VPN reaches it); (4) the key stays in the operator's browser as a non-extractable WebCrypto key, and the server checks the handshake's `Origin` for admin requests; (5) every admin action goes to an audit log in the data directory. A player's web login is today's: the browser derives the key from the password (Argon2id), the password never leaves it, the server holds public keys only, failed logins are rate-limited per address.
- 2026-10-13 (the user, after M6; **with E21**): **starting the native client into a match.** The portal hands over the server's address, its pinned key and the game's id (a link such as `h3://play?…`); the client logs in with its own cached account key and joins by account (a seat is its account's since M3), so the link carries no secret another program could steal. A client without a cached key asks for the password once.
- 2026-10-12 (the user, SRV-Q19; **M5**): the turn timer against a connected player who stalls is a game rule (`h3-game`; E08 decision 8's system commands for turn timers); until then a ranked battle can be stalled (the epic's risks).

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
