# Server lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **E16's milestones M0 to M7 are closed** (checkpoints SRV-Q12 to SRV-Q41; scopes, tasks and review lists in `E16-archive.md`, done in full in `E16-log.md`). M7 (a whole game's end, its leaving seats, E18's setup on the wire) closed 2026-12-04 at T5 (SRV-Q41): the reviewer's fixes (v107) and the README's and BACKLOG's rows are in **the pull request of branch `claude/trusting-wozniak-jej4qc`** (`cross-lane`: the security doc, the rows): check it first, merge `master` in on a conflict. **Next: nothing planned**; the user chooses the next block. The inbox's 19 notes wait for their triggers (the client lanes' wire requests, MCL questions the user has not answered, E21, SRV-Q19, a random-map game settled by SRV-Q40), the epic's "Later" for its deferred work.
- **The TLS client** (ADR-0021 point 4, `peers::Tls`): rustls over graviola; no default features on a rustls crate (`ring`, `aws-lc` are not GPLv2-compatible; `cargo deny check` after a dependency change).
- **ADR-0018 point 5 as amended:** the mapping matches the engine's enums and the observation's structs exhaustively; a new battle variant or field fails `h3-protocol`'s build until mapped (global trap).
- **The 100 % gate** covers `h3-protocol` (logic); `h3-server` is an adapter outside it, tested end to end.
- **Versions** (`docs/08-work-process.md`): `PROTOCOL_VERSION` (`h3-protocol`, 107 since 2026-12-04, M7 T5: `Refused { HandedOver }` only to the seat's own claim; each step's meaning in `lib.rs`' notes, the other lanes' `cross-lane` mappings in `QUEUE-ARCHIVE.md`; bumped on every wire change, a field's new meaning or a message's new order too), `RECORD_FORMAT_VERSION` (`h3-protocol`, 5 since 2026-11-12, T11: a whole game's record may hold the start's `GameEvents`), `JOURNAL_FORMAT_VERSION` (`h3-server`, a battle's, 8 since BAT-GEO-002's rear hex; another format's journal is void at start), `GAME_JOURNAL_FORMAT_VERSION` (`h3-server`, a whole game's, `<data>/whole/`, 1 since T9a; T14's and T16's lines and T17's start clock additive; T23b's interval a game's own, in its first line; M7 T3's `Absent` and `Back` additive).
- The lane owns (`lanes.toml`) `h3-protocol`, `h3-server`, `benches/server/` and E16's files. **Checkpoints** per milestone, under the autonomy contract below; a fresh reviewer agent checks each milestone before the user does.
- **Ids:** questions `SRV-Q<n>` (next SRV-Q42), quirks `SRV-QUIRK-<n>`, stubs `SRV-STUB-<n>`. ADR drafts go to `docs/lanes/server/adr-drafts/` and get a number when the user accepts them. Branches: `server/<task>`.

## Autonomy contract (confirmed by the user, 2026-10-09)

- **Agent decides, marked provisional:** the inner structure of the server crates, names, test layout, error texts, log format; anything a later task can change without touching another crate. Mark it `provisional` (code comment or epic log).
- **Queue for the milestone review:** choices with a lasting cost that stay inside the lane: a light dependency, a message shape inside an accepted ADR, a configuration format. List them in the milestone's review list (epic file) and go on.
- **Stop the line:** seams and contracts (`h3-contracts`, the engine API the server calls), heavy dependencies (beyond the decided `tokio` features, `tokio-tungstenite`, `ed25519-dalek` and `argon2` (SRV-Q17): another runtime, an HTTP framework, a TLS stack, other crypto crates, a store), licence questions, changes to the security model (ADR-0008), anything touching another lane's paths. Write the question (`SRV-Q<n>`), stop that task and take the next independent one.

## Standing traps

Moved to `TRAPS.md`: the wire types (`no_std`, serde forms, 64-bit integers), coverage, tests' clients and rates, and the games' threads, locks, journals and outboxes, accounts and ladders, discovery and the TLS client, Windows. Read it before touching `h3-protocol` or `h3-server`.

## Recent sessions

### 2026-12-04 — M7 T5, the closure (v107; M7 and E16's milestones closed)

Baseline: `master` 0c6892a (#1411 merged; the setup's run verified its code by CI's fingerprint). No original data. A fresh reviewer agent over T1 to T4: no major finding, four minor, four nits (`E16-log.md`, "M7 T5"). The user (SRV-Q41): finding 1 as (a), an oversized frame queued alone into an empty outbound queue (a long game's replay); the checkpoint passed, M7 closed; the shared docs in the same pull request, `cross-lane`. Built: the fixes (an owner away its grace handed over during its level-up hold, `HandedOver` only to the seat's own claim (v107), the stop's flush within one `LINGER`, the last human's resign tested end to end, the nits); M7 archived; the README's and BACKLOG's rows. The VM restarted once mid-verify. Next: the user's choice.

### 2026-12-04 — M7 T4, E18's setup on the wire (v106)

Baseline: `master` 883adfd (#1408 merged; CI's run on it in progress at the start; the setup's full local run stopped, the scoped verify run instead). No original data. The user: all of T4 in one go; the security doc's line and the client workspace's five literals in the same pull request, `cross-lane`. Built T4 (`E16-log.md`): `[[offer]]`'s and `[[map]]`'s `ranking` and options, every compile through the setup (`game.rs`, `whole.rs`, `record.rs`), `GameOption` in the manifests, offers and card (v106), `tests/options.rs`; inbox notes to the client and map-client lanes (their compiles from a manifest). #1411 open at the end. Next: T5.

### 2026-12-04 — M7 T3, the leaving seat (v105)

Baseline: `master` bc0533c (#1395 merged; CI green on the commits before; the setup's full local run cut by a worker restart). No original data. The user: all of T3 in one go; the security doc in the same pull request, `cross-lane`. Built T3 (`E16-log.md`): `Resign` (the system's `HandOver` of the seat's own player, then `Goodbye { HandedOver }`), the grace (`hand_over_after`, `[limits] whole_grace_ms`, the stretch journaled as `Absent`/`Back`), a handed-over colour played by the host (turns ended, battle sides the computer's, no `GameTurn`, its seat refused), `tests/game_leave.rs`, `tests/whole_leave.rs`; `tests/clock.rs`' turn-clock test skips the stretch entries. Merged `master` 45b24b7. #1408 open at the end. Next: T4.
