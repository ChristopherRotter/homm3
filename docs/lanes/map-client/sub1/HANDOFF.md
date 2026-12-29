# Map client sub-lane 1 (`map-client-sub1`, E24's last task) — HANDOFF

Read after `docs/HANDOFF.md`, in place of the lane's (`../HANDOFF.md`), whose ownership, writer, engine side, checkpoints and
autonomy contract bind here: read those four there once. A temporary sub-lane beside the lane, which runs M8
(`docs/08-work-process.md`, "Sub-lanes"): the lane's paths, checks (`--scope map-client`, `check-lane --lane map-client`) and consents, one
agent at a time. Tasks: `QUEUE.md` here. Traps: `../TRAPS.md`, by area. Budget: the lane HANDOFF's.

## Current state

- **Position:** the sub-lane built M6 (the hero's screens), **closed 2026-12-28**. The user, that evening: "a fresh session for this lane will
  take on all of the open items." That is **"The last task"** of `docs/epics/E24-map-client.md`: everything open of E24 that no
  milestone holds, one list, L1 to L12. Nothing of it is begun. E24 closes after it and M8.
- **Next step: T0** (`QUEUE.md`), the list refined with the user. Its cut, sizes and order are the closing session's proposal, made from the
  stubs, the answered questions and the code, not measured. Then **L1**, the visits that tell nothing: the user met it himself.
- **To start:** `scripts/sandbox-setup.sh --lane map-client`, the original data staged (every recording and `drawn` need them; CI has
  none), then `cargo xtask verify --scope map-client --summary`. A viewer change first runs `h3map.py drawn` (about 45 minutes, both
  binaries built before: `../TRAPS.md`, "builds nothing"). The harness's runbook: `clients/capture/README.md`.
- **Branches:** `map-client/e24-last-<task>` (`map-client/e24-last-l1`), from `master`. An engine, wire or server change is `cross-lane`, with
  the user's consent asked at T0 for the whole list; a protocol number is taken last.
- **Next free ids:** questions **MCL-Q266** to Q269, Q292 to Q299, then Q500 to Q599; stubs **MCL-STUB-154** to -199; quirks
  **MCL-QUIRK-101** to -199. Its blocks: `docs/OPEN-QUESTIONS.md`, `docs/stubs.toml`, "map-client-sub1". The design notes go to a new
  `docs/epics/E24-design-last.md`, from **§9.1** (§1 to §5 are M1 to M5's, §6 to §8 M6's to M8's), the log to `E24-log-last.md`.
  Protocol **v168**.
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
- **Other lanes:** `CLT-S2` (the client lane's queue) waits for L2 and changes the same `save.rs`; L5's town list (done 2026-12-28, TWN-LST-001), L11's resources asked and
  obstacles wait for the town, ai and battle lanes (told in their inboxes). M8's agent changes `timeline.rs`, `play.rs` and `window.rs` too:
  merge `master` before each push.
- **Open pull requests:** none of the last task.

## Standing traps

`../TRAPS.md`: read the group of the area. For every session: the queue of Wine and compile jobs, `h3map.py drawn`'s binaries, two client
merges within a minute, protocol numbers taken last, the server's stops.

## Recent sessions

- **2026-12-28, M6 closed and the list made** (one worker): the specialists' Upgrade built (§6.71), M6 archived, "The last task" compiled from
  every stub, answered question and review list left. **Worth keeping:** a stub's text can be older than the code, and the ledger's rows
  too: look at the code before planning by them (`MCL-STUB-7`'s begins with screens built long ago).
