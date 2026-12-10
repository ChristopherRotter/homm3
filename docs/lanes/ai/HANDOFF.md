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
- **Open pull requests:** `ai/e31-t6a` (T6a; its number in this session's entry once opened); watch
  it until it merges. #1628 (T5i) merged 2026-12-10.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v29 (E09 T79b, `cross-lane`), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 25 (E31 T6a: the siege's merged visitor, the town
  exchange) and memory encoding v19 (`MEMORY_ENCODING_VERSION`, T6a: the exchange's stages) (`docs/08-work-process.md`,
  "Versions"). Next ids: AI-Q78, AI-QUIRK-7 (AI-QUIRK-1 reserved for the slips), AI-STUB-43 (-27
  the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-027,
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
  `choose_fair`, the close); T6a done; **next T6b** (AI-STUB-19, -34; the queue).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-10 — E31 T6a: increment 6 refined; the siege's merged visitor, the town exchange

- A cloud clone at `master` b6f3b34; the PC's engine set staged at the start; the setup's baseline
  stopped (`master`'s CI the baseline). AI-Q77 (the user): increment 6 cut T6a to T6g, the stubs
  first, then the world's design with its checkpoint; T6a this session. AI-STUB-40 lifted (the
  split reads `merged_visitor`, CPU-ANS-012) and the inbox's AI-STUB-36 (the visit's exchange
  with the garrison hero above Easy where TWN-ROW-006 admits it, CPU-TWN-026); `POLICY_VERSION`
  25, memory v19. `computer-turns-towns-36` +0.24 % (inside the gate); the faithful sweep above
  Easy in `E31-log.md` T6a.

### 2026-12-10 — E31 T5i: the close of increment 5

- A cloud clone at `master` b544cd8; the PC's engine set staged at the start; the setup's baseline
  stopped (`master`'s CI the baseline) so the sweep ran alone. T5i whole in one `cross-lane` PR
  (AI-Q75). The sweep (both profiles, five difficulties, 160 maps, day 28; 83 minutes on two CPUs):
  no problem of any kind; mean turns S 12, M 37, L 57, XL 98 ms, the slowest game's means 37, 138,
  179, 256 ms, the worst turn 831 ms. A sub-agent audited the 24 open stubs read-only beside it
  (ten entries made current; -19, -22, -34, -40 ready). AI-Q76: the budget per size, increment 5
  closed, the ready stubs first in increment 6. No code changed (`E31-log.md` T5i).

### 2026-12-10 — E31 T5h: trace T-B, the Grail's build, the movement bonus, the masks

- A cloud clone; the PC's engine set staged at the start; the Wine harness set up; the VM
  restarted four times (files kept); sub-agents for each bounded part (AI-Q73). AI-STUB-32 lifted
  (CPU-TWN-025). T-B (Expert, a Grail, two Obelisks; the harness's Grail hooks and `--trace b`):
  X1 as read (AI-Q71: recorded only). Its differences fixed in order: the computer's movement
  bonus and kind built `cross-lane` (AI-Q72: ADV-MOV-014, GAM-SET-005, AI-QUIRK-6 via #1611), the
  hero lifted in the planning (`AI-STUB-42`), the puzzle's masks harvested `cross-lane` (AI-Q74:
  TWN-HBL-002, the grid CPU-STA-009): days 1 to 7 equal. Benches inside the gate; the goldens and
  bot records re-recorded; the sweep (Expert, Impossible, both profiles) in `E31-log.md` T5h.
