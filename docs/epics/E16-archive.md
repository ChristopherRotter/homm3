# E16 — archive: the closed milestones M1 to M7 (M5 by its part 1 and increments)

Moved out of `E16-server.md` on 2026-10-24, verbatim, so that the epic file holds the goals, the decisions, the milestone outline, the autonomy contract and the risks. Order as in the epic: task lists, exit criteria, review lists.

## M7 (refined 2026-12-04, SRV-Q39; closed 2026-12-04, SRV-Q41)

The epic's "Milestones" bullet as it stood at the checkpoint, verbatim:

- **M7 A whole game's end and its leaving seats** (refined 2026-12-04, SRV-Q39; after E10
  increment 1 and E18): what E10 and E18 left to the server. **T1** the inbox's triage (the
  review of protocol v69 to v101, the stop's flush of a game's queued frames, a doc comment; the
  notes archived); **T2** a hosted whole game's end (`GameOver`: the journal verified and
  archived as a battle's, the record's download, the lobby's phase, the seats and spectators
  told, no restore of an ended game; the inbox's 2026-12-01 note of E10 T4); **T3** the leaving
  seat (SRV-Q39 (a): a resign message hands the seat's colour over at once, a seat away longer
  than a configured grace too, re-taking it before then keeps it; the colour's turns then ended
  by the host until E31; a handed-over colour's battle sides marked for BAT-Q65's question;
  E10 T6a's note); **T4** E18's setup on the wire (ADR-0031 point 6: the offers' and the
  manifest's pack ranking and game options, only those off their defaults recorded, a setup
  validated by `Ruleset::compile_setup`; E18 T6's note (b)); **T5** the closure (a reviewer
  agent, the checkpoint). Each wire change a protocol version; tasks and acceptance in
  `QUEUE.md`. Decided in T1 (*provisional*, for the review list; `E16-log.md`): the answers
  that keep a window open count against the turn's bound (the review's major finding, v102);
  the stop sends a game's queued frames before its goodbye; the read-only flag of an ally's
  dwelling (E10 T3b1's note) stays off the wire, a client reads the dwelling's owner. T2
  done 2026-12-04 (v103; `E16-log.md`): an ended game verified against its journal, archived
  as the CLI's file and published to its seats (`FetchReplay`), or void and withheld; listed
  `Over`, its seats and spectators kept until they leave (the user: as a battle's); a journal
  that ends over finished at the start. Decided in T2 (*provisional*): the archive's name for a
  whole game as a battle's (`ReplayInfo` names no kind), the replay's map by its file's name, a
  `FetchReplay` before the host's verdict `NotOver`. T3 done 2026-12-04 (v105; `E16-log.md`): a seat's `Resign`
  hands its own player over (the system's `HandOver`, answered `GameAccepted`, then `Goodbye {
  HandedOver }`); a seat away `[limits] whole_grace_ms` in one stretch while another is held is
  handed over, its stretch journaled (`Absent`, `Back`); a handed-over seat refused `HandedOver`,
  its turns ended at once and its battle sides the computer's. Decided in T3 (*provisional*):
  the grace per stretch, counting only while another seat is held, its default (5 min); the
  resign's answer the system's command; the connection closed, a resigned player a spectator
  only where the game takes them; the hosting's grace for a restored game; the stretches told
  to nobody. T4 done 2026-12-04 (v106; `E16-log.md`): `[[offer]]` and `[[map]]` take a `ranking`
  and an options table (an offer's replacing its scenario's), every game's ruleset compiled
  through its setup (a `CompileError` stops the start), and the manifests, the lobby's offers
  and the card name the options off their defaults (`GameOption`; the packs were the load order
  already). Decided in T4 (*provisional*): an offer's ranking and options replace the
  scenario's whole; a `[[map]]`'s `packs` no ranking; the wire's integer 32-bit; the options in
  the card; no options chosen by a client.

## Review list for the M7 checkpoint (passed 2026-12-04, SRV-Q41)

**Review list for the M7 checkpoint** (built so far; the reviewer and the user at T5; each
*provisional* until the checkpoint passes; the done tasks in full: `E16-log.md`):

- T5 (the reviewer's findings, v107; `E16-log.md`): a frame larger than the outbound queue's bytes
  queued alone into an empty queue (the user's choice: a long whole game's replay, rather than a
  typed refusal or a note); an owner away its grace handed over while its level-up holds the game;
  `Refused { HandedOver }` only to the seat's own claim (a stranger's as at any seat); the stop's
  flush within one `LINGER`; the last human's resign ending a hosted game tested end to end.
- T4 (v106): an offer's `ranking` and options replace its scenario's whole (no merge per key); a
  `[[map]]`'s `packs` stay the packs enabled, unordered, beside its `ranking` (a scenario's form);
  the wire's option integer 32-bit (`OptionValue::Int(i32)`: the engine's bounds are); the options
  off their defaults in the card too (the card's rulesets are the battle offers', as since M6); a
  client chooses no options nor ranking (an offer is the operator's; a client's setup would be a
  protocol step with E28's lobby); a ladder's pool takes its scenarios' setups, no override.
- T3 (v105, SRV-Q39 (a)): the grace per stretch only (no total per game, as a ranked battle's
  has), counting only while another seat is held (a game nobody waits on pauses at the sweep);
  `[limits] whole_grace_ms` 300 000 (5 min, a ranked battle's `grace_ms`; 0 never), the hosting's
  for a restored game too (not its journal's); the resign answered `GameAccepted` with the
  system's `HandOver` (no message of its own), then `Goodbye { HandedOver }`, the connection
  closed (a resigned player watches on only as any spectator where the game takes them, no right
  to its ally's view); a handed-over seat refused `HandedOver` before its token is checked (the
  hand-over is public); a handed-over colour's turns ended, decisions answered by default and
  battle sides played by the host's computer until E31; the stretches told to nobody; the
  journal's `Absent` and `Back` additive (`GAME_JOURNAL_FORMAT_VERSION` stays 1).
- T2 (v103): the seats and spectators kept bound after the end, as a battle's (the user); the
  archive's name for a whole game as a battle's (`<offer>-game<id>-<random>.toml`; `ReplayInfo`
  names no kind); the replay's map named by its file's name (a downloader brings the map); a
  seat's `FetchReplay` before the host's verdict `NotOver`, after a void `Unverified`; the void
  replay beside its journal in `<data>/void/`; a replay that does not write keeps the journal
  (the next start finishes the game again) and is still published.
- T1 (v102): the answers that keep a window open (a market's, an Altar's, a Hill Fort's, a hire
  dialog's, a University's) count as the turn's map commands, refused `TurnLimit` past it, the
  window's leaving never (`bounds::keeps_open`); the stop sends a game's queued frames before
  its goodbye; the read-only flag of an ally's dwelling stays off the wire (a client reads the
  dwelling's owner and the players' teams).

## M5 part 2c (refined 2026-11-14, SRV-Q35; closed 2026-11-15, SRV-Q38)

The epic's "M5 part 2" as it stood at 2c's closure (its 2a and 2b already archived below), then the part's "Not in part 2", verbatim.

Part 1 closed 2026-11-12 (SRV-Q28: the review list as built): its scope, decisions, tasks and review list are in `E16-archive.md` ("M5 part 1 tasks", "Review list for the M5 part 1 checkpoint"), the done tasks in full in `E16-log.md`. **2a closed 2026-11-13** (SRV-Q30: the review list as built, the reviewer's major finding into 2b and 2c): its scope, tasks and review list are in `E16-archive.md` ("M5 part 2a", "Review list for the M5 2a checkpoint"). **2b closed 2026-11-14** (SRV-Q34: the reviewer's findings fixed in T19 but one, which 2c builds first; the review list as built): its scope, the user's decisions (SRV-Q31 to SRV-Q33), tasks and review list are in `E16-archive.md` ("M5 part 2b", "Review list for the M5 2b checkpoint").

**Three increments** (2a and 2b closed, above), each closed by a fresh reviewer agent and the user's checkpoint (SRV-Q29):

- **2c Spectators and long journals** (refined 2026-11-14, SRV-Q35; the spectator's shape
  SRV-Q36, T21a): a spectator shown every player's view, no engine change (SRV-Q36 replaced the
  plan of a `Viewer::Spectator` through every context's projections); spectators on the whole game's wire (a battle's rules: the game's
  limit, the host's setting, nothing journaled); long journals measured (an XL game's restore and
  verification after many days) and the case for state saves (ADR-0004 point 9) written down,
  with the restart's cost (every whole journal re-run before the server listens) and the
  session's in-memory copy of a game's commands, which a game of connections never reads (2a's
  reviewer, SRV-Q30). **The user's decisions** (SRV-Q35):
  - **A battle both of whose sides the system plays** (2b's reviewer's finding 3: a side timed
    out or past its bound against a monster, or both sides of a battle between players; the
    engine has no round limit, nor VCMI): **past a bound on the system's commands in one battle
    the whole game is void**, as a hosted battle past `commands_per_game` (`Goodbye {
    CommandLimit }`, its journal to `<data>/void/`); `drive` takes a bounded number of steps per
    call, the rest due at once. Not the agent's recommendation (the attacker's forced retreat at
    a round bound, `cross-lane` in `h3-battle` and `h3-game`).
  - **The spectator sees everything, by the host's choice:** an all-seeing spectator for the
    games its host opens to it; every context's projection gains a full view; ADR-0017 point 2
    (today "public facts only") and `docs/06-security.md` (ADR-0008's model) amended in a
    `shared:` change. Not the agent's recommendation (public facts only, as ADR-0017 says). Its
    shape refined with the user in T21a.
  - **The spectator's shape** (T21a, SRV-Q36): **each player's view**, not one merged full view
    (the agent's recommendation) nor the whole state: the spectator is shown every player's own
    view, each player's messages as its seat is sent them (snapshot, events, reveals, the
    battle's snapshots, clock, turns; never a token), named by the player, numbered in the
    spectator's own sequence; nothing no player sees (the unexplored map, a neutral thing out of
    every player's sight) shows. A battle shows as each player's side sees it. **The creator's
    flag before the start** (as a battle's: `CreateMapGame`'s, `SetSpectators` until the start),
    **closed by default**, the lobby showing it, so taking a seat agrees to it; the server's
    `spectators_per_game` caps it. **A ranked game never** opens to it. **Live, no delay.**
    ADR-0017 point 2 and ADR-0018 point 7 amended, `docs/06-security.md` too (T21a). **The
    consent** (T24, SRV-Q38 (b), 2c's reviewer): the host's change before the start told to every
    other player (`GameSpectators`), each seat's `GameJoined` naming the setting (protocol v68).

**2c's tasks** (about half a context each; T20 first):

- **T20 A battle both of whose sides the system plays made to end** done 2026-11-14
  (`E16-log.md`: `CommandBounds::system_per_battle`, `[limits] system_commands_per_battle`
  10 000, `GameSession::void`, `drive` at most 64 steps per call; protocol v65).
- **T21a The all-seeing spectator's design** done 2026-11-14 (SRV-Q36: each player's view, the
  creator's flag, never ranked, live; ADR-0017 point 2, ADR-0018 point 7 and
  `docs/06-security.md` amended in the lane's pull request, `cross-lane` by the user's choice;
  `E16-log.md`). **T21b dropped** (SRV-Q36: no engine view to build); T22 cut in two (the user).
- **T22a Spectators in the whole game's session** done 2026-11-14 (protocol v66; `E16-log.md`:
  `GameWatch`, `GameWatching`, `GameWatched` spliced from each player's frame in `route`,
  `session::game::Spectators`, `GameEntry::Watchable`, `SetSpectators` with `NotHost` and
  `AlreadyStarted`, `CreateMapGame`'s and `MapGameInfo`'s `spectators`; `h3-server` takes none
  yet).
- **T22b Spectators hosted** done 2026-11-14 (protocol stays v66; `E16-log.md`: the creator's
  flag into the lobby and the session, `Lobby::update_map`'s flag, `GameSession::takes_spectators`,
  `registry::watch_map`, a watcher bound while it watches, `tests/watch.rs`).
- **T23 Long journals measured** done 2026-11-14 (`E16-design.md` §15, `E16-log.md`:
  `h3-server-journals`, a year on the XL fixtures by the random agent and at a seat's bound; no
  state saves now; SRV-Q37: remedies (a) to (c) in T23b).
- **T23b The long journals' remedies** done 2026-11-14 (SRV-Q37, §15's (a) to (c); no wire or
  format change; `E16-log.md`: `rerun` releases its entries, `GameJournal::commands` none for a
  game of connections and `accepted` counted, `[server] whole_checkpoint_every` 250; the XL
  year at the bound re-run in 0.16 s, not 0.75, its restored session 2.1 MiB, not 114).
- **T24 2c's closure** done 2026-11-15 (#938; the checkpoint passed after the user looked at the
  fixes, SRV-Q38): the end-to-end test (a spectator watching a timed game through a restart, a
  stalled battle voiding its game), `docs/06-security.md` (`cross-lane`), the reviewer agent (two
  major, three minor findings, two nits: all fixed or documented, protocol v68), the inbox
  cleared as the user chose; M5 closes at the checkpoint (and with it E16's milestones:
  BACKLOG's status in a `shared/` change; "Later" stays).

**Not in part 2** (SRV-Q29): concurrent battles (they need simultaneous turns, which ADR-0017
point 7 designs for and does not build; 2a keeps only T7b's open battle by identity), removing a
player and a game's end (E10's victory and defeat), computer players on the map (E13), ranked
whole games (a ladder of maps, after E28's ranked battles), the attack and shot previews (the
client lane's 2026-11-04 request, when online battles need them).

## Review list for the M5 2c checkpoint (passed 2026-11-15, SRV-Q38)

**Review list for the M5 2c checkpoint** (built so far; the reviewer and the user at T24):

- T24 (the reviewer's findings, SRV-Q38): the consent as (b), the user's choice (`GameSpectators`
  to every other player, numbered and recorded, a player not seated yet told by its `GameJoined`;
  the flag `may_be_watched`: the setting on a host that takes spectators, paused or not, as the
  lobby's); `GameWatch` behind the login gate; the void decided afresh at each command (a lowered
  bound at a restart voids only a battle still open); a void game's host pause `NotStarted` and
  the sweep's `suspend` nothing; the spectator's queue documented, not resized; the end-to-end
  test in `clock.rs` beside T19's, the bound 4 measured as between the monster's answers and a
  battle's end; the fold gate's parts for `kinds` and `garrison_heroes` (from the inbox's review).

- T23b: `GameJournal::commands` an `Option` (none for a game of connections, the in-process
  host's kept for its tests) beside the count `accepted`, rather than no copy at all; a whole
  game's interval 250 a server's setting beside the battles' 25 (a game keeps its own), a
  divergence found up to 250 commands later; the re-run's entries released by `shrink_to_fit`;
  (d), (e) and (g) left for later (T24 documents them).
- T23: the measurement kept in the repo (`h3_server::measure`, the binary `h3-server-journals`
  with a counting global allocator, `unsafe` in an adapter's binary; not a `bench-check`
  workload: wall time and heap, §15's numbers); the journal built from the agent's commands as
  a game of connections journals them (not through `handle`), untimed; the flood by tactics
  switches; the fixtures' two seats, eight scaled by commands; no state saves (§15's case).
- T22b: no protocol step (the server hosts what v66 defined); a paused whole game refuses a
  watch `NoSpectators` (as a paused battle a spectator), an unknown game and a paused battle
  `NoSuchGame`, a running battle's session `NoSuchGame` (the registry cannot tell it from a
  whole game); the listing's flag `takes_spectators` (open, a limit above 0, not paused; a full
  game still listed taking them, as a battle); a restored game's limit the configuration's now,
  its setting the journal's; a watch binds as a join (`bound` counted).
- T22a: `GameWatched`'s frame spliced from the player's frame's text, not encoded from the
  message (no decode, no clone; a test holds it to serde's form); a watch's start numbered as
  each player's last message; a spectator has no record of its own (`FetchRecord` is
  `NotSeated`); a watcher may not take a seat (`AlreadyJoined`, it leaves first); the setting
  journaled only when open (`Watchable`, additive: `GAME_JOURNAL_FORMAT_VERSION` stays 1);
  in-process nobody watches (`NoSpectators`).
- T21a (SRV-Q36): the spectator's messages are each player's as its seat is sent them, wrapped
  with the player and renumbered (the players' numbers stay the players'), rather than a merged
  view; a whole game closed to spectators by default (a battle's are open by default).
- T20: the system's bound counts every system battle command in a battle (an unowned side's
  answers to a seat too), not only those while both sides are the system's; its default 10 000
  (measured most 505); `DRIVE_STEPS` 64; `CommandLimit` and `NotStarted` widened (v65) rather
  than new variants; a void game's journal moves to `<data>/void/` as a battle's.

## M5 part 2b (refined 2026-11-13, SRV-Q31; closed 2026-11-14, SRV-Q34)

The increment's scope and the user's decisions as the epic's "M5 part 2" held them, then its tasks, verbatim.

- **2b Time** (refined 2026-11-13, SRV-Q31): `h3-game`'s trusted system commands, **built by the
  server lane** in a `cross-lane` pull request (ADR-0017 point 2: a player's turn ended, a
  player's open decision answered with `h3_game::default_answer`, the level-up past its hold
  included; amended there so the system actor also plays a timed-out player's battle side); the
  turn timers; the level-up hold online; a seat's commands per turn bounded (2a's reviewer,
  SRV-Q30). **The user's decisions** (SRV-Q31):
  - **The clock is the original's turn duration:** one per map offer, one of the original's
    eleven (1, 2, 4, 6, 8, 10, 15, 20, 25, 30 minutes, unlimited; `turn_duration_texts`), not a
    chess clock (a later offer option at most). At its end the server ends the player's turn:
    each open decision answered by its default, a battle played out (below), then the turn ended,
    every step a journaled command of the system actor.
  - **A battle does not stop the clock:** the turn's timer runs on in a battle; at its end the
    server's computer plays the player's side for the rest of the battle (`choose_fair`), then
    the turn ends. **A battle between two players' heroes runs a chess timer:** each side its own
    clock, the side to act's running; a side whose clock runs out is played by the computer for
    the rest of the battle (each side's allowance, and the attacker's turn timer meanwhile,
    settled in T16 and confirmed there by the user: SRV-Q32, Fischer's base and increment, the
    attacker's turn timer stopped meanwhile). T15's survey found the original stopping the
    turn's timer for every battle, with no battle clock; the user kept this decision (SRV-Q33).
  - **A disconnected player has the turn timer only:** no grace or total of its own (SRV-Q19's
    stay the ranked battles'); its turn runs out as anyone's, its battle sides are played by
    the computer when its time does; an unlimited duration waits for it (the host's pause and the
    sweep as in 2a). No player is removed (part 2).
  - **The level-up hold:** the owner's time an offer's setting (60 s by default, kept after
    T15's survey: SRV-Q33), then `default_answer`; the waiting players'
    timers stopped meanwhile; the others learn only that the game waits.

**2b's tasks** (about half a context each; T14 first, T15 wherever the original data are staged; T14 to T19 done):

- **T14 The system commands** done 2026-11-13 (`E16-log.md`: `GameCommand::System(SystemCommand)`,
  GAM-SYS-001 to GAM-SYS-003, ADR-0017 point 2 amended; replay format v14, protocol v56).
- **T15 The survey of the original's turn timer** done 2026-11-13 (`E16-log.md`;
  `docs/epics/E16-timer-survey.md`: the original stops the turn's timer for every battle, the
  level-up's dialog has the turn's time or 15 s, a two-picture box at the end is answered at
  random; SRV-Q33: the user kept SRV-Q31, the 60 s and `default_answer` as built).
- **T16 The clock in the session** done 2026-11-13 (`E16-log.md`: `GameSession::elapse` and
  `deadline`, `GameOptions::clock`, the turn's timer, the level-up's time, the chess clocks
  (SRV-Q32), the system's steps at an end, `GameEntry::Elapsed`; protocol v58 `GameClock`).
- **T17 The clock hosted** done 2026-11-14 (`E16-log.md`: `[[map]] turn_minutes`, `level_up_ms`,
  `battle_ms`, `battle_increment_ms`; the offer's clock in the lobby, protocol v60 `OfferClock`,
  and in the journal's first line; the game's thread waking at `GameSession::deadline`, a stop
  journaling its time, `GameSession::flush_time`; `tests/clock.rs`).
- **T18 A seat's commands bounded** done 2026-11-14 (`E16-log.md`: `[limits] commands_per_turn`,
  a seat's map commands in a turn, beyond them `TurnLimit`; `commands_per_battle`, the user's
  own counter per battle, beyond it the computer plays the side; `CommandBounds` in
  `GameOptions`, `cross-lane`; protocol v62, after the adventure lane's T115b took v61).
- **T19 2b's closure** done 2026-11-14 (`E16-log.md`): the end-to-end test (`tests/clock.rs`: a
  golden replay's opening through a turn run out, a battle between players under the chess
  clocks, two held level-ups and two restarts, to the golden replay's state),
  `docs/06-security.md` (cross-lane), the reviewer agent (no major finding; findings 1, 2, 4 and
  the nits fixed, protocol v63), the user's checkpoint SRV-Q34.

## Review list for the M5 2b checkpoint (passed 2026-11-14, SRV-Q34)

**Review list for the 2b checkpoint** (the choices queued under the autonomy contract, filled as
the tasks land):

- T14: the system's own commands are not among `legal_commands(Actor::System)` (the env's
  neutral seat draws from it; the host issues them by its clock); their text form `system for
  <player> end-turn|answer default|battle <command>`; the whole game's journal format left at 1
  (the user's call at T14's start).
- T16: the defaults (a level-up 60 s, a battle 3 min and 10 s a command; `Clock::UNLIMITED`
  for an in-process host and, until T17's offers, the server's); the time journaled at the
  latest every 15 s (`ELAPSED_EVERY_MS`: a crash gives the running timers back at most that) and
  before every accepted command when time counted (an `elapsed` line per command in a timed
  game: 2c measures the journals); the whole game's journal format left at 1 again (the new
  `elapsed` line is additive); a player told only its own timers and that the game waits (not
  whose); `GameClock` after a command's other messages and after every snapshot that leaves
  something to tell, not at every count; the increment after every accepted battle command of
  the side (a hero's cast too), none for a side run out; the chess clocks stopped too while a
  level-up holds the game; the level-up's time restarted after each command the hold admits;
  without a computer (in-process) a timed-out side Defends; no rule ids for the clock (the
  host's policy, outside the state; tested in `tests/game_clock.rs`).
- T17: the configuration (`turn_minutes`, absent for unlimited, one of the original's ten;
  `level_up_ms`, 0 for a game that waits, 60 s by default also under unlimited turns; `battle_ms`,
  not 0, and `battle_increment_ms`); the offer's clock shown in the lobby (`OfferClock`, v60,
  milliseconds as 32 bits); a game's clock fixed at its creation, in its journal's first line (a
  journal without one untimed, the format left at 1); the game's thread timed by a
  current-thread tokio runtime of its own (`timeout_at` on its inbox), the sweep's tick reading
  the clock too; a stop journaling the time up to it (`flush_time`; a crash still gives back up to
  15 s), its due steps taken and told to nobody; a test's clock in place of the configured one
  (`config::MapOffer::test_clock`, as the seeds).
- T18: the defaults (1 000 map commands a turn, 4 000 commands a battle; measured at most 26 and
  348 on the golden replays, 16 and 361 on the XL fixtures); the commands a turn counts (an
  adventure's, a management one, a town's; ending the turn, answers and battle commands never),
  each turn by its day; a battle's count by its identity, dropped once it is no longer the
  player's open one; the bounds' rejections the session's own (`TurnLimit`, `BattleLimit`),
  checked before the engine's; `GameTurn` leaving out what a bound refuses; nothing journaled
  (a restore counts again; a restart's `[limits]` apply to its restored games); in-process
  `CommandBounds::NONE`.

## M5 part 2a (refined 2026-11-12, SRV-Q29; closed 2026-11-13, SRV-Q30)

The increment's scope as the epic's "M5 part 2" held it, then its tasks, verbatim.

- **2a Whole games over the network**, with no engine change: a lobby's map offers; **every
  player of the map a seat**, the game starting when every seat is held (no computer player on
  the map before E13, no seat left empty before 2b); seats by account, or by token in the
  anonymous mode, as a battle's; the game on its own thread with its journal file and its restore
  at start; reconnects with a fresh snapshot; the unowned battle sides played by the server
  (`h3_battle_ai::choose_fair` by default, the inbox's 2026-11-02 note); a command resent after a
  reconnect never applied twice; a hero's moves on the wire; T7b's two findings.

**2a's tasks** (about half a context each; the numbers go on from part 1's T7):

- **T8 The whole game's seats** (`h3-protocol`, the session core), in two (the user, SRV-Q29):
  - **T8a Seats and connections:** done 2026-11-12, protocol v45 (`E16-log.md`).
  - **T8b Numbers, pause, restore:** done 2026-11-12, protocol v46 (`E16-log.md`).
- **T9 A whole game hosted** (`h3-server`), in two (the user, 2026-11-12):
  - **T9a Live hosting:** done 2026-11-12, protocol v47, the whole game's journal format 1
    (`E16-log.md`).
  - **T9b The lifecycle:** done 2026-11-12, protocol v48 (`E16-log.md`).
- **T10 The unowned sides played by the server:** done 2026-11-12, protocol v49, after the
  `shared/` change #889 (`E16-log.md`).
- **T11 The game's queries on the wire:** done 2026-11-12, protocol v50, record format v5, a
  battle's targets inside a whole game added (the user; `E16-log.md`).
- **T12 T7b's two findings:** done 2026-11-12, protocol v51 (`E16-log.md`).
- **T13 The closure:** the end-to-end test, `docs/06-security.md` (cross-lane) and the reviewer
  agent done 2026-11-13 (`E16-log.md`); the user's checkpoint SRV-Q30.

## Review list for the M5 2a checkpoint (passed 2026-11-13, SRV-Q30)

**Review list for the 2a checkpoint** (the choices queued under the autonomy contract, filled as
the tasks land):

- T8a (v45): the whole game's seat messages of their own (`GameJoin { game, player, token }`,
  `GameCommand { seq, command }`, the answer `GameJoined { game, player, token, manifest }`), not
  the battle's `Join` and `Command` widened (the client lanes match `Seat` exhaustively); the
  refusal `NoSuchSeat`; the session's rejections `NotSeated` and `NotStarted` inside
  `GameReject` (an unseated connection's numbered 0); a battle answers a whole game's join
  `NoSuchGame` and its command `NotSeated`, and the reverse; a whole game ignores the battle's
  other messages until T8b and T9 take what it needs (the record's download, the pause); the
  host's tokens through a closure (`GameSession::new`), the in-process host holding every seat
  (`start`, `restore`); `GameSession::route` public for the system actor's frames (T10).
- T8b (v46): a seat's accepted commands numbered strictly increasing, gaps allowed; a resend
  answered `GameAccepted` with the first echo while the seat keeps it (its last `KEPT_ANSWERS` =
  16), numbered and recorded, else `GameRejected { Stale }`; a rejected command takes no number;
  `GameJoined`'s `last`; the host the seat taken first, its `Pause` pausing, another seat's ask
  told as `GamePauseAsked`, once until a command (`AlreadyAsked`), a paused game rejecting
  `NotStarted`, any seat's join resuming it; the journal's seat entries (`Numbered`, `Taken`,
  `TakenBy`, `Started`, `Paused`, `Resumed`) and `GameSession::reopen` with the host's tokens, a
  restored started game's snapshots and turns into its records.
- T9a (v47, whole game journal format 1): the lobby's whole games beside the battles (`Games`'s
  `maps` and `map_games`, `wire::game::MapOffer`, `MapGameInfo`, `SeatedPlayer`), one id space and
  the same limits; `CreateMapGame { seq, offer, player }`, not `CreateGame` widened (its `seat` is a
  battle's); a `[[map]]` pinned by its file's content hash, with packs, profile, difficulty
  (normal by default) and a name (the map header's as Latin-1, at most 64 characters, by
  default); every seat's player `human` (no computer player in 2a); the journal
  `<data>/whole/<game>.journal` of its own format (`GAME_JOURNAL_FORMAT_VERSION`, so the battles'
  journals stay valid), its first line the adventure replay before its first command, commands
  in the replay's text form; a game waiting with no seat held abandoned (its journal gone); a
  draining server's running whole games play on, as a battle's (T9b decides, as they never end);
  `GameSession`'s host accessors (`holds`, `seated`, `phase`, `open_seats`, `accounts`).
- T9b (v48): a whole game's `FetchRecord` answered `Record` as a battle's (no message of its own;
  the record's header says its kind); `GameSession::suspend` and `Hosted::PausedMap` as a battle's
  sweep and pause; the drain not waiting for a running whole game (`Lobby::to_end`: it plays on
  until the stop, its journal kept), `in_play` and the card still counting it; a restored game at
  the seed, difficulty and checkpoint interval of its journal, its map checked against the
  offer's by content hash and import version; the whole games' journals restored after the
  battles'.
- T10 (v49): the computer named by the map offer alone (`MapOffer`'s `computer`, not the
  manifest or the record's header), `[[map]] computer = "fair" | "all-seeing"`; the battle
  session's `Bot` trait reused, handed over after the construction (`GameSession::computer`,
  which plays at once for a cut journal) rather than a constructor's argument; the computer asked
  after a seat's accepted command, at a resuming join and at the hand-over, a rejected choice
  replaced by the first legal command; its stream a seed drawn from the OS for each hosting
  (never journaled, as the battle server's bots'), `StreamId::AGENT`.
- T11 (v50, record format v5): one query message and one answer for the game's queries
  (`GameQuery { seq, query }`, `GameAnswer { n, seq, answer }`), the battle's three questions
  inside it (`GameQuery::Battle`) rather than the battle's `Query` routed; the answer unnumbered
  and unrecorded (`n` the player's last message's, as `Record`), a query outside a running game
  rejected `NotStarted` as a command (numbered, recorded); a hero's moves as a path tree
  (`wire::game::Moves`: `8 · parent + direction`, the directions clockwise from north, points
  plus 1 per node, 0 for a pass), its reader in `h3-protocol`, the tree built from the engine's
  `Reach::path`s, 32 KB its bound on the XL fixtures; the hall as three `WireU64` bit sets; the
  start's town events as one `GameEvents` between the snapshots and the turns, only to a player
  that has any, never at a restore or a re-take (record format v5).
- T12 (v51): a viewer's open battle known by its heroes and tile (`BattleKey`), not a battle
  id from the engine (none exists; a hero is in one battle at a time); the fresh `GameSnapshot`
  inside a battle too, holding the battle's view (as a join's mid-battle), rather than no
  snapshot there until the turn timers (2b) or rejections dropped from the record.
- T13: a test's seeds for an offer's games (`config::MapOffer::seeds`, `#[cfg(test)]`,
  serde-skipped; the user's choice over T10's journal rewrite), the game's and its computer's
  at each hosting, in no server's build; the end-to-end test's client reading on in a task while
  the other plays (a real client must read, or its bounded queue drops it, `TooSlow`).

## M5 part 1 tasks (refined 2026-11-09, SRV-Q25; closed 2026-11-12, SRV-Q28)

The user's decisions: the game's types are mapped exhaustively, as the battle's (ADR-0018 point
5); a viewer's view stays current by a diff of its observation if T1 measures a diff really
cheap, else by events only, folded by the client; the two battle-wire items of the inbox first
(the own hero's Eagle Eye picks at the end, the start's events in the record: protocol v38,
record format v3, done before T0). What the map viewer reads (E24 M4 T3, T4; the queue's inbox,
2026-10-31) is the target; an object's identity in the map's list is the adventure lane's (its
inbox, the same day), mapped when it lands.

- **T0 done** (2026-11-09, #799; `E16-log.md`): the crates' edges, ADR-0018 points 5 and 7 amended.
- **T1 done** (2026-11-09; the design note §14, `E16-log.md`): **events only** (observing and
  diffing every viewer costs 22 times an `apply` on the golden replays, 730 to 860 times on an XL
  map with eight players); what a fold lacks is the adventure and town lanes' (SRV-Q26: foldable
  events and a query for what a viewer sees on the tiles it explored since a given grid).
- **T2 the observation's wire** (`wire::game`), in two parts (the user, 2026-11-09; one pull request, #805):
  - **T2a done** (2026-11-09; `E16-log.md`): the adventure map (`wire::game::Adventure`: the
    planes, the tiles as a palette and an index per tile, heroes, objects, boats, what the viewer
    knows), `map::game::adventure`; no message yet, no version step.
  - **T2b done** (2026-11-09; `E16-log.md`): the rest (`wire::game::GameObservation`: the
    players, the turn group, the month, the treasury, today's timed events, the open decision,
    the heroes with the owner's details, the towns, the battle as the existing `Observation`) and
    `map::game::observe`, the one public entry. No diff (T1): the observation is the snapshot.
- **T3 the commands, answers, rejections and events**, in three parts (the user, 2026-11-09; one
  pull request after T3c): T3a the commands and rejections, T3b the events, **T3c** the fold
  and its test (in `h3-protocol`'s tests through `h3-files`, the user's crate for the files, made
  first); no message and no version step (with T5's session). Projected per viewer (`h3_game::project`); round trips; the
  exhaustive arms; the fold (`h3-protocol`'s, shared with clients and records) and its test over
  the golden replays (a snapshot folded with the events equals `observe` after every command, for
  every viewer), each gap of SRV-Q26 a stub until its lane lands it.
  - **T3a done** (2026-11-09; `E16-log.md`): the commands both ways and the rejections
    (`wire::game::{GameCommand, GameReject}`, `map::game::{command, command_to_engine, reject}`).
  - **T3b done** (2026-11-09; `E16-log.md`): the events, projected for their viewer
    (`wire::game::GameEvent`, `map::game::events`).
  - **T3c in two parts** (the user, SRV-Q27; the pull request after T3c2): the game's battle as
    a battle seat has it (a snapshot when it opens, the last one when it ends, its events between
    for the battle client; the test compares it at those points); the gaps beyond SRV-Q26's (the
    decision views, the values the rules derive) treated as SRV-Q26's. **T3c1** the fold of what
    the events carry (the calendar, the turns, the treasury, the heroes' tiles and boats, the
    objects, monsters, guards and towns, the heroes' details by their changes, the armies by
    slot, the decisions whose events hold their view) and a harness over the 55 golden replays
    (through `h3-files`) reporting per part where the fold and `observe` differ; **T3c2** each
    gap a stub (`SRV-STUB-<n>`) with its lane's inbox note, the test made the gate (equality but
    for the stubbed parts).
  - **T3c1 done** (2026-11-09; `E16-log.md`): the fold (`GameObservation::fold`, in
    `wire/game/fold.rs`) and the harness (`tests/game_fold.rs`): of 31 parts, 14 equal `observe`
    after each of the 28 528 viewer-commands, the other 17 differ by SRV-Q26's and SRV-Q27's gaps
    (the log's table).
  - **T3c2 done** (2026-11-09; `E16-log.md`): the gaps as `SRV-STUB-1` to `-13` (the adventure
    lane's 1 to 11, the town lane's 12 and 13, their inbox notes), the harness made the gate: 35
    parts, 16 exact (the hero details and the decision split so that their folded fields are), 5
    that only the reveal's stub names differ only with a reveal, a stubbed part still differs.
  - **T3d done** (2026-11-10; `E16-log.md`; the town lane's E09 T18b2a, #815): its `TownChanged`,
    `TownStackSeen` and `TownIncomeSeen` mapped and folded (a viewer's town view replaced), which
    `master` 700bf95 lacked to build; `SRV-STUB-12` and `-13` lifted, the garrisons and owner
    facts gated but for the reveal and Visions' reach (`TWN-STUB-13`); 36 parts, 17 exact.
- **T4 the game's manifest and key tables** (done 2026-11-10; `E16-log.md`):
  `wire::game::GameManifest` and `map::game::manifest(rules, map)`: the adventure replay header's
  fields with every part's hash (core, battle, adventure, towns) and the three state hash
  versions, the map by its file's content hash and import version (`MapIdentity`, the caller's),
  the battlefield, the battle's key tables and the game's (`GameKeyTables`).
- **T5 the game session in-process**: the players as seats and viewers, the loop over
  `h3_game::apply` with the trusted actor, the legal commands to whoever must act (decisions, a
  battle's side outside the turn), the system actor's commands from its caller (computer seats are
  part 2's), the journal (the adventure replay's commands with their actors), each viewer's record
  (a game record's header: record format v4); each viewer's last explored grid, and the engine's
  answer for what it newly sees sent with the events when its count grew (SRV-Q26). In three
  parts (the user, 2026-11-10):
  - **T5a done** (2026-11-10; `E16-log.md`): the messages (`GameSnapshot`, `GameEvents`,
    `GameTurn`, `GameAccepted`, `GameRejected`; protocol v39) and `session::game::GameSession`
    (sans I/O: the host's player as the actor, the system actor's commands from the host, each
    player's numbered messages, a battle's `Snapshot` when it opens); `SRV-STUB-14` a battle's
    last snapshot.
  - **T5b done** (2026-11-10; `E16-log.md`): the journal (`GameJournal`, the adventure replay
    in progress, and `GameEntry`, drained by the host), `GameSession::restore` (the re-run, then
    every player told afresh) and each player's record (`GameSession::record`; record format
    **v4**: `GameRecordHeader`, the game's manifest and the player), the record shared with the
    battle's (`session::Record`).
  - **T5c done** (2026-11-12; `E16-log.md`; in two parts, the user, one pull request):
    **T5c1** each viewer's explored grid as last told, `GameReveal` (protocol v43) after the
    events when it grew, `GameObservation::reveal`, a view's objects in tile order
    (`Object::place`; no index, `docs/06-security.md`), the gate exact on the tiles, objects,
    boats and towns (`SRV-STUB-1` lifted); **T5c2** a battle's last `Snapshot` right after the
    events that end it (`Sink::battle_ended`, the client lane's reader; `SRV-STUB-14` lifted).
- **T6 a golden replay as a record** (done 2026-11-10; `E16-log.md`): `h3-server record
  <replay>...` runs an adventure replay through the session (checked as `h3 adventure verify`
  checks it: the header, the map by its hash, every checkpoint, the final hash and day) and
  writes each player's record (`<stem>.player-<k>.jsonl`; `h3_server::record`); the test over the
  55 golden replays (one `GameEvents` per command for every player, its own commands echoed, no
  state hash in any record); the map client lane's inbox note with the record's form.
- **T7 closure**: mutation tests over the game's messages, the frame and record bounds for large
  observations, `docs/06-security.md`'s game part, a fresh reviewer, the checkpoint. In three
  parts (the user, 2026-11-12; one pull request):
  - **T7a1 done** (2026-11-12; `E16-log.md`): the reveal's tiles packed as a palette and a
    rectangle per level (protocol v44; a whole XL map's reveal was 60 times its snapshot), a
    game's record cut only at its snapshots with a fresh one past half its bound, the frames' and
    records' sizes gated on the XL fixtures (`tests/game_bounds.rs`).
  - **T7a2 done** (2026-11-12; `E16-log.md`): the mutation tests over the game's messages (a
    client's decode and fold of a record's frames and every event, the session's play of
    mutated commands by every kind of actor; `tests/game_mutation.rs`), `docs/06-security.md`'s
    whole game (`cross-lane`).
  - **T7b** a fresh reviewer over part 1, its fixes, the exit criteria shown, the checkpoint.

## Review list for the M5 part 1 checkpoint (passed 2026-11-12, SRV-Q28)

**Review list so far** (the autonomy contract's queue, for part 1's checkpoint):
`Query::CreatureCastTargets {}` (a message shape); the last `Snapshot` before `GameEnded` and the
start's `Events` (v38); T2a's shapes: a map's tiles as a palette of distinct views and an index
per tile (lossless, a few views a map; one packed number cannot hold every handle below 2^53), the
planes' words and an object's masks as `WireU64` strings; T2b's: a decision's parts as struct
variants holding their own types (`Decision::Offer { offer }`, for T3's events to reuse), a fort
level as 0 to 3 (as the battle's `Siege`), a town's map name as a string (bounded with the frames
in T7), a hero's `offered` levels shown to its owner as the engine's observation holds them;
T3a's: the game's commands and rejections as the engine's one to one in struct variants (a
command's part named after its kind, `Answer { answer }`, `Manage { manage }`), a battle's command
and refusal inside them as the battle wire's `Command` and `RejectCode`, a rejection with the
engine's payload (a path's step, a hero, a slot: what the actor sent or may know), an artifact's
place and a position as `u16`, a step as `u32`; T3b's: a projected event without its viewer sets
(`seen_by`, a step's `seen_from` and `seen_to`: the viewer alone, or a `None` end), an
owner's event keeping its `player` (the viewer itself, as the engine's), a battle's event as the
battle wire's `Event`, a hero's change's tuple variants as struct variants; T3c1's: the fold as
a method of the wire's observation (`GameObservation::fold`, `no_std`, for clients and records),
what it takes from an event's documentation (a built boat's facing 2, a creature month's
monster's one-tile masks, a group's first turn start ending the group before), a Leave Guards
dialog's group kept on its mine at the close, `command_to_engine` refusing a building beyond any
record (64 or more) as `UnknownBuilding` before the engine (E09 T18b1's build, mapped in T3c1);
T3d's: a town's told view as the engine's three events one to one (its stacks and income lines
after it, not inside it), a fort and the buildings as the observation's forms; T4's: the game's
manifest its own message part beside the battle's (`GameManifest`, the battle's `KeyTables` inside
it and the game's kinds in `GameKeyTables`), the map named by its file's hash and import version
without its path (the caller computes them; a client draws its own copy only when both match),
the buildings' keys by faction handle (an empty list for a faction without a town); T5a's: the
game's messages as `Game*` variants of `ServerMessage` beside the battle's, a game's battle
opening with the battle's own `Snapshot`, `GameTurn` after every accepted command to every player
that may act (without the moves; a battle side's castable spells inside it), a system command
told to nobody but its events, a player outside the game told nothing, the session started by its
constructor, no client message until part 2's network seats; T5b's: the journal as entries the
host drains (`GameEntry::Command` with the engine's command and actor, `Checkpoint`; the replay's
header, map and difficulty the host's), a restore that tells every player its snapshot and turn
afresh (numbers and records begin again, as the battle's after a restart), a game record's header
its own type (`GameRecordHeader`: format, the game's id, the player's number, the manifest, the
first number) beside the battle's, one record format version for both (v4), the host's bound per
record (`GameOptions::record_bytes`), the session's options as a struct (`GameOptions`); T5c's:
`GameReveal` a message of its own after the events (not a field of `GameEvents`), the engine's
reveal one to one, a view's objects in tile order (`Object::place`: no index, which counts the
objects before it; a client finds an object's entry in the map's file by type and anchor), the
last snapshot as the battle's own `Snapshot` right after the events that end it and none when
they open another battle, one protocol step (v43) for both, no record format step (the
manifest's `protocol` versions the messages); T6's: the command in the server's binary
(`h3-server record [--packs-dir] [--root] [--out] [--game] <replay.toml>...`, `h3_server::record`),
the files' names (`<stem>.player-<k>.jsonl`), the game's id 0 unless given, a player's commands
numbered by its own counter from 1, the records unbounded (the operator's files of a finished
replay), the map imported from the very bytes whose hash was checked (`h3-map` a dependency of
`h3-server`); T7a1's: a reveal's tiles as a palette of `{ explored, view }` and a rectangle per
level with an index per tile (0 unchanged), not one entry per tile nor a fresh snapshot in its
place (protocol v44), a game's record cut only at its snapshots with a fresh `GameSnapshot` after
a command's messages once a player was sent half its bound since its last, before its turn, none
inside a battle, the size gate's bounds (a reveal within the snapshot it brings the view to, a
snapshot within 512 KiB, any other frame within 64 KiB on the fixtures), `GameTurn` after every
command kept (60 to 80 % of a town-heavy game's record; part 2 may send it only when it changed);
T7a2's: every player told how many commands the others play and when (one `GameEvents` per
command, also empty: T5a's choice, a side channel `docs/06-security.md` names; part 2 may batch or
pace them).

## M1 tasks

- **T1 Messages and codec** (done 2026-10-10; `E16-log.md`): `wire`, `codec` and `map` in
  `h3-protocol`, 100 % covered with no exclusion; ADR-0018 point 5 amended.
- **T2 Session core** (done 2026-10-10; `E16-log.md`): `connection` (the hello gate) and
  `session` (seats, tokens, the loop, the bot hook, records, the journal) in `h3-protocol`, the
  hygiene and rejection properties over the wire; `PROTOCOL_VERSION` 2.
- **T3 The server binary** (done 2026-10-10; `E16-log.md`): `h3-server` hosts the configured
  battle (TOML configuration, OS seeds and tokens, a thread for the game, a `tokio` task per
  connection behind the transport trait, the random bot, the replay file); end-to-end tests over
  loopback with the headless client; the replays it writes verify with `h3 verify`.
- **T4 Closure** (done 2026-10-10; `E16-log.md`): the lane-only workload
  `session-random-play-full` (scripted clients through the session core, 273 M instructions);
  `docs/06-security.md`'s "Hosted games"; the reviewer agent; the proposed cut of M2
  (`docs/lanes/server/QUEUE.md`), decided at the checkpoint.

## M2 tasks

Cut at the M1 checkpoint (SRV-Q12); the tasks in full: `docs/lanes/server/QUEUE.md`.

- **T1 Many games on one server** (done 2026-10-11; `E16-log.md`): the lobby (`ListGames`,
  `CreateGame` from the server's offers; wire version 4), a sans-I/O `lobby` in `h3-protocol`,
  the sectioned configuration with `[[offer]]`s, a registry and a thread per game in `h3-server`.
- **T2 The write-ahead journal and restore** (done 2026-10-11; `E16-log.md`): the session
  core's journal entries and `Session::restore`; a journal per game in `<data>/games/`, synced
  before the frames that depend on it; restore at start, void journals moved aside; the replay
  as the finished journal.
- **T3 Verification, pause and resume** (done 2026-10-11; `E16-log.md`): a finished game's journal
  read back and re-run before its replay is published (void otherwise, `Unverified`), the ruleset
  hash recomputed from memory; the shadow-instance option; `Pause` by the host, a paused game as
  its journal, resumed by a seat's join with its token (wire version 5, journal format 2).
- **T4 Spectators** (done 2026-10-11; `E16-log.md`): `Join` as a spectator, up to
  `[limits] spectators_per_game`, with the battle's spectator viewer (`observe_as`, `project_as`):
  its snapshot, the public events, its own numbers and record; the observation's `spectator` flag
  (wire version 6).
- **T4b The observation's completeness on the wire** (done 2026-10-11; `E16-log.md`): the
  fields E04b T9a added (the wait phase, the per-stack clone links, raised creatures, corpses,
  binders, poison and start hit points, the summoned creature and the cost change per side, the
  cleared hexes, the own hero's hidden magic), the effects' values; every field of the engine's
  observation and its parts named in a pattern, so a new one fails the build until it is mapped or
  left out with its reason (wire version 7).
- **T4c The host's spectator setting** (done 2026-10-11; `E16-log.md`; the user asked for it):
  `CreateGame`'s `spectators` (open when left out), the host's `SetSpectators` until the start
  (closing ends the watch), `GameInfo::spectators`, the setting journaled (wire version 8,
  journal format 3).
- **T5a Shutdown, drain, the deadlines of abandoned games** (done 2026-10-11; `E16-log.md`): the
  first signal drains (no new game, a waiting one ends, the server stops once none waits or
  runs), a second stops at once, the journals kept; a running game whose seats all stay empty
  pauses, a paused one nobody resumes is void (`[limits] empty_game_ms`, `paused_game_ms`);
  `tokio`'s `signal` (ADR-0018 point 3 amended); wire version 9 (`Refused { Draining }`).
- **T5b The connection's bounds** (done 2026-10-11; `E16-log.md`): a rate per address across its
  connections (`[limits] messages_per_address`), WebSocket pings counted, a deadline for the hello
  and one for being in a game (`hello_timeout_ms`, `lobby_timeout_ms`), a refused join leaves the
  game (`Session::holds`); no wire change.
- **T5c Memory bounded in bytes** (done 2026-10-11; `E16-log.md`): a viewer's record keeps its
  latest messages within `[limits] record_bytes` (the header's `first`), the outbound queue counts
  its bytes (`outbound_bytes`); wire version 10, record format 2.
- **T5d The decoder's mutation tests, the public archive of finished games** (done 2026-10-11;
  `E16-log.md`; SRV-Q14, SRV-Q15): mutated valid messages never make the decoders or a running
  session panic; any client lists finished games' replays and downloads one (`ListReplays`,
  `FetchArchived`), a game closed to spectators archived unlisted, `[limits] replays_kept`; wire
  version 11; ADR-0018 points 8 and 9 amended.
- **T5e M2's closure** (done 2026-10-11; `E16-log.md`): the exit criteria below; the client
  lane's note (the content check, a viewer after a restart); the inbox placed; the reviewer agent
  (1 major, 8 minor): no file I/O under the registry's lock, a new or resumed game's own join
  first, a refused join keeps the lobby's deadline, a paused game's deadline across restarts, no
  journal text in the log, the replay written whole, a panicking game thread leaves the lobby; the
  rest in the inbox.

## M3 tasks

Cut at the M3 refinement (2026-10-11, SRV-Q17); the tasks in full: `docs/lanes/server/QUEUE.md`.
ADR-0019 (accepted at the refinement; points 1 and 2): a permanent
login name that salts the key and a changeable display name, the server's id in the signed
login, `ed25519-dalek` and `argon2`, anonymous play by configuration, any seated account opting
out of its replay's listing.

- **T1 The login on the wire, sans-I/O** (done 2026-10-11; `E16-log.md`): `account` (the names'
  rules, hex, the signed bytes), `Login`, `Rekey`, `Rename`, `SetListed` answered `Account`, the
  welcome's id and challenge, the hello gate's login step; wire version 12; the server refuses
  every login until T2a (SRV-STUB-1).
- **T2a The Authenticator and the player log** (done 2026-10-11; `E16-log.md`): signatures
  checked (Ed25519, strict), registration and login, `<data>/players.log`, the derivation and its
  test vector in the test client, `[server] public_url` and `anonymous`, failed logins limited
  per address; re-keys, renames and the preference refused until T2b (SRV-STUB-2).
- **T2b Re-keying, renames, the listing preference, the operator's rebind** (done 2026-10-11;
  `E16-log.md`): the three requests answered, each a line in the player log; `h3-server rebind`
  while the server is stopped, `<data>/lock` keeping one server or command at a time.
- **T3 Seats bound to accounts** (done 2026-10-11; `E16-log.md`): a seat a logged-in connection
  takes is its account's, re-taken by it alone without a token (`session::refusal`), also paused
  and after a restart (journal format 4); the lobby's display names (`GameInfo::seated`); the
  replay listed by the seated accounts' preferences; a re-key closes the account's other
  connections (`Rekeyed`); wire version 13.
- **T4a A game's bounds** (done 2026-10-11; `E16-log.md`): `[limits] commands_per_game` (a game
  reaching it without an end void, `Goodbye { CommandLimit }`; its replay sized to fit
  `outbound_bytes`); a waiting game without a held seat leaves, its spectators told
  (`Abandoned`).
- **T4b Behind a reverse proxy** (done 2026-10-11; `E16-log.md`): `[server] trusted_proxies`
  (the client the last `X-Forwarded-For` entry names), every limit per address by IPv6 /64, the
  operator's setup with TLS (`crates/h3-server/README.md`).
- **T5 Closure** (done 2026-10-12, the checkpoint passed the same day, SRV-Q18; `E16-log.md`):
  `06-security.md`'s accounts, ADR-0018 points 6 and 8 amended, the client lane's note, the exit
  criteria checked, the reviewer agent (run before #105's pull request).

## M4 tasks

Cut at the M4 refinement (2026-10-12, SRV-Q19); the tasks in full: `docs/lanes/server/QUEUE.md`,
the working detail: `E16-design.md` §11. ADR-0019 points 4–9 (decided at the refinement): a
season follows the ladder's ruleset (ratings carried, deviations reset); one queue at a time;
the ratings written to the ladder's results log, never recomputed; a disconnect's grace and a
total per player and game (5 and 10 minutes by default), beyond either a forfeit; one unfinished
ranked game per player per ladder, bots exempt; no turn timer in M4 (a game rule, `h3-game`).

- **T1 Ladders, ratings and the results log** (done 2026-10-12; `E16-log.md`): `[[ladder]]`,
  Glicko-2 (`rating`) with Glickman's example as its test vector, `<data>/ladders/<id>.log` read
  back at start, seasons by the ruleset hash; no wire change.
- **T2 The queue and the match** (done 2026-10-12; `E16-log.md`): `h3_protocol::ladder` (the
  queue, the matcher, the accept step, one queue per account, one unfinished ranked game per
  ladder), the messages, the matched game created with both seats bound to their accounts; wire
  14; until T3a and T3b SRV-STUB-3 and -4.
- **T3a A ranked game's seats and forfeits** (done 2026-10-12; `E16-log.md`): no host; the
  session's clock, the disconnect grace and total, forfeits and no-shows (`Outcome::Forfeit`,
  `NoShow`) in the journal (format 5), across a restart; wire 15; SRV-STUB-3 resolved.
- **T3b The rated end** (done 2026-10-12; `E16-log.md`): a ranked game's end held until it
  verified (`Outcome::Unverified` otherwise), the result rated and logged (`Rated`, `NoShow`),
  `Rating` to the seats, game ids unique for the server's life (`<data>/next-game`); wire 16;
  SRV-STUB-4 resolved.
- **SRV-Q20 Server-side pings** (done 2026-10-12, the user's choice (a); `E16-log.md`): a ping
  every `ping_every_ms`, a connection silent for `ping_timeout_ms` closes; a dropped seat is
  noticed in seconds, an outage ends void for both seats alike.
- **T4 Leaderboards** (done 2026-10-12; `E16-log.md`): `Leaderboard`/`LeaderboardPage` by
  season, pages of 50 by rating (ties by login name), `Standing`/`OwnStanding` with its rank,
  display names as they stand; wire 17.
- **T5 Bots on ladders** (done 2026-10-12; `E16-log.md`): `[[ladder.bot]]`, bot accounts
  without a key, the bot for a player who waited `bot_after_ms`, its seat its account's, rated,
  flagged in the ladder list, the lobby and the leaderboard; wire 18.
- **T6 The pause by agreement** (done 2026-10-12; `E16-log.md`): `ProposePause`/`PauseProposed`,
  `AnswerPause`/`PauseAnswered` within the ladder's `pauses` and `pause_ms`, the agreed length
  journaled (format 6), the absences held until the due time, the game woken then; one ask per
  seat until the game moves on, for unranked games' `Pause` too; wire 19.
- **T5b A player's bot opt-out** (done 2026-10-12, SRV-Q21; `E16-log.md`): `Queue { …, bots }`
  (`false`: people only, however long the wait), `MatchFound::bot`; wire 20.
- **T7 Closure** (done 2026-10-12; `E16-log.md`): a rated battle through a restart end to end,
  `06-security.md`'s ladders and pings, the client lane's note, the reviewer agent (no major
  finding; five minor fixed, the bar after a match given up among them), the user's checkpoint
  (passed, SRV-Q22).
- **T8 An agreed pause's hold across a restart** (done 2026-10-12, SRV-Q22 (b); `E16-log.md`):
  the hold of a pause resumed early journaled (`Held`) and re-applied at a restore, over at its
  due time; journal format 7, no wire change.
- **M4's review items** (done 2026-10-12, the user's request; `E16-log.md`): a match that stops
  with its journal kept keeps its players until the next start; a start re-runs the journals one
  by one by game id; and from the inbox, a drain or a stop a full inbox missed, a rename racing a
  re-key.

## M6 tasks

Cut at the M6 refinement (2026-10-13, SRV-Q23); the tasks in full: `docs/lanes/server/QUEUE.md`,
the working detail: `E16-design.md` §12. ADR-0021: a server key and a signed welcome; a signed
card; peers by key and address, fetched over TLS (`rustls` with `graviola`), never an address
learnt from a card; the vouching chain checkable from the cards; lists of servers signed by a
list's key; mDNS later.

- **T1 The server key and the signed welcome** (done 2026-10-13; `E16-log.md`): `<data>/server.key`,
  the hello's nonce and dialed address, `[server] addresses`, the welcome's key and signature, the
  test client's check and pin; wire 24.
- **T2 The card and `Describe`** (done 2026-10-13; `E16-log.md`): `ServerCard`, `SignedCard` and
  their bounds, `Describe`/`Described`, `[server] name`, `description`, `operator`, `[discovery]`,
  the wall clock, `h3-server card`; wire 25.
- **T3 Peers, the fetch and `ListPeers`** (done 2026-10-13; `E16-log.md`): `[[peer]]`,
  `[discovery] refresh_ms` and `timeout_ms`, the TLS client (a `shared:` commit), the fetch and its
  bounds, the cache, `ListPeers`/`Peers`, `card::chain`; wire 26.
- **T4 Beyond the peers** (done 2026-10-13; `E16-log.md`): the cards the peers relay, to
  `[discovery] depth` hops and at most `cards`, each with its `via` checked against the cards at
  the fetch and again against what the server serves; the test client checks each chain; no wire
  change.
- **T5 Lists** (done 2026-10-13; `E16-log.md`): `ServerList`, `SignedList` and their bounds,
  `<data>/lists/` read each round, the listed servers fetched and relayed marked with the list's
  key, `Lists`/`ListsAre`, `h3-server list-key` and `sign-list`; wire 27.
- **T6 Closure** (done 2026-10-13; `E16-log.md`): `06-security.md`'s discovery
  and the client lane's inbox (`cross-lane`), the threat table's rows, the exit criteria shown, the
  reviewer agent (two major findings and four minor fixed: the roots for a listed `wss://` server,
  a listed card naming its address); the user's checkpoint (passed, SRV-Q24).
- **The inbox after M6** (done 2026-10-19; `E16-log.md`): `h3-server`'s three Windows test
  failures, the query `CreatureCastTargets`, a side's `may_retreat` as its viewer knows it and
  `last_side_acted`'s doc (wire 34), a siege's frames over the wire, the example's ladder on
  `strict-fixed` (BAT-QUIRK-4, the user's choice).

## Exit criteria (M6)

The full `cargo xtask verify` green (in CI, or the full local verify while CI cannot run) with
`h3-protocol` under the 100 % gate, and shown in tests over loopback: a client verifies the
welcome's signature at each of the server's addresses and refuses a changed key at an address it
pinned; the key survives a restart, a key file that does not parse stops the start; a card
verifies, and a tampered, expired or foreign card fails; three servers A → B → C: A serves B
(vouched by A) and C (via B), each link checkable from the cards, and A never dials C; a card a
peer serves outside its own vouching, or forged, is dropped and logged; the depth and count
bounds hold; a peer fetched at `wss://` (a test certificate and a test root); a list's servers
appear marked with its key, an expired or forged list is skipped. And: `06-security.md` carries
discovery; the client lane's inbox has what a server browser needs; the operator's notes carry the
key, peers, lists and the TLS client's platforms; a fresh reviewer agent's major findings are
fixed; the lane HANDOFF, the epic log and `QUEUE.md` are current.

## Review list for the M6 checkpoint (passed 2026-10-13, SRV-Q24)

Choices queued under the autonomy contract (details in `E16-log.md`):

- T1: `<data>/server.key` (the seed as hex, mode 0600, never replaced); the hello's `nonce` and
  `address`, the welcome's `key` and `signature` over `h3-welcome-v1`, the id and the challenge;
  `[server] addresses`, the id per connection.
- T2: `Describe`/`Described` after the hello, without a login; `ServerCard`'s fields (the counts
  `Option`al, `null` under `[discovery] counts = false`) and `SignedCard` (the text as signed after
  `h3-card-v1`); the bounds (8 KiB, 8 addresses, 64 peers, 16 rulesets of at most 16 packs, 16
  ladders, names, ids and versions of 64 bytes, a description of 1024 and an operator contact of
  256, no control characters but the description's `\n`, 10 minutes' clock skew); `[server] name`
  (the server's id by default), `description`, `operator`, `[discovery] card_ms` (a day; 10 minutes
  to 30 days) and `counts` (on); a card re-signed when asked and its last one a minute old; what
  the counts count (the open connections, the games waiting or running, each ladder's current
  leaderboard); `h3-server card` asking the running server on loopback; the wall clock behind one
  local `allow`.
- T3: `tokio-rustls` (no default features) as `h3-server`'s dev-dependency for the tests' TLS
  endpoint (in the tree already); `[[peer]] key address` (at most 64, no key or address twice,
  not the server's own key); `[discovery] refresh_ms` (an hour; a minute to a day, from a round's
  start) and `timeout_ms` (10 s; a second to two minutes); one fetch at a time in the
  configuration's order, each a task of its own (graviola's panic on an older processor fails the
  fetch, logged); the welcome's id must be the address dialed; a fetch's bounds (a frame of 2 × 8
  KiB + 1 KiB, two in all); the hello's name (the server's id); a peer of another protocol version
  skipped; the last good card kept until it expires; `RelayedCard { card, via, list }`, pages of
  50, `card::chain`; the OS roots read only when a peer is at `wss://` (`SSL_CERT_FILE` and
  `SSL_CERT_DIR` honoured); the test certificates in hex in the test, valid until 2126.
- T4: `[discovery] depth` (2; 1 to 4) and `cards` (200; 1 to 1000); a fetch reads at most `cards`
  of a peer's cards, its frames up to a page of 50 cards (851 KiB) and its bytes bounded by the
  pages; the chain checked at the fetch against the peer's cards and again against what the server
  serves (a link's card may come from a shorter chain); a card a peer relays for a list not
  relayed on (until T5); a card served until the first card of its chain expires; memory up to
  `[[peer]]` × `cards` cards; one log line per dropped card.
- T5: `Lists { seq }` → `ListsAre { seq, lists }` (all at once, at most 16); a list's bounds (32
  KiB of text, 128 servers, no key twice, a name of 64 bytes), `list::names` (the list names the
  card's key at one of the card's addresses); one reader behind cards and lists
  (`card::read_signed`, the error `CardError`); `<data>/lists/*.json` in their names' order, a
  second list of one key skipped; the listed servers after the peers' own cards and before the
  peers' relays, each once, never a peer, within `cards` less the peers, at depth 1; a card a peer
  relays for its list not relayed on; the TOML list (`name`, `valid_days` 1 to 366, `[[server]]`);
  `list-key` reading an existing key file; the key file's error text now "not a key" for both.
- T6 (the reviewer's fixes): the OS roots read at the first fetch at `wss://`, a peer's or a listed
  server's (no longer at start, for peers only); a listed server's card taken only if it names the
  address its list names (a peer's card is checked by its chain alone); the card's default name the
  id's first 64 bytes; a list's file opened only if it is a regular file, read within its bound.

## Exit criteria (M4)

The full `cargo xtask verify` green in CI with `h3-protocol` under the 100 % gate, and shown in
tests over loopback: two clients queue, accept and play a rated battle through a server
restart, their ratings as Glicko-2's test vector computes them and the same after another
restart; a declined or expired match puts the other player back in the queue; a second queue,
or a second ranked game on the same ladder, is refused; an anonymous connection never queues;
a player away within the grace re-takes the seat by account, beyond the grace or the total
forfeits; both away: void, no rating change; a ranked game that does not verify is unrated and
its players are told; a content change starts a season with the deviations reset; the
leaderboard pages by season; a bot account plays a rated game, flagged; a pause by agreement
within the ladder's bounds, and a forfeit after its due time. And: `06-security.md` carries the
ladders; the client lane's inbox has the ladder's messages; a fresh reviewer agent's major
findings are fixed; the lane HANDOFF, the epic log and `QUEUE.md` are current.

## Exit criteria (M3)

The full `cargo xtask verify` green in CI with `h3-protocol` under the 100 % gate, and shown in
tests over loopback: a client registers and logs in with the key its login name and password
derive (a test vector); a login signed for another server's id, with another connection's
challenge or by another key is refused; a seat taken by an account is re-taken by a new
connection logged in as it, without a token, also after a restart; a re-keyed account logs in
with its new key only; a display name changes and stays unique; anonymous play as configured;
a game beyond its command limit is void; a waiting game without a held seat leaves; behind a
trusted proxy the limits count the client's address. And: `06-security.md` carries the
accounts; the reverse-proxy setup is documented; the client lane's inbox has the login; a fresh
reviewer agent's major findings are fixed; the lane HANDOFF, the epic log and `QUEUE.md` are
current.

## Exit criteria (M2)

The full `cargo xtask verify` green in CI with `h3-protocol` under the 100 % gate, and shown in
tests, over loopback where the server is involved:

- many games on one server through the lobby: listed with their offers before joining, created
  only from the server's offers, joined and played at once, within the limits per address and in
  total;
- the write-ahead journal: a game stopped mid-battle restores at the next start to what its
  players were told and plays on to a replay that verifies; a journal of other content, of a
  missing offer or that does not re-run restores nothing and is kept aside, void;
- every finished game re-run from its journal on disk before its replay is published, a game that
  does not verify void (`Unverified`); the shadow instance finds and repairs a divergence before
  anything is sent;
- the host's pause, the resume by a seat's token (also after a restart), the deadlines that pause
  an abandoned running game and void an abandoned paused one;
- spectators through the battle's spectator viewer, within the host's setting and the server's
  limit, seeing nothing a seat's viewer hides;
- a first signal drains and a second stops, the journals kept;
- the connection's bounds: the frame size, the rates per connection and per address with the
  WebSocket pings, the connections, the deadlines for the hello, the lobby and idling, the
  outbound queue and the record in bytes;
- the archive: finished, verified games listed and downloaded without a game, by ids it names,
  unlisted when closed to spectators, at most `replays_kept`, read back at a start;
- M1's security properties (identity, rejection, projection, secrets) held over the lobby,
  restored games and spectators; the decoders and a running session never panic on mutated valid
  messages.

And: `docs/06-security.md` carries M2's guarantees and names what is not covered yet; the
workload has a current baseline; the client lane's inbox has the content check and what a
restart does to a viewer's numbers and record; the inbox's M2 items are decided; a fresh reviewer
agent's major findings are fixed or recorded with the user's decision; the lane HANDOFF, the epic
log and `QUEUE.md` are current.

## Review list for the M4 checkpoint (passed 2026-10-12, SRV-Q22)

Choices queued under the autonomy contract (details in `E16-log.md`):

- T1: `[[ladder]]`'s fields and defaults (`accept_ms` 30 s, `pauses` 0); a ladder's id as its
  log's file name, its name under a display name's rules; the results log's lines (`Season`,
  `Rated` with the ratings after the game as `f64`, `NoShow`), checked against the player log; a
  season started only at a start whose ruleset is new; `rating` public, Glicko-2 with no
  deviation growth for inactivity; `exp` and `ln` behind a local `allow` of the workspace's ban
  (an adapter, ADR-0003 §3's reason does not apply: no rating is computed twice).
- T2: the messages (`ListLadders`/`Ladders` with each ladder's season and waiting count, `Queue`/
  `Queued`, `Dequeue` and `DeclineMatch` answered `Dequeued`, `AcceptMatch` answered by
  `MatchReady` once both accepted, `MatchFound { ladder, accept_ms }`, `MatchCancelled`,
  `Unqueued { Expired | Draining | Full }`, five refusals, `GameInfo::ladder`); the window (100 +
  50 per 30 s of the shorter wait) and the greedy pairing by rating; the queues in memory only;
  the matcher every second; a match's game created as the server's own (the limit in total, none
  per address); a pool's scenarios as offers `<ladder>.<n>`, an `[[offer]]` so named refused; a
  match's waiting game never leaving the lobby; the lobby's deadline waiting while a connection
  is queued.
- T3a: `Outcome::Forfeit { side }` and `Outcome::NoShow {}` (only in `GameEnded`) and `NotHost`
  for a ranked game's `Pause` and `SetSpectators`; a void game when the other seat is empty as
  one's grace runs out; "beyond" as strictly more; the clock moved by messages, closed
  connections and the sweep (a quarter of the shortest grace, at most a minute: a forfeit comes
  that much late at most); a stretch running at a stop not journaled (the part before the stop
  is not counted either); a forfeited or void game ended as any other (verified, its undecided
  replay archived by the usual rule; a no-show of a game that never started gets an empty one);
  `Entry::Ranked` a mark, the grace the ladder's configuration at each start; a waiting match's
  game still ends at a drain or a stop (gone, unrated); the restored matches back in the
  registry's ranked games at start (T3b's item, taken here).
- T3b: only a ranked game's end waits for the verification (an unranked game's is told before,
  as since M2 T3); a void ranked game told by `GameEnded { Unverified }` (not a goodbye: its
  connections stay, as after any end); `Rating { n, ladder, before, after }` numbered and in the
  record, to the seats only, `Points { rating, deviation }` as whole numbers (`i32`, `u32`);
  the order verify, archive, rate, then the journal goes (a result that does not write keeps the
  journal, a re-run's second copy of the replay accepted); a game named twice in a results log
  stops the start; `<data>/next-game` written whole on each game's thread (one sync per game),
  at start raised by every journal's id; a seat without an account in a ranked game left unrated
  (none occurs).
- SRV-Q20: `ping_every_ms` 15 s and `ping_timeout_ms` 30 s (0 turns pings and the timeout off),
  for every connection, the lobby's too; any frame from the client counts as heard (a message, a
  ping, a pong), the server's own writes excused from the silence; the silent connection told
  `Goodbye { IdleTimeout }` within a moment (no new reason, no wire change); (b), the clocks
  standing still on a mass drop, not built.
- T4: the messages (`Leaderboard { seq, ladder, season, page }` answered `LeaderboardPage { seq,
  ladder, season, total, rows }`, `Standing { seq, ladder }` answered `OwnStanding { seq, ladder,
  season, total, row }`, `LeaderboardRow`, `Refusal::NoSuchSeason`; pages from 0); one's own row
  only for the current season and only logged in; a page needing no login; the order by the
  rating itself (not the rating less twice its deviation), exact, ties by login name; listed from
  the first rated game (no-shows alone do not list an account); no bound beyond the page of 50
  and the message rate; `bot` false until T5.
- T5: `[[ladder.bot]]` (`login`, `display`, `kind` with `random` the only one, not journaled: a
  restart's bot is the random one) and `bot_after_ms` (60 s); the bot for whoever waited that
  long, nearest in rating, outside the window; the bot accepting at once; the player log's `Bot`
  line and `Account::key` an `Option`; a bot's display name from the configuration (renamed at
  start), a player's account under a bot's login stopping the start; `LadderInfo::bots` as
  display names, `Seated::bot`; the bots' ratings passed to the queues before each matcher's
  turn; the lobby naming a match's accounts at creation (a fix).
- T6: the messages (`ProposePause { seq, ms }`, `AnswerPause { seq, accept }`, `PauseProposed {
  n, seat, ms }` and `PauseAnswered { n, seat, accept }` to every viewer, spectators too), five
  rejections (`NotRanked`, `AlreadyAsked`, `NoPausesLeft`, `BadPauseLength`, `NoProposal`); one
  proposal open at a time, lapsing when the game moves on (a command applied), no
  counter-proposal; a pause counted against its proposer's `pauses`; the due time from the
  journal's last write (as `paused_game_ms`), a restart's downtime counted (a due time passed
  while the server was down wakes the game at its first sweep: the grace from the start); a woken
  game runs with its players away; an agreed pause never voided by `paused_game_ms`; `ms` a
  plain JSON number (at most a year); a bot never answers a proposal (it lapses).
- T5b: `Queue::bots` an `Option<bool>` (left out or `None`: bots welcome), sent with each `Queue`
  and kept through a match given up, not stored; `MatchFound::bot` told to the player of a bot
  match (a person's match: `false` to both); an opted-out player still pairs with people only by
  the window, which widens as before.
- T7 (the reviewer's findings): `ladder::BARRED_MS` (60 s) for an account that gave a match up
  (a decline, an expiry, leaving it), per ladder, the player not told (it queues as ever and
  waits); a match's game out of the ranked games before its end is told; game ids beyond every
  ladder log's games at start; the ladders read off the async tasks; `MatchReady` told as the
  game is created, its seats journaled before any join reaches it (the note corrected, not the
  code). Left for the checkpoint: the hold of an agreed pause resumed early, lost at a restart;
  the rating order of journals re-run after a failed log write; a game whose journal stops
  writing leaving the ranked games.

## Review list for the M3 checkpoint (passed 2026-10-12, SRV-Q18)

Choices queued under the autonomy contract (details in `E16-log.md`):

- T1: the messages (`Login { seq, login, key, signature, display }`, a registration by its
  `display`; `Rekey { seq, key, by_old, by_new }`; `Rename`; `SetListed`; one answer `Account
  { seq, display, listed }`; `Refused` with `BadLogin`, `BadName`, `NameTaken`, `NotLoggedIn`,
  `AlreadyLoggedIn`, the connection kept open); the welcome's `id` and `challenge`; keys and
  signatures as lowercase hex; the signed bytes (a purpose with its version, then the id, the
  challenge, the login name and the display name, texts after their 4-byte length; a re-key's
  over the new key); a login name only in lowercase; display names of 3–24 ASCII letters,
  digits, `_ - .` and single inner spaces (no lookalike letters on leaderboards); without
  anonymous play only `Join` and `CreateGame` wait for the login (the lists, the archive and
  queries do not); the server's id the address it listens on until T2a's `public_url`.
- T2a: the `Authenticator` as the signature check alone (`verify(key, message, signature)`),
  the rules in `accounts`; Ed25519's strict check; the player log's line (`Registered { login,
  key, display }`) and its reading (a torn last line cut, any other bad line stops the start;
  after a failed write registrations are refused); a display name sent with a known account's
  login ignored; an unknown login name without a display name `BadLogin`; `[server] public_url`
  (`ws://` or `wss://`, at most 200 visible characters after it) and `anonymous`; `[limits]
  failed_logins_per_address` (10 a minute, kept beyond the address's connections; beyond it a
  login closes its connection `RateLimited`, the address's other requests pass); a login answered
  off the connection's task (`spawn_blocking`, the player log under its own lock); `argon2` a
  normal dependency of `h3-server` for its `client` module (tools may log in); the shared lines
  for the two crates (`Cargo.toml`, `arch.toml`) in a commit of their own on the lane's branch.
- T2b: the player log's lines as typed events (`Rekeyed`, `Rebound` apart from `Rekeyed` for the
  operator's audit, `Renamed`, `Listed`), checked against the accounts on reading and before
  writing; a request that changes nothing answered without a line; a re-key's connections logged
  in already stay so; a failed re-key not counted as a failed login; `h3-server rebind
  <config.toml> <login> <public-key>` (the key checked as an Ed25519 key that is not weak);
  `<data>/lock` (`File::try_lock`), held by a running server for its life and by the command, so
  a second server on the same data directory does not start either.
- T3: an account's seat taken by no token (`SeatTaken`, no new refusal) and its `Joined` without
  one; the seat's account fixed at its first take (a login after opening the game does not bind
  it); one account in both seats allowed; `Entry::TakenBy` beside `Entry::Taken`, the journal's
  `Taken { side, account }`; `GameInfo::seated` (`Seated { seat, display }`, anonymous and bot
  seats unnamed), its names as they stand at the seats' last change (a rename shows later); an
  account the player log does not know keeps a replay unlisted; the replay's listing decided when
  the game ends; `GoodbyeReason::Rekeyed` and the connections by account (`Service::sessions`).
- T4a: `commands_per_game` (10 000) and the replay's size estimate (160 bytes a command, 64 KiB
  besides) the configuration checks against `outbound_bytes`; the limit checked by the game's
  thread after each step (a few bot commands past it possible); void at the limit (no draw, no
  replay), `Goodbye { CommandLimit }` and `Abandoned`; a waiting game without a held seat leaves at
  once, as one without connections did.
- T4b: `trusted_proxies` as exact addresses (no ranges); `X-Forwarded-For` alone, its last entry
  (not RFC 7239's `Forwarded`); a proxied connection counted in the total only until its
  handshake; the proxy's own address without a header that reads; the /64 for every limit per
  address, the lobby's included; the operator's page as the crate's README.
- M3's reviewer (run before T5): `account_changes_per_address` (20 an hour; every request that
  may write the player log, closing its connection beyond); the re-key's kick taken before a
  client message and only for another key; a refused line truncated off the log; a warning
  without `public_url` on an unspecified address or behind proxies.

## Review list for the M2 checkpoint (passed 2026-10-11, SRV-Q16)

Choices queued under the autonomy contract (details in `E16-log.md`):

- T1: the lobby's messages (`CreateGame` names an offer and the creator's seat and joins it at
  once, so a game never waits without a connection; no `StartGame`: a game starts when every
  seat is held; `Games` lists the offers with the games); the refusals `NoSuchOffer` and
  `TooManyGames` (also for a creation the OS randomness failed), `SeatTaken` for the bot's
  seat; the limits counted per address and over games that are not over; the configuration's
  sections; one connection in one game at a time (joining another leaves the first, its seat
  waiting for its token); a game leaves when it is not running and no connection is bound to
  it (a waiting game whose creator leaves is gone, a running one waits for its players); the
  replay file named by the offer.
- T2: the entries (`Taken`, `Started`, `Command`, `Checkpoint`) and the restore's rules (the
  journal must begin the re-run's entries; a journal cut short is completed, the bot acting if it
  is its turn; a viewer's numbers and record start afresh); `JOURNAL_FORMAT_VERSION` 1 and the
  file's layout (JSON lines; the first line with the creator's address, the tokens and the
  replay before its first command as the CLI's TOML); `serde_json` in `h3-server` (already in the
  workspace); a journal that does not write stops its game with `Goodbye { Shutdown }`; the void
  directory; owner-only directories and journals on Unix; ids of ended games reusable after a
  restart.
- T3: the verification reads the journal back from disk (not the session's copy) and publishes
  the replay it re-ran; a game that does not verify is void: `Rejected { Unverified }` for
  `FetchReplay`, the journal in `<data>/void/` and the replay as played beside it, the diagnosis
  (with hashes) as its first line, the log line without hashes; `GameEnded` is still sent before
  the check. Who pauses: the host (the seat taken first, a created game's creator) alone; another
  seat's ask goes to every viewer as `PauseAsked` (the design note's "or all seats" adds nothing in
  a two-seat battle, the host being one of them). No `Resume` message: a seat's `Join` with its
  token resumes (the registry checks the token before it restores the journal); no `Paused` or
  `Resumed` message: `Goodbye { Paused }` closes every connection of the game. The wire's
  additions (version 5: `Pause`, `PauseAsked`, `Phase::Paused`, `GoodbyeReason::Paused`,
  `RejectCode::Unverified`) and the journal's lines `Paused`, `Resumed` (format 2; a format-1
  journal is void after the upgrade). A paused game counts against the limits like a running one;
  its deadline (`pause_hours`) moves to T5 with the deadline of a game nobody returns to. The
  shadow instance's repair is silent for the players (the command is re-applied to the rebuilt
  battle before anything is sent), a log line names the step.
- T4: a spectator is a viewer per connection, numbered from its join, its record since then;
  nothing of it is journaled (after a drop or a restart it joins again); its messages for a seat
  are rejected `NotSeated` *numbered* (it is a viewer, unlike a connection in no game); it gets
  `PauseAsked` and `Goodbye { Paused }` like the seats, and a paused game takes no spectator (the
  registry refuses before it restores); the limit `[limits] spectators_per_game` (8, 0 for none,
  at most 1024) refused as `NoSpectators` (its meaning widened: no more spectators); spectators
  count against the connection limits only. The wire: `Observation::spectator` (version 6).
- T4b: the new fields' shapes (per-stack values on the wire's `Stack`, per-side ones on
  `SideView`; binders as the binding stacks' ids, spell sets as handles, rates as basis points);
  left out on purpose: a rate's single-precision value (quirk Q-0005), the stacks' base attack,
  defense and speed (their values now and the effects' shares are on the wire) and the values
  materialised from the effects (protections, status, …; the effects carry their spells,
  masteries and values); the completeness as patterns in the mapping, a build failure like a new
  variant's (the queue asked for a test); `h3-contracts` a normal dependency of `h3-protocol`
  (an edge `arch.toml` allowed already).
- T4c: the messages (`CreateGame`'s optional `spectators`; `SetSpectators { seq, open }` answered
  `SpectatorsSet { n, seq, open }`, numbered to the host's seat; the reject codes `NotHost` and
  `AlreadyStarted`; `Goodbye { SpectatorsClosed }` for the spectators a closing ends;
  `GameInfo::spectators`, false for a paused game and on a server without spectators); the
  setting journaled once, as the game started (a `Spectators` line before `Started`, format 3); the
  other seat is not told of a change (in a two-seat battle it can join only a waiting game, which
  starts then; the lobby showed it the setting). Not built: an offer's own setting for the
  ladders' games, which have no host (M4).
- T5a: the signals (the first SIGINT or SIGTERM drains, a second stops; no drain without a
  signal, no other trigger); a drain ends waiting games (`Goodbye { Shutdown }`, their journals
  removed) and lets paused ones resume; `Refusal::Draining`; a stopped game's journal stays (a
  waiting one's goes), its connections hear `Goodbye { Shutdown }`; the deadlines in milliseconds
  like `idle_timeout_ms` (defaults 30 minutes and 72 hours, 0 for none, at most a year), the
  sweep every quarter of the shortest (10 ms to a minute); an abandoned running game pauses
  as if its host paused it (its spectators hear `Goodbye { Paused }`), an abandoned paused one
  goes to `<data>/void/` with the reason; after a restart a paused game's clock counts from its
  journal's last write.
- T5b: the address's rate (40 a second by default, twice a connection's) closes the connection
  whose message passes it (`RateLimited`), and starts afresh once the address has no connection;
  every WebSocket control frame counts (a ping, an unasked pong), none keeps the connection from
  idling; the two deadlines (10 s for the hello from the handshake, 60 s in no game from the hello
  or from leaving a game) say `Goodbye { IdleTimeout }` (no new reason, no wire change); a game's
  answer marks the connection's message after which it holds nothing (`Frame::left`), and the task
  leaves only if it passed the game no later message (a pipelined second join may take a seat).
  Not built: a separate rate for automated seats (T3's note): an operator cannot know a client is
  an agent before accounts, so it waits for M3's bot accounts; until then an operator raises
  `messages_per_second` and `messages_per_address`.
- T5c: the record as a window of the latest messages (the oldest go, the newest always stays,
  numbering goes on; `RecordHeader::first`, format 2, wire version 10) rather than refusing
  what would grow it; the bounds 512 KiB per record and 2 MiB per outbound queue, a record to fit
  twice in a queue (its frame escapes its text once more); the bytes counted by the game as it
  queues and by the task as it takes out, a goodbye queued whatever the bytes. Not built as its
  own rule: one `FetchRecord` in flight. The queue's bytes bound what queued records hold, and a
  client that asks for them faster than it reads is dropped as `TooSlow`.
- T5d: the mutations (a flipped byte, a cut, an insertion, a repeat, a splice of two messages, a
  number or a string replaced by a plausible or an extreme one) as proptests in `h3-protocol`,
  no fuzzing dependency (SRV-Q14). The archive's messages (`ListReplays { seq, from }` answered
  `Replays { seq, total, replays }`, 50 a page, newest first; `FetchArchived { seq, replay }`
  answered `Replay` numbered 0 or `Refused { NoSuchReplay }`), served by the connection's task
  without a game; the replay's id is its file's stem (offer, game, a random suffix: unique across
  restarts); the opt-out is the host's spectator setting as the game started, whatever the
  server's spectator limit (an unlisted replay in `<data>/replays/closed/`); `replays_kept` (10
  000 in each part), the oldest file deleted, also at a start with a lower bound; the order the
  files' last writes.
- T5e: the inbox's placement (`QUEUE.md`: the commands-per-game limit in M3, before the internet,
  rather than now; ids and the verification before `GameEnded` in M4; a viewer's record across a
  restart documented for the client lane, not kept). The review's fixes: a game prepares on its
  own thread (`game::launch`), so it is listed before its journal exists; a creation whose secrets
  or journal fail, and a resume whose journal no longer reads, end with `Goodbye { Shutdown }` (no
  new wire reason); `Frame::held` for the lobby's deadline; `.part` files for replays. Left for
  the checkpoint (inbox): a waiting game's deadline, the archived replay's bytes, repeated
  `PauseAsked`, the per-address limits behind a proxy, lost `Drain` and `Tick`. **For the user:** a
  finished game's replay is public unless its host closed it to spectators; the other seat has no
  say (M3's accounts could give it one).

## Review list for the M1 checkpoint (passed 2026-10-11)

Choices queued under the autonomy contract (details in `E16-log.md`):

- M0: `futures-util` for the socket's `StreamExt`/`SinkExt`; `h3-server` → `h3-cli` for the
  pack, scenario and replay-file functions (provisional; the alternative is a battle-lane move
  into `h3-sim`).
- T1: the message schema in `wire.rs`, with three additions to the design note: `Refused` for
  a refused join (the connection stays open), the session's reject codes `NotSeated` and
  `NotStarted`, and the manifest in `Joined` (ADR-0018 point 10), not in `Welcome`; the
  observation as the sim encoding's values in named fields (the own hero's spell bonuses are
  not on the wire yet); hexes as indices, the field's size in the manifest; flag sets as named
  booleans; `DEFAULT_MAX_CLIENT_FRAME` 4096 bytes; `postcard` as a dev-dependency for the
  round trips.
- T2: the wire amended (`PROTOCOL_VERSION` 2): `seq` in `FetchReplay`, `FetchRecord`, `Replay`
  and `Record`, the reject code `NotOver`; the record's format (a `RecordHeader` line, then the
  viewer's numbered frames; `Replay` and `Record` take no number); the start rule (every seat held
  at once; two bot seats never start); a seat taken without a token only the first time; an
  `Events` message for every accepted command, even an empty one; the bot hook as a trait object
  given the state, a rejected choice replaced by the first legal command.
- T3: the configuration's format and defaults (`h3-server/src/config.rs`); the thread and
  channel layout (a game inbox of 1 024, `try_send` into per-connection queues); idle meaning no
  message from the client; the lingering close; the replay file's name; `getrandom` 0.3 beside
  the 0.4 that `tungstenite` brings (a `cargo deny` warning).
- T4: the workload's shape (`serve_frame` counted, scripted clients that strike when they can,
  20 games of `full`); **lane-only workloads** (a shared `xtask` change: the server's count is
  55 % battle engine and follows the battle lane's packs, so the full verify does not measure
  it; the server lane re-baselines a drift at its sessions' start); the shared changes ride
  this branch's pull request with the label `cross-lane` (the user, 2026-10-10).

## Exit criteria (M1)

The full `cargo xtask verify` green in CI with `h3-protocol` under
the 100 % gate; the end-to-end tests pass over loopback; the security properties above hold in
tests; the workload has a baseline; `docs/06-security.md` carries the server rules; a replay
written by the server verifies with `h3 replay verify`; the lane HANDOFF, the epic log and
`QUEUE.md` are current.
