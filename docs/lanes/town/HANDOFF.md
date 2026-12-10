# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 8 closed (T10, T20, T30, T41, T51, T61, T72, T85;
  `E09-archive.md`, design notes Parts A to J). **Increment 9**, E09's last: refined at T85
  (`TWN-Q51`, decisions 314 to 319), surveyed and designed at **T86** (`TWN-Q52`, decisions 320 to
  331: the survey `docs/rules/surveys/E09-last-rules.md`, the design note's Part K §161 to §176, the
  ADRs amended by T87's `shared/` #1608). The user's rule (decision 323): every rule for a computer
  player is a slip under AI-QUIRK-1's flag or fairness with its own flag; the every-second-day build
  is the policy's, not the engine's (324). **T87, T88, T89a, T89b1 built** (T89b1: the gate's
  computer form TWN-CGT-002, `TWN-QUIRK-38` with T-50, `-39`; the market's three blind re-reads
  done, all as the survey). **Next T89b2** (the market's slips of `TWN-QUIRK-38`: the lot, the
  price, T-47; the policy switched; the re-records; `cross-lane` agreed; its queue entry), then
  T90 (the town screen's query and `Switch`), T91a to f (E18's tree), T92 (the audit closing E09). Each build `cross-lane` with
  the user's consent at its start; a couple of small tasks or one bigger one a session (the user,
  T86). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-18`, `-23` (a pack's
  type-6 specialty), `-25` (the taverns' rumours), `-26` (the puzzle's pictures).
- **Open pull requests:** `town/e09-t89b1`'s (`cross-lane`: adventure's `h3-map` plans' oracle);
  watch it until it merges.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v6**: T88) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v14**: T88, v13 E31 T5h's; the goldens'
  town hash 0xed238c762afb4af9), both in `h3-towns`; the adventure lane's (game state hash **v49** (T88), map
  import **v38** (T87), adventure part **v32**, adventure state hash **v34**), the env's action encoding
  (**v30**, T82b), the protocol's (**v138**, E24 M6 T5c1; v137 T88) and the replay format (**v39**, T82a) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 90 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86, `TWN-QUIRK-40`'s at 88,
  `TWN-QUIRK-42`'s at 89; `faithful`'s core hash 0x068bfd0b307f4466).
- **Ids** (next): questions `TWN-Q53`; decisions 332; quirks: next new `-43` (`-38`, `-39` entered at
  T89b1, `-38`'s market half T89b2's; `-37` at T88, `-41` at T87, `-40` and `-42` at T89a; `-34` unused); stubs `TWN-STUB-31` (`-28` to `-30` assigned to
  the tree); experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk candidates
  `T-54`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-10 — T89b1: the gate's computer form, the market's blind re-reads

Baseline: CI on `master` b6f3b34 (the setup's full verify stopped, then lost to a VM restart). 57
files staged from the PC. The user: T89b cut in two, T89b1 (§166 built, §165's three blind
re-reads) now, T89b2 (the market built) next; `cross-lane` consent for adventure and ai.
`town/e09-t89b1`. Checks: the log's T89b1 entry.

### 2026-12-10 — T89a: the two fairness flags, the capture's clear, the town exchange

Baseline: CI on `master` b544cd8 (T88's merge; the setup's full verify stopped). 57 files staged
from the PC. The user: T89 cut in two, T89a now (the flags, §164, §167), T89b next; `cross-lane`
(adventure; battle and server in the `shared/` part). `shared/e09-t89a` (#1622) then
`town/e09-t89a`. Checks: the log's T89a entry.

### 2026-12-10 — T88: the town's names

Baseline: CI on `master` d4e200b (T87's merge; the setup's full verify stopped to free the CPUs).
57 files staged from the PC (the skill's list). The user: T88 whole (no cut), `cross-lane`
(battle, adventure, server, map-client). Branch `town/e09-t88`. Checks: the log's T88 entry.
