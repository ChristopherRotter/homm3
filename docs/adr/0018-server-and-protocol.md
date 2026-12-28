# ADR-0018: Server and protocol — hosted games over a sans-I/O protocol core

- Status: Accepted (user, 2026-10-10, the E16 M0 checkpoint; directions from SRV-Q1 to SRV-Q11)
- Date: 2026-10-10
- Deciders: user; server lane sessions (E16 refinement, M0)
- Working detail (flows, messages, manifest, journal, integrity): [`docs/epics/E16-design.md`](../epics/E16-design.md); options and measurements: [`docs/epics/E16-server.md`](../epics/E16-server.md)

## Context

The engine is server-authoritative: untrusted clients send commands, a trusted session names the
actor, every client sees only its own projection (ADR-0004 point 10, ADR-0008). Training never
crosses a network (ADR-0011), so the server is no hot path: it serves play against bots and people,
the client lane's viewers and game records. Anyone should be able to run one (user, 2026-10-08):
one binary, few GPLv2-compatible dependencies, browser clients welcome. *Sans-I/O*: pure functions
from inputs to outputs, with sockets, clock and files outside.

## Decision

1. **Two adapter crates, split sans-I/O.** `h3-protocol` holds the *published language* (wire
   messages, their encoding and bounds, the mapping to and from engine types) and the *session
   core* (seats, opaque tokens, sequence numbers, the authoritative loop over one game), pure
   functions of their inputs and a `now` the caller passes. It is a logic crate (`no_std` +
   `alloc`, `check-arch`, the 100 % gate), so the decoder at the trust boundary is panic-free.
   `h3-server` is the shell: sockets, clock, OS randomness, files, configuration, bot seats.
2. **Transport: WebSocket** (`tokio-tungstenite`), one connection per client, one message per text
   frame. No HTTP API (lobby and ladder are messages too); no TLS on the serving side (a reverse
   proxy); outbound, the peer fetch's TLS client (ADR-0021 point 4, amended at E16 M6's refinement).
3. **`tokio` for the connections, an OS thread per game** (SRV-Q5). A task per connection waits on
   socket, outbound queue and idle timer; each game's engine runs single-threaded on its own OS
   thread, never on the runtime's workers; channels are bounded, a connection whose outbound queue
   is full is dropped. Features `rt-multi-thread`, `net`, `time`, `sync`, `macros` and, for the
   graceful shutdown, `signal` (SRV-Q12 (c), amended at E16 M2 T5a) only. The transport is one
   internal trait; the session core knows no runtime.
4. **JSON in serde's default, externally tagged enum form** (`{"Move":{...}}`): struct variants,
   `deny_unknown_fields`, no `tag`, `untagged` or `flatten`, so the same types encode in a
   non-self-describing format (`postcard`, negotiable later). Integers only; 64-bit values as
   strings; bulk data as packed arrays. One `PROTOCOL_VERSION` in the hello, bumped on every
   change; before 1.0 a server accepts exactly its own. The sim's encodings are not the client
   format (an *agent seat* may request them later).
5. **The wire types are the protocol's own.** Only `h3-protocol`'s mapping module knows both
   sides; its matches on the engine's enums are exhaustive, so a new engine variant fails
   `h3-protocol`'s build until its wire variant and arm exist (amended 2026-10-10). Messages
   carry dense handles; keys are in the manifest. *Amended 2026-11-09 (E16 M5 T0; the user,
   SRV-Q25):* the whole game's types are mapped the same way: `h3-game`'s, `h3-adventure`'s and
   `h3-towns`' enums and observation structs, so a variant or field the adventure or town lane
   adds fails the build until mapped (the adding pull request maps it, `cross-lane`, or the server
   lane first).
6. **Identity is the seat of the connection**, never a payload field (commands name no side or
   player). A seat is taken, and re-taken after a disconnect, with a server-issued token (128 bits
   of OS randomness); accounts bind seats later (identity ADR); bot seats are the server's.
   *Amended 2026-10-12 (E16 M3 T5):* since M3 T3 a seat a logged-in connection takes belongs to
   its account (ADR-0019 point 1), re-taken by the account alone and by no token.
7. **Everything outbound is projected per viewer** with the engine's `observe` and `project`.
   Spectators come with the battle's spectator viewer (before M2, SRV-Q4). Sequence numbers are
   per viewer. *Amended 2026-11-09 (E16 M5 T0):* a whole game's viewers are its players
   (`h3_game::Viewer::Player`), a spectator once `h3_game::Viewer` has one (additive, the adventure
   lane's); whether a player's view stays current by a diff of its observation or by events only
   is M5 T1's measurement (SRV-Q25: the diff only if really cheap). A command is acknowledged by the client's own sequence number: `Accepted` or
   `Rejected { code }` (the engine's error variants; text is the client's).
   *Amended 2026-12-22 (E24 M6 T9; the user):* a session tells the engine that its game is a network
   game (`GameState::networked`), so that a meeting of two humans' heroes is open to both
   (GAM-TEM-005); a seat out of its turn is then taken while its player acts there.
   *Amended 2026-11-14 (E16 M5 T21a, SRV-Q35, SRV-Q36; replaces "a spectator once
   `h3_game::Viewer` has one"):* a whole game's spectator sees every player's view: each player's
   messages as its seat is sent them (never a token), each named by its player and numbered in
   the spectator's own sequence; what a player is sent does not depend on whether anyone watches.
   The game's creator opens it to spectators before the start (closed by default; the lobby shows
   it, so taking a seat agrees to it), within the server's limit per game; a ranked game never;
   live, no delay; nothing of a spectator is journaled. A hosted battle's spectator keeps the
   battle's spectator viewer (SRV-Q4). *Amended 2026-11-14 (E16 M5 T24, SRV-Q38):* the host's
   change before the start is told to every other player, and each seat's join names the setting,
   so that a seat which does not agree leaves before the start.
8. **Hidden information** (into `docs/06-security.md` in M1): the game seed is 64 bits of OS
   randomness, never derived from or revealed by anything a client sees; random obstacles come
   from a separate throwaway seed and enter the setup as pieces; seeds, RNG state, state hashes and
   tokens never reach a client or a log; the replay (ADR-0004 point 9) reaches no one before the
   game ends; before, a viewer may fetch its *record* (its own message log). *Amended 2026-10-11
   (SRV-Q15, E16 M2 T5d):* once a game ended and verified, its replay is public: any client lists
   the server's archive and downloads it without a game; a game whose host closed it to spectators
   is archived unlisted, for the operator. *Amended 2026-10-12 (E16 M3 T5; the user's SRV-Q17,
   ADR-0019 point 2):* so is a game one of whose seated accounts opted out of the listing.
   *Amended 2026-12-05 (E24 M8 T2; the user, from the map client lane's draft
   `docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`):* a whole game's map is
   revealed to each viewer as it discovers it, every game's alike (the server's offers too): its
   pictures (ADR-0020 point 8) with a tile when the viewer first sees it, an object's template
   with the first object it sees that uses it, each template told once; nothing of a tile or an
   object it has not seen. No client gets the map's file while the game runs. After the game's
   end a host's custom map is served on request to whoever may fetch the game's replay; a shipped
   map (known to the server by a committed table of the shipped maps' names and content hashes)
   never is: the replay names it, and a client resolves it from its own installation by its hash.
   The host's own client knows its whole map, as the original's host does. *Amended 2026-12-08
   (E24 M8 T3b; the user's MCL-Q62 (a) and Q84 (a), the map client lane's):* the map's own texts
   (Pandora's Box's, a guarded object's message, a sign's, an event's, a timed or a town's
   event's) reach a viewer with the event or the question that shows them, never before, bounded
   per text and per message; a guards' question names its guards' first stack only where the
   original's does (a guarded artifact's without a text). *Amended 2026-12-09 (E24 M8 T4b; the
   user, for the map client lane's runner):* the operator may pin a `[[map]]`'s or
   `[[host_rules]]`' game and computer seeds (`seeds`) for a test or kit server, so that its games
   repeat; none by default, and the server warns at its start for each that does: such games are
   known to whoever knows the configuration, never to a client by the wire.
9. **Bounds, all configured:** frame size, messages per second per connection, one command in
   flight per seat, connections in total and per address, idle timeout. Decoder and session core
   are property-tested on arbitrary input and on mutated valid messages (*amended 2026-10-11*,
   SRV-Q14: mutation tests on the stable toolchain; a coverage-guided fuzzer, `05-testing.md`,
   when a deeper parser needs one).
10. **One ruleset per game: the server's.** Clients run no rules in a hosted game. The *manifest*
    sent at join names the content (the replay header's fields) and carries the handle-to-key
    tables; a client previews with its own ruleset only when its hash equals the manifest's. The
    server never trusts a client-computed value.
11. **The server adds no rules.** It loads packs and scenarios as the CLI does and calls `apply`,
    `legal_commands`, `observe` and `project`; rules, rewards and encodings stay where they are.
    *Amended 2026-12-05 (E24 M8 T2; the user):* besides its `[[map]]` offers (tests, ranked
    play), the server loads a whole game's map from the game's host: the bytes of a map file of
    the host's own or of a random map its generator wrote, uploaded before the game is created in
    pieces within the frame bound, the whole within the server's configured bound (by default
    `h3_map::Limits`), parsed and imported under a ruleset the server's configuration allows for
    hosts' maps (none named: hosts' maps refused). The upload is untrusted input: any refusal (a
    bound, the parse, the import, the ruleset's check, a setup the map cannot start) refuses it
    whole, with no game and nothing stored or journaled. The map's identity is its content hash
    and the import's version, as an offer's. A game from a host's map is never ranked.
    *Amended 2026-12-08 (E24 M8 T2c3b; the user, at the task's cut):* the file's default bound is
    1 MiB, below `h3_map::Limits`' 4 MiB (the largest real map seen is 480 KB), so that its fetch
    after the game (point 8) goes back whole in one frame within the outbound queue's bound (point
    9); the configuration refuses a file bound whose frame would not fit that queue.
12. **Journal, restore, integrity.** Every accepted command is appended to the game's journal and
    synced before it is acknowledged; the journal (header, seed, setup, commands, a state hash
    every N commands) is the replay in progress. Restart and resume re-run it (exact by ADR-0003);
    a journal whose engine or content identity changed ends the game void. A result counts only
    after a fresh re-run matched every recorded hash; a shadow instance is an option.
    *Amended 2026-12-05 (E24 M8 T2; the user):* a host's map is stored under its content hash in
    the server's data folder, deleted with the game's journal under the operator's retention; the
    journal names the map by that hash (a journal format bump), restart, resume and verification
    read it there, and a game whose stored map is missing or differs ends void.
    *Amended 2026-12-22 (E24 M8 T9, review R2-1):* the stored file and the journal name the map by
    the SHA-256 of its bytes (the whole journal's format 3); a journal of format 2 still reads its
    map under the content hash. The content hash stays the map's identity in replays and on the
    wire. A restore compares the rebuilt game's state hash with its journal's first line before the
    re-run.

## Consequences

Clients speak documented JSON, and engine churn reaches the wire only through the mapping; the session core
is deterministic, scripted-client testable and gets a workload under `benches/server/`; "same
content for everyone" holds by construction; a crash costs a re-run, no state serialization exists.
Costs: a mapping to maintain, in step with every new engine variant; an async shell (cancellation, back-pressure); hundreds of games per
server (a thread each); a sync per command; long journals re-run on restore (state saves later); a
handle-to-key table for every content kind.

## Alternatives considered

Std threads with blocking I/O (a `tungstenite` socket has one reader-writer thread, so every
connection polls; `tokio` costs 11 crates and no build time, SRV-Q5). An HTTP framework (heavy,
not needed). Plain TCP or QUIC (no browsers; QUIC brings TLS). A binary format first (premature).
Internally tagged JSON (no binary codec can decode it). Serde on the engine's types (the wire
follows every internal change). Wildcard arms to an `Other` variant (the first point 5): arms no
test can reach while every variant is mapped, so a coverage exclusion, and clients that must
handle an unknown kind. Lockstep clients (excluded by ADR-0004; lets
different content diverge). Serializing live state (a second format, when the journal suffices).

## Revision history

- 2026-10-10: point 5 amended (E16 M1 T1; the user): exhaustive matches instead of wildcard arms
  to `Unsupported` and `Other`, which could never run while every variant is mapped and needed a
  coverage exclusion. A new engine variant now fails the build until it is mapped; the
  consequences and alternatives follow.
- 2026-11-09: points 5 and 7 amended (E16 M5 T0; the user, SRV-Q25): the whole game's types
  mapped exhaustively as the battle's; a game's viewers are its players.
- 2026-12-05: points 8, 11 and 12 amended (E24 M8 T2: the map client lane's draft
  `docs/lanes/map-client/adr-drafts/0020-amendment-map-from-host.md`, accepted by the user with
  its three questions answered; folded in 2026-12-06): a whole game's map from its host, uploaded
  as untrusted input and kept with its game; its pictures revealed to each viewer as discovered;
  after the end a custom map served with the replay, a shipped one resolved by its hash. The
  draft keeps the context and the alternatives weighed.
- 2026-12-08: point 11 amended (E24 M8 T2c3b; the user, at the task's cut: the map's bytes back
  in one frame, offered against pieces the client pulls or the server pushes): a host's map file
  1 MiB by default, within the outbound queue's bound.
- 2026-12-22: point 7 amended (E24 M6 T9; the user: the original's network meeting).
