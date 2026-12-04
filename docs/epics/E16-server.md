# E16 — Server: protocol, hosting, lobbies and ladders

Status: **in progress** (refined 2026-10-08/09; M0 done 2026-10-10: ADR-0018 accepted, the
crate skeletons; M1 done 2026-10-10, its checkpoint passed 2026-10-11 (SRV-Q12); M2 done
2026-10-11 (T1 to T5e), its checkpoint passed the same day (SRV-Q16); M3 done 2026-10-12 (T1 to
T5), its checkpoint passed the same day (SRV-Q18); M4 refined 2026-10-12 (SRV-Q19), done
2026-10-12 (T1 to T7 with T5b and SRV-Q20), its checkpoint passed the same day (SRV-Q22), T8 after
it; M6 refined 2026-10-13 (SRV-Q23), done the same day (T1 to T6), its checkpoint passed the
same day (SRV-Q24); M5 part 1 refined 2026-11-09, SRV-Q25, done 2026-11-12, SRV-Q28; part 2
refined 2026-11-12, SRV-Q29, done 2026-11-15, SRV-Q38; M7 refined 2026-12-04, SRV-Q39).
Decisions: [ADR-0018](../adr/0018-server-and-protocol.md) (protocol and hosting); [ADR-0019](../adr/0019-identity-and-ladders.md) (identity and ladders, accepted at the M3
refinement, its ladder points decided at M4's); [ADR-0021](../adr/0021-server-discovery.md)
(discovery, accepted at the M6 refinement). Working detail (messages, flows, journals, the ladder sketch):
`docs/epics/E16-design.md`. Done tasks in full: `docs/epics/E16-log.md`. Lane: server (`docs/lanes/server/HANDOFF.md`).

**How the drafts become decisions.** Each ADR draft stays "Proposed" until the milestone that
needs it: the protocol ADR was decided at the M0 checkpoint (ADR-0018; nothing could be built
before), the identity and ladders ADR at the M3 refinement. Until then they are direction, and
the parts of M1 and M2 that touch them (the `Authenticator` seam, the journal) are built so that
either option fits. An accepted ADR can still be amended at a later checkpoint, as the battle
lane amends ADR-0014. The user's answers of 2026-10-09 fixed the direction of all three drafts
(below, marked **user**); the protocol draft carried them and was accepted at M0 as ADR-0018,
trimmed to its decisions (the detail is here and in the design note).

## Goal

A headless host that lets untrusted clients play the engine's games against each other and
against bots, on servers that anyone can run. It turns connections into trusted actors and
bytes into validated commands, sends each client only what it may see, keeps the authoritative
command log (which is the replay), and runs lobbies and ranked ladders. First a hosted battle on
today's `BattleSetup`; the whole game once `h3-game` exists (E08, E10). The server adds no rules.

## The ideas in plain words

- **Game, seat, viewer.** A *game* is one engine instance the server hosts (a battle now, a
  whole game later). A *seat* is one side or player of it. A connection that holds a seat is
  that seat's *actor*: the engine's `apply` is called with the seat's identity, never with
  anything the client wrote. A *viewer* is a seat or a spectator; everything sent to a viewer
  passes through the engine's `observe` and `project`, which drop what the viewer may not know.
- **Token.** When a connection takes a seat, the server hands it a random secret string. A
  client that loses its connection presents the token and gets its seat back. Tokens are the
  reconnect mechanism, not accounts.
- **Published language.** The messages on the wire are types of their own, documented in
  `h3-protocol`, with one module that translates them to and from the engine's types. The
  engine's internals change often (the state hash version is bumped by most increments); the
  wire should not. The translation matches the engine's enums exhaustively: when the battle lane
  adds a command or event, the build fails until the translation knows it (the user, 2026-10-10).
- **Sans-I/O.** The protocol crate never touches a socket, a clock or a file: it is given
  bytes and a time and returns bytes. That makes it a logic crate under the project's purity
  checks and the 100 % coverage gate, testable with scripted clients, and deterministic.
- **Manifest, "same content".** At join the server sends what the game is made of: pack ids
  and versions, the quirk profile, the ruleset hash, the engine and protocol versions, and the
  tables that turn the engine's numeric handles into stable keys such as `base:pikeman`. The
  client renders from keys. Because only the server runs rules, a client's version, local
  configuration or mode cannot change the game; a client with matching content may use its
  own rules for previews, any other client asks the server.
- **Journal.** The server writes every accepted command to the game's journal on disk before
  it answers the client. Because the engine is deterministic, the journal (ruleset identity,
  setup, seed, commands) *is* the game: after a crash, or when a paused game resumes, the
  server re-runs the journal and has the exact state back. No state serialization exists on
  the server. The journal also carries the live state's hash every N commands, which is how
  corruption is detected (below).
- **Replay and record.** The *replay* is the finished journal: it re-runs and verifies, and
  it holds private inputs, so it is released only after the game. The *record* is one
  viewer's message log: what a viewer client plays back, available any time, never
  re-runnable.
- **Account, lobby, ladder.** An *account* is a name and a password; the client turns them
  into a signing key, so the password never leaves the device and no server stores a secret.
  A *lobby* lists open games on one server. A *ladder* is a fixed game configuration with a
  rating system and a leaderboard; its *matchmaking* queue pairs players of similar rating.
  Servers are independent: a ladder and its accounts belong to one server.

## What the server must provide, seen from the project's goals

- **The AI is the motivator, but it does not train here.** ADR-0011 makes the C ABI the
  training surface; a network protocol for the hot loop was rejected. The server serves the AI
  in three ways only: a trained agent as an opponent for people (a *bot seat*, in-process
  first, an *agent seat* over the wire later), records of human play as data (human data is
  scarce, `docs/07-simulation-and-ai.md` §3), and a public ladder where the AI is a
  participant. So the wire is optimized for correctness, security and simplicity, not for
  throughput.
- **Security becomes real here** (goal 9, ADR-0008). The server is the first untrusted-input
  surface for commands. It must show, end to end and in tests, that identity never comes from
  a payload, that a rejected command changes nothing, that a viewer's bytes depend only on
  what the viewer may know, and that seeds, hashes and tokens never leave.
- **Same content for everyone** (the user, 2026-10-08). Guaranteed by construction, since the
  server is the only engine in a hosted game, and made visible by the manifest.
- **Anyone can host** (the user, 2026-10-08). One binary, a configuration file, a data
  directory of plain files, loopback by default, a documented reverse-proxy setup for the
  internet; accounts that need no sign-up form and no central party; servers independent.
- **Nothing is lost and nothing is counted blindly.** Journals restore games after a crash
  or a pause; every result is verified by a re-run before it counts.
- **Separation of concerns** (goal 4): an adapter with no rules, no assets, no UI. The
  protocol is the client lane's input and must stay stable while the engine churns.
- **Determinism** (goal 6): the session core is sans-I/O, so a hosted game is a replay and a
  server session is reproducible from its inputs.
- **Quality** (goal 11): the sans-I/O core under the 100 % gate, the security properties as
  tests, an instruction-count workload.

## Decisions (directions confirmed by the user, 2026-10-09)

**A. Protocol and hosting** (ADR-0018, points 1–9, 11, 12; the brief's points 1–4):

- *Transport.* Plain TCP (no browser, own framing), WebSocket (browser-native, framed, one
  small crate with a `tokio` binding), QUIC (heavy, no browser). HTTP for a lobby would add a web
  framework for nothing: lobby and ladder messages ride the same WebSocket. **WebSocket, no
  HTTP, no TLS in the server.**
- *Runtime.* `tokio` against std threads with blocking I/O. Measured on scratch crates (SRV-Q5):
  `tokio` and `tokio-tungstenite` add 11 crates to the 36 of the threads variant and no build
  time; a blocking `tungstenite` socket is read and written by one thread only, so a thread
  per connection must poll. **User: `tokio` for the connections** (one task per connection
  over socket, outbound queue and idle timer), **every game on its own OS thread**; the
  session core stays synchronous and runtime-free; no HTTP framework.
- *Wire format.* JSON (already in the workspace, readable, any language) against a binary
  format (`postcard`: about 8–10 times smaller, not self-describing) or the sim encodings (for
  agents, lossy for clients, owned by the battle lane). **User: JSON in serde's default,
  externally tagged enum form** (`postcard` cannot decode internally tagged enums, tested), bulk
  data as packed arrays, one protocol version; a binary codec negotiable later on the same
  types; sim encodings only for agent seats later.
- *Engine types on the wire.* `serde` derives on the engine's types (quick to build, couples
  the wire to every internal change) against the protocol's own
  types with one mapping module. **The mapping** (user, 2026-10-10; ADR-0018 point 5 amended):
  exhaustive matches over the engine's enums, so a new engine variant fails the build until it
  is mapped. The first draft's wildcard arms to `Unsupported` and `Other { kind }` (the brief's
  point 3) could never run while every variant is mapped and needed a coverage exclusion. A
  test lists the mapped kinds.
- *Sessions and seats.* Seat tokens from OS randomness, reconnect by token, bot seats run by
  the server. **User (SRV-Q4): spectators through a spectator viewer the battle lane adds to
  `observe` and `project` before M2**; without it a spectator who joins late or reconnects has
  no correct snapshot.
- *Per-viewer delivery.* `observe` and `project` for every outbound message; per-viewer
  sequence numbers; typed acknowledgements.
- *Hidden information* (the brief's point 4, the queue's inbox item). A 64-bit OS seed;
  obstacles from a separate throwaway seed, stored as pieces in the setup (so no obstacle seed
  is ever recorded); no hashes, seeds or tokens on the wire or in the log; the replay only
  after the game. Written into `docs/06-security.md` in M1 (a shared change).
- *Replays per viewer.* Two artifacts, replay and record, as above.
- *Journal, restore, integrity* (the user's questions on crashes, pausing and bit flips).
  Write-ahead journal per game; restore by re-run after a crash or a pause; a journal whose
  engine or content identity no longer matches is void (operators drain games before an
  upgrade; later, state saves from ADR-0004 point 9 could carry long games across upgrades);
  every result is verified by a re-run against the recorded hashes before it counts; an
  optional shadow instance for immediate detection. What is *not* covered: a corruption of the
  shared ruleset in memory would affect the live game and the re-run alike (the ruleset hash
  is recomputed from memory at game end to catch it), and hardware faults are the operator's
  to prevent (ECC memory).

**B. Same content for everyone** (ADR-0018, point 10; the user's first idea):

- The question "what if players have different client versions or settings" has a structural
  answer in this architecture: a client never runs rules in a hosted game (lockstep, where
  every client runs the rules, is excluded by ADR-0004), so there is nothing a client's version
  or local overrides could diverge from. What remains is *compatibility* and *display*: the
  hello refuses a protocol version the server does not speak; the manifest tells the client
  what content it is looking at and gives it the key tables for assets; a client that compiles
  the same packs and profile locally compares its ruleset hash with the manifest's and may
  then run previews (damage ranges, reachable hexes) itself, otherwise it uses the server's
  query messages. Ladders pin a configuration, so a content change on the server starts a new
  season rather than mixing results.
- Later, optional: *content delivery* (the server offers its pack texts for download, so a
  client can display a pack it does not have; still display-only).

**C. Accounts, lobbies, ladders** (the identity ADR; the user's second idea and the device
question):

- *Account.* Options: a keypair per device (no password anywhere, but a new device needs the
  key file: the user judged this insufficient), classic password accounts hashed on each
  server (works across devices; the password reaches every server, TLS for every login, each
  host keeps a hash), an external provider (HTTP, TLS, a central party), **a password-derived
  keypair** (name and password become an Ed25519 key on the device through Argon2id; the
  server stores name and public key only; any device with the password has the account; no
  secret is ever sent or stored; public keys are not shown to other clients, so a weak
  password is attackable only with a server's data directory, as with server-side hashes).
  **User (SRV-Q8): the password-derived keypair**, behind an `Authenticator` seam; the identity
  ADR is still decided at M3.
- *Independence.* Servers do not synchronize; a ladder and its accounts belong to one server;
  no global ladder is planned. The same name and password give the same key everywhere, a
  convenience and not a link.
- *Lobbies.* Open games listed per server; a host picks the game configuration; seats and
  spectators; the configuration fixed at start.
- *Ladders and matchmaking.* A ladder pins a configuration, a scenario pool, Glicko-2 and a
  leaderboard with seasons; one queue per ladder with a widening rating window; results count
  only after the journal verified and only with bound seats; forfeits on abandonment; pause
  only by agreement and within a limit; bots may be ladder participants under a flagged
  account.
- *Persistence* (**user, SRV-Q9: plain files**). Files, not a database system: journals for games, append-only JSON-lines
  logs for players and results, each line synced when written, rebuilt at start; an embedded
  store only if a server outgrows memory (SRV-Q9).
- *Internet.* TLS by a reverse proxy; native TLS later behind the transport trait.

**D. Server identity and discovery** (the discovery ADR; the user's third idea):

- *The problem.* Find servers without a registry, and know that the server reached is the one
  described. Options: a central master server (a party to trust and run), DNS records per
  operator (cheap, but browsing still needs a list), a DHT (real decentralized resolution,
  heavy, NAT trouble), **a web of trust between servers** (each server has a keypair, signs a
  card describing itself, and vouches for peers; clients browse from the servers they know and
  see the vouching chain), plus signed community lists and mDNS on the LAN. **User
  (SRV-Q11): the web of trust**, reusing the account crypto for server keys; the DHT stays the
  documented next step if the ecosystem outgrows vouching.
- *What it gives.* Cards cannot be forged or replayed; a server is pinned by its key on first
  contact, as SSH does; browsing reveals the player's address to no unknown server, because
  known servers relay the cards; spam is bounded by vouching. What it does not give: a
  judgement of a server's quality, which stays the player's.
- *Decided at the M6 refinement* (SRV-Q23, ADR-0021). (Peering) Internet servers sit behind a
  TLS proxy, so a server's fetch of its peers' cards needs a TLS client; options: a plain `ws://`
  peering address (cards are signed, so no TLS is needed for integrity, but every operator
  exposes a second, unencrypted endpoint), a TLS client, LAN peers only. **User: a TLS client
  now**; `ring` (`Apache-2.0 AND ISC`) and `aws-lc-sys` are not GPLv2-compatible, so **`rustls`
  with the pure-Rust `graviola` backend and the OS roots** (13 crates, `cargo deny` passes with
  today's `deny.toml`; x86_64 and aarch64 with crypto extensions only). (mDNS) **User: later**,
  with the client lane's server browser. (Lists) A list of signed cards expires with its cards
  (a day); **user: a list names servers by key and address**, signed by the list's key, and a
  server fetches the listed servers' cards as it fetches its peers'. (The ADR) **User: accepted
  as ADR-0021 in the lane's pull request, a `shared:` commit, label `cross-lane`.**

## Milestones

Each milestone ends with a fresh reviewer agent and the user's checkpoint; tasks are about half
a context each. M4 before M5 (the user, SRV-Q10). Where the server runs (SRV-Q1): loopback and
LAN until M3, the internet afterwards behind a TLS proxy; seat tokens only until M3 (SRV-Q2).
M0 starts now, while E04b finishes (SRV-Q7).

- **M0 Skeleton** (done 2026-10-10; `E16-log.md`): ADR-0018; `h3-protocol` and `h3-server`
  declared with the edges and dependencies M1 needs; `PROTOCOL_VERSION`.
- **M1 A hosted battle:** T1 messages and codec; T2 session core; T3 the server binary with a
  headless test client; T4 closure (below). The replay is written at the end of the game; the
  write-ahead journal comes in M2.
- **M2 Lobby, journals and many games:** create, list and join games on one connection; the
  game configuration shown before joining; spectators (the battle's spectator viewer, SRV-Q4);
  the write-ahead journal, restore at start, pause and resume, verification of
  every finished game against its hashes, the identity check against the engine and content,
  the shadow-instance option; the replay download; per-address limits and rate limiting
  hardened; graceful shutdown and a drain mode; the fuzz harness on the decoder; the
  client-side content check documented for the client lane.
- **M3 Accounts:** the identity ADR accepted; the challenge-and-signature login with the
  password-derived key, the `Authenticator` seam, the player log, seats bound to accounts,
  reconnect by account, re-keying, the anonymous mode per configuration, the reverse-proxy
  setup documented.
- **M4 Ranked battles:** ladders with pinned configurations and scenario pools, the
  matchmaking queue, Glicko-2, leaderboards and seasons, forfeits, the grace period and the
  pause limit, bot accounts on ladders, the results log; an end-to-end test of two clients
  queueing and playing a rated battle through a server restart. Refined 2026-10-12 (SRV-Q19):
  no turn timer (a game rule, M5).
- **M5 The whole game** (after E08 increments 1 and 3): players as seats, turn groups, pending
  decisions, the per-player record; the server-side pieces E08 decision 8 lists (trusted
  system commands for disconnects and turn timers, sequence numbers against duplicates,
  concurrent battles); `h3-game`'s surface as the adventure lane's game-orchestration draft gives it (points 1, 2, 6; SRV-Q6); long journals and the case for
  state saves measured. **In two parts** (the user's order of 2026-10-31, the map client lane's
  note; SRV-Q25): part 1 the whole game's wire, a session hosting one game in-process and its
  per-viewer record, so that a golden adventure replay becomes a record (done 2026-11-12, its
  checkpoint passed the same day, SRV-Q28; `E16-archive.md`); part 2 the rest, refined
  2026-11-12 into three increments (SRV-Q29): 2a time-free seats (closed 2026-11-13, SRV-Q30),
  2b time (closed 2026-11-14, SRV-Q34), 2c spectators and long journals (closed 2026-11-15,
  SRV-Q38). **M5 done 2026-11-15**, and with it E16's milestones; each increment's scope,
  tasks and review list in `E16-archive.md`, the done tasks in `E16-log.md`.
- **M6 Discovery** (refined 2026-10-13, SRV-Q23, ADR-0021; done 2026-10-13, its checkpoint passed
  the same day, SRV-Q24; `E16-log.md`): the server keypair and the signed
  welcome, the server card and `Describe`, peers in the configuration, the peer fetch with its TLS
  client and bounds, `ListPeers` with the vouching chain, signed lists of servers from files; a
  client-side server browser is the client lane's (the record of what it needs goes to CLT);
  mDNS later, with it.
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
- **Later:** native TLS (the TLS client's crates serve it too), mDNS on the LAN (with the
  client lane's server browser), agent seats with the sim encodings for an external policy process (the user, 2026-10-13: once the RL
  agent is in the works, better in training), signed game results (the server's key signs each
  verified result and its replay's hash: records anyone can check, tournaments across servers; the
  user, 2026-10-13), the web portal's operator role (E21) and packaging (E22),
  content delivery, an embedded store if needed, state saves across upgrades once ADR-0004's
  save format exists, address resolution by key through a DHT if vouching no longer scales.
  From the lane's inbox (moved 2026-11-14, verbatim; the user at T24: each waits until it
  shows in practice):
  - 2026-10-13 (the battle lane, E04c T2b; its `cross-lane` pull request): protocol v28 maps the observation's special battlefield and anti-magic flag and lists the battlefields in the key tables (done there). The server draws a hosted scenario's obstacles with `generate_obstacles(terrain)` (`game.rs`); a scenario that names a battlefield needs `h3_battle::generate_setup_obstacles` (none does yet).
  - 2026-10-13 (M6 T3; **later**, with 1.0's version rules): a peer that runs another protocol version answers the fetch's hello with `Goodbye { Protocol }` and is skipped, logged; its card says its version, but the server cannot read it. Fetch another version's card once hellos negotiate versions.
  - 2026-10-12 (after T8; **later**): a ranked game over whose result did not write (its ladder's log failed) keeps its journal, but its players may play another match on the ladder before the next start rates it, after the newer game. Keep its players out of the ladder until then if logs ever fail in practice.
  - 2026-10-11 (M2 T5b; **later**, M4's refinement: the server's own bots send no messages): a separate rate for automated clients: an operator raises `messages_per_second` and `messages_per_address` meanwhile.
  - 2026-10-11 (M3's review; **later**): the player log's readers (every login, the games' lookups of display names and preferences) wait behind a write's sync under its one lock; `account_changes_per_address` bounds the writes. Split the lock (a read lock for the accounts, the file's own for the writes) if logins stall under load.
  - 2026-10-11 (M3 T3; **later**): the lobby shows a seat's display name as it stood at the seats' last change: a rename during a game shows at the game's next seat change or restart. Refresh the games' names on a rename if players notice.
  What M5 left out (SRV-Q29; its "Not in part 2" in `E16-archive.md`): concurrent battles,
  removing a player and a game's end (E10), computer players on the map (E13), ranked whole
  games, the attack and shot previews (the client lane's 2026-11-04 request, in the lane's inbox).

## Review list for the M7 checkpoint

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

## Closed milestones' tasks, exit criteria and review lists

Moved to `E16-archive.md` (verbatim; the checkpoints SRV-Q12, -Q16, -Q18, -Q22, -Q24, -Q28, -Q30, -Q34 and -Q38 passed; the done tasks in full: `E16-log.md`): the task lists of M1 to M6 (M5 by its part 1 and its increments 2a to 2c), their exit criteria, and the review lists of their checkpoints. Read a review list when a decision cites it (`git grep -n 'F-4' docs/epics/E16-archive.md`).

## Autonomy contract (confirmed by the user, 2026-10-09)

- **Agent decides, marked provisional:** crate-internal structure, names, the test layout, log
  format and texts, the thread and channel layout, the headless test client, token encoding,
  file names in the data directory, the snapshot cadence of the logs.
- **Queue for the milestone review:** the message schema inside the accepted ADR, the record
  and journal formats, the configuration format, a light dependency (`getrandom`, a logging
  facade), a dependency on `h3-cli`'s library for the replay file writer (since 2026-11-09
  `h3-files`, the user's crate for the files), the Glicko-2 constants, the matchmaking window, the checkpoint interval of the journal, the
  default of the shadow-instance option.
- **Stop the line:** seams and contracts, the engine API the server calls (a spectator viewer,
  `h3-game`'s surface), a second runtime, more `tokio` features or an HTTP framework, a TLS
  stack, the crypto crates, a database or
  embedded store, licence doubts, changes to ADR-0008's model, anything in another lane's
  paths, logic-crate dependencies beyond `serde` and `serde_json`.

## Questions (answered 2026-10-09)

The full record is in `docs/OPEN-QUESTIONS.md`, "Answered". In short: SRV-Q1 loopback and LAN
until M3; Q2 seat tokens until M3; Q3 the headless test client, then the client lane's viewer
(the record-file proposal is in the client queue's inbox); Q4 a battle spectator viewer before
M2 (battle queue's inbox); Q5 `tokio` for connections, a thread per game, JSON in the default
enum form; Q6 the `h3-game` needs already covered by the adventure lane's game-orchestration draft; Q7 M0 now;
Q8 the password-derived keypair as direction; Q9 plain files; Q10 M4 before M5; Q11 the web of
trust as direction.

## Risks

- A new engine variant breaks `h3-protocol`'s build (ADR-0018 point 5 as amended): the battle
  lane adds its arm in the same pull request (label `cross-lane`) or the server lane maps it
  first; the global HANDOFF names the trap.
- A logic-gated protocol crate needs `serde_json` in `alloc` mode and no `std` tokens: M0
  checked that `check-arch` accepts a logic adapter and that `serde_json` builds with `alloc`
  only; if the coverage gate fights it, fall back to a plain adapter crate (queue for review).
- Two lanes need shared PRs for new crates at the same time: sequence M0 with E08 T2.
- Long adventure games make long journals: restore and verification re-run them; measured in
  M5, state saves are the remedy if it matters.
- An engine upgrade voids open games: a drain mode and operator guidance; state saves later.
- Ladder abuse (smurfing, collusion, result farming) has no complete technical answer;
  verified journals, seat binding and rate limits cover the cheap attacks; the rest is the
  operator's.
- A connected player can stall a ranked battle (SRV-Q19): M4 has no turn timer; the game's
  rules bring one (`h3-game`, M5). Until then a ladder's operator hears of it from players.
- Information leaks through channels the engine does not model (message timing, sizes):
  bounded by per-viewer sequence numbers and projection; timing stays out of scope for now.
