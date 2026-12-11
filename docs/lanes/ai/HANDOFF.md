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
- **Open pull requests:** #1639 `ai/e31-t6b` (T6b); watch it until it merges. #1634 (T6a) merged 2026-12-10.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v29 (E09 T79b, `cross-lane`), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 26 (E31 T6b: the visit-once building's value, the
  visit's upgrades and its purchase of that building or the University) and memory encoding v20
  (`MEMORY_ENCODING_VERSION`, T6b: the upgrades' and the building's stages, the upgrade step)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q78, AI-QUIRK-7 (AI-QUIRK-1 reserved for the slips), AI-STUB-43 (-27
  the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-029,
  CPU-OBJ-016, CPU-PTH-008, CPU-PLN-010, CPU-WLK-013, CPU-TRN-007, CPU-TRD-006, CPU-ANS-014; the
  survey's §5.5 #89.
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
  `choose_fair`, the close); T6a and T6b done; **next T6c** (AI-STUB-22; the queue).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-11 — E31 T6b: the visit-once buildings valued and bought, the upgrades

- A cloud clone at `master` 6db9bff (#1634 merged); the PC's engine set staged at the start; the
  setup's baseline stopped (`master`'s CI the baseline). T6b whole (the user's choice over a
  split). AI-STUB-19 lifted (`towns::once_worth`, CPU-TWN-004: by the building's role, behind the
  hero's mark), AI-STUB-34 lifted (the visit's `Upgrades` and `Bonus` stages, CPU-TWN-027, -028;
  §5.5 #31's fixed side the University's gold test on what its cost leaves). `POLICY_VERSION` 26,
  memory v20. `computer-turns-towns-36` +0.39 % against `master` (the games). Sweep (both
  profiles, Normal and Impossible, 640 games to day 28): no problem. PR #1639.

### 2026-12-10 — E31 T6a: increment 6 refined; the siege's merged visitor, the town exchange

- A cloud clone at `master` b6f3b34; the PC's engine set staged at the start; the setup's baseline
  stopped (`master`'s CI the baseline). AI-Q77 (the user): increment 6 cut T6a to T6g, the stubs
  first, then the world's design with its checkpoint; T6a this session. AI-STUB-40 lifted (the
  split reads `merged_visitor`, CPU-ANS-012) and the inbox's AI-STUB-36 (the visit's exchange
  with the garrison hero above Easy where TWN-ROW-006 admits it, CPU-TWN-026); `POLICY_VERSION`
  25, memory v19. `computer-turns-towns-36` +0.24 % (inside the gate); the faithful sweep above
  Easy in `E31-log.md` T6a. PR #1634.

### 2026-12-10 — E31 T5i: the close of increment 5

- A cloud clone at `master` b544cd8; the PC's engine set staged at the start; the setup's baseline
  stopped (`master`'s CI the baseline) so the sweep ran alone. T5i whole in one `cross-lane` PR
  (AI-Q75). The sweep (both profiles, five difficulties, 160 maps, day 28; 83 minutes on two CPUs):
  no problem of any kind; mean turns S 12, M 37, L 57, XL 98 ms, the slowest game's means 37, 138,
  179, 256 ms, the worst turn 831 ms. A sub-agent audited the 24 open stubs read-only beside it
  (ten entries made current; -19, -22, -34, -40 ready). AI-Q76: the budget per size, increment 5
  closed, the ready stubs first in increment 6. No code changed (`E31-log.md` T5i).
