# AI lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Opened 2026-10-18** (AI-Q1): the lane owns `h3-sim` (its `src/adventure/` too since E08 T45, but `replay.rs`), `h3-ffi`, `h3-cli`'s `src/ai/`, `python/`, `benches/ai/`, E05, E06 and E25; since AI-Q31 `h3-game`'s `src/computer/` and E31 (`lanes.toml`).
- **E05 closed 2026-10-20**: its record and design in `E05-log.md` (cited as §n), the
  environment as built in `docs/07-simulation-and-ai.md` §1.1.
- **E06 closed 2026-10-27** (AI-Q8; `docs/epics/E06-battle-ai.md`, record and design note
  `E06-log.md`, closed increments `E06-archive.md`; the pipeline as built:
  `docs/07-simulation-and-ai.md` §1.2): `t7-1` is the battle AI v1 and the baseline.
- **E25 refined 2026-10-27** (AI-Q10; `docs/epics/E25-battle-ai-v2.md`, record `E25-log.md`,
  closed increments `E25-archive.md`): the target is beating the faithful system actor, which
  trains no agent (ADR-0026 point 8 as amended); `system` the fair actor, `system-all-seeing` the
  target (C ABI v36). Increments 1 to 10 done; **`e25-structure-1` #2 the current best** (T29,
  AI-Q17: 0.511 ± 0.019 against the fair actor, 0.507 against the all-seeing one, the neutral set
  +0.302); increment 10's ceiling: +0.085 legitimately against the fair actor, #2 +0.026 of it.
  The run settings and the GPU's cap: `TRAPS.md`, Python. **Paused after increment 10** (AI-Q23):
  increment 11 is expert iteration when E25 resumes.
- **Open pull requests:** #1669 (`shared/e31-t6d`: ADR-0030 point 14, merges first) and the T6d one (`ai/e31-t6d`); watch them until they merge. #1666 (T6c2b) merged 2026-12-14.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v29 (E09 T79b, `cross-lane`), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 29 (E31 T6c2b: Town
  Portal, the exchange's war machine; 28 T6c2a's Castle Gate) and memory encoding v20
  (`MEMORY_ENCODING_VERSION`, T6b: the upgrades' and the building's stages, the upgrade step)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q83, AI-QUIRK-7 (AI-QUIRK-1 reserved for the slips), AI-STUB-44 (-27
  the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-029,
  CPU-OBJ-016, CPU-PTH-010, CPU-PLN-012, CPU-WLK-015, CPU-TRN-007, CPU-TRD-006, CPU-ANS-014; the
  survey's §5.5 #90, §5.2 #41.
- **E31 in progress** (the original's computer player; refined 2026-11-21, AI-Q22:
  `docs/epics/E31-original-computer-player.md`, record `E31-log.md`, closed increments
  `E31-archive.md`, the survey `docs/rules/surveys/E31-computer-player.md`, the design note
  `E31-design.md`; **ADR-0030** accepted 2026-11-25, AI-Q32). Increments 1 to 5 closed
  (2026-11-24 AI-Q31, 2026-12-01 AI-Q45, 2026-12-03 AI-Q51, 2026-12-07 AI-Q59, 2026-12-10 AI-Q76;
  scopes, task lists and each task's line in `E31-archive.md`). Increment 5 played whole games:
  the host and the env's seats (`h3_sim::computer::Host`), the server's handed-over colours, the
  sweep `h3 ai sweep` (1 600 games to day 28 without a problem), the Grail, trace T-B equal on
  days 1 to 7, the budget per map size (ADR-0030 point 13: each game's mean turn at most 50, 160,
  200 and 300 ms on S, M, L and XL, no turn over 1 s). **Increment 6** (the fair variant)
  refined 2026-12-10 (AI-Q77: T6a to T6g, the stubs first, then the world's design, the world,
  `choose_fair`, the close); T6a to T6d done (T6c cut by layer, AI-Q78; T6c2 by feature,
  AI-Q79; T6c2b's Town Portal by the engine's cast, AI-Q80; T6d the world's design, AI-Q82:
  `E31-design.md` §5, the ai lane builds it `cross-lane`, plain guesses first, T6e in four);
  **next T6e1** (the world's adventure map; the queue).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-15 — E31 T6d: the player's world designed; the checkpoint

- A cloud clone at `master` 4bf2c5b; the PC's engine set staged; docs only. AI-Q82: T6d whole,
  §5.2's 30 reads checked by five narrow sub-agents (port read sites, the projection's rule and
  field, a replacement), 10 more found (rows 31 to 40), five rows corrected. The design
  (`E31-design.md` §5): `GameState::world` in three parts, `choose_fair` the port on it with the
  human's fog (AI-Q41), the projection's ids kept, objects numbered anew, `TownId`s up to the highest
  seen, three properties. The checkpoint: the ai lane builds it `cross-lane`, plain guesses, T6e in
  four. ADR-0030 point 14 amended (#1669, shared). `check-docs` passes. PRs #1669 and the T6d one.

### 2026-12-14 — E31 T6c2b: Town Portal by the engine's cast; the exchange's war machine

- A cloud clone at `master` dff60b7; the PC's engine set staged at the start; the setup's
  baseline lost to VM restarts (`master`'s CI green). AI-Q80: the engine's cast now, the
  computer's form to the town lane's inbox. CPU-PLN-011 (the answer narrowed: the ground, below
  Advanced the engine's nearest town; AI-STUB-43), CPU-WLK-014 (the walk's first node, a walk short
  of points waiting a day); AI-STUB-22 lifted. AI-Q81: the inbox's war machine, §5.5 #89 fixed.
  `POLICY_VERSION` 29. `computer-turns-towns-36` −0.007 % against `master`. Sweep (640 games): no problem, 31 portal
  casts; Caught in the Middle's drops gone with the fix. Scoped verify: all pass but another
  lane's 4 coverage regions; the original-data step stopped (the sweep stands in).

### 2026-12-14 — E31 T6c2a: the Castle Gate, the computer's answers and the walk's jump

- A cloud clone at `master` 1a3b0f1; the PC's engine set staged at the start; the setup's baseline
  the light gates (`master`'s CI green). AI-Q79: T6c2 cut by feature. The searches' gate answers
  (CPU-PLN-010: one table a search, the threat fold's built gates) and the walk's purchases and
  jump (CPU-WLK-013, TWN-CGT-002); `POLICY_VERSION` 28; AI-STUB-22 narrowed to Town Portal.
  `computer-turns-towns-36` +0.37 % against `master` (the same games: the threat searches' team
  test now live), `reach-xl-144` +0.002 %. Sweep (640 games): no problem; 11 errands dropped in
  one game, a gap of the exchange's offer with war machines (the lane's inbox). Scoped verify: all
  pass but another lane's 4 coverage regions. PR #1656.
