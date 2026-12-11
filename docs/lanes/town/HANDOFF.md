# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns): increments 1 to 8 closed (T10, T20, T30, T41, T51, T61, T72, T85;
  `E09-archive.md`, design notes Parts A to J). **Increment 9**, E09's last: refined at T85
  (`TWN-Q51`, decisions 314 to 319), surveyed and designed at **T86** (`TWN-Q52`, decisions 320 to
  331: the survey `docs/rules/surveys/E09-last-rules.md`, the design note's Part K §161 to §176, the
  ADRs amended by T87's `shared/` #1608). The user's rule (decision 323): every rule for a computer
  player is a slip under AI-QUIRK-1's flag or fairness with its own flag; the every-second-day build
  is the policy's, not the engine's (324). **T87 to T89b2 built** (T89b1: the gate's computer
  form TWN-CGT-002, `-39`; T89b2: the computer's market TWN-MKT-006, `TWN-QUIRK-38` complete).
  **T90a built** on `town/e09-t90` (pushed, **no pull request**: the user cut T90 in two, one
  branch and one pull request): the town screen's facts asked (TWN-VEW-008, `h3_game::town_screen`,
  `GameQuery::TownScreen`, protocol v139). **Next T90b on the same branch** (`TownCommand::Switch`,
  §168.3: the command, `guild::switch`, the listing, the wire on v139, the replay word and format
  v40 with every golden's `format` line, `h3-map`'s plans' oracle; `cross-lane` server, adventure
  agreed for T90), then the one pull request (`cross-lane`; the inbox notes of T90a are on the
  branch), then T91a to f (E18's tree), T92 (the audit closing E09). Each build `cross-lane` with
  the user's consent at its start; a couple of small tasks or one bigger one a session (the user,
  T86). Waiting elsewhere: `TWN-STUB-8` (the battle lane's inbox), `-13`, `-18`, `-23` (a pack's
  type-6 specialty), `-25` (the taverns' rumours), `-26` (the puzzle's pictures).
- **Open pull requests:** none; `town/e09-t90` holds T90a unmerged, `master` 0a067ce merged in (before T90b: merge `master`
  in, and if another lane took v139 meanwhile, renumber the protocol's).
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v6**: T88) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v14**: T88, v13 E31 T5h's; the goldens'
  town hash 0xed238c762afb4af9), both in `h3-towns`; the adventure lane's (game state hash **v49** (T88), map
  import **v38** (T87), adventure part **v32**, adventure state hash **v34**), the env's action encoding
  (**v30**, T82b), the protocol's (**v138**, E24 M6 T5c1; **v139** on `town/e09-t90`, T90a) and the replay format (**v39**, T82a) are bumped
  `cross-lane`. Shared: core ruleset hash **v55** (T76), pack format **v55** (E12 T4c), the quirk
  registry's 90 positions (`TWN-QUIRK-29`'s flag at 83, `TWN-QUIRK-36`'s at 86, `TWN-QUIRK-40`'s at 88,
  `TWN-QUIRK-42`'s at 89; `faithful`'s core hash 0x068bfd0b307f4466).
- **Ids** (next): questions `TWN-Q53`; decisions 332; quirks: next new `-43` (`-38`, `-39` entered at
  T89b1, `-38`'s market half at T89b2; `-37` at T88, `-41` at T87, `-40` and `-42` at T89a; `-34` unused); stubs `TWN-STUB-31` (`-28` to `-30` assigned to
  the tree); experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk candidates
  `T-54`.
  ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-11 — T90a: the town screen's facts asked

Baseline: `master` c4da3de (T89b2's merge; the setup's `verify-once` found it verified). 57 files
staged from the PC. The user: T90 cut in two on one branch, no pull request between; `cross-lane`
consent (server, adventure; the offered `shared/` security line already stood). `town/e09-t90`
pushed. Checks: the log's T90a entry.

### 2026-12-11 — T89b2: the computer's market

Baseline: CI on `master` 465df7a (T89b1's merge; the setup's full verify stopped). 57 files staged
from the PC. The user: T89b2 whole (the agent offered the arithmetic alone first); `cross-lane`
(adventure, ai: T89b1's consent). `town/e09-t89b2`. Checks: the log's T89b2 entry.

### 2026-12-10 — T89b1: the gate's computer form, the market's blind re-reads

Baseline: CI on `master` b6f3b34 (the setup's full verify stopped, then lost to a VM restart). 57
files staged from the PC. The user: T89b cut in two, T89b1 (§166 built, §165's three blind
re-reads) now, T89b2 (the market built) next; `cross-lane` consent for adventure and ai.
`town/e09-t89b1`. Checks: the log's T89b1 entry.
