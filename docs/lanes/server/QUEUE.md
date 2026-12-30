# Server lane — QUEUE

Pre-refined tasks of the server lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epics: **E22** (`docs/epics/E22-packaging-hosting.md`, under way: what is built, what is open, the review lists) and `docs/epics/E16-server.md` (**its milestones M0 to M7 closed**, SRV-Q12 to SRV-Q41; the milestone chronicle in `QUEUE-ARCHIVE.md`; its "Later" holds the deferred work). The inbox's notes wait for their triggers (the client lanes' wire requests, MCL questions the user has not answered, SRV-Q19, a random-map game settled by SRV-Q40). Work under the autonomy contract (`HANDOFF.md`). Wire changes bump `PROTOCOL_VERSION`, journal changes `JOURNAL_FORMAT_VERSION` or `GAME_JOURNAL_FORMAT_VERSION`, a log's line its log's (current values: `HANDOFF.md`).

**E22 — what remains of the server lane's milestones.** Synthetic packs suffice; no agent publishes, tags or starts `release.yml` with `publish` on:

- **M1 T6 — The closure**: the user's Windows start, nothing else (the checkpoint passed, SRV-Q45); then M1's section goes to `E22-archive.md`. Status: waits for the user (the epic, "What the user does").
- **M3 T4 — The refused run** (the dry run is done, 51030264395): `release.yml` once with `publish` on while the environment `release` does not exist; `plan` must stop it, with its reasons in the summary. Only when the user starts it or asks for it, and before the epic's user step 1. Status: `waiting` (the user).
- **M3 T5, T6 — The first release and the closure**: an agent prepares the pull request (`docs/08-work-process.md`, "Releases"; with it `SECURITY.md`'s "no releases yet", at which `plan.sh` stops), the user does the epic's eleven steps; then the published page followed by a fresh reviewer, and the release's data directory as the upgrade test's next fixture. Depends on: **the user's word that the packaged client joins a server** (SRV-Q47: built since 53e2e8ebc; the hand test is M4 T6, step 6), T4, M4 T6.

**E21 M1 T4 — The web portal's part** (`docs/epics/E21-web-portal.md`, "M1"): `ReplayInfo` with the end's time, the ladder, the seats' display names and the result; an optional web address on `ServerCard`; a bound on connections without a login or a game, so that visitors never take the players' places. One protocol step. Depends on: nothing. Status: `ready`; the web lane's T5 waits for it.

## Inbox

- 2026-12-30 (the map client's sub-lane 1, E24's soak; **to do, blocks nothing**): two things a seat's folded view holds otherwise than the engine's
  projection of it, found by games that play themselves (`h3-map-view soak`). (1) A beaten hero in his owner's tavern regains spell points each day; no
  event tells it, so the view keeps those of the day he came (Irrational Hostility, seed 3021, day 4). Told with the new day's `GameDetails`, or left out
  of the offer as the day's own. (2) What one ally learns of a creature bank (`ObjectKnown`, v171) is told to him alone, while `observe` gives his
  team-mate the same knowledge: after a load or a re-join the other sees "visited", before it not (Barbarian BreakoutA, `--humans 2`, seed 7013, day 4,
  the bank at (19, 22, 1)). Which of the two is meant is the first question (GAM-TEM-004, `docs/06-security.md`).
- 2026-12-29 (the map client's sub-lane 1, E24's last task, second half, `map-client/e24-last-b`, `cross-lane` with the user's consent; protocol **v173**; **changed in
  your paths, for your review; nothing to do**): a hero's step names the end its viewer does not see (`HeroStepped`'s `unseen`); a visit that goes on is told
  (`VisitResumed`); the map's own quest texts come from the session (`session::game::texts`) with `QuestShown` and the completion's question; a computer ally's request
  (`ResourceAsked`) goes to the asked player alone; `GameQuery::Scenario` answers every player alike (`docs/06-security.md`). A restarted server, and one that hosts a loaded
  save, tells the last round into its records again without who gave a command (`GameSession::reopened_told`).
- 2026-12-30 (the map-client lane, E24 M8's close, `map-client/e24-m8-close`, `cross-lane` with the user's consent; **changed in your crate, for
  your review; nothing to do**): MCL-Q130 (b), a newcomer in a setup is seated alone, whatever panel the host shows (`h3_protocol::setup`,
  `Setup::join`, `by_arrival`; design-m8 §8.71): nobody else's colour, town or hero changes by an arrival. No wire message, version, hash
  or journal change. The point is done of your entry of 2026-12-22 on M8's open questions.
- 2026-12-29 (the map client's sub-lane 1, E24's last task, `map-client/e24-last`, `cross-lane` with the user's consent; protocol **v171**; **changed
  in your paths, for your review; nothing to do**): the server steps a seat's walk on its clock (`session::game::walking`; `Walk`'s `step_ms`;
  ADR-0017 point 13 as amended); a walk's pace is not in the journal, so a restored game's walk goes on at 150 ms a step. `SRV-STUB-4` and `-10` are
  lifted: what a visit teaches its visitor's owner is told after the command, what a flagged object's new owner's team sees with it.
  `GameSession::unwatched` ends a fight nobody watches. A puzzle's pictures come from `MapPictures::cells`, which every host fills. New queries:
  `Biography`, `Income`, `Tile`; the version's history names them all.

- 2026-12-29 (the map client lane, E24 M8, `map-client/e24-m8-grace`, `cross-lane` with the user's consent, protocol
  **v170**; **for your review, nothing to do**): every timer waits for its player's screen, 15 s at most
  (`Clock::screen_ms`, set by every offer): a side's in a battle between players, a level-up's, the turn's after such a
  battle, and the turn's while an asked ally's exchange screen is not open (15 s a turn for all its meetings).
  `ClientMessage::ScreenBegun`, `Duel::begins`, `GameEntry::Begun`'s `Began`; a game begun before keeps its timing.
  Design-m8 §8.68, with the abuse bound for `docs/06-security.md`. E33 M3's timers build on the same waits.

- 2026-12-29 (the hota lane, E34 M2 T2c3c; found in `master`'s CI at 831617e2f): `h3-server`'s
  `tests/commands.rs`, `the_program_calls_itself_as_its_file` (from #1855) failed there with
  `ExecutableFileBusy` ("Text file busy"): it copies the program and starts the copy at once, while a
  test beside it that starts a program of its own can still hold the copy open for writing. A retry on
  that error, or the copy made before the tests run side by side, ends it.

- 2026-12-29 (the map client lane, E24 M8, `map-client/e24-loaded-level`, `cross-lane` with the user's consent;
  **changed in your paths, for your review, nothing to do**): a level-up is never answered for its player because another
  colour changes hands. The engine takes `HandOver` and `TakeOver` under another player's level-up, so
  `GameSession::loaded` answers none before them, a `Resign` is no longer refused `WaitingForLevelUp`, `due` hands over
  any seat past its grace while one is open, and a hand-over does not restart its time. No wire change; journals that hold
  the old default's answer re-run. design-m8 §8.63 "As built".

- 2026-12-29 (the adventure lane, E33's refinement, ADV-Q82; **M3 is yours, after E33 M1 T2 and its checkpoint**): HD's
  casual and competitive timers as an offer's choice beside the original's turn duration
  (`docs/epics/E33-simultaneous-turns.md`, M3), beside the engine's simultaneous turns (M2). What SRV-Q31 to SRV-Q33
  settled stays until the survey sets HD's timers beside it: **done 2026-12-29** (`docs/rules/surveys/E33-hd-multiplayer.md`
  §2; what M3 has to build and the two questions for the checkpoint: §2.4). M3 still waits for that checkpoint. For M4 (hosting): several players' turns run at once, so
  several turn timers do, and the server plays computers while people play; nothing to build before M2.
- 2026-12-28 (the town lane, `town/inbox-2026-12-28`, `cross-lane`; **changed in your paths, for your
  review, nothing to do**): protocol v169, `wire::game::GameObservation::town_list` (the viewer's own
  list of towns, TWN-LST-001), kept by the fold (`keep_towns`) as `hero_list` is.
- 2026-12-23 (the map client lane, E24 M8's second look, `map-client/e24-m8-look2-load`, `cross-lane` with the user's
  consent, protocol v168; **for your review**): a whole game is saved and loaded over the network (`h3-server`'s
  `saves.rs`, `whole/saving.rs`, `whole/loading.rs`; `<data>/saves/`), and no longer pauses: nobody in it for
  `whole_empty_ms`, or the server off for that long, it stops and is its players' automatic saves; `empty_game_ms` and
  `paused_game_ms` are the battles' alone. Backup format 2. Ranked and duel rules want `saves = false` (the user:
  ranked is handled separately). The README's "What your players need", `docs/06-security.md`, design-m8 §8.63 "As
  built".
- 2026-12-23 (`map-client-sub2`, E24 M7's closure; **for you to look at, the flaky clock test again**): CI's `gates` failed
  once at `h3-server`'s
  `tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void` (run 51397153672 on
  #1821, docs only, so `master`'s 199881ae3; 347 s for the crate's tests): `whole.rs:100`, "the connection closed",
  after "game 1 restored" and "game 1 over, replay …": the restored game came to its regular end, where the test
  waits for the void. Another way than the shutdown's race of E24 M7 T1's review (`E16-log.md`, "The flaky clock
  test"). A guess, not checked: with three seconds a turn on a busy machine the second player's turn ran out before
  its commands were in. Alone it passes (three of three in a sandbox, 8 s each).

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-facts`, `cross-lane` with the user's
  consent of 2026-12-22; **changed in your paths, for your review; nothing to do**): protocol **v166**, at first no
  new message: `OwnMapHero::can_move` and `AdventureEvent::MovementChanged::can_move` (ADV-MOV-018,
  folded with the points, in the fold gate's part "movement"), `Player::faction` (the viewer's own
  alone, TWN-SET-001; no event changes it) and `HeroFacts::alliance` (told with the facts: its owner,
  and an open meeting's player for its ally's hero, GAM-TEM-003). `docs/06-security.md` on
  `shared/e24-m6-t9-facts`. Since the second pull request (`map-client/e24-m6-t9-second`) v166 has one message
  each way, both named `TradeHeld` (GAM-TEM-005): what a trade's acting player holds on its cursor, told to the
  other alone, as `Say` and `SeatAway` without a number, a record or an entry (`session/game/held.rs`; the host
  calls `GameSession::tell_held` after each step beside `tell_presence`, `whole.rs`).
  Also in v166, your two inbox requests of T6g and R5-3 built by us: `wire::game::WorldMark` (the world view's
  minimap's tiles and owners, not the objects' masks) and `Rumour::Map { index, text }` (`MapTexts::rumours`); then
  `GameEvent::MeetingTaught` (the visitor's owner alone) and `GameQuery::Book`'s `moved` (places checked and bounded).
- 2026-12-23 (`map-client-sub1`, E24 M6 T9; **a fact for the wire, `MCL-STUB-148`**): `StartBonus::Artifact` does not
  say which artifact a player's bonus was. The original's host is asked over its loading screen whether to assemble
  the combination that artifact completed (`new_game_heroes` 0x4C03AC; design-m6 §6.48). Told to its owner alone
  (`docs/06-security.md`: the amounts are not told to the others), the map client asks the host as it does in a
  single game. **Fulfilled by us** (`map-client/e24-m6-t9-swap`, `cross-lane` with the user's consent; protocol v167; for your
  review, nothing to do): `GameObservation::bonus_artifact`, and `Manage::Held` with `GameQuery::Held`'s `steps`
  (MCL-Q264, HER-ART-009): bounded at 64 steps, checked whole, the seat's own heroes and a gift to the met ally's.
- 2026-12-23 (the map client lane, E24 M8, `map-client/e24-m8-last-ally`, `cross-lane`; **for your review, nothing to
  do**): MCL-Q195 (a): `Town::buildings` and `GameQuery::TownScreen` now go to the town's owner's whole team, on
  any turn; no message or encoding changed, so no new version (who is told changed alone). `docs/06-security.md`.

- 2026-12-23 (the map client lane, E24 M8's hand test and T10, `cross-lane`, protocol v160 and v163; **for your
  review**): no time limit in a battle between players unless `battle_ms` is set (a ranked server sets it itself); a
  turn's time starts at the seat's `TurnBegun`, 15 s at most; `GameQuery::BattleTargets`; a defender who leaves
  retreats; computer-only colours are never seats; the end's town; names of 20 characters. Design-m8 §8.55, §8.56,
  §8.59. MCL-Q190 (a host's battle limit) would need a field in `SetupOptions`; MCL-Q195 (an ally's town from afar)
  the buildings in the team's view, with the town lane.

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`, `cross-lane` with the user's consent;
  **for your review, nothing to do**): protocol **v162**: `wire::game::Held::lifts` (`HeldLift`), beside `takes`
  in a held artifact's answer: the positions of the asking player's own other hero that take it by two moves,
  and the backpack's place what they hold goes to first. Nothing of an ally's or a trade partner's hero.
- 2026-12-22 (the ai lane, E31 T7e, AI-Q100; **one line when you next touch the file; nothing
  blocks**): the fair variant is the game's default computer player (AI-Q22, decision 3):
  `h3_game::computer::Variant`'s default is `Fair` since this task. Yours already are:
  `config::Computer`'s default for `[[map]]` and `[[host_rules]]`, `wire::game::Computer`'s
  documented one. Left, for the reader only: `h3-protocol`'s `session/game.rs`,
  `GameSession::new`, writes `variant: Variant::Faithful` as the value before `computer()` names
  one, which every caller does (`whole.rs` and the tests), so nothing plays by it;
  `Variant::default()` would say the same as your offers do. **And a stale note of ours in your
  inbox:** the entry of
  2026-12-08 on T5d2 (the configured computer colours) describes a task that E24 M8 T4b has built
  since (protocol v132: `computers`, `whole::Prepared::computers`); what it leaves of T5d2 is an
  operator's list in a `[[map]]`, if you want one. Else archive it.
- 2026-12-22 (the ai lane, E31 T7d6 and T7d8, `cross-lane` with the user's consent, AI-Q96;
  **changed in your crate, for your review**): under `faithful` a battle with no human side is decided at its start
  (GAM-BAT-018 behind AI-QUIRK-7): the watchers get its `BattleStarted` and `BattleEnded` alone
  (before them `HeroSighted`, where a jump's exit has just shown the defending hero), no `Battle`
  events, and no battle stays open. No wire change. `faithful`'s core hash is 0x65618d9da75fd099,
  `src/tests/record.rs`' quoted one with it (line 248). **The question, whether a
  fought battle at a jump's exit should tell `HeroSighted` first, is answered** (CLT-Q199 (a), the user,
  2026-12-28): the events stay; `BattleStarted` may name a hero its player's view does not hold yet (the note at the
  event, `wire/game/event.rs`).

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **what the client needs from the
  server, the user's answers of the day: "as the original's"**; each decision in
  `docs/lanes/map-client/QUESTIONS-ANSWERED.md`). For E24 M8 T10, best in one protocol version: a turn's time from the
  seat's word that its view began the turn, 15 s at most (MCL-Q168 (b), with Q167); one query for a battle turn's
  targets (Q171 (b)); a defender who leaves counts as retreated, an attacker's side stays the computer's (Q152); a map's
  computer-only colour the computer's in `whole::MapOffer::build` too, a human-only one refused as the computer's
  (Q100). For E24's last task: a `Walk` streamed step by step (Q87 (b)) with each step's reveal (Q39 (a)); the
  hourglass's level of a computer's turn, no numbers (Q43); `h3-server record` keeping a scripted player a computer
  (Q83); the wire of the facts asked of the adventure lane (its inbox). This answers the questions in the entry of the
  same day below ("M8's open questions": its (1) and (2) are wanted, MCL-Q177 stays as it is) and in those of 2026-11-19
  and 2026-11-20. That lane can build them `cross-lane`.

- 2026-12-22 (`map-client-sub2`, E24 M7, `map-client/e24-m7-merchants`, `cross-lane`, MCL-Q315 (a);
  **changed in your crate, for your review; nothing to build**): **protocol v159**,
  `TownScreen::merchants` (`wire::game::Merchants`: the hero, the stock with its prices, the hero's
  artifacts' sales), told on any turn to the player whose market window would show them in its own
  (design-m7 §7.88). No new message, refusal or event; the record's format unchanged.

- 2026-12-22 (`map-client-sub2`, E24 M7 R6, `map-client/e24-m7-r6`, `cross-lane` with the user's
  consent; **changed in your crate, for your review; nothing to build**): **protocol v158**
  (design-m7 §7.85, §7.86). `h3-protocol`: `TownScreen::upgrades` (`wire::game::UpgradeOffer`: the
  town's bars' stacks' upgrades as `TownCommand::Upgrade` takes them from the asking player),
  `GameEvent::TownCreaturesAdded` (the owner's alone; its fold changes nothing), and
  `GameStartEvents` ends with the movement and marks day 1's events' visits gave the viewer's own
  heroes. No new message or refusal; a record's format unchanged.
- 2026-12-22 (the map-client lane, E24 M8 T8b's step b7, `map-client/e24-m8-t8b`, **#1778**, `cross-lane`
  with the user's consent; MCL-Q150 (a), the user's answer; **changed in
  your crates, for your review**): **protocol v157** (design-m8 §8.50, step b7 "As built"; `docs/06-security.md`'s lines merged
  with #1772). `h3-protocol`:
  `SeatAway`, `SeatBack`, `GameHost`, `session/game/presence.rs` (`tell_presence`, `pass_host`,
  `awaited`), `Lobby::may_stay`; `h3-server`: `whole`'s loop tells after each step and keeps an ended game
  up to `[limits] ended_game_ms` (10 min) for a seat away at its end, at most `games` of them,
  `games_per_address` of one address. Your HANDOFF's versions with it.
- 2026-12-22 (the map-client lane, M8's open questions; **yours if the user takes them, best in one
  protocol version**; the epic E24's review list): (1) MCL-Q171 (b): one query for all of a battle
  turn's targets (today one a spell, ten a second). (2) MCL-Q168 (b): a seat's word that its view began
  the turn, waited for 15 s at most. (3) `MCL-STUB-54`: the snapshot's bytes in `GameJoined`, the
  pieces read of an upload. (4) The slots' names to 20 characters (`NAME_CHARS` 19 cuts the
  original's edit of 20; the game's name stays 19), and kept after Begin for a client started again.
  (5) The map's edition told (`Hosting::sod_map` is always true over the wire). Without the wire:
  MCL-Q130 (b), a joiner alone seated (one condition in `Setup`); `paused_game_ms` 30 days; no turn's time
  while no seat is held; MCL-Q177 (b) once somebody meets it. MCL-Q131 (b), the ping's word, is the
  client's.
- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **changed in your crate, for your review; nothing to do**): protocol
  **v156**: `wire::game::Manage::Upgrade { hero, slot, target }`, a specialist's upgrade of a stack
  of its own army away from a town too (GAM-MAN-004), its refusal `ManageReject::NoUpgrade`. No new
  event: `ResourcePaid` and `StackChanged`, as `TownCommand::Upgrade`'s. A journal's or a record's
  replay line is `upgrade <hero> <slot> <creature>` (adventure replay format v44).

- 2026-12-22 (the adventure lane, E12 T44, `adventure/e12-t44`, `cross-lane` with the user's
  consent, E12 decisions 88 and 89; **changed in your crate, for your review; nothing to do**):
  protocol **v155**: `wire::game::Decision::Exchange` and the event `ExchangeOpened` lose
  `garrison` (the object index; the garrison stays named by type and anchor), the army slot is
  `ArmyRef::MapGarrison {}` (the actor's open exchange's garrison), the fold puts its stacks into
  the open `Decision::Exchange`. A journal's or a record's replay line writes `m:<slot>` (adventure
  replay format v43).

- 2026-12-22 (the adventure lane, E12 T40, `adventure/e12-t40`, `cross-lane` under E12 decision 89;
  **for your review**): protocol v154: a hero's patrol, its owner's alone
  (`wire::game::OwnMapHero::patrol`, `wire::game::Patrol`), and `HiredPart::Patrol`, the last part
  told of a hired or freed hero that has one (the fold puts it into its own view on the map, not its
  details). Map import v42.

- 2026-12-22 (the adventure lane, E12 T39, `cross-lane` with the user's consent (E12 decision 89);
  **changed in your crate, for your review; nothing to build**): protocol **v153**:
  `wire::game::AdventureCommand::FlyTo { hero, path, stop }` (ADV-MOV-016: a flying hero's `Walk`,
  the host's steps up to `stop` and `Answer::Stop` in one command), `AdventureReject::NotFlying`.
  Never listed; it leaves, tells and refuses what those commands do, all at once, not streamed.

- 2026-12-22 (the map-client lane, E24 M6 T9, design-m6 §6.59; **withdrawn, nothing to build**): the
  map's kind for a server's seat (R2-11's request, `MCL-STUB-137`) is not needed: the original plays
  every single scenario, hot seat and network game of this build by SoD's version, whatever the
  map's format (recorded on an RoE and an AB map), so every map shows as SoD's rightly.
- 2026-12-22 (E22 M1 T6, what a host misses; the README says each is missing; **none is needed for a release**, the first two are the user's to want): (1) commands to list, rename, ban and delete an account (a rename or a ban is a new line in `players.log`, whose format then rises); (2) an invitation or an approval of new accounts: `anonymous = false` still lets anyone register; (3) metrics, and connections and logins in the log: an operator cannot see who fills the limits (what may be logged: `docs/06-security.md`); (4) `Type=notify` in the unit, `READY=1` once it listens, so that `systemctl start` fails visibly on a refused configuration and the page's `sleep 3` goes (one message to a Unix socket, for which the unit's `RestrictAddressFamilies` must gain `AF_UNIX`).
- 2026-12-22 (the map-client lane, E24 M8 T8a, `map-client/e24-m8-t8a2`, **#1770**, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**):
  `h3-protocol`'s `GameSession::tell` tells the last `Snapshot` of a battle that starts and ends in the
  same events (a siege's towers on a lone weak stack), which was withheld whenever the events held a
  start; now only where another battle started after it. Its owner and the spectators get one message
  more there; no message is new, so `PROTOCOL_VERSION` stays 152 (design-m8 §8.50; yours to judge).
- 2026-12-22 (the map-client lane, E24 M8 T7b3 and T9, `map-client/e24-m8-t7b3`, **#1765**, `cross-lane`
  with the user's consent; **changed in your crates, for your review**): M8's review's fixes on the
  server (design-m8 §8.51) and the client's setup link (§8.45). `docs/06-security.md`'s and
  ADR-0018's lines in #1764.
  - **Protocol v152:** a slot's own record and the computers' by colour, `SetupColours` (all eight in
    one request, for `SetupColour`), `SetupLook`, `SetupHeroes` out of the state, the list's `last`,
    `MapGameInfo::setup`, `Refusal::TooManyLines`; a request that changes nothing is answered to its
    sender alone. In play: `Timers::sync` (a level-up's time), no `GameTurn` after a run-out
    battle, a hidden battle's chess clocks, two grounds on one anchor.
  - **The whole journal's format 3:** a host's map stored and named by its SHA-256 (`whole::host::Key`;
    `sha2` a direct dependency); format 2 still reads; a restore checks the start's state hash
    first. An older server reads no journal of format 3.
  - **New `[limits]`:** `host_map_piece_ms` (10 s), `replay_maps_bytes` (1 GiB), `lobby_listing_ms` (an
    hour), `lines_per_second` (3); `host_map_bytes` is 4 MiB by default (was 16), and a
    `host_map_upload_rate` that only just fitted `host_map_upload_ms` is refused at the start.
  - `crates/h3-server/shipped-summaries.txt` with `shipped::summary_hash`: `original_data` checks it
    (`--print-summaries` prints it anew after a change of `MapSummary`).
  - **Yours:** `<data>/void/` has no bound and a client can push replays out of the archive by their count.
    **To weigh:** a host's list goes under the message rates (the 159 shipped maps are 69 messages:
    about seven seconds until a guest has it whole); its pieces outside them, as an upload's are,
    would show it at once.
- 2026-12-22 (the adventure lane, E12 T37, `shared/e12-t37`, `cross-lane` with the user's
  consent (E12 decision 89); **changed in your crate, for your review; nothing to do**): two
  fix-optional quirk flags for the original computer's own map rules,
  `quirk.adventure.computer_moves_into_the_fog` (`COMPUTER_MOVES_INTO_THE_FOG`, `QuirkFlag(94)`,
  ADV-QUIRK-89) and `quirk.adventure.computer_takes_from_allies` (`COMPUTER_TAKES_FROM_ALLIES`,
  `QuirkFlag(95)`, ADV-QUIRK-90), the registry's 96 positions, on in `faithful`, off in
  `strict-fixed`; no code reads them before E12 T38 and T41; moved `faithful`'s core hash
  (0xa9a25bc40a5d6548 → 0xcc8b571ff7f40c08); `strict-fixed`'s, the synthetic
  pack's and every part hash unchanged. In your crate:
  `tests/record.rs`' pin of the faithful core hash, and the 179 golden adventure replays'
  `ruleset_hash` headers your tests read. `docs/06-security.md` has increment 4's section. The
  protocol steps come with E12 T39, T40 and T44, each with its own note here.
- 2026-12-21 (the map-client lane, E24 M8 T7b2b, `map-client/e24-m8-t7b2b`, **#1758**, `cross-lane`
  with the user's consent; **changed in your crates, for your review; nothing to build**): Begin on
  the wire (design-m8 §8.44), **protocol v151**. `h3-protocol`: `SetupBegin`, five refusals,
  `GoodbyeReason::NoColour`, `SetupView::beginning`, the setup core's `begin`, `begun` and `resume`,
  `Lobby::begin_setup`. `h3-server`: an upload has a purpose (`upload::Purpose`), the setup's
  thread judges the file and turns into the whole game's (`whole::Prepared::run`, which
  `Hosting::host` now calls with nobody bound: the first seats may come with the thread),
  `registry::begin_setup`, `ToGame::Begin` and `File` (a battle and a whole game answer
  `NoSuchGame`). `docs/06-security.md`'s lines in #1757.
- 2026-12-21 (E28's refinement, CLT-Q188; **with E28 M2 or E21 M2, whichever comes first, once for both**): one protocol step: a ladder's terms (the accept time, the grace, the pauses, the bot's wait, the ruleset, the scenarios), the opponent's name and rating after both accepted, the opponent's absence and the grace left, a paused game's due time, giving up a ranked battle; an example ladder on the `base` pack (today's is on the synthetic one, which no client can draw). Later, E28 M4: the mDNS announcement (ADR-0021 point 6 amended, the crate the user's).

- 2026-12-21 (the map-client lane, E24 M8 T7b2a, `map-client/e24-m8-t7b2a`, **#1747**, `cross-lane`
  with the user's consent; **changed in your crate, for your review; nothing to build**): a game
  in setup begun, off the wire (design-m8 §8.43; protocol v150 stays). `h3-server`:
  `whole/begin.rs` (new: `Choices`, the file's own summary), `host::begin`,
  `registry::begin_host_map` (called by T7b2b's Begin; tests alone now), `MapOffer::seated`,
  `Refused::OtherMap` (`BadChoice` on the wire until T7b2b). **Every whole game's journal** now
  holds its players' choices in its first line's replay (before, only with a computer's colour
  named; `GAME_JOURNAL_FORMAT_VERSION` unchanged, older journals read as before), and
  `Prepared::restored` builds its setup from them (`Replay::setup`; before, their human flags
  alone).
- 2026-12-21 (the adventure lane, E12 T35, `shared/e12-t35` and `adventure/e12-t35`,
  `cross-lane` with the user's consent (E12 decision 79); **changed in your crates, for your
  review; nothing to do**): ADV-QUIRK-88 (`quirk.adventure.world_view_hero_hides_object`,
  `QuirkFlag(93)`, fix-optional: on in `faithful`, off in `strict-fixed`). The shared branch:
  `h3-server`'s `tests/record.rs` pin of the faithful core hash (0xb2c741512b0dece8 →
  0xa9a25bc40a5d6548) and the 179 golden adventure replays' `ruleset_hash` headers. The
  adventure branch: `AdventureState::world_view` takes the core ruleset too (`(core, part)`, as
  `monster_glance` does), so `session/game.rs`' `viewed` and the tests' `game_session.rs`
  (`world_viewed`) and `game_world.rs` pass `(rules.core(), rules.adventure())`. Under
  `strict-fixed` a hero's tile may hold two sights, the object's then the hero's (the wire's
  doc of `WorldView::sights` amended); the wire's shape is unchanged, no version moved.

- 2026-12-21 (the map-client lane, E24 M8 T7b1, `map-client/e24-m8-t7b1`, **#1743**, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): the setup phase
  (design-m8 §8.42 and its "As built"; MCL-Q113 (a), Q114 (a)), **protocol v150**. `h3-protocol`:
  `wire::setup` (new), nine client and three server messages, four refusals, `Games`' `setups`,
  the pure core `setup.rs` (new), the lobby's setups in its limits, the gate's login rule.
  `h3-server`: `setup.rs` (new, the thread; `Bound` kept for T7b2's Begin), `registry::open_setup`
  and `bind_setup`, the routing in `net.rs`, `[limits] setup_list_entries`, `setup_durations`,
  `setup_ms`, the test client's methods, `tests/setup.rs`; two traps in your `TRAPS.md`. The
  worker's provisional calls are listed in §8.42's "As built" for your remarks (in this inbox or
  the pull request); one known gap: a joiner's queue is not bounded against a full list (a
  hostile host's 512 × 4 KiB pieces reach `outbound_bytes`). `docs/06-security.md`'s lines in
  #1742. T7b2 (Begin on the server) follows on the same seam.
- 2026-12-21 (the map-client lane, E24 M8 T7a, `map-client/e24-m8-t7a`, docs only; **for your
  review before T7b, nothing to build**): the original's network entry read (design-m8 §8.40: the
  scenario screen's 32 network messages, who may send each) and **a setup phase for your lobby
  proposed** (§8.41): a whole game opened in setup by its host (a name, no map file, no seats yet:
  a new `Phase::Setup`, listed with its name, host and slots), joined by id into a slot, its state
  (the colours' records, the difficulty and turn duration, the host's selection) told whole at
  each change; the guests' town, bonus and hero requests checked against the sender's own record
  and the map (the original trusts them from any machine); the host's choices checked as the
  host's; the chat in setup; Begin: the conditions, the selected map uploaded through
  `UploadMap`'s pieces and checked, the records made the engine's `GameSetup` on your side,
  each coloured slot seated with its token. `CreateMapGame` and `UploadMap` with fixed seats
  stay. Built by the map-client lane at **T7b** in `cross-lane` pull requests (the user's consent
  each), `docs/06-security.md`'s lines in a `shared/` one; open questions MCL-Q113 (what the
  guests see of the host's maps) and MCL-Q114 (the host leaving: the original passes the role
  on) decide its shape. Your remarks on §8.41 are welcome in this lane's inbox before then.

- 2026-12-21 (the adventure lane, E12 T34c, `adventure/e12-t34c`, `cross-lane` under E12
  decision 72; **changed in your crates, for your review; nothing to build**): three new golden
  adventure replays on the rewritten `e12-magi-36.h3m` (`magi-visions-s1`, `magi-disguise-s1`,
  `magi-world-s1`: Visions' level and quick views, Disguise's views, View Earth's and View Air's
  world views); the exact counts `the golden adventure replays` 180 → 183 in `h3-protocol`'s
  `tests/game_fold.rs` and `tests/game_session.rs` (`restores`) and `h3-server`'s
  `tests/record.rs`. `game_session.rs`' expected events now build each world view the player is
  shown (`world_viewed`: the engine's `world_view` of the player packed by
  `map::game::world_view`, as `session::game::viewed` does without pictures): `magi-world-s1` is
  the first golden that casts View Earth and View Air. No version moved.
- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1a, `map-client/e24-m6-t6c1`, `cross-lane` with the
  user's consent; **built in your crate; for your review, nothing to do**): **protocol v149**,
  the tavern's rumour as a query beside the Thieves' Guild: `wire::game::GameQuery::Rumour`
  answered by `GameAnswer::Rumour` (`wire::game::Rumour`: `Text { row }`, `Map { index }`,
  `Leader { statistic, player }`, `GrailRegion { region, underground }`, `GrailTerrain { terrain }`;
  `LeaderStatistic`), mapped by `map::game::rumour` from `h3_game::rumour` (GAM-RUM-005: a human
  player whose tavern may open, else none). Not in the observation, no event, no fold change.
  Tests: `tests/game_query.rs` (`the_rumour_is_the_engines_for_the_asking_player` over the
  goldens, `a_rumour_goes_by_its_kind_and_numbers`), `tests/wire.rs`' lists. `h3-server` needs no
  change.

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` with the user's
  consent; **changed in your crate, for your review; nothing to build**): **protocol v147**,
  View Earth's and View Air's world view (ADV-INF-010, -011; E12 decision 76):
  `AdventureEvent::WorldViewed { hero, spell, mastery, view }` (`wire::game::world`: `WorldSpell`,
  `WorldView`, `WorldSight`, `SightKind`, `WorldGround`, `FlatObject`, `WorldPictures`,
  `WorldObject`). The engine's event holds no view: `session::game::told_events` builds it for the
  viewer from the game after the command (`viewed`, beside the score and the texts: the cast
  changes nothing it reads) and adds `Painter::world`'s pictures of Expert Earth's ground (kept by
  nobody, as the puzzle's). `map::game::world_view` packs the ground as the pictures are packed
  (`pack_pictures` now generic). The fold changes nothing. Tests: `tests/game_world.rs` (new),
  `game_event.rs`' round trip. `docs/06-security.md`'s line for it is T35's (`shared/`).

- 2026-12-16 (the map-client lane, E24 M8 T6c stages 2 and 3, `map-client/e24-m8-t6c`,
  `cross-lane` with the user's consent; **changed in your crates, for your review; nothing to
  build**; the pull request to come, design-m8 §8.39): **protocol v148** (master's v146 kept).
  Quick Combat as the original's mark (GAM-BAT-017): `GameCommand::QuickCombat { on }` (a seat's
  setting at any time, out of its turn too, never in `GameTurn`), `GameEvent::QuickCombatSet`,
  `GameObservation::quick_combat`, `BattleStarted::hidden`, their mappings and fold; a day's
  settings counted against `[limits] commands_per_turn` (`bounds.rs`' `Counted::Setting`,
  `TurnLimit`). Auto Combat over the wire (MCL-Q98 (b) refined): `ClientMessage::GameAuto { seq,
  cast }` and `GameAutoAnswer { seq, ok }`, `ServerMessage::GameAsked { n, seq, question }`
  (`wire::game::GameQuestion`), `GameReject::QuestionOpen` and `NoQuestion` (`NotHost` reused);
  `Bot::human` (a default method: `RandomBot` unchanged; `Asking`), implemented by `whole.rs`'
  `ComputerBot` (`h3_battle_ai::Decision::human`, all-seeing, with the facts the session gives);
  `session/game/auto.rs`: the seat's request played as its numbered command, the question kept by
  the session, a hidden battle's human sides played by the host as the players' commands
  (`drive`'s new step 4), a human side's run-out by `Bot::human` without the question (MCL-Q111
  (a')), an open question answered as its Cancel at a run-out (MCL-Q110 (a)). Tests:
  `h3-protocol`'s `tests/game_auto.rs`, `h3-server`'s `tests/whole_auto.rs`. Proposed lines for
  `docs/06-security.md` in `E24-log-m8.md`'s "M8 T6c" (stage 3), for the shared pull request.

- 2026-12-16 (the adventure lane, E12 T32, `adventure/e12-t32`, `cross-lane` with the user's
  consent; **changed in your crates, for your review; nothing to build**): **protocol v146**, the
  hero quick view (ADV-INF-007, GAM-TEM-004 amended): `wire::game::HeroQuickView` (`level` 0 to 2,
  `stacks`, `facts: Option<QuickFacts>`, `army`) in `HeroInfo::quick`, replacing `HeroInfo::army`;
  `GameEvent::HeroGlanced { player, hero, level, facts, slots }` and one `HeroStackGlanced {
  player, hero, stack, slot }` per stack, replacing `HeroStackSeen`, told after a command's other
  events to each viewer whose view changed or who newly sees the hero. The fold (`fold.rs`) skips
  a hero the view does not hold yet (a newly explored one's view comes in its reveal); a meeting's
  ally's army and a gift's `StackChanged` go into the quick view's army. `h3-server`'s 206 lib
  tests and `h3-protocol`'s 286 pass (the golden replays through the session and the fold).

- 2026-12-16 (the ai lane, E31 T6f2, `ai/e31-t6f2`, `cross-lane` with the user's consent, AI-Q90;
  **changed in your crates, for your review; nothing to build**): the offer's `Computer` now also
  names the handed-over colours' computer player: `Fair` (the default) the fair variant
  (`h3_game::computer::choose_fair`, on its player's world), `AllSeeing` the faithful `choose`.
  `GameSession::computer(computer, seed, variant, out)` takes it (`h3_game::computer::Variant`,
  the faithful before a host names one); `h3-server`'s `whole::variant` maps the offer's kind
  beside `ComputerBot`, at each hosting (a restore's journaled memories go on in the offer's
  variant: an operator who switches an offer's computer between a stop and a restore hands them
  over). No wire change, no protocol version; the lobby's `Computer`, the configuration's docs and
  `docs/06-security.md`'s whole-game line say so. The protocol's tests pass the faithful variant
  but `game_players.rs`' first, which runs both.

- 2026-12-16 (`map-client-sub1`, E24 M6 T5f2, `map-client/e24-m6-t5f2`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): **protocol
  v145** (E09 T92a and E12 T31 took v143 and v144): `GameQuery::CastTargets { hero, spell }` answered by
  `GameAnswer::CastTargets { hero, spell, targets, refused }` (`map/game/query.rs`: the targets
  of `h3_game::legal_cast_targets` by `pos`, the refusal before them of
  `h3_game::cast_target_refusal` by `cast_reject`, now public and re-exported from `map::game`),
  asked as the map's spell book closes on Scuttle Boat, Dimension Door or Town Portal from
  Advanced; wire, mutation and query tests (`a_hero_s_cast_targets_are_the_engines_for_the_asking_player`).
  And by `shared/e24-m6-t5f2-door-quirk` (ADV-QUIRK-86 registered, which merges first):
  `h3-server`'s `tests/record.rs` pin of the faithful core hash (master's 0xd5626d0974be8038 →
  0xb2c741512b0dece8); `docs/06-security.md`'s "A cast's targets".

- 2026-12-16 (the adventure lane, E12 T31, `adventure/e12-t31`, `cross-lane` with the user's
  consent; **in your paths, for your review, nothing to do**): **protocol v144**:
  `wire::game::GameQuery::Monster { hero, at }` answered by `GameAnswer::Monster { hero, at,
  glance }` (`wire::game::MonsterGlance { count, answer }`, `GlanceAnswer { Fight, Flee, Join,
  JoinForGold { price } }`; `map::game::glance`): what Visions shows of a wandering monster by the
  player's hero (`h3_game::monster_glance`, ADV-INF-006), at any time; none, every failure alike.
  Not recorded (queries are not), so no fold, golden or count pin moved. Tests: `game_query.rs`
  (the mapping; the golden replays' start, every hero's owner and another player, the wire's
  answer the engine's), `wire.rs` (the query and three answers round-trip).

- 2026-12-15 (the adventure lane, E12 T30, `adventure/e12-t30`, `cross-lane` with the user's
  consent; **in your paths, for your review, nothing to do**): Visions' reach is told
  (`h3_game::visions::Moved`: after a command, each viewer's `TownChanged`/`GarrisonChanged` whose
  top level the change of its Visions' reach flipped, unless the command told it at that level).
  `TWN-STUB-13` is lifted: `tests/game_fold.rs` drops `VISIONS` from the "garrisons" and "town
  owner facts" parts (the gate passes over the golden replays without it), `wire/game/fold.rs`'s
  module doc and two comments say so. No wire type, version or count pin moved.

- 2026-12-15 (the town lane, E09 T92's audit, `town/e09-t92`; **a red `master` run, for you to look
  at**): CI on `master` d89d94b (#1679's merge) failed in `gates` at `h3-server`'s
  `tests::bounds::a_restored_game_past_a_lowered_limit_is_void` (`bounds.rs:79`); the runs from
  #1687's merge on are green with no change to that test, so it looks flaky (timing or an
  order-dependent limit). Not reproduced by the town lane.

- 2026-12-15 (the adventure lane, E12 T28b, `adventure/e12-t28b`, `cross-lane` under E12
  decision 69; **changed in your crates, for your review; nothing to build**): **protocol v142**:
  `wire::game::DaySpells` gains `visions` and `disguise` (`Option<u8>`, the levels a hero's
  Visions and Disguise casts set for the day; ADV-INF-004), mapped in `map/game/event.rs`'
  `day_spells`, folded as Fly's (the own hero view's `spells`, `DaySpellsChanged`; its owner's
  alone). The adventure state hash v36 moved every golden's hash lines (183 re-recorded from their
  commands, nothing else moved): `h3-server`'s `tests/record.rs` pins of `army-dialog-s1`
  re-pinned (checkpoint `0x770de9586467e07c`, final hash `0x7b3a72f1d78aac43`). Tests:
  `game_event.rs` and `game.rs` map both levels, `game_fold.rs` folds them.
- 2026-12-15 (the town lane, E09 T91e, `town/e09-t91e`, `cross-lane` with the user's consent;
  **changed in your crate, for your review; nothing to build**): **protocol v141**: a town's
  creatures by its town part's lines and steps (E09 design §169, ADR-0031 point 7).
  `wire::game::TownBuildings::available` is a `Vec<u16>` of the part's creature indexes and
  `Week::Of::creatures` a `Vec<Option<u16>>` of the line's steps to its last, at least two
  (`h3_towns::WeekKind::steps`; `Week` is no longer `Copy`: the fold clones it); the town
  screen's lists come from `h3_game::Counts`. A SoD game's JSON is byte-equal (14 and 2 entries);
  postcard's test round trip only. Tests: `tests/wire.rs` pins the week's JSON, `game_event.rs`
  maps a 3-step week, `game_query.rs` a 24-index screen; the fold gate passes unchanged.
- 2026-12-15 (the adventure lane, E12 T27b, `adventure/e12-t27b`, `cross-lane` with the user's
  consent; **changed in your crates, for your review; nothing to build**): three new golden
  adventure replays on the new fixture map `e12-magi-36.h3m` (`magi-eye-s1`, `magi-hut-s1`,
  `magi-cover-s1`: an Eye's message, a Hut's reveal, a Cover's hide inside a move with an enemy's
  lost sight of a hero, three teams); the exact counts `the golden adventure replays` 177 → 180 in
  `h3-protocol`'s `tests/game_fold.rs` and `tests/game_session.rs` (`restores`) and `h3-server`'s
  `tests/record.rs`.

- 2026-12-14 (the map client lane, E24 M8 T5c1, `map-client/e24-m8-t5c1`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; one more for you to fix**): a timed
  game's first clock reading (`GameSession::elapse` → `tell_clocks`) told every viewer its clock,
  a seat not joined yet too, so each seat's record began with a `GameClock` before its
  `GameSnapshot` (against `Viewer::post`'s "a record begins with a snapshot" and the wire's
  "`GameClock` after a join's snapshot"); the map client's window refused such a record (no timed
  server game had opened in it). Now `tell_clocks` skips a viewer told nothing yet (`n == 0`), its
  first snapshot telling its clock; `tests/game_clock.rs`'
  `a_paused_game_and_one_not_started_count_nothing` checks it. No wire type, number or journal
  entry changed; a timed game's records begin one message later. **For you:** `SetSpectators`
  before the start posts `GameSpectators` to every other viewer, one told nothing yet too (its
  `GameJoined` tells it anyway, so the post is not needed there): the same break of the record's
  first message (E24 design-m8 §8.31).

- 2026-12-14 (the adventure lane, E12 T25's session; **for you to look at, a flaky test**): CI's
  full verify on `master` 9933b18 (run 49393995222, job `gates`) failed once on
  `h3-server`'s `tests::host_map_kept::a_custom_maps_replay_keeps_it_beside_and_its_stored_file_goes_with_the_last_journal`
  (`host_map_kept.rs:130`: the stored map `4f2981b84e5b213d.h3m` still listed after the game's last
  journal closed); the same code's test step passed in a sandbox. It reads as a race between the
  game's end and the check (a file removed after the journal's close); nothing of E12 T24b's touched
  the server.

- 2026-12-14 (`map-client-sub2`, MCL-Q311 (a)): **done by E09 T92a** (`town/e09-t92`, protocol
  v143): `h3_game::GameState::start_events` keeps day 1's start whole; the session's `opening`
  sends each viewer its projection in the new `ServerMessage::GameStartEvents` (told, not folded)
  after its `GameSnapshot`.
- 2026-12-14 (the map client lane, E24 M8 T5b2c4a, `map-client/e24-m8-t5b2c4a`, `cross-lane` with
  the user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v140**, the chat (MCL-Q102 (a); design `docs/epics/E24-design-m8.md` §8.29):
  `ClientMessage::Say { to, text }` (a seat's line to everyone, or a whisper to one player),
  sent on by `session::game::chat` (`GameSession::say`) as `ServerMessage::Said { from, whisper,
  text }` to the connections holding the addressed other seats, unnumbered, unrecorded, never
  journaled; `Refusal::BadLine` for a text that is no line (`wire::is_line`: 1 to
  `wire::LINE_CHARS`, 126, characters, no control character) or a `to` that is not another player;
  `GameRejected { NotSeated }` numbered 0 from a connection without a seat, the battle session's
  and `net.rs`' `unbound` too. No bound of the chat's own (the connection's rate); spectators get
  no line (*provisional*). Tests: `tests/game_chat.rs`, `wire.rs`, `session.rs`. The security doc's
  "Hosted games" names it (the session's `shared/` pull request).

- 2026-12-14 (the adventure lane, E12 T23, `shared/e12-t23`, `cross-lane`, E12 decisions 16, 17;
  **in your paths; for your review, nothing to do**): two fix-optional quirk flags,
  `quirk.adventure.visions_popup_no_easy_raise` (`VISIONS_POPUP_NO_EASY_RAISE`, `QuirkFlag(90)`,
  ADV-QUIRK-82) and `quirk.adventure.disguise_to_allies` (`DISGUISE_TO_ALLIES`, `QuirkFlag(91)`,
  ADV-QUIRK-83), the registry's 92 positions, on in `faithful`, off in `strict-fixed`, no code reads
  them before E12 T31 and T33, moved `faithful`'s core hash (the SoD set) `0x068bfd0b307f4466` →
  `0xd0974f1504391ae2`; `strict-fixed`'s, the synthetic pack's and every part hash unchanged; the
  core ruleset hash version stays v55. In your crate: the record test's pin (`tests/record.rs`, the
  header's `ruleset_hash`).

- 2026-12-11 (the town lane, E09 T90a, `town/e09-t90`, `cross-lane` with the user's consent;
  merged with T90b's `TownCommand::Switch`; **changed in your crate, for your review; nothing to
  build**): protocol **v139**: `GameQuery::TownScreen { town }` answered
  `GameAnswer::TownScreen` (`wire::game::TownScreen`: the ship, each index's growth, the owner's
  Statue share, the Legion by level, the owner's dwellings by index; TWN-VEW-008, E09 decision
  327), `map::game::query`'s arm and `map::game::town_screen`; answered for the town's owner and an
  ally's visiting player alone (`docs/06-security.md`, "The inbox's other town rules"). The server
  forwards it as every query (no `h3-server` change). Tests: `game_query.rs` (the answer the
  engine's over the golden replays, its parts), `wire.rs`' round trip. T90b on the same version:
  `TownCommand::Switch { town }` (TWN-GLD-005: the town screen's switch, its heroes learning where
  a visitor stands; refusals `UnknownTown`, `NotOwner` as `Open`'s, no new event), both maps'
  arms, `game_command.rs`' round trip; the journal's word `town switch <town>` (replay format
  v40).

- 2026-12-11 (`map-client-sub1`, E24 M6 T5d1, `map-client/e24-m6-t5d1`, `cross-lane`,
  MCL-Q216; **for your information; nothing to build**): an accepted Summon Boat that fails with
  `CastFailure::NoBoat` now spends no spell points: its `SpellCast` and `CastFailed` come with no
  `HeroChanged` after them (no wire change, no version bump; the wire's `CastFailure` docs say
  so).

- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`, `cross-lane` with the user's
  consent, E12 decision 57; **changed in your tests, for your review; nothing to do**): three new
  golden adventure replays (`quests-hut-s1`, `quests-monster-s1`, `quests-guard-s1`, on
  `fixtures/maps/e12-quests-36.h3m`): `h3-protocol`'s `tests/game_fold.rs` (`golden`) and
  `tests/game_session.rs` (`restores`) and `h3-server`'s `tests/record.rs` count 177 (were 174);
  both crates' tests pass. Map import v39 (every golden's `import_version`); no protocol change.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`, `cross-lane`, the
  user's choice of the engine's damage at the task's start; **changed in your crate, for your
  review; nothing to build**): protocol **v138**: `wire::game::BookSpell::damage: Option<u32>`, a
  damage spell's damage as the book's description names it (`h3_game::BookSpell::damage`,
  GAM-SPL-002); `map::game::book_spell` takes `h3_game::BookSpell`. Tests: `game_query.rs`' (the
  handle and the damage), `wire.rs`' round trip.

- 2026-12-10 (the town lane, E09 T89a, `shared/e09-t89a`, `cross-lane` with the user's consent;
  **changed in your crate, for your review; nothing to do**): two fix-optional quirk flags,
  `quirk.town.computer_town_exchange` (`COMPUTER_TOWN_EXCHANGE`, `QuirkFlag(88)`, TWN-QUIRK-40: the
  original computer's artifact exchange in its own town) and
  `quirk.town.capture_clears_for_human` (`CAPTURE_CLEARS_FOR_HUMAN`, `QuirkFlag(89)`, TWN-QUIRK-42:
  a capture's clear of the day's build mark by teams); the registry's 90 positions; on in
  `faithful`, off in `strict-fixed`; read on `town/e09-t89a`. `faithful`'s core hash (the SoD set)
  `0xe52558bfc834293f` → `0x068bfd0b307f4466` (`strict-fixed`'s unchanged; the core ruleset hash
  version stays v55). Your `tests/record.rs` pin moved with it. Nothing on the wire.

- 2026-12-10 (the town lane, E09 T88, `town/e09-t88`, `cross-lane`; **changed in your crate, for
  your review; nothing to build**): protocol **v137**: `wire::game::Town::name` is a `String`
  (always the town's name: the map's, else the one drawn at the new game, TWN-NAM-001) and
  `Town::listed: Option<ListedName { faction: u16, index: u8 }>` the drawn name's place in its
  record's list (`map/game.rs`' `town`; the round trip in `tests/game.rs`, the fold's "town
  pictures" part compares it). No event carries a name: `TownChanged`'s fold keeps the
  observation's. The game state hash v49 moved every golden's hash lines: `h3-server`'s
  `tests/record.rs` pins of `army-dialog-s1` re-pinned (checkpoint `0xf9271f319fcaa0a3`, final
  hash `0x693e013d84d62647`).

- 2026-12-10 (the adventure lane, E12 T17, `adventure/e12-t17`, `cross-lane` by E12 decision
  50, the user's consent; **changed in your crate, for your review; nothing to build**): protocol
  **v136** (E24 M6 T5b took v135): the viewer's quest log (ADV-QST-011), `GameObservation::quests`
  (`wire::game::QuestLogEntry`, `QuestMission`, `QuestMonster`, `CreatureCount`; a hut's reward the
  v134 `Reward`), and `ServerMessage::GameQuests { n, quests }`, posted after a command's
  `GameDetails` to each player whose log is not what it was last told (`Viewer::quests`, set by every
  snapshot; `map::game::quests` from the adventure alone): another player's completion removes a
  quest from a log with no event. The fold's `quests_told`; every branch in your tests
  (`game.rs`, `game_fold.rs`, `game_session.rs`'s `a_players_quest_log_is_told_when_it_changes`,
  `wire.rs`, `game_mutation.rs`, `game_bounds.rs`) and `h3-server`'s `tests/record.rs` (ignored).
  The record format is not bumped. No golden map holds a quest before E12 T19.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5b, `map-client/e24-m6-t5b`, `cross-lane` with the
  user's consent at E24 M6 T0; **changed in your crate, for your review; nothing to build**):
  protocol **v135**: `GameQuery::Book { hero }` answered by `GameAnswer::Book { hero, spells:
  Option<Vec<BookSpell>> }` (`BookSpell { spell, mastery, cost }`: each spell in the book of the
  asking player's hero on the map or in a garrison of its towns, with its mastery and cost on the
  ground under the hero; `h3_game::GameState::book_spells`, GAM-SPL-002), at any time, none for
  another's hero; `map::game::book_spell`. Tests: `game_query.rs`' answer over the golden
  replays, `wire.rs`' round trip, `game_mutation.rs`' queries (every hero's book). The user chose
  a query over a field of `HeroFacts` (the costs follow the ground, which `FactsInputs` does not
  hold).

- 2026-12-10 (the ai lane, E31 T5h, `shared/e31-t5h`, `cross-lane` with the user's consent,
  AI-Q72; **changed in your crate, for your review; nothing to do**): a fix-optional quirk flag
  `quirk.adventure.computer_bonus_first_six_colours` (`COMPUTER_BONUS_FIRST_SIX_COLOURS`,
  `QuirkFlag(87)`, the registry's 88 positions; AI-QUIRK-6: a computer player's day's movement
  bonus, ADV-MOV-014, for colours 0 to 5 alone, as `hero_max_land_movement` 0x4E4990 tests; on in
  `faithful`, off every colour's computer; read on `ai/e31-t5h`) moved `faithful`'s core hash (the
  SoD set) `0xd73c5ec87b1153bf` → `0xe52558bfc834293f`; `strict-fixed`'s is unchanged (an off flag
  sets no bit). No encoding change: the core ruleset hash version stays v55. Your
  `tests/record.rs` pin moved with it. Nothing on the wire.

- 2026-12-09 (the adventure lane, E12 T15a, `adventure/e12-t15a`, `cross-lane` by E12 decision
  50, the user's consent at ADV-Q73; **changed in your crate, for your review; nothing to build**):
  protocol **v134**: `OfferKind::Quest { reward: Option<Reward>, price: Vec<Amount> }` (a Seer's
  Hut's question; the wire `Reward` and `ResourceChange` mirror `h3_adventure::RewardRecord`, a
  resources mission's amounts the price), `AdventureEvent::QuestShown { hero, object_type, anchor,
  shown: QuestText }` and `QuestCompleted { hero, object_type, anchor }`, both to the visitor's owner
  alone and folded as `MessageRead` (nothing); every branch in your tests (`game.rs`,
  `game_event.rs`, `game_fold.rs`, `wire.rs`). E12 T17 maps the quest log (`GameObservation`) the
  same way; T15b adds nothing to the wire (`QuestText::Expired` is mapped).

- 2026-12-09 (the map-client sub-lane 1, E24 M6 T4b3a, `map-client/e24-m6-t4b3a`, `cross-lane`
  with the user's consent; **changed in your crate, for your review; nothing to build**):
  protocol **v133**: the session tells the visitor's owner its open meeting's ally's hero's facts
  (`map::game::met_facts`, `h3_game::hero_facts_of`) in the command's `GameFacts`, after its own
  heroes', when they are not what it last told (`Viewer::met`, kept apart from the own heroes'
  `FactsInputs` cache); nothing at the close, which ends them in the fold (`forget_met` drops the
  facts with the details); a snapshot inside the meeting holds them (`own_facts(&observation,
  met)` leaves them out of the own list). Tests: `game_fold.rs`, `game_session.rs` (a new one on
  `teams-conquest-s1`, the restore inside the meeting).

- 2026-12-09 (the map-client lane, E24 M8 T4b, `map-client/e24-m8-t4b`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v132** (E09 T83 took v131): `CreateMapGame` and `UploadMap` carry `computers` (players by index; the user: the
  creator names the colours the server's computer plays, built as the original's scenario screen
  builds them). `lobby::seats` checks them (`Refusal::BadComputers`: not another player of the map,
  or one twice; a host's map's at its last piece) and lists only the humans' seats open;
  `whole::Prepared::computers` builds them `PlayerSetup::human` false (the computer row of starting
  resources), the journal's first line keeps them as its replay's players (none written when every
  player is human: older journals read as before) and the archived replay holds them;
  `GameSession::join` starts the game once the humans' seats are held and refuses a computer's seat
  `HandedOver`, `open_seats` leaves them out, the start drives the system's steps (a computer
  acting first plays at once). **`seeds` is an operator's key now** (`[[map]]`, `[[host_rules]]`;
  the user's choice for the map client's runner on a real server): none by default, a warning at
  start for each (`whole::pinned_seeds`); ADR-0018 point 8 and `06-security.md` amended in
  `shared/e24-m8-t4b-seeds`. Tests: `tests/whole_computers.rs`, `game_players`' two, `lobby`'s one,
  `host_map`'s config. Design: `docs/epics/E24-design-m8.md` §8.17.

- 2026-12-09 (the adventure lane, E12 T14a, `adventure/e12-t14a`, `cross-lane` with the user's
  consent, E12 decision 51; **changed in your crate, for your review; nothing to do**): the
  adventure state hash v34 (the quests' block, last; `Holds::Quest` in the static map's objects,
  tag 12) and the adventure part v32 (the Seer's Hut's and the Quest Guard's kinds) moved every
  adventure golden's hash lines: your `tests/record.rs` pins of `army-dialog-s1` re-pinned
  (checkpoint `0x0100c2fd6c93db9e`, final hash `0xb26129576f9d446c`); the manifest's
  `adventure_state_hash_version` follows the constant. Nothing on the wire: the quests' facts and
  texts come with E12 T15 and T17 (decision 50).

- 2026-12-09 (the town lane, E09 T83b, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309, 312; **changed in your crate, for your review; nothing to do**):
  `h3_game::FactsInputs::of` and `is_of` take the rules (the facts now hold the owner's Grail
  buildings' morale and luck, TWN-GRB-002, so a build re-derives every own hero's facts):
  `session/game.rs`' three calls, `map::game::facts` and `tests/game_fold.rs` pass them. Protocol
  v131 on the branch (the T83a note below).

- 2026-12-09 (the town lane, E09 T83b, `shared/e09-t83b`, `cross-lane` with the user's consent, E09
  decision 311; **changed in your crate, for your review; nothing to do**): a fix-optional quirk
  flag `quirk.town.grail_any_visitor` (`GRAIL_ANY_VISITOR`, `QuirkFlag(86)`, the registry's 87
  positions; TWN-QUIRK-36: the Grail's building takes the Grail of the town's visitor whoever owns
  it, else its garrison hero, on in `faithful`; off the owner's visitor, else the garrison hero;
  read on `town/e09-t83` from T83b) moved `faithful`'s core hash (the SoD set) `0x0fade538de3250ff`
  → `0xd73c5ec87b1153bf`; `strict-fixed`'s is unchanged (an off flag sets no bit). No encoding
  change: the core ruleset hash version stays v55. Your `tests/record.rs` pin moved with it. Nothing
  on the wire.

- 2026-12-09 (the town lane, E09 T83a, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decision 309; **changed in your crate, for your review; nothing to build**; the pull request
  opens with T83b): protocol **v131** (#1561 and E24 M8 T3e1 took v129 and v130): `TownReject::Grail` replaced by
  `NoGrail` (the Grail's building is built now, TWN-GRB-001, refused while the town's hero
  carries no Grail); the round trip in `tests/game_command.rs`.

- 2026-12-09 (the map-client lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v130**, `ServerMessage::GameDetails { n, details }` (`wire::game::DetailsTold`: a hero with its
  details whole; `map::game::details_changed`; `docs/epics/E24-design-m8.md` §8.15): where T3c's
  kept inputs changed, `tell` posts each own hero whose details are not what they were when the
  player was last told, right after the `GameArmies`' place (769 frames, 1 225 heroes over the
  golden replays); the fold's `GameObservation::details_told`. **`SRV-STUB-7` and `-8` lifted,
  `-6` narrowed** to a tavern's heroes (the user's choice: the session frame over the events
  carrying them; the tavern pool's left, no view reads it); the fold test's spell points, artifacts
  and offered levels parts are exact, `game_session.rs` checks each frame's place,
  `tests/record.rs` takes it. `docs/06-security.md`'s list names it (`shared/e24-m8-t3e1-security`).
  `SRV-STUB-10` (a flagged object's production and boat tile) stays, deferred by the user until a
  view needs it.

- 2026-12-09 (the adventure lane, E12 T13b, `shared/e12-t13b`, `cross-lane` with the user's consent,
  E12 decision 49; **changed in your crate, for your review; nothing to do**): a fix-optional quirk
  flag `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`, the registry's 86
  positions; ADV-QUIRK-81: a Seer's reward that cannot be given is lost with the price, on in
  `faithful`, off in `strict-fixed`; no code reads it before E12 T15) moved `faithful`'s core hash
  (the SoD set) `0x1fd02fa65de7d89f` → `0x0fade538de3250ff`; `strict-fixed`'s is unchanged (an off
  flag sets no bit). No encoding change: the core ruleset hash version stays v55; the synthetic
  pack's unchanged. Your `tests/record.rs` pin moved with it. Nothing on the wire.

- 2026-12-09 (the map-client lane, E24 M8 T3d, `map-client/e24-m8-t3d`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v129**, `ServerMessage::GameArmies { n, armies }` (`wire::game::ArmyTold`,
  `map::game::armies_changed`; `docs/epics/E24-design-m8.md` §8.14): where T3c's kept inputs
  changed, `tell` posts each own hero whose army is not what it was when the player was last told,
  right after the `GameFacts`' place (141 frames over the golden replays); the fold's
  `GameObservation::armies_told`. **`SRV-STUB-9` lifted** (the user chose the session frame over
  the events naming the slot and the survivors); the fold test's armies part is exact,
  `game_session.rs` checks each frame's place, `tests/record.rs` takes it. `docs/06-security.md`'s
  list of what a player gets names it (`shared/e24-m8-t3d-security`).

- 2026-12-08 (the town lane, E09 T82a, `town/e09-t82`, `cross-lane` with the user's consent, E09
  decisions 307 and 308; **changed in your crate, for your review; nothing to build**; the pull
  request opens with T82b): protocol **v128** (#1546 and #1554 took v126 and v127): `AdventureCommand::Dig { hero }` and its refusals `AdventureReject::NotFullDay`,
  `BackpackFull`, `Water`, `NotDiggable` (the rejections' round trip 197);
  `AdventureEvent::Dug { hero, hole, at, found }` (`found` `None` outside the hero's team), folded
  as an object of the Hole's type drawn on `at` and the tile's `hole` (`Adventure::add_hole`). Your
  journal writes it as `<player> dig <hero>` (replay format v39). Run `cargo xtask verify-step
  coverage --scope server` on your next change there if CI's run on the pull request flags a
  region of the new fold.
- 2026-12-08 (the map-client lane, E24 M8 T3c, `map-client/e24-m8-t3c`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v127**, `ServerMessage::GameFacts { n, facts }` (`wire::game::FactsTold`, `facts_changed`;
  `docs/epics/E24-design-m8.md` §8.13): the session's viewer keeps the own heroes' facts it last
  told with what they were made of (`h3_game::FactsInputs`; every `GameSnapshot` sets both) and
  `tell` posts the heroes whose facts changed right after the `GameDecision`'s place, derived again
  only when the inputs are no longer the state's (derived anew every time they cost 5.2 times
  `apply` over the golden replays, so 22 %); the fold's `GameObservation::facts_told`.
  **`MCL-STUB-100` lifted** (the user chose this session frame as T3a's); the fold test's facts
  part is exact, `game_session.rs` checks each frame's place, `tests/record.rs` takes it.
  `docs/06-security.md`'s list of what a player gets names it (`shared/e24-m8-t3c-security`).

- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v126**, the map's own texts told with the event or question that shows them, never before
  (MCL-Q62 (a); `docs/epics/E24-design-m8.md` §8.12): `MapPictures::texts` (`MapTexts`, from
  `h3_map::texts`; `whole::map_texts` beside `map_pictures`), the painter's `Teller`
  (`session::game::texts`) filling `OfferKind::OpenBox`'s and `Fight`'s `text`, `MessageRead`'s,
  `EventFired`'s, `TimedEventFired`'s and `TownEventFired`'s in every frame that carries them;
  each text at most 4 KiB, a message's at most 64 KiB (a host's map is untrusted);
  `PicturesError::Text` for texts not of the map's static objects. `Fight`'s `guards`
  (`GuardsSeen`, MCL-Q84 (a)): a guarded artifact's question's first stack when it has no text.
  `AdventureEvent` is no longer `Copy`. `docs/06-security.md`'s list and ADR-0018 point 8 name the
  texts (`shared/e24-m8-t3b-texts`).

- 2026-12-08 (the ai lane, E31, AI-Q64; **a task for you, moved from the ai lane**): **E31's
  T5d2, the server's configured computer colours**, is yours now (the user, AI-Q64; it was the ai
  lane's `cross-lane` by AI-Q60). The computer part is built (T5d1, #1537): a game of
  connections plays every colour whose `human` is false by the original's computer player
  (`GameSession::computer`, `computer_plays`, `Mind`, its memory journaled), its battle sides the
  offer's computer's (AI-Q63). Left, all in your crates: the colours a game gives the computer
  from the start, with no seat, the game starting once the human seats are held. Found at its
  start (the user did not choose yet; ask): (1) **which colours** — the agent's recommendation:
  a map's computer-only colours always (the original lets no human play them; `MapOffer::build`
  now sets every player `human = true`, E16 M5 2a) plus those a `[[map]]` lists (a key such as
  `computers = ["blue", "tan"]`, at least one human seat left); a host's map its computer-only
  colours, the creator's own choice left to the network scenario screen (E24 M8 T7); (2) **the
  lobby's marks** — `MapOffer` and `MapGameInfo` naming them by player index (a host's map's game
  has no listed offer), `PROTOCOL_VERSION` next. What the session needs: `GameSession::new` gives
  a non-human colour no seat (`join` refuses it, not `HandedOver`: `NoSuchSeat`, or a refusal of
  its own; `CreateMapGame`'s `player` too), `held` counts the human seats only, `open_seats`
  lists none of them, and **the start drives** (the join that starts the game calls `drive`
  before the turns: a computer Red acts first; today only a running game drives). The journal's
  first line keeps the colours (`Replay::players = PlayerChoices::of(&setup)` in
  `Prepared::start`, `set_over` at a restore, `end::verify` from the journal's rather than the
  offer's setup), so an operator's later change of the list moves no hosted game.
  `docs/06-security.md`'s whole-game point ("every player of the map a seat … no computer
  player and no empty seat before E13") changes with it (`shared/`); the client and map-client
  lanes' inboxes for the lobby's marks. Nothing of the ai lane's waits on it.

- 2026-12-08 (the town lane, E09 T81b1 and T81b2, `town/e09-t81`, `cross-lane` with the user's
  consent, E09 decisions 305 and 306; **changed in your crate, for your review; nothing to
  build**): protocol **v125** (#1540 and #1542 took v123 and v124): `GameObservation::obelisks` (`ObeliskCount`, v of
  n) with its fold (a marking `ObeliskVisited` adds one; the fold gate's part `obelisks`);
  `GameQuery::Puzzle` answered `GameAnswer::Puzzle` (`wire::game::Puzzle`: the count, faction,
  pieces, each view tile by its place as a code); `Puzzle::pictures` (`PuzzlePictures`: the shown
  tiles' terrain pictures, the decoration drawn there by its place in the view, its templates),
  filled by `GameSession::query` from the session's `Painter::puzzle` at
  `h3_game::puzzle_origin`, never on the wire (decision 284). `TWN-STUB-26` marks
  `Painter::puzzle`: the decoration by its masks' tiles and anchor until the host gives the
  session the templates' `.msk` (the map-client lane's note).

- 2026-12-08 (the adventure lane, E12 T9b, `adventure/e12-t9b`, `cross-lane` with the user's
  consent (E12 decision 37); **changed in your crates; for your planning, nothing blocks**):
  protocol **v124**, the host's take-over (GAM-END-009, the hand-over's reverse):
  `wire::game::SystemCommand::TakeOver { player }` (a computer's colour made human, the system
  actor's alone), its refusal `GameReject::Human` and `GameEvent::PlayerTakenOver` (public,
  folded into `Player::human`; `map::game` both ways, `tests/game_command.rs`, `game_event.rs`,
  `game_fold.rs`). No session issues it yet: a loaded game whose seat a person takes (the client
  lanes' hot-seat load, CLT-Q160 (a), CLT-Q170 (a)) journals it as the system's command, as
  `resign` does `HandOver`; from then the colour gets `GameTurn`s and your computer player stops
  playing it. The golden adventure replays are 169 (`towns-takeover-s1`): `game_fold`'s and
  `game_session`'s counts and `h3-server`'s `tests/record.rs` bumped.

- 2026-12-08 (the map-client lane, E24 M8 T3a, `map-client/e24-m8-t3a`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v123**, `ServerMessage::GameDecision { n, decision }` (`docs/epics/E24-design-m8.md` §8.11):
  the session's viewer keeps the decision it last told (every `GameSnapshot` sets it) and `tell`
  posts the player's projected decision (`map::game::decision`, the engine's `h3_game::decision`)
  after the events, the battle's last snapshot and the reveal whenever it differs; the fold's
  `GameObservation::decision_told`. **`SRV-STUB-5` lifted** (the user chose this session frame over
  the engine's part events of SRV-Q27 (2)); the fold test's decision part is exact,
  `game_session.rs` checks each frame's place. `docs/06-security.md`'s list of what a player gets
  names it (`shared/e24-m8-t3a-security`). The other fold stubs stay (T3c to T3e).
- 2026-12-08 (`map-client-sub2`, E24 M7 T4d1, `map-client/e24-m7-t4d1`, `cross-lane` with the
  user's consent; **changed in your crate, for your review; nothing to build**): protocol **v122**,
  `wire::game::TownBuildings::water` (whether the town has a boat spot, the engine's
  `TownBuildingsView::water`, MCL-Q305): `map::game::town_buildings` maps it, the fold keeps it
  with the rest of a `TownChanged`'s buildings; the tests' hand-built views name it.
- 2026-12-08 (the map-client lane, E24 M8 T2c3b, `map-client/e24-m8-t2c3b`, `cross-lane` with
  the user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v121**, a custom map's fetch after its game (`docs/epics/E24-design-m8.md` §8.10):
  `ClientMessage::FetchMap` (a whole game's seat, once over) and `FetchArchivedMap` (a listed
  replay's id), both answered `ServerMessage::MapFile` (base64, whole in one frame);
  `GameReject::NoMapFile`, `Refusal::NoMapFile`; `GameSession::publish_replay` now takes the map
  (`None` for a shipped map's or an offer's game); `upload::map_file_frame`. In `h3-server`:
  `whole::end` publishes the file the game verified against unless shipped or past the bound;
  `host::Store::serves`, `within` (`Store::new` takes the bound); `registry::replay_map`,
  `net::archived_map`. **A default changed**: `[limits] host_map_file_bytes` is 1 MiB (was
  `h3_map::Limits`' 4 MiB), and the configuration refuses a bound whose `MapFile` frame would not
  fit `outbound_bytes` (an operator raising one raises the other). `06-security.md`'s point "A
  host's map" and ADR-0018 point 11's default in the session's `shared/` pull request.
- 2026-12-08 (the adventure lane, E12 T8c, `adventure/e12-t8c`, `cross-lane` with the user's
  consent; **changed in your crates, for your review; nothing to build**): two new golden
  adventure replays (`sanctuaries-visit-s1`, `sanctuaries-flight-s1`), so the exact counts in
  `h3-protocol`'s `game_fold` and `game_session` and `h3-server`'s `record` are 168 (were 166);
  every golden's `import_version` is 36 (`record.rs` reads it symbolically).
- 2026-12-08 (the map-client lane, E24 M8 T2c3a, `map-client/e24-m8-t2c3a`, `cross-lane` with
  the user's consent; **changed in your crate, for your review; nothing to build**; no protocol or
  journal change): the shipped maps' table and what keeps a stored map
  (`docs/epics/E24-design-m8.md` §8.9). `crates/h3-server/shipped-maps.toml` (the base game's 161
  copies by file name and content hash) and `h3_server::shipped`, checked and printed by
  `examples/original_data.rs` (your scope's `--with-original-data` runs it); `whole::host::Store`
  in `game::Stores` (`keep`: the map's store and the journal's creation one step under its lock;
  `release`: the file goes when no live or void journal names it, `journal::whole::named_map`;
  `sweep` after the restore; `beside`: a custom map hard-linked or copied as `<id>.h3m` beside its
  archived replay, never a shipped one's); `whole::end` puts it there before the replay;
  `archive`'s trim drops it with its replay, its load removes one without. **A trap for your
  `TRAPS.md`**: a whole game's journal that leaves `<data>/whole/` without a void journal calls
  `Prepared::released` (an archive, an abandon, `shut_down` of a game that never started, a
  failed creation), or its host's map stays until the next start's sweep. `MCL-STUB-30` lifted;
  T2c3b adds the fetch (the next protocol version).
- 2026-12-08 (the map-client lane, E24 M8 T2c2b, `map-client/e24-m8-t2c2b`, `cross-lane` with
  the user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v119**, the rules for hosts' maps in the lobby (`docs/epics/E24-design-m8.md` §8.8):
  `wire::game::HostRules` (a `MapOffer` but the map), `ServerMessage::Games`' `host_rules`;
  `map::game::host_rules`, and the rules' identity (packs, profile, options, core hash) now one
  function shared by `manifest`, `map_offer` and `host_rules`; `Lobby::new((offers, maps,
  host_rules), limits)`; `whole::host::HostRules::info` built at start, `whole::computer`; the
  test client's `host_rules`. Your trap on a ruleset's identity on the wire names `HostRules` too.
- 2026-12-08 (the adventure lane, E12 T8b; **yours to look at, a flake seen again**): CI run
  47908852515 on #1509 (E12 T7, 2026-12-07) failed once in `h3-server`'s
  `tests::clock::a_level_up_is_answered_by_its_default_at_its_limit` (`clock.rs:430`,
  `begun.elapsed() >= 800 ms`) and passed on the re-run: the wall-clock family the F5 note below
  names (still open).
- 2026-12-07 (`map-client-sub1`, E24 M6 T3b3, `map-client/e24-m6-t3b3`, `cross-lane` with the
  user's consent; **in your paths; for your review**): `h3-server`'s `tests/record.rs` literals
  follow the re-recorded `army-dialog-s1` (core ruleset hash 0x1fd02fa65de7d89f, its checkpoint
  and final hash): every hero record wears the Catapult since game state hash v48 (GAM-HER-001).

- 2026-12-08 (the map-client lane, E24 M8 T2c2a, `map-client/e24-m8-t2c2a`, `cross-lane` with
  the user's consent; **changed in your crates, for your review; nothing to build**): protocol
  **v118**, a host's map uploaded (`docs/epics/E24-design-m8.md` §8.7): `ClientMessage::UploadMap`,
  `MapPiece` (base64, `h3_protocol::upload`), `ServerMessage::UploadReady`, ten `Refusal`s (the
  map's kinds, the upload's); `h3_server::upload` and the connection's task (`net.rs`: an upload's
  pieces outside the message rates, the read paced by `[limits] host_map_upload_rate`,
  `host_map_upload_ms`, places by `host_map_uploads` and `host_map_uploads_per_address`, the
  lobby's deadline waiting while it uploads); the acceptance off the task, then
  `create_host_map`; the test client's `upload_map`. `MCL-STUB-29` lifted; T2c2b names the rules
  in the lobby (the next version).
- 2026-12-07 (the map-client lane, E24 M8 T2c1, `map-client/e24-m8-t2c1`, `cross-lane` with the
  user's consent; **changed in your crates, for your review; nothing to build**): ADR-0018 points
  11 and 12 as amended, the server's side in-process (`docs/epics/E24-design-m8.md` §8.6).
  `[[host_rules]]` and `[limits] host_map_file_bytes`, `host_map_bytes` (`config`);
  `whole::MapOffer::build` (an offer's load split in its pin and its build) and `whole::host`
  (accept, refuse whole, store `<data>/maps/<hash>.h3m` before the journal, re-read at a restore,
  a resume and the end); the whole journal's **format 2** (`GameStart::map`; format 1 still read,
  an offer's game); `registry::accept_host_map`, `create_host_map`, `found_source` (a stored map
  read outside the lock); `Lobby::create_hosted`; `journal::replace_bytes`. The wire since T2c2a
  (above); stored maps kept until T2c3's retention (`MCL-STUB-30`).
- 2026-12-07 (the town lane, E09 T79a, `town/e09-t79`, `cross-lane` with the user's consent
  (E09 decision 301); **changed in your crate, nothing to build**; the pull request opens with
  T79b): protocol **v117**: `TownCommand::CastleGate { town, target }` (the Castle Gate; the hero
  the source's visitor, never named) and its refusals `TownReject::NoGate`, `Target`, mapped in
  `map/game/command.rs`, the rejections' round trip 192. No new event: the move is
  `HeroTeleported`, the learning and the visit's gains `HeroChanged`. Your journal writes it as
  `town gate <town> <target>` (replay format v37).
- 2026-12-07 (the map-client lane, E24 M8 T2b3c, `map-client/e24-m8-t2b3c`, `cross-lane` with
  the user's consent; **changed in your crate, nothing to build**): the painter's
  `// stub: MCL-STUB-27` marker removed from `session::game::pictures` (lifted: the hero names
  ride in `hero_looks` since v114; no wire change). The user answered **MCL-Q62 (a)** (a map text
  told to its viewer with its event or offer, never before it fires) and **MCL-Q84 (a)** (a
  guards' question names its first stack): this lane adds both to the wire at E24 M8 T3
  (`cross-lane`, a protocol bump then).
- 2026-12-08 (the ai lane, E31 T5d1, `ai/e31-t5d1`, `cross-lane` with the user's consent
  (AI-Q60, AI-Q63); **changed in your crates, for your review; nothing to build**): a game of
  connections' handed-over colour is played by the original's computer player
  (`h3_game::computer::choose`) instead of its turns ended. `GameSession::computer` takes the
  host's secret seed (`whole.rs` passes `computer_seed`; each colour's stream
  `StreamId::seat` of its index under it); `drive`'s steps 1 and 4 ask the colour's `Mind`
  first, the system's answer or `EndTurn` after it (no computer seed: as before); its commands
  are `GameEntry::Command(Actor::Player(_), _)`, its battle sides still the offer's battle
  computer's (AI-Q63). New `GameEntry::Memory(player, bytes)` (the memory's canonical encoding)
  after each `drive` that asked a `Mind`; `rerun` takes the last (one that does not decode: a
  fresh memory); the whole game's journal line `Memory { player, memory }` (hex), additive,
  format 2 still; `whole/end.rs` drops it from the replay. Your trap on `drive` (`TRAPS.md`)
  says so. No `PROTOCOL_VERSION` change. T5d2 (the configured computer colours, a protocol bump,
  the offer and the lobby) follows; you are told at its pull request.
- 2026-12-06 (the town lane, E09 T78a, `town/e09-t78`, `cross-lane` with the user's consent
  (E09 decision 300); **changed in your crate, nothing to build**; the pull request opens with
  T78b): protocol **v116** (after the map-client lane's v115): `SpellReject::NoTown`, `Occupied`, `NotDestination` (Town Portal's
  refusals; `NoPoints` its points too), mapped in `map/game/command.rs`, the rejections' round
  trip 190. Town Portal is a `cast` (no new command or event: its arrival is `HeroTeleported`, its
  learning `HeroChanged`); from Advanced its target is the town's entrance.
- 2026-12-07 (the adventure lane, E12 T4c, `shared/e12-t4c`, `cross-lane` with the user's consent, E12 decision 34; **for your review, nothing to do**): a data quirk `quirk.content.uland_advanced_wisdom` (`ULAND_ADVANCED_WISDOM`, `QuirkFlag(84)`, the registry's 85 positions; ADV-QUIRK-76: Uland's Advanced Wisdom, on in `faithful`, a gated `[[hero_override]]` gives Basic in `strict-fixed`) and the hero override's `skills` (`HeroPatch::skills`, pack format v55, ADR-0007 point 4) moved base `faithful`'s core hash `0xd9bdf146153776a6` → `0x6c66e4e8aa86d276`, `strict-fixed`'s `0x7f7d965069b0299b` → `0x0975aad5f0879eda` (no encoding change: the core ruleset hash version stays v55; the synthetic pack's unchanged): your `tests/record.rs` pin moved with it. Nothing on the wire.
- 2026-12-06 (the adventure lane, E12 T3, `adventure/e12-t3`, `cross-lane` with the user's
  consent; **for your review, nothing to do**): `ReplayError::Incompatible("map.hash")` and
  `("map.import_version")` print "replay map mismatch: …" (no header fields; the client lane's E27
  M4 T6 point 2), so your `tests/record.rs` expects that text in its two map rows; `players` reads
  "replay choices mismatch: players (…)". New: `Replay::play(rules, setup)`, the game after the
  last command with `verify`'s checks, should `record.rs` want the state rather than its own loop.

- 2026-12-06 (the map-client lane, E24 M8 T2b3b1, `map-client/e24-m8-t2b3b1`, `cross-lane` with
  the user's consent; **changed in your crate, nothing to build**): **protocol v115**, the
  "coming" of the T2b3a note below: `wire::game::Pictures::objects` in the map's order among
  those told (was their anchors'), a reveal's new `Pictures::places` (each new object's place
  among all the viewer was told after it, ascending; empty in a view), the fold inserting there;
  the session's `ranks` counts the told objects below each; the viewer's template numbers follow
  the map's order; `ObjectPicture::place` gone. `tests/game_pictures.rs` checks every view's
  objects in the file's order and each reveal's places; `tests/wire.rs` pins `places`.
- 2026-12-06 (the map-client lane, E24 M8 T2b3a, `map-client/e24-m8-t2b3a`, `cross-lane` with
  the user's consent; **changed in your crates, nothing to build**): `GameSession::pictured` takes
  `Arc<MapPictures>` (the hot seat's host owns its session and cannot lend a borrow for the
  rules' lifetime); `whole::MapOffer::pictures` is an `Arc`, each game a share; `record.rs` wraps
  its own. New reader `Adventure::tile_pictures` (a view's packed tile pictures, tile by tile),
  checked in `tests/game_pictures.rs`. `whole::map_pictures` is copied into
  `h3_map_client::host` (and was in the protocol's tests already): the user marked the copies a
  refactoring target after E24 (one place once a crate may read both `h3-map` and the pure
  protocol). **Coming (T2b3b, MCL-Q99 (a), the user):** the wire's `Pictures::objects` in the
  map's order among those told, relative only (a snapshot lists them so, a reveal's object says
  where it goes among those already told), since the client's draw lists need the map's order at
  equal layers; a protocol bump in a `cross-lane` pull request of this lane.
- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent at M6 T0; **for your review, nothing to do**): **protocol v114**:
  `wire::game::GameObservation::hero_looks` (`HeroLooks`, `HeroLook`, `TypeLook`, `OwnLook`:
  public, the same in every observation, a fold keeps it; GAM-HER-006), `HeroFacts::primary`,
  `morale`, `luck`, `mana_max`, `LevelUp::levels` and `GameEvent::LevelUpOpened`'s `levels`;
  the mapping and the fold, their tests (`tests/game.rs`' observation with every look's field set
  and unset).

- 2026-12-06 (the map-client lane, E24 M8 T2b2, `map-client/e24-m8-t2b2` on T2b1's
  `map-client/e24-m8-t2b1`, `cross-lane` with the user's consent; ADR-0018 points 8, 11, 12
  amended by #1474; **for your review, and two things yours to size**): protocol **v113**: the
  map's pictures as discovered (`wire::game::Pictures` in `Adventure` and `AdventureReveal`, its
  fold in `wire::game::fold`); `session::game::pictures` keeps what each viewer was told and
  fills the views; new public `GameSession::pictured`, `prepare`, `launch`, `restored`,
  `reopened`, `MapPictures`, `PicturesError`, `GameRestoreError::Pictures`. `whole::MapOffer`
  reads its map's pictures (`whole::map_pictures`), its games get them at creation and reopen,
  `h3-server record`'s too; the rejoin test strips them before comparing with `observe`. Yours
  to size: `tests/game_bounds.rs`' snapshot bound raised 512 KiB to 640 KiB (569 KB measured
  with pictures), and a whole shipped two-level XL map's pictures (345 to 388 KB) for the
  records and queues (`record_bytes`, `outbound_bytes`); the log's "M8 T2b2" has the numbers.
  `docs/06-security.md`'s line on pictures comes with T2c's `shared/` pull request.
- 2026-12-06 (the town lane, E09 T76, `shared/e09-t76`, `cross-lane` with the user's consent, E09 decision 295; **for your review, nothing to do**): the core ruleset hash v55 (the artifacts' `grail` flag) and `quirk.town.castle_gate_any_visitor` (`QuirkFlag(83)`, on in `faithful`) moved base `faithful`'s core hash to `0xd9bdf146153776a6`: your `tests/record.rs` pin moved with it. Nothing on the wire yet (increment 8's commands and views come from E09 T78 on, each `cross-lane`).
- 2026-12-06 (the adventure lane, F5, `adventure/f5` with `shared/f5-stop-flag`, `cross-lane` with the user's consent (ADV-Q69); **MCL-Q87 (b)'s engine half built, the streaming yours**; *2026-12-29: the streaming is built by the map-client lane, E24's last task, L7, `cross-lane`, `h3_protocol::session::game::walking`: nothing left to do*): protocol v112 maps `AdventureCommand::Walk { hero, path }` (checked and planned as `MoveHero`, its first step at once, the rest a walk in progress: the owner's decision `Decision::Walk { hero }`, told by `GameEvent::WalkOpened`, its only answer `Answer::Stop {}`, also `default_answer`'s), `SystemCommand::Step { player }` (the next step, the host's alone; the last closes the walk, `DecisionClosed`, and applies its end) and `AdventureEvent::HeroStepped`'s `points` (the hero's points left after the step, its owner's, `None` for others; both commands). To stream a `Walk`: issue `SystemCommand::Step` on the session's clock at the wire's tick rate (the hero's walking speed) until the player's decision is no longer a walk; the turn timer's default answer stops a walk (`SystemCommand::Answer`); records and replays journal the `Walk`, each `Step` and the `Stop` where they came (the adventure replay format v36). The tick is not a field of the wire's walk (it would have no engine value to echo): add it to the walk message or the session's settings as your design wants (ADR-0017 point 13.3). Changed in your crates (`cross-lane`): the mappings, the fold (`WalkOpened` opens `Decision::Walk`), `bounds.rs`' `keeps_open` (`Stop` false), your tests' inverses and counts (63 event kinds), `tests/record.rs`' pin (the game state hash v46 moved `army-dialog-s1`'s checkpoint and final hash). The engine skips the game's end check while a walk is in progress. Nothing breaks; the session never sends `Walk` until you stream it. Seen on the way (**yours to look at**): CI's `gates` job fails `tests::clock::a_level_up_is_answered_by_its_default_at_its_limit` (`begun.elapsed() >= level_up_ms`, `clock.rs:430`) on `master` since at least #1457's run (1f45b20) and on #1472, while it passes locally; the coverage job's other failure there (F4's `query.rs:147`, a route off the top) is covered by #1472.
- 2026-12-06 (the adventure lane, F5's `shared/f5-stop-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.stopped_flight_unguarded` (`STOPPED_FLIGHT_UNGUARDED`, `QuirkFlag(82)`, ADV-QUIRK-72: a flyer whose streamed walk is stopped on a guarded tile is not attacked) is on in `base:faithful`, so its core ruleset hash moved `0xc33936950aebe30c` → `0x6b6ea8860569c090`; your `tests/record.rs` pin moved with it. F5's walk itself comes in the adventure lane's `adventure/f5` (its own note there).
- 2026-12-06 (the town lane, E09 T75, PR #1466, `cross-lane` with the user's consent, E09
  decision 294; **for your review, nothing to do**): every pull request that ran the full coverage failed at
  `crates/h3-protocol/src/wire/game/query.rs:147:58`, the `?` of `Route::tiles`' row
  (`at.y.checked_add_signed(dy)?`, F4's v111): `tests/game_query.rs`
  `a_client_reads_a_route_and_refuses_a_malformed_one` covers the column's (west from (0, 0)) but
  no step off the top. A malformed route from (5, 0) with one north step (`steps: vec![0]`,
  `days: vec![0]`) answering `None` covers it: added to that test by #1466. Seen on #1466 twice;
  E09 T74's log saw it on `master` 1f45b20.
- 2026-12-05 (the map-client lane, E24 M8 T2a, `map-client/e24-m8-t1a-t2a`, docs only; **for
  your planning, nothing to act on yet**): the ADR draft T0's note announced is written and
  **accepted by the user** (`docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`;
  it amends ADR-0018 points 8, 11 and 12 and ADR-0020 point 8, applied through a `shared/` pull
  request before the first build merges). What it asks of your crates, built by the map-client
  lane in `cross-lane` pull requests for your review (its queue's T2b and T2c): a whole game
  from a host's uploaded map (pieces within the frame bound, the whole within `h3_map::Limits`,
  refused whole, under a ruleset your configuration allows for hosts' maps; never ranked); the
  map stored by its content hash and named so by the journal (a format bump); after the end a
  custom map served on request to whoever may fetch the replay, a shipped one never (a committed
  table of the shipped maps' hashes; the client resolves it from its install); the pictures kept
  by the protocol's session beside the game and carried with a viewer's snapshot and reveals as
  discovered, for every whole game (a protocol bump, the sizes measured on an XL map). Also from
  M8 T1a (design §8.2): MCL-Q98, Auto Combat over the wire (recommended: your session plays it
  all-seeing as of a human's side on the seat's request), open, blocks M8 T6.
- 2026-12-05 (the map-client lane, E24 M8 T0, the user's decisions; **for your planning, nothing
  to act on yet**): E24 M8 plays a whole game on `h3-server` from the map client. The user
  decided: (1) **the map comes from the game's host**: its client provides the map (a file of its
  own, or a random map its local configuration generates), transferred to the server at the
  game's start, kept there (its journal, a restart) and revealed to each player as discovered: the
  only way custom scenarios play through a server; the map offers stay; (2) **the pictures from
  the server**: an ADR amending ADR-0020 point 8 (E24 M8 T2's draft, for your review before the
  user accepts it): the wire carries the map's pictures with the tiles a view first sees; (3) the
  entry is the original's TCP/IP path, so the lobby gains a setup phase before Begin (the guests'
  choices relayed); (4) **the wire's gaps** a seat's client meets (`SRV-STUB-5`'s decision views,
  a hero's facts under `MCL-STUB-100`, T1's list) are closed by the map-client lane in
  `cross-lane` pull requests (as M5 T11b2's `HeroSighted`), each for your review. The epic's M8
  section, design §8.1 (`docs/epics/E24-design-m8.md`).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning: `cross-lane` in your paths later**): E09 increment 8 (design note `docs/epics/E09-design.md` §153, §154) maps on the wire, each in its build task's pull request: `TownCommand::CastleGate { town, target }` and its errors (T79), `AdventureCommand::Dig { hero }` and its errors (T82), Town Portal's cast errors (T78), the events `ObeliskVisited { obelisk, first }` and `Dug { hero, found }`, the obelisk count and the puzzle's view, the Thieves' Guild's row 5 (T80, T81); the version the next at merge. **The Grail's place is never sent** and the puzzle is masked and view-local (decision 284): `docs/06-security.md` gains the lines at T76.
- 2026-12-05 (the adventure lane, F4, `adventure/f4`, `cross-lane` with the user's consent; **for your review**): protocol **v111**: `GameQuery::Route { hero, to }` answered by `GameAnswer::Route { hero, to, route }` (`wire::game::Route`: each step's direction and day; `map::game::query::answer` through `h3_game::legal_route`, ADV-MOV-012), a test over the golden replays' moves (`tests/game_query.rs`). A query like `Moves`: no record, no fold change.
- 2026-12-05 (the adventure lane, F4's `shared/f4-route-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.route_slips` (`ROUTE_SLIPS`, `QuirkFlag(81)`, ADV-QUIRK-71: the human route's slips, read by F4's route query) is on in `base:faithful`, so its core ruleset hash moved `0x00de211bfe1ede6e` → `0xc33936950aebe30c`; your `tests/record.rs` pin moved with it (nothing else of yours). F4's route query (`GameQuery::Route`, protocol v111, `cross-lane`) follows in its own pull request.
- 2026-12-05 (the map-client lane, E24 M5's closure; **for your planning, nothing blocks**):
  MCL-Q39 (a)'s reveal per step (below, 2026-11-19) now also decides how play draws a hero that a
  human's own walk brings into sight: since E24 M5 T12a at the walk's first step (the walk's
  whole reveal comes at once), where the original draws it at the step whose reveal shows it
  (E24 design §5.53). The user accepted that stopgap at M5's closure on the condition that the
  engine's lanes know it depends on this (the adventure lane's inbox has the same note).

- 2026-12-05 (`town/coverage-gap-tests`, `cross-lane` with the user's consent, for
  `shared/ci-time`; **for your review, nothing to do**): `h3-protocol`'s lobby test now ends a
  battle and reads `in_play`/`to_end` (the `matches!`'s other arm, covered only by `h3-server`'s
  tests so far). Since `shared/ci-time` the coverage gate runs only the logic crates' tests (and
  two packs'): a logic region that only `h3-server`'s tests reach fails coverage.

- 2026-12-05 (the adventure lane, E10 T15c, `adventure/e10-t15c`, `cross-lane` with the user's
  consent (E10 decisions 59, 61); **informational; your lobby's part for your planning**): protocol
  **v110** taken in `h3-protocol`: `wire::game::Player` gained `handicap` (`wire::game::Handicap`:
  `None`, `Mild`, `Severe`) and `bonus` (`Option<wire::game::StartBonus>`: `Artifact`, `Gold`,
  `Resource`, a Random choice drawn), mapped from `h3_game::PlayerView` (GAM-HCP-001,
  GAM-BON-001), public as the original's in-play scenario information; set when the game is
  built, so a fold keeps them; the round-trip and JSON tests cover each value. Six new golden
  adventure replays (`start-*`, on `fixtures/maps/e10-start-36.h3m`): your counts bumped to 166 in
  `tests/game_fold.rs`, `tests/game_session.rs` (`restores`) and `h3-server`'s `tests/record.rs`;
  `game_fold.rs`' `golden` and `one` now build each game's setup with `Replay::setup` (the
  difficulty and the players' choices over the import, as `verify` does), which the `start-*`
  replays need (the import's at the replay's difficulty held only while no golden chose anything).
  `whole.rs`' restore keeps the replay's difficulty alone: with seats choosing a bonus or a
  handicap it would need the players' choices too.
  **For your planning** (E10 design note §49): a hosted game's seats could choose both in the
  lobby, as the shell's scenario screen does (`PlayerSetup::bonus`, `handicap`; none by default).
- 2026-12-04 (the map-client lane, E24 M5 T11d, `map-client/e24-m5-t11d`, `cross-lane` with the
  user's consent; MCL-Q37 (a) for the guarded tiles; **informational, nothing to build**): protocol
  **v109** taken in `h3-protocol`: `wire::game::Moves` gained `guarded` (the nodes, from 1 and
  ascending, of the reachable tiles a monster guards, ADV-MON-005; `Moves::guarded_tiles` reads
  them), filled by `map::game::moves(reach, state, rules)` from `AdventureState::guard_of` (the
  engine's own test; h3-adventure unchanged). The answer stays unnumbered and unrecorded; the
  golden replays' test checks every tree's guarded tiles against the engine's, the bounds test
  keeps its gate. Your MCL-Q37 note of 2026-11-19 stands for the rest (costs over several days,
  armies at level 0, banks' guards).

- 2026-12-04 (the map-client lane's sub-lane map-client-sub1, E24 M6 T1b1,
  `map-client/e24-m6-t1b1`, `cross-lane` with the user's consent at E24 M6 T0 and, for the moves,
  of 2026-12-04 (one derivation per rule); **for your review**): protocol v108:
  `wire::game::HeroInfo::facts: Option<HeroFacts>` (owner only), `HeroFacts { morale_luck:
  Vec<MoraleLuck>, stacks: Vec<StackFacts> }`, `StackFacts { slot, attack, defense, damage: [u16;
  2], health, speed, morale, luck }`, mapped in `map/game.rs::hero_info` (`hero_facts`, the
  battle's `morale_luck`); the fold keeps them as they were (`MCL-STUB-100`, marker in `fold.rs`'s
  hire branch), and the fold gate's new part "hero facts" stands under it. v108 follows master's
  v107 (#1415): the version lines of `lib.rs` merge both paragraphs.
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
  (b) the protocol's part of ADR-0031 point 6: **built** 2026-12-04 by M7 T4 (v106).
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
  owner, type and boat (MCL-Q53 (a), `SRV-STUB-3`: **built** 2026-12-04 by E24 M5 T11b,
  `cross-lane`, protocol v104's `AdventureEvent::HeroSighted` and its fold), a flagged mine's production (MCL-Q55 (a),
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
- 2026-10-13 (the user, after M6; **with E21**, the web portal; *refined 2026-12-21, WEB-Q1: E21 M3 takes this, with a second listener in place of (3) and the page's files opened locally; its last sentence's web login is not built, the client allows a browser's own key (M2)*): **the operator role.** The user's concern: on a public web surface anyone could try to log in. The lane's proposal for E21's refinement (an ADR then): (1) operator powers come from a random Ed25519 key (`h3-server operator-key`, made as `list-key` makes a list's) that the configuration lists (`[[operator]] key`), never from a password, so there is nothing to guess; (2) each admin request is signed over the connection's challenge and the action after its own purpose (`h3-admin-v1`), checked strictly, never replayable nor relayable to another server; (3) admin requests are accepted only from configured networks, loopback by default (`[admin] from`), so the internet cannot even try (an SSH tunnel or a VPN reaches it); (4) the key stays in the operator's browser as a non-extractable WebCrypto key, and the server checks the handshake's `Origin` for admin requests; (5) every admin action goes to an audit log in the data directory. A player's web login is today's: the browser derives the key from the password (Argon2id), the password never leaves it, the server holds public keys only, failed logins are rate-limited per address.
- 2026-10-13 (the user, after M6; **with E21**; *E21 M2 takes this*): **starting the native client into a match.** The portal hands over the server's address, its pinned key and the game's id (a link such as `hommage://play?…`); the client logs in with its own cached account key and joins by account (a seat is its account's since M3), so the link carries no secret another program could steal. A client without a cached key asks for the password once.
- 2026-10-12 (the user, SRV-Q19; **M5**): the turn timer against a connected player who stalls is a game rule (`h3-game`; E08 decision 8's system commands for turn timers); until then a ranked battle can be stalled (the epic's risks).

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
