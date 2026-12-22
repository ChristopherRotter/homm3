# E16 — Design note (working detail; not binding; pruned by the tasks that implement it)

Companion to `docs/epics/E16-server.md`, ADR-0018 (protocol and hosting; this note holds the
detail its trim left out), ADR-0019 (identity and ladders) and ADR-0021 (discovery). A sketch: each
M1–M6 task turns its section into code and docs and deletes it here.

## 1. A hosted battle, step by step

1. The operator starts `h3-server` with a configuration: bind address, packs directory, the
   scenario file (as `h3 run` takes it), profile, which seats are bots, the limits.
2. The server draws a 64-bit *game seed* and a separate *obstacle seed* from the OS, generates
   the obstacles from the obstacle seed and stores them in the setup as pieces, and creates the
   battle from the setup with the game seed. The obstacle seed is then forgotten. The journal
   is opened with the header, the seed and the setup (M2; in M1 the same data is kept in
   memory and written as the replay at the end).
3. A client opens a WebSocket and sends `Hello { protocol, client, name, nonce, address }`. A
   protocol mismatch gets `Goodbye { reason: Protocol }`. Otherwise `Welcome { protocol, server,
   id, challenge, key, signature }` (M3 T1, M6 T1).
4. The client sends `Join { game, seat: Attacker | Defender | Spectator, token }` and gets
   `Joined { game, seat, token, manifest }` (no token for a spectator) or `Refused { reason }`,
   then `Snapshot { n, observation }` with the projected observation for its viewer.
5. When both seats are taken (a bot counts), the game starts. The seat to act gets
   `YourTurn { n, legal, castable }` (the legal commands and the castable spells of its hero);
   it may ask `Query { seq, what: CastTargets { spell } | SecondTargets { spell, target } |
   CreatureCastTargets {} }` (the last for the active stack's own cast, wire 34).
6. The seat sends `Command { seq, command }`. The session core calls the engine's `apply` with
   the seat's side. Either `Rejected { seq, code }` (nothing changed) or, after the command is
   in the journal, `Accepted { seq, command }` (echoed, so the client can see what was applied)
   followed by `Events { n, events }` to every viewer, each list projected for its viewer, then
   the next `YourTurn`. A bot seat's turn is answered by the host's bot.
7. A client that drops reconnects with `Join { game, seat, token }` and receives a fresh
   `Snapshot`; it discards its own state. Spectators reconnect without a token.
8. `GameEnded { n, result }` to every viewer (a ranked game's once it verified, M4 T3b, then
   `Rating` to its seats). Participants may send `FetchReplay { seq }` and
   get the full replay (`Rejected { NotOver }` before the end); any viewer may send
   `FetchRecord { seq }` and get its own message log, the *record* (since M2 T5c its latest
   messages within `[limits] record_bytes`, the header naming the first one kept). The server
   finalizes the journal as the replay file (the CLI's TOML), public since M2 T5d (SRV-Q15): any
   client lists the archive (`ListReplays`) and downloads a replay (`FetchArchived`) without a
   game; a game closed to spectators is archived unlisted.

Sequence numbers: `n` counts the messages sent to *this* viewer; `seq` is the client's own
counter echoed in acknowledgements. Neither reveals anything about other viewers.

All eight steps are code since M1 T3: steps 3 to 8 in `h3-protocol` (`connection.rs`,
`session.rs`; the record's format there and in `wire.rs`), the host's parts (sockets, the OS
seeds and tokens, the replay file) in `h3-server` (`game.rs`, `net.rs`); the spectators of steps
4 and 7 since M2 T4 (the battle's spectator viewer; `E16-log.md`).

## 2. Message catalogue (M2–M4 additions)

The M1 messages, the manifest, the observation and the events are code since M1 T1
(`crates/h3-protocol/src/wire.rs`, in the same form: struct variants in serde's default
enum form). Since M2 T4b the observation carries every field of the engine's observation, or
the mapping names it as left out and why (`map/mod.rs`: a pattern per engine type, so a new
field fails the build until it is mapped). Later milestones add:

Client to server: M2: `ListGames { seq }` and `CreateGame { seq, offer, seat, spectators }`
(code since M2 T1: a game is created from one of the server's offers and its creator takes
`seat` in it at once; `spectators` since T4c, open when left out), `Pause { seq }` (code since
M2 T3; no `Resume`: a seat's `Join` with its token resumes), `SetSpectators { seq, open }` (code
since M2 T4c: the host's, until the game starts).
M3: `Login`, `Rekey`, `Rename`, `SetListed` (code since M3 T1). M4 (§11): `ListLadders`,
`Queue { seq, ladder, bots }`, `Dequeue`, `AcceptMatch`, `DeclineMatch` (code since M4 T2;
`bots` since T5b); `Leaderboard { ladder, season, page }`, `Standing { ladder }`,
`ProposePause { ms }`, `AnswerPause { accept }`.

Server to client: M2: `Games { seq, offers, games }` and `GameCreated { seq, game }` (code since
M2 T1; the refusals `NoSuchOffer` and `TooManyGames`), `PauseAsked { n, seat }` and
`Goodbye { Paused }` (code since M2 T3, instead of `Paused` and `Resumed`), `SpectatorsSet { n,
seq, open }`, `Goodbye { SpectatorsClosed }`, the reject codes `NotHost` and `AlreadyStarted`
and `GameInfo::spectators` (code since M2 T4c). No `StartGame`: a
game starts when every seat is held at once (M1 T2's rule). M3:
the welcome's challenge, `Account` (code since M3 T1). M4 (§11): `Ladders`, `Queued`,
`Dequeued`, `MatchFound { ladder, accept_ms, bot }`, `MatchCancelled`, `MatchReady { ladder,
game, seat }`, `Unqueued { reason }`, `GameInfo::ladder`, the refusals `NoSuchLadder`,
`AlreadyQueued`, `InRankedGame`, `NotQueued`, `NoMatch` (code since M4 T2; `bot` since T5b);
`LeaderboardPage`, `Rating`,
`PauseProposed`, a forfeit's result. M6 (§12): `Describe { seq }` → `Described { seq, card }`
(code since M6 T2); `ListPeers { seq, from }` → `Peers { seq, from, total, entries }` (code since
M6 T3); `Lists { seq }` → `ListsAre { seq, lists }` (code since M6 T5).

## 3. The client's content check (for the client lane, M2)

Compile the manifest's packs and profile locally if the client has them and compare the
ruleset hashes (`ruleset_hash`, the core's, and `battle_ruleset_hash`, the battle part's, since
R01's content split, protocol v21): both equal means local previews are safe; different or
absent means server queries only and a visible note. The server never reads anything from this
check.

**A whole game** (E16 M5 T4, `wire::game::GameManifest`, sent before its first observation from
T5 on): the same check over its four parts' hashes (`ruleset_hash`, `battle_ruleset_hash`,
`adventure_ruleset_hash`, `town_ruleset_hash`), and the map by its identity (`MapIdentity`: the
map file's content hash, `h3_sim::adventure::replay::map_content_hash`, and `h3_map`'s import
version, as an adventure replay names its map without the path): a client draws the map from
its own copy only when both are equal; the map never travels. The battle's key tables come with
the game's own (`GameKeyTables`: object types, resources, roads, rivers, and each faction's town
buildings by building index, empty for a faction without a town).

## 7. Journals: restore, pause, resume, upgrades (M2)

- **Content, write-ahead, restore at start** are code since M2 T2 (`h3-server/src/journal.rs`,
  `registry::restore`; `Session::restore` in `h3-protocol`; the record in `E16-log.md`): a journal
  per game in `<data>/games/`, its entries synced before the frames that depend on them, re-run
  at start one after another by game id (since M4's review items: finished, unrated ranked games
  are rated in that order), a journal that does not match or re-run moved to `<data>/void/`. A
  game that stops with its journal kept (it no longer writes, its thread panicked) keeps a match's
  players from another match on its ladder until the next start. A whole game's the same since M5 T9b (its
  journals in `<data>/whole/`, of their own format, re-run after the battles').
- **Pause and resume** are code since M2 T3 (the record in `E16-log.md`): unranked, the host's
  `Pause` pauses, a paused game is its journal, a seat's join with its token restores it (or as
  the seat's account, M3 T3). Since
  M2 T5a a running game whose seats all stay empty for `[limits] empty_game_ms` pauses, and a
  paused game nobody resumes within `paused_game_ms` is void; a whole game's alike since M5 T9b.
  Still to come: ranked, both players agree, within the ladder's limit (M4 T6, §11).
- **Upgrades.** A drain mode refuses new games and lets open ones finish; the operator then
  upgrades. Code since M2 T5a: a drain (`Refused { Draining }` for a
  creation, a waiting game ends, running and paused ones go on; a game whose full inbox missed
  the signal asks the registry after its next message) stops the server once none
  waits or runs, but for the running whole games: they end since M7 T2, but may last days, so
  since M5 T9b the drain does not wait for them, and they play on until they end or the stop;
  stopped, the connections hear `Goodbye { Shutdown }` and the journals stay for the next start.
  Since E22 M1 T2 a SIGINT (Ctrl-C) drains and any second signal stops at once, and a SIGTERM
  stops at once without a drain (`systemctl stop` and `docker stop` send one, and would kill a
  server that drains); until then the first of either drained. Games left open across an upgrade
  whose engine or content identity changed are void (the engine's compared since E22 M1 T2,
  `h3-server/src/engine.rs`); `h3-server check` says which before the upgrade. When state saves exist (ADR-0004 point 9, an adventure-lane topic for long games), a
  snapshot every M commands can shorten restores; the journal stays the source of truth.

## 8. Integrity: how a corrupted game is caught

Code since M2 T3 (`h3-server/src/game.rs`, `Session`'s shadow instance; the record in
`E16-log.md`): checkpoints in the journal; every finished game's journal read back and re-run
before its replay is published, a mismatch voiding it (the replay withheld, the journal and the
diagnosis kept); the ruleset hash recomputed from memory at the end; the shadow-instance option
(off by default), whose mismatch rebuilds both battles from the journal and goes on. Still to come:
results count only after the verification (M4), and a ladder may require the shadow instance.
Hardware faults remain the operator's to prevent (ECC memory); the checks make them visible, not
impossible. A player whose intent was altered before the journal would notice from `Accepted`'s
echo and the events; the server cannot catch that case itself.

## 9. Server configuration and data directory (sketch)

The configuration is code since M2 T1 (`crates/h3-server/src/config.rs`, the example
`server.example.toml`): `[server]` (`bind`, `data`, `checkpoint_every`), `[content]` (`packs`, the
packs directory: a scenario names its packs and profile), `[limits]` (M1's six and `games`,
`games_per_address`), one `[[offer]]` per game configuration (`id`, `scenario`, `profile`,
`bots`); the replay goes to `<data>/replays/<offer>-game<id>-<random>.toml`; `shadow_instance`
in `[server]` since M2 T3, `spectators_per_game` in `[limits]` since M2 T4, `empty_game_ms` and
`paused_game_ms` since M2 T5a, `messages_per_address`, `hello_timeout_ms` and `lobby_timeout_ms`
since M2 T5b, `outbound_bytes` and `record_bytes` since M2 T5c, `replays_kept` since M2 T5d,
`public_url` and `anonymous` in `[server]` and `failed_logins_per_address` in `[limits]` since M3
T2a, `commands_per_game` (a game reaching it without an end is void) since M3 T4a,
`trusted_proxies` in `[server]` (the operator's setup behind a TLS proxy:
`crates/h3-server/README.md`) since M3 T4b, `whole_checkpoint_every` in `[server]` (a whole
game's, §15) since M5 T23b. Still to come:

```
[[ladder]]    id = "arena"  name = "Arena"  scenarios = ["…"]  grace_ms = 300000  # M4, §11
```

The journals (`<data>/games/<game>.journal`, open games), the replays (`<data>/replays/`,
finished) and `<data>/void/` are code since M2 T2, `<data>/players.log` since M3 T2a, `<data>/lock`
(held by a running server and by the operator's `rebind`) since M3 T2b, `<data>/ladders/<id>.log`
since M4 T1 and `<data>/next-game` since M4 T3b (§11). Still to come:
`server-data/records/<game>/<viewer>.jsonl`, snapshots beside the logs. The log never
contains seeds, tokens, nonces or signatures.

## 10. Accounts (M3)

- **Names (the user, SRV-Q17).** The *login name* is permanent: 3–20 of `a–z 0–9 _ -`, typed in
  any case and lowercased by the client (the server takes no other case); it salts the
  derivation and is shown to its owner and the operator only. The *display name* is what other
  clients see: unique on its server (ignoring case), changeable (`Rename`), chosen at
  registration; 3–24 ASCII letters, digits, `_ - .` and single inner spaces (built in M3 T1,
  `h3_protocol::account`).
- **Derivation (client side).** `seed = argon2id(password, salt = "h3-account-v1:" + login,
  memory 64 MiB, 3 passes, 1 lane, 32 bytes)`, `keypair = ed25519_from_seed(seed)` (the salt is
  at least 17 bytes, Argon2 wants 8). The same login name and password give the same key on
  every device and every server. The client caches the key locally so the derivation runs once
  per device; the password is never stored. A test vector fixes the derivation for every client
  (M3 T2a; Argon2 version 0x13, the password and the salt as UTF-8, the seed as Ed25519's secret
  key): login `alice`, password `correct horse battery staple`, seed
  `a6d07dbd0bc53fa424145cbb87da7a85b49b8905044250b913940d4871c2ba69`, public key
  `b17dbb2796b53c1c636e9a5981d6424ac5ee096b89b47223567831f435a8af14` (computed with Python's
  `argon2-cffi` and PyNaCl; `h3-server`'s `client::Key::derive` matches it).
- **Login** (the wire and the hello gate built in M3 T1: `h3_protocol::account`,
  `connection`; checked since M3 T2a: `h3-server`'s `accounts`). `Welcome` carries the server's
  id (`[server] public_url`, what its clients dial, `ws://` or `wss://`; without one `ws://` and
  the address it listens on) and a challenge (32 random bytes from the host, one per
  connection). `Login { seq, login, key, signature, display }` (hex; `display` only to register)
  signs `account::login_message`: its purpose, the id, the challenge, the login name and the
  display name. Every account request is answered `Account { seq, display, listed }` or
  `Refused`. A client signs only if the id is the address it dialed, and the server checks the
  id it signed is its own, so a hostile server cannot relay a login. A new key with a free login
  name registers (its display name free); a known pair logs in; a known login name with another
  key is refused as a bad signature is (`BadLogin`), and so is an unknown one without a display
  name; a known pair that names a display name logs in, the name ignored (*provisional*). The
  `Authenticator` checks the signature, Ed25519 in strict mode (a small-order key or a
  non-canonical signature never holds). Failed logins count per address, beyond its connections'
  lifetimes: beyond `[limits] failed_logins_per_address` a minute (10), a login closes its
  connection `RateLimited`, as does any login from the address until the minute is over. The
  requests that may write the player log (a registration, a re-key, a rename, a preference)
  count per address too: beyond `[limits] account_changes_per_address` an hour (20), one closes
  its connection `RateLimited` (M3's review). Without
  a login a connection plays anonymously where `[server] anonymous` (default true)
  allows, with seat tokens as in M2; otherwise `Join` and `CreateGame` wait for the login.
- **Re-keying** (built in M3 T2b). After a password change the client keeps the old key until
  each server it knows has accepted `Rekey { seq, key, by_old, by_new }` at the next login: both
  keys sign `account::rekey_message` (the server's id, the connection's challenge, the login name,
  the new key); the server rebinds the account, and from then on only the new key logs in (its
  other connections, logged in with the old key, close `Goodbye { Rekeyed }`, since M3 T3). A
  re-key to the key it has changes nothing. A forgotten password is a lost account, unless the operator binds the login name to the key of the player's
  new password: `h3-server rebind <config.toml> <login> <public-key>` (*provisional*) while the
  server is stopped (`<data>/lock`: a running server holds it, and the command refuses), checked
  as an Ed25519 key, a `Rebound` line.
- **Renames and the preference** (M3 T2b). `Rename` takes a display name no other account has,
  ignoring case (one's own in another case is free; else `NameTaken`); `SetListed` sets
  `listed`. Each answered `Account`; a request that changes nothing writes no line. Either is
  refused (`BadLogin`) from a connection whose key the account re-keyed from meanwhile (since
  M4's review items: a rename on its way as a re-key elsewhere commits).
- **Privacy.** A public key and a login name are shown to their owner only (a fingerprint in the
  client); other clients see display names. Anonymous connections may never queue for a ladder.
- **Seats bound to accounts** (built in M3 T3). A connection opens a game with the account it is
  logged in as. A seat it takes the first time belongs to the account: any connection logged in
  as it re-takes the seat without a token (after a drop, to resume a paused game, after a
  restart), no token and no other account takes it (`SeatTaken`), and its `Joined` carries no
  token; a seat taken anonymously keeps its token. The journal's `Taken` line names the account
  (format 4). The lobby names the seats' accounts by display name (`GameInfo::seated`).
- **A replay's listing (the user, SRV-Q17; built in M3 T3).** An account's preference (`listed`,
  default true); a finished game is listed only if its host left it open to spectators and no
  seated account opted out when it ended, else archived unlisted.
- **The player log** (M3 T2a, T2b). `<data>/players.log`, JSON lines (`Registered { login, key,
  display }`, `Rekeyed { login, key }`, `Rebound { login, key }`, `Renamed { login, display }`,
  `Listed { login, listed }`), each checked against the accounts as they stand, owner-read-write,
  each synced before its answer, read back at start: a torn last line is dropped and cut, any
  other line that does not read or contradicts the lines before it stops the start (the error
  names the line, never its text). A line of its own, `Format { version, by }`, says the format of
  the lines after it and the build that wrote it (E22 M2 T3; the ladders' logs alike): first in a
  new log, appended to an older one; an older build stops at it. After a failed write nothing more
  is written and changes are refused; the accounts as they stand still log in. Snapshots once a
  start takes too long.

## 11. Ladders and matchmaking (M4)

Decided at the M4 refinement (ADR-0019 points 4–9, SRV-Q19); the names, numbers and line shapes
below are the tasks' starting point, *provisional* until M4's review.

- **A ladder** (`[[ladder]]`, code since M4 T1): `id` (1–32 of `a–z 0–9 _ -`), `name` (a display
  name), `scenarios` (the pool: scenario files on one ruleset; the start refuses a pool whose
  ruleset hashes differ), `profile` (as an
  offer's), `accept_ms` (30 s), `grace_ms` (5 min a disconnect), `grace_total_ms` (10 min per
  player and game), `pauses` (per player and game, 0 by default: none) and `pause_ms` (the
  longest), `spectators` (whether its games take them, with `[limits] spectators_per_game`).
  Servers are independent: a ladder and its accounts belong to one server.
- **Seasons.** The ladder's results log opens each season with a `Season { season, ruleset }`
  line. At start a ruleset hash other than the last season's starts the next one (a log line
  and a `Season` line): every account keeps its rating and volatility, its deviation reset to
  350; earlier seasons stay in the log and their tables readable.
- **The results log**, `<data>/ladders/<id>.log` (read and `Season` written since M4 T1, the
  rest since T3b), JSON lines as the player log's
  (owner-only, each synced before anything depends on it, read back at start, a torn last line
  cut, any other bad line stops the start): `Season`, `Rated { game, replay, accounts: [a, d],
  outcome, forfeit, ratings: [a, d] }` (each rating `{ rating, deviation, volatility }` after
  the game, as `f64`, which `serde_json` writes and reads back exactly), `NoShow { game, replay,
  accounts }`. The tables are rebuilt from the lines: a start never recomputes a rating, so a
  server moved to another platform keeps its ladders bit for bit.
- **Rating** (`h3-server`'s `rating`, code since M4 T1): Glicko-2 as Glickman's paper gives it (rating
  1500, deviation 350, volatility 0.06, τ = 0.5, the volatility by the Illinois iteration to
  ε = 10⁻⁶), the paper's worked example its test vector; one rating period per game for both
  players, applied in the order games end; a draw scores a half. No deviation growth for
  inactivity in M4 (the server has no wall clock: the workspace bans `SystemTime`); a season's
  reset raises it.
- **The queue** (code since M4 T2: `h3_protocol::ladder`, sans-I/O; the registry in
  `h3-server`): a logged-in account waits in one ladder's queue at a time; it is refused while
  its match's game on that ladder is not over (`InRankedGame`; T3b counts restored games too).
  The matcher runs every second (the host passes the time): each ladder's players by rating
  (ties by the order they came in), neighbours paired when their distance is within the window
  of the shorter wait, 100 points plus 50 per 30 s waited (*provisional*). A pair gets
  `MatchFound { ladder, accept_ms, bot }`; both `AcceptMatch` (`MatchReady` then), or the one who
  did not (a `DeclineMatch` or `Dequeue`, the deadline, a closed connection) leaves the queue
  (`Dequeued`, or `Unqueued { Expired }`) and the other waits again with its waiting time
  (`MatchCancelled`). Who gave the match up may queue again at once, but is paired with no one
  on that ladder for 60 s (`ladder::BARRED_MS`, since M4 T7, *provisional*; M4's review: a
  player declining again and again kept another from every match). A drain empties the queues
  (`Unqueued { Draining }`). The queues live in
  memory only: a restart empties them. A queued connection hears its queue through a channel
  of its own, and the lobby's deadline waits while it is queued.
- **The ranked game** (code since M4 T2 and T3a): created when both
  accept, as the server's own (the limit in total applies, none per address; no room:
  `Unqueued { Full }`), from a scenario of the pool drawn with OS randomness, the sides at
  random, both seats the accounts' from the start (`Session::reserve`: `TakenBy` lines naming
  them, journaled by the game's thread as it opens, before any join reaches it: the players hear
  `MatchReady` as the game is created, and their joins wait behind its opening; M4's review: a
  game whose journal cannot be created ends, and its players find it gone); the clients `Join`
  it as their seat. A
  pool's scenario is an offer of its own, `<ladder>.<n>`, so a restart restores the game as any
  other. Listed with its ladder (`GameInfo::ladder`); while it waits for its players it does not
  leave the lobby, whatever their joins did (its grace ends it). Since T3a: no host (`Pause` and
  `SetSpectators` rejected `NotHost`), `Entry::Ranked` its journal's first entry;
  `empty_game_ms` and `paused_game_ms` do not apply; a restart lists it with its ladder and keeps
  its players from another match there.
- **Disconnects and forfeits** (code since M4 T3a: `Session::elapse`, the host's clock moved by
  every message, closed connection and tick of the sweep, whose period counts the ladders'
  grace). A seat whose connections are all gone is absent (a connection dropped without a close
  is gone once it answers no ping for `[limits] ping_timeout_ms`, SRV-Q20): beyond
  `grace_ms` in one stretch, or `grace_total_ms` over the game, its player forfeits (a loss;
  both absent: void, `NoShow`, no rating changes). A game not yet started counts the same way
  from its creation. The journal keeps each finished stretch (`Entry::Absent(side, ms)`) and the
  forfeit (`Entry::Forfeit(side)`), so a restart knows the totals; a stretch running when the
  server stopped restarts at the next start (the downtime never counts). A forfeit ends the
  game as a result of its own on the wire (`GameEnded` with `Outcome::Forfeit { side }`, or
  `Outcome::NoShow {}` when the other seat is empty too as one's grace runs out); the replay
  holds the commands up to it, its battle undecided (`winner = "none"`).
- **The end of a ranked game** (code since M4 T3b): the session holds a ranked game's end,
  by the battle or by a forfeit, until the host's verdict. Verified first (§8, the journal re-run
  from disk); then `GameEnded` (or `Outcome::Unverified`: void, unrated, the replay withheld);
  the replay archived; then the result written to the ladder's log (`Rated`, Glicko-2 over the
  ratings as they stood, a forfeit with `forfeit`; both forfeited: `NoShow`, unrated) and
  `Rating { n, ladder, before, after }` to each seat (numbered, in the viewer's record; whole
  points: `Points { rating, deviation }`); only then does the journal go. A replay or a result
  that does not write keeps the journal: the next start re-runs the game and writes them (a
  replay a crash wrote already is written again under another name). The log names a game once
  (`a game named twice` stops a start), so a re-run rates nothing twice. Game ids are unique for
  the server's life: `<data>/next-game` holds an id beyond every one given, recorded on the
  game's thread before its journal exists; at start the lobby follows it and every journal's id
  (an id handed out just before a crash, with no journal yet, may come again: nothing names it).
- **Leaderboards** (code since M4 T4): `Leaderboard { seq, ladder, season, page }` (the current
  season when left out, pages from 0; any connection, no login) answered by `LeaderboardPage {
  seq, ladder, season, total, rows }`, a page of 50 rows (`LeaderboardRow`: rank, display name as
  it stands, rating and deviation as whole numbers, games, wins, losses, draws, a bot flag), none
  past the last; rows by the rating itself, the highest first, ties by login name; an account
  appears after its first rated game of the season (a no-show does not list it). `Standing {
  seq, ladder }`, logged in, gives the asker's own row in the current season with its rank
  (`OwnStanding`, `None` before its first rated game). `Refused { NoSuchLadder | NoSuchSeason |
  NotLoggedIn }`. Each season's order is kept beside its table, rebuilt from the log at start.
  Ratings travel as whole numbers: `h3-protocol` holds no floats.
- **Bots** (code since M4 T5): `[[ladder.bot]]` entries (`login`, `display`, `kind`: `random`,
  the only bot so far), registered at start in the player log as bot accounts with no key
  (`Bot { login, display }`: no one logs in as them, `rebind` refuses them; a changed display
  name renamed), each a standing entry outside the queue: a player the matcher left unpaired
  after the ladder's `bot_after_ms` (60 s, *provisional*: people first) plays the bot nearest in
  rating, whatever the window; the bot accepts at once and plays any number of games at once.
  Its seat in the match's game is its account's (journaled as a player's), played by the
  server's bot; the game is rated for both. Flagged on the wire: `LadderInfo::bots`,
  `Seated::bot`, `LeaderboardRow::bot`. A player opts out per queue (code since M4 T5b,
  SRV-Q21): `Queue { …, bots: false }` waits for people only, whatever its wait (left out:
  bots welcome; not stored, the client sends it with each `Queue`), and `MatchFound::bot` tells
  a player whether its opponent is a bot, so it may decline knowingly.
- **The pause by agreement** (code since M4 T6): `ProposePause { seq, ms }` within the
  ladder's `pause_ms` and the seat's remaining `pauses`, once per seat until the game moves on (a
  command applied), while no other proposal is open; `PauseProposed { n, seat, ms }` to every
  viewer; the other seat answers `AnswerPause { seq, accept }` (`PauseAnswered` to every viewer)
  before the game moves on, or the proposal lapses. Agreed, the game pauses as a host's pause does,
  `PauseAgreed { side, ms }` in the journal (format 6). Its due time is the pause's length after
  the journal's last write (as `paused_game_ms` reads it): a game resumed before it counts no
  absence until then (`Session::hold`); at it, the registry's sweep wakes a game no one took back
  (`Session::wake`): it runs with its players away, and the grace ends it as any absence. A due
  time that passed while the server was down wakes the game at the first sweep, so the grace runs
  from the start. `paused_game_ms` never voids a game in an agreed pause. Unranked games keep the
  host's `Pause`; another seat asks once until the game moves on.
- **The hold across a restart** (code since M4 T8, SRV-Q22 (b)): a seat taken before the due time
  journals the rest of the pause (`Held { ms }`, journal format 7); a restore re-applies what is
  left of it after the journal's last write (`Session::held_pause`), so an absent player's grace
  still runs from the due time. The hold ends when the session's clock first moves past the due
  time (a message, a closed connection or the sweep), journaled as `Held { ms: 0 }`; a later start
  re-applies nothing. *Provisional*: a restart between the due time and that write, or after
  writes that followed the hold's line (commands), re-applies a little more than its true rest:
  never less, so the downtime never counts against a player. A new pause agreed (both players
  back) ends the hold.
- **Stalling** is not answered in M4: a connected player may sit on a turn until the game's
  rules bring a turn timer (`h3-game`, M5; SRV-Q19).

## 12. Server identity and discovery (M6)

ADR-0021 (accepted at the M6 refinement, SRV-Q23). Everything here is *provisional* until the
task that builds it; times on the wire are Unix milliseconds as strings (64-bit), keys and
signatures lowercase hex, as for accounts (`h3_protocol::account`). Each signed message starts
with its purpose and version (`h3-welcome-v1`, `h3-card-v1`, `h3-list-v1`), texts length-prefixed
as `login_message` does; `h3-protocol` builds the bytes, `h3-server` and clients sign and verify.

- **Server key and the signed welcome** (T1, built: `h3-server`'s `key.rs`, `h3_protocol::connection`'s
  welcome and `Signer`, `account::welcome_message`; `[server] addresses` are the server's addresses
  beside `public_url`). For later tasks: the card's `addresses` are `public_url` (or `ws://` and the
  bound address) and `addresses`; the test client verifies every welcome and pins with `pin`.
- **Card** (T2, built: `h3_protocol::card` and the wire's `ServerCard`, `SignedCard`; `h3-server`'s
  `card.rs`). For later tasks: `card::read` checks a signed card (the text within 8 KiB, the bounds
  of `card::fits`, the signature by the card's own key, `expires` after the reader's clock, `issued`
  at most `SKEW_MS`, 10 minutes, ahead); whose key it is (the welcome's, a configured peer's) is the
  reader's check; `h3-server`'s `card::verify` is it with Ed25519, `card::wall_ms` the server's one
  wall clock. The server's `Cards` re-signs when asked and the last card is a minute old; `peers` is
  empty until T3 fills it from `[[peer]]` (the start's bound check, `Cards::new`, then covers them).
  *Provisional*: `players_online` counts the open connections (the asker's too), `games_open` the
  games waiting or running, a ladder's `players` its current season's leaderboard; `h3-server card`
  asks the running server on loopback (pinning the data directory's key) rather than signing offline,
  and prints the card for a person, with `--signed` as it is signed (E22 M1 T6).
- **Peers and the fetch** (T3 built: `h3-server`'s `peers.rs`, `Client::dial`; T4 the chain,
  below). For later tasks: `Peers` holds each configured peer's last good fetch (its card and the
  cards it relays, pruned at expiry after each round) and pages what it relays; `fetch_every` runs
  the rounds (one fetch at a time, each a task of its own in a `JoinSet`, so graviola's panic on a
  processor without its extensions fails the fetch alone); `fetch` rejects a welcome by another key
  or naming another id than the address dialed; a fetch reads frames of at most `peers::FRAME` (a
  page of 50 cards of `CARD_FRAME`, 2 × 8 KiB + 1 KiB each: a card's text escaped in a frame takes
  at most twice its bytes) and `peers::budget(cards)` in all (two card frames, then a frame per
  page); `launch(config, roots)` lets tests pass their own roots, which `peers::Tls` reads at the
  first fetch at `wss://`, a peer's or a listed server's (M6's review). *Provisional*: the
  hello's name is the server's id; a peer of another protocol version answers `Goodbye {
  Protocol }` and is skipped. `[[peer]] key = "…" address = "wss://…"` (or `ws://` on a LAN).
  `[discovery] refresh_ms` (an hour), `depth` (2), `cards` (200), `timeout_ms` (10 s per peer).
  One task fetches at start and every `refresh_ms`: for each configured peer in order, it dials
  the address (`wss://` through `rustls` with `rustls-graviola` and the OS roots from
  `rustls-native-certs`, `tokio-tungstenite`'s `Connector::Rustls` with the server's own
  `ClientConfig`; `ws://` plain), sends `Hello` (its own nonce, the peer's address), checks the
  welcome (the configured key, the signature, the id), then `Describe` (the card verifies, its key
  is the configured one) and, below `depth`, `ListPeers` (pages). The frames it reads are bounded
  as a client's are (`max_frame`, a total per fetch); a peer that fails is logged and keeps its
  last good card until that card expires. The server never dials an address it read in a card.
- **The chain** (T4, built: `peers::vouched`, `peers::relay`). The cache holds verified cards,
  each with `via`: the keys from this server's peer down to the server that vouches for it (empty
  for a configured peer, which this server vouches for itself). A card from peer P's `ListPeers`
  with `via: [v…]` is kept with `via: [P, v…]` while that is shorter than `depth`, and only if
  each link holds: P's card lists the first key of `v…` (or the card's own key), each card on the
  way lists the next. Duplicates keep the shortest chain; the cache keeps at most `cards`, nearer
  hops first, peers in configured order. As built: the fetch reads at most `cards` of P's cards
  and checks each within `depth` against P's card and P's other cards (`vouched`; a card that does
  not hold or whose chain does not is dropped and logged; a card P relays for a list, `list`
  set, is not relayed on: P's list is not this server's); what `ListPeers` serves is rebuilt after
  each fetch and each round (`relay`), each chain checked again against the cards relayed before
  it (a link's card may come from a shorter chain than the peer's, and the client checks with the
  one served), the server's own card never; a card is served until the first card of its chain
  expires.
  *Provisional*: `depth` 1 to 4, `cards` 1 to 1000; the log lines.
- **`ListPeers`** (T3, built: wire 26, `h3_protocol::wire::RelayedCard`, `card::PAGE`,
  `card::chain`). `ListPeers { seq, from }` → `Peers { seq, from, total, entries: [{ card,
  via, list }] }`, pages of 50, `list` the list's key for a card fetched for a list (T5). After
  the hello, without a login, answered on the connection's task. A client verifies each card and
  each link as the server does: `card::chain(&[relaying server's card, via's cards…, the card])`,
  the cards `via` names among those relayed (the test client's `relayed` does so).
- **Lists** (T5, built: wire 27; `h3_protocol::list`, the wire's `ServerList`, `ListedServer`,
  `SignedList`; `h3-server`'s `lists.rs`, `peers.rs`). `ServerList { key, name, issued, expires,
  servers: [{ key, address }] }`, on disk and on the wire as `SignedList { list, signature }` (the
  text as signed, `h3-list-v1`); `list::read` checks it as `card::read` checks a card (one
  `card::read_signed` behind both; the error is `CardError`); bounds: 32 KiB of text, 128
  servers, no key twice, a name of 64 bytes; at most 16 lists served. Files `<data>/lists/*.json`,
  read at start and at each round in their names' order; a file that does not read, a list that
  does not hold, a second list of one key and any beyond 16 are skipped and logged. A list's
  servers are fetched as configured peers are, at depth 1 (their own cards only), after the
  peers: each key once (the first list's), neither the server's own nor a peer's, at most `cards`
  less the peers; a server named again at the same address keeps its last good card; a card that
  does not name the address its list names is not taken (the client's `list::names`, M6's review). What
  `ListPeers` serves puts them after the peers' own cards and before the peers' relays, marked
  with the list's key, each until it or its list expires. `Lists { seq }` → `ListsAre { seq, lists
  }` gives the signed lists that hold, so a client checks a listed card's membership
  (`list::names`: the list names the card's key at one of the card's addresses; the test client's
  `relayed` does so). Tools: `h3-server list-key <file>` (a list's key, written if there is none;
  its public key printed) and `h3-server sign-list --key <file> <list.toml>` (`name`,
  `valid_days` 1 to 366, `[[server]] key address`; the signed list printed). *Provisional*: the
  bounds, the files' form, the listed servers' place, the TOML's form.
- **Client side** (the client lane): bookmarks with pinned keys; a browser view that merges
  the cards from every known server and list, groups them by content the client has, shows the
  vouching chain and the age of each card, and connects only on the player's choice.
- **Later: mDNS** (SRV-Q23 (2)): with the client lane's browser, the server announces
  `_h3._tcp.local` with TXT records `key=<fingerprint> name=<name> protocol=<n>` (the `mdns-sd`
  crate, `Apache-2.0 OR MIT`; its own thread and a multicast socket).
- **Later: resolution by key.** If addresses change often or vouching does not scale, publish
  `(key → addresses)` as a signed mutable record in the BitTorrent mainline DHT (BEP 44, keyed by
  the server's Ed25519 key, as Pkarr does); clients resolve a pinned key without DNS. Needs a DHT
  crate, a UDP socket reachable through NAT, and bootstrap nodes.

## 13. Threats the server answers, and how

| Threat | Answer |
|---|---|
| A client acts for another seat | impossible to express: commands carry no seat; the seat is the connection's |
| Out-of-turn or invalid command | the engine rejects it; state and journal unchanged (atomicity, property-tested) |
| Learning hidden state | projection per viewer; per-viewer sequence numbers; no hashes, seeds or RNG state on the wire; typed error codes only |
| Guessing the seed from the obstacles | the seed is 64 random bits; obstacles come from a separate seed |
| Malformed or oversized input | bounded decoder, panic-free (logic crate lints), property-tested, fuzzed |
| Flooding | per-connection rate limits, one command in flight per seat, connection limits |
| Taking over a seat | the seat token (128 random bits); with accounts (M3) the seat is bound to the account |
| Forged ladder results | results come from the server's own games, after the journal verified |
| A corrupted game (memory fault, a bug) | checkpoint hashes in the journal, verification before any result counts, the shadow-instance option |
| A crash or a pause | the write-ahead journal and a deterministic re-run restore the exact state |
| A leaked data directory | holds public keys, names, ratings, records and finished replays; no password; one secret from M6, the server key (its holder can speak as the server, not as a player) |
| A stolen password | the same as anywhere: the operator can rebind the name by hand; no server-side reset exists |
| A forged or replayed server card | signed by the server's key, with issue and expiry times; relayers cannot alter it |
| Connecting to an impostor | the key pinned on first contact and the signed welcome; TLS for the channel on the internet |
| Discovery spam | only vouched cards are relayed, with hop and count bounds; the chain is shown; the player chooses |
| A hostile peer | it is dialed only at its configured address and must answer with its configured key; its frames, pages and time are bounded; a card it relays is kept only if it verifies and its chain holds from the peer's own card; what it relays for its lists stays its own |
| A forged or stale list | signed by the list's key, with issue and expiry times and bounds; skipped and logged otherwise; the client chooses which list keys to trust and checks that a list names each card marked with it |
| Browsing reveals the player's address | cards are relayed by servers the player already knows; a new server is contacted only on the player's choice |

## 14. The whole game's updates: a diff or events only (M5 T1, 2026-11-09)

SRV-Q25's measurement. **Method.** A scratch program (`h3-server`'s example in a worktree, release
build; not kept in the repo) runs every command of the 55 golden adventure replays (14 264
commands; maps of 12 to 36 tiles, two players) and two random games of eight players on the XL
fixtures, 28 days each (`e08-xl-144`, 1 351 commands; `e08-economy-144`, 1 495; the fixtures'
eight heroes dealt one to each colour, the setups otherwise as imported: the shipped XL maps were
not staged, and `observe` costs per tile and object, which the fixtures hold as many of as the
shipped maps). Per command: `apply` with a recording sink (the least of three runs on clones of the
state), then for each player viewer `observe` (least of three), a diff against its previous
observation (least of three) and the projection of the command's events. Sizes are JSON
estimates: a plane's word as a string, a tile as one packed number, every other part as its
`Debug` text divided by the battle observation's measured `Debug`/JSON ratio (1.09 to 1.22 against
`h3-protocol`'s wire). A diff holds the planes' changed words and the changed tiles with their
indices, the heroes, objects, known objects, boats and towns changed, added or removed by
identity (an object by type and anchor), every other part whole when it changed.

| Per command | golden replays | XL, 8 players | economy XL, 8 players |
|---|---|---|---|
| `apply`, µs | 2.9 | 4.0 | 3.5 |
| `observe` of every viewer, µs | 33 | 2 925 | 2 036 |
| the diffs of every viewer, µs | 32 | 499 | 512 |
| (observe + diff) / apply, all commands | 22 | 864 | 730 |
| commands where observe + diff ≤ apply | 0 % | 0 % | 0 % |
| … only the viewers that were told an event | 17 | 237 | 192 |
| … only the viewers whose explored tiles grew | 0.75 | 10.8 | 9.1 |
| the explored counts of every viewer (`BitGrid::count`), µs | 0.43 | 3.1 | 5.1 |
| a snapshot, KB per viewer | 15.5 | 96.6 | 96.1 |
| a diff, B per viewer: mean, median, 99th percentile | 2 539, 343, 11 175 | 746, 0, 8 970 | 660, 0, 9 710 |
| the projected events, B per viewer | 338 | 78 | 69 |

An XL snapshot is 83 KB of tiles, 7 KB of planes and 3 to 4 KB of objects. A diff's mean is
mostly the battle observation sent whole at each battle command (671 of 746 B on the XL map, 2 443
of 2 539 in the golden replays); with the battle's own events in its place an adventure diff is
50 to 75 B. On the XL maps a move applies in 5 to 7.5 µs against 450 to 480 times that for
observing and diffing, an end of turn (every viewer's `acting` changes) in 2.5 to 3.4 µs against
750 to 1 350 times.

**Decision (SRV-Q25's rule): events only.** Observing and diffing every viewer costs 22 times a
command's `apply` on the small maps and 730 to 860 times on an XL map with eight players, below
it for no command; even only for the viewers an event reached, 17 to 240 times. The bytes decide
nothing (a diff is small, so are the events). So T2 has no diff message: a viewer gets a snapshot
when it joins and its projected events after every command, as a battle's seat does.

**What a fold needs that the engine's events do not carry** (SRV-Q26; found by the same run):

- (a) **A reveal's content.** A step's reveal has no event, an object's (`TilesRevealed`) a count:
  the client needs the newly explored and fringe tiles' views and the objects, heroes and towns it
  now sees there (1 505 viewer-commands in the golden replays, 134 and 151 in the XL games; as a
  diff 26 to 73 B per viewer and command).
- (b) **A hero's movement points left.** `HeroStepped` names the tiles; no event or `HeroChange`
  carries the points, which `OwnHeroView::movement` shows after every move (a client must not
  compute them: the rules are the server's).
- (c) **What comes into view without a reveal**: another player's hero stepping into sight
  (`HeroStepped` gives the id and the tiles, not the owner, type or boat), a boat left on landing
  or built: 174 heroes, 63 objects and 9 boats in the golden replays, none or 4 in the XL games.
- (d) **Two changes told to nobody who saw them** (of 28 528 viewer-commands in the golden
  replays; none in the XL games): in `rewards-s162-d28` command 35 player 1's hero visits the
  object of type 65 at (29, 23, 0), finds it emptied and spends 141 points, and the engine emits
  no event; in `towns-s173-d21` command 205 player 1's battle empties neutral town 4's garrison,
  which player 0 sees, but every event of the command is player 1's.

No other check failed: every other change of a viewer's view came with an event for it (8 events
changed nothing), and a viewer's explored count grew exactly when its planes did, so the server
can tell a reveal for 3 to 5 µs a command for eight viewers.

**SRV-Q26 (the user): the engine's events made foldable, and one query.** (a) is the adventure
lane's query for what a viewer sees on the tiles it explored since a given explored grid, which
the server asks when the viewer's count grew; (b), (c) and (d)'s visit are the adventure lane's
events, (d)'s garrison the town lane's (their inboxes, 2026-11-09). For the server, provisional
until each task shapes it: T2 maps the observation whole (the snapshot); T3 maps the events and
gives the fold, a function of `h3-protocol` that clients and records share, with its test over
the golden replays (each viewer's snapshot folded with its events equals `observe` after every
command), each gap a stub (`SRV-STUB-<n>`) until its lane lands it; T5's session keeps each
viewer's last explored grid and sends the query's answer with the command's events.

## 15. Long journals: the restart's cost, the copy, the case for state saves (M5 T23, 2026-11-14)

SRV-Q30's major finding's rest (2a's reviewer): a whole game's journal grows with the game, a
restart re-runs every whole journal before the server listens, and the session keeps a copy of
the game's commands that a game of connections never reads. **Method.** `h3-server-journals`
(`h3_server::measure`, kept in the repo; release build, the 4-CPU sandbox, idle) plays a game
on an XL fixture for 336 days (twelve months), every seat a player's, and writes its journal as a
game of connections' (every seat taken by token, the start, each seat's numbered commands and
the system's, a checkpoint every 25 commands, untimed: no `Elapsed` lines) through
`journal::whole`; then, for the journal up to the end of chosen days, it times the reading
(`journal::whole::read`), the re-run as a restart hosts the game again (`GameSession::reopen`:
the build, every command through the session, the checkpoints, each player's snapshot into its
record) and the verification of the adventure replay it holds (`Replay::verify`: a finished
game's check once games end, E10), and counts the heap with a counting allocator. Three agents:
the plain random agent (`Replay::record_random`), and two that make each of a seat's turns up to
40 or 1 000 map commands with free ones (a hero's tactics flag switched, GAM-MAN-001), the
second at a seat's bound (`[limits] commands_per_turn`, T18): the most a seat can add to the
journal in a turn. The fixtures have two players with four heroes each (`e08-economy-144`: 116
mines, 328 monsters; `e08-xl-144`: the patchwork of 1 056 typed objects); the shipped XL maps
were not staged. Seeds 1 (and 2 for the plain agent, alike).

A year (336 days), two seats; times in seconds, the heap in MiB (the restored session's and the
re-run's peak beyond the read journal):

| Map, agent | commands (the system's, battle) | journal | read | re-run | verify | copy | restored session | re-run's peak |
|---|---|---|---|---|---|---|---|---|
| economy, plain | 6 595 (3 597, 5 508) | 0.35 | 0.003 | 0.058 | 0.051 | 0.37 | 2.5 | 3.4 |
| economy, 40 a turn | 15 504 | 0.82 | 0.005 | 0.069 | 0.063 | 0.84 | 3.4 | 4.3 |
| economy, 1 000 a turn | 239 184 | 12.9 | 0.067 | 0.478 | 0.435 | 12.8 | 29.8 | 30.6 |
| XL, plain | 7 114 (3 164, 5 400) | 0.41 | 0.003 | 0.044 | 0.037 | 0.42 | 2.9 | 4.0 |
| XL, 40 a turn | 29 233 | 1.58 | 0.010 | 0.065 | 0.054 | 1.60 | 5.6 | 6.6 |
| XL, 1 000 a turn | 585 073 | 31.8 | 0.174 | 0.752 | 0.574 | 31.3 | 114.3 | 115.4 |

The agents' games thin out: most of a seat's commands are its battles', the plain agent's heroes
are mostly lost by days 112 to 168 (a day is then its two ends of turn), and on the economy map
the flood stops at day 168 with the last hero. Seed 2's plain games alike (4 804 and 5 427
commands, re-run 0.03 s). The XL map at the bound, by day:

| Day | 7 | 28 | 84 | 168 | 336 |
|---|---|---|---|---|---|
| commands | 14 746 | 57 185 | 172 460 | 341 491 | 585 073 |
| journal, MiB | 0.78 | 3.06 | 9.25 | 18.5 | 31.8 |
| read, s | 0.006 | 0.016 | 0.047 | 0.115 | 0.174 |
| re-run, s | 0.022 | 0.074 | 0.236 | 0.398 | 0.752 |
| verify, s | 0.017 | 0.057 | 0.202 | 0.364 | 0.574 |
| restored session, MiB (the copy) | 3.4 (0.8) | 8.7 (3.1) | 30.0 (9.2) | 58.1 (18.3) | 114.3 (31.3) |

At the bound a seat-day adds about 1 000 commands, 47 KB of journal, 1.1 ms of re-run and 0.3 ms
of reading.

**Where the time goes.** The engine's re-run alone (`apply`, no session) is 4 to 6 µs a command
of the agents' mix, the day starts included (a month's start walks the 41 472 tiles), and well
under 0.1 µs a tactics switch. The session adds 0.3 µs a command of bookkeeping and **the
checkpoints**: a state hash of these XL games costs about 25 µs, so at the bound (a hash every 25
nearly free commands) the hashes are about 80 % of the re-run and 90 % of the verification: the
XL year at the bound re-runs in 0.72 s with a hash every 25 commands, 0.29 every 100, 0.21 every
250 and 0.16 with none (verified in 0.61, 0.18, 0.09, 0.04). The reading is 0.3 µs a line. A
re-run's fixed part (the build, 2 to 4 ms, and each player's snapshot) is 6 to 10 ms for two
players; each further player adds its snapshot (§14: `observe` about 0.4 ms a viewer on these
maps, then its encoding), and each further seat its commands.

**Memory.** The game's state holds 0.8 to 1.4 MiB however long the game. A journal line is
about 55 B on disk; an entry and a command are 56 B in memory (`GameEntry`, `(Actor,
GameCommand)`). The session's copy of the commands (`GameJournal::commands`, read only by tests) is 56 B a command, up to twice that with its vector's spare capacity.
A **restored** session holds a second such vector: the re-run's entries, drained but never
released (`GameSession::rerun` drains `entries`, which keeps its capacity for the game's life):
at the bound a year's restored two-seat game holds 114 MiB, 112 of them these two vectors. The
read journal (`GameRead::entries`, 56 B an entry) lives through the re-run: 56 MiB there, 88 at
the reading's peak, freed after.

**The restart.** `registry::restore` re-runs every whole journal one after another, each
awaited, before the server listens; a paused game is re-run at the start (to list it paused)
and again at the join that resumes it. Until M7 T2 whole games never ended, so the lobby's
`[limits] games` (16) could hold 16 of them for ever; they end now, but may last days. A restart then costs the sum: at the agents'
volumes 50 to 80 ms a two-seat game-year (16 games: about a second); at the bound about 0.9 s
(0.17 reading, 0.75 re-run), so 16 two-seat games hold the start back about 15 s and 16
eight-seat ones (four times the commands) about a minute, each restored one holding about 115
MiB (two seats) or 450 MiB (eight). The bound is a rate: the message rate (20 a second) lets one address that holds both seats of an
untimed two-seat game play a flooded day in about 100 s, a flooded year in about nine and a half
hours; a turn's duration does not slow it (a 1 000-command turn fits in a minute).

**The case for state saves (ADR-0004 point 9).** A save of the whole state every day (or every M
commands) would make a restore the last save's load plus its tail; the journal stays the source
of truth, the save checked against the checkpoint after its command. It does not shrink the
journal on disk, the copy, or the reading unless the save records where in the journal it
stands. Its cost is a versioned serialization of `GameState` across five crates of three other
lanes (`h3-game`, `h3-adventure`, `h3-heroes`, `h3-towns`, `h3-battle` for a battle open at the
save), stepped with every change of the state, with its own tests: the adventure lane's ADR-0004
point 9 work. Measured, a year's restore is under a tenth of a second at the agents' volumes and
under a second at the bound (two seats; 0.4 s with remedy (c) below), so **state saves buy the
server little now**; they pay when a single game's re-run reaches seconds (eight
flooding seats over years, computer players' many commands after E13) or for a player's own
save and load.

**The remedies** (SRV-Q37: the user picked (a) to (c), built in T23b; (d), (e) and (g) later, no (f)):

- (a) **The re-run's entries released** (`rerun` drops its vector's capacity): −56 to 112 B per
  journal entry for a restored game's life. A fix, no format or wire change.
- (b) **No copy of a game of connections' commands**: the session keeps the count (the
  checkpoints' cadence) and the checkpoints, not the commands; the in-process host and the tests
  keep theirs; E10's finished game builds its replay from the journal file, which its
  verification reads anyway. −56 to 112 B per command.
- (c) **A whole game's own checkpoint interval** (`[server]`, default 250): the journal's first
  line keeps each game's interval (its replay's `checkpoint_every`), so a journal written before
  restores as written; no format step. The XL year at the bound: re-run 0.75 → 0.21 s,
  verification 0.57 → 0.09 s; a divergence is found up to 250 commands later.
- (d) **A streaming restore**: each line re-run as it is read, no vector of the whole journal: the
  reading's transient peak (one game at a time) to a line's.
- (e) **A lazy or parallel restart**: a running whole game listed from its journal's first line
  and seat lines and re-run at its first join on its own thread (as a paused one is), so that a
  restart listens at once; or the whole journals re-run on threads of their own (none is ranked,
  so their order does not matter).
- (f) **A total bound** per whole game (commands or journal bytes): SRV-Q30 chose the per-turn
  bound instead; a legitimate long game must not be void.
- (g) **State saves** as above.

**After T23b** ((a) to (c) built; the same games, the journal's checkpoint every 250 commands):

| Year, two seats | journal, MiB | read, s | re-run, s | verify, s | restored session, MiB | re-run's peak, MiB |
|---|---|---|---|---|---|---|
| economy, plain / 40 / 1 000 a turn | 0.34 / 0.79 / 12.5 | 0.003 / 0.006 / 0.058 | 0.047 / 0.057 / 0.101 | 0.039 / 0.044 / 0.097 | 1.6 / 1.6 / 1.6 | 2.5 / 2.5 / 15.4 |
| XL, plain / 40 / 1 000 a turn | 0.40 / 1.54 / 30.9 | 0.003 / 0.009 / 0.170 | 0.034 / 0.039 / 0.164 | 0.028 / 0.031 / 0.093 | 2.0 / 2.0 / 2.1 | 3.1 / 3.2 / 57.5 |

A restored session holds no more than a fresh one (the state, the records); at the bound a
two-seat game-year restores in about a third of a second (16 games: about 5 s; eight seats:
about 1.3 s a game, 21 s for 16) and with a hash every 25 commands its re-run would still take
0.63 s. What is left is transient, one game at a time: the read journal (56 MiB at the bound)
and the re-run's own entries until they are compared with it (the re-run's peak); (d) would
remove both.
