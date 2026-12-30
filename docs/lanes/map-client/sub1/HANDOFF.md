# Map client sub-lane 1 (`map-client-sub1`, E24's last task) — HANDOFF

Read after `docs/HANDOFF.md`, in place of the lane's (`../HANDOFF.md`), whose ownership, writer, engine side, checkpoints and
autonomy contract bind here: read those four there once. A temporary sub-lane beside the lane
(`docs/08-work-process.md`, "Sub-lanes"): the lane's paths, checks (`--scope map-client`, `check-lane --lane map-client`) and consents, one
agent at a time. Tasks: `QUEUE.md` here. Traps: `../TRAPS.md`, by area. Budget: the lane HANDOFF's.

## Current state

- **Position:** "The last task" of `docs/epics/E24-map-client.md` (everything open of E24 that no milestone holds, L1 to L12) is built whole, by several
  agents in parallel, by the user's instruction of 2026-12-28. **L1, L2, L3, L5, L7, L8, L9 and L10** are the first pull request, #1881
  (`map-client/e24-last`); **L4, L6, L11, L12, the second halves of L5, L8 and L9 and the reviews' findings** the second (`map-client/e24-last-b`). What each
  did and left: the epic, one line each; the record: `docs/epics/E24-log-last.md`; the design: `E24-design-last.md` (§9.<increment>0 on).
- **Next step:** the user merges the second pull request; then the third (`map-client/e24-soak`, on top of it): five faults the soak found that stop or
  falsify a game, older than the last task or in both halves (the second's body names them).
  M8 is closed (#1887); E24 closes after the third and L13, M8's stubs (the epic; held by nobody yet).
- **To start:** `scripts/sandbox-setup.sh --lane map-client`, the original data staged (every recording and `drawn` need them; CI has
  none), then `cargo xtask verify --scope map-client --summary`. The harness's runbook: `clients/capture/README.md`.
- **Branches:** `map-client/e24-last-l<n>`, joined on `map-client/e24-last` and `-b`. An engine, wire or server change is `cross-lane`, consented for the
  whole list; one protocol version a pull request, taken at the join.
- **Next free ids:** by increment, the table "The run's ids" of `E24-log-last.md`. Protocol **v173** (v171 the first pull request's), game state hash v52,
  map import v45, replay format 47, the computer's policy v46, its memory v27.
- **What M6 leaves that binds here** (`E24-archive.md`, "M6"; the design `E24-design-m6.md`, by section):
  - *Faithful to the original* (`docs/08-work-process.md`): a known difference is built, a stub or the user's answer, never a remark in a
    list. No milestone closes with one open.
  - What a window shows is the engine's view or a query's answer, never a client table; a dialog both viewers show lives in
    `h3-ui`; a window's commands go through the session (`h3_map_client::host`), so a server's game has them too.
  - A right press's popup has its path (`h3_map_view::timeline`'s `popups`, `popup_play`; §6.58): L3 adds to it. The creature
    dialog has one path for every window, the specialists' Upgrade with it (`creature::open_away`, `creature::specialty`; §6.71): L10 uses it.
  - An artifact on the pointer goes back where it was picked up at every close; a loaded game asks nothing of its start (§6.70).
  - The hand kits' sources and the audit of the review lists are on the branch `map-client/e24-m6-t9-review`
    (`docs/lanes/map-client/review-m6/`, not for merging): `m6b/dryrun.py` plays two windows side by side.
- **Other lanes:** `CLT-S2` (the client lane's queue) can begin: L2 is in, the save holds the computers. What each lane must know is in its inbox
  (2026-12-29 and -30).
- **Open pull requests:** the last task's second (`map-client/e24-last-b`; the first, #1881, is merged), and #1890 (ADR-0017's text, for the user).

## Standing traps

`../TRAPS.md`: read the group of the area. For every session: the queue of Wine and compile jobs, `h3map.py drawn`'s binaries, two client
merges within a minute, protocol numbers taken last, the server's stops.

## Recent sessions

- **2026-12-28 and -29, the twelve increments built and joined** (a lead, builders and reviewers in parallel, an integrator): two pull requests. **Worth
  keeping:** two lanes built the same thing twice in one night (the town list, the obstacles): look at `master` before a build another lane could want.
- **2026-12-28, M6 closed and the list made** (one worker): the specialists' Upgrade built (§6.71), M6 archived, "The last task" compiled from
  every stub, answered question and review list left. **Worth keeping:** a stub's text can be older than the code, and the ledger's rows
  too: look at the code before planning by them (`MCL-STUB-7`'s begins with screens built long ago).
