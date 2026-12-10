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
- **Open pull requests:** **#1600** `ai/e31-t5f3` (T5f3, `cross-lane`); watch it until it
  merges. #1588 (T5g) merged 2026-12-09. Increment 4's (#1361 to #1457, #1403
  `shared/`) in `E31-log.md`.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v29 (E09 T79b, `cross-lane`), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 23 (E31 T5f3: the walk's stretch priced as the engine
  moves it) and memory encoding v17 (`MEMORY_ENCODING_VERSION`, T5g: the record's
  Grail target, the walk's dig phases) (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q71,
  AI-QUIRK-6 (AI-QUIRK-1 reserved for the slips), AI-STUB-42 (-27 the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-025,
  CPU-OBJ-014, CPU-PTH-008, CPU-PLN-010, CPU-WLK-013, CPU-TRN-007, CPU-TRD-006, CPU-ANS-014; the
  survey's §5.5 #89.
- **E31 in progress** (the original's computer player; refined 2026-11-21, AI-Q22:
  `docs/epics/E31-original-computer-player.md`, record `E31-log.md`, closed increments
  `E31-archive.md`, the survey `docs/rules/surveys/E31-computer-player.md`, the design note
  `E31-design.md`; **ADR-0030** accepted 2026-11-25, AI-Q32). Increments 1 to 4 closed
  (2026-11-24, AI-Q31: the reading and the survey's close; 2026-12-01, AI-Q44, AI-Q45: the frame,
  the values, the search, the planning and the walk, trace T-A; 2026-12-03, AI-Q51: the trades,
  errands, builds, hires, the visit, trace T-C; 2026-12-07, AI-Q59: the answers, purchases,
  exchanges, the level-up, the retreat, AI-QUIRK-1's slips; T-A's days 1 to 7 equal): their
  scopes and task lists in `E31-archive.md`.
  **Increment 5 refined 2026-12-07** (AI-Q60, T5; the epic file's "Increment 5"): E10's stubs
  first (T5a, T5b), the host and the env's seats (T5c), the server's seats `cross-lane` (T5d),
  the sweep to day 28 and its fixes (T5e, T5f…), the Grail and trace T-B after E09's T82 (T5g,
  T5h; X2 dropped), the close with the budget per map size (T5i). T5a done (AI-Q61: the
  conditions and the teams in the values, §5.5 #6 built); T5b done (the victory town's hold,
  §5.5 #26 built, AI-STUB-33 lifted; F4's stand-up); T5c done (AI-Q62: `h3_sim::computer::Host`,
  `AdventureEnv::with_computers`; its C ABI and `h3env` moved to E13's increment 1); T5d cut in two
  (AI-Q63): T5d1 done (a server's handed-over colour played by the computer player, its memory
  journaled; a computer colour's battles the offer's computer's); T5d2 the server lane's since
  AI-Q64 (its inbox). T5e1 done (the census `h3_game::computer::Census`; `h3 ai sweep`,
  resumable, its summary by map and size). T5e2 done (AI-Q65: both profiles, 1 600 games to
  day 28, about 40 minutes a profile; one endless battle, the times by map size; `E31-log.md`
  T5e2). T5f1 done (AI-Q66: a hidden battle past round 30 ended by the simulation, BAT-END-004,
  every battle with no human side hidden, GAM-BAT-016, `cross-lane`; the sweep's battle bound and
  every colour a computer; its sweep clean, two battles ended by the simulation). T5f2 done (AI-Q67:
  the longest turns faithful's slips, #86 and the new #87, a shed stack taken back, built behind
  AI-QUIRK-1; strict-fixed's longest turn 164). T5g done (AI-Q68, AI-Q69: the Grail target, the
  candidates' step, the dig, the Obelisk's value; §5.5 #88 built; AI-STUB-15 lifted, -20 narrowed,
  -41 new; its sweep at Expert and Impossible: one refusal, T5f3 cut). T5f3 done (AI-Q70: not
  the fog but the search's prices; the walk's stretch priced as the engine moves it, its query
  `AdventureState::move_points` `cross-lane`; AI-STUB-24 widened to the flyer the original leaves
  over a tile it crosses). **Next: T5h** (trace T-B with X1, the harness); the town visit's Grail
  build (AI-STUB-32, buildable since E09 T83) beside it when the user chooses.
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-10 — E31 T5h: trace T-B with X1 (in progress)

- **In progress** (branch `ai/e31-t5h`; `shared/e31-t5h` PR #1611 open, merges first). Done:
  AI-STUB-32 (CPU-TWN-025), `Memory::grail`, the T-B map (`E31-trace-b.toml`), the harness's
  Grail hooks and `--trace b` (X1 confirmed, AI-Q71: recorded only), the hero lifted in the
  planning (AI-STUB-42), the movement bonus and the kind (AI-Q72: ADV-MOV-014, GAM-SET-005,
  AI-QUIRK-6), the kind written by the harness's sync. Next: the puzzle masks (AI-Q74), T-B
  re-run, the goldens and bot records re-recorded, the bench, the sweep, the docs, the lane PR.

### 2026-12-09 — E31 T5f3: the walk's stretch priced live

- A cloud clone; the PC's engine set staged at the start; the setup's baseline stopped for
  `master`'s CI. The refusal reproduced and dumped (never committed): not the fog but a winged
  flight the search priced by its diagonal window and without the drop, on Cursed Ground. AI-Q70
  (the user): a `cross-lane` query, `AdventureState::move_points`; the walk prices its stretch
  with it (CPU-WLK-003), `AI-STUB-24` widened, `POLICY_VERSION` 23. The sweep (Expert, Impossible,
  both profiles, 640 games) clean; the benches inside their gates after `master` merged in. PR #1600
  (`ai/e31-t5f3`, `cross-lane`).

### 2026-12-09 — E31 T5g: the Grail

- A cloud clone; the PC's engine set staged at the start; the VM restarted during the setup's
  baseline (`master`'s CI the baseline). AI-Q69 (two rounds): the Obelisk's value here, the
  pick's cell from the engine's reads (AI-STUB-41), §5.5 #88 a slip (blind-confirmed; the re-read
  found the one-short bounds too). `computer/grail.rs` (CPU-STA-009), the candidates' step, the
  dig, the Obelisk; `POLICY_VERSION` 22, memory v17. `computer-turns-towns-36` re-baselined for
  `master`'s own drift (-7.55 %, the same games; T5g -0.10 %). The sweep (Expert, Impossible,
  both profiles, 640 games): one refusal, T5f3. PR #1588 (`ai/e31-t5g`).

### 2026-12-09 — E31 T5f2: the sweep's longest turns

- A cloud clone; the PC's engine set staged at the start; the setup's baseline stopped for
  `master`'s CI. The turns read with a throwaway dump (never committed): 377 (faithful) §5.5 #86;
  373 (strict-fixed) a new slip, #87 (an exchange's value counts a shed stack taken back, the
  armies as they began; blind-confirmed). The user (AI-Q67): a slip, strict-fixed's value nets
  the shed (`Plan::shed_loss`), `POLICY_VERSION` 21. The sweep on the final code clean; every turn
  of 200 commands or more faithful's #86 or #87. Scoped verify: coverage only `master`'s own
  (`facts.rs`, the map-client lane's inbox). PR #1580 (`ai/e31-t5f2`).
