# Server lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E16's milestones M1 to M6 are closed** (checkpoints SRV-Q12 to SRV-Q38; scopes, tasks and review lists in `E16-archive.md`, done in full in `E16-log.md`). **M7, a whole game's end and its leaving seats**, refined 2026-12-04 (SRV-Q39): T1 the inbox's triage (done, #1389), T2 a hosted game's end (done; **open pull request #1395**, `cross-lane`, CI running at the session's end: check it first, merge `master` in on a conflict), T3 the leaving seat (resign and a grace), T4 E18's setup on the wire, T5 the closure (`QUEUE.md`). **Next: T3** (or T4: independent). The inbox's other 20 notes wait for their triggers (the client lanes' wire requests, MCL questions the user has not answered, E21, SRV-Q19, a random-map game settled by SRV-Q40).
- **The TLS client** (ADR-0021 point 4, `peers::Tls`): rustls over graviola; no default features on a rustls crate (`ring`, `aws-lc` are not GPLv2-compatible; `cargo deny check` after a dependency change).
- **ADR-0018 point 5 as amended:** the mapping matches the engine's enums and the observation's structs exhaustively; a new battle variant or field fails `h3-protocol`'s build until mapped (global trap).
- **The 100 % gate** covers `h3-protocol` (logic); `h3-server` is an adapter outside it, tested end to end.
- **Versions** (`docs/08-work-process.md`): `PROTOCOL_VERSION` (`h3-protocol`, 103 since 2026-12-04, M7 T2: a whole game's end, `FetchReplay` answered, `GameReject::{NotOver, Unverified}`; 102 M7 T1: the answers that keep a window open bounded as map commands; 101 the town lane's E09 T70: `TownCommand::Upgrade`; 69 to 101 the other lanes' `cross-lane` mappings, each in `QUEUE-ARCHIVE.md`'s block of 2026-12-04; 68 the lane's own last, T24, SRV-Q38; bumped on every wire change, a field's new meaning or a message's new order too), `RECORD_FORMAT_VERSION` (`h3-protocol`, 5 since 2026-11-12, T11: a whole game's record may hold the start's `GameEvents`), `JOURNAL_FORMAT_VERSION` (`h3-server`, a battle's, 8 since BAT-GEO-002's rear hex; another format's journal is void at start), `GAME_JOURNAL_FORMAT_VERSION` (`h3-server`, a whole game's, `<data>/whole/`, 1 since T9a; T14's and T16's lines and T17's start clock additive; T23b's interval a game's own, in its first line).
- The lane owns (`lanes.toml`) `h3-protocol`, `h3-server`, `benches/server/` and E16's files. **Checkpoints** per milestone, under the autonomy contract below; a fresh reviewer agent checks each milestone before the user does.
- **Ids:** questions `SRV-Q<n>` (next SRV-Q41), quirks `SRV-QUIRK-<n>`, stubs `SRV-STUB-<n>`. ADR drafts go to `docs/lanes/server/adr-drafts/` and get a number when the user accepts them. Branches: `server/<task>`.

## Autonomy contract (confirmed by the user, 2026-10-09)

- **Agent decides, marked provisional:** the inner structure of the server crates, names, test layout, error texts, log format; anything a later task can change without touching another crate. Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency, a message shape inside an accepted ADR, a configuration format. List them in the milestone's review list (epic file) and go on.
- **Stop the line:** seams and contracts (`h3-contracts`, the engine API the server calls), heavy dependencies (beyond the decided `tokio` features, `tokio-tungstenite`, `ed25519-dalek` and `argon2` (SRV-Q17): another runtime, an HTTP framework, a TLS stack, other crypto crates, a store), licence questions, changes to the security model (ADR-0008), anything touching another lane's paths. Write the question (`SRV-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the wire types (`no_std`, serde forms, 64-bit integers), coverage, tests' clients and rates, and the games' threads, locks, journals and outboxes, accounts and ladders, discovery and the TLS client, Windows. Read it before touching `h3-protocol` or `h3-server`.

## Recent sessions

### 2026-12-04 — M7 T2, a hosted whole game's end (v103)

Baseline: `master` d59db23 (#1389 merged; the setup's run verified its code). No original data. The user: E16 next; asked for the seam, all of T2 in one go, and the seats kept bound after the end as a battle's. Built T2 (`E16-log.md`): the session's end (`over`, `Phase::Over`, the stopped timers, `FetchReplay`, v103), `whole/end.rs` (the journal re-run as the CLI verifies a replay, archived or void), the restart's edge, `tests/whole_end.rs` (three end-to-end tests). The security doc's two lines in the same pull request, `cross-lane` (the user). #1395 open at the end. Next: T3 or T4.

### 2026-12-04 — M7 refined, T1 the inbox's triage (SRV-Q39, SRV-Q40, v102)

Baseline: `master` 030bf47 (#1388; CI's run on it pending at the start, 732b74d's green; the setup's full local run restarted once by a VM restart). No original data. The user: "work through the server lane's inbox". 83 notes triaged: 63 archived, 20 wait (`QUEUE.md`); the user chose M7 (SRV-Q39: a game's end, the leaving seat by a resign and a grace, E18's setup, BAT-Q65's marks) and settled the random-map form (SRV-Q40). Built T1 (`E16-log.md`): a reviewer agent over v69 to v101 (no leak; the answers that keep a window open now bounded, v102; the fold's `GameOver` and a meeting; eight doc comments; `h3-server record`'s players' choices); the stop's flush (the flaky clock test). The shared part (the security doc's bound, BACKLOG's and the README's E16 row) in the same pull request, `cross-lane` (the user). #1389 open at the end. Next (a fresh session, the user): T2.

### 2026-11-14/15 — M5 T24, the queue cleared (SRV-Q38, v68)

Baseline: `master` 6b3087d (#931; CI green, the setup's run on the same code); `master` merged in at 35c628b (#937: the replay counts 89). No original data. The VM restarted twice (files kept). The user: "clear out the server lane's queue"; the waiting notes as chosen (the if-needed six into the epic's "Later", the battle lane's and E21's kept). Built T24 (`E16-log.md`): the end-to-end spectator test, the security doc; the inbox's eleven review notes checked by an agent (the fold gate's three new parts, four comments, a question to the town lane) and archived; 2c's reviewer: two major findings, three minor, two nits, all fixed or documented (SRV-Q38: the consent as (b), v68). The user merged #938 and closed M5 (and E16's milestones; BACKLOG in a `shared/` pull request). Next: nothing planned.
