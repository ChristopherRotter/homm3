# E16 log: done tasks in full

The full record of E16's finished milestones and tasks (what was built, agent decisions marked
provisional, measurements, the review lists). **Not start-of-session reading:** the epic file keeps
one line per done milestone; read the matching section here when a task builds on an earlier one
or a decision is questioned. Decisions live in ADR-0018, ADR-0019 and ADR-0021; this log only records
how and why the work went.

## Done

### M0 — The shared skeleton (2026-10-10)

- **The ADR.** The user accepted the protocol ADR draft at the checkpoint, asking for a trim
  first: 136 lines became 85, the twelve decisions unchanged; the cut text was already in the
  epic file (the measurements, the options) or the design note (§3 the manifest, §7 journals,
  §8 integrity). Numbered ADR-0018, moved to `docs/adr/` with its index row; the server lane's
  reading list in `AGENTS.md` gained it.
- **The crates.** `h3-protocol`: adapter layer, `logic = true`, the logic header, only
  `PROTOCOL_VERSION` (0 until M1 T1's first messages). `check-arch` accepted a logic crate in the
  adapter layer without a tool change (it checks purity by the `logic` flag and layers apart).
  `h3-server`: the binary `h3-server`, which prints its versions and exits 1 (SRV-STUB-1).
- **The dependencies.** The workspace gained `tokio` (`rt-multi-thread`, `net`, `time`, `sync`,
  `macros`), `tokio-tungstenite` 0.30 (`connect` only: no TLS), `futures-util` (`sink`, `std`;
  already in the graph through `tokio-tungstenite`; needed for `StreamExt`/`SinkExt` on the
  socket; *queued for the M1 review* as a light dependency), `getrandom` 0.3 (the version
  already in the lock), `postcard` (test only; *provisional*) and the path entries `h3-cli`,
  `h3-protocol`. `arch.toml` allows every edge M1 needs, so T1–T3 need no shared pull request;
  the crates declare a dependency when they use it. Checked in a throwaway worktree with all of
  them added: the build, `cargo deny check` (licences, bans, advisories, sources ok), 77 crates
  under `h3-server`, `serde_json` resolved with `alloc` only for `h3-protocol`. *Provisional:*
  `h3-server` → `h3-cli` for `load_ruleset`, `load_scenario` and `replay_to_toml`; the
  alternative is a battle-lane move of those into `h3-sim` (queued for the M1 review).
- **Docs.** The versions table (`PROTOCOL_VERSION`, `RECORD_FORMAT_VERSION` from M1,
  `JOURNAL_FORMAT_VERSION` from M2), `BACKLOG.md` E16 in progress, the global HANDOFF's server
  row, the README's crate table, `02-architecture.md`'s state paragraph, `benches/server/README.md`.
- **Found on the way.** The baseline verify on `master` failed `check-exe-map`: the adventure
  lane's E08 survey (CR-1 to CR-3) and ADV-Q3 to ADV-Q5 cite the H3API addresses of
  `GetMovementCost`, `CalcMaxMovement`, `MaxLandMovement` and `GetScoutingRadius`, which
  `docs/exe/map.toml` does not cover (the `test` step fails with it: xtask's
  `the_real_map_passes`); the merge was docs-only, so CI never ran on it. A map entry needs the function's size,
  which needs the executable (not staged in this session). The user left the fix to the adventure
  lane, which added the four map entries on `master` (`8eb412c`). Everything else passed on the
  M0 commit (coverage, determinism, ffi-smoke, bench-check, deny).
- **Also found.** The baseline's `test` step failed the battle property test
  `every_step_preserves_the_invariants` (a good-morale step without `HAD_MORALE` on the mover). Its
  inputs are random per run, so CI on `master` passed; the shrunk case reproduces in 5 s. Handed to
  the battle lane as a suggested task with the regression line; not committed here. The battle
  lane's `65a7a75` (the invariant allows a round's end after a lost turn) makes that case pass.
- **The merge with `master`** (E08 T2 and T3, E04b T8b) before the pull request merged: the
  adventure lane had accepted ADR-0015 to ADR-0017 first, so the protocol ADR became ADR-0018
  (only the references this branch added were renumbered); conflicts in the workspace path
  entries, the versions table, `02-architecture.md`, the ADR index and the global HANDOFF's rows.

### M1 T1 — Messages and codec (2026-10-10)

- **What was built** (`crates/h3-protocol`, all *provisional* in names and layout): `wire` (the
  published language: `ClientMessage` and `ServerMessage`, the battle `Command`, `Event`,
  `Observation` with `Stack`, `Hero`, `OwnHero` and `SideView`, the `Manifest` with `KeyTables`
  and `Field`, `RejectCode`, `Refusal`, `GoodbyeReason`, `WireU64` for 64-bit values as decimal
  strings), `codec` (one JSON document per frame, the size checked before parsing,
  `DEFAULT_MAX_CLIENT_FRAME` 4096 bytes, decode errors `TooLarge` and `Malformed`) and `map`
  (wire ↔ engine). `PROTOCOL_VERSION` is 1.
- **Projection by construction.** `map::observe` and `map::events` take the viewer and call the
  engine's `observe` and `project`; the raw observation conversion is crate-private, so the
  session core (T2) cannot send an unprojected observation or event.
- **The mapping is exhaustive (the user, ADR-0018 point 5 amended).** The first build had the
  ADR's wildcard arms to `Unsupported`/`Other`; llvm-cov counted each as an uncovered region
  (measured on a scratch crate and on the real one: 6 arms, 9 regions, 14 lines), so they
  needed a file exclusion in the shared `coverage-exclusions.toml` (`#[coverage(off)]` is
  still unstable on 1.97). Asked where the exclusion should land, the user chose no exclusion:
  exhaustive matches, a new engine variant fails the build until mapped; the `Unsupported` and
  `Other` wire variants went with the arms. The global HANDOFF names the trap for the battle
  lane. Engine enums matched: `Command`, `EventKind` (47 kinds), `CommandError` (29),
  `CastTarget`, `DamageRoll`, `ObstacleKind` (`h3-content`); the contract enums `BattleSide` and
  `BattleResult` are a seam anyway.
- **Choices for the review** (the epic's review list): `Refused` for a refused join, the
  session's codes `NotSeated` and `NotStarted`, the manifest in `Joined` rather than `Welcome`
  (ADR-0018 point 10 says "at join"), flag sets as named booleans, hexes as indices with the
  field's size in the manifest, the observation as the sim encoding's values (attack without
  the melee bonus, as the encoding; the own hero's spell bonuses not yet on the wire), `postcard`
  as a dev-dependency for the round trips.
- **Key tables.** Every kind has the handle-to-key direction without a battle-lane ask:
  creatures through `creature_count` and `creature_key`, the others through their slices'
  `key` fields in handle order.
- **Tests** (18): every message round-trips in JSON and `postcard`; the exact JSON forms; 64-bit
  values as strings and their refusals; unknown fields refused (a command naming a side does
  not decode); the size limit before parsing; malformed frames, deep nesting; arbitrary bytes
  and JSON-like text never panic (proptest); every engine variant maps to the wire variant of
  the same name; commands round-trip; events projected; the observation's every part;
  the legal list validates in the engine; castable spells and their targets; key tables.
  `h3-protocol` at 100 % lines and regions; `verify --scope server` with no failing step.

### M1 T2 — Session core (2026-10-10)

- **What was built** (`crates/h3-protocol`, all *provisional* in names and layout):
  `connection` (one per socket: the hello gate, `Welcome` or `Goodbye { Protocol }` for another
  version or anything before the hello or a second hello; `Pong`; a frame that does not decode
  closes with `Malformed` or `TooLarge`); `session` (`Session` over one battle, `SeatKind`
  player-with-token or bot, the `Bot` hook, `GameConfig`, `Journal`, `ConnId`, `Outbound`);
  `map::manifest` (the replay header's fields, the field, the key tables); `codec::encode_text`;
  `RECORD_FORMAT_VERSION` 1 and `wire::RecordHeader`.
- **The wire amended, `PROTOCOL_VERSION` 2** (*queued for the M1 review*): `FetchReplay` and
  `FetchRecord` carry the client's `seq`, `Replay` and `Record` echo it; `RejectCode::NotOver`.
  Without them the session could neither refuse a replay before the end nor answer a fetch from a
  connection without a seat in a way the client can pair. `Replay` and `Record` carry the
  viewer's last number and take none (so the record never contains itself).
- **Agent decisions (provisional):** frames leave as text, encoded once (the bytes sent are the
  record's lines); both sides are viewers, numbered and recorded also while no connection holds
  the seat (a bot's seat too), so a re-taken seat's numbers go on; an `Events` message for every
  accepted command, even an empty one, so the shape of a viewer's stream does not depend on what
  it may not see; a connection without a seat gets `Rejected { n: 0, NotSeated }`; a command
  before the start gets `NotStarted` (queries are answered any time); the game starts when every
  seat is held at once and stays started, so two bot seats never start; a seat is taken without a
  token only the first time (the token comes in `Joined`), afterwards only with it, and a re-take
  replaces a holder (`Goodbye { Replaced }`); `Leave` frees the seat for its token; tokens are
  compared in time independent of where they differ; the bot hook is a trait object the session
  owns (`Box<dyn Bot + Send>`), asked with the state, its side and its legal list (it must use
  only per-side functions), a rejected choice replaced by the first legal command the engine
  accepts; the replay text is the host's (`publish_replay`) and goes out only once the battle is
  over, even if published earlier; the start events of `BattleState::new` are not sent (the
  snapshot shows their result).
- **Bounds.** One command in flight per seat holds by construction (one message at a time on the
  game's thread). A record grows with its seat's numbered messages, so with the host's rate limit
  (T3); a `FetchRecord` rebuilds the text.
- **For T3.** The host keeps a `Connection` per socket, passes `Received::Game` to the session
  with the socket's `ConnId`, calls `disconnected` when a socket closes, sends each `Outbound`
  and closes after one with `close`; once `result()` is set it builds the replay from
  `journal()`, `ReplayHeader::current` and `state_hash()`, writes it as the CLI's TOML and calls
  `publish_replay`.
- **Tests** (21 new, 39 in the crate): two players join and play to the end (numbers without a
  gap, `GameEnded` to both, every `Accepted` journaled, the journal verifies as an `h3_sim::Replay`
  with its checkpoints); the acknowledgement order; a connection without a seat and a seat before
  the start (state and journal unchanged); every refusal; re-take with the token, the record
  spanning the gap, replacement, leave; a seat re-taken on its turn gets `YourTurn`; the sim's
  random agent and a bot whose every choice is rejected play a seat to the end and the journal
  verifies; two bots never start; the record (header, the numbered frames, not recorded itself);
  the replay only after the end; queries; the manifest against the replay header; journals
  without checkpoints; a refused setup. Properties: **observation hygiene over the wire**: the
  hidden obstacles the side to act casts at the first turn after the tactics phase (in the `full`
  scenario the defender's Quicksand, the synthetic `mire`) leave the other viewer's bytes (and a
  fresh snapshot after a re-take) equal for any two seeds, while the caster's differ (checked by a mutation: projecting every
  viewer's events as the defender's fails both tests); **a rejected command changes nothing**:
  any command from either seat at any point is accepted and journaled, or rejected with the
  battle's hash and the journal unchanged and nothing sent to the other seat, and the seat not to
  act always gets `NotYourTurn`. The connection: hello, version, out-of-place messages, ping,
  malformed and oversized frames. `h3-protocol` at 100 % lines and regions with no exclusion.

### M1 T3 — The server binary (2026-10-10)

- **What was built** (`crates/h3-server`, now a library and the binary; all *provisional* in
  names and layout): `config` (the TOML file, below), `game` (`Prepared::new` loads the
  scenario and draws the secrets from the OS; the game's OS thread runs the session core),
  `net` (the listener, a `tokio` task per connection, the `Transport` trait and its WebSocket
  implementation), `client` (the headless client), `start` and `Running` in `lib.rs`, `main.rs`
  (`h3-server <config.toml>`), `server.example.toml`. SRV-STUB-1 retired.
- **The configuration** (*queued for the M1 review*): a flat TOML file for M1's one game,
  relative paths from the file's directory: `bind` (default `127.0.0.1:7878`), `packs`,
  `scenario`, `profile` (overrides the scenario's), `bots` (seats the server's bot plays; both is
  refused, a hosted game needs a player), `data` (replays go to `<data>/replays/`),
  `checkpoint_every` (25), `[limits]`: `max_frame` 4096, `messages_per_second` 20, `connections`
  64, `connections_per_address` 8, `idle_timeout_ms` 300 000, `outbound_queue` 256.
- **Secrets** (ADR-0018 point 8): the battle's seed, the obstacle seed (used once for a scenario
  with `random_obstacles`, then forgotten; the obstacles travel in the setup as pieces), the
  player seats' tokens (128 bits as 32 hex digits) and the bot's seed come from `getrandom`.
  `Running.tokens` lets an operator hand the tokens out; otherwise the first joiner of a seat
  gets it in `Joined`.
- **Threads and channels** (*provisional*): the game's inbox holds 1 024 messages (a connection
  task waits when it is full); each connection has an outbound queue of `outbound_queue` frames
  that the game fills with `try_send`, and a full queue makes the game forget the connection
  (`Session::disconnected`), whose task, finding the queue closed, says `Goodbye { TooSlow }`.
  A write that stalls for the idle timeout closes the connection, and so does the WebSocket
  handshake.
- **Bounds** (*provisional*): idle means no message *from* the client within the timeout (the
  server's own frames do not count; a passive client pings); the rate is counted in one-second
  windows, beyond it `Goodbye { RateLimited }`; a binary message is `Malformed`; the WebSocket's
  own cap is 16 times the frame limit (at least 64 KiB), so a frame just over the limit gets
  `TooLarge` and anything larger is dropped unread; a connection beyond the total or
  per-address count is closed before its handshake (a counted place, released when its task
  ends).
- **Found by the flooding test: the lingering close.** A connection closed while the client's
  later messages lay unread in the socket was reset by the kernel, and the reset made the client
  drop the `Goodbye` it had not read yet (the test failed in most runs). The transport now reads
  on after its close frame, for at most a second, until the peer's close.
- **The replay** is written when the battle ends, before it is published to the seats:
  `<data>/replays/<scenario>-game1-<random>.toml`, the CLI's format through `h3_cli::replay_to_toml`;
  a failure to write is logged and the game goes on. Log lines go to standard error (start,
  the replay's path). No graceful shutdown yet (M2: `tokio`'s `signal` feature is not among the
  decided ones).
- **Dependencies.** `tokio` 1.53, `tokio-tungstenite` 0.30 (`tungstenite` 0.30), `futures-util`,
  `getrandom` 0.3 (the workspace's); `tungstenite`'s `rand` 0.10 brings `getrandom` 0.4 as well, a
  duplicate that `cargo deny` only warns about (`multiple-versions = "warn"`); `cargo deny
  check`: advisories, bans, licences and sources ok. 125 crates under `h3-server`.
- **Tests** (14; `h3-server` is an adapter, outside the coverage gate): over loopback, two
  clients play the `full` battle to the end, the replay they fetch equals the file, and the file
  verifies; a client plays the bot on the `duel` field of random obstacles, and its replay
  verifies; a dropped client re-takes its seat with its token (without it: `SeatTaken`); a
  message before the hello, another version, text that is no message, a binary message and a
  frame over the limit each get their goodbye, a frame far over it is dropped, and the game is
  unharmed; flooding and idling are cut off; the per-address limit refuses a second connection
  until the first closes. Units: the rate, the counted places, a dropped queue says `TooSlow`
  (a fake transport), a full queue frees the seat for its token; the configuration's defaults,
  paths and refusals; tokens; the example configuration loads and prepares. Ten runs of the
  suite in a row passed. `h3 verify` (the CLI) accepted the replays the tests wrote (82 and 16
  commands, the duel's with its obstacles).
- **For later.** Automated players answer every turn at once and exceed 20 messages per second
  (the end-to-end tests raise the limit): an agent seat (later) needs its own limit.
  A connection task reads a closed queue as `TooSlow`; the game's thread closes the queues
  otherwise only if it panics (it runs while the listener holds its inbox), so a dead game is
  reported as `TooSlow` until M2's shutdown and restore give it a reason of its own.

### M1 T4 — Closure (2026-10-10)

- **The workload** (`benches/server/session-random-play-full.toml`; *provisional* in its shape):
  `h3_server::bench` plays hosted battles with two scripted clients frame by frame through the
  hello gate (`Connection`) and the session core, as a connection task and the game's thread do,
  without sockets or threads; `serve_frame` (never inlined) is the server's whole work for one
  client frame and the only function counted. The clients answer each `YourTurn` (the last frame
  of an answer, found by its prefix and decoded) with a strike if there is one
  (`bench::choose`, now also the end-to-end tests' choice); fixed tokens; no queries or
  fetches. The binary `h3-server-bench` (`--scenario`, `--packs-dir`, `--games`, `--seed`).
  20 games of the `full` scenario, all ended: 2 111 frames in, 8 284 out, 4.6 MB;
  **273 113 627 Ir**, deterministic across runs and environments. Under the arguments of the
  file only: a run without arguments counts 0.04 % fewer (the arguments' allocations move the
  heap that `malloc` walks).
- **Lane-only (a shared change, *queued for the M1 review*).** The profile: about 55 % of the
  count is the battle engine (`legal_commands` 22 %, `apply` 19 %, `castable_spells` 12 %
  inclusive), 34 % JSON encoding, 2 % decoding. So the count moves with the battle lane's
  engine speed, rules and synthetic packs (the `full` scenario's battles change with nearly
  every battle increment), and a gate in the full verify would fail battle pull requests on a
  server file. Considered: excluding the engine (callgrind's toggles flip on every entry, so
  nested engine calls cannot be cut out; subtracting call edges double-counts closures run
  through `core::iter`; counting only the protocol's own functions still follows the battle's
  trajectories); a codec-only workload (misses validate and project, which the epic names). Chosen:
  `xtask bench-check` lets a workload name its package and binary and be `lane_only`, measured
  by `--lane`, `--workload` and `verify --scope <lane>`, never by the full verify. The server
  lane checks it at each session's start and re-baselines a drift `master` brought
  (`benches/server/README.md`).
- **`docs/06-security.md`** (shared): "Hosted games", the server's guarantees as built in M1
  (ADR-0018 points 6–10): the seat as identity, rejected commands, projection by construction
  and the stream's fixed shape, the secret seed and the throwaway obstacle seed (the queue's
  inbox item from E03 T9, closed), the replay after the battle, the configured bounds and their
  defaults, exposure, what is not covered yet. The global HANDOFF's server row (it said "T2
  next"; the file has 5 bytes of budget left, so the row is short).
- **Tests** (2 new, 16 in `h3-server`): the workload plays its games to the end,
  deterministically, and holds its command limit; the scripted client's choice.
- **The reviewer agent** (fresh, read-only; 2 major, 7 minor findings; no leak of state,
  hashes, seeds or tokens found, no panic from client input, identity and rejection sound).
  Fixed: (major) the close frame's write had no timeout, so a peer that stopped reading held its
  task and counted place forever; `close` now bounds it by the linger second too, and an
  end-to-end test (a client that stops reading; a new connection from its address is welcomed)
  fails without the fix, after first passing with a queue of 4 frames, which dropped the
  connection before the socket filled; the limits are range-checked at load (an idle timeout
  near `u64::MAX` panicked in every connection task, 0 refused every handshake); three doc
  claims corrected (`bench-check` without flags skips lane-only workloads; `NotYourTurn` only
  while the battle runs; the binary shows the tokens to no one); new tests: a property over
  arbitrary `Join`, `Leave`, disconnect, query, fetch and command sequences from four
  connections (`Joined` only without a seat; numbered frames only to a seat's holder, each its
  record's line of that number; number 0 only without a seat; checked by a mutation: without
  the `AlreadyJoined` refusal it fails), a seat's token reaches only its holder, a replaced
  connection is no actor. Deferred to M2 T5 (`QUEUE.md`; `06-security.md`, "Not covered yet"):
  (major) memory bounded in messages, not bytes (a seated client grows its record with queries
  within the rate limit, and each `FetchRecord` queues the whole record); a connection that never
  joins holds its place until its idle timeout; WebSocket pings outside the rate. To M2 T2: an
  operator's copy of the tokens (a client that loses its `Joined` loses the seat).

### M2 T1 — Many games on one server (2026-10-11)

- **The checkpoint.** The user merged the M1 closure (#61) and asked for the next increment:
  SRV-Q12 answered (the review list stands, M2 as cut; `signal` for T5, the token itself in
  T2's journal). The branch restarted from `master`; the lane-only workload measured −0.12 %
  after the battle lane's T8c (no re-baseline), the scoped verify had no failing step.
- **The wire, version 4** (*queued for the M2 review*): `ListGames { seq }` → `Games { seq,
  offers, games }` (an `Offer` names what the manifest names: id, scenario, packs, profile,
  ruleset hash, the bot's seats; a `GameInfo` its id, offer, `Phase` and the seats open
  without a token); `CreateGame { seq, offer, seat }` → `GameCreated { seq, game }`, then the
  game's own `Joined` and `Snapshot`, so a created game never waits without a connection; the
  refusals `NoSuchOffer` and `TooManyGames`. No `StartGame` (the design note's): a game starts
  when every seat is held at once, as in M1.
- **The lobby** (`h3-protocol`, logic, 100 %): `Lobby<O>` over an origin type the host picks
  (the server: the client's address); ids from 1, never reused; the games not over limited in
  total and per origin; a spectator, an unknown offer and the bot's seat refused; updates from
  the games; removal. `Session::phase` and `open_seats` give the lobby its view.
- **The server** (*provisional*): `config` in sections (`[server]`, `[content]`, `[limits]`
  with `games` 16 and `games_per_address` 2, `[[offer]]`); `game::Offer` compiled once at start
  (one `Arc<Ruleset>` per offer, shared by its games); `Prepared` per creation (the M1 secrets);
  `registry` (the lobby and each game's inbox behind one `std` mutex, the bound connections
  counted); the connection task answers the lobby, binds to a game for `Join` or `CreateGame`
  (a fresh outbound queue per binding; joining or creating another game leaves the first as a
  disconnect would), passes the game's messages to the bound game and answers them `NotSeated`
  without one. A game's thread reports its phase and open seats after every message and leaves
  when it is not running and no connection is bound; the check and every binding share the
  lock, so a connection never binds to a game that left (the race a check of the game's own
  connection list would have: a join queued while the game decides to close). A creation the OS
  randomness fails after the lobby's checks is logged and refused as `TooManyGames`.
- **Known, for later tasks:** a running game nobody returns to stays (T3's pause and T5's
  hardening); a connection whose join a game refused stays bound to it, keeping a waiting game
  listed until it leaves or idles out. `06-security.md`'s bounds and the global HANDOFF's server
  row are updated in a separate commit; the pull request carries `cross-lane` (the user).
- **Tests** (h3-protocol 44, h3-server 19; the scoped verify with no failing step, the workload −0.10 %): the new messages round-trip, their JSON forms; the
  lobby's creation, limits, refusals, updates and removal; the session's phase and open seats;
  over loopback, two games played at once with both replays verifying, then gone once their
  players leave; the lobby's refusals over the wire and `NotSeated` without a game; a waiting
  game leaves with its creator and frees its address's place; the earlier tests through the
  lobby; the configuration's sections and checks; the `TooSlow` unit test binds through a
  registry. Five runs of the server's suite in a row passed.

### M2 T2 — The write-ahead journal and restore (2026-10-11)

- **The start.** #67 (T1) was merged; the branch started from `master`. The scoped verify had no
  failing step, the workload −0.10 % (no re-baseline).
- **The session core** (`h3-protocol`, logic, 100 %; *queued for the M2 review*): `Entry` (a
  seat taken, the start, an accepted command with its side, a checkpoint), made in the
  session's order and drained by the host after every call (`drain_entries`); a rejected
  command makes none. `Session::restore` re-runs a journal's entries in a fresh session: the
  seats taken (`issued`), the start, the commands through the engine; the re-run makes its own
  entries, which the journal must begin, so a checkpoint whose hash differs or that is out of
  place is `Diverged { at }`, a command the engine refuses `Rejected { at, error }`, a setup that
  does not start `Setup`. A journal cut short is completed: the checkpoint after its last command
  and, in a started game whose bot is to act (a crash between a player's command and the bot's
  answers), the bot's commands are the first entries drained after it. No seat is held after a
  restore; a viewer's numbers and record start afresh (they are not journaled). `Lobby::reopen`
  lists a restored game again without the limits' check, ids continuing after it.
- **The journal** (`h3-server`, `journal.rs`; *queued for the M2 review*:
  `JOURNAL_FORMAT_VERSION` 1, the layout): `<data>/games/<game>.journal`, JSON lines. The first
  line is `Start { format, game, offer, origin, tokens, replay }`: the creator's address (the
  per-address limit after a restart), the seats' tokens (SRV-Q12 (d): the token itself; this
  line is the operator's copy, for a player who lost its `Joined`) and the game's replay before
  its first command as the CLI's TOML (header, seed, setup with the obstacles, checkpoint
  interval), so the replay format is not duplicated. Then one line per entry: `Taken { side }`,
  `Started {}`, `Command { command }` in the replay's text form, `Checkpoint { hash }` as hex.
  Created with `create_new` and synced with its directory before the game is listed; on Unix
  the directories the server creates are 0700 and the journals 0600 (*provisional*). A last line
  without its newline is a write a crash cut short: dropped on reading, truncated before the
  next append. The reader's errors name the line and column, never its text (a line may hold
  tokens).
- **Write-ahead.** The game's thread appends a call's entries and syncs them (`sync_data`)
  before it delivers that call's frames, so an `Accepted`, a `Joined` with its token or a
  `YourTurn` never leaves before what it depends on is durable. A journal that does not write
  stops the game: its connections get `Goodbye { Shutdown }`, it leaves the lobby, the next start
  restores it from its last synced line (*provisional*; no new wire reason).
- **The end.** A finished game's replay is written as before, then its journal is removed (the
  replay is the finished journal); a replay that does not write keeps the journal, which the next
  start re-runs to write it. A game that leaves without having started removes its journal.
- **Restore at start** (`registry::restore`, before the server listens): each journal is read,
  its offer looked up by id, its replay read on the offer's ruleset and its header checked
  (`ReplayHeader::check`); then the game's own thread re-runs it and appends what it lacked. A
  running game is listed again (`Phase::Running`, seats empty, re-taken with the tokens); one
  that is over writes its replay and goes; one that never started goes. A journal that does not
  read, names an offer the server no longer has, whose replay does not read on the offer's
  content or whose engine or content identity differs, or that does not re-run, is void: moved to
  `<data>/void/<game>-<random>.journal` with a log line naming why (no hashes or tokens). The
  restored seats come from the journal (a token or the bot), not from the offer's current
  `bots`; the bot gets a new seed. `start` waits for every re-run before it binds.
- **Known, for later tasks** (`QUEUE.md` inbox): a viewer's numbers and record restart after a
  restore; ids of games that ended or went void may be handed out again after a restart (the
  replay and void files carry a random part); a restored game nobody returns to stays (T3, T5).
- **Tests** (h3-protocol 49, h3-server 24; the scoped verify with no failing step, the workload −0.06 %): the entries
  of a played game are its journal and restore it (the same state hash, journal, phase, no seat
  held, `NotSeated`, `SeatTaken` without the token, the same snapshot and turn after a re-take);
  flipped and misplaced checkpoints, an extra one, a refused command and a bad setup; a journal
  cut before its checkpoint or before the bot's answer is completed; a waiting game's taken
  seats; the property over any messages restores to the live game, and a rejected command
  journals nothing. The journal's lines, permissions, a torn line, the reader's refusals, the
  void directory. Over loopback: a game stopped mid-battle (the data directory copied at that
  moment, as a crash leaves it) resumes on a second server with the same snapshot and turn, plays
  to its end, and its replay (commands from both servers) verifies; a start with a torn journal
  (restored), one of another ruleset and one of a missing offer (void), one of a waiting game
  (gone), new ids after the restored one; finished and waiting games leave no journal.

### M2 T3 — Verification, pause and resume (2026-10-11)

- **The start.** #71 (T2) was merged; the branch started from `master`. The scoped verify had no
  failing step.
- **The wire, version 5** (*queued for the M2 review*): `Pause { seq }`; `PauseAsked { n, seat }`
  to every viewer; `Phase::Paused` in the lobby's list; `GoodbyeReason::Paused`;
  `RejectCode::Unverified` for the replay of a game that did not verify. No `Resume`, `Paused` or
  `Resumed` (the design note's): a seat's `Join` with its token resumes, the goodbye says it paused.
- **The session core** (`h3-protocol`, logic, 100 %): the *host* is the seat taken first (from the
  first `Taken`, also in a restore); its `Pause` in a running game makes the entry `Paused`, closes
  every holder with `Goodbye { Paused }` and leaves the session `paused` (`Phase::Paused`); another
  seat's is told to every viewer. Refused: `NotSeated`, `NotStarted` (waiting), `BattleOver`. A
  join that takes a seat in a paused session resumes it with the entry `Resumed` (so a restart
  after a resume restores a running game, as its players were told); a restore whose journal ends
  paused is paused. `withhold_replay` makes `FetchReplay` after the end `Unverified`. The *shadow
  instance* (`GameConfig::shadow`): a second battle and the battle as it began; every command is
  applied to both, and when they differ in their hashes or in accepting it, both are rebuilt from
  the journal's commands and the command is applied again to the truth before anything is sent;
  the steps are drained by the host (`drain_mismatches`) for a log line. `same_token` is public
  for the host.
- **Verification** (`h3-server`, `game.rs`): when a game ends, its journal is read back from disk,
  its first line's replay and its commands and checkpoints make the replay, with the live game's
  final hash and result; `Replay::verify` re-runs it in a fresh battle (the header, every
  checkpoint, the final hash, the result), and the ruleset's content hash is recomputed from memory
  (`h3_kernel::hash::hash_of`) and compared with the one compiled at start. Verified: the replay
  rendered from what was re-run is written and published as before. Not: the game is void, the
  replay withheld, the journal moved to `<data>/void/`, the replay as played written beside it with
  the diagnosis as its first line (`# void: …`, hashes allowed: an operator's file), the log line
  without hashes or the journal's replay text (it holds the seed). `GameEnded` still goes out before
  the check (*provisional*); a restored game that is over goes through the same check.
- **Pause and resume** (`h3-server`): after a call that paused, the game's thread delivers the
  frames, closes its other connections with the same goodbye, hands the registry the seats' tokens
  (`Hosted::Paused`) and ends; the lobby lists it as paused, the journal stays and ends with
  `Paused`. A `Join` for a paused game is checked by the registry against the tokens (`BadToken`,
  `SeatTaken` for none or the bot's seat, `NoSpectators`), then the journal is read and its game
  restored on a new thread (the join waits in its inbox) and goes on. At start a paused journal is
  re-run as any other and listed as paused, its thread ending. A resume that does not re-run voids
  the journal and turns away the connections that came (`Goodbye { Shutdown }`); a connection
  bound before a pause no longer counts for the game a resume restores (`unbind` compares the
  inbox).
- **The journal**, format 2: the lines `Paused {}` and `Resumed {}`. **The configuration**:
  `[server] shadow_instance = false`.
- **Known, for later tasks** (`QUEUE.md`): a paused game counts against the game limits until a
  deadline exists (T5, `pause_hours`, with the running game nobody returns to); `GameEnded` before
  the verification.
- **Tests** (h3-protocol 52, h3-server 26; the scoped verify with no failing step, the workload
  −0.05 %): the wire's new messages round-trip, their JSON forms;
  the host's pause, another seat's ask, the refusals, a restore that ends paused, a refused join
  that resumes nothing, the resume and its entry; the withheld replay; the shadow instance plays
  as without, a rejected command, a fault in the live battle and one in the shadow found and
  rebuilt with the viewers' frames unchanged, a restore through both battles; the property over any
  messages with pauses. Over loopback: a journal changed on disk mid-game (a checkpoint's hash, a
  command given to the other side) is caught at the end (`Unverified`, no replay, the journal and
  the diagnosis in the void directory); a game paused by its host is listed paused, refuses joins
  without its token, is still paused on a second server started on a copy of the data directory,
  and resumes where it paused on both, its replay verifying at the end.

### M2 T4 — Spectators (2026-10-11)

- **The start.** #72 (T3) was merged and the battle lane's spectator viewer with it (#74, E04b
  T9a: `h3_battle::Viewer`, `observe_as`, `project_as`); the branch started from `master`. The
  same note listed the observation's new fields the wire does not map: queued as T4b.
- **The wire, version 6** (*queued for the M2 review*): `Observation::spectator`; `Refusal::
  NoSpectators` now means the game takes no more (its limit), or none (a creation, a paused game).
  The mapping's `observe` and `events` take a viewer (`impl Into<h3_battle::Viewer>`, so a side
  still fits).
- **The session core** (`h3-protocol`, logic, 100 %): `GameConfig::spectators`, the limit; a
  `Join` as a spectator, within it, gets `Joined` without a token and the spectator's snapshot; it
  is a viewer of its own (`Watcher`: its connection, numbers and record) in the order of joining.
  It gets the public events of every command, `GameEnded`, `PauseAsked`, and on a pause
  `Goodbye { Paused }`; never a turn. Its `Command`, `Query`, `FetchReplay` and `Pause` are
  rejected `NotSeated`, numbered and recorded; its `FetchRecord` is its record since it joined,
  the header's seat `Spectator`. A connection that holds a seat or watches is `AlreadyJoined`.
  `Leave` and a disconnect end its watch. Nothing of a spectator is journaled. The viewers' send
  is one `Viewer::post`, shared by seats and spectators.
- **The server** (*provisional*): `[limits] spectators_per_game` (8; 0 to 1024, 0 for none), given
  to each game by the registry (`Registry::new` takes the configuration's limits). A paused game
  refuses spectators before it is restored (T3).
- **Tests** (h3-protocol 53, h3-server 27; the scoped verify with no failing step, the workload
  −0.39 %, mostly the battle lane's T9a): a late spectator's snapshot (`spectator`, no own
  hero), the events and no turn, its numbered rejections and record, `PauseAsked`, the limit and a
  freed place, the pause's goodbye, the end; the joins' refusals with spectators; the hidden
  obstacles' property now also over two spectators' bytes (one from the start, one after the
  cast); the seats-and-numbers property with spectators as viewers (no token, no turn, records
  numbered without gaps, the header's seat). Over loopback: a spectator watches a game against the
  bot to its end within a limit of one, a second is refused, its `FetchReplay` is `NotSeated`.

### M2 T4b — The observation's completeness on the wire (2026-10-11)

- **The start.** #76 (T4) was merged; the branch restarted from `master` (the scoped verify on a
  clean worktree had no failing step but coverage, whose LLVM paths were not set; the workload
  −0.39 %). The user asked whether a host can turn spectators off: only the operator can, for
  every game (`[limits] spectators_per_game`); queued as T4c.
- **The wire, version 7** (*queued for the M2 review*): on `Observation` the wait phase and the
  hexes a removal cleared; on `SideView` the creature its Summon Elemental casts are bound to and
  its hero's spell-cost change; on `Stack` the base count, the retaliations per round, the flags
  `started`, `native` and `raised`, and the values the engine keeps per stack beside it (the clone
  link, the temporary creatures, the corpse's order, the binders as stack ids, Poison's tenths,
  the start hit points); on `Effect` its mastery, value and its shares of attack, defense and
  speed; on `OwnHero` the hidden magic (BAT-Q26): the spell damage bonuses (all, per school, per
  spell), the magic resistance, the duration bonus, `no_casting`, the level limit, the defences,
  `negates`, the opening spells and whether they are due, Eagle Eye's chance, spells and what it
  learned. Spell sets travel as handles, rates as basis points.
- **The completeness** (`map/mod.rs`): every engine struct the observation is made of
  (`Observation`, `Stack`, `SpellValues`, `ActiveEffect`, `SpellObstacle`, `TacticsPhase`,
  `HeroView`, `OwnHeroView`, the hero's damage, Ballista, tent, spell bonuses, defences and
  opening spells, `Rate`) is named in a pattern without `..`: a new field fails the build until it
  is mapped or bound to `_` under its reason, as a new variant does (ADR-0018 point 5 as
  amended); the queue asked for a test, the build is the earlier and surer check. Left out on
  purpose: a rate's single-precision value (the rules' arithmetic, quirk Q-0005); a stack's base
  attack, defense and speed (the values now are on the wire, the effects' shares with the
  effects); the values the stack's effects materialise (protections, slayer, fire shield, frenzy,
  spell immunity, mirror, status, the morale and luck changes; BAT-MAG-011), which follow from the
  effects with the spells' data; the traits other than the named ones (the creature's data). The
  removable obstacles' fields are private: read through their accessors. `h3-contracts` moved to
  `h3-protocol`'s dependencies for the hero's types (an edge `arch.toml` allowed already).
- **Tests** (h3-protocol 53, h3-server 27; the scoped verify with no failing step, coverage
  100 %; the workload +1.00 % against −0.39 % on `master`, the larger snapshots' encoding:
  re-baselined at 275 849 212): the mapping test gives every new field a distinctive value and finds it on the wire; the
  hygiene properties unchanged (the new hero fields ride in `own_hero`, which only the hero's side
  gets).

### M2 T4c — The host's spectator setting (2026-10-11)

- **The start.** #78 (T4b) was merged; the branch restarted from `master` (the code the T4b
  session verified). The user asked for the task and answered its two questions: the host changes
  the setting only before the start; a new game takes spectators unless its creator says otherwise.
- **The wire, version 8** (*queued for the M2 review*): `CreateGame`'s `spectators: Option<bool>`
  (`#[serde(default)]`: left out, or `None`, the game takes them); `SetSpectators { seq, open }`,
  answered `SpectatorsSet { n, seq, open }` (numbered, the host's seat) or `Rejected` (`NotSeated`,
  the new `NotHost` and `AlreadyStarted`); `Goodbye { SpectatorsClosed }` for each spectator a
  closing ends; `GameInfo::spectators`: the host's setting on a server whose limit is above 0,
  false while paused.
- **The session core** (`h3-protocol`, logic, 100 %): `GameConfig::watchable`, the creator's
  choice; `SetSpectators` from the host before the start sets it, closing drains the spectators;
  a spectator's `Join` is refused `NoSpectators` while closed; `Session::takes_spectators` for
  the lobby. **The setting is an entry once, at the start** (`Entry::Spectators` just before
  `Started`), not at each change: a game that never started is not restored, so only the
  setting it started with must last, and a toggling host cannot grow the journal or make the
  server sync a line per message (the first draft journaled every change; caught in the
  session's own review). `Session::restore` re-runs the entry. The lobby's `create` and `update`
  carry the listed value.
- **The server** (*provisional*): `net.rs` passes the creator's choice (left out: open) to the
  registry, which lists it within the server's limit; the journal's `Spectators { open }` line
  (`JOURNAL_FORMAT_VERSION` 3: a format-2 journal is void after the upgrade); a restored game
  takes its setting from that line; the game's thread reports the setting with its phase and
  seats. Not built: an offer's own setting (M4's ladders, whose games have no host).

### M2 T5a — Shutdown, drain, the deadlines of abandoned games (2026-10-11)

- **The start.** #79 (T4c) was merged; the branch restarted from `master`. T5 as cut at M1's
  checkpoint held six tasks' worth; split into T5a (this), T5b (hardening) and T5c (the fuzz
  harness, the replay download, M2's closure) in `QUEUE.md`.
- **Shared** (its own commit, the pull request `cross-lane`): `tokio`'s `signal` feature in the
  workspace, ADR-0018 point 3 amended (SRV-Q12 (c)); it brings `signal-hook-registry` and `errno`
  (Apache-2.0 OR MIT; `cargo deny` licenses, bans and sources pass).
- **The wire, version 9** (*queued for the M2 review*): `Refusal::Draining`.
- **The session core and the lobby** (`h3-protocol`, logic, 100 %): `Session::seated` (a
  connection holds a seat) and `Session::suspend` (the host pauses a running game none of whose
  seats is held, as the host's `Pause` would: the entry, the spectators' `Goodbye { Paused }`);
  `Lobby::drain` (every creation refused `Draining`) and `Lobby::in_play` (the games that wait or
  run).
- **The server** (*provisional*): `Running::drain`, `in_play`, `drained` and `shutdown`; `main`
  drains at the first SIGINT or SIGTERM, stops once drained or at a second signal. The stop is a
  `watch` the listener and every connection select on (`Goodbye { Shutdown }`; the listener then
  waits up to 3 s for the connections to close) and a `ToGame::Stop` to every game's thread (its
  connections hear it, it leaves; a waiting game's journal goes, the others stay). A drain's
  `ToGame::Drain` ends only waiting games. `[limits] empty_game_ms` (30 minutes) and
  `paused_game_ms` (72 hours), 0 for none: a sweep task ticks every game's thread
  (`ToGame::Tick`), which pauses a running game whose seats stayed empty that long, and voids a
  paused game (`<data>/void/`, the reason "abandoned") whose pause is older; after a restart the
  pause's age is the journal's (its last write). Clocks: `tokio::time::Instant` (the workspace's
  clippy bans `std::time`'s; a file's age is `metadata().modified()?.elapsed()`, a `Duration`).
- **Tests** (h3-protocol 56, h3-server 31): the session's suspend (held seats, an empty running
  game, paused, resumed by a token); the lobby's drain and its count; end to end: a drain ends a
  waiting game (its journal gone), refuses a creation, waits for the running game's end, and the
  stop closes the connections and the listener; a stopped server's game restores at its next
  start and plays to its end; an abandoned game pauses (its spectator told) and goes void at its
  deadlines; the configuration's new bounds. The binary, run by hand: SIGTERM drains, stops,
  exits 0.

### M2 T5b — The connection's bounds (2026-10-11)

- **The start.** #83 (T5a) was merged; the branch restarted from `master` (the scoped verify had
  no failing step but the example configuration's test, which read an edit made while it ran).
  The user asked about ranked games (one at a time, a pause only by agreement, the paused game's
  deadline): weighed as SRV-Q13 and answered (the absent player forfeits; the pause's length
  negotiated within the ladder's bounds), for M4; the ladder ADR draft's point 8 amended. T5b as queued
  held two tasks' worth again; split into T5b (this: the connection's bounds) and T5c (memory
  in bytes); the old T5c is T5d.
- **The session core** (`h3-protocol`, logic, 100 %): `Session::holds` (a connection holds a seat
  or watches). No wire change: `PROTOCOL_VERSION` stays 9.
- **The server** (*provisional*; `net.rs`, `game.rs`): `[limits] messages_per_address` (40 a second
  across one address's connections, counted with the connection's own rate in its counted place;
  the message beyond it closes its connection, `RateLimited`); WebSocket control frames (pings,
  unasked pongs) arrive as `Incoming::Control` and count in both rates without keeping the
  connection from idling; `hello_timeout_ms` (10 s from the handshake) and `lobby_timeout_ms`
  (60 s in no game, from the hello or from leaving one), both `Goodbye { IdleTimeout }`. A
  refused join: the game counts each connection's messages; when a connection holds nothing after
  its `k`-th message, the last frame of the answer carries `Frame::left = Some(k)`, and the
  connection's task leaves the game (the registry's count and `ToGame::Closed`) only if it passed
  the game exactly `k` messages, so a second join sent before the first one's refusal keeps the
  seat it takes.
- **Not built** (*queued for the M2 review*): a separate rate for automated seats (T3's note): no
  client can be known as an agent before accounts; M3's bot accounts carry it.
- **Tests** (h3-protocol 57, h3-server 35): the session's `holds` (a seat, a watch, a refused join,
  after a disconnect); units over the fake transport: a refusal marked after the last message
  leaves the game, one marked after an earlier message does not (checked by a mutation that
  ignores the count); the address's rate shared by two places, another address apart; end to
  end: pings cut off a connection at its rate, an address's second connection is cut off by the
  shared rate while the first goes on in the next second, a connection without a hello and one
  that only lists games are cut off at their deadlines while a seated one is not, a refused
  connection no longer keeps a waiting game listed and meets the lobby's deadline, two joins at
  once take the second seat and keep it; the configuration's new bounds. Mutations that skip the
  address's rate, that let pings pass the rate or that never leave after a refusal each fail a
  test.

### M2 T5c — Memory bounded in bytes (2026-10-11)

- **The start.** #86 (T5b) was merged; the branch restarted from `master` (the scoped verify had
  no failing step; the workload +0.00 %).
- **The wire, version 10; the record's format 2** (*queued for the M2 review*):
  `RecordHeader::first`, the number of the record's first message. A viewer's record is the
  window of its latest messages within `GameConfig::record_bytes` (the bytes of its lines, each
  with its line break): after each numbered message the oldest go while the record holds more,
  the newest always stays, the numbers go on; `Record`'s lines run from `first` to `n`.
- **The session core** (`h3-protocol`, logic, 100 %): `Viewer` with a `VecDeque` of frames, its
  bytes and its bound; `GameConfig::record_bytes`.
- **The server** (*provisional*): `[limits] record_bytes` (512 KiB) and `outbound_bytes` (2 MiB; a
  record must fit twice, since its frame escapes its text once more); `game::Outbox` and
  `FromGame`, a connection's queue counted in bytes on both ends (the game adds before it queues,
  the task takes off what it takes out, an atomic count with relaxed order, a single producer); a
  frame that would pass the bytes or the frames drops the connection (`TooSlow`), a goodbye is
  queued whatever the bytes. The workload's sessions take the server's default bound.
- **Not built** (*queued for the M2 review*): one `FetchRecord` in flight as a rule of its own, which
  the queue's bound in bytes makes unnecessary for memory. Found: a battle has no round limit, so
  an endless game grows its journal (inbox).
- **Tests** (h3-protocol 58, h3-server 38): the record's window (200 queries against a 4 KiB
  bound: the oldest gone, numbered on without a gap, no more gone than had to; the other seat's
  record its own; a bound below one message keeps the newest alone, a spectator's too); the queue
  counts its bytes (a frame beyond them refused, a goodbye queued anyway, a closed queue counts
  nothing); a queue full in bytes drops its connection like one full in frames; the task takes
  off what it takes out; end to end, a client's record through the server stays within its
  bound; the configuration's new bounds and the record-fits-twice rule. A mutation that never
  trims the record fails the session's and the end-to-end test.

### M2 T5d — The decoder's mutation tests, the public archive (2026-10-11)

- **The start.** #88 (T5c) was merged; the branch restarted from `master` (its CI green). The
  user answered SRV-Q14 (mutation tests now, `cargo-fuzz` later) and SRV-Q15 (finished games'
  replays public). T5d as queued held the closure too; split into T5d (this) and T5e (M2's
  closure).
- **Mutation tests** (`h3-protocol/src/tests/mutation.rs`): every sample message of the wire tests,
  encoded, mutated one to three times; the decoders never panic, what still decodes (client or
  server) encodes back to the same message, and a client message the hello gate passes is handled
  by a running game of the `full` scenario. A second property replaces only values in client
  frames (plausible ids and hexes, extremes, odd strings), so about one frame in six still decodes
  and reaches the session (one in two hundred with every mutation). `PROPTEST_CASES=100000`
  for a longer run.
- **The wire, version 11** (*queued for the M2 review*): `ListReplays`, `FetchArchived`,
  `Replays`, `ReplayInfo { id, offer, game }`, `Refusal::NoSuchReplay`; `Replay` numbered 0 for
  an archived one. **The session core:** `Session::watchable` (the host's setting itself).
- **The server** (*provisional*; `archive.rs`): the archive in the registry, read back at start
  (before the restore, which may finish a game) from `<data>/replays/` (listed) and
  `<data>/replays/closed/` (a game closed to spectators), oldest first by their last write; a
  verified game's replay goes to the one its setting names and joins the archive; beyond
  `[limits] replays_kept` the oldest file goes. `FetchArchived` looks the id up in the archive
  (never a path from the client) and reads the file off the task (`spawn_blocking`).
- **Tests** (h3-protocol 61, h3-server 40): the mutation properties and each mutation's effect;
  a replay's name parsed into its info, others refused; end to end: four games against the bot
  (one closed), the two newest open ones listed newest first, the oldest file gone, the closed
  one kept apart; a later page and one past the end; a client in no game downloads the newest,
  which is the file and verifies; ids not listed refused; a restart lists the same; the new bound.

### M2 T5e — M2's closure (2026-10-11)

- **The start.** #93 (T5d) was merged; the branch started from `master` (its CI green). The scoped
  verify had no failing step, the workload +0.06 % (no re-baseline).
- **Closure.** M2's exit criteria written in the epic file; the client lane's inbox has the content
  check (`E16-design.md` §3) and what a restart does to a viewer's numbers and record (a line in
  `docs/lanes/client/QUEUE.md`, cross-lane with the user's consent); the inbox's M2 items placed
  (`QUEUE.md`: ids unique for a server's life and the verification before `GameEnded` to M4, the
  automated seats' rate with the bot accounts, the commands-per-game limit to M3 before the
  internet; the viewer's record across a restart documented instead of kept). The M3 refinement
  queued, waiting for the checkpoint (SRV-Q16).
- **The reviewer agent** (fresh, read-only, over everything M2 changed in the two crates; 1 major,
  8 minor findings; identity, rejection, projection and secrets to clients, panics from client
  input sound). Fixed (*provisional* in their shape):
  - (major) **No file I/O under the registry's lock.** A creation held the lock while it created
    and synced the journal and spawned the thread; a resume read the journal under it; a waiting
    game removed its journal under it. One address creating games in a loop could stall every
    game and connection task behind the fsyncs. Now `game::launch` runs a game's preparation on
    its own thread (a new game's secrets and journal, a paused one's journal read back and
    voided there if it does not restore), and a waiting game's journal goes after the lock. A game
    is listed before its journal exists; it sends nothing before it is synced, so a crash loses
    only a game nobody holds a token of. A creation whose secrets or journal fail now ends with
    `Goodbye { Shutdown }` after its `GameCreated`, and a resume whose journal no longer reads too
    (it was `Refused { NoSuchGame }`).
  - **The creator's or resumer's join first.** The registry handed a new or resumed game's inbox
    out before the binding connection's opening was queued, so a stranger's join could take a new
    game's creator's seat (ids are sequential), or a message could reach a resuming game before
    its resumer and pause it again. `registry::Opening::first` queues the opening in the fresh
    inbox under the lock.
  - **A refused join no longer restarts the lobby's deadline** (a connection sending a refused
    join every 50 s kept its place for ever, against `06-security.md`). `Frame::held` marks a frame
    to a connection that holds a seat or watches; the deadline restarts only after leaving a game
    the connection was in, and waits while it is bound.
  - **A paused game's deadline survives restarts.** `Writer::reopen` truncated every journal to
    its own length, which refreshes its last write on Linux, so a server restarted within 72 hours
    never voided a paused game; it truncates only a torn line now.
  - **No journal text in the log.** A void journal's reason quoted the replay parsers' errors,
    which may quote the seed; fixed text now (the header's names only a field).
  - **The replay written whole or not at all** (`archive::write`: a `.part` file, synced,
    renamed, the directory synced, then the journal goes); a `.part` a crash left is removed at
    the next start, and the journal writes the replay again.
  - **A game thread that panics** leaves the lobby (`game::Panicked`), its journal kept.
  Placed in the inbox (`QUEUE.md`, the user decides at the checkpoint): a spectator keeps a waiting
  game whose creator left (no deadline for waiting games); an archived replay goes out beside the
  outbound queue's byte bound; a non-host seat repeating `Pause` fills the viewers' records; the
  per-address limits behind a reverse proxy; `Drain`, `Stop` and `Tick` lost when a game's inbox
  is full. For the user: a replay's publicity is its host's setting alone.
- **Tests** (h3-server 43; the scoped verify with no failing step): a journal reopened whole keeps
  its last write; refused joins do not keep a connection in the lobby (fails if a refused join
  restarts the deadline, checked); a created game's creator joins before a stranger who asks for
  its seat at once. Three runs of the server's suite in a row passed.

### M3 T1 — The login on the wire, sans-I/O (2026-10-11)

- **The start.** The same session as M2's closure: #96 merged, the user passed M2's checkpoint
  (SRV-Q16) and refined M3 (SRV-Q17, ADR-0019 accepted); the branch restarted from `master`.
- **`account`** (`h3-protocol`, logic, 100 %): `is_login_name` (3–20 of `a–z 0–9 _ -`; the
  client lowercases, the derivation is salted with exactly this text), `is_display_name` (3–24
  ASCII letters, digits, `_ - .`, single inner spaces; *provisional*), `display_key` (ignoring
  case), `to_hex`/`from_hex` (lowercase only), `login_message` and `rekey_message`: a purpose
  with its version (`h3-login-v1`, `h3-rekey-v1`), then the server's id, the challenge, the login
  name and the display name (a re-key: the new key), each text after its length as 4 bytes
  big-endian, so no two lists of texts sign alike (*provisional*). No cryptography here.
- **The wire, version 12** (*queued for the M3 review*): `Welcome` gains `id` and `challenge`;
  `Login`, `Rekey`, `Rename`, `SetListed`, each with a `seq`, answered `Account { seq, display,
  listed }` or `Refused` (`BadLogin`, `BadName`, `NameTaken`, `NotLoggedIn`,
  `AlreadyLoggedIn`; the connection stays open).
- **The hello gate** (`connection`): built with the connection's challenge (the host draws it)
  and whether anonymous play is allowed; the welcome names the host (`Host { program, id }`). An
  account's request of the right form, in the right state, goes to the host as
  `Received::Account(AccountRequest)` with the bytes its signatures are over; a wrong form is
  refused there (`BadName`, `BadLogin`), a request before the login `NotLoggedIn`, a second login
  `AlreadyLoggedIn`; only `Connection::logged_in`, the host's yes, logs in. Without anonymous play
  `Join` and `CreateGame` wait for the login. The session ignores the account's messages.
- **The server** (*provisional*, until T2a): a challenge of 32 bytes of OS randomness per
  connection (none, no connection); the id `ws://<the address it listens on>`; every account's
  request refused `BadLogin` (SRV-STUB-1); anonymous play on. The workload's gate takes a fixed
  challenge.
- **Tests** (h3-protocol 68): the welcome's form; a login handed over with its signed bytes,
  logged in only on the host's yes, then no second; logins of the wrong form refused, changing
  nothing; the re-key, rename and preference only after a login; without anonymous play joins and
  creations wait for it; a property: whatever a client sends, it never logs itself in nor
  reaches the host with another account's request; the names' and hex rules; the signed bytes'
  layout; the new messages in the wire samples (round trips, the mutation tests), `Login`'s
  JSON; a third of the mutated frames reach a logged-in gate.

### M3 T2a — The Authenticator and the player log (2026-10-11)

- **The start.** #99 (M3 T1) and #100 had merged; the branch started from `master`, whose scoped
  verify passed (the workload without drift).
- **The crates** (the user, SRV-Q17): `ed25519-dalek` 3.0 (default features) and `argon2` 0.6
  (`alloc`, `zeroize`; without `password-hash`); 15 new crates built, all BSD-3-Clause or MIT OR
  Apache-2.0; `cargo deny check` passes (the duplicates it warns of were on `master`). The
  workspace's entries and `arch.toml` are shared: a commit of their own on the lane's branch.
- **`accounts`** (*provisional*): the `Authenticator` trait checks a signature
  (`verify(key, message, signature)`); `Ed25519` uses `verify_strict` (a small-order key or a
  non-canonical signature never holds; a test forges the identity key's signature that a lax check
  accepts). `Accounts::answer` takes the gate's `AccountRequest`: the signature first, then the
  player log under its own lock: a known login name with its key logs in (a display name it names
  is ignored), with another key `BadLogin`; an unknown one registers if it names a free display
  name (`NameTaken` otherwise), `BadLogin` without one. Re-keys, renames and the preference are
  refused `BadLogin` until T2b (SRV-STUB-2; SRV-STUB-1 removed).
- **`players`** (*provisional*): `<data>/players.log`, `{"Registered":{"login","key","display"}}`
  per line, owner-read-write, synced before the answer, the directory synced when the file is new;
  read back at start: a torn last line dropped and cut, a line that does not read, names that break
  the rules, a bad key or a name registered before stop the start, the error naming the line only.
  After a failed write nothing more is written (a torn line stays last) and registrations are
  refused; known accounts still log in.
- **`net`**: the connection's task answers an account's request through `spawn_blocking`, then
  `Connection::logged_in` on a login's yes; `Service` (was `Identity`) carries the program, the id,
  `anonymous` and the accounts. Failed logins (the host's `BadLogin`, not a request of the wrong
  form) count per address in a minute's window kept beyond the address's connections; beyond
  `[limits] failed_logins_per_address` (10), and for any login while the address is at it, the
  connection closes `RateLimited`; the address's other requests pass. `Rate` gained its window.
- **The configuration**: `[server] public_url` (the server's id; `ws://` or `wss://`, then 1–200
  visible ASCII characters; without it `ws://` and the bound address) and `anonymous` (default
  true); `[limits] failed_logins_per_address`; the example file.
- **The client**: `client::Key` (`derive`: Argon2id 64 MiB, 3 passes, 1 lane, version 0x13, salt
  `h3-account-v1:<login>`, then the Ed25519 key of the seed; `from_seed`, `public`, `sign`);
  `Client::welcome` and `Client::login` (signs the welcome's id and challenge). The test vector
  (`E16-design.md` §10) was computed independently with Python's `argon2-cffi` and PyNaCl, and
  `Key::derive` matches it.
- **Tests** (h3-server 52, +9): the test vector; registration, login on a new connection, a
  taken display name in another case, `AlreadyLoggedIn`, the accounts after a restart and the
  log's two lines; logins signed for another `public_url`, with another connection's challenge,
  by another key for the account's key, and by another account's key refused, changing nothing;
  without anonymous play creations and joins wait for the login, the lists do not; failed logins
  beyond the limit close the connection and bar the address's next one, requests of the wrong form
  do not count; the player log's reading (a torn line, five bad logs, a failed write); Ed25519's
  strictness; the configuration's new fields. The workload as at T1 (296 420 974 Ir, +0.14 %
  against its baseline; no login in it).

### M3 T2b — Re-keys, renames, the listing preference, the operator's rebind (2026-10-11)

- **The start.** #101 (M3 T2a) had merged; the branch restarted from `master` (the same tree
  #101's CI verified).
- **`players`** (*provisional*): the lines are typed events (`Event`: `Registered`, `Rekeyed`,
  `Rebound`, `Renamed`, `Listed`), a key through `Hex` (hex in the log, bytes in memory). One
  check against the accounts as they stand serves reading and writing: names by their rules, a
  login name registered once, a display name free or the account's own (ignoring case), the other
  events about a known account. `record` checks, appends and syncs, then updates the tables.
- **`accounts`**: `Rekey`: the new key's signature first, then under the log's lock the account's
  key's (both over the gate's `rekey_message`), else `BadLogin`; a re-key to the key it has
  answers without a line; connections logged in already stay so; a failed re-key does not count
  as a failed login (the connection holds the account already). `Rename`: `NameTaken` when another
  account holds the name; one's own in another case is free. `SetListed`. Each answered `Account
  { seq, display, listed }`; SRV-STUB-2 removed. `Authenticator::accepts`: whether a key can sign
  at all (a point that is not weak).
- **The lock**: `<data>/lock`, `File::try_lock` (Rust 1.89+), taken first by `start` and held by
  `Running` until `shutdown` returns (not by the connections' tasks, which may linger), and by the
  operator's command; a second server on the same data directory refuses to start ("in use").
- **The rebind**: `h3_server::rebind(config, login, key)`: the key checked first (64 hex digits,
  an Ed25519 key that is not weak), then the lock, then the account; a `Rebound` line; the
  account's display name. `h3-server rebind <config.toml> <login> <public-key>` (*provisional*),
  exit 1 with the reason, 2 with the usage.
- **The client**: `Client::rekey` (signs the welcome's id and challenge), `rename`, `set_listed`.
- **Tests** (h3-server 56, +4): a re-key before the login, by a key not the account's, signed for
  another challenge refused; after it only the new key logs in, also after a restart, and a
  re-key to the same key writes no line; renames unique ignoring case, one's own in another case,
  a freed name taken by another, a bad name refused by the gate, the preference, both after a
  restart, the log's six lines; the rebind refused while the server runs (and a second server
  refused), for an unknown account, a short key and the identity point, then the new key alone
  logs in after the start; the player log's events read back, a taken name and an unknown
  account refused unwritten, two more bad logs. The command smoke-tested by hand (usage, a bad
  key, an unknown account).

### M3 T3 — Seats bound to accounts (2026-10-11)

- **The start.** #102 (M3 T2b) had merged; the branch restarted from `master`. The baseline
  `verify --scope server` passed from a worktree of `master` (bench-check without drift).
- **The session core** (`h3-protocol`, *provisional*): the host's `Session::logged_in(conn,
  login)` before a connection's join (forgotten at its disconnect). A seat taken the first time by
  a logged-in connection belongs to the account (`SeatState::account`, the entry
  `Entry::TakenBy(side, login)`; `Entry` lost `Copy`); one taken anonymously stays the token's
  (`Entry::Taken`). Who may take a seat is one public function, `session::refusal((token, issued,
  account), token, login)`, which the registry also applies to a paused game's seats: an account's
  seat is its account's alone whatever the token (else `SeatTaken`, no new refusal); another seat
  is taken without a token the first time and re-taken with it. An account's `Joined` carries no
  token (the journal's first line still holds one per player seat, which takes nothing).
  `Session::accounts()` names the seats' accounts. The account is fixed at the first take: a
  connection that logs in after it opened a game plays that game as it opened it; one account may
  hold both seats (playing oneself from two devices).
- **The wire** (version 13): `GameInfo::seated` (`Seated { seat, display }`: the seats that belong
  to accounts, by display name; anonymous and bot seats unnamed), `GoodbyeReason::Rekeyed`; the
  docs of `Join`, `Joined`, `SeatTaken`, `Replaced`, `Phase::Paused`. `Lobby::seat(game, seated)`.
- **The journal** (format 4): `Taken { side, account }`, the account left out for an anonymous
  seat; a format-3 journal is void at start, as every older format is.
- **The server**: `ToGame::Open` and `registry::Opening` carry the connection's login (the gate's,
  when the task routes the join or the creation); the registry holds the `Arc<Accounts>`
  (`Service` shares it), a paused game the seats' accounts (`Hosted::Paused::accounts`). A game's
  thread names its seats in the lobby whenever their accounts change (`game::seated`, display
  names as they stand, looked up on the game's thread outside the registry's lock; a rename shows
  at the next change, *provisional*); a restored game is listed with them. `finish` lists a
  replay only if the host left the game open and every seat's account lets it (an account the log
  does not know cannot).
- **A re-key closes the account's other connections** (the T2b inbox item): `Service::sessions`
  maps (login, connection) to a `Notify`; a connection is entered before its login's key is
  checked (removed if refused), so a re-key committed after the check reaches it; a re-key that
  changed the key (`Accounts::answer` says so) notifies the account's other connections, which
  close `Goodbye { Rekeyed }`; a re-key to the same key closes nothing.
- **Tests**: `h3-protocol` 70 (+2): an account's seat re-taken by its account (replacing a holder,
  any token), refused to another account, an anonymous connection and the token; an anonymous
  seat's token for a logged-in connection; a login forgotten at the disconnect; the seats bound
  again by a restore; `refusal`'s cases; the lobby's names; the wire's new field and reason.
  `h3-server` 59 (+3, `tests/seats.rs`): a seat re-taken by its account after a drop, replaced,
  paused and resumed by the account, after a crash (the journal and the player log), and refused
  to another account, a stranger and the journal's token, then played to a replay that verifies
  and is listed; the lobby names an account's seat and not an anonymous one; an opted-out account's
  replay archived unlisted, listed after it opted in; a re-key closes the account's other
  connection, the re-keying one and other accounts stay, a re-key to the same key closes nothing.
  `crashed()` copies the player log too. The suite ran three times without a failure.
- **Not done here**: ADR-0018 point 8's text still names only the host's setting (ADR-0019 point
  2 carries the decision); its amendment joins `06-security.md`'s accounts in T5's shared change.

### M3 T4a — A game's bounds (2026-10-11)

- **The command limit** (*provisional*): `[limits] commands_per_game` (default 10 000, 1 to 1 000
  000). The configuration refuses a limit whose longest replay would not fit `outbound_bytes`
  (`REPLAY_BYTES_PER_COMMAND` 160: a command's line of at most 48 bytes and a checkpoint's of at
  most 32, doubled for the frame's JSON escapes; `REPLAY_HEAD_BYTES` 64 KiB for the rest): the
  default's bound is 1.6 MB of the 2 MiB. A game whose journal holds that many commands and that is
  not over is void after the step that reached it: its connections hear `Goodbye { CommandLimit
  }` after that step's frames, it leaves the lobby, its journal moves to `<data>/void/`, no replay
  is written, and connections on their way to it hear the goodbye too. The bots' answers within
  the step may take it a few commands past the limit; the check is the game thread's, not the
  session core's. A game restored past the limit (a crash after the step's sync, or a lowered
  limit) is void the same way at its start; a paused one when it resumes. The archived replay's
  size is now bounded by the limit too.
- **A waiting game without a held seat leaves** (the M2 review's item): after a step in which a
  waiting game holds no seat (its creator left), it leaves the lobby even while spectators are
  bound to it; they hear `Goodbye { Abandoned }`, a connection whose join it refused leaves on its
  own, connections on their way hear the goodbye, its journal goes (it never started).
- **The wire**: `GoodbyeReason::CommandLimit` and `Abandoned`; the version stays 13 within this
  pull request (T3's).
- **Tests** (`h3-server` 62, +3, `tests/bounds.rs`; the configuration test +3 cases): a bot game
  with a limit of 6 is void (the player and a spectator told, no end, not listed, the journal void,
  no replay); a game restored past a lowered limit is void at the start; a waiting game whose
  creator left with a spectator watching leaves (the spectator told, nothing void).

### M3 T4b — Behind a reverse proxy (2026-10-11)

- **Trusted proxies** (*provisional*): `[server] trusted_proxies` (addresses, none by default,
  compared after `to_canonical`). A connection from one of them holds a place in the total only
  (`Place::proxied`) until its handshake; the handshake's callback (`Forwarded`, tungstenite's
  `Callback`) reads the last entry of the last `X-Forwarded-For` header (the address the proxy
  itself saw; a client cannot forge it through a proxy that sets or appends the header), then the
  connection takes its place as that client, or as the proxy without a header that reads; a
  client without a place is closed after the handshake (a direct one before it). The standard
  `Forwarded` header is not read. A forwarded header from any other peer is ignored.
- **IPv6 by prefix**: every limit per address (connections, messages, failed logins, the lobby's
  games, the journal's origin) counts an IPv6 address by its /64 (`net::counted`), an IPv4-mapped
  one as its IPv4 address.
- **The operator's setup**: `crates/h3-server/README.md` (running, the data directory, the
  signals, `rebind`; on the internet: loopback, `public_url`, `trusted_proxies`, the proxy's
  WebSocket upgrade, header and idle timeout, with nginx and Caddy examples);
  `server.example.toml` names the field.
- **The client**: `Client::connect_forwarded(address, forwarded)` sends the header as a proxy
  does.
- **Tests** (`h3-server` 66, +4): two clients behind a trusted proxy each take their place with
  one connection per address, the last entry counts, an IPv6 client by its /64, the proxy itself
  without a header, a freed place taken again; behind an untrusted peer the header is ignored;
  `counted` and `forwarded_for` (several entries and headers, none, garbage) unit-tested.

### M3's reviewer agent (2026-10-11, before T5)

- **The review** (T5's item, run before this pull request so that its fixes ride it): a fresh,
  read-only agent over everything M3 changed in the two crates (`eb52954^1..`); 1 major, 5
  minor. Nothing found in: acting as another account, taking an account's seat with a token,
  forging an address through the proxy path, leaking tokens, keys or seeds, leaking counts,
  lost wakeups, the registry's lock rules, the format-4 restore, panics from client input.
- **Fixed** (*provisional* in their shape):
  - (major) **Account changes had no limit**: registrations, re-keys, renames and preferences
    each sync a line under the player log's lock, which every login waits on; one address could
    grow the log, its memory and the start without bound. Now `[limits]
    account_changes_per_address` (20 an hour, beyond the connections' lifetimes) counts every
    request that may write a line (a login naming a display name included); the one beyond
    closes its connection `RateLimited`; a login without a change still passes.
  - **The re-key's kick before anything else**: a connection's next client message is handled
    only after its kick is taken (`kicked`, a `Notify` permit taken without waiting): an old-key
    session's pipelined join or rename does not slip in. `Service::sessions` keeps the key each
    connection logged in with: only those with another key than the new one are kicked (a login
    with the new key racing the re-key stays), the re-keying one's key is updated; a failed login
    drops a signal a re-key gave it meanwhile.
  - **A refused change's line cut off again** (`players::append`): a write or sync that failed
    truncates the log back to its length before the line (and syncs) where the file allows, so a
    whole line the server refused does not come back at the next start.
  - **An abandoned waiting game tells every connection** (a joiner whose join is still on its
    way heard `TooSlow`); one whose join it refused leaves at its refusal and never reads it.
  - **A warning at start** without `public_url` when the server listens on an unspecified address
    or behind trusted proxies: logins sign an address no client dials.
- **Left** (the inbox): the player log's readers (logins, the games' lookups) still wait behind a
  write's sync, now bounded by the rate; a rename an old-key session sent before the re-key's
  commit, while its answer is off the task, can still land.
- **Tests** (`h3-server` 67, +1): an address's account changes beyond the limit close its
  connection, a registration too, a plain login passes; the configuration's range.

### M3 T5 — M3's closure (2026-10-12)

- **The user's choice**: T5 rides #105 as separate commits, the pull request labelled
  `cross-lane` (the shared docs and the client lane's inbox).
- **The shared change**: `docs/06-security.md`'s hosted games carry the accounts (the derivation,
  the signed login, the strict check, the re-key closing the other sessions, the rebind, the
  limits per address on failed logins and on changes), seats by account, the listing by the
  seated accounts, the command limit, the abandoned waiting game, the proxies and the /64, the
  exposure behind a TLS proxy, and "Not covered yet" brought up to date. ADR-0018 point 8 amended
  (a game a seated account opted out of is archived unlisted, the user's SRV-Q17) and point 6
  (seats bound to accounts since T3).
- **The client lane's inbox** (cross-lane): the key's derivation with its test vector and the
  cache, the login only for the id the client dialed, the re-key, seats by account, the new
  goodbyes.
- **M3's exit criteria**, each shown: the full verify green in CI on #105 (`h3-protocol` at
  100 %); over loopback (`h3-server`'s tests): the registration and login with the derived key
  and its test vector (`tests/accounts.rs`); logins for another server, with another challenge or
  by another key refused (same); a seat re-taken by its account from a new connection, without a
  token, also after a restart (`tests/seats.rs`); a re-keyed account logging in with its new key
  only (`tests/accounts.rs`); a display name changed and unique (same); anonymous play as
  configured (same); a game beyond its command limit void, a waiting game without a held seat
  leaving (`tests/bounds.rs`); the client's address counted behind a trusted proxy
  (`tests/proxy.rs`). And: `06-security.md` carries the accounts; the reverse-proxy setup is
  documented (`crates/h3-server/README.md`); the client lane's inbox has the login; the reviewer
  agent's major finding is fixed (its record above); the lane HANDOFF, this log and `QUEUE.md`
  are current.
- **The checkpoint**: the user's, SRV-Q18 (the review list, the inbox's placement, what comes
  next): passed 2026-10-12, the review list as built, the M3 inbox later, M4's refinement next
  (SRV-Q19, `docs/OPEN-QUESTIONS.md`).

### M4 T1 — Ladders, ratings and the results log (2026-10-12)

- **The configuration** (*provisional*): `[[ladder]]` (`config::Ladder`): `id` (1–32 of `a–z
  0–9 _ -`, the log's file name), `name` (a display name's rules), `scenarios` (relative to the
  file), `profile`, `accept_ms` (30 s), `grace_ms` (5 min), `grace_total_ms` (10 min; the user,
  SRV-Q19), `pauses` (0) and `pause_ms` (0, needed when `pauses` is not), `spectators` (true);
  the bounds checked as the limits are; ids distinct; none by default. The example has `arena`.
- **The pool**: each scenario compiled at start as an offer named by the ladder's id
  (`game::Offer::load`), one ruleset hash (`content_hash`) for all or the start refuses; not kept
  yet (T2 keeps it, when matches use it).
- **Glicko-2** (`h3-server`'s public `rating`): Glickman's 2013 steps, his defaults, τ = 0.5, ε =
  10⁻⁶, the Illinois iteration (`f(C)·f(B) ≤ 0`) bounded at 100 steps (*provisional*); `game`
  rates one game for both players, `period` the general step; `Standing` (the rating, games, wins,
  losses, draws, no-shows). `exp` and `ln` are banned in the workspace (ADR-0003 §3): two local
  `#[allow(clippy::disallowed_methods)]` with the reason, as `Cargo.toml`'s lint header allows
  adapters (review list). The test vector: Glickman's example within the paper's rounding (it
  rounds μ' first: 1464.06 for 1464.0507) and to 10⁻⁹ against an independent Python
  implementation of the same steps (1464.050670539, 151.516524124, 0.0599959843); a win between new
  players, a draw between unequal ones, a period without games; a rating's JSON reads back bit
  for bit.
- **The results log** (`ladders.rs`, *provisional*): `<data>/ladders/<id>.log`, lines `Season {
  season, ruleset }` (`0x` and 16 hex digits), `Rated { game, replay, accounts, outcome, forfeit,
  ratings }`, `NoShow { game, replay, accounts }`; checked on reading (seasons in order from 1, a
  game after a season, login names, two accounts, both known to the player log, valid ratings, no
  forfeit drawn) and before writing; the tables per season (the rows of the accounts that played
  or failed to show) and every account's latest rating across seasons. A new ruleset at start
  writes the next `Season` (the first at a ladder's first start): ratings and volatilities kept,
  deviations reset to 350; a log line says so. Only `Season` is written in T1; T3b appends the
  others. One lock for every ladder.
- **Shared log code**: `journal::open_log` and `journal::append_line` (open or create owner-only,
  a torn last line cut; a write synced, cut off again after a failure, and nothing written after)
  now serve the player log too.
- **The server**: `start` opens the ladders after the accounts (an account a line names must be in
  the player log); `Running::season` and `Running::standing` read them.
- **A flaky test fixed**: the verify at the session's start failed `a_restored_game_past_a_lowered_
  limit_is_void` under load: `game::too_long` took the game out of the lobby before moving its
  journal to `void/`, so a test that saw the game leave could still count no void journal. The
  journal now moves first, as on every other way to the void.
- **Tests** (`h3-server` 77, +10): the rating's four; the log's four (seasons by ruleset, the
  file's mode; rated lines read back bit for bit, a torn line cut, a season's reset; ten bad lines;
  a pool on two rulesets, an empty one); the configuration's checks and the example's ladder;
  end to end, a season per content change and an unknown account stopping the start.

### M4 T2 — The queue and the match (2026-10-12)

- **The queues, sans I/O** (`h3_protocol::ladder`, *provisional*): `Queues<C>` over the ladders
  (id, name, season, accept time); a logged-in account waits in one queue at a time (`NotLoggedIn`,
  `Draining`, `NoSuchLadder`, `AlreadyQueued` across ladders and connections, `InRankedGame` as
  the host says); `tick` gives up matches past their due time (who accepted waits again,
  `MatchCancelled`, its waiting time and its place kept; who did not is out, `Unqueued {
  Expired }`), then pairs each ladder's players greedily by rating (ties by order) within
  `window` of the shorter wait; `accept` (once per player; the second makes the `Matched`),
  `decline` and `dequeue` (`Dequeued`, the other back), `closed`, `drain` (`Unqueued { Draining }`),
  `list`, `waits` (by account), `holds` (by connection).
- **The wire** (version 14): five client messages, seven server messages, five refusals,
  `LadderInfo`, `UnqueueReason`, `GameInfo::ladder`; `Lobby::create_ranked` (the limit in total
  only); `Session::reserve` (a seat its account's before anyone joins, journaled as `Taken` with
  the account; nothing for a bot's seat or one taken already).
- **The server**: a pool's scenarios compiled as offers `<ladder>.<n>` (`game::Offer::ladder`),
  which a restore and a resume find beside the configured offers; the registry holds the queues,
  each queued connection's channel (`(text, still queued)`), the matches' games not over (a match
  over, or gone, frees its accounts) and the queues' clock; `registry::accept` creates an
  accepted match's game (a pool's scenario and the sides by `os_u64`, `Lobby::create_ranked`, the
  seats reserved on the game's thread and journaled before anything else) and tells both
  `MatchReady` (or `Unqueued { Full | Draining }`); `match_every` ticks the queues every second;
  a drain empties them. The connection's task reads its queue's channel, keeps the lobby's
  deadline waiting while queued (restarted when it no longer is), leaves its queue when it
  closes, and reads the account's rating (whole points) outside the registry's lock. A match's
  game that waits for its players neither leaves the lobby when idle nor as abandoned (until
  T3a's grace, SRV-STUB-3); nothing is rated (SRV-STUB-4).
- **Tests** (`h3-protocol` 70 → 78, `h3-server` 77 → 80): the queues' five (who waits; the window
  and its widening; both accepting; a decline, a `Dequeue`, a departure, an expiry with one or
  no acceptance; a drain) and a model-based property (random requests: no account matched twice
  or with itself, never outside the window, the counts agree; 5 000 cases once); the wire's
  corpora and JSON forms; `create_ranked`; `reserve` (refused to others, taken by the accounts,
  restored, not on a bot's seat). End to end: two players queue, accept, see their game listed
  with its ladder, are refused a second match meanwhile, play it out and queue again; a decline,
  an expiry and a departure put the other back, a queued connection outlasting the lobby's
  deadline; a match's game restored after a restart with its ladder, re-taken by account.

### M4 T3a — A ranked game's seats and forfeits (2026-10-12)

- **The session core** (`h3_protocol::session`, *provisional*): `GameConfig::ranked` (a `Grace {
  stretch_ms, total_ms }`, the ladder's `grace_ms` and `grace_total_ms`) makes a game ranked:
  `Session::new` makes `Entry::Ranked` its first entry (a restore whose configuration and journal
  disagree on it diverges at entry 0), no seat becomes the host (`Pause` and `SetSpectators` are
  rejected `NotHost`). The host's clock (`Session::elapse(now)`, milliseconds since the session
  began; a clock that goes back is ignored) times each player's seat while no connection holds
  it, from the session's start: a stretch beyond `stretch_ms`, or one that takes the seat's total
  beyond `total_ms` ("beyond": strictly more), forfeits; if the other seat is empty then too, both
  forfeit: void. `GameEnded` to both viewers and the spectators with `Outcome::Forfeit { side }`
  or `Outcome::NoShow {}`; `Entry::Forfeit(side)` for each. A stretch that ends with a join is
  `Entry::Absent(side, ms)`. Over by a forfeit (`Session::over`, `forfeited`), the battle stays
  where it stood: commands are rejected `BattleOver`, a join gets no turn and starts nothing, no
  absence counts any more (as after a natural end). A restore re-runs the entries: the totals
  kept, every player seat empty from the restore on (the downtime and a stretch running at the
  stop never count).
- **The wire** (version 15): `Outcome::Forfeit { side }` and `Outcome::NoShow {}`, only in
  `GameEnded` (the engine's results map as before); `NotHost`'s text names the ranked game.
- **The server**: a pool's offers carry the ladder's grace (`Offer::grace`), so new and restored
  games of a ladder are ranked; `empty_game_ms` does not apply to them, nor does the abandoned
  waiting game (SRV-STUB-3 resolved). The game's thread starts the session's clock when it begins
  the session (a restored one afresh) and moves it before every message, closed connection and
  tick; the sweep's period counts the ladders' grace (a quarter of the shortest deadline, 10 ms to
  1 min). A forfeit ends the game as any end does (`Session::over` where `result` was): verified,
  its replay written with the commands up to it (`winner = "none"`, which `h3 replay verify`
  accepts) and archived, its journal gone. The journal's lines `Ranked {}`, `Absent { side, ms }`,
  `Forfeit { side }` (format 5). At start, a restored match's game is in the registry's ranked
  games again (its ladder and accounts), so its players queue on that ladder only once it is over
  (T3b's item, taken here).
- **Tests** (`h3-protocol` 78 → 84, `h3-server` 80 → 85): no host; beyond the total in two
  stretches, the end for the absent seat's record, no command, pause, turn or stretch after it,
  the replay up to it verifying, a restore of the forfeited game; beyond one stretch; nobody comes
  (void, the spectator told); one beyond while the other is away within (void); a bot's seat never
  away; a forfeit of a game that never started; the totals across a restore; the clock only for
  ranked games and never back; a natural end stops the counting; the journal's new lines; the
  wire's corpora and JSON forms. End to end: a player back within the grace plays the game to its
  end (and pauses nothing alone); beyond the grace a forfeit, the replay verifying with `h3
  replay verify`'s check and both queuing again; beyond the total in three drops each within the
  grace; both away (void, a spectator told); the time away across a restart (the forfeit at the
  total's rest, the restored match refusing another queue).

### M4 T3b — The rated end (2026-10-12)

- **The start.** #109 (T3a) had merged; the scoped verify on `master` had no failing step, the
  workload unchanged (no re-baseline).
- **The session core** (`h3_protocol::session`, *provisional*): a ranked game's end, by the
  battle or by a forfeit (`Session::elapse`), is held until the host's verdict: `publish_replay`
  tells it, `withhold_replay` tells `GameEnded { Unverified }` (both now take the frames' vector;
  an unranked game's end is told at once, as before). `Session::rated(ladder, points, out)` sends
  each seat's viewer `Rating` (numbered, in its record, also for a seat no connection holds);
  spectators get none. `Lobby::skip(last)`: ids handed out in earlier lives.
- **The wire** (version 16): `Outcome::Unverified {}` (only in `GameEnded`), `ServerMessage::Rating
  { n, ladder, before, after }`, `Points { rating: i32, deviation: u32 }`.
- **The server**: `game::Stores` (the accounts, the ladders, the ids) replaces the accounts in
  the registry and the prepared games. The game's thread handles the end before it delivers the
  call's frames (the journal synced first): `finish` verifies, archives the replay, rates
  (`game::rate`: the forfeit a loss for who forfeited, both a no-show; the accounts' presence in
  the player log asked before the ladders' lock), and only then removes the journal; a replay or
  a result that does not write keeps it (the next start re-runs the game, which the log rates
  once). `Ladders::rate` writes `Rated` (Glicko-2 over the ratings as they stand, one game) or
  `NoShow`, checked against the tables and synced first; a game the log names already is not
  rated again; reading a log, a game named twice stops the start. `ladders::points` rounds a
  rating for the wire and the queue. `ids::GameIds`: `<data>/next-game` (decimal, written whole
  through `journal::replace`, which the archive's write now uses too), raised on each new game's
  thread before its journal exists and at start by every journal's id; the lobby skips to it.
  SRV-STUB-4 resolved (`registry::report`).
- **Tests** (`h3-protocol` 84 → 85, `h3-server` 85 → 90): the held ends (a forfeit told at the
  verdict with the rating after it, in the absent seat's record; a forfeit withheld, told
  `Unverified`; a no-show to a spectator; a retreat; a restored game's forfeit), `skip`; the wire's
  corpora and JSON forms. `next-game` read back, raised only, bad files refused; a game rated
  once as Glicko-2 rates it (a forfeit, a defender's win, a draw, a no-show, an unknown account and
  ladder refused, the log read back); a duplicate game's line. End to end: a played game rated for
  both (Glicko-2's values, the standings), the same after a restart, no id handed out twice; a
  forfeit rated; a no-show counted, unrated; a ranked game whose journal changed told
  `Unverified`, unrated, no `Rating`, its replay withheld; ids after a restart beyond a void
  journal's.

### SRV-Q20 — Server-side pings (2026-10-12)

- **The start.** #111 (T3b) had merged (`master`'s CI green); the user chose SRV-Q20's option (a)
  and asked for it now. The branch restarted from `master`.
- **The connection's task** (`net.rs`, *provisional*): `Transport::ping` (a WebSocket ping); the
  task pings every `ping_every_ms` and closes a connection it heard nothing from (any frame: a
  message, a ping, a pong) for `ping_timeout_ms`, with `Goodbye { IdleTimeout }` bounded by
  `LINGER` (the peer is most likely gone). The time the task spends writing (a frame, a ping) is
  added to the last time heard: a large frame to a slow client delays its pong, and the task reads
  nothing while it writes. The idle timeout is unchanged (messages only).
- **The configuration**: `[limits] ping_every_ms` (15 000; 0: no pings and no timeout) and
  `ping_timeout_ms` (30 000), checked as the other timeouts and the timeout longer than the
  period; the example, the module's sample and the README's proxy step name them.
- **A test client** answers pings only while it reads (`client.rs` says so): an end-to-end test
  whose client waits unread longer than the timeout loses it (the first silent-seat test lost Bob
  while it waited a matcher's second for Ann).
- **Tests** (`h3-server` 90 → 92): a connection answering pings stays, one that falls silent is
  pinged, told and closed within the timeout and leaves its game (a fake transport); the bounds'
  cases and the period's check; end to end: a ranked seat whose client stops reading forfeits in
  seconds (the idle timeout would have held it 5 minutes), its connection gone.

### M4 T4 — Leaderboards (2026-10-12)

- **The start.** #112 (SRV-Q20) had merged; the scoped verify on `master` had no failing step,
  the workload unchanged (no re-baseline).
- **The wire** (version 17, *provisional* names): `ClientMessage::Leaderboard { seq, ladder,
  season, page }` (`season` `None` or left out: the current one; `page` from 0), answered
  `LeaderboardPage { seq, ladder, season, total, rows }`; `ClientMessage::Standing { seq, ladder
  }`, answered `OwnStanding { seq, ladder, season, total, row }` (`None` before the account's first
  rated game of the season); a row is `LeaderboardRow { rank, display, rating: Points, games,
  wins, losses, draws, bot }`; `Refusal::NoSuchSeason`. The gate (`Connection::receive`) refuses
  `Standing` without a login (`NotLoggedIn`), on any server; a page needs none.
- **The server** (`ladders.rs`, *provisional*): each season keeps its leaderboard in order beside
  its table (`Season::order`, a set of `(Ahead(rating), login)`: by the rating itself, the highest
  first, `f64::total_cmp`, ties by login name), moved by every `Rated` line, read back or new; a
  row enters at its first rated game, so an account with only no-shows is not listed. A page is
  `PAGE` (50) rows from the `page`-th, none past the last; one's own rank counts the rows ahead.
  `Ladders::page` and `own` answer (a `Board`), refused `NoSuchLadder` or `NoSuchSeason`. The
  connection's task reads them through `spawn_blocking` (the ladders' lock and the player log's
  wait on their syncs) and names each row's display name as it stands (`Accounts::displays`, one
  lock for a page). The bound is the page and the connection's message rate, as for the replay
  lists. `bot` is false until T5 brings the server's bots.
- **Tests** (`h3-protocol` 85 → 86, `h3-server` 92 → 94): the gate's login for one's own row; the
  wire's corpora and JSON forms (a leaderboard's ask without a season, a page). A leaderboard of
  120 accounts paged by rating, ties by login name, a row moved by a second win, ranks, a no-show
  unlisted, the refusals, the same pages read back and an empty next season. End to end: a
  forfeit's two rows on the first page, a page past the end, an unknown season and ladder; one's
  own row (none for an account without a game, refused anonymous); a rename shown; after a
  content change the new season's page empty and the first season's kept.

### M4 T5 — Bots on ladders (2026-10-12)

- **The start.** #114 (T4) had merged; the branch restarted from `master` (T4's scoped verify
  had no failing step, the workload unchanged; #113, the adventure lane's, touched no server
  path).
- **The queue** (`h3_protocol::ladder`, *provisional*): `Ladder::bots` (`LadderBot { login,
  display, rating }`) and `bot_after_ms`; a waiting entry's connection is `Option` (`None`: a
  bot). After the players are paired, each one left who waited `bot_after_ms` gets the bot
  nearest in rating (`min_by_key`: the first of equally near ones, the configuration's order),
  whatever the window: people first. The bot accepted at once (`MatchFound` to the player only);
  a decline, an expiry or a drain tells only the player, and the bot, never queued, plays any
  number of games at once. `Queues::rate(ladder, login, points)`: the host passes the bots'
  ratings before each matcher's turn (`registry::match_every` reads them from `Ladders::bots`
  outside the registry's lock). `Matched::players` names a bot with no connection.
- **The session** (`Session::reserve`): a bot's seat belongs to its bot account too
  (`Entry::TakenBy`, as a player's): `accounts()` names it, the lobby lists it, the end rates
  it, and a restart restores it from the journal's tokens (`None`: the bot plays) and entries.
  Journal format unchanged (5): the lines are the same.
- **The wire** (version 18): `LadderInfo::bots` (the ladder's bots' display names),
  `Seated::bot`; `LeaderboardRow::bot` set since T4.
- **The server**: `[[ladder.bot]]` (`login`, `display`, `kind`, `random` the only one;
  *provisional*), `bot_after_ms` (60 000; 0 to a year); names checked as an account's, a bot once
  per ladder, the same entry on every ladder that lists it. The player log's `Bot { login,
  display }` line: an account with no key (`Account::key` is an `Option`), which no login
  matches, no re-key or `rebind` changes (`a bot's account`), and whose names are taken as any
  account's. At start (`Accounts::bots`, before the ladders read their logs) a bot the log does
  not know is registered, one whose display name changed renamed; a player's account under a
  bot's login stops the start. `Prepared::new` takes the seats the server's bot plays (the
  offer's, or the match's bot), so a bot match's journal holds no token for it. The lobby's and
  the leaderboard's flags come from `Account::is_bot`.
- **Found on the way:** a match's game never named its accounts in the lobby (T2 on): the game's
  loop names seats only when they change, and a match's were set before its first look. The game
  now names them right after the reservation.
- **Tests** (`h3-protocol` 86 → 87, `h3-server` 94 → 96): the nearest bot after the wait (a
  tie, a rating changed on one ladder only, a decline, an expiry, people first, a drain); a bot
  seat's account reserved, restored, never taken by a connection; the wire's corpora and JSON
  form. The player log's bot accounts (names, rename, no key change, read back); the
  configuration's bot checks. End to end: a lone player matched with the bot after the wait, its
  seat named and flagged in the lobby, the game rated for both, the bot's row flagged; no login
  as the bot or under its name; a renamed bot at the next start; a bot under a player's login
  stops the start; a human match's seats named in the lobby.

### M4 T6 — The pause by agreement (2026-10-12)

- **The start.** #118 (T5) had merged; the branch restarted from `master` (the shared and client
  changes merged meanwhile touch no server path). During the task the user asked whether a
  player may opt out of bots (SRV-Q21): per ladder as built, plus a per-queue opt-out and
  `MatchFound` naming a bot; queued as T5b, outside this task.
- **The session** (`h3_protocol::session`, *provisional*): `Grace` carries the ladder's `pauses`
  and `pause_ms`. `ProposePause` from a running ranked game's seat (else `NotRanked`; the phase
  as for `Pause`): once per seat until the game moves on and while no proposal is open
  (`AlreadyAsked`), within the seat's pauses (`NoPausesLeft`) and the longest (`BadPauseLength`,
  also 0); `PauseProposed` to every viewer. `AnswerPause` answers the other seat's open proposal
  (`NoProposal` otherwise, also one's own); `PauseAnswered` to every viewer, and agreed:
  `Entry::PauseAgreed(side, ms)` (the proposer's pause counted) and the host's pause (`halt`). A
  command applied clears the asks and lapses an open proposal. `agreed_pause()` names the pause
  a restored session is in; `hold(ms)` keeps every absence from counting before then (a seat
  away, or gone later); `wake()` runs a game in an agreed pause again (`Resumed`), its players
  away. An unranked game's other seat asks (`Pause`) once until the game moves on (the M2
  review's repeated `PauseAsked`). `tell_all` sends to every viewer (`tell_end` uses it).
- **The wire** (version 19): the two client messages, `PauseProposed`, `PauseAnswered`, five
  `RejectCode`s. **The journal** (format 6): `PauseAgreed { side, ms }`.
- **The server**: a game that pauses by agreement is listed paused with its due time
  (`Hosted::Paused::due`, its pause after the journal's last write; at start, after a restart,
  the same); a restore holds the absences for the rest of it (`game::resume`). The sweep
  (`Registry::sweep`, now given the shared registry) wakes a paused game whose due time came:
  restored on its thread without a join (`Registry::restorer`, shared with `bind`;
  `Prepared::woken`), it reports itself running; `paused_game_ms` voids only games without a due
  time. The example configuration shows `pauses` and `pause_ms`.
- **Tests** (`h3-protocol` 87 → 90, `h3-server` 96 → 99): the session's bounds, the asks, a
  decline, a lapse, an agreement told to the spectator too, the restore in its pause, the hold
  for a player back early and for one gone again, the pauses used; a wake with neither back
  (void) and one in no agreed pause (nothing); an unranked game's other seat asking once; the
  wire's corpora and JSON form; the journal's line. End to end: a proposal declined, a second
  ask refused, a pause agreed and both back in time playing on to the end; a player not back
  after the due time forfeiting after the pause and the grace; neither back: woken and void (a
  no-show each), not voided by a shorter `paused_game_ms`.

### M4 T5b — A player's bot opt-out (2026-10-12, SRV-Q21)

- **The start.** #120 (T6) had merged; the branch restarted from `master` (no other lane's
  change since touches a server path). CI did not start on `master` for #118 or #120 (no
  minutes; `05-testing.md`, "When CI cannot run"): the baseline was the full local verify.
- **The queue** (`h3_protocol::ladder`, *provisional*): a waiting entry carries `bots` (whether
  it may play a bot), kept through a match given up; the matcher gives a bot only to a player
  left unpaired after `bot_after_ms` who did not opt out. An opted-out player pairs with people
  by the window as before, however long it waits. `Queues::queue` takes `(seq, ladder, bots)`.
- **The wire** (version 20): `ClientMessage::Queue::bots` (`Option<bool>`, `#[serde(default)]`:
  left out or `None`, bots welcome); `ServerMessage::MatchFound::bot` (the opponent is a bot;
  only the player of a bot match hears it `true`). No stored preference: the client sends it
  with each `Queue`. Journal format unchanged (6).
- **The server**: `net` passes `bots.unwrap_or(true)` to `Registry::queue`.
- **Found on the way:** `a_game_past_its_command_limit_is_void` (M3 T4a) assumed no battle ends
  within its limit of 6 commands, but a game's seed comes from the OS: the scoped verify drew an
  attacker that won with the 6th. Its limit is now 1 (the stacks start out of reach: no first
  command ends a battle). Its sibling `a_restored_game_past_a_lowered_limit_is_void` plays 3
  turns before its restart, two of them strikes; a battle won in those would fail it too (not
  seen; left as is).
- **Tests** (`h3-protocol` 90 → 91, `h3-server` 99): an opted-out player waiting ten minutes on a
  ladder with bots while another plays one, then matched with a person, declined and waiting on
  for people; the bot tests' `MatchFound` flagged; the property test now on a ladder with bots
  and random opt-outs (a bot match only for a waiting player who did not opt out; checked to fail
  with the opt-out ignored); the wire's corpora and JSON forms (`bots` left out). End to end:
  the lone player's bot match told `bot: true`; an opted-out player hears nothing for twice
  `bot_after_ms` and still waits (`Dequeue` answered `Dequeued`).

### M4's reviewer agent (2026-10-12, in T7)

- **The review**: a fresh, read-only agent over everything M4 changed in the two crates
  (`7a71b90..`, about 7 000 lines); no major finding, 7 minor. Found sound: account-bound seats
  (no token or other account takes one, live or paused), bot accounts refused at login, re-key and
  `rebind` and their seats unjoinable, no token, seed or key leaked; the ranked end's order
  (verify, archive, rate, journal) and a game rated once; forfeits and no-shows by the server's
  clock only; the matcher (window, bots, opt-out, the answers, a drain; another connection of the
  account cannot answer for the first); the pause by agreement's rules and due time; seasons,
  leaderboards and Glicko-2's bounded loops; the lock rules; no panic from client input or from a
  corrupted ladder log, `next-game` or journal; bounded queues, proposals and channels.
- **Fixed** (*provisional* in their shape):
  - **A player who declines again and again kept another from every match** (and from its bot:
    people are paired first). Who gives a match up (a decline, an expiry, leaving it) may queue
    again at once but is paired with no one on that ladder for `ladder::BARRED_MS` (60 s), per
    ladder and account; no wire change, the player is not told. The property test: no one paired
    while barred (checked to fail with the bar ignored).
  - **A player queueing right after its game's end was refused `InRankedGame`**: the end was told
    before the game left the registry's ranked games. `Registry::ended` now runs on the game's
    thread before the end's frames go out.
  - **A lost `next-game` handed out ids a ladder's log names**, and such a game went unrated
    (`rate` took it for one rated already). At start the ids go beyond the logs' highest game
    (`Ladders::last_game`).
  - **The ladders' lock on async tasks**: the queue's rating and the matcher's bots are read
    through `spawn_blocking` (`rate` holds the lock across a sync).
  - **The design note said a match's seats are journaled before `MatchReady`**: they are
    journaled on the game's thread before any join reaches it; the players hear `MatchReady` as the
    game is created. The note and `06-security.md` now say so (a game whose journal cannot be
    created ends, and its players find it gone).
- **Left** (the inbox, the checkpoint's question SRV-Q22): an agreed pause resumed early by one
  player is held for the other in memory only, so a restart before its due time lets the absent
  player's grace start then (a forfeit may come before the pause's due time); finished, unrated
  ranked journals re-run at a start are rated in the order their threads run, not the order the
  games ended (only after a ladder log's write failed); a game that stops because its journal no
  longer writes leaves the ranked games while its journal stays, so its players may start another
  match on the ladder and the next start restores both.

### M4 T7 — M4's closure (2026-10-12)

- **The start.** #124 (T5b) had merged; the branch restarted from `master` (#123, the adventure
  lane's, touched no server path; the scoped verify had no failing step, the workload unchanged).
  **The user's choice**: the shared doc and the client lane's inbox ride T7's pull request as
  separate commits, labelled `cross-lane` (as at M3's closure).
- **The end-to-end test** (`two_players_queue_accept_and_play_a_rated_battle_through_a_restart`):
  two players queue, accept and take their seats; after a command each (the duel's stacks start
  out of each other's reach and one strike cannot end it, so the battle always goes on; each seat
  counts the `Events` it hears to stop after the same command, `plays_until`) the server stops; at
  the next start the match is listed with its ladder, both re-take their seats by account and play
  to the end, rated as Glicko-2 rates it between new accounts; a player queues again at once; a
  restart without `next-game` reads the same ratings back and hands out a higher game id.
- **The shared change**: `docs/06-security.md`'s hosted games carry the ladders and ranked games
  (who queues and what a client names, the seats bound before any join, no host and the pause by
  agreement, absences on the server's clock, results rated by the server alone after the
  verification and written once, the bots' keyless accounts and flags, the opt-out, the
  leaderboards' names) and the server's pings among the bounds; "Not covered yet": the
  verification item done, stalling (M5), a forfeit within a ping of a server-side drop, and
  collusion between accounts added.
- **The client lane's inbox** (cross-lane): queueing with the opt-out, the accept step,
  reconnecting by account and the pings, a ranked game's ends and `Rating`, the pause by
  agreement, the leaderboards.
- **M4's exit criteria**, each shown (`h3-server`'s `tests/ladders.rs` unless named): the full
  verify green, `h3-protocol` at 100 % (CI does not start for lack of minutes: the full local
  verify, the pull request); two clients queue, accept and play a rated battle through a restart,
  rated as Glicko-2 computes (its test vector, Glickman's example, in `rating.rs`) and the same
  after another restart (the test above); a declined or expired match puts the other back
  (`a_decline_an_expiry_or_a_departure_puts_the_other_back`); a second queue, a second ranked game
  on the ladder and an anonymous queue refused (`two_players_queue_accept_and_play_their_match`); a
  player back within the grace re-takes the seat by account, beyond the grace or the total
  forfeits (`a_player_back_within_the_grace_…`, `a_player_away_beyond_the_grace_…`,
  `a_player_away_beyond_the_total_…`); both away void, unrated
  (`both_players_away_the_game_is_void`); a ranked game that does not verify unrated and its
  players told (`a_ranked_game_that_does_not_verify_…`); a content change starts a season with the
  deviations reset (`a_ladder_starts_a_season_when_its_content_changes`; the new season's first
  rated game, its `Rating` from the carried rating and a deviation of 350, in
  `the_leaderboard_pages_by_season_…`, added in T7); the leaderboard pages
  by season (`the_leaderboard_pages_by_season_…`); a bot account plays a rated game, flagged
  (`a_lone_player_plays_the_ladders_bot_…`); a pause by agreement within the ladder's bounds and
  a forfeit after its due time (`a_pause_declined_then_agreed_…`,
  `a_player_not_back_after_an_agreed_pause_forfeits`). And: `06-security.md` carries the ladders;
  the client lane's inbox has the ladder's messages; the reviewer agent's findings fixed or left
  for the checkpoint (above; no major one); the lane HANDOFF, this log and `QUEUE.md` are current.
- **Tests** (`h3-protocol` 91 → 92, `h3-server` 99 → 100): the bar (a decline, an expiry, a
  departure; per ladder); the property test's bars; the restart test; the leaderboard test's new
  season played against a bot (Ann and Bob, 324 points apart after a forfeit, would wait 150 s
  for the window).
- **The checkpoint**: the user's, SRV-Q22: passed 2026-10-12; the review list as built; the
  pause's hold across a restart a small task first (T8); the other two review items later; M6's
  refinement next (M5 waits for E08's increment 3).

### The logs on Windows (2026-10-12, after M4's checkpoint)

- **The report** (the battle lane's handover, the user's `verify --with-original-data` on Windows):
  `h3-server` failed clippy (`unused variable: new` in `journal::open_log`, read only under
  `cfg(unix)`) and two tests (`rated_games_are_read_back_bit_for_bit`,
  `the_accounts_are_read_back_and_a_torn_line_is_dropped`). CI runs on Linux only.
- **The cause**: `open_log` opened the player log and the ladders' results logs with
  `append(true)`, which on Windows grants no write-data access: cutting a torn last line
  (`set_len`, also `append_line`'s cut after a failed write) is refused. The game journals were
  not affected (`Writer::reopen` opens with `write(true)`).
- **The fix**: the logs open with `write(true)` (no append mode) and write at their end: `open_log`
  seeks to it after the cut, `append_line` seeks to it before each line and takes the length
  before it from there (one writer per log: the data directory's lock and the log's own). `new`
  exists only on Unix.
- **Shown in the sandbox**: `rustup target add x86_64-pc-windows-gnu` works here; `cargo clippy
  --target x86_64-pc-windows-gnu --workspace --all-targets -- -D warnings` reproduced the clippy
  error on `master` and is clean with the fix. The tests are not: under Wine (`wine64`,
  `gcc-mingw-w64-x86-64`) the Windows build's tests fail on `master` and with the fix alike, all
  at the same step, a test's `remove_dir_all` while its log is still open (Wine lacks the POSIX
  delete Windows 10 gives Rust; the user's Windows run passed those), and Wine does not refuse a
  cut through an append handle either: it cannot show the fix. The user's Windows verify confirms
  it (the cause as Rust's Windows `OpenOptions` gives it: append mode drops `FILE_WRITE_DATA`,
  which `set_len` needs).

### M4 T8 — An agreed pause's hold across a restart (2026-10-12, SRV-Q22 (b))

- **The start.** #130 (T7) and #134 (the logs on Windows) had merged; the branch restarted from
  `master`. The scoped verify on `master` had no failing step, the workload unchanged (no
  re-baseline).
- **The defect** (M4's reviewer): a seat taken during an agreed pause before its due time held
  the other seat's absence until then in memory only (`Session::hold`); the journal's `Resumed`
  ended the agreed pause, so a restart before the due time restored a running game with no hold,
  and the absent player's grace ran from the restart (a forfeit before the pause's due time).
- **The session** (`h3_protocol::session`, *provisional*): an early resume (a join in an agreed
  pause with time left) journals `Entry::Held(rest)` after `Resumed` and keeps the rest
  (`held_pause()`); a restore re-runs it. `elapse` ends the hold when the clock first reaches the
  due time: `Entry::Held(0)`, and a later restore holds nothing. A new agreed pause (both seats
  were back to agree) ends an earlier hold, at a restore too (`agree`).
- **The server**: `game::resume` re-applies `agreed_pause()` or else `held_pause()`, less the time
  since the journal's last write, as T6 does for a pause. **The journal** (format 7):
  `Held { ms }`. No wire change.
- ***Provisional*, when a journaled hold ends** (the queue's question): at the clock's first move
  past the due time (a message, a closed connection, the sweep: at most a sweep late). A restart
  before that write, or after commands written since the hold's line, re-applies a little more
  than the true rest (the time between the hold's line and the last write is not subtracted):
  never less, so neither the downtime nor the restart counts against a player. Exact rests would
  need the journal to carry times; not worth it for a pause of minutes.
- **Tests** (`h3-protocol` 92 → 93, `h3-server` 100 → 102): the session's hold journaled at an
  early resume, none for a seat back at the due time, re-applied at a restore (Bob back beyond the
  grace from the restart, before the due time: no forfeit), over at the due time and not
  re-applied after, a player not back by it forfeiting after the grace, a new pause ending it; the
  journal's line. End to end (`tests/ladders.rs`): an agreed pause, Ann back at once, a restart
  before the due time; Bob back 2.5 s after it (the grace is 1 s) plays on to the end, no
  forfeit; Bob not back forfeits only after the pause's due time and the grace. Both end-to-end
  tests fail without the re-apply (checked).

### M4's review items (2026-10-12, after T8, the user's request)

The user asked for the open items that need no decision of theirs, in T8's pull request. Taken
from the inbox: the two review items SRV-Q22 left for later, and two older ones inside the lane.
Left: the turn timer (M5, a game rule), the player log's lock split and the lobby's names after a
rename (both "if it shows"), a separate rate for automated clients (a configuration choice).

- **A match that stops with its journal kept** (M4's reviewer): a game whose journal no longer
  writes, or whose thread panics, left `Registry::ranked` while its journal stayed, so its players
  could start another match on the ladder and the next start restored both. `Registry::stopped`
  takes it out of the lobby and keeps the entry until the next start; `game::stop`, the panic
  guard and a restore whose journal does not reopen for writing (it names the entry, which a start
  does not hold yet) use it. *Provisional*: also for a match that never started (its journal goes
  at the next start; its players wait for it). Tested on the registry (`Registry::stopped`): a
  journal that stops writing cannot be made portably in a test (the sandbox runs as root, and the
  game holds its file open).
- **The rating order at a start** (M4's reviewer): `registry::restore` re-runs each journal to its
  end, or until its game is listed again, before the next, sorted by game id (by name, "10" came
  before "9"); finished, unrated ranked games are rated in that order. The server does not listen
  yet, so no restored game moves meanwhile. Tested end to end: two journals of ids 9 and 10
  sharing a player, taken as the players sat down and given forfeits by hand, rated in id order at
  a start (the test fails with the order by name).
- **A drain or a stop a full inbox missed** (M2 T5e's review): the registry remembers that it
  drains or stops (`Registry::signal`), and a game's thread asks under the lock it takes after each
  message anyway, then acts as on the signal (`game::shut_down`, shared with the signal's arm). A
  missed `Tick` still waits for the next sweep. Tested on the registry (a full inbox misses both
  signals, the registry tells them).
- **A rename racing a re-key** (M3's review): the connection's task passes the key it logged in
  with (or re-keyed to, its `Sessions` entry) with the request, and the player log refuses a rename
  or a listing change (`BadLogin`) unless that key is the account's, under the log's lock. A stale
  re-key was refused already by its old-key signature. Tested on `Accounts`: the old key, and none,
  refused; the new key changes. `docs/06-security.md` says so (its own commit; the pull request
  labelled `cross-lane` with the user's consent, 2026-10-13).
- **Found, left in the inbox**: a ranked game over whose ladder log did not write keeps its
  journal, but its players may play another match before the next start rates it.
- **Tests** (`h3-server` 102 → 106).
- **The merge of `master`** (2026-10-13): R01's content split (cross-lane, protocol v21) touched
  the server's code; the merge was clean but for the queue's inbox. Its note asked for the design
  note's offer line: §3 and the server card (§12) name `battle_ruleset_hash` beside
  `ruleset_hash`.

### M6's refinement (2026-10-13, SRV-Q23)

- **The start.** `master` at #139 (the client lane's); the branch had nothing of its own. CI runs on
  `master` fail within seconds without starting (minutes or billing, `05-testing.md` "When CI
  cannot run"); the scoped verify had no failing step (exit 2, the workload within its band).
- **What the refinement weighed** (the draft, the design note's §12, the code's hello and login):
  the login's bytes already start with their purpose (`h3-login-v1`), so the welcome, the card and
  the list get theirs and no signature serves two purposes; the welcome already names an `id` that
  a login signs, so a hello naming the dialed address lets one server answer at several addresses
  without changing ADR-0019 point 1; a card signed over its own text travels verbatim (no canonical
  JSON); a server dials only configured addresses (peers, lists' servers), so a card can never make
  it connect anywhere; the vouching chain is checkable from the cards alone.
- **The licences behind the TLS question** (`cargo info`): `ring` 0.17 `Apache-2.0 AND ISC`;
  `aws-lc-sys` 0.46 `… AND Apache-2.0 AND …`; `webpki-roots` `CDLA-Permissive-2.0` (not in
  `deny.toml`); `openssl` `Apache-2.0`; `rustls` 0.23, `rustls-native-certs`, `tokio-rustls`,
  `rustls-webpki`, `rustls-pki-types` with ISC or MIT among their options; `graviola` 0.4.1 and
  `rustls-graviola` 0.4.0 `Apache-2.0 OR ISC OR MIT-0`. A scratch crate (the server's `tokio` and
  `tokio-tungstenite` with `rustls-tls-native-roots`, `rustls` without default features plus
  `std` and `tls12`, `rustls-graviola`, `rustls-native-certs`) adds 13 crates on Linux (`graviola`,
  `rustls-graviola`, `rustls`, `rustls-webpki`, `rustls-pki-types`, `rustls-native-certs`,
  `openssl-probe`, `tokio-rustls`, `getrandom` 0.3, `once_cell`, `subtle`, `untrusted`, `zeroize`),
  no build script needing a C compiler, and `cargo deny check licenses` passes with the repo's
  `deny.toml`; `ring` sits in its lock file but in no target's build. Graviola: x86_64 with `aes`,
  `ssse3`, `avx`, `avx2`, `adx`, `bmi2`, `pclmulqdq` (CPUs since about 2014), aarch64 with `aes`,
  `sha2`, `pmull`, `neon` (a Raspberry Pi 5, not a 4); "very new, exercise due caution".
- **The user's answers** (SRV-Q23, asked in the session; the pros and cons of peering and lists
  asked for and given): a TLS client now, `rustls` with `graviola`; mDNS later; a list names
  servers by key and address; ADR-0021 in this pull request, a `shared:` commit, `cross-lane`.
- **Recorded:** ADR-0021 (from the draft: points 1–3 sharpened, 4 the TLS client, 5 the lists, 6
  mDNS among the not built), ADR-0018 point 2 (TLS outbound only), the ADR index; `E16-design.md`
  §12 rewritten as the working detail; the epic's decisions, milestone, M6 tasks and exit criteria;
  the queue's T1–T6; the threat table's leaked data directory (one secret from M6).

### M6 T1 — The server key and the signed welcome (2026-10-13)

- **The start.** #146 (the refinement) merged; the branch restarted from `master`; the server's code
  was the code of the session's first scoped verify (no failing step).
- **The key** (`h3-server`'s `key.rs`): `<data>/server.key`, the Ed25519 seed as hex and a newline,
  written at the first start from OS randomness (a `.part` file with mode 0600 on Unix, synced,
  renamed, its directory synced), read at every start after the data directory's lock; a file that
  does not read or parse stops the start and is never written over. `ServerKey`'s `Debug` names the
  public key only. *Provisional*: the file's name and form.
- **The welcome** (`h3-protocol`): `Hello { …, nonce, address }`, `Welcome { …, key, signature }`;
  `account::welcome_message(id, nonce, challenge)` starts with `h3-welcome-v1`. The gate signs
  through the host's `Signer` (`Debug + Sync`: a host's connections share it; this crate still holds
  no cryptography); `Host` gains `addresses` (the server's other addresses) and `signer`. The id is
  now the connection's (`Connection::id`, set by the hello): the dialed address when it is one of
  `addresses`, else `Host::id`; logins and re-keys sign it. A hello whose nonce is not 32 bytes of
  hex closes with `Protocol`. Wire 24 (the merge of `master`: 22 and 23 went to the obstacle
  types, CLT-Q3, and the rear hex, BAT-GEO-002, while T1's pull request was open).
- **The server**: `[server] addresses` (each checked as `public_url` is), the `Service` holds the key
  and the addresses; the workload's gate signs with a stand-in (`bench::Unsigned`: it counts the
  session core, not Ed25519).
- **The test client** names a fresh nonce and the address it dialed (`ws://` and the socket, or
  `dialed`), verifies every welcome's signature by its key (strict Ed25519, the accounts'
  `Authenticator`) and refuses a key other than one it `pin`ned; `server_key` reads it. Every
  end-to-end test's hello now checks the signature. `crashed()` copies the key with the journals.
- **Tests** (`h3-protocol` 93 → 96, `h3-server` 106 → 111): the welcome's bytes; the id by the
  dialed address and the login's bytes with it; a hello without a nonce; the key written once with
  its mode, read back, never replaced, signing as Ed25519; end to end, the key across a restart, a
  pinned key refused by another data directory's server, a key file that does not parse stopping
  the start, logins at each address and one signed for another address refused. Clippy also for
  `x86_64-pc-windows-gnu`.
- **Docs**: the operator's notes (the key, `addresses`), `server.example.toml`; the design note's
  T1 bullets pruned.

### M6 T2 — The card and `Describe` (2026-10-13)

- **The start.** #149 (T1) merged; the branch restarted from `master`. The session's baseline verify
  ran while the first edits were in the clone: its clippy, test and coverage steps failed on
  them alone (the new `Describe` arms), every other step passed; the closing verify is the record.
- **The card** (`h3-protocol`'s `card.rs`, the wire's `ServerCard`, `CardContent`, `CardLadder`,
  `CardPeer`, `SignedCard`): `account::card_message(text)` starts with `h3-card-v1`; `card::sign`
  signs the card's JSON text through the host's `Signer`; `card::read` takes the cryptography as a
  function and checks the text's length (8 KiB), the card's form and bounds (`card::fits`), the
  signature by the card's own key, `expires` after the reader's clock and `issued` at most
  `SKEW_MS` (10 minutes) ahead; `card::is_address` is the configuration's address rule, now shared.
  The counts are `Option`s: `null` on a card that keeps them off. *Provisional*: the bounds (16
  rulesets of 16 packs, 16 ladders, short texts 64 bytes, description 1024, operator 256, no
  control characters but the description's `\n`) and `CardError`'s grain.
- **`Describe { seq }` → `Described { seq, card }`**, after the hello and without a login on any
  server (the gate passes it to the host; before the hello it closes with `Protocol`). The
  connection's task answers it off the task (`spawn_blocking`: the counts take the registry's and
  the ladders' locks). Wire 25.
- **The server** (`h3-server`'s `card.rs`): `Cards` holds the card without its times, counts and
  ladders, built at start from the configuration (`[server] name`, the server's id by default;
  `description`; `operator`; the addresses as the welcome knows them) and each ruleset of the offers
  and the ladders' pools once; a card that would break the bounds with the largest counts stops the
  start. It re-signs when asked and the last card is a minute old (`RESIGN`), issued at the wall
  clock (`wall_ms`, the one `SystemTime` behind a local `allow`) and expiring `[discovery] card_ms`
  later (a day; 10 minutes to 30 days); `[discovery] counts` (on) names the open connections (the
  listener's counts, now the `Service`'s), the games waiting or running and each ladder's
  current-season leaderboard size (`Ladders::cards`). `card::verify` is `card::read` with strict
  Ed25519, for the test client and T3. The configuration checks `name` (1 to 64 bytes, one line),
  `description` (1024, lines), `operator` (256, one line), at most 7 `addresses` (8 on the card).
- **`h3-server card <config.toml>`** asks the running server at its `bind` (loopback for an
  unspecified address) with the test client, pinning the data directory's key
  (`ServerKey::existing`, which never writes one), and prints the signed card's JSON. *Provisional*:
  a card of the running server (its counts live) rather than one signed offline, which would need
  the data directory's lock and the ladders' logs.
- **The test client**: `describe(seq)` checks the card (`card::verify`) and that its key is the
  welcome's.
- **Tests** (`h3-protocol` 96 → 106, `h3-server` 111 → 121): the card's bytes, its text and its
  reading back, with and without counts; a tampered text (another name, another spacing), a forged
  or malformed signature, a card naming another key, expired, issued beyond the skew (and at the
  epoch's end), too large, not a card, each bound broken and all at their limits; addresses; a
  proptest that reading never panics; `Describe` before and after the hello. In `h3-server`: a card
  verifies by its key within its times, tampered, expired, early and forged cards fail, no counts
  when off, the re-signing after a minute, a card beyond its bounds stops the start; end to end, a
  client's card (the configuration's texts and addresses, the offers' rulesets once, the ladder,
  the counts, a day's expiry, the same card within the minute though a game opened), a server
  without counts or a name, `Describe` before the hello, `h3-server card` on `0.0.0.0` and against
  another data directory's key or a stopped server, and the configuration's bounds.
- **Docs**: the operator's notes (the card, `h3-server card`), `server.example.toml`, `config.rs`'s
  format, the design note's T2 bullet pruned to what later tasks need, §2's catalogue, the M6
  review list.

### The rear hex's journals (2026-10-13, the inbox; with T2)

The battle lane's #150 made a two-hex stack's position its rear hex (BAT-GEO-002, wire 23) and
re-recorded its golden replays, with no format of its own bumped. A journal holds its game's
commands in the replay's text form, so one written before would re-run its moves and attacks at
other hexes: caught at its next checkpoint hash, or restored into a game its clients never saw
where a server runs without checkpoints. `JOURNAL_FORMAT_VERSION` 8 (no line changed) makes such a
journal void at start. Records need no bump: their manifest names the protocol (22 or lower) they
were written in; the archive's older replays are the battle lane's replay format's concern.

### M6 T3 — Peers, the fetch and `ListPeers` (2026-10-13)

- **The start.** #155 (T2) merged; `master` equalled the session's branch. The baseline
  `verify --scope server` passed every step (exit 2 by design; `bench-check` too: no drift). The
  scoped verify's `check-lane` runs without `--cross-lane`, so on this branch (a `shared:` commit)
  it fails by design: `cargo xtask check-lane --lane server --cross-lane` and the full verify,
  which skips `check-lane`, stand in (a trap of every lane, for the global HANDOFF's next
  `shared:` change).
- **The `shared:` commit** (label `cross-lane`, the refinement's consent, SRV-Q23): the workspace's
  `rustls` 0.23 (no default features; `std`, `tls12`), `rustls-graviola` 0.4, `rustls-native-certs`
  0.8, `tokio-tungstenite`'s `rustls-tls-native-roots`, and `tokio-rustls` 0.26 without default
  features for the tests' TLS endpoint (a dev-dependency; already in the tree through
  `tokio-tungstenite`, so no further crate); `arch.toml`'s externals. No `ring`, no `aws-lc` in the
  graph (`Cargo.lock` lists `ring` as an optional dependency no enabled feature turns on: `cargo
  tree -i ring` prints nothing); `cargo deny check` passes with `deny.toml` unchanged. Against T2's
  `master` the TLS client adds 16 crates to `h3-server` on all targets (rustls, its pki types and
  webpki, untrusted, once_cell, tokio-rustls, graviola and its rustls glue, rustls-native-certs
  with openssl-probe, schannel, security-framework and its sys crate, core-foundation and its sys
  crate, bitflags); 10 on Linux.
- **The protocol** (wire 26): `ListPeers { seq, from }` → `Peers { seq, from, total, entries }`,
  `RelayedCard { card, via, list }` (`via` empty and `list` `None` until T4 and T5), pages of
  `card::PAGE` (50), after the hello without a login (the gate passes it to the host, as
  `Describe`). `card::chain(cards)`: each card names the next one's key among its peers, the check
  a client runs from the relaying server's card through the cards `via` names to the card itself.
- **The configuration**: `[[peer]] key address` (at most 64, as a card names; an Ed25519 key that
  `accepts` takes in lowercase hex; a WebSocket address; no key or address twice), `[discovery]
  refresh_ms` (an hour; a minute to a day) and `timeout_ms` (10 s; a second to two minutes). The
  server's own key as a peer stops the start (`Peers::new`). The card's `peers` are the
  configured ones, in order (`Cards::new` bounds the card with them, as T2 planned).
- **The fetch** (`h3-server`'s `peers.rs`): one task (`fetch_every`, aborted at shutdown) runs a
  round at start and every `refresh_ms` from the round's start, one peer at a time in the
  configuration's order, each fetch a task of its own in a `JoinSet` within `timeout_ms`. A fetch
  dials through the test client (`Client::dial`: `connect_async_tls_with_config` with
  `Connector::Rustls` for both schemes, so tokio-tungstenite never builds a default config, which
  would panic without a process-wide crypto provider; the WebSocket's message and frame bounded by
  `FRAME`, the client's reading by a byte budget, `FETCH`), says hello as the server's id, checks the
  welcome's key against the configured one and its id against the address dialed (ADR-0021 point
  1), then `describe` (the card holds and is the welcome's key's). A failure is logged (`h3-server:
  peer <address>: <why>; …`) and the peer's last good card stays; each round prunes the expired
  ones; `ListPeers` serves the cards that hold at the wall clock. The TLS client (`peers::tls`) is
  graviola's provider over the OS roots (`peers::os_roots`, read only when a peer is at `wss://`,
  its errors logged); `launch(config, roots)` takes the roots from the tests. Graviola asserts its
  CPU features at its first use (x86_64: AES, PCLMULQDQ, BMI1, ADX, AVX, AVX2; aarch64: NEON, AES,
  PMULL, SHA-2) and does not build elsewhere: the fetch's own task turns such a panic into a
  logged failure (`panic = "unwind"` in every profile). *Provisional*: the frame bounds, the
  hello's name, the log lines, one fetch at a time, that a peer of another protocol version is
  skipped (its `Goodbye { Protocol }`).
- **The test client**: `list_peers(seq, from)`, and `relayed(own)` pages through every card, checks
  each (`card::verify`) and its chain from the server's own card, and refuses a `via` until T4.
- **Tests** (`h3-protocol` 106 → 107, `h3-server` 121 → 132): the messages round-trip; `ListPeers`
  needs the hello, not a login; chains hold card by card and fail backwards or with a link left
  out. In `h3-server`: the cache's pages (60 cards: 50, then 10, none past the end) and expiry
  (served and pruned), `Peers::new`'s refusals; over loopback: A relays B's and C's cards, as
  signed and in the configured order, its card names both, pages from 1 and past the end; B down
  keeps its card through two rounds; a wrong key, a server whose id is another address (also when
  dialed by another name) are not relayed and the fetch says why; fake peers (a gate of
  `h3-protocol` behind a test socket) whose card is forged, tampered, expired, issued a day ahead or
  another server's are not relayed; B behind a TLS proxy (tokio-rustls with a test certificate
  for localhost and 127.0.0.1, signed by a test root; P-256, valid until 2126, made with openssl,
  in hex in the test with the commands) is fetched at `wss://` with the test root, refused with
  the OS roots (`UnknownIssuer`) and unreachable at `ws://`; the configuration's bounds; the
  server's own key stops the start; the OS roots read.
- **Docs**: the operator's notes (peers, the TLS client and its processors), `server.example.toml`,
  `config.rs`'s format, the design note's §2 catalogue and §12 bullets, the M6 review list.

### M6 T4 — Beyond the peers: the chain (2026-10-13)

- **The start.** #160 (T3) merged; `master` equalled the session's branch. The baseline
  `verify --scope server` ran on `master` in a worktree of its own (the session's edits had begun
  in the clone): every step passed (exit 2 by design).
- **No wire change.** `RelayedCard::via` (T3) now carries keys; `PROTOCOL_VERSION` stays 26, and
  `h3-protocol` is unchanged (`card::chain` is the check a client and the server run).
- **The configuration**: `[discovery] depth` (2; 1 to 4: 1 the peers' own cards, each more one hop
  further) and `cards` (200; 1 to 1000: the most cards relayed, and the most of a peer's cards a
  fetch reads).
- **The fetch** (`peers::fetch`): after `Describe`, below `depth` it pages the peer's `ListPeers`
  (`peers::listing`, at most `cards`). Its frames are bounded by a page of 50 cards (`FRAME`, 50 ×
  (2 × 8 KiB + 1 KiB) + 1 KiB, 851 KiB) and its bytes by `budget(cards)` (two card frames for the
  welcome and the card, a frame per page: 3.4 MiB at 200). `vouched` keeps a card the peer relays
  when it has no `list` (a card the peer fetched for a list is not vouched by it: T5 decides), its
  `via` leaves this server's chain within `depth`, it holds (`card::verify`), and the chain from
  the peer's card through the cards its `via` names (found among the peer's other cards that
  hold, the first of a key) to it holds (`card::chain`); a card that does not hold or whose chain
  does not is dropped, one log line each (`h3-server: peer <address>: a card it relays is
  dropped: …`, naming the card's key, which its bounds check made hex). A card beyond `depth` is
  not read. A failed fetch keeps the peer's last good card and relays; a round prunes the expired.
- **What `ListPeers` serves** (`peers::relay`, rebuilt after each fetch and each round): the peers'
  own cards in the configuration's order, then their relays by the length of their `via` (none
  first), the peers in order, each peer's in its order; each key once (the first is the shortest
  chain), the server's own never; at most `cards`. Each chain is checked again against the cards
  served before it (`through`): a link's card may be another fetch's (a peer that is also relayed
  deeper, or a shorter chain), and the client checks the chain with the card served, so a chain
  the served cards do not carry is not served. A card is served until the first card of its chain
  is no longer served (`until`, the least of the chain's), so a client always finds every link.
  Mutual peers are quiet: a peer relaying this server's card or cards through it costs no log.
- **The test client**: `relayed` reads every page, checks each card, then each chain from the
  server's card through the relayed cards its `via` names; it no longer refuses a `via`.
- **Tests** (`h3-server` 132 → 140): `relay`'s order, depth and `cards` bounds; a key once by its
  shortest chain and the own card never; a chain re-checked against the served cards (a peer's own
  newer card that stopped vouching); the chain's expiry and the prune; `vouched` on signed cards
  (a forged card, two chains that do not hold, a link not relayed, a list's card, depth 1 to 3,
  expiry). Over loopback: A → B → C → D with C and D shut down before A starts (A learns of them
  through B alone and dials B only): depth 2 serves B and C via B, depth 3 adds D via B and C, and
  `cards = 1` B alone, each chain checked by the test client; a fake B relaying cards outside its
  vouching and a forged one: the fetch drops them and says why, A serves B, C and D; the test
  client refuses a chain its server does not vouch for, one whose voucher does not, and one through
  a card not relayed; the configuration's new bounds. T2's test of an unknown `[discovery]` key
  named `cards`, now a key: it names `hops`.
- **Docs**: the operator's notes (beyond the peers, the memory bound), `server.example.toml`,
  `config.rs`'s format, the design note's §12, the M6 review list.

### M6 T5 — Lists (2026-10-13)

- **The start.** #165 (T4) merged; `master`'s code was the code CI's full verify (run 529) and the
  session's scoped verify had passed on, so the baseline stood. The branch restarted from it.
- **The protocol** (wire 27): `ServerList { key, name, issued, expires, servers: [ListedServer {
  key, address }] }`, travelling and stored as `SignedList { list, signature }` (the text as
  signed after `h3-list-v1`, `account::list_message`); `Lists { seq }` → `ListsAre { seq, lists
  }`, after the hello without a login (the gate passes it to the host). `h3_protocol::list`:
  `fits` (the key, a name of 64 bytes, issued before it expires, at most `MAX_SERVERS` 128 servers
  with keys and WebSocket addresses, no key twice), `sign`, `read`, `names` (the list names the
  card's key at one of the card's addresses: a client's check of a listed card), `MAX_LIST_BYTES`
  (32 KiB), `MAX_LISTS` (16). `card::read` and `list::read` share `card::read_signed` behind a
  crate-private `Signed` trait (the bounds, the parse, the key's signature, the times); the error
  stays `CardError`.
- **The server** (`h3-server`'s `lists.rs`): `<data>/lists/*.json`, each a `SignedList` as JSON,
  read at the start of each round (so at start) in their names' order; a file that does not read
  or is larger than a list's escaped text, a list that does not hold (`lists::verify`, Ed25519),
  a second list of one key and any beyond 16 are skipped, one log line each (`h3-server: list
  <file>: <why>; skipped`; never the file's text). `peers.rs`: `Peers::list` takes the lists and
  picks the servers the round fetches: each key once (the first list's), neither the server's own
  nor a peer's, at most `cards` less the peers; one named again at the same address keeps its last
  good card. After the peers, each is fetched as a peer is (`fetch_logged`, the fetch's task and
  log shared with the peers'), at depth 1. `relay` puts their cards after the peers' own and
  before the peers' relays, marked with the list's key (`RelayedCard::list`), each until it or its
  list expires (a chain through a listed server's card works as through any served card). `Lists`
  answers the lists that hold, as signed. *Provisional*: the files' form and order, the place
  after the peers' own cards, the bounds.
- **The tools**: `h3-server list-key <file>` (`ServerKey::at`, the server key's file code for any
  path: written if there is none, mode 0600, never replaced; its public key printed) and
  `h3-server sign-list --key <file> <list.toml>` (`name`, `valid_days` 1 to 366, `[[server]] key
  address`; issued now; the signed list printed as JSON, refused out of its bounds).
- **The test client**: `lists(seq)` (each list checked), and `relayed` checks a card marked with a
  list against that list among the server's (`list::names`) instead of a chain.
- **Tests** (`h3-protocol` 107 → 114, `h3-server` 140 → 146): the bytes a list signs, its text,
  tampered, foreign and too large lists, its times, its bounds, `names`; `Lists` needs the hello,
  not a login; the messages round-trip. In `h3-server`: the listed servers' place, marking and
  expiry in `relay`; which servers a round fetches (not the server, not a peer, once, within
  `cards`; a card kept at the same address); `Lists` gives the lists that hold; over loopback, a
  server with six files in `<data>/lists/` (a good list naming B; an expired, a forged, a
  malformed one and a second of the good one's key naming D; a `.txt` file) serves the good list
  and relays B marked with its key, D never, the test client checking each; the files removed,
  the next rounds serve neither; the tools make a key and a list that verifies and refuses lists
  out of bounds; 17 files read as 16, a file too large or a directory skipped; the test client
  refuses a card marked with a list its server does not give.
- **The client workspace** builds against wire 27 (`clients/scripts/check.sh`, standing in for its
  CI job, which runs because `h3-protocol` changed).
- **Docs**: the operator's notes (lists, the tools), the design note's §2 and §12, the M6 review
  list.

### M6's reviewer agent (2026-10-13, in T6)

- **The review**: a fresh, read-only agent over everything M6 changed in the two crates
  (`dfaeeee^..4319b74`, about 3 000 lines of code and 2 400 of tests); two major findings, five
  minor. Found sound: the signed texts' purposes (`h3-login-v1`, `h3-rekey-v1`, `h3-welcome-v1`,
  `h3-card-v1`, `h3-list-v1`) distinct and none a prefix of another, texts length-prefixed;
  `verify_strict` with weak keys refused; lowercase hex only, duplicate JSON fields refused; the
  times, the skew and the size checked before the parse; the fetch's checks (the configured key,
  the id the address dialed, the card the welcome's key, the answers' `seq` and `from`), no
  redirect followed, no address read from a card dialed; `vouched`, `relay` and the chains (the
  first link the peer's own card, every link relayed, no chain through the server's own key, a
  chain served until its first card expires, the shortest kept); `depth`, `cards`, the lists' cap
  and a second list of one key; every fetch bounded by its frames, its total and its time,
  `listing` always ending; no `unwrap`, slicing or overflow on external data; no lock across an
  await; the key file (0600, through `.part` and a rename under the data directory's lock, never
  replaced, the seed in no log or `Debug`).
- **Fixed** (*provisional* in their shape; `h3-server` 146 → 149 tests, each new one checked to
  fail with its fix taken out):
  - **Major: a `wss://` server named by a list only was never fetched.** The OS roots were read
    at start only when a `[[peer]]` was at `wss://`, so a server whose lists alone named `wss://`
    servers (the operator notes' own example) had none: every such fetch failed `UnknownIssuer`.
    `peers::Tls` now reads them at the first fetch at `wss://`, a peer's or a listed server's (a
    list may name one at any round); a server that fetches none still never reads them. The
    `wss://` test also lists the proxied server on a server without peers.
  - **Major: a listed server's card that did not name the listed address was relayed.** A server
    on a list answering there with its key but signing a card whose addresses leave that address
    out passed the fetch, and a client's `list::names` check then failed: the test client's
    `relayed` refused the whole listing. A listed server's card is now taken only if it names the
    address its list names (`Kept::addresses`); a peer's card stays checked by its chain alone (a
    client checks no address there). The test: a fake server, fetched fine as a peer, listed and
    not relayed.
  - **The card's default name**: the id, which a `public_url` of up to 206 bytes makes longer than
    a name's 64, stopped such a start; now the id's first 64 bytes (the test: a server with a
    100-byte host name starts, so named).
  - **The start's bound check** counted each ladder's players as they stood (0 at a first start):
    a card within 144 bytes of 8 KiB started and later outgrew it. The largest card now counts
    them at their most (the test: the largest card that starts, signed with every count at its
    most, fits).
  - **A peer's unexpected answer to `ListPeers` was logged whole** (up to a frame of 851 KiB a
    round): now its kind only.
  - **A list's file**: `metadata` then an unbounded `read_to_string`, so a pipe or a link to a
    device named `*.json` in `<data>/lists/` blocked the round or read without end. Now only a
    regular file is opened, read within its bound (the test: a link to `/dev/zero`, on Unix).
- **Left**, with the reason: the test client (`client.rs`) pages `relayed` without a cap and
  accepts a welcome naming another id than the address dialed; it is a test tool (its `login`
  says so), the client lane's note says what a client must check, and the server's own fetch
  checks both. A list's files are read on the fetch task, not through `spawn_blocking`: at most 16
  small files a round, an hour apart by default.

### M6 T6 — M6's closure (2026-10-13)

- **The start.** #167 (T5) had merged; the branch was `master`. CI's runs on `master` fail within
  seconds without starting (billing); the full local verify on `master`'s code passed every step
  (`check-docs` failed only on this task's first HANDOFF note, then trimmed).
- **The shared change** (`cross-lane`, as at M3's and M4's closures, the cut the user accepted at
  M6's refinement): `docs/06-security.md`'s hosted games carry server identity and discovery (the
  key and the welcome, purposes and strict checks, the card's bounds and times, the dials only to
  configured addresses, the chain checked at the fetch and again as served, lists and `Lists`, a
  peer's list its own), the data directory's one secret beyond the games, the outbound TLS client
  under "Exposure"; "Not covered yet": no revocation of a server key or a list, a card's claims
  its server's word, no version negotiation, discovery's answers to any client after its hello,
  graviola's platforms.
- **The client lane's inbox** (`cross-lane`): what a server browser needs: the hello's nonce and
  address, the welcome's check and pinning, `Describe` and `card::read`, `ListPeers` with
  `card::chain` and `Lists` with `list::names`, trust as the player's (chains, lists, contact on
  the player's choice), versions.
- **The design note's threat table**: a hostile peer, a forged or stale list.
- **The operator's notes** already carried the key, peers, lists and the TLS client's platforms
  (T1–T5); the default name's cut added.
- **M6's exit criteria**, each shown: the full verify (the full local verify, the pull request; CI
  does not start), `h3-protocol` at 100 %; a client verifies the welcome at each of the server's
  addresses and refuses a changed key at a pinned address, the key survives a restart, a key file
  that does not parse stops the start (`tests/identity.rs`, `key.rs`'s
  `a_key_file_that_does_not_parse_is_never_replaced`); a card verifies, a tampered, expired or
  foreign card fails (`card.rs`'s `a_card_verifies_by_its_key_within_its_times`, `h3-protocol`'s
  `tests/card.rs`, `tests/peers.rs`'s `a_forged_expired_or_foreign_card_is_not_relayed`); A → B →
  C, each link checkable, A never dialing C
  (`a_server_relays_what_its_peers_relay_to_depth_each_card_with_its_chain`,
  `a_client_checks_each_chain_a_server_relays`); a card a peer serves outside its vouching, or
  forged, dropped and logged (`a_card_a_peer_relays_outside_its_vouching_or_forged_is_dropped`);
  the depth and count bounds (`peers.rs`'s `the_cards_relayed_reach_depth_hops_the_nearer_first`,
  the depth test above); a peer at `wss://` with a test certificate and root
  (`a_peer_behind_a_tls_proxy_is_fetched_at_wss`); a list's servers marked with its key, an
  expired or forged list skipped (`tests/lists.rs`'s
  `a_lists_servers_are_relayed_marked_with_its_key_and_bad_lists_skipped`). And: `06-security.md`
  carries discovery; the client lane's inbox has what a server browser needs; the operator's notes
  carry the key, peers, lists and the TLS client's platforms; the reviewer agent's major findings
  fixed (above); the lane HANDOFF, this log and `QUEUE.md` are current.
- **The checkpoint**: the user's, SRV-Q24: passed 2026-10-13 ("The choices are sound, all
  accepted"): the review list as built, the reviewer's two left findings as left. Next, the user's
  wish: what the ecosystem around the server needs, talked through with the user (M5 waits for
  E08's increment 3). #169 (CLT-Q1, wire 29) merged meanwhile; `master` merged into #173.

### The inbox after M6 (2026-10-19)

The battle lane's entries of 2026-10-16 and 2026-10-19, done together (no task was ready: M5 waits
for E08, the ecosystem for its refinement).

- **Windows** (the user's verify of `master` at 2ad6d55, the battle lane's report): (1)
  `tests::card::the_operators_card_is_the_running_servers` binds `0.0.0.0:0` and its test client
  dialed the bound address, which Windows refuses (os error 10049): `crate::reachable` maps an
  unspecified address to loopback for `h3-server card` (as before) and the tests' `greeted`. (2)
  The players' and the ladders' torn-line tests failed in one run with "Access is denied" at
  `open_log` and passed in the next; not reproducible here (no Windows; Wine is no test).
  `open_log` now reads the log through the handle that cuts and writes it instead of a second open
  of the file, and the players' test closes its own append handle before `Players::open`: one
  handle per log at a time. Whether that was the cause, or a scanner holding the fresh file, the
  user's next Windows verify shows.
- **`Query::CreatureCastTargets {}`** (E04b's review, T11b): the active stack's cast targets
  (`h3_battle::creature_cast_targets`), none if it is not the seat's or may not cast; a client
  no longer probes with `CreatureCast` commands. A message shape inside ADR-0018 point 10
  (provisional, for the next milestone's review list).
- **A side's `may_retreat`** is as the viewer knows it (BAT-Q50 (4)): a town's Escape Tunnel
  shows to its defender only. The engine's projection already gave the wire `false` in the
  attacker's and a spectator's frames; the doc says so now, and the change of meaning bumps the
  protocol (the precedents: v23, v29). `last_side_acted`'s doc as the engine's (BAT-TRN-001,
  BAT-SIE-011). **Wire 34.**
- **A siege's frames** (E04c T10b's review, F-sec-3): `h3-protocol`'s
  `a_towns_escape_tunnel_leaves_the_attackers_and_spectators_bytes_unchanged` plays the `siege`
  scenario, its defender led by the `full` scenario's hero (a side retreats only with a hero,
  BAT-FLE-001), with and without the tunnel: the attacker's and a spectator's bytes are the same, the
  defender's first snapshot differs. A town's land mines (BAT-SIE-007) have no synthetic town to
  play (the vale has a moat); they are hidden obstacles as a hero's Land Mine is, whose frames
  `hidden_obstacles_never_reach_the_other_viewers_bytes` covers.
- **The example's ladder on `synthetic:strict-fixed`** (the user, 2026-10-19, of four options):
  where results count, no leak of the other side's hidden obstacles by Quicksand's and Land Mine's
  draws (BAT-QUIRK-4); the offers stay on the scenarios' `faithful`. The operator's notes explain
  the profile and the trade-off.
- **The workload** re-baselined (+3.44 %): `master`'s drift (e7fd849..aaa9630), measured on a
  clean worktree of `master` at the same count.

### The inbox's battle-wire items and M5's refinement, part 1 (2026-11-09)

The user's SRV-Q25 (`QUESTIONS-ANSWERED.md`): M5 part 1 refined (the epic's "M5 part 1"); of the
inbox's three battle-wire items for the client lane, the first two before M5 T0, the previews
when online play needs them.

- **The own hero's Eagle Eye picks at the end** (CLT-STUB-3). The picks are made during the
  battle with no event (BAT-MAG-069), so a seat learned them only from a snapshot. Options were a
  field in `GameEnded`, a private event per pick (the battle lane's) or a last snapshot; built:
  `Session::tell_end` sends every seat and spectator its last `Snapshot` (the battle as it ended,
  `map::observe` for its viewer) right before `GameEnded`, also after a forfeit, a void game and a
  ranked game's held end. No new field: the end's whole view, the picks in `OwnHero::learned`.
- **The start's events** (CLT-Q20). `Session::new` starts the battle with `BattleState::start`
  and keeps its events (`Session::opening`); when every seat is held, every viewer then watching
  gets them in one `Events` message, before the bots' first command and any `YourTurn`, projected
  as every message is. A seat re-taken and a spectator joining later never get them; a restore
  sends nothing (its viewers start afresh). The join's `Snapshot` is taken after the start (the
  engine keeps no state before it), so it already shows their effects; the client lane's inbox
  says so.
- **Versions.** Protocol v38 (the messages unchanged, their order new); record format v3 (a
  record's first `Events` is no longer a command's, and it ends with a `Snapshot`). The HANDOFF's
  versions line said 35: v36 (`NotCreated`, the client lane's T5a, reviewed as built) and v37
  (CLT-Q40, the morale and luck sources) had landed without it.
- **Tests.** `the_start_is_told_before_any_command_and_the_end_after_a_last_snapshot`: the start's
  events as `Events { n: 2 }` for both seats and an early spectator, none for a late spectator or
  a re-taken seat; each viewer's last snapshot equals the observation of the journal's re-run. Six
  tests' expected message sequences and numbers moved by the two messages; in the client lane's
  crate (`cross-lane`, the user's consent) `record.rs`'s version text and `connect/tests.rs`'s
  snapshot count (3: the last one).
- **Bench.** `session-random-play-full` 339 230 528 Ir, +4.77 % against `master`'s 323 786 098
  (itself +3.93 % over the old baseline 311 535 698: the battle engine's drift): the shape is
  `master`'s but `Session::tell_end` (15.2 M inclusive, the 40 last snapshots, as the joins' 40
  cost 12.9 M) and the start's `Events` (0.2 M); re-baselined.

### M5 T0 and T1 — the edges; the measurement: events only (2026-11-09)

T0 merged as #799 (`master` 3c9cff3), the epic's bullet verbatim:

- **T0 `shared/`** (merged first): `arch.toml` gives `h3-protocol` the edges to `h3-game`,
  `h3-adventure`, `h3-heroes` and `h3-towns` (dev: the adventure's and the towns' packs, `h3-map`
  for test games), `h3-server` the same and `h3-map`, `h3-pack-adventure`, `h3-pack-towns`;
  ADR-0018 point 5 amended (the game's enums and observation structs mapped exhaustively) and
  point 7 (a game's viewers are its players; a spectator once `h3_game::Viewer` has one); the
  global trap "Battle types on the wire" widened to the game's types, in force from T2.

T1 (SRV-Q25's measurement; the numbers, the method and the gaps in the design note §14):

- **The program.** A scratch example of `h3-server` (release build, in a worktree; not kept in the
  repo: its method is §14's, sent to the user as a file). Per command: `apply` with a recording
  sink, then every player viewer's `observe`, its diff against the previous observation and the
  projection of the command's events; the least of three runs each; sizes as JSON estimates
  calibrated on the battle observation's wire (`Debug`/JSON 1.09 to 1.22).
- **The games.** The 55 golden adventure replays (14 264 commands, maps of 12 to 36 tiles) and two
  random games of eight players, 28 days, on `e08-xl-144` (1 351 commands) and `e08-economy-144`
  (1 495), the fixtures' eight heroes one to each colour. The shipped XL maps were not staged (no
  computer folder linked, no original data): the fixtures are the stand-in, as rich in objects.
- **The result.** Observing and diffing every viewer: 22 times an `apply` on the golden replays,
  864 and 730 times on the XL games, never at or below it; only the viewers told an event: 17,
  237, 192; only those whose explored tiles grew: 0.75, 10.8, 9.1. A snapshot 15.5 KB (small maps)
  and 96 KB (XL) per viewer; a diff's median 343 B and 0 B, its mean mostly the battle
  observation sent whole; the events 338, 78 and 69 B per viewer and command. **Events only**, by
  SRV-Q25's rule.
- **What a fold lacks** (SRV-Q26, the user: foldable engine events and one query): a reveal's
  content, a hero's points left, what comes into view without a reveal, two changes told to
  nobody who saw them (`rewards-s162-d28` command 35, `towns-s173-d21` command 205). The adventure
  and town lanes' inboxes hold them; T3's fold test checks them.
- **The baseline.** CI's last two runs on `master` (3c9cff3, a0d5504) never started (no job, an
  outage); the sandbox's full local verify of a0d5504's code passed and stands in
  (`docs/05-testing.md`, "When CI cannot run").

### M5 T2a — the adventure map on the wire (2026-11-09)

The user split T2 in two parts (T2a the adventure map, T2b the rest of the observation), then took both in one pull request (#805).

- **The types** (`wire::game`, provisional): `Adventure` (the viewer, the map's size, the
  explored and fringe planes as `WireU64` words, the tiles, heroes, objects, the bought
  Cartographers, the keys, the known objects, the empty boats), `Tile` (`Hidden {}`, `Ground`,
  `Seen` with the static tile's five flags), `MapHero` and `OwnMapHero`, `Object` (its three masks
  as `WireU64`), `Monster`, `Guards`, `KnownObject` and `Known` (five variants), `Boat`, and the
  shared `Pos`, `ObjectRef`, `Amount`, `ArmyStack`, `Formation`.
- **The tiles as a palette.** A tile's view is three handles and five flags; packed losslessly
  into one number it needs 57 bits field by field, and even counted exactly (one hidden view, the
  ground views over a `u16` terrain and two optional `u16` handles, 32 seen views per ground one)
  the views number 33 × 2^48 and more, beyond the 2^53 a JavaScript client holds. So `palette` holds each
  distinct view once, in the order the tiles first use it, and `tiles` an index per tile;
  `Adventure::tile` reads one. The fixture maps of 2 592 tiles hold 4 to 64 views over 28 days of
  random play.
- **The mapping** (`map::game`): every field named in a pattern, every enum matched without a
  wildcard; the palette by a `BTreeMap` from view to index. `map::game::adventure(state, rules,
  viewer)` takes the viewer and calls the engine's `observe` (ADR-0018 point 7); T2b's `observe`
  maps the whole observation through the same parts. No message carries it yet (T3), so no
  protocol version step.
- **Tests** (`tests/game.rs`): a test-only inverse gives the engine's observation back from the
  wire; a hand-built observation with every variant maps back and round-trips (JSON, postcard);
  the JSON is serde's default form with the 64-bit words as strings; random games on five
  fixture maps (duel, towns, rewards, economy, sea; 28 days, up to 400 steps) map back for every
  viewer after every step, the palette distinct and in first-use order. The played games show
  foreign heroes, known objects, boats, mine guards and towns; no `Ground` tile (the faithful
  profile shows the fringe's objects, ADV-QUIRK-1): the hand-built case covers it.
- **Dependencies.** `h3-protocol` takes `h3-adventure` and `h3-game` (dev: `h3-map`, the
  adventure's and the towns' packs), as T0's `arch.toml` edges allow.

### M5 T2b — the rest of the game's observation (2026-11-09)

- **The types** (`wire::game`, provisional): `GameObservation` (the viewer, the day, `Month`, the
  `Player`s, the turn group, the treasury, today's timed events, the open `Decision`, the
  `HeroInfo`s, the adventure map, the `Town`s, the battle as the battle wire's `Observation`);
  `Decision`'s seven kinds as struct variants (`Offer { offer }` with `Offer` and its 13
  `OfferKind`s, `LevelUp { level_up }`, `Meeting`, `ArmyDialog`, `Choice { choice }` with its two
  `ChoiceKind`s, `University` with `UniversityVisit` and the `SlotState`s, `Hire { hire }` with
  `HireTarget` and `HireCreature`), `PrimarySkill`; `HeroDetails` with `OfferLevels`,
  `SkillLevel`, `Artifact`, `Bonuses`; `Town` with `Garrison`, `GarrisonStack`, `TownOwnerFacts`
  (a fort level as 0 to 3, as the battle's `Siege`).
- **The mapping** (`map::game`): `observe(state, rules, viewer)` calls `h3_game::observe` and maps
  the whole, every field named, every enum without a wildcard; the battle through the battle's
  own `map::observation`. T2a's `map::game::adventure` is gone: one public entry.
- **Tests:** the inverse covers the whole observation (the battle compared on the wire); a
  hand-built observation for each decision kind, each offer's and choice's kind, the four primary
  skills and slot states, the three months, the four fort levels, details and owner facts present
  and absent, maps back and round-trips; the played games of T2a check `observe` for every viewer
  after every step, round-tripping every observation with a decision or a battle (they meet
  offers, level-ups, meetings, a choice and battles).
- **Dependencies.** `h3-heroes` too (T0's edge).

### M5 T3a — the game's commands and rejections on the wire (2026-11-09)

The user split T3 in three parts (T3a commands and rejections, T3b events, T3c the fold and its
test), one pull request after T3c. Baseline: `master` 1e8568d (#808, the files crate `h3-files`,
merged); the sandbox's full verify passed up to its tests (coverage stopped: CI's run on `master`
is the record).

- **The types** (`wire::game`, in `wire/game/command.rs`; provisional): `GameCommand` (`EndTurn`,
  `Adventure { command }` with `AdventureCommand`'s `MoveHero` and `BuildBoat`, `Answer { answer }`,
  `Battle { command }` holding the battle wire's `Command`, `Manage { manage }`); `Answer`'s eight
  kinds with `Consent`, `SkillOffer`, `ChestChoice`, `ArenaChoice`, `SchoolChoice`,
  `UniversityAnswer`, `HireAnswer`; `Manage`'s six with `ArmyCommand`, `ArmySlot`, `ArmyRef`,
  `ArtifactAt`, `ArtifactPlace`. `GameReject` (`h3_game::GameCommandError`'s 17 kinds, a battle's
  refusal as the battle wire's `RejectCode`), `AdventureReject` with `StandReject`,
  `ManageReject` with `ArmyReject`, `MoveReject`, `CombineReject`, and `HireReject`. Every enum
  with struct variants refuses unknown fields: a client's command is read strictly.
- **The mapping** (`map::game`, in `map/game/command.rs`): `command` (the engine's to the wire:
  the legal lists, an applied command's echo), `command_to_engine` (a client's, whatever its
  values: the engine checks them against the state and the trusted actor, ADR-0008), `reject`
  (the engine's error to the wire). "Both ways" holds for the commands; a rejection only leaves
  the server, so its inverse is the tests' (as T2's observation). The engine's `usize` indices
  are narrowed (an artifact's place and a position to `u16`, a step to `u32`, saturating): each is
  a client's value echoed or one within the game's bounds, so none saturates in play.
- **Tests** (`tests/game_command.rs`): a hand-built command of every kind and every part's
  variant maps to the wire and back unchanged and round-trips (JSON, postcard); 90 hand-built
  rejections (every variant of every error, the battle's 31 codes) map back through a test-only
  inverse, distinct on the wire, and round-trip; the JSON is serde's default form, unknown fields
  refused; three fixture maps (duel, towns, sea; 300 random steps) map back every actor's legal
  commands (the system actor's too) and every hero's management commands before each step, the
  played command, and its rejections when every other actor issues it (out of turn, by the
  system actor, a battle's for the other side or without a battle, an answer without a decision):
  about 476 000 checks, most of them the sea map's management commands, in 2 s.
- **No message, no version step** (with T5's session, the user's order): nothing sends these yet.

### M5 T3b — the game's events on the wire, projected (2026-11-09)

- **The types** (`wire::game`, in `wire/game/event.rs`; provisional): `GameEvent`
  (`h3_game::GameEvent`'s 32 kinds), `AdventureEvent` (`h3_adventure::AdventureEventKind`'s 25),
  `HeroChange` (`h3_heroes::HeroChange`'s 11, as struct variants), `ShipyardBlock`; a battle's
  event is the battle wire's `Event`, a battle's result its `Outcome`, a month's kind T2b's
  `Month`. A projected event is the viewer's alone (`h3_game::project`), so the sets of viewers
  are not sent: `seen_by`, and a step's or a jump's `seen_from` and `seen_to`, whose end the
  viewer does not see is already `None`. An owner's event keeps its `player` (the viewer, as the
  engine's: one to one).
- **The mapping** (`map::game::events(events, viewer)`, in `map/game/event.rs`): projects with
  `h3_game::project`, drops what the viewer may not see, maps the rest in order; the viewer sets
  named `seen_by: _` with the reason. The battle's event through the battle's own
  `from_engine::event` (the game projects a battle's events by its owners; the battle's own
  projection only filters, so the event is the battle's as is). T2b's month and stack mappings
  are shared (`month_kind`, `army_stack`), T3a's slot and artifact place.
- **Tests** (`tests/game_event.rs`): a test-only inverse gives the engine's projected event back
  (the viewer sets as the viewer alone, a step's end seen where it is `Some`; a battle's event
  compared on the wire); a hand-built event of each of the 32 kinds, with every part's variant
  (the three months, the four results, the 11 hero changes, the 25 adventure kinds, steps and
  jumps seen at one end only) maps back for both viewers and round-trips; player 1 gets the
  public and seen kinds only; the JSON is serde's default form, an unknown field refused; five
  fixture maps (400 random steps) map every viewer's events of every step back (28 kinds met).
- **No message, no version step** (T5). The fold (T3c) folds these into T2's snapshot.

### M5 T3c1 — the game's fold and its harness over the golden replays (2026-11-09)

The user split T3c in two parts (SRV-Q27): T3c1 the fold of what the events carry and a harness
reporting where it differs from `observe`, T3c2 the stubs, the inbox notes and the gate; one pull
request after T3c2. Baseline: the branch's T3a and T3b on `master` 1e8568d; the sandbox's full
verify passed its tests and coverage (CI's run on `master` is red by `h3-map`'s proptest
`every_step_keeps_the_commands_invariants`, the adventure lane's; it passed here).

- **The fold** (`wire::game`, in `wire/game/fold.rs`; provisional): `GameObservation::fold(&mut
  self, &GameEvent)`, a viewer's projected events (`map::game::events`) folded in their order. It
  applies what an event carries and nothing the rules derive (SRV-Q27 (2)): the day, the month and
  the turns (a group's first `TurnStarted` ends the group before), the treasury, today's timed
  events (cleared by a new day), the heroes' tiles and boats (a step out of sight and a removal
  take the hero off both lists), the empty boats (boarded, landed, built: facing 2, as the event's
  documentation says), the objects (a removed one with what the viewer knew of it, the seen tiles
  it covered freed where no other object in sight covers them; a creature month's monster added on
  its one tile; monsters' count words, owners, guards' hints, visited marks, a captured town's
  owner), the keys, a hero's details by its `HeroChange`s and `LevelGained`, the armies by slot (a
  hero's, a dialog's group, a garrison's owner view, a Whirlpool's loss), the formation and the
  tactics flag, the decisions whose events hold their view (a level-up, a meeting, an army dialog,
  a Leave Guards dialog, whose group stays on its mine as its guards at the close), and a battle's
  end; its snapshot is the session's (SRV-Q27 (1)). After an object's change the tiles' palette is
  packed anew in first-use order, as `map::game::observe` packs it.
- **The harness** (`tests/game_fold.rs`, the replays through `h3-files`): the 55 golden adventure
  replays; after every command each viewer's view folded with its events is compared with
  `observe` part by part (31 parts holding every field; what both views hold, which entries they
  hold being a part of its own), then made `observe`'s again, so each difference is its command's
  own; a battle's snapshot is taken when it opens and its presence compared. 28 528
  viewer-commands in 19 s (debug build). It asserts the 14 parts the events carry whole and
  reports the others (`cargo test -p h3-protocol fold_against -- --nocapture`). It found one fold
  error, fixed: guards left by a Leave Guards dialog on a mine that had none (their hint's
  `GuardsChanged` comes with the close). Seven hand-built tests cover every arm.
- **Exact after every command, for every viewer:** day and month, turns, treasury, timed events,
  battle open, hero tiles and boats, formation and tactics, monsters, object owners, mine guards,
  visited marks, keys, town owners, town pictures.
- **What differs** (viewer-commands; "with a reveal": the viewer's explored tiles grew in the
  command; (a) to (d) are SRV-Q26's):

| Part | Viewer-commands (with a reveal) | Replays | Why |
|---|---|---|---|
| explored tiles | 1 505 (1 505) | 53 | (a) a reveal's content |
| tile views | 1 414 (1 414) | 53 | (a) |
| objects in sight | 429 (429) | 42 | (a) |
| towns in sight | 21 (21) | 5 | (a) |
| empty boats | 13 (13) | 9 | (a) |
| movement | 3 925 (1 499) | 54 | (b) a hero's movement points and its day's maximum |
| heroes in sight | 226 (39) | 22 | (c) a hero stepping into sight (179 commands with steps alone); (a) |
| decision | 102 (40) | 28 | SRV-Q27: an offer's, a choice's, a University's and a hire dialog's views; a University's slots and a hire dialog's counts after a purchase |
| hero details | 175 (3) | 16 | derived: the spell points (188 heroes, most at a new day), where an added artifact lands (12), a `LevelGained`'s offered levels (8; the event has no field) |
| armies | 44 (0) | 21 | derived: a battle's losses; where joined, bought or raised creatures land |
| garrisons | 29 (15) | 7 | (a); a garrison's view after a merge, a siege or a capture; (d) a neutral town's garrison emptied (`towns-s173-d21` command 205, viewer 0, told nothing) |
| town owner facts | 19 (12) | 7 | (a); a new owner's hall and income |
| mine production | 11 (3) | 4 | derived: a new owner's production |
| shipyard tiles | 5 (4) | 3 | derived: a new owner's boat tile |
| known objects | 7 (3) | 4 | what a visit told (no event carries it); (d) the visit to an emptied object (`rewards-s162-d28` command 35, viewer 1) |
| once-marks | 7 (3) | 4 | a once-per-hero visit's mark (no event) |
| bought | 2 (2) | 2 | a Cartographer's type (the offer's kind is not carried) |

- **The town lane's build mapped** (E09 T18b1, #809, merged into the branch the same day; its
  variants broke only this branch, `master` holding T2 alone): `wire::game::{TownCommand,
  TownReject}` and `GameEvent::TownBuilt`, one to one; the fold leaves a build's effect on its
  town's view to the rules (SRV-Q27 (2)), no golden replay builds yet. `command_to_engine` now
  returns a `Result`: a building at an index of 64 or more, which `h3_towns::BuildingId` cannot
  hold, is refused as `TownReject::UnknownBuilding` before the engine, never substituted. The
  hand-built lists: 100 rejections, 33 event kinds. The harness's numbers did not move.
- **For T3c2:** each row a stub (`SRV-STUB-<n>`) with its lane's inbox note: the adventure lane
  (a) to (c), (d)'s visit, the decision views, the derived values of the heroes, armies, mines and
  Shipyards, a visit's knowledge and marks, the Cartographer's type; the town lane (d)'s garrison,
  the garrisons' and owner facts' views after a change. The gate: the harness's equality but for
  the stubbed parts.
- **No message, no version step** (T5).

### M5 T3c2 — the fold's gaps as stubs, the gate (2026-11-09)

The second part of T3c (SRV-Q27 (3)): each gap of T3c1's table a stub with its lane's inbox
note, the harness made the gate. Baseline: the branch's T3c1 on `master` d1b90fb (CI green on it);
`master` 737d007 (#811, E08 T105b1: no new event, the replays rehashed) merged in, the harness's
numbers unmoved.

- **The stubs** (`docs/stubs.toml`; provisional): one per gap an event must come to carry, each
  marked where its event is folded in `wire/game/fold.rs`. The adventure lane's (its inbox): 1 a
  reveal's content (SRV-Q26 (a), the query), 2 a hero's movement points and maximum ((b)), 3 a
  hero coming into sight ((c); in the golden replays objects and boats appear with a reveal only),
  4 what a visit tells (the known objects, the once-marks; (d)'s visit), 5 the views of an offer,
  a choice, a University and a hire dialog, 6 a new day's spell points, 7 an added artifact's
  place, 8 `LevelGained`'s offered levels, 9 where joined, hired or raised creatures land and a
  battle's survivors, 10 an object's new owner's team view (a mine's production, a Shipyard's
  boat tile), 11 a Cartographer's type. The town lane's (its inbox, for E09 T18b2's
  `TownChanged`): 12 a garrison's view after a change no event tells the viewer ((d)'s garrison
  among them), 13 a town's owner facts likewise.
- **The gate** (`tests/game_fold.rs`): each part names its stubs. The 31 parts became 35: the
  hero details split into their spell points, artifacts, offered levels and the rest, the
  decision into the views no event carries (an offer's, a choice's, a University's, a hire
  dialog's) and the rest, so that what the events carry of them stays gated. Asserted after every
  command for every viewer: the 16 parts without a stub equal `observe`; the 5 only the reveal's
  stub names (explored tiles, tile views, objects, towns and empty boats in sight) differ only
  where the viewer's explored tiles grew; each of the 19 stubbed parts differs somewhere (else
  its stubs are lifted from it); each stub a part names is registered. A deliberate fold error (a
  removed object's blocked tiles kept) fails it at "tile views" without a reveal (87
  viewer-commands), which the part's stub alone would have hidden. 28 528 viewer-commands, 20 s
  (debug build).
- **The numbers** (viewer-commands, with a reveal): decision views 102 (40), spell points 155 (1),
  artifacts 12 (2), offered levels 8 (0), armies 44 (0), movement 3 925 (1 499), heroes in sight
  226 (39), once-marks 7 (3), known objects 7 (3), mine production 11 (3), shipyard tiles 5 (4),
  bought 2 (2), garrisons 29 (15), town owner facts 19 (12); the reveal's five as T3c1's table.
  The town's owner facts and garrison levels also follow a hero's Visions in reach, which a step
  moves without an event (`towns-s3435-d21` command 107, viewer 0): the town lane's stubs.
- **No message, no version step** (T5).

### M5 T3d — the town lane's views told, mapped and folded (2026-11-10)

T3's follow-up from the inbox (the town lane's E09 T18b2a, #815, SRV-Q26's town gap). #815 and
T3's #814 merged within minutes of each other, each green on its own base: `master` 700bf95 did
not build `h3-protocol` (T3b's mapping matched the old `TownChanged { town, capitol, seen_by }`).
This task repairs it.

- **The wire** (`wire::game::GameEvent`; provisional, as T3b's shapes): `TownChanged { player,
  town, owner, fort, capitol, built_today, level, slots, hall, buildings }`, `TownStackSeen {
  player, town, stack: GarrisonStack, slot }`, `TownIncomeSeen { player, town, resource, amount }`,
  the engine's one to one; a fort as T2b's 0 to 3, the buildings as T2b's `TownBuildings`. The
  town's parts shared with the observation's mapping (`map::game::{fort_level, garrison_stack,
  town_buildings}`). The engine projects them (the viewer's alone, `h3_game::project`).
- **The fold:** `TownChanged` replaces the viewer's town view but its anchor, faction and name
  (the garrison emptied at its level, the army by slot when `slots`, the owner facts when
  `hall`); each `TownStackSeen` appends its stack (and, with a slot, the army's stack); each
  `TownIncomeSeen` an income line. `TownBuilt` and `TownCaptured` fold no town view any more.
- **The gate:** 36 parts (a new "town buildings"; `built_today` joins "town pictures"), 17 exact.
  Garrisons and town owner facts differ in 8 viewer-commands each (5 with a reveal; were 29 (15)
  and 19 (12)); the 3 without a reveal are each another team's town falling from level 3 to 2,
  a Visions holder's reach lost (`towns-s173-d21` command 46, a hero removed in a battle;
  `towns-s3435-d21` command 107; `towns-visitor-s1` command 7): the town lane's `TWN-STUB-13`,
  which the two parts name now. `SRV-STUB-12` and `-13` lifted (registry, fold). The report also
  prints each part's first difference without a reveal.
- **No message, no version step** (T5).

### M5 T4 — the game's manifest and key tables (2026-11-10)

What a whole game is made of (ADR-0018 point 10 for the whole game), for T5's session to send
before a game's first observation and to write into a game record's header. Baseline: T3d's
branch (#816) on `master` 4701369.

- **The wire** (`wire::game::{GameManifest, MapIdentity, GameKeyTables}`, `wire/game/manifest.rs`;
  provisional): the protocol and engine versions, the packs, the profile, every part's content
  hash (core, battle, adventure, towns; ADR-0015 point 2: the adventure replay header names three,
  the game's battles need the fourth), the RNG and hash algorithms, the battle, adventure and
  game state hash versions, the map, the battlefield's size, the battle's `KeyTables` and the
  game's own: object types, resources, roads, rivers, and each faction's town buildings by the
  faction's handle (the keys within its town record by building index, as a build and a town's
  buildings name them; empty for a faction without a town).
- **The map** (`MapIdentity`): as an adventure replay names it (`MapRef`, ADV-Q2) without its
  path, which is the server's: the map file's content hash and `h3_map`'s import version, given
  by the caller (the protocol reads no files and does not depend on `h3-map` or `h3-sim`). A
  client draws the map from its own copy only when both match (the design note §3); the map
  never travels. A client holding the map file knows the map's start, as every player of the
  original does; the per-viewer projection of the game's state is unchanged.
- **The mapping** (`map::game::{manifest, key_tables}`, `map/game/manifest.rs`): from the game's
  ruleset, the battle's tables and field through the battle's own functions.
- **Tests** (`tests/game_manifest.rs`): the manifest names what the adventure replay header
  names (`h3_sim::adventure::replay::ReplayHeader::current`) and the battle part's hash, state
  hash version, field and keys as the battle's manifest does; a golden replay's map identity
  (`towns-capitol-s1`, its file's hash checked); the game's tables follow the handles (each key
  resolves to its index; the buildings through each record's `building_by_key`, one list per
  faction, empty exactly where a faction has no town); round trips; the JSON form.
- **No message, no version step** (T5 sends it).

### M5 T5a — the whole game's messages and the in-process game session (2026-11-10)

T5's split (the user, 2026-11-10): T5a the messages and a sans-I/O session; T5b the journal, the
restore and each viewer's record (record format v4); T5c each viewer's newly seen tiles once the
adventure lane's SRV-Q26 query lands. T4 goes into `master` with T5a in one pull request (the
user). Baseline: T4's branch (`server/e16-m5-t4`) with `master` b1d2e94 merged in (CI green on
b1d2e94; the scoped verify passed).

- **The messages** (`ServerMessage`, protocol **v39**; provisional): `GameSnapshot { n,
  observation }` (a player's whole game, when the game starts), `GameEvents { n, events }` (after
  every accepted command, to every player, also empty), `GameTurn { n, legal, castable }` (the
  player's legal commands but its moves, as `h3_game::legal_commands` gives them, and while its
  battle side is to act the spells its hero may cast, as the battle's `YourTurn` lists casts),
  `GameAccepted { n, seq, command }` and `GameRejected { n, seq, code }`. A game's battle opens
  with the battle wire's own `Snapshot` (SRV-Q27 (1)); its events stay inside `GameEvents`. No
  client message yet: in-process the host names the player (part 2's network seats send one).
- **The session** (`session::game::GameSession`, `h3-protocol`, sans I/O; provisional):
  `start(rules, setup, seed, manifest, out)` builds the game (`GameState::new`) and sends every
  player its `GameSnapshot`, then each that may act its `GameTurn`; `play(player, seq, command,
  out)` applies the wire command as `Actor::Player(player)` (the host's word, ADR-0018 point 6;
  `command_to_engine` first, so a building beyond any record is refused before the engine), then
  `GameAccepted` to the player, `GameEvents` to every player, a battle's `Snapshot` to a player
  whose view gains a battle (one told `BattleStarted`, or one whose view held none), and
  `GameTurn` to each player that may act; a rejection is told to its player alone and returned,
  a player outside the game is told nothing. `system(command, out)` is the system actor's (an
  unowned battle side's), told to nobody but its events; `system_legal()` its legal commands.
  The frames (`GameOutbound { to, frame }`) are per player; the host delivers them (T5b records
  them). The manifest is the session's (`manifest()`), for the record's header (T5b) and part
  2's join.
- **Gaps:** `SRV-STUB-14`, a game's battle's last snapshot when it ends (SRV-Q27 (1); the battle
  session's v38 last `Snapshot`): the ending command closes the battle in `h3_game`, so the
  session cannot observe it as it ended (the adventure lane's inbox). A hero's moves are not in
  `GameTurn` (`h3_game::legal_moves`, a query with part 2). `SRV-STUB-1` stays (T5c).
- **Tests** (`tests/game_session.rs`): the 55 golden replays through the session beside the
  engine (14 264 commands, 4 062 the system actor's): every command accepted, the state hash
  equal after each and the replay's at the end; each player's messages in order and numbered on
  (the echo, its projected events, a battle's snapshot equal to `observe`'s battle exactly when
  one opens for it, 99 of them, its view holding a battle exactly when the engine's does, its turn
  equal to `legal_commands` and the castable spells, 1 305 turns with spells); a rejection told
  to its player alone with the state unchanged (out of turn, a building beyond any record, a
  player outside the game, the system's end of turn); a setup that starts no game sends nothing.
  The golden replays' loading is shared with the fold's gate (`game_fold::golden`). The wire
  tests round-trip the five messages and pin their JSON form.

### M5 T5b — the game's journal, its restore and each player's record (2026-11-10)

Baseline: `master` 780fbcc (#820, T4 and T5a; CI green; the setup's baseline ran only the light
gates on CI's fingerprint). No original data.

- **The journal** (`session::game`, provisional): `GameJournal { seed, commands, checkpoint_every,
  checkpoints }`, the adventure replay in progress (`h3_sim::adventure::replay::Replay`'s body; its
  header, map and difficulty are the host's), and `GameEntry { Command(Actor, h3_game::GameCommand),
  Checkpoint(u64) }`, made by every accepted command (a player's or the system actor's) and drained
  by the host (`drain_entries`) to make durable before it delivers the call's frames; a rejection
  journals nothing. The session's options are a struct (`GameOptions { game, checkpoint_every,
  record_bytes }`, a parameter of `start`).
- **The restore** (`GameSession::restore(rules, setup, seed, manifest, options, entries, out)`):
  the game built as `start` builds it, the entries' commands re-run through `h3_game::apply` as
  their actors' (no event told), the re-run's entries compared with the journal's (`Diverged {
  at }` where they part, `Rejected { at, error }` with the engine's error, `Setup` when the setup
  starts no game), the checkpoint a crash cut off left to drain, then every player told the
  restored game afresh as at the start (its snapshot, its turn: numbers and records begin again,
  as the battle's after a restart).
- **The records** (record format **v4**): each player's record is every numbered message it was
  sent, within the host's bound (`GameOptions::record_bytes`, the oldest lines first);
  `GameSession::record(player)` gives it with its header line `wire::game::GameRecordHeader {
  format, game, player, manifest, first }` (`None` for a player outside the game). The battle's
  viewer record moved into `session::Record`, which both sessions use (the battle's behaviour
  unchanged). The protocol stays v39 (no message changed); a battle's record says format 4 too.
- **Tests** (`tests/game_session.rs`): the golden replays' run now checks the drained entries
  after each command (its command, then a checkpoint when due), the journal at the end equal to
  the replay's commands and checkpoints, each player's record equal to its header and every frame
  it was sent, and halfway a restore from the entries so far (the state's hash, the journal, every
  player's snapshot and turn afresh and its record); on the duel: a journal whose hash differs, a
  checkpoint out of place or extra, a command out of turn, a setup that starts no game restore
  nothing; a journal cut before its last checkpoint is completed and plays on; a record bounded
  to one byte holds its newest frame alone, numbered as its last. `tests/game_manifest.rs`: the
  record header round-trips and its JSON form is pinned.

### M5 T6 — a golden replay as a record (2026-11-10)

Baseline: `master` ac8ae2e (#821, T5b; its CI run in progress at the start, `master`'s previous
run green on 9a12cf5, #819). No original data. The adventure lane's `Revisit` mapping (#819,
protocol v40) reviewed from the inbox: one to one both ways, its round trips; accepted.

- **The command** (`h3_server::record`, provisional): `h3-server record [--packs-dir packs]
  [--root .] [--out .] [--game 0] <replay.toml>...` runs each adventure replay through
  `session::game::GameSession` in-process and writes each player's record to
  `<out>/<stem>.player-<k>.jsonl`, one line per replay on standard output (its map, commands,
  day, final hash and files). `record_replay(path, packs_dir, root, game)` checks the replay as
  `h3 adventure verify` does (the header against the rules before the map is read, the map by
  its content hash and import version before it is parsed, the checkpoints' count), imports the
  map from the very bytes it hashed (`h3_map::read`, `import`; `h3-map` and `h3-game` are now
  `h3-server` dependencies, which `arch.toml` allowed since T0), builds the manifest with the map's
  identity, plays each command as its actor's (a player's through `play`, numbered by its own
  counter from 1 as a client numbers its commands; the system actor's through `system`), checks
  each `Checkpoint` entry the session drains against the replay's, then the final hash and day,
  and gives every player's `GameSession::record` (unbounded: the operator's own files of a
  finished replay). Any failure names the replay's file and gives no record.
- **The record's form** (record format v4, T5b): the `GameRecordHeader` line (the game's id, the
  player, the manifest with the map's identity, `first` 1), then every numbered message the
  player was sent: its `GameSnapshot`, and after each command its own `GameAccepted`, every
  player's `GameEvents` (also empty), a battle's `Snapshot` when one opens for it and each `GameTurn`
  while it may act. The 55 golden replays make 26 MB of records in 36 s (debug, one thread);
  the largest 1.4 MB (`duel-s3560-d28`, player 1).
- **Tests** (`h3-server`'s `tests/record.rs`): the 55 golden replays record, spread over the
  machine's threads (21 s on two): the map, commands, day and final hash the replay's, each
  player's record its header (format 4, the game's id, the player, the replay's map identity,
  `first` 1) and messages numbered on from the snapshot, exactly one `GameEvents` per command for
  every player (how many it gets does not depend on what it may see), its own commands echoed
  with its seq 1, 2, …, no checkpoint or final hash in any form (decimal, hex) in any record;
  what each message holds is projected by construction and gated by `h3-protocol`'s
  `game_session` test. A record is the same on every run, each player's its own, the game's id in
  the header alone. A replay that is not its re-run records nothing (a checkpoint, the final hash,
  the day, the map's hash and import version, a rules hash, the checkpoints' count, a command out
  of turn), nor a missing or malformed file, packs or map that are not there; the options parse;
  each player's file is written, a missing directory refused.
- **The map client lane's inbox** holds the record's form and the command (E24 M4 T3, T4).

### M5 T5c — what each viewer newly sees, a battle's last snapshot (2026-11-12)

Baseline: `master` 7349ed4 (#863, the adventure lane's T5c blockers: `h3_game::reveal`,
`Sink::battle_ended`, `MovementChanged` at protocol v42; the setup's light gates on CI's
fingerprint); `master` f32979c (#867, the client lane's reader of a battle's last snapshot) merged
in before the docs. No original data. In two parts (the user, 2026-11-12: T5c1 and T5c2, one pull
request); the reveal's objects in tile order, not by an index (the user's condition: an index
only if the client cannot draw without it; below).

- **T5c1, the reveal on the wire (protocol v43, `SRV-STUB-1` lifted).** `wire::game::GameReveal`
  (`adventure: AdventureReveal { viewer, tiles: Vec<RevealedTile { pos, explored, view }>,
  heroes, objects, boats, towns }`, `heroes: Vec<HeroInfo>`, `towns: Vec<Town>`): the engine's
  `h3_game::GameReveal` one to one (`map::game::reveal`, `reveal_view`; the test-only inverse
  `inverse_reveal`). `ServerMessage::GameReveal { n, reveal }`: the session keeps each viewer's
  explored grid as it was last told it with its count (`Viewer::explored`, set at the snapshot,
  so after a restore too) and, after a command's `GameEvents` (and a battle's last `Snapshot`),
  sends the engine's answer when the count changed, before a battle's opening `Snapshot` and the
  turns. `GameObservation::reveal` folds it after the events: each tile's view and its two bits
  (a tile not explored whose view is not `Hidden` is on the fringe; a tile off the map skipped),
  the palette packed once; the heroes and their infos by id, the towns by id, each put in its
  place or replacing the one there; an object the events told already replaced by its view now,
  each object in its place; the boats as `Landed`'s.
- **A view's objects in tile order** (`Object::place`: the anchor's level, row and column, then
  the type and the masks; `map::game::objects` sorts through `h3_kernel::order`), no longer the
  map's: a fold cannot put a newly seen object in the map's order without the object's index,
  which `docs/06-security.md` rules out ("an index counts the objects before it, seen or not";
  a monster a creature month adds would also tell how many it added elsewhere). The user asked
  whether the map client needs the index for its draw order: it does not, since the original's
  draw lists follow the map file's object order (`E24-design.md` §2.1), which the client holds:
  it finds a seen object's entry there by type and anchor, unique among typed objects but for two
  special grounds of one type with the same masks (E08 T20a2a), which are alike in every field
  and share a place. A creature month's monster folded in its place too. No engine change, no
  cross-lane change.
- **The gate** (`tests/game_fold.rs`) folds each reveal as the session sends it (the viewer's
  grid against its count after the events): over the 72 golden replays and 32 430
  viewer-commands the explored tiles, tile views, objects in sight, empty boats and towns in sight
  equal `observe` everywhere (36 parts, 23 exact); `heroes in sight` stays `SRV-STUB-3`'s (310,
  none with a reveal), the garrisons and the owner facts `TWN-STUB-13`'s (8 each). The `REVEAL`
  rule (a part only the reveal names differs only with one) is gone. `SRV-STUB-1` unregistered.
- **T5c2, a battle's last snapshot (`SRV-STUB-14` lifted).** The session's sink (`Told`: the
  events, and per battle a command ends each owner's `map::observe` of its side, taken in
  `Sink::battle_ended`) gives each owner the battle as its side saw it when it ended (its own
  hero's Eagle Eye picks among it) as a `Snapshot` right after the `GameEvents` whose
  `BattleEnded` ended it, as the client lane's reader takes it (its inbox note of 2026-11-12,
  `h3_view::game_record`): none when the same events open another battle for the player, whose
  opening `Snapshot` a reader could not tell from it. A separate `GameLastSnapshot` message was
  built first and dropped for the client lane's rule. Over the golden replays each of the 117
  battles opened gets its last snapshot.
- **No record format step:** a record's lines are the messages, which the header's manifest
  versions (`protocol`); format 4 stands.
- **Tests:** the session's (`tests/game_session.rs`): a `GameReveal` exactly when the viewer's
  grid changed, equal to `map::game::reveal` against the grid it was last told (1 969 of them,
  the adventure lane's count), each ended battle's last snapshot of each owner right after its
  events; the inverse (`tests/game.rs`) over a hand-built reveal and every reveal of the fixture
  games played at random, the engine's objects put in tile order for the comparison (`in_tile_order`;
  the hand-built observation's objects now out of tile order); the fold's (`a_reveal_puts_...`:
  every branch); the wire's (the message's round trip and its JSON form); `h3-server`'s record
  test (a reveal only after a command's events, with at most a battle's last snapshot between;
  over 1 000 of them).
- **The ladders test** of the adventure lane's note (2026-11-11: CI's coverage build ran out the
  300 ms lobby deadline before Dee's queue was answered) waits 900 ms, still below the match's
  1 000 ms to accept, which Ann outwaits in the queue.
- **For the review list:** `GameReveal` a message of its own after the events (not a field of
  `GameEvents`, which the client lane's code builds and matches whole), the engine's reveal one
  to one, a view's objects in tile order, the last snapshot as the battle's own `Snapshot` right
  after the events that end it and none when they open another battle, one protocol step (v43)
  for both.

### M5 T7a1 — the reveal packed, a game's record cut at its snapshots, the frames' sizes (2026-11-12)

T7's split (the user, 2026-11-12; one pull request): T7a1 the bounds, T7a2 the mutation tests and
`docs/06-security.md`'s game part, T7b the reviewer and the checkpoint. T7a1 grew from the
measurement (the user agreed to its three changes). Baseline: `master` 35fc648 (#868, T5c; CI
green; the setup's light gates on CI's fingerprint). No original data.

- **The measurement** (a scratch test, release; not kept): the eight 144-tile fixtures played 28
  days at random through the session (two players each, as imported), every frame by kind. A
  starting snapshot 50 to 150 KB; a command's events at most 22 KB, a turn 5.6 KB, a battle's
  snapshot 8.6 KB; but **a reveal up to 6.5 MB** (`e08-xl-144`, seed 5: 34 101 tiles at once, a
  whole map's), as each tile went with its whole view, against the snapshot's palette: 60 times
  that map's snapshot. The reveals were 30 to 90 % of each record's bytes, the records up to
  8 MB a player; the turns most of the rest in the town-heavy maps (1.5 to 1.7 MB of 2 MB in 28
  days). And a bounded record dropped its oldest lines, its snapshot first: a game's record
  within the server's 512 KiB could no longer be folded.
- **The reveal packed** (protocol **v44**; `wire::game::AdventureReveal`): `palette:
  Vec<RevealedView { explored, view }>` (each once, in first use) and `areas:
  Vec<RevealedArea { corner, width, tiles }>` (per level that has any, by level, the smallest
  rectangle holding the changed tiles, row by row, 0 an unchanged tile, `n` the palette's `n`-th
  from 1), no longer `tiles: Vec<RevealedTile>`. `map::game::revealed` packs the engine's tiles;
  the fold reads the areas (`revealed`: an index beyond the palette, a tile beyond a position's
  sides or off the map, an area without columns: none). The whole map's reveal is 390 KB with its
  2 523 objects, about the snapshot it brings the view to; a step's a few hundred bytes (all 28
  days' reveals on `e08-xl-144`: 7.3 MB to 0.67 MB).
- **A game's record cut at its snapshots** (`session::Record::push(frame, start)`: the oldest
  lines go up to the next one a record may begin with; every battle message may, a game's
  `GameSnapshot` alone): a player sent more than half its record's bound since its last snapshot
  gets a fresh `GameSnapshot` after a command's messages, before its `GameTurn`, unless a battle
  is open in its view (its own `Snapshot` opens it). A record holds one to two such stretches; a
  command's messages or a battle's may take it beyond its bound. `usize::MAX` (`h3-server
  record`, the golden replays' test): one snapshot. The battle's records are unchanged.
- **Tests:** `tests/game_bounds.rs` (new, 25 s in a debug build): the eight fixtures 28 days at
  random through the session with a 2 MiB record bound: a reveal at most the snapshot it brings
  its viewer to, a snapshot within 512 KiB (431 KB at most: a fresh one after the whole map's
  reveal), every other frame within 64 KiB (22 KB), every record from a snapshot and within its
  bound (2.04 MB at most), the whole map's reveal met. `tests/game_session.rs`'s
  `a_record_is_cut_at_its_snapshots_within_its_bound` (in place of the one-byte record's test):
  `towns-s173-d21` with a 48 KiB bound, each fresh snapshot only past half the bound, equal to
  `observe`, outside a battle, followed only by turns, a player past half without one in a
  battle, every record the longest stretch from a snapshot within the bound (or the newest).
  The fold's reveal test covers each branch of the areas; the inverse (`tests/game.rs`) unpacks
  the areas into the engine's tiles in tile order (a hand-built reveal over both levels with
  gaps; every reveal of the fixture games); the wire's JSON form pinned.
- **The inboxes:** the map client lane's (the reveal's form, the fresh snapshot, a bounded
  record's start), the client lane's (informational, `h3_view::game_record`).
- **For part 2** (sizes the network seats need): a game's record and the outbound queue hold a
  whole map's snapshot (431 KB on the XL fixtures; it grows with the objects a player saw, up to
  the map reader's 65 536); the server's 512 KiB record and 2 MiB queue are a battle's.
- **For the review list:** the reveal's tiles as a palette and a rectangle per level (not one
  entry per tile; not a fresh snapshot in its place), a game's record cut only at its snapshots
  with a fresh one past half the bound (not a synthetic snapshot the player was never sent), none
  inside a battle, the bounds of the size gate (provisional), the turns left as they are (a
  `GameTurn` after every command is 60 to 80 % of a town-heavy record: part 2 may send it only
  when it changed).

### M5 T7a2 — the game's messages mutated, `docs/06-security.md`'s whole game (2026-11-12)

Baseline: T7a1 (`claude/keen-tesla-q5uxid`, the scoped verify passed). No original data.

- **The mutation tests** (`tests/game_mutation.rs`; the decoder's of M2 T5d for the game, its
  `Mutation` reused, over a game's longer frames and any of their values): the frames are player
  0's record of `towns-s173-d21` played through the session (its header, snapshot, events,
  reveals, turns, echoes and battles' snapshots) and a `GameEvents` of each kind of event (the
  hand-built `every_event`, player 0's view). Mutated in their bytes or values, each decodes or
  not without a panic (the header as a `GameRecordHeader`), round-trips when it decodes, and a
  client folds it in place of the frame it was with the rest of the record after it (a snapshot
  replaces the view, the events and a reveal fold into it) without a panic. The commands are one
  of every kind (`every_command`) and the replay's, mutated in their values and played into a
  session restored at any point of the replay by player 0 or 1, the replay's next actor, the
  system actor or a player outside the game: never a panic; a rejection leaves the state's hash
  and the journal as they were, drains no entry and is told to its player alone as a
  `GameRejected` (to nobody for the system and an outsider); an accepted command drains its one
  entry, and a restore with it re-runs to the same state. A deterministic test shows the
  mutations reach both: a third or more of the frames with a number replaced still fold, the
  replay's own commands are accepted from their actor and refused from an outsider, and replaced
  numbers make both accepted and rejected commands. 100 000 cases of each property passed
  (release, 35 s); the default 256 take under 2 s in a debug build.
- **`docs/06-security.md`** (a shared path, `cross-lane` in this pull request, the user's choice
  of 2026-11-12, as at the earlier closures): "Hosted games" gains the whole game (the host's
  player, the mapping before the engine, a rejection's silence, the projection of every message,
  objects named without an index, the shared fold, no seed or hash in messages or records, the
  record cut at snapshots, the bounds and the mutation tests); "Not covered yet": in-process only
  (seats, timers and the level-up hold are part 2's), every player learning how many commands the
  others play and when (one `GameEvents` per command), a snapshot's size bounded only by the map
  reader's limits.
- **For the review list:** the count and timing of every other player's commands told to every
  player (one `GameEvents` per command, T5a's choice; part 2 may batch or pace them).

### M5 part 1's reviewer agent (2026-11-12, in T7b)

- **The review**: a fresh, read-only agent over everything part 1 changed in the two crates
  (`14e5335e..76140f4`, about 7 100 lines of code and 6 000 of tests); two major findings, four
  minor, no leak. Found sound: `play`'s viewer index (every engine path refuses a player outside
  the game first); the battle events and the session's flags seen only by the battle's owners;
  projection by construction (the snapshot, events, reveal and battle snapshots take the viewer,
  a rejection echoes only the actor's own values, a town's ownership checked before its
  buildings, the manifest without seed, stream or state hash, objects in tile order without an
  index, the reveal's packing matched by the fold); the fold on 64 bits (every index checked,
  every count saturating, allocations proportional to the message); the record's cut and `first`,
  `since` reset by a snapshot, none inside a battle; the restore equal to the live game (a
  divergence or a misplaced checkpoint caught, a missing last one re-made); `command_to_engine`;
  `h3-server record`'s checks (the header first, the map's path below the root without `..`,
  its hash and import version and the checkpoints' count before it is parsed).
- **Fixed** (*provisional* in their shape; the rejections' test fails with its fix taken out, at
  the 258th rejection; the 32-bit overflow is the arithmetic's, no 32-bit target being installed;
  the grids' comparison changes no outcome while explored tiles only grow):
  - **Major: the fold's indices overflowed a 32-bit `usize`** (a wasm client): a hostile
    snapshot's sides of 65 535 with two levels made `Adventure::index` and a reveal's plane word
    beyond `u32`, a panic with overflow checks on. Both are computed in `u64` now and taken only
    if they fit (`game_fold.rs`'s `a_view_of_the_largest_sides_folds_its_far_corner_...`, which
    on 64 bits checks the far corner's bounds).
  - **Major: a player's own rejections escaped its record's bound**: `GameRejected` went into
    the record with no look at the bound, so a player sending refused commands grew its record
    without a fresh snapshot. A rejection now runs the same check (`Viewer::refresh`;
    `game_session.rs`'s `a_players_own_rejections_keep_its_record_within_its_bound`: 2 000
    refused end-of-turns, the record from a snapshot and within its bound throughout). Inside a
    battle there is still no fresh snapshot: part 2's (below).
  - **A reveal by the grid, not its count**: a command hiding as many tiles as it explored (Cover
    of Darkness, once E09 brings it) would have sent none. The session and the fold's gate
    compare the grids now (as cheap: their copies share blocks).
  - **`h3-server record`**: two replays of one file name refused (the second overwrote the
    first's records), the arguments kept as given (`OsString`; a path that is not UTF-8 was
    changed by a lossy conversion).
- **Left**, with the reason: a second battle queued for a player while its first is open would
  resend the first's `Snapshot` as the second's opening (the session knows only whether a
  battle is open), unreachable while a turn group is one player: part 2's concurrent battles
  (the epic's part 2). A player's own rejections inside a battle are still recorded beyond the
  bound until the battle ends: part 2's turn timers (`docs/06-security.md`, "Not covered yet").
  Two objects of one type on one anchor that differ would be named alike by the engine's events:
  a question for the adventure lane (its inbox), no server change either way.

### M5 T7b — part 1's closure (2026-11-12)

- **The start.** T7a1 and T7a2 on `claude/keen-tesla-q5uxid` (the scoped verify passed); `master`
  still 35fc648. The reviewer agent's review and fixes: above.
- **Part 1's scope, each shown** (the user's order of 2026-10-31 and SRV-Q25; no exit criteria
  were written at the refinement, so these are its own points): the whole game's types mapped
  exhaustively, a new engine variant or field failing `h3-protocol`'s build (`map::game`'s
  patterns without `..`, the inverses in `tests/game.rs`, `game_command.rs`, `game_event.rs`);
  every message projected per viewer by construction, the fold equal to `observe` after every
  command for every viewer over the 72 golden replays but for the stubbed parts
  (`tests/game_fold.rs`: 36 parts, 23 exact, the rest named by `SRV-STUB-3` to `-11` and
  `TWN-STUB-13`); the session hosting one game in-process, every golden replay's command accepted
  as its actor's with the engine's hashes, each player's messages in order and numbered, the
  journal the replay's, a restore halfway equal to the live game (`tests/game_session.rs`); each
  player's record, a golden replay as records with no state hash in any form
  (`h3-server record`, its `tests/record.rs` over the 72 replays); and from T7: the frames' and
  records' sizes gated (`tests/game_bounds.rs`), the mutation tests (`tests/game_mutation.rs`),
  `docs/06-security.md`'s whole game, the reviewer's major findings fixed; the full verify is
  CI's on the pull request (`h3-protocol` at 100 % in the scoped verify's coverage gate).
- **The docs:** the epic's part 1 (scope, tasks, review list) moved verbatim to `E16-archive.md`,
  the queue's to `QUEUE-ARCHIVE.md`; the epic keeps part 2's list, with T7b's two left findings.
- **The checkpoint**: the user's, SRV-Q28, passed 2026-11-12 (the agent's recommendations): the
  review list as built, the left findings as described, next M5 part 2's refinement with the
  user.

### M5 T8a — the whole game's seats and connections (2026-11-12)

The task (the epic's "M5 part 2", SRV-Q29): `GameSession` takes connections as the battle's
`Session` does: a seat per player of the map, taken by account (by token in the anonymous mode),
re-taken after a disconnect with a fresh `GameSnapshot` and its `GameTurn` if it may act (its
record going on while no connection holds the seat); the game started when every seat is held; a
connection's commands applied as its seat's player, anything from an unseated one rejected; the
whole game's client messages on the wire; the battle's seat logic shared where it fits. Baseline:
`claude/gifted-franklin-4lkqk3` 944f72a (#877, part 2's refinement; the setup's light gates on its
fingerprint; the scoped verify passed). No original data. Branch `server/e16-m5-t8a`, stacked on
#877.

- **The wire** (protocol **v45**; provisional, the 2a review list): the client messages
  `GameJoin { game, player, token }` (the player's index among the map's players) and
  `GameCommand { seq, command }`, the answer `GameJoined { game, player, token, manifest }` (the
  game's `GameManifest`, as its record's header holds it), the refusal `NoSuchSeat`, the
  session's rejections `GameReject::NotSeated {}` and `NotStarted {}` (a connection without a
  seat hears `GameRejected` numbered 0, as a battle's `Rejected`). Messages of their own, not the
  battle's `Join` and `Command` widened: the client lanes match `Seat` exhaustively and build
  `Join` literals. The connection's gate refuses `GameJoin` `NotLoggedIn` on a server without
  anonymous play, as `Join`.
- **The session** (`session::game`): `GameSession::new(rules, setup, seed, manifest, options,
  token)` hosts the game for connections, a seat per player with the token `token(player)` the
  host draws (a closure: the host knows the players from the setup, no count to mismatch);
  nothing is sent until a join. `handle(conn, message, out)` takes `GameJoin` (the battle's
  claim: `super::refusal`, and `super::handed`, the token a join hands out, now shared by both
  sessions; a re-take replaces the holder with `Goodbye { Replaced }`), `GameCommand` (applied
  through `play` as the seat's player), `Leave`; `logged_in` and `disconnected` as the battle's;
  `started()`. A join gets `GameJoined`, its `GameSnapshot` (its view's battle and explored grid
  start afresh from it) and, once started, its `GameTurn` if it may act; the last seat held
  starts the game, every player that may act told its turn, so each player's messages are those
  the in-process start sends it. Before the start `apply` rejects `NotStarted` (`play` and
  `system`). The session still posts every frame to its player's viewer (numbered, recorded);
  `route` sends each to the connection that holds the seat, none to a seat no one holds (public:
  the host routes the system actor's frames, T10). The in-process host holds every seat at once
  (`Seats::Host`: `start`, `restore`), so part 1's uses (`h3-server record`, the fold gate, the
  session, bounds and mutation tests, the client lane's `game_seat` tests) run unchanged; a
  connection's join there is refused `SeatTaken`. A battle's `Join` to a whole game is refused
  `NoSuchGame` and its `Command` rejected `NotSeated`, the battle session answers a whole game's
  the same way (two arms; its tests unchanged); other battle messages are ignored by a whole
  game until T8b and T9 take what it needs. `h3-server`'s answer to a connection in no game:
  `GameJoin` refused `NoSuchGame` (no whole game is hosted before T9), `GameCommand` rejected
  `NotSeated`.
- **Not in T8a** (T8b): the seats' entries (a restore with the seats taken, none held; today's
  `restore` is the in-process host's), the commands' numbers against resends, the host's pause.
- **Tests** (`tests/game_seats.rs`): a golden replay (`towns-s173-d21`, its system actor's
  commands routed by the host) through a game of connections beside its in-process twin: the
  game starts at the last seat's join, then every connection's frames equal the twin's player's,
  frame for frame after every command, the hashes, journals and records equal; a seat by token
  and one by account (no token handed out, its token refused), a disconnected seat's record
  going on, its re-take refused without its token or with another, then a fresh snapshot
  numbered on and its turn, an account's second connection replacing the first, `Leave`; a
  setup that starts no game hosting none; the joins and commands out of place (no such game, no such seat, already joined, unseated,
  before the start, the system actor before the start, a battle's join and command, the
  connection's messages; the in-process host's seats) refused or rejected with nothing changed.
  The battle session's answer to a whole game's messages (`tests/session.rs`), the gate's login
  (`tests/connection.rs`), the wire's round trips and JSON forms (`tests/wire.rs`,
  `tests/game_manifest.rs`), the test-only inverse of the rejections (none for the session's
  two), `h3-server`'s answers without a game (`tests.rs`).
- **The bench:** `benches/server/` measures the battle session (`serve_frame`), not
  `GameSession`; the scoped verify's bench-check passed (the battle's `join` only calls the
  shared `handed`).

### M5 T8b — the whole game's command numbers, the host's pause, a game reopened with its seats (2026-11-12)

The task (the epic's "M5 part 2", SRV-Q29): each seat numbers its commands, and a number the
session already took is answered as it was the first time, applying nothing; the host's pause and
resume, as a battle's; the restore with the seats taken, none held. Baseline: `server/e16-m5-t8a`
7595985 (T8a; the scoped verify passed there). No original data. Branch `server/e16-m5-t8b`,
stacked on T8a's pull request (#878), its head merged in. A worker agent built the session's part
and was stopped by a restart before its tests (its work-in-progress commit 1aa9f0d); the runner
finished it (the user: "finish the rest yourself").

- **Numbers** (protocol **v46**; provisional, the 2a review list): a seat's accepted commands take
  strictly increasing numbers (`GameCommand`'s `seq`, the client's), gaps allowed. A number at or
  below the seat's last taken one is a resend: nothing applied or journaled, answered
  `GameAccepted` with the first echo (numbered on, recorded) while the seat keeps that answer (its
  last `KEPT_ANSWERS` = 16 accepted commands, a `VecDeque` per seat), else `GameRejected { Stale }`
  (a skipped number, or one older than the kept). A rejected command takes no number: sent again
  above the last it is judged afresh, before and after a restart alike. `GameJoined` gains
  `last`, the seat's last number (none before its first). The in-process host's `play` numbers
  nothing (it vouches for its commands; its `seq` is only echoed).
- **Pause** (as a battle's): the host is the seat taken first (a created game's creator); its
  `Pause` in a running game pauses it: `GameEntry::Paused`, every holder `Goodbye { Paused }` and
  closed, `GameSession::paused()`; another seat's ask is told to every player (`GamePauseAsked {
  n, player }`), once until the game moves on (any accepted command; again `GameRejected {
  AlreadyAsked }`); before the start `NotStarted`. A paused game rejects every command
  `NotStarted`, the system actor's too; a seat's join resumes it (`GameEntry::Resumed`).
- **The journal of seats:** `GameEntry` gains `Numbered(player, seq, command)` (a seat's command,
  beside the host's `Command(actor, command)`), `Taken(player)` (a seat first taken, its token
  handed out), `TakenBy(player, login)` (first taken by an account, which alone re-takes it),
  `Started`, `Paused`, `Resumed`. `GameSession::reopen(rules, setup, seed, manifest, options,
  token, entries)` hosts a game of connections again from them, as `new` with the host's tokens
  (kept with the journal): the seats taken (the host's the first), the start, the pauses and the
  commands with their numbers (so a resend after a restart is answered as before), no seat held;
  a started game's players get their snapshot and turn into their records, sent to nobody. The
  in-process `restore` and `reopen` share the re-run (`rerun`); a journal of seats does not
  restore in-process (the host holds every seat: `Diverged`). The battle's `ProposePause` and
  `AnswerPause` (no whole game is ranked), `Query`, `FetchReplay`, `FetchRecord` (T9) and
  `SetSpectators` (2c) are still ignored by a whole game.
- **Tests** (`tests/game_resume.rs`): a resend answered as the first time to its seat alone,
  nothing applied or journaled; a gap's number stale; a rejected number judged afresh; the kept
  answers' bound (an older resend stale, the oldest kept still answered); the pause before the
  start, from no seat, another seat's ask told to every player once until a command, the host's
  pause (the entry, both holders' goodbyes), the paused game rejecting a seat's command and the
  system actor's, a join resuming it with its last number; a game of connections reopened from
  its journal (the exact entries of two seats, a command each, two pauses and a resume): the same
  hash and journal, paused, no entry lacking, its records begun again, the account's seat
  re-taken by its account alone and the anonymous one by its token, a resend after the restart
  answered as the first time; a journal of a game never started reopened unstarted; a journal of
  seats refused in-process, a seat's numbered command re-run in-process as its player's, a setup
  that starts no game and a journal the game rejects reopening none, the host's pause with a seat
  not held told to the host alone. `tests/game_seats.rs`'s twin test reopens its game of connections
  from its journal (the hash and journal equal the twin's); the wire's JSON form of `GameJoined`
  with `last` (`tests/game_manifest.rs`); the session's two new rejections in the inverse's list
  (`tests/game_command.rs`).
- **The bench:** `benches/server/` measures the battle session; T8b changed only the whole
  game's session (and the battle `Pause`'s doc comment): not applicable.
- **Gates:** the scoped verify (`--scope server`) with no failing step after `master` (#873) was
  merged in: fmt, clippy, check-arch, -rules, -stubs, -docs, -exe-map, clients-lock, check-lane,
  test, coverage (the first runs found rustfmt, a clippy lint and five uncovered regions: the
  tests above), bench-check, doc-drift; deny, determinism and ffi-smoke skipped by the scope.

### M5 T9a — a whole game hosted live by `h3-server` (2026-11-12)

The task (the epic's "M5 part 2"; T9 split in two by the user, 2026-11-12): a server's map offers
in its configuration and its lobby, a whole game created from one and joined over the network,
on its own thread, its journal written ahead. Baseline: `master` 21d6ba0 (#882; the full verify
passed there in the sandbox). No original data. Branch `claude/hopeful-wright-sdkxc9` (the
session's). T9b takes the lifecycle (`SRV-STUB-12`).

- **The wire** (protocol **v47**; provisional, the 2a review list): `ServerMessage::Games` gains
  `maps` (`wire::game::MapOffer`: id, name, size, levels, the players by colour, difficulty,
  packs, profile, the core hash, the map's identity) and `map_games` (`wire::game::MapGameInfo`:
  game, offer, phase, the open players, the seats' accounts as `SeatedPlayer { player, display
  }`); `ClientMessage::CreateMapGame { seq, offer, player }`, answered `GameCreated`, then the
  join's `GameJoined` and `GameSnapshot`, or `Refused` (`NoSuchOffer`, `NoSuchSeat`,
  `TooManyGames`, `Draining`); the hello gate asks a login for it as for `CreateGame` where the
  server is not anonymous. `map::game::map_offer` builds the offer from the rules and the setup.
  The `Lobby` lists both kinds under one id space and the same limits (`create_map`,
  `update_map`, `seat_map`; a battle's reports leave a whole game be, and the reverse).
- **The session's host accessors** (`GameSession`): `holds(conn)`, `seated()`, `phase()`
  (waiting, running, paused), `open_seats()` (never taken), `accounts()` (each seat's login).
- **The server:** `[[map]]` (`config::MapOffer`: id, file, hash, packs, profile, difficulty,
  name; a configuration needs an offer or a map, a map's id distinct from every offer's);
  `whole::MapOffer::load` reads the file by its pinned content hash, imports it on the packs,
  sets the difficulty, every player human (each a connection's seat in 2a), checks that the
  game starts, names it from the configuration or the header (Latin-1, at most 64 characters).
  `registry::create_map` and `bind_map` (`net.rs` routes `CreateMapGame`, and `GameJoin` to
  another game than the bound one); `game::launch` runs either kind through the `Hosting` trait.
  The thread (`whole::Prepared::host`) builds `GameSession::new` with a token per seat from the
  OS, writes the journal's first line, then takes one message at a time as a battle's thread:
  the entries synced before the frames, the frames marked `left` for a connection that holds no
  seat after its message, the lobby told the phase, the open seats and the seats' display names;
  a game waiting with no seat held is abandoned (its journal goes); a drain plays a started game
  on and ends one not started, a stop keeps a started game's journal; a journal that does not
  write stops the game. A paused game keeps its thread; a seat's join resumes it (T8b).
- **The journal** (`journal/whole.rs`, **its own format 1**, `GAME_JOURNAL_FORMAT_VERSION`: the
  battles' journals stay valid): `<data>/whole/<game>.journal`, the first line `GameStart` (format,
  game, offer, origin, the seats' tokens by player, the adventure replay before its first command:
  header, map, seed, difficulty, checkpoint interval, the start's day and hash), then a line per
  `GameEntry` (`Command` and `Numbered` in the replay's text form, `Checkpoint`, `Taken` with an
  account, `Started`, `Paused`, `Resumed`); the battle's writer and reader share the file routines
  (`Writer::create_in`, `append_lines`, `read_as`). A start reads `games/` alone: a whole game's
  journal is kept as it is, not restored (`SRV-STUB-12`, T9b); its id counts as handed out
  through `next-game`.
- **Not in T9a** (T9b, `SRV-STUB-12`): the restore at start, the sweep (`Tick` is ignored), a
  paused game off its thread, the record download; the server card names the battle offers'
  rulesets only (the maps' with T9b or the card's next change).
- **Tests:** `h3-protocol`: the lobby's whole games (created, listed beside a battle, their reports
  and seats, the refusals and the shared limits, `tests/lobby.rs`), `map_offer` against the duel
  map (`tests/game_manifest.rs`), the host accessors through joins, a refusal and the host's pause
  (`tests/game_seats.rs`), the wire's round trips and `CreateMapGame`'s JSON (`tests/wire.rs`).
  `h3-server` (`tests/whole.rs`): a map offer loads only its pinned map (a wrong hash, a malformed
  one, a missing file, unknown packs, a difficulty the rules lack), its configuration (defaults,
  a taken id, an offer's id, an empty id); two clients over the network: the lobby's map offer,
  `CreateMapGame` and the waiting game listed with its open seat, the second seat's join starting
  it (the first player's turn, listed running), a command answered and the other player's turn,
  a resend answered as the first time; the journal read back (the tokens, the entries in order,
  the command once) and re-run in-process by `GameSession::reopen` with nothing lacking; a restart
  keeping the journal byte for byte, listing no whole game, the next id beyond it; the refusals
  (no such offer, a battle offer's id, no such seat, no such game, a taken seat, a battle's
  `Join`), the creator's `Leave` abandoning the waiting game and removing its journal.

### M5 T9b — a hosted whole game's lifecycle (2026-11-12)

The task (the epic's "M5 part 2"; the user kept T9b whole, 2026-11-12): the restore at start, the
sweep, a paused game off its thread, drain and shutdown, the record download; lifts
`SRV-STUB-12`. Baseline: `master` cb89a8f (#884). No original data. Branch
`claude/epic-volta-dcs95h` (the session's).

- **The wire** (protocol **v48**): a whole game's seat downloads its record (`FetchRecord`,
  answered `Record { n, seq, record }` as a battle's, the record's first line a
  `GameRecordHeader`; `GameRejected { NotSeated }`, numbered 0, without a seat). No new message.
- **`h3-protocol`:** `GameSession::suspend` pauses a running game no connection holds a seat of
  (an entry `Paused`, nobody told; a seat's join resumes it), as a battle's `Session::suspend`;
  `fetch_record`; `Lobby::reopen_map` lists a restored whole game again (the ids after it
  higher), `Lobby::to_end` counts what a drain waits for (the battles in play and the waiting
  whole games). Tests: `tests/game_resume.rs` (the suspend before the start, with a seat held,
  then empty; the record and its refusal), `tests/lobby.rs` (`to_end`, `reopen_map`).
- **The restore at start** (`registry::restore`): the whole games' journals (`<data>/whole/`)
  after the battles', by game id (the listing shared, `journals`), each id reached in
  `next-game`. `whole::Prepared::restored` reads the journal's replay (its parser's errors kept
  out of the log, the seed in it), checks its header against the offer's rules, its map against
  the offer's (content hash and import version) and its seats against the map's players, and
  keeps the journal's seed, difficulty and checkpoint interval (provisional: a changed offer
  difficulty does not touch a running game). On its thread `GameSession::reopen` re-runs it; a
  journal that does not re-run is void (`<data>/void/`), one that never started goes, the journal
  reopened at its complete lines takes what the re-run lacks; a running game is listed again
  with its seats empty (`Registry::reopen_map`), a paused one listed paused without a thread.
- **A paused game off its thread:** the host's pause and the sweep's both end the thread
  (`Goodbye { Paused }` to its connections, the lobby told `Paused`); the registry keeps
  `Hosted::PausedMap` (the seats' tokens and accounts by player, since when). `bind_map` (the
  connection's task passes the join's player and token now) checks the claim as the running game
  would (`session::refusal`: every seat of a paused game was taken; a player the map lacks
  `NoSuchSeat`), then restores the game on its own thread from its journal
  (`Registry::restorer_map`), the opening first in its inbox, its join resuming it. A battle's
  `Join` of a paused whole game is `NoSuchGame`, and a whole game's join of a paused battle.
- **The sweep:** a running whole game whose seats all stayed empty for `[limits] empty_game_ms`
  pauses at a tick (`GameSession::suspend`); a paused one nobody resumed within `paused_game_ms`
  is void, as a battle's (`Registry::sweep`, the whole games' directory).
- **Drain and shutdown** (provisional, the 2a review list): a running whole game never ends
  before E10, so the drain does not wait for it (`Running::drained` waits on `to_end`; `in_play`,
  the card's `games_open`, still counts it): it plays on until the stop, whose `Goodbye {
  Shutdown }` keeps its journal for the next start, where it is restored running and its seats
  re-taken. A waiting one ends at the drain, as before.
- **Left:** the server card names the battle offers' rulesets only (a map offer's info carries no
  battle ruleset hash; the card's next change).
- **Tests** (`h3-server`, `tests/whole.rs`): a restart restores a running game (listed running,
  no seat open), its seats re-taken with their tokens, the first player's resend answered as the
  first time, the second's command applied, a seat's record downloaded (its header the game's
  and the player's), the ids after it higher; the host's pause (both seats told, listed paused,
  the journal ending so), the refusals of a paused game (no token, another token, no such
  player, a battle's join), a seat's join resuming it, a second pause kept over a restart and
  resumed there (the journal's pauses and resumes in order); an empty running game paused at the
  sweep, then void; a drain ending the waiting game and not waiting for the running one, which
  plays on, its journal kept by the stop; a garbled journal void at a restart beside a restored
  one, and a journal whose map the server no longer offers void.

### M5 T10 — the unowned battle sides played by the server (2026-11-12)

The task (the epic's "M5 part 2"; the user kept T10 whole and chose a `shared/` change first over
going through `h3-sim`, 2026-11-12): the unowned battle sides (a wandering monster's, a guarded
object's guards) played by the server, fair by default, all-seeing as an offer's option (the
battle lane's 2026-11-02 note); each command journaled as the system actor's. Baseline: `master`
acd9863 (#888; CI green). No original data. Branches `shared/server-battle-ai` (#889: `arch.toml`
lets `h3-server` use `h3-battle-ai`, as `h3-cli` does) and `claude/loving-wright-evc1b7` (the
session's, on it).

- **The wire** (protocol **v49**): a map offer names its computer (`MapOffer`'s `computer`,
  `wire::game::Computer`: `Fair`, `AllSeeing`). No new message: the computer's commands are told
  as the system actor's (events and turns, no acceptance), as before.
- **`h3-protocol`:** `GameSession::computer(bot, out)` hands the host's computer (the battle
  session's `Bot` trait, its doc amended: a whole game's computer may read the whole battle where
  its offer says so) the unowned sides of a game of connections; it is asked whenever one is to
  act in the running game: after a seat's accepted command (`answer`), at a join that resumes the
  game (before the joiner's turn: its commands' turns are every player's), and at the hand-over
  itself, which answers for a restored game whose journal a crash cut between a seat's command
  and the computer's answers (`reopen` re-runs the journal and asks no computer; a policy's new
  version voids no game). `unowned` plays while `GameState::unowned_battle` has a side to act, a
  choice the engine rejects replaced by the side's first legal command it accepts, as a battle's
  bot's; each command `execute`d as `Origin::Host(Actor::System)` (journaled `Command(System, …)`)
  and `tell`'d. None in-process (`start`, `restore`: the host plays the system actor), before
  the start and while paused. Provisional (the 2a review list): the hand-over after the
  construction rather than a constructor's argument, the fallback to the first legal command.
- **`h3-server`:** `[[map]] computer = "fair" | "all-seeing"` (`config::Computer`, fair by
  default); `whole::ComputerBot` calls `h3_battle_ai::choose_fair` or `choose` with its own stream
  (`StreamId::AGENT` of a seed drawn from the OS for each hosting, new or restored: the game's
  secret, never journaled, as the battle server's bots'); the game's thread hands it over as it
  begins and makes the entries of its answers durable before anything else.
- **Tests:** `h3-protocol` `tests/game_computer.rs`: a golden replay with a monster battle
  (`duel-s3-easy-d7`) played by its seats' connections, its system commands handed to a scripted
  computer, heard frame for frame and recorded as the in-process host's players hear and record
  it, the journal the same, a reopen asking no computer; a computer whose every choice the engine
  rejects replaced by the first legal command; a restored journal cut before the computer's
  answers gets them at the hand-over, and a game paused there gets them at the resuming join.
  `h3-server` `tests/whole.rs`: the offer's computer in the lobby and in the configuration (an
  unknown one refused); a game re-seeded as the golden replay's, its commands up to the battle
  sent by the two clients, the fighter's side played over the network (strikes first) and the
  monster's by the all-seeing computer until the battle ends, the computer's commands in the
  journal as the system actor's; the journal cut after the fighter's last command the computer
  answered, a restart (the fair computer now) re-running the earlier ones and answering for it
  before any join.

### M5 T11 — the game's queries on the wire (2026-11-12)

The task (the epic's "M5 part 2"; the user kept T11 whole and added a battle's targets inside a
whole game, which `GameTurn` lists by spell only and the session ignored, 2026-11-12): a hero's
moves (`h3_game::legal_moves`), a town's hall to its owner (`GameState::town_offer`, the town
lane's 2026-11-10 note), day 1's town events of the first group at the game's start
(`GameState::town_events_at_start`, the same lane's note). Baseline: `master` 6b7b348 (#891; CI
green, the sandbox's full verify passed). No original data. Branch
`claude/vibrant-albattani-ml282o`.

- **The wire** (protocol **v50**, record format **v5**): the client message `GameQuery { seq,
  query }` (`wire::game::GameQuery`: `Moves { hero }`, `TownOffer { town }`, `Battle { query }`
  with the battle wire's `Query`), the answer `GameAnswer { n, seq, answer }`
  (`wire::game::GameAnswer`, by kind: the hero's `Option<Moves>`, the town's
  `Option<TownOffer>`, the battle's `targets`), `n` the number of the player's last message: the
  answer takes none and is not recorded, as `Record` (a query changes nothing a player is told,
  and a client asking often never fills its record). `GameRejected { NotSeated }` (numbered 0)
  without a seat, `NotStarted` (numbered, recorded, as a command's) before the start and while
  paused; a battle session answers a whole game's query `NotSeated`, as its command, and so does
  a connection in no game (`net::unbound`).
- **A hero's moves as a path tree** (`wire::game::Moves`): the hero's tile and points; node `k`
  from 1 `steps[k - 1] = 8 · parent + d` (`d` in `wire::game::DIRECTIONS`, clockwise from north),
  a parent always an earlier node; `left[k - 1]` the points left plus 1 on a node a path ends on,
  0 on one a path passes. `map::game::moves` enters each tile's `Reach::path` into the tree in
  `Reach::tiles`' order, sharing the steps an earlier path took (a `BTreeMap` by parent and
  direction), so a flying or water-walking hero's pass nodes come out as nodes no path ends on.
  The client's reads, `Moves::nodes`, `tiles`, `points_left`, `path`, are the engine's
  `Reach`'s and refuse a malformed tree (lengths that differ, a parent not earlier, a step off
  the `u16` range) with `None`. Measured on the XL fixtures (`tests/game_bounds.rs`, 1 263 moves of
  the random play): the largest answer 11 KB, gated at 32 KB (`MOVES`).
- **A town's hall** (`wire::game::TownOffer`): `possible`, `buildable`, `payable` as bit sets of
  the faction's record (`WireU64`, as `TownBuildings`); none unless the player owns the town.
- **A battle's targets:** `GameQuery::Battle` answers the battle's own `map::query` for the side
  the player owns in its battle (`OpenBattle::side_of`), none without one.
- **The start's events** (the battle's CLT-Q20 precedent): `GameSession::start` and the join that
  holds the last seat post, between the snapshots and the turns, each player's town events of
  the build as `TownEventFired`s in one `GameEvents` (`GameSession::opening`), only for a player
  that has any (its own facts alone decide it); a restore, a reopen and a re-taken seat never
  tell them. Hence record format v5: a whole game's `GameEvents` is no longer always a
  command's.
- **`GameSession::query(player, query)`** (in-process too) and `handle`'s `GameQuery`
  (`GameSession::ask`); both through `map::game::answer`, which asks the engine for the player
  alone (a player outside the game gets none).
- **Tests:** `h3-protocol` `tests/game_query.rs`: before every `MoveHero` of the 72 golden
  replays the moving hero's tree equals its `Reach` (every tile's points and path, the client's
  reads on a sample, flying and water-walking heroes' passes among them) and is the session's
  answer; the reader on a hand-built tree and four malformed ones; every town's hall of the
  builds map for both players (each its own, none of another's or beyond the map); the battle's
  targets at every battle state of the golden replays until 200 were compared (some aimed); over
  connections, the unseated and the unstarted rejections, the answer's number and the untouched
  record, another player's question about the hero, no moves after the turn's end, a paused
  game's rejection; the builds replay's start telling red its four town events in-process and at
  the last seat's join, not at a re-take. `tests/game_session.rs`' golden run expects the start's
  events at the start, none at a restore; `tests/game_mutation.rs` mutates a query of every kind
  asked at points of a replay by a player or one outside the game: answered, round-tripping,
  readable, nothing changed; `tests/wire.rs` lists the new messages. `h3-server`
  `tests/whole.rs`: a seat finds its hero by its moves, the other player's question is answered
  none, the hero moves along a path of the tree over the network, and the record holds no
  answer; `tests/record.rs` counts the start's events apart.

### M5 T12 — T7b's two findings (2026-11-12)

The task (the epic's "M5 part 2"; T7b's reviewer's two left findings, `### M5 part 1's reviewer
agent` above). Baseline: `master` 698eb84 (#895, T11; its code verified in the sandbox). No
original data. Branch `claude/confident-knuth-subyc4`.

- **A viewer's open battle by its identity** (`session::game::BattleKey`, *provisional*: the
  battle's heroes by side and its tile, as `BattleStarted` names it; a hero is in one battle at a
  time): `Viewer::battle` holds the key of the battle whose `Snapshot` it was sent, not whether
  one is open. After a command the battle's own `Snapshot` goes to a viewer only when its open
  battle (`GameState::battle`, its first decision's) differs from the one it holds, the held one
  dropped when the command ended *that* battle (the session's sink now keeps each ended battle's
  key with its last view). Before, a `BattleStarted` for a player whose first battle was open
  resent the first's `Snapshot` as the second's opening. Unreachable while a turn group is one
  player (a battle is its owner's first decision, so nothing else is applied before it ends), so
  no test reaches it: the golden run (`tests/game_session.rs`' `check`) shows every reachable
  order unchanged; concurrent battles (ADR-0017 point 7) are not in part 2.
- **A player's own rejections inside a battle bounded in its record:** `Viewer::refresh` sends
  the fresh `GameSnapshot` past half the bound inside a battle too; its observation holds the
  battle's view (`GameObservation::battle`), as a join's mid-battle does, which the client lane's
  reader already takes as a later snapshot of the battle open (`h3_view::game_record`, E17 M7
  T4, R3-1). The battle's own `Snapshot` is not resent after it (the viewer still holds the
  battle). So only one command's messages may take a record beyond its bound.
- **Protocol v51** (the messages unchanged, their order new); the record format stays 5.
- **Tests:** `h3-protocol` `tests/game_session.rs`: `a_players_own_rejections_inside_a_battle_
  keep_its_record_within_its_bound` (the duel replay up to its first battle, 2 000 refused
  end-of-turns by the player in it: each fresh snapshot holds the battle, no battle `Snapshot`
  resent, the record from a snapshot and within its bound throughout, the state untouched; it
  fails with the fix taken out); `a_record_is_cut_at_its_snapshots_within_its_bound` now expects
  fresh snapshots inside battles (and none held back: its count of the start's frames after
  the first snapshot fixed, which the held-back battles had hidden).
- **Docs:** the lane's `TRAPS.md` (the record's cut, the battle's key), the client lane's inbox
  (v51). `docs/06-security.md` is a shared path: its "Not covered yet" sentence on rejections
  inside a battle beyond the bound is now stale and goes with T13's `shared/` change.

### M5 T13 — 2a's closure (2026-11-13)

The task (the epic's "M5 part 2"): the end-to-end test, `docs/06-security.md`, the reviewer
agent, the user's checkpoint. Baseline: `master` dca8bbb (#897, T12; CI green, its code
verified). No original data. Branch `claude/loving-babbage-aylytb`. The user's choices
(2026-11-13): the seed pinned by a test-only hook rather than T10's journal rewrite;
`docs/06-security.md` `cross-lane` in T13's pull request, as at part 1's closure.

- **The seed pin** (`config::MapOffer::seeds`, `#[cfg(test)]`, serde-skipped, *provisional*):
  a test's seeds for an offer's games in place of the OS's, the game's at its creation and its
  computer's at each hosting (`whole::Prepared::new` and `restored`), so a golden replay's
  commands play on a hosted game and its battles against the computer repeat. It is in no
  server's build.
- **The end-to-end test** (`h3-server` `tests/whole.rs`,
  `two_clients_play_a_whole_game_through_a_restart_and_a_battle_against_the_computer`): the duel
  map offered with `duel-s3-easy-d7`'s seed and difficulty pinned; two clients take its seats
  from the lobby; the replay's first 17 commands (three days of both players' moves and turns'
  ends), each from its seat's client, a move's end found among its hero's moves (`GameQuery`)
  before it is sent; the last opens the second player's battle against a wandering monster. The
  first client reads on in a task meanwhile (its outbound queue is bounded). The fighter plays two
  commands chosen from its turns, the fair computer the monster's side, then the server stops
  with the fighter to act: both clients hear `Goodbye { Shutdown }`. At the restart the game is
  listed running; each client re-takes its seat with its token, `GameJoined`'s `last` its last
  command's number, the fighter's `GameSnapshot` holding its battle and its turn's battle
  commands those before the restart; its last command resent is answered with its first echo
  and nobody is told anything. The battle goes on to its end (19 more commands of the fighter's,
  30 of the computer's in all), the fighter ends its turn, the first player's next day begins:
  each player got one `GameEvents` per command since the restart (47), the computer's too. The
  first player asks its hero's moves and ends its turn. Then the journal: each seat's numbers
  strictly increasing (the resend not among them), the computer's commands the system actor's;
  `GameSession::reopen` re-runs it in-process (its checkpoints checked), and each client, back on
  a fresh connection, is sent exactly the view of the re-run game's state for its player
  (`map::game::observe`); each record names its game and player and holds no `GameAnswer` and
  none of the journal's 7 checkpoint hashes in decimal or hex. Stable over six runs, 4.5 s.
- **`docs/06-security.md`** (cross-lane): "Hosted games" gains "The whole game over the
  network" (the offers pinned by hash, the shared limits, seats by account or token, numbers and
  resends, the host's pause, the journal synced ahead and the restore, the OS seed, the
  computer on the unowned sides, the queries for the seat's player alone, the moves' bound, the
  start's town events to their owner, T12's fresh snapshot inside a battle and the battle's
  key); part 1's bullet points to it; "Not covered yet": no turn timer yet (a stall, the
  level-up hold: 2b), no spectators (2c), nothing checking an offered map's snapshot against the
  outbound queue and a record (431 KB on the fixtures), a record beyond its bound by one
  command's messages at most; T12's stale sentence on rejections inside a battle dropped.
- **The inbox:** the adventure lane's answer of 2026-11-12 to T7b's question (one type on one
  anchor: unique for every object a command, an offer or an event names; nothing for the server
  to do) moved to `QUEUE-ARCHIVE.md`.

### M5 2a's reviewer agent (2026-11-13, in T13)

- **The review**: a fresh, read-only agent over everything 2a changed in the two crates
  (`a396c3f..` T13, about 3 500 lines of code and 3 000 of tests), against `docs/06-security.md`'s
  two whole-game bullets and the 2a review list; one major finding, one minor, no leak. Found
  sound: the seat claims (`session::refusal` shared by the session's join and the registry's
  `bind_map`, an account seat by the trusted login alone, tokens compared by `same_token`, a
  token handed only to the first taker or its holder, a refused join changing nothing, a battle
  and a whole game refusing each other's joins); the numbers (only `execute` numbers, after the
  engine accepted; a resend applying nothing; rejections taking no number and no entry; the kept
  echoes rebuilt by the re-run); the write-ahead (every step appends and syncs before it
  delivers, a journal that does not write drops the frames and stops the game); the restore (the
  journal's seed, difficulty and interval, the map by hash and import version, the seats'
  count, started, paused and the host rebuilt, the computer's answers journaled or given at the
  hand-over, the paused deadline from the file's time); no game hosted twice (`bind_map` under
  the registry's lock, the sweep voiding only paused ones); no file or accounts lock under the
  registry's lock in the new paths; the projection (queries for the seat's own player, unnumbered
  and unrecorded, `BattleStarted` only to its owners, the lobby's display names, no seed, token or
  hash in log lines or void reasons); no panic from a client's message or a bad journal; the
  seed pin in no release build (`deny_unknown_fields` refuses it in a configuration).
- **Major, left** (the user, SRV-Q30 (b), 2026-11-13: documented now, bounded in 2b and 2c):
  a whole game has no command limit (a battle's `commands_per_game` voids it): a seated player's
  free commands (a formation toggle at 20 a second) grow the journal (about 170 MB a day), the
  session's copy of its commands (`GameJournal::commands`, which a game of connections never
  reads) and the restart's re-run, which runs before the server listens and holds back every
  game's start. `docs/06-security.md`, "Not covered yet", names it; 2b bounds a seat's commands
  per turn with its turn timers, 2c the restart's cost (long journals, state saves) and the copy.
- **Minor, fixed** (*provisional* in its shape; a power loss cannot be tested): a journal
  directory `create_in` made (the first whole game's `<data>/whole/` on an upgraded server) was
  synced but not its entry in its parent, so a power loss after the first game's first frames
  could lose its journal; its parent is synced too now (the battles' `games/` with it).
- **The checkpoint** (SRV-Q30, the user, 2026-11-13, the agent's recommendations but the last):
  (a) the review list accepted as built; (b) above; (c) the minor finding fixed in T13; (d) 2b's
  refinement next, in this session, once T13's pull request is open.

### M5 2b's refinement (2026-11-13, SRV-Q31, in T13's session)

- **What is known of the original's clock** (`docs/exe/map.toml`, the client lanes' readings):
  eleven turn durations (`turn_duration_texts` 0x69FB44: 1, 2, 4, 6, 8, 10, 15, 20, 25, 30
  minutes, unlimited; the save's and the setup's `turn_duration`), a timer started at each turn
  (`turn_timer_start` 0x557D90: its start, half its limit, a quarter above 60 s), polled by the
  tick (`turn_timer_poll` 0x557AF0, inferred). Unread: its end, battles, dialogs. The original
  data were not staged and the manual's mirrors (`heroes.shoutwiki.com`, `issuu.com`) are outside
  the sandbox's network; the search's snippets of the manual limit a turn "when not in combat".
  VCMI's clock (turn, base, battle and unit timers, `server/TurnTimerHandler.cpp`) is its own.
- **The user's decisions** (SRV-Q31, `QUESTIONS-ANSWERED.md`): the original's turn duration per
  offer; the timer running on in a battle, the computer playing a timed-out player's side for
  the rest of it; a chess timer in a battle between two players' heroes; the turn timer alone for
  a disconnected player; the level-up's time an offer's setting; ADR-0017 point 2 amended in 2b's
  engine pull request. 2b's tasks T14 to T19 in the epic's "M5 part 2", the survey (T15) where
  the original data are staged.

### M5 T14 — `h3-game`'s system commands (2026-11-13)

The task (the epic's "M5 part 2", 2b): the system actor's own commands in `h3-game`, built by
the server lane, `cross-lane`; ADR-0017 point 2 amended in a `shared:` commit. Baseline:
`master` a3f48f8 (#902, the adventure lane's T114b, protocol v54; CI green, its code verified).
No original data. Branch `claude/quirky-mccarthy-pgu2o6`. The user's choices at the start
(2026-11-13, asked as the engine API the server calls): one closed variant
`GameCommand::System(SystemCommand)` naming its player, the engine taking the default answer,
over an `Actor::SystemFor(player)` reusing the player's commands; the adventure replay format
v14 and protocol v56, the whole game's journal format left at 1 (additive).

- **The engine** (`h3-game` `system.rs`): `SystemCommand::{EndTurn { player }, Answer { player },
  Battle { player, command }}`, each applied as the player's own (`end_turn`, `answer` with
  `default_answer`, `battle_command`) and refused as the player's would be: unknown player, not
  its turn, an open decision, no decision, `BattleOpen` for an answer to a battle (no default),
  `NoBattle`, `NotYourSide`, the battle's refusal. The hold judges a system command as its
  player's (`command.rs`' `held_as`): the level-up's owner's default answer passes it, every
  other system command is `WaitingForLevelUp`. A player's system command is `SystemOnly` (a new
  `GameCommandError`); `NotForSystem`'s text names the system's own commands too. Not in
  `legal_commands(Actor::System)` (the env's neutral seat draws from it: the host issues them by
  its clock). Rules GAM-SYS-001 to GAM-SYS-003 (`game.toml`, the user's SRV-Q31 as their source),
  tests in `tests/system.rs` (the end of a turn and the default answer alike to the player's
  own; no player issues one), `tests/battles.rs` (every listed command of the side to act alike
  from the system; the refusals), `tests/level_ups.rs` (the hold). `GameState::check_player`
  joins `check_acting`.
- **The text form** (adventure replay format v14, `h3-files`' `src/adventure/`, the constant in
  `h3-sim`'s `adventure/replay.rs`): `system for <player> end-turn`, `system for <player> answer
  default`, `system for <player> battle <command>`; a player's, which the game refuses, writes as
  `<player> for <player> …`. The 72 golden replays' `format` line alone moved (13 to 14; no
  command, hash or checkpoint). The whole game's journal stores commands in this form
  (`h3-server`'s `journal/whole.rs`), so it reads them with no change; its format stays 1: every
  journal written so far reads the same (*provisional*, the agent's call the user confirmed).
- **The other matches:** `h3-sim`'s `tileless_entry` (no entry: the host's, never a seat's;
  action encoding unchanged) and `h3-map`'s plans (`as_move`).
- **The wire** (protocol v56): `wire::game::GameCommand::System { command }` with
  `wire::game::SystemCommand` (the player by its number, a battle command as the battle wire's),
  `GameReject::SystemOnly`, mapped both ways and in the round-trip lists; `tests/game_session.rs`:
  a seat's system command refused and told to it alone, the system's end of a turn not its
  player's refused, and the system's end of a turn told to every player as the player's own (but
  the echo), journaled as the system actor's.

### M5 T16 — the clock in the session (2026-11-13)

The task (the epic's "M5 part 2", 2b): the whole game's clock in `h3-protocol`'s session, sans
I/O. Baseline: `master` 999bb0e (#904, T14, protocol v56; its code verified). No original data
(T15's survey waits for them). Branch `claude/charming-edison-866oew`. The user's choices at the
start (SRV-Q32): all of T16 in one go (not the agent's T16a/T16b cut); Fischer's chess clock (a
base per battle and an increment after each of the side's accepted battle commands, no chess
clock under an unlimited turn duration); the attacker's turn timer stopped during a battle
between players, resuming with its time left; every turn timer stopped while a level-up holds
the game, the owner's too. VCMI's timers read as a reference (`TurnTimerHandler.cpp`: a turn, a
base, a battle and a unit timer; a timed-out side Defends in a battle between players).

- **The options** (`session::game::Clock` in `GameOptions::clock`): the turn's duration
  (`None`: unlimited, no turn timer and no chess clock), the level-up's time (`None`: the game
  waits), the battle's `Allowance` (`base_ms`, `increment_ms`); `Clock::UNLIMITED`,
  `Clock::DEFAULT_LEVEL_UP_MS` (60 s), `Allowance::DEFAULT` (3 min, 10 s). `h3-server` builds its
  games with `Clock::UNLIMITED` until T17's offers.
- **The timers** (`session/game/clock.rs`, `Timers`): a turn's timer per player, started afresh
  when its turn begins (by its day); it runs while the game runs, the player acts, no level-up
  holds the game and it fights no other player's hero. The level-up's time runs alone while one
  holds the game, afresh after each command the hold admits. A battle between two players'
  heroes (both owners players; its key the T12 `BattleKey`) gets two clocks at the base; the side
  to act's runs; an accepted battle command of a side adds the increment unless its clock ran out.
- **The host's clock** (`GameSession::elapse(now, out)`, before every call; its first reading
  counts nothing, a clock that goes back is ignored): the running timers count in steps to the
  next end; at an end the time is journaled and the system's due steps are taken
  (`GameSession::drive`, replacing T10's `unowned`): a level-up's default answer when its time or
  its owner's turn ran out (nothing else moves while held); an unowned side by the computer; a
  side to act whose player's turn or chess clock ran out by the computer (`SystemCommand::Battle`;
  Defend, then the legal commands, without a computer: in-process); a timed-out player outside a
  battle its first decision's default answer, else its turn's end. Each is the system actor's
  command, journaled and told as every command's; `system` and every accepted command drive too.
  `GameSession::deadline`: the next end of a running timer, or the next journaling, whichever
  first; none while nothing runs.
- **The journal**: `GameEntry::Elapsed(ms)`, the time counted, before the next accepted command
  (when time counted), before a pause, at a timer's end and at the latest after
  `ELAPSED_EVERY_MS` (15 s); the re-run counts it again, so a restore keeps the time left and the
  downtime never counts; a step a crash cut off after its `Elapsed` is taken at the first
  reading. `h3-server`'s `journal/whole.rs` writes it as `{"Elapsed":{"ms":…}}`, the format
  still 1.
- **The wire** (protocol v58, after the adventure lane's T115a took v57): `ServerMessage::GameClock { n, clock }` with `wire::game::GameClock`
  (`turn`, `battle: Option<Duel>` with the attacker's and the defender's `Timer`, `level_up`,
  `waits`), each `Timer` the milliseconds left (32 bits) and whether it runs. A player is told its
  own timers and whether the game waits for another's level-up; told when that changes otherwise
  than by counting down (a running timer's end time compared), after a command's other messages
  and before the turns, at the end of `elapse`, and after every snapshot that leaves something to
  tell (a join's, a restore's, a record's fresh one). In an untimed game only `waits` is ever told.
- **Tests:** `tests/game_clock.rs` (a turn run out and ended, its journaling and deadlines; a
  restore keeping the time left, a cut journal's step at the first reading; the level-up's hold,
  with and without a limit; a battle against a monster played out by a striking computer at the
  turn's end; a battle between players' heroes: the attacker's increments, the defender's clock
  run out and its side Defending, the attacker's turn time untouched; a paused game and one not
  started counting nothing, the time journaled before the pause); `tests/game_session.rs`' golden
  gate checks each `GameClock` (`waits`) against the engine; `tests/wire.rs` round-trips and a
  JSON literal.

### M5 T15 — the survey of the original's turn timer (2026-11-13)

The task (the epic's "M5 part 2", 2b): the original's turn timer read, for T17 and the user's
check of SRV-Q31. Baseline: `master` aec8772 (#907, T16, protocol v58). Docs only (the map, the
structs, the survey, the questions) and one doc comment (`Clock::DEFAULT_LEVEL_UP_MS`). Staged:
`Heroes3.exe` (SHA-256 checked), the three manuals, `HEROES3.HLP`, `GENRLTXT.TXT`, `turndur.txt`.
Kept whole (a survey, about half a context). Branch `server/e16-m5-t15`.

- **The survey** `docs/epics/E16-timer-survey.md` (the lane's path; indexed in
  `docs/rules/surveys/README.md`): the record `turn_timer` 0x69D630 and its ten methods read
  whole; the eleven durations (`turn_duration_minutes` 0x641AE8), humans only, never a campaign,
  a single game too; started at each human turn and at play (a load restarts the turn whole),
  stopped at the end and the next turn, **paused for every battle** (its time given back) and a
  town screen's build; the warnings' schedule and texts in the screen chat; the end in the
  adventure manager's procedure (GENRLTXT 202, a 15-s box), a move finished first, the screens
  and dialogs closed (a dialog's +0x58, Cancel), the message boxes answered by style (a question
  No, a two-picture box at random) or closed 15 s after a late opening with 9999; the level-up's
  dialog on the turn's time, 15 s late or for a network game's other side, at once after the end
  in a multiplayer game (a raw 15 000 stored as a deadline), unlimited after a battle in the hot
  seat, the computer's choice at the end; the "your turn" windows (hot seat outside the time,
  network inside); VCMI 1.7.5 compared; the table against SRV-Q31, SRV-Q32 and T16.
- **The map** (`docs/exe/map.toml`): 25 entries new (the timer's methods, the record, the table,
  `chat_system_message`, `dialog_construct`, `dialog_end_on_time_expired` (H3API agrees),
  `level_up_dialog_proc`, `network_turn_window`, `game_is_multiplayer` (H3API agrees),
  `town_screen_load`, `adventure_battle_unwind`, `network_game_join`, `network_player_left`,
  `message_with_pictures`, `message_box_style`, `message_box_opened`, `screen_chat`, the site
  `turn_time_expired_end`), `turn_timer_poll` read whole, eight summaries extended
  (`dialog_proc_base` read whole, `message_box_proc`, `dialog_default_proc`,
  `battle_result_deadline` the modal dialogs' deadline, `level_up_dialog`, `adventure_battle`,
  `adventure_manager_procedure`, `turn_timer_start`); `structs.toml`'s `turn_timer` (H3API's
  `H3TurnTimer`).
- **SRV-Q33** (asked after the survey, answered at once): (a) battles: SRV-Q31 kept as built (the
  agent's recommendation); (b) the level-up's default kept at 60 s (not the recommended 15 s);
  (c) `default_answer`'s gold and Attack kept (the recommendation). Nothing built changes.
- The map client lane's inbox: the warnings' schedule and texts, the end's box and the "your
  turn" windows, for showing `GameClock`.

### M5 T17 — the clock hosted (2026-11-14)

The task (the epic's "M5 part 2", 2b): T16's clock hosted in `h3-server`. Baseline: `master`
06a1d18 (#912, T15; its code is T16's, #907). No original data. Branch
`claude/admiring-lovelace-jlv0hu`. Kept whole (about half a context): the session had the
clock's logic, the server only its configuration, its journal and its wake-ups.

- **The offers** (`config::MapOffer`): `turn_minutes` (one of the original's ten,
  `config::TURN_MINUTES`; absent: unlimited, the eleventh), `level_up_ms` (0: the game waits;
  60 s by default, under unlimited turns too: SRV-Q31's offer setting), `battle_ms` (not 0) and
  `battle_increment_ms` (SRV-Q32's base and increment, the session's defaults); `clock()` builds
  the session's `Clock`; a test's `test_clock` in place of it (`cfg(test)`, as the seeds), so that
  tests wait seconds, not minutes. `whole::MapOffer::clock`.
- **The lobby** (protocol v60, after the town lane's E09 T27 took v59 and `master` was merged in): `wire::game::MapOffer`'s `clock`, `wire::game::OfferClock`
  (`turn_ms`, `level_up_ms`, `battle_ms`, `increment_ms`; 32 bits, saturated), built by
  `map::game::offer_clock` inside `map_offer` (its last parameter now the computer and the clock).
- **The journal**: `GameStart::clock` (`journal::whole::StartClock`), the offer's clock when the
  game was created; a restore takes it, whatever the offer's is now. A journal without one reads
  as untimed (`#[serde(default)]`), as its game was: the format left at 1.
- **The game's thread** (`whole::Prepared::host`): the host's clock is the milliseconds since the
  thread hosts the game (a restore's first reading counts nothing); `GameSession::elapse` before
  every message, close and sweep tick (not before `ToGame::Open`, which changes nothing), its
  frames routed (`GameSession::route`); after the computer is handed over, the first reading.
  The thread waits on its inbox until `GameSession::deadline`, on a current-thread tokio runtime
  of its own (`timeout_at` made inside `block_on`); at the deadline it reads the clock, journals
  and delivers as after any message. A sweep tick no longer skips the journal and the lobby's
  report when nothing paused (its reading may have stepped). A stop (drain of a game not started,
  stop, a missed signal) reads the clock and journals the time up to it
  (`GameSession::flush_time`, new: the pending time as an `Elapsed` entry), its due steps taken
  and told to nobody, so that the restart keeps the time left; a crash still gives back up to
  15 s.
- **Tests:** `tests/clock.rs`, end to end with real time (turns of 1.5 s or 3 s, a second's
  allowance, a 0.8 s level-up): the offer's clock in the lobby; a turn run out with nobody
  sending, the next player's timer told, a stop journaling the time and the restart's rejoin
  told what was left, its turn counted exactly 1.5 s across the restart; the monster replay's
  opening, the fighter silent, the computer playing its side out at the turn's end, then the
  system's end of turn; the towns replay's battle between players, the defender silent: its
  clock told at 0, its side the computer's, the attacker's turn timer stopped through the battle;
  the rewards replay's level-up answered by its default at 0.8 s, the other player told the game
  waits, then no more, `Elapsed(800)` before the system's answer. `tests/whole.rs`: the config's
  clock and its refusals, the journal's clock; `h3-protocol`: `offer_clock`, `flush_time`.

### M5 T18 — a seat's commands bounded (2026-11-14)

The task (the epic's "M5 part 2", 2b; SRV-Q30's major finding): a whole game's seat's commands
bounded, so that one player's free commands (a formation toggle at the message rate) no longer
grow the journal without end while the others wait. Baseline: `master` 8f32864 (#913, T17). No
original data. Branch `claude/awesome-sagan-lue93w`. Kept whole (about half a context).

- **The user's answers at the start** (2026-11-14, the agent's questions): (1) a battle's
  commands are not the turn's: **each battle has its own counter**, and past its bound **the
  computer plays the side** for the rest of the battle (as a side whose chess clock ran out), so
  that the battle always ends (rejecting them would leave a battle, and under an unlimited turn
  the game, stuck); (2) the bounds in `GameOptions` (`cross-lane`: the client lane's seat test
  builds one), not a setter after the construction (a restored game's first `GameTurn` would
  have listed what the bounds refuse).
- **The session** (`session::game::bounds`, new): `CommandBounds { per_turn, per_battle }`
  (`NONE` for an in-process host, `DEFAULT` the server's), `GameOptions::commands`. A player's
  map commands (`Adventure`, `Manage`, `Town`) count in its running turn, afresh at each of its
  turns (by its day, as the turn's timer); past `per_turn` they are rejected `TurnLimit` before
  the engine sees them; `EndTurn`, `Answer` and battle commands never count there. Its battle
  commands count in its open battle (by its `BattleKey`), dropped once that battle is no longer
  its open one; past `per_battle` its seat's battle commands are rejected `BattleLimit` and
  `drive`'s third step plays the side by the computer (Defend without one, in-process), each a
  journaled `SystemCommand::Battle`. The system's commands never count. Both counts follow from
  the accepted commands (`execute`), so `restore` and `reopen` count again and nothing is
  journaled; the bounds are the hosting's (a restart with other `[limits]` applies them).
  `GameTurn` leaves out what a bound refuses (no `GameTurn` when nothing is left).
- **The wire** (protocol v62, after the adventure lane's E08 T115b took v61 and `master` was merged in): `GameReject::TurnLimit {}`, `GameReject::BattleLimit {}`, the
  session's own; `GameTurn`'s list as above.
- **The defaults, measured**: the golden replays spend at most 26 map commands in a turn
  (`teleporters-s1711-d28`) and 348 commands of a side in one battle; the XL fixtures' 28 days of
  random play 16 and 361. Defaults 1 000 a turn (a late turn on a large map holds hundreds:
  eight heroes, dozens of towns' builds and hires) and 4 000 a battle (about ten times the most);
  both suites now play under `DEFAULT` untouched (a refusal would fail their `unwrap`, a
  computer's step their hashes) and assert the counts were taken.
- **`h3-server`:** `[limits] commands_per_turn` (1 000), `commands_per_battle` (4 000), each in
  1..=1 000 000; `Limits::commands()`, passed to a created and a restored game alike.
- **Tests:** `tests/game_limits.rs` (`h3-protocol`): the duel map's formations past a bound of
  3 rejected and told to their player alone, nothing journaled, the turn's `GameTurn` without map
  commands, a restore counting again (and none under `NONE`), `EndTurn` accepted, the other
  player's turn and the next day counted afresh; the towns replay's battle between players under
  bounds of 1 and 2 over connections: the attacker's battle commands never counted against its
  spent turn, each side's two commands, the computer playing the sides past their bound to the
  battle's end, a seat past it refused `BattleLimit`, its `GameTurn`s without battle commands,
  then `TurnLimit` for the attacker's map command and its `EndTurn` accepted, a reopen inside the
  battle counting the same. `h3-server`'s config test: the fields, their range, the defaults.
- **Docs:** the client lanes' inboxes told (v62). `docs/06-security.md` (a shared path) is
  T19's, as the epic plans: its "Not covered yet" then names what the bounds leave (no total
  limit, colluding seats that keep ending their turns under an unlimited turn, many battles in
  one turn, long games' journals).

### M5 T19 — 2b's closure (2026-11-14)

The task (the epic's "M5 part 2", 2b): the end-to-end test, `docs/06-security.md`, the reviewer
agent, the user's checkpoint. Baseline: `master` daf0051 (#916, T18; CI green). No original
data. Branch `claude/gracious-maxwell-gu6rjb`. The user's choices at the start (2026-11-14): T19
whole in one session (not a T19a/T19b cut); `docs/06-security.md` `cross-lane` in T19's pull
request, as at T7b and T13.

- **The end-to-end test** (`h3-server` `tests/clock.rs`,
  `two_clients_play_a_timed_game_through_a_duel_held_level_ups_and_restarts`): the towns map
  offered with `towns-s3435-d21`'s seed and difficulty pinned and a test's clock (3 s a turn,
  30 s a level-up, a battle's 30 s base and 1 s increment); two clients take its seats from the
  lobby. The first day: the first player's 14 moves, then nothing: its turn runs out, the system
  ends it and the second player's timer starts (after at least the turn's duration). The second
  day: the first player's hero attacks the second's (command 22): the attacker's turn timer is
  stopped with what it had left, both chess clocks at the base, the attacker's running; each side
  sends its battle commands from its own client. The server stops at command 40, the defender to
  act: at the restart the turn's timer and the attacker's chess clock are back exactly as told
  before, the defender's runs from at most what it had. The battle's end (command 57): the
  attacker's hero levels up, the hold's time at its full 30 s, the turn's timer still stopped with
  the same time left, the other player told only `waits`. A second restart in the hold: the
  level-up's time runs on from at most what it had, the other player still waits. The owner
  answers both level-ups (the second holds for its full time again), its turn's timer runs on, the
  other player no longer waits; the days end to the third. The journal: the system's only command
  the first day's end, after `Elapsed` entries summing exactly to the turn's duration; each seat's
  numbers are the replay's indices of its commands (but the 15th, never sent); re-run in-process
  (`GameSession::reopen`) the game hashes as the golden replay after the same 64 commands
  (`Replay::record_commands`), on its third day. Stable over seven runs, 8–10 s (three server
  starts and a turn's wait).
- **`docs/06-security.md`** (cross-lane): "Hosted games" gains "The whole game's time and
  bounds" (the system's commands from the host alone, the offer's clock fixed in the journal,
  time moved only by the host's monotonic clock, the steps at a timer's end, what a player is
  told, the stopped timers, a disconnected player's turns, the bounds and where they are
  checked, the tests); the 2a bullet's "no empty seat before E13 and 2b" now says what 2b brought;
  "Not covered yet": the host's clock counts a player's latency and the server's load, an
  unlimited turn still waits on a connected player and a level-up for its offer's time, the bounds
  have no total (each turn and battle afresh, seats ending their turns at the message rate), the
  journal's growth and the restart's cost left to 2c.
- **The reviewer's findings fixed** (SRV-Q34 (a), protocol v63): `GameReject::WaitingForLevelUp
  {}` without the owner (`tests/game_command.rs`: every owner's alike, its JSON); the join that
  starts a game of connections tells the clocks after the opening and before the turns
  (`tests/game_clock.rs`' not-started test: the first player told its turn running, the second
  nothing); `MapGameInfo`'s `clock`, the offer's at the creation (`lobby::create_map`) or the
  journal's at a restore (`whole::Prepared`), `tests/whole.rs` restarting under a retimed offer
  (the lobby shows the offer's 4 minutes, the game its own unlimited); `GameSession::turn` leaves
  out the battle commands of a side whose turn or chess clock ran out (`tests/game_clock.rs`' duel:
  none to the defender once out); the chess clocks' texts say "two players' sides" (a player's
  garrison without a hero is a side). Each new assertion failed without its fix.
  `docs/06-security.md` corrected where the reviewer found it contradicted ("not whose" now
  holds, a battle past its bound ends only if the computer ends it, an unlimited turn waits on a
  disconnected player too, a level-up without a limit under any duration) and finding 3 under
  "Not covered yet". The client lanes' inboxes told (v63).

### M5 2b's reviewer agent (2026-11-14, in T19)

- **The review**: a fresh, read-only agent over 2b's code (T14 #904, T16 #907, T17 #913, T18
  #916 and T19's commits; about 3 600 lines in `h3-game`'s system commands, `h3-protocol` and
  `h3-server`), against `docs/06-security.md`'s new bullet and "Not covered yet", the 2b review
  list, the lane's `TRAPS.md`; no major finding, four minor, two nits, each confirmed against the
  code by the agent of T19. Found sound: a seat's system command always rejected and none legal
  for any actor, the system's commands never counted; no client message carries a time, `elapse`
  on the host's monotonic clock before every call; `Elapsed` journaled before the command entry
  after the engine accepted, at a timer's end, before a pause and at a stop; the restore's
  counting the live one's, downtime never counted, no system step taken twice; `drive` called on
  every path that can make a step due, the deadline at least 1 ms ahead and at most 15 s, the
  arithmetic saturating and the wire's 32 bits capped; the bounds before the engine, a resend
  never counted, a reopen counting again; no file I/O under the registry's lock, entries drained
  before delivery, `timeout_at` inside `block_on`; `GameClock` the viewer's own timers, its own
  battle's clocks and `waits` only.
- **Minor, fixed in T19**: (1) the hold's rejection `WaitingForLevelUp { player }` named whose
  level-up holds the game, which any seat could probe at any moment (the hold is checked before
  every other check), against SRV-Q31; (2) the join that starts a game of connections told the
  clock before `started`, so every player last heard a stopped turn timer until the next reading
  (up to 15 s); (4) the lobby showed an offer's clock now while a restored game runs on its
  journal's. **Nits, fixed**: a seat whose side ran out was still sent its battle commands; the
  chess clocks run against a player's garrison without a hero too (the texts said heroes).
- **Minor, left** (SRV-Q34 (b): documented now, 2c's first task): (3) a battle both of whose sides
  the system plays (a side timed out or past its bound against a monster, or both sides of a
  battle between players) has no end the server can force: the engine has no round limit;
  in-process the timed-out sides Defend and `drive` never returns; on the server only if the fair
  computer never ends it (unproven), the game's thread then playing on without returning, its
  entries growing in memory. T16's review-list item "without a computer (in-process) a timed-out
  side Defends" goes with it.
- **The checkpoint** (SRV-Q34, the user, 2026-11-14, the agent's recommendations): (a) findings
  1, 2, 4 and the nits fixed in T19 (protocol v63); (b) finding 3 documented, built first in 2c (a
  battle of two system sides ends by a rule the user picks then, `drive` bounded); (c) the review
  list accepted as built, but the in-process Defend item, which (b) takes; (d) 2c refined in a new
  session. **2b closed.**

### M5 2c's refinement (2026-11-14, SRV-Q35)

Baseline: `master` 161b565 (#919, T19; CI green on it; the VM restarted during the setup's
baseline, so CI's run stands for it). No original data. Branch `claude/sweet-gauss-ngra43`.
Three questions to the user: how a battle both of whose sides the system plays ends (VCMI's
server has no stalemate rule either: `BattleFlowProcessor`, `BattleProcessor`,
`BattleResultProcessor`, `BattleActionProcessor` read 2026-11-14, and the engine has none), what a
whole game's spectator sees, and the session's cut. **User:** the whole game void past a bound
on the system's commands in one battle (not the agent's recommendation, the attacker's forced
retreat at a round bound); an all-seeing spectator by the host's choice (not the
recommendation, ADR-0017's public facts only); refine, then build T20. 2c's tasks T20 to T24 in
the epic's "M5 part 2" (the all-seeing spectator cut into its design with the ADR amendments,
T21a, then the engine's full views, T21b, then the hosting, T22).

### M5 T20 — a battle both of whose sides the system plays made to end (2026-11-14)

The task (SRV-Q35; 2b's reviewer's finding 3, T16's in-process Defend): a battle both of whose
sides the system plays (a side past its clock or its bound against a monster, or both sides of a
battle between players) has no end the host can force; in-process Defend against Defend never
ended and `drive` never returned. Same session and branch as the refinement. Kept whole.

- **The session** (`session::game::bounds`): `CommandBounds::system_per_battle`, the system
  actor's accepted battle commands in one battle (an unowned side's `GameCommand::Battle`, a
  player's side's `SystemCommand::Battle`), keyed by the battle (`BattleKey::open`), counted
  afresh in each battle and dropped once no player holds it (every battle has a player's side).
  Reaching the bound with the battle still open makes the game **void** (`Counts::void`, latched;
  `GameSession::void`): `live()` is false, so nothing more is applied (`NotStarted`, a seat's and
  the system's alike), driven or timed (`deadline` none). The count follows from the journal's
  commands (`execute`), so a restore re-runs it: a journal ending at the voiding command restores
  void, one cut before it voids at its next step; nothing new is journaled. `Counted` now carries
  its player (`Map(player)`, `Battle(player, key)`, `System(key)`); `spent()` gives the three.
- **`drive` bounded** (*provisional*): at most `DRIVE_STEPS` (64, about three rounds of a full
  battle) steps per call; stopped there with a step due, `more` makes `deadline` the last
  reading, so a game of connections' thread wakes at once and handles its messages and writes its
  journal between the chunks (a stalled battle's thousands of steps no longer in one call); the
  cap is checked before the computer is asked, so a stop costs no choice (at most one empty wake).
- **The default, measured**: the system's commands in one battle are at most 505 on the golden
  replays (`tests/game_session.rs`) and 295 on the XL fixtures' random play
  (`tests/game_bounds.rs`); `DEFAULT` 10 000, a hosted battle's `commands_per_game`, about twenty
  times the most and above a seat's bound with the computer's answers to it (which count): two
  sides the system plays still have about two thousand commands to end their battle. Both suites
  assert the count was taken.
- **The wire** (protocol v65, after the town lane's E09 T28a took v64 and `master` was merged in): no new message; `Goodbye { CommandLimit }` now also says a whole
  game is void (a battle the server played past its bound), `GameReject::NotStarted` also a void
  game's rejection.
- **`h3-server`:** `[limits] system_commands_per_battle` (10 000, in 1..=1 000 000;
  `Limits::commands()`); the whole game's thread voids a void session after an event's frames are
  delivered, and at its start (a restore whose journal ends there, or the computer's first steps):
  `game::too_long`, now shared with the battle's `commands_per_game` and given its log line's
  reason (`whole::STALLED`): `Goodbye { CommandLimit }` to every connection, the journal to
  `<data>/void/`, the game out of the lobby.
- **Tests:** `tests/game_limits.rs` (`h3-protocol`): the towns replay's battle between players
  in-process under bounds of 1 and a system bound of 200: each side's one command, then Defend
  against Defend by the system, each call taking at most 64 steps with the deadline at the last
  reading, the game void at exactly 200 in three more readings with the battle open, a seat's and
  a system command refused `NotStarted`, nothing timed after, the 200 journaled; a restore of the
  journal void, one cut before its last command voiding at its first reading to the same state.
  `h3-server`'s `tests/whole.rs`: the golden monster replay's battle under a system bound of 1:
  the computer's first answer voids the game, both clients hear `CommandLimit`, the game leaves
  the lobby, its journal (ending at the computer's command) in the void; put back, a restart voids
  it again. The config test: the field, its range, the default. `MONSTER_REPLAY`'s doc corrected
  (its 16th command opens the battle).
- **Docs:** the client lanes' inboxes told (v65). `docs/06-security.md` (a shared path) is T24's,
  as T19 was 2b's: its "Not covered yet" sentence on a battle both of whose sides the system plays
  becomes the bound and the void (and `drive`'s chunks).

### M5 T21a — the all-seeing spectator's design (2026-11-14, SRV-Q36)

Baseline: `master` 4dfc666 (#922, T20; CI green on it). No original data. Branch
`claude/festive-albattani-mdvj1a`. Before asking, the agent read what a merged full view would
cost: the engine's events are shaped as players see them (`HeroStepped`'s ends filtered by
viewer, `MonsterChanged` a count's word told only when the word changes, a town's and a map
garrison's view told to each of its viewers at that viewer's level, a team's marks emitted only
when a team gains one), so a full view's fold would need a full projection in every context and
the engine's told copies at the full level, the fold gate's kind of work in three lanes' crates.
**The user (SRV-Q36):** each player's view (not the merged full view the agent recommended, nor
the whole state); the creator's flag before the start, closed by default, the lobby showing it;
a ranked game never; live, no delay. T21b dropped; T22 cut into T22a (`h3-protocol`) and T22b
(`h3-server`); T21a's amendments and T22a in one pull request labelled `cross-lane` (the user:
one branch). Amended: ADR-0017 point 2 (no spectator viewer; the host shows every player's
view), ADR-0018 point 7 (the spectator's messages; replaces "a spectator once
`h3_game::Viewer` has one"), `docs/06-security.md` "Hosted games" (the whole game's spectator,
and T20's bound and void in "Not covered yet", which T20 had left to T24).

### M5 T22a — spectators in the whole game's session (2026-11-14, protocol v66)

Same session and branch as T21a; T22 cut into T22a (`h3-protocol`) and T22b (`h3-server`) by the
user (SRV-Q36). Kept whole.

- **The wire** (v66): `ClientMessage::GameWatch { game }`; `ServerMessage::GameWatching { game,
  manifest }` (its answer) and `GameWatched { n, player, message: Box<ServerMessage> }` (a
  player's message as its seat got it, `n` the spectator's own); `CreateMapGame`'s
  `spectators: Option<bool>` (`serde(default)`: left out, closed); `MapGameInfo::spectators`;
  the session's `GameReject::NotHost` and `AlreadyStarted` (`SetSpectators`). A battle's session
  refuses `GameWatch` `NoSuchGame`, as `GameJoin`.
- **The session** (`session::game`): `GameOptions::spectators` (`Spectators { limit, open }`,
  `NONE`); watchers (connection and number) beside the seats. `route` (now `&mut self`) gives
  every spectator each player's frame as its `GameWatched`, spliced from the frame's text
  (`watched`: the codec's JSON, serde's default form; no decode or clone, *provisional*), so
  every message any player is sent, its records' while its seat is empty too, reaches the
  spectators, and the players' frames are what they were (`turn` split into `legal`, which the
  watch's start reads too). `GameWatch` (`watch`): `NoSuchGame`, `AlreadyJoined` (a seat's
  connection or a watcher), `NoSpectators` in-process, closed or full; else `GameWatching`,
  then each player's `GameSnapshot`, `GameClock` (when there is one to tell) and `GameTurn`
  (running game, may act), numbered inside as the player's last message (*provisional*).
  `SetSpectators` (`set_spectators`): `NotSeated`, `NotHost` (checked first: a two-player game
  starts at its second seat), `AlreadyStarted`, else the setting changes (closing:
  `Goodbye { SpectatorsClosed }` to every watcher) and the host gets `SpectatorsSet`. A watcher
  takes no seat (`AlreadyJoined`), sends no command or query, fetches no record and pauses
  nothing (`NotSeated`: *provisional*, no record of a spectator's); `Leave`, a disconnect and the
  host's pause end its watch (`Goodbye { Paused }`). `GameEntry::Watchable` right before
  `Started` when the game starts open; the re-run takes the setting from it (a game that started
  closed restores closed whatever the options say). `watchable()`, `spectators()`, `watches()`
  for the host. Lobby: `create_map(origin, (offer, player), spectators)`.
- **`h3-server`** (interim, T22b's to replace): `CreateMapGame`'s flag ignored, `GameWatch`
  refused `NoSpectators` in `net.rs`, `Spectators::NONE` in `whole::Prepared`, the listing's
  `spectators` from the session (false); the journal's `Watchable {}` line both ways (additive:
  `GAME_JOURNAL_FORMAT_VERSION` stays 1).
- **Tests** (`tests/game_watch.rs`): `towns-s173-d21` hosted for connections and watched from
  before the first join: every player's connection hears its in-process twin's frames byte for
  byte, the spectator every frame of every player's in order, numbered on, each splice serde's
  own text, `Watchable` before `Started`, the reopened game watchable; a late watcher of the duel
  (each player's snapshot at its last number, the acting one's turn), its watch going on with
  the players' frames; the setting and its refusals (closed by default on a server taking two,
  in-process, another game, the host's open and close, the limit, `AlreadyJoined` both ways,
  `NotSeated`, `Leave`, `NotHost`, `AlreadyStarted`, a disconnect, the pause; a game started
  closed restores closed); a timed game's watch with the clock; the splice against the typed
  message. The wire's lists (`GameWatch`, `GameWatched`, the two rejections, the field's
  default).

### M5 T22b — spectators hosted (2026-11-14, protocol stays v66)

Baseline: `master` 4be4d94 (#927, T21a and T22a). No original data. Kept whole (half of T22, the
user's cut in SRV-Q36).

- **The creator's flag** (`net.rs`): `CreateMapGame`'s `spectators` (left out: closed, SRV-Q36)
  into `registry::create_map` (`(offer, player, watchable)`): the lobby lists it taking them if
  the server takes any (`[limits] spectators_per_game` > 0, as a battle's `create`), and
  `whole::Prepared::new` (`(origin, watchable)`) gives the session `Spectators { limit:
  spectators_per_game, open: watchable }`. A restored game (`Prepared::restored`) takes the
  hosting's limit and `open: false`: the session takes the setting the game started with from
  its journal (`GameEntry::Watchable`).
- **The listing:** `Lobby::update_map` takes `(phase, open, spectators)`; the whole game's thread
  reports `GameSession::takes_spectators()` (new, as a battle's `Session::takes_spectators`:
  open, the host takes any, not paused; a full game is still listed taking them) with its phase
  and open seats, so the host's `SetSpectators` reaches the lobby at once; a restore lists it
  so; `Registry::pause_map` lists a paused one as taking none.
- **The watch** (`net.rs`, `registry::watch_map`): a `GameWatch` of another game than the bound
  one binds to a running game's thread as a join does (`bound` counted), the watch its opening's
  message; the session decides (closed, full: `NoSpectators`; a battle's session: `NoSuchGame`),
  and a refused watch leaves the game by the frame's `left` mark. A paused whole game is refused
  `NoSpectators` (no thread; a spectator resumes nothing, as a paused battle refuses one), an
  unknown game or a paused battle `NoSuchGame`. A watch of the bound game is the session's
  (`AlreadyJoined`). In the game's thread a connection is in the game if it holds a seat or
  watches (`whole::in_game`, for the `left` and `held` marks): the whole game's `holds` is
  seats only, unlike a battle's. Its disconnect, the host's pause (`Goodbye { Paused }`), a
  void (`CommandLimit`), an abandoned game and the server's stop (`Shutdown`) reach it as the
  seats' connections, through `conns`.
- **No protocol step:** the wire and its meaning are v66's (T22a); the server now hosts what
  v66 defined. The client lanes' inbox lines from T22a say so.
- **Tests** (`tests/watch.rs`): a game opened at its creation, listed so, watched before its
  second seat is taken (each player's snapshot, numbered from 1, no turn): every message either
  seat's connection gets from the second join and from a command is the spectator's
  `GameWatched` of that player, the same in the same order (query answers and the spectator's
  own unseated query as barriers), numbered on; the stop's `Shutdown` to all three; the journal's
  `Watchable` before `Started`; restored, listed running and taking them, a new spectator's
  watch numbered from 1 with the second player's turn, a re-taken seat's messages its too. The
  setting on a server taking one: closed by default (listed so, refused), the host's open
  (listed, one watches, a second refused), close (`SpectatorsClosed`, listed closed) and
  re-open, a disconnect freeing the place, the start (listed taking them), a watcher's join
  and a seat's watch `AlreadyJoined`, `NotHost`, `AlreadyStarted`, an unknown game and a
  battle `NoSuchGame`, the host's pause (`Paused` to the spectator, listed taking none, then
  refused `NoSpectators`). A server taking none lists an opened game as taking none and refuses
  its watch; an abandoned game's spectator hears `Abandoned`. T20's void test: the game created
  open, a spectator after the restart hears `CommandLimit`. In `h3-protocol`:
  `takes_spectators` (closed, open, paused, a limit of 0) and the lobby's flag.

### M5 T23 — long journals measured (2026-11-14, SRV-Q37)

Baseline: `master` 0872fc6 (#928, T22b; the setup's full local verify green on it). No original
data. Kept whole.

- **The measurement** (`h3_server::measure`, the binary `h3-server-journals`, kept in the repo):
  a whole game on a map offer loaded as a server's `[[map]]` (`whole::MapOffer::load`: the three
  packs, the faithful profile, every seat a player's), played for N days by the plain random
  agent (`Replay::record_random`) or a busy one that makes each of a seat's turns up to
  `--per-turn` map commands with free tactics switches (GAM-MAN-001; 1 000 is a seat's bound,
  `[limits] commands_per_turn`); its journal for the commands up to the end of each mark's day
  written through `journal::whole` as a game of connections journals it (every seat `Taken` by a
  token in player order, `Started`, each seat's `Numbered` commands and the system's `Command`s,
  a checkpoint every `checkpoint_every`; untimed, no `Elapsed`), then read
  (`journal::whole::read`), re-run (`GameSession::reopen`, as `whole::Prepared::resume`) and the
  replay up to the day verified (`Replay::verify`), each timed; the engine's re-run alone
  (`apply`) and the state's heap at each day's end; the heap through the binary's counting
  allocator (`Meter`): the reading's peak and what it holds, the re-run's peak beyond it, the
  restored session's and its copy of the commands (`GameJournal::commands`, cloned and counted).
- **The numbers** (`E16-design.md` §15): a year on `e08-economy-144` and `e08-xl-144`, two seats:
  6 595 to 29 233 commands for the plain agent and 40 a turn (0.35 to 1.58 MiB of journal, read
  in 3 to 10 ms, re-run in 44 to 69 ms, restored sessions of 2.5 to 5.6 MiB), 585 073 at the bound
  on the XL map (31.8 MiB, 0.17 s, 0.75 s, 114 MiB). Found: the checkpoints' hashes (about 25 µs
  each on these maps) are 80 % of a re-run at the bound; a restored session keeps the re-run's
  drained entries' capacity for its life (`GameSession::rerun`), beside the copy (56 B each); a
  paused game is re-run at the start and again at its resuming join; whole games fill the
  lobby's `[limits] games` for ever before E10, so a restart's serial re-run of 16 flooded
  eight-seat games takes about a minute.
- **The case for state saves** written (§15): not for the server now (their cost is a versioned
  state serialization across five crates of three lanes; a year's restore is under a second at
  the bound with two seats); they pay for single games whose re-run reaches seconds, or a
  player's own save and load (ADR-0004 point 9, the adventure lane's).
- **The user (SRV-Q37):** remedies (a) the re-run's entries released, (b) no copy of a game of
  connections' commands, (c) a whole game's own checkpoint interval (250) now, as T23b before
  T24 (the agent's recommendation); (d) a streaming restore, (e) a lazy or parallel restart and
  (g) state saves documented for later in T24; no (f), a total bound.

### M5 T23b — the long journals' remedies (2026-11-14, SRV-Q37)

Baseline: T23's commit (e692a71 on `master` 0872fc6). No original data. No wire or format change
(the protocol stays v66, `GAME_JOURNAL_FORMAT_VERSION` 1).

- **(a) The re-run's entries released** (`GameSession::rerun`): after the comparison with the
  journal it drains its own entries and `shrink_to_fit`s the vector, which kept the whole
  journal's room for the game's life (56 B an entry, up to twice with the spare capacity).
- **(b) No copy of a game of connections' commands:** `GameJournal::commands` is an `Option`,
  `Some` for the in-process host (`start`, `restore`: its tests compare it with a replay's),
  `None` from `GameSession::new` on (`reopen` too); `GameJournal::accepted` counts the accepted
  commands, the checkpoints' cadence. The tests that held a game of connections' journal equal to
  its in-process twin's (`game_seats.rs`, `game_computer.rs`) compare it through
  `game_seats::same_journal`: the same but for the commands, and the twin's commands those of the
  game of connections' journaled entries, in order.
- **(c) A whole game's own checkpoint interval:** `[server] whole_checkpoint_every` (250,
  *provisional*; the battles' `checkpoint_every` stays 25) for a new whole game
  (`whole::Prepared::new`); a restored one keeps its journal's (its first line's replay), so a
  journal written before restores as written. The tests' servers set it to their battles' 10;
  `tests/whole.rs` checks a journal's interval is the server's whole-game one, and the
  configuration's default.
- **Measured again** (`h3-server-journals`, its default interval now the server's): the XL year
  at the bound re-run in 0.16 s (0.75 before), verified in 0.09 s, its restored session 2.1 MiB
  (114.3), the re-run's peak beyond the read journal 57.5 MiB (115.4); the plain agent's years
  re-run in 0.03 to 0.06 s, sessions of 1.6 to 2.0 MiB (`E16-design.md` §15, "After T23b").

### M5 T24 — 2c's closure (2026-11-14)

Baseline: `master` 6b3087d (#931, T23 and T23b; CI green on it, the setup's run verified the same
code). No original data. Branch `claude/adoring-fermi-l0mvur`. The user's session: "clear out the
server lane's queue"; the inbox's waiting notes as the user chose (below).

- **The end-to-end test** (`tests/clock.rs`, beside T19's 2b closure;
  `a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`): the duel map
  timed at three seconds a turn, opened to spectators by its creator, the server's commands in one
  battle bounded at 4 (`SYSTEM_BOUND`: above the monster's answers while its fighter plays, below
  what a battle both of whose sides the server plays takes). A spectator watches from the first
  player's first turn (its clock running); the golden replay's opening to the second player's
  end of its fifth day; the stop: the spectator told each player's last clock as its seat was, and
  `Shutdown`. Restarted: listed running, watched again and numbered afresh, the first player's
  turn on from at most what it had; both seats re-taken, their last numbers the replay's. The
  first player sends nothing: its turn runs out and the system ends it; the second moves onto the
  wandering monster and gives its first battle command, then nothing: its turn runs out in the
  battle (the spectator sees its clock at 0), the computer plays its side too and past the bound
  the game is void, `CommandLimit` to both seats and the spectator (numbered on), the lobby no
  longer listing it. The void journal: the system's end of the first player's turn, the fighter's
  command 16 its last, the time counted before the computer's first command for its side, a system
  command last. Six runs, 9.2 to 9.6 s each. The helpers it borrows from `watch.rs` and
  `whole.rs` are `pub(super)` now.
- **`docs/06-security.md`** (`cross-lane`, as T21a's lines): the whole game's spectator "hosted
  since T22b" with the hosting's own lines (a watch binds as a join and counts against the
  connection bounds, at most `spectators_per_game` (8) a game; no seat while it watches, a query
  or command `NotSeated`; every player's stream under the same outbound queue; a paused game takes
  none; the host's pause, a void, an abandoned game and the stop end a watch as the seats' play);
  "Not covered yet" gets the long journals as measured and remedied (the restart's re-run before
  listening, each journal read whole, no total on disk; §15's (d), (e), (g) later, (f) ruled out by
  SRV-Q30) in place of "are 2c's".
- **The inbox** (the user's choice at the session's start): the notes that wait until something
  shows in practice moved verbatim into the epic's "Later" (six: a scenario's battlefield
  obstacles, another protocol version's card, a ranked game over whose result did not write, a
  rate for automated clients, the player log's lock, a rename shown in a running game); the signed
  results' note archived (already in "Later"); the map client lane's whole-game order (2026-10-31)
  archived as done in M5 part 1; the replay counts kept exact (the adding lane sets them).
- **The inbox's reviews** (a read-only agent over the eleven merges of other lanes in our crates,
  v52 to v67; no leak, no new object index, no trusted payload): the fold gate lacked parts for
  two observation fields (checked only at steps where every other part agreed), so
  `tests/game_fold.rs` gains "kind marks", "garrison heroes in sight" and "garrison heroes", none
  stubbed (they agree over the 86 replays); four stale comments fixed (the map garrison parts',
  the exchange's in `fold.rs`, `lib.rs`' v59 line, `Adventure`'s doc); `GarrisonEntered` named to
  every viewer of the entrance a question in the town lane's inbox. Each note archived with its
  verdict.

### M5 2c's reviewer agent (2026-11-15, in T24)

- **The review**: a fresh, read-only agent over 2c's code (T20 #922, T21a and T22a #927, T22b
  #928, T23 and T23b #931 and T24's commits; about 2 700 lines in `h3-protocol` and `h3-server`),
  against `docs/06-security.md`'s whole game bullets and "Not covered yet", the 2c review list,
  SRV-Q35, SRV-Q36 and the lane's `TRAPS.md`: two major, three minor findings, two nits, each
  confirmed against the code. Found sound: nothing a spectator gets that no player is sent (a
  token, an answer, a record go to their connection only), its command, query, record and pause
  `NotSeated`, no seat while it watches; `spectators_per_game`, a paused game, a battle refused;
  the void counted as the review list says, journaled, moved to `void/` before the lobby lets
  it go, again at a restart; the 64 steps starve no message; T23b's restore (no copy, the
  journal's interval); spectators change neither the players' frames nor the journal; frames
  through `Outbox`, `held` and `left` by `in_game`.
- **Major, fixed** (SRV-Q38): (1) the consent: on a map of three or more players a seat taken
  while the game was closed was watched after the host opened it, told nothing (`SpectatorsSet`
  to the host alone, no flag in `GameJoined`), and on any map a join could race the host's open.
  The user chose (b) (not the recommendation (a), opening only at the creation): protocol **v68**,
  `GameJoined`'s `spectators` (`GameSession::may_be_watched`) and `GameSpectators { n, open }` to
  every other player at the host's change, numbered and recorded (a player not seated yet learns
  it by its join); ADR-0018 point 7 amended. Tests: `tests/game_watch.rs` (each join's flag, the
  other player's record holding each change), `tests/wire.rs`, `tests/game_manifest.rs`'s serde
  form, `h3-server`'s `tests/watch.rs` (the second seat's join). (2) An anonymous connection
  could watch on a server that requires logins (`GameWatch` passed the gate): it needs a login now,
  as a battle's spectator's `Join` (`tests/connection.rs`).
- **Minor, fixed:** (3) a restore under a lowered `system_commands_per_battle` voided a game over a
  battle long over (the flag accumulated): decided afresh at each command now (`bounds.rs`;
  `tests/game_limits.rs`' `a_restore_under_a_lowered_bound_voids_only_a_battle_still_open`, which
  fails with the old flag); (4) a game voided inside the host's step before a message or a tick
  could still be paused (the host's `Pause`, the sweep's `suspend`), its players told `Paused` and
  never `CommandLimit`: a void game's pause is `NotStarted`, as its commands, and `suspend` takes
  none (`a_void_game_of_connections_pauses_no_more`). **Minor, documented:** (5) a spectator's
  queue is a connection's: the watch's start or one `drive` of a many-seat game can exceed it and
  drop the spectator every time ("Not covered yet"). **Nits, fixed:** (6) the T24 test counts the
  server's commands in the stalled battle (exactly the bound) and says "last clock"; (7) the bound
  is reached, not passed (`docs/06-security.md`, `config.rs`, `TRAPS.md`).
- **The checkpoint** (SRV-Q38, the user, 2026-11-15): the consent as (b); the other findings the
  lane's; **M5 stays open until the user has looked at the fixes**; nothing new planned for the
  lane after it (the six inbox notes wait for their triggers). The user merged #938 and then
  closed it (2026-11-15): **2c closed, and with it M5 and E16's milestones**; the epic's "M5 part
  2" moved to `E16-archive.md` ("M5 part 2c", "Review list for the M5 2c checkpoint"), BACKLOG's
  status in a `shared/` pull request.

### M7 T1 — the inbox's triage (2026-12-04, protocol v102)

- **The inbox.** 83 notes since #938 (2026-11-15): other lanes' `cross-lane` changes in the
  lane's paths (protocol v69 to v101: E08's spells and decisions, E09's increments 4 to 7, E10's
  teams, ends and conditions, BAT-Q65, CLT G1), hash and golden-count notices, planning notes
  their tasks built, three reports of one flaky test, and work waiting for a trigger. The user
  chose the next block (SRV-Q39: a game's end and its leaving seats, refined as M7) and settled
  the random-map form (SRV-Q40). 63 notes archived verbatim (`QUEUE-ARCHIVE.md`, 2026-12-04);
  20 stay, each waiting for the user's answer to an MCL question, the adventure lane's engine
  side, E21, or a milestone of the client lanes' requests.
- **The review** (one reviewer agent over the non-test diff of both crates since c30403d9f:
  leaks, the fold, bounds on what a client sends, doc drift). **Leaks: none** (the engine
  projects every new event; `scored` gives each viewer its own score). **Major, fixed:** (1) an
  answer was never counted against the turn's bound, but since v75 to v77 a market's, an Altar's
  and a Hill Fort's answers keep their window open (as a hire dialog's and a University's
  purchases), so a seat could journal without bound (a transfer of one gold at a time): such
  answers now count as the turn's map commands and are refused `TurnLimit` past it, leaving the
  window never (`session::game::bounds::keeps_open`, *provisional*: the set of answers;
  `tests/game_limits.rs`' `a_windows_answers_count_as_the_turns_but_leaving_it_never` on
  `trades-market-s1`; **protocol v102**, a refusal's new meaning). **Minor, fixed:** (2) the fold's
  `GameOver` dropped an open meeting without its ally hero's details (`forget_met`, shared with
  `close_decision`; the meeting fold test). **Minor, documented:** (3) after a game that ended at
  the viewer's turn's end the fold's `days_without_town` is one lower than the snapshot's (the
  engine counts down after the check, not when it ends the game; the fold gate meets none, the
  value unread once the game is over: the fold's comment). **Docs, fixed:** (4) to (11) three
  doc comments spliced onto the wrong function (`see_freed`, `market_seen`, `army_to_wire`), and
  stale versions or meanings (`GuildRanking`, `MeetingPart`, the market's recipients and
  `Recipient`, `HandOver`'s and `NotHuman`'s v94, the hero list's v81). **Outside the four
  checks, fixed:** `h3-server record` built the setup from the import and the difficulty alone,
  never the replay's players' choices (`Replay::setup`), so a replay whose choices differ from
  the import's was refused as not its re-run.
- **The flaky clock test** (`tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`,
  three reports, 2026-11-15 to -12-01): a connection's task selects at random among its wakes, so
  at a shutdown it could take the stop over a frame its game had already queued and send the
  goodbye first: the seat's or the spectator's last clock was lost. The stop now sends the queued
  frames before its goodbye (`FromGame::try_recv`; a queued frame that closes ends it in the
  goodbye's place). A trap in `TRAPS.md`. The race left: a game thread descheduled between its
  frames to two connections while the test's client reads the first and stops the server.
- **Smaller:** `CastFailure::Target`'s comment (E08 T145's audit); the record reader's duty
  (E24 M5 T2c) into `TRAPS.md`. **Decided** (*provisional*, M7's review list): the read-only
  flag of an ally's dwelling (E10 T3b1) stays off the wire, a client reads the object's owner
  and the players' teams.

### M7 T2 — a hosted whole game's end (2026-12-04, protocol v103)

The user: all of T2 in one go (not split at the restart's edge); after the end the seats and
spectators stay bound as a battle's (not a goodbye at once: the queue's "told and unbound"
replaced; they are told by the `GameOver` event among the ending command's events).
- **The session** (`h3_protocol::session::game`, its module's "The end"). `GameSession::over`
  is the engine's `is_over` (GAM-END-007); `phase()` is `Over` once over (started first: a
  waiting game is never over). The timers stop and the system acts no more once over
  (`timed()`: `live()` and not over, in `drive`, `elapse`, `deadline` and `tell_clocks`; a
  defeated or winning player stays `acting` in the engine, so its turn's timer ran on and
  journaled `Elapsed` after the end before). A seat's `Pause` after the end is refused
  `GameOver` (the engine's code, as its commands; the sweep's `suspend` never pauses it: its
  phase is not `Running`). `publish_replay` and `withhold_replay` as a battle's (the private
  `Published` shared with `session.rs`); a seat's `FetchReplay` is answered `Replay` (its
  last number, no number of its own, as `Record`), `NotOver` before the end or before the host's
  verdict, `Unverified` once withheld, each a numbered rejection of the seat's; a connection
  without a seat `NotSeated`, unnumbered. **Protocol v103**: `GameReject::{NotOver, Unverified}`,
  `Phase::Over` for a whole game, `FetchReplay` answered, the pause's refusal, the stopped
  clocks. Tests: `tests/game_end.rs` (a duel of connections whose players start without a town,
  ended at day 8; its clocks, its refusals, the replay's three answers),
  `game_seats`' out-of-place test (`FetchReplay` before the end, `ProposePause` the ignored
  one), the rejections' lists in `game_command.rs`.
- **The server** (`whole/end.rs`, new; `whole.rs`). After each event's entries are durable, an
  ended game's thread finishes it before the event's frames are sent, as a battle's
  `game::finish`: the ruleset in memory must still hash to its parts' content hashes (core,
  battle, adventure, towns); the journal is read back from disk, its commands (the host's with
  their actors, a seat's as its player's) and checkpoints filled into the start line's replay,
  the players' choices set (`PlayerChoices::of` the offer's setup: every seat human, so the
  file verifies against its map's import alone, as `h3 adventure verify` verifies it), the
  final day and hash the live game's; `Replay::verify` re-runs it against the offer's map and
  setup. Verified: written as the CLI's file (`replay_to_toml`) to the archive (listed if its
  creator let spectators watch and every seated account lets it be, as a battle's), the
  journal removed, `Registry::archived`; the text published to the seats. A replay that does
  not write keeps the journal (the next start finishes the game again) and is still published.
  Not verified: the journal to `<data>/void/`, the replay as played beside it (its diagnosis in
  its first line), the log line naming a hash mismatch's step, never its hashes; withheld. The
  thread's journal is an `Option`, `None` once finished (an ended game makes no entry; `append`
  drops any). The lobby hears `Phase::Over`; the game leaves the lobby and its thread ends once
  no connection is bound (`Registry::close_if_idle`, as a battle's). A drain still does not
  wait for it, a stop shuts it down. **The restart's edge:** `resume` finishes a journal whose
  re-run ends over at once (archived or void) and does not list the game again (a stop or a
  crash between the ending command's journaling and the archive).
- **End-to-end** (`tests/whole_end.rs`): two clients play `goal-pickup-s1` on its map
  (`e10-goal-pickup-36`, the replay's seed, every seat human) to its `GameOver`: the journal
  gone and the replay archived before the end is told, the archived file verifying with
  `h3_files::adventure::verify_file` against the map alone, listed and fetched
  (`FetchArchived`) as each seat's `FetchReplay`, the lobby's `Over`, the refusals, the game
  gone once both left and not restored; a journal holding the ending command and nothing
  archived (the stop between the two), finished at the start, archived unlisted (closed to
  spectators), the game not listed, a seat's rejoin `NoSuchGame`; a journal whose seed changed
  on disk while the game ran: void, withheld (`Unverified`), its journal and the replay as
  played in `<data>/void/`.
- **Decided** (*provisional*, M7's review list): the archive's file name for a whole game
  (`<offer>-game<id>-<random>.toml`, as a battle's; `ReplayInfo` does not say whether a replay
  is a battle's or a whole game's: its offer id, or its file's header); the replay's map named
  by its file's name (a downloader brings the map); a seat's `FetchReplay` before the host's
  verdict answered `NotOver`; the void replay's name.

### M7 T3 — the leaving seat (2026-12-04, protocol v105)

The user: all of T3 in one go (a split at the grace was offered); the security doc's lines in
the same pull request, `cross-lane`.
- **The resign** (`h3_protocol::session::game`, `resign`). A seat's `ClientMessage::Resign { seq
  }` (v105) names no player: the session applies `SystemCommand::HandOver` of the seat's own
  player as the system actor's (through `apply` and `answer`, as a command: journaled as
  `GameEntry::Command(System, …)`, so a restore re-runs it), answers `GameAccepted` with that
  command, tells every player its events (`PlayerHandedOver`, and the end when it was the last
  human, GAM-END-005), drives, then releases the seat (`disconnected`) and closes the connection
  (`Goodbye { HandedOver }`, v105); `h3-server`'s thread then sees the connection out of the game
  (`in_game`) and lets it go, as after `Leave`. Refused as a command: `NotSeated` (unnumbered),
  `NotStarted` in a game that does not run, the engine's `GameOver`, `Defeated`; the seat kept. A
  battle's session and a connection in no game answer it `NotSeated` (`session.rs`, `net.rs`).
- **The grace** (`hand_over_after`, the host's setter, as `computer`: `GameOptions` gains no field,
  so the client lanes' builds are untouched). A seat's stretch away (`SeatState::away`, of it
  `pending` not journaled yet) counts on the host's clock in `elapse`'s steps (`advance`, beside
  the timers) while the game runs, a grace is set, another seat is held (`seated()`: somebody
  waits for it) and its player is a human still in the game (`in_play`: not handed over, not
  defeated). `next_end` (the elapse loop's and `deadline`'s) is the nearest of the timers' ends
  and the seats' graces left, so the thread wakes at a grace's end with nothing sent and an
  unlimited clock steps too (its `Elapsed` entries then advance no timer at a re-run). `flush`
  journals each seat's pending as `GameEntry::Absent(player, ms)` after the `Elapsed`; a seat
  taken again ends its stretch (`GameEntry::Back(player)` when it had one; what it counted and
  had not journaled is dropped with it). The re-run adds the `Absent`s and clears at `Back`, so
  a restore keeps the stretch (an in-process restore with either diverges, as `Taken`); after a
  restart no seat is held, so nothing counts until one is taken. `drive`'s steps: after the
  level-up hold's (which a handed-over owner's default answer ends: `computer_plays`), the
  hand-over of the first seat whose stretch reached the grace (`overdue`), then the others as
  before.
- **The handed-over colour** (`computer_plays`: a game of connections' player whose `human` is
  false; the in-process host, the map client's hot seat and the golden replays, plays its own):
  its seat is refused `Refused { HandedOver }` (v105) before its claim is checked; its battle side
  to act is the computer's (`drive`'s battle step), its decisions answered by default and its
  turn ended at once while it acts (the turn step), until E31; `legal` gives it no `GameTurn`
  (nor a spectator's watch). A battle started after the hand-over marks its side for the leave
  question (the engine's GAM-BAT-015, BAT-Q65 (b)), which the computer answers through `choices`
  (the ai lane's 2026-12-04 inbox note, reviewed and archived).
- **The server** (`config.rs`, `whole.rs`, `journal/whole.rs`, `whole/end.rs`): `[limits]
  whole_grace_ms` (300 000, *provisional*: a ranked battle's `grace_ms`; 0 never;
  `Limits::whole_grace`), the hosting's for a new and a restored game alike (as its bounds), set
  before the computer is handed over (so a journal cut between a stretch's end and its hand-over
  hands over at once). The journal's lines `Absent { player, ms }` and `Back { player }`, additive
  (format 1 still, as T16's `Elapsed`); `end.rs`' replay skips them.
- **Tests:** `h3-protocol`'s `tests/game_leave.rs` (a resign refused before the start and without
  a seat, accepted and told, the seat refused after, the colour's turns ended by the system to
  the end at day 8 with no `GameTurn` in its record, `GameOver` after the end; the last human's
  resign ending the game; a grace run out on the clock, one re-taken in time (`Back`), the exact
  entries; nothing counted with no seat held, the stretch kept through a reopen, the in-process
  divergence; `towns-visitor-s1`'s attack on a handed-over player's hero: its side asked the leave
  question and played by the computer to the battle's end), the wire's lists; `h3-server`'s
  `tests/whole_leave.rs` (a resign through a restart: the seat refused, the colour's turns ended,
  the journal's system commands; a grace that runs out after a restart, the stop having journaled
  the stretch; a seat re-taken after a restart before its grace, kept).
- **Decided** (*provisional*, M7's review list): the grace per stretch only (no total per game,
  as a ranked battle's has), counting only while another seat is held (a game nobody waits on
  pauses at the sweep instead; with the grace below `empty_game_ms` every seat away would
  otherwise be handed over and the game end); `whole_grace_ms`' default; the resign answered
  `GameAccepted` with the system's command (no message of its own); the connection closed after
  a resign, a resigned player watching on only as any spectator where the game takes them (no
  right to its ally's view); a handed-over seat refused before its token is checked (the
  hand-over is public); the hosting's grace for a restored game (not its journal's); the seats'
  stretches told to nobody (a client cannot show another player's grace yet).

### M7 T4 — E18's setup on the wire (2026-12-04, protocol v106)

The user: all of T4 in one go (a split at the wire was offered); the security doc's line and the
client workspace's five literals in the same pull request, `cross-lane`.
- **The configuration** (`config.rs`): `[[offer]]` gains `ranking` and `[offer.options]`, each
  replacing the scenario's when given (as `profile` does; `Offer::setup` on the scenario's
  `ruleset_setup()`); `[[map]]` gains `ranking` (none by default) and `[map.options]`
  (`MapOffer::setup`); its `packs` are the packs enabled, their order no ranking (as a
  scenario's). The options as a scenario writes them (`h3_pack_battle::OptionEntry`: a TOML bool,
  integer or string). A ladder's pool takes its scenarios' setups (no override; its one-ruleset
  check holds).
- **The compile** (ADR-0031 point 6): `game::Offer::load` through
  `h3_files::load_ruleset_setup`, `whole::MapOffer::load` through
  `h3_files::adventure::load_rules_setup`, `record::record_replay` on its header's setup (the
  load order as the ranking, the options, as `verify_file` does); a `CompileError` (an unknown
  option, one of a pack not enabled, a value out of range or of the wrong kind, a ranking naming
  a pack not enabled) refuses the offer and stops the start. A restored game's journal header
  is still checked against the offer's ruleset (`ReplayHeader::check`: its options and hashes),
  so an offer whose setup changed voids its running games as any other ruleset change.
- **The wire** (v106): `wire::GameOption { key, value: OptionValue }` (`Bool`, `Choice`,
  `Int(i32)`: an option's bounds are 32-bit); `options` (off their defaults, in key order:
  `Ruleset::options_differing`, the replay header's) in `Manifest`, `GameManifest`, the lobby's
  `Offer` and `MapOffer` and the card's `CardContent` (`map::options`); their `packs` were the
  load order already, so the ranking needs no field.
- **Clients** (`cross-lane`): h3-view's `game_record::manifest` copies the game's options into
  its battle's manifest; four test literals gain the field.
- **Tests:** `h3-protocol`'s `tests/session.rs` (options of each kind, one at its default, named
  in the manifest and the offer as the replay header names them; a ruleset at the defaults names
  none and hashes otherwise), `tests/wire.rs` (a value of each kind round-trips);
  `h3-server`'s `tests/options.rs` on a fresh packs directory (`synthetic` with options, `extra`
  of options alone): a battle against the bot on an option off its default, named in the lobby
  and the manifest, played to its end, its replay verified on its packs and refused on the
  packs without the option; the goal map on a ranking (`extra` before `ab`) and an option, the
  load order and the option in the lobby, the game ended, its archived replay verified and
  recorded; the refusals at the load and the start; the configuration's forms.
- **Decided** (*provisional*, M7's review list): the offer's ranking and options replace the
  scenario's whole (no merge per key); a `[[map]]`'s `packs` stay unordered beside a `ranking`
  (a scenario's form), not its ranking; the wire's integer 32-bit; the options in the card too
  (the card's rulesets are the battle offers' only, as since M6); a client chooses no options
  (an offer is the operator's; a client-chosen setup would be a protocol step with E28's lobby).

### M7 T5 — the closure (2026-12-04, protocol v107)

Baseline: `master` 0c6892a (#1411 merged; the setup's run verified its code by CI's fingerprint).
No original data. The user: the closure as the queue gives it.
- **The review** (a fresh, read-only agent over the non-test code of T1 to T4, #1389, #1395,
  #1408, #1411, against `docs/06-security.md`, the M7 decisions, SRV-Q39, SRV-Q40 and `TRAPS.md`):
  no major finding, four minor, four nits, each confirmed against the code. Found sound: no leak
  (`FetchReplay` a seat's only, `NotOver` until the host's verdict, which `finish` gives before the
  ending call's frames; the void file's diagnosis and the log's `why` never a hash; no stretch on
  any message; options only from the operator's compiled setup, none from a client); the resign's
  player the seat's (`seat_of`, the system's origin), its refusals in order without an entry or
  a number; `Elapsed` then `Absent` before a command's entry, live and in `rerun`; `append`
  before `finish` before `deliver` on every path, a game ended by the start's own steps finished
  at its first event; `next_end` and `deadline` with the graces, never 0; `keeps_open`
  exhaustive; every ruleset in `h3-server` compiled through its setup, a restore's header
  checked, the options in key order and off their defaults, the engine's bounds `i32`.
- **Minor, fixed:** (1) a whole game's replay, bounded by no total command count (SRV-Q30), passes
  the outbound queue's 2 MiB at about 72 000 commands (29 bytes a command): its `FetchReplay`
  was refused by the queue and the seat dropped `TooSlow`, every time. The user chose the
  recommendation: `game::Outbox::offer` queues a frame larger than its bound alone, into an empty
  queue (no wire change; a slow reader holds at most that frame; a join's snapshot still follows
  its `GameJoined`, so a large map's is not helped). Test: `game::tests::a_queue_counts_the_bytes_it_holds`.
  (2) An owner away its grace while its level-up held the game was never handed over (`due`
  returned at the hold before `overdue`): with `level_up_ms = 0` the game waited until it came
  back. The hold's step hands the owner over when its seat is overdue (`overdue_seat`; the engine
  takes the hold's owner's hand-over), then its default answer (`tests/game_leave.rs`'
  `an_owner_away_its_grace_while_its_level_up_holds_the_game_is_handed_over`). (3) A handed-over
  seat was refused `HandedOver` before its claim was checked, so any connection knowing the game
  could probe which colours left, also in a game closed to spectators: the claim first now, a
  stranger's `BadToken` or `SeatTaken` as at any seat (**protocol v107**, the refusal's new
  meaning; the resign test). (4) No `h3-server` test ended a game otherwise than by a seat's
  command: `tests/whole_leave.rs`' `the_last_humans_resign_ends_the_game_archived_before_it_is_told`.
- **Nits, fixed:** (5) `GoodbyeReason::HandedOver`'s doc (the connection closes; a new one may
  watch); (6) the resign's refusals name `WaitingForLevelUp` (`wire.rs`, `06-security.md`); (7) the
  module docs of `session::game` and `h3-server`'s `whole` describe T3; (8) the stop's flush of a
  game's queued frames bounded by one `LINGER` in all (`timeout_at`), not the idle timeout per
  frame, so a slow reader cannot outlast `SHUTDOWN_GRACE` (its doc corrected).
