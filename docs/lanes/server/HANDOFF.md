# Server lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E22, packaging and hosting, is under way** (`docs/epics/E22-packaging-hosting.md`; the record: `E22-log.md`). Built on 2026-12-21/22: M2 (backup, restore, upgrade) and M3 (the image, the release's workflow) as far as an agent can; M1 (the archives) and M4 (the clients, the client lane's) wait for the user's Windows machine. Every package was built and tried on GitHub's Linux, aarch64 and Windows machines. **Nothing is published, no milestone closed.** Waiting for the user, in order: the epic's "What the user does" (Q2, SRV-Q43 to SRV-Q47, CLT-Q190; the two Windows starts; GitHub's settings). **Next for an agent:** M3 T4, the dry run, once `master` has the workflow (`QUEUE.md`); else E21 M1 T4.
- **Branch** `claude/adoring-clarke-bi2fzu`, **its pull request to `master` is open** (2026-12-22, asked for by the user; label `cross-lane`: server, client, map-client and shared paths). Watch it until it merges; keep it mergeable.
- **E16's milestones M0 to M7 are closed** (checkpoints SRV-Q12 to SRV-Q41; `E16-archive.md`, `E16-log.md`). **E21 M1 T4** (the web portal's one protocol step) is ready. The inbox's notes wait for their triggers (the client lanes' wire requests, MCL questions the user has not answered, E21's and E28's later milestones, SRV-Q19, a random-map game settled by SRV-Q40), the epic's "Later" for its deferred work.
- **The TLS client** (ADR-0021 point 4, `peers::Tls`): rustls over graviola; no default features on a rustls crate (`ring`, `aws-lc` are not GPLv2-compatible; `cargo deny check` and `packaging/notices.py --check` after a dependency change).
- **ADR-0018 point 5 as amended:** the mapping matches the engine's enums and the observation's structs exhaustively; a new battle variant or field fails `h3-protocol`'s build until mapped (global trap).
- **The 100 % gate** covers `h3-protocol` (logic); `h3-server` is an adapter outside it, tested end to end.
- **Versions** (`docs/08-work-process.md`): the workspace's `0.1.0`, not released yet; its `0.x` is **the engine's identity** (`engine.rs`: a journal of another one is void; `x` is raised whenever protocol, journals or rules changed since the last release, `packaging/release/versions.py`). `PROTOCOL_VERSION` (`h3-protocol`, **153**, the steps since M7's 107 the other lanes'; each step's meaning in `lib.rs`' notes, the other lanes' `cross-lane` mappings in `QUEUE-ARCHIVE.md`; bumped on every wire change, a field's new meaning or a message's new order too), `RECORD_FORMAT_VERSION` (`h3-protocol`, 5), `JOURNAL_FORMAT_VERSION` (`h3-server`, a battle's, 8; another format's journal is void at start), `GAME_JOURNAL_FORMAT_VERSION` (a whole game's, `<data>/whole/`, 3, 1 and 2 still read; additive lines raise nothing). Since E22 M2 `PLAYER_LOG_FORMAT_VERSION` and `LADDER_LOG_FORMAT_VERSION` (each 1, the first line of `players.log` and of a ladder's log; every older form stays readable) and `BACKUP_FORMAT_VERSION` (1).
- The lane owns (`lanes.toml`) `h3-protocol`, `h3-server`, `benches/server/`, `packaging/` but for `packaging/client/`, E16's and E22's files. **Checkpoints** per milestone, under the autonomy contract below; a fresh reviewer agent checks each milestone before the user does.
- **Ids:** questions `SRV-Q<n>` (next SRV-Q48), quirks `SRV-QUIRK-<n>`, stubs `SRV-STUB-<n>`. ADR drafts go to `docs/lanes/server/adr-drafts/` (one waits: `releases-and-engine-identity.md`, SRV-Q45) and get a number when the user accepts them. Branches: `server/<task>`.

## Autonomy contract (confirmed by the user, 2026-10-09)

- **Agent decides, marked provisional:** the inner structure of the server crates, names, test layout, error texts, log format; anything a later task can change without touching another crate. Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency, a message shape inside an accepted ADR, a configuration format. List them in the milestone's review list (epic file) and go on.
- **Stop the line:** seams and contracts (`h3-contracts`, the engine API the server calls), heavy dependencies (beyond the decided `tokio` features, `tokio-tungstenite`, `ed25519-dalek` and `argon2` (SRV-Q17): another runtime, an HTTP framework, a TLS stack, other crypto crates, a store), licence questions, changes to the security model (ADR-0008), anything touching another lane's paths. Write the question (`SRV-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the wire types (`no_std`, serde forms, 64-bit integers), coverage, tests' clients and rates, and the games' threads, locks, journals and outboxes, accounts and ladders, discovery and the TLS client, Windows, the operator's commands, the packages and the release. Read it before touching `h3-protocol`, `h3-server` or `packaging/`.

## Recent sessions

### 2026-12-21/22 — E22 built, M1 to M4 (no wire change; `claude/adoring-clarke-bi2fzu`)

The user: as much of E22 as possible in parallel; a coordinator, a worker per task, reviewers, two strangers with the archive alone. Baseline: `master` b86ddf6, one test of 217 failing at random. Built: the archives, `check`, `backup` and `restore`, the unit, the image, the release's workflow, the player's package (`E22-log.md`). Found and fixed in the server beside it: a game left the lobby before its files, a goodbye lost to a client's message, a stop that cut an answer off, a pause told before the lobby had it, a failed start that ended games; a command takes about 1 ms and not 45 (`TCP_NODELAY`). `package.yml` ran ten times on GitHub, the last (e9bdfeb) with all 16 jobs green. At 1d7eca4 the scoped verify passes but for `check-lane` (`cross-lane` by design), tests, coverage and `bench-check` included; `clients/scripts/check.sh` whole at 6565d1b (no client code since).

### 2026-12-21 — E22 refined (docs only; #1752, `claude/tender-volta-vs07os`)

In a session of its own, beside E21's, E28's and E32's refinements: five answers (SRV-Q42), M1 in the queue. Read in the code: a journal's restore does not compare the engine's version, though ADR-0018 point 12 voids on a changed engine (E22 M1 T2); the drain does not wait for whole games.

### 2026-12-04 — M7 T5, the closure (v107; M7 and E16's milestones closed)

Baseline: `master` 0c6892a (#1411 merged; the setup's run verified its code by CI's fingerprint). No original data. A fresh reviewer agent over T1 to T4: no major finding, four minor, four nits (`E16-log.md`, "M7 T5"). The user (SRV-Q41): finding 1 as (a), an oversized frame queued alone into an empty outbound queue (a long game's replay); the checkpoint passed, M7 closed; the shared docs in the same pull request, `cross-lane`. Built: the fixes (an owner away its grace handed over during its level-up hold, `HandedOver` only to the seat's own claim (v107), the stop's flush within one `LINGER`, the last human's resign tested end to end, the nits); M7 archived; the README's and BACKLOG's rows. The VM restarted once mid-verify. Next: the user's choice.
