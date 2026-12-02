# AI lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Opened 2026-10-18** (AI-Q1): the lane owns `h3-sim` (its `src/adventure/` too since E08 T45, but `replay.rs`), `h3-ffi`, `h3-cli`'s `src/ai/`, `python/`, `benches/ai/`, E05, E06 and E25; since AI-Q31 `h3-game`'s `src/computer/` and E31 (`lanes.toml`).
- **E05 closed 2026-10-20**: its record and design in `E05-log.md` (cited as §n), the
  environment as built in `docs/07-simulation-and-ai.md` §1.1.
- **E06 closed 2026-10-27** (AI-Q8; `docs/epics/E06-battle-ai.md`, record and design note
  `E06-log.md`, closed increments `E06-archive.md`; the pipeline as built:
  `docs/07-simulation-and-ai.md` §1.2): `t7-1` is the battle AI v1 and the baseline.
- **E25 refined 2026-10-27** (AI-Q10; `docs/epics/E25-battle-ai-v2.md`, record `E25-log.md`):
  the target is beating the faithful system actor (`t7-1`: 0.372), which **trains no agent**
  (ADR-0026 point 8 as amended). Since increment 5 (AI-Q14) `system` is the battle lane's fair
  actor everywhere, `system-all-seeing` the target (C ABI v36), the neutral kinds train with the
  fair defender, and `h3_batch_choice` (v37) clones it.
  **Done:** increments 1 to 7 (the search's diagnostics and shaping; the tactics bound and
  scale; the network's architecture; the policy's sharpness; the fair system actor; better
  imitation; the structured network), in `E25-archive.md`. Increment 7's read: `hexconv` 96 × 6
  with the legal mask clones the fair actor 0.809 (the MLP 0.574, T27), and PPO from that clone
  with the imitation loss carries the lead through RL (T28).
  **`e25-structure-1` #2 the current best** (T29, AI-Q17: **0.511 ± 0.019, +0.027 against the
  fair actor, 0.507 ± 0.019, +0.026 against the all-seeing one, the neutral set +0.302**, target
  +0.285; 0.552 head to head against `e25-imitate-1` #2): exit criterion 1 met on its point
  estimates, the faithful actor's win rate inside its interval; 217 samples a second, 28 hours a
  20 M on the GTX 1070. The GPU's memory capped at 90 % of the card (`gpu.cap`, `TRAPS.md`).
  **Increments 8 to 10 closed** (`E25-archive.md`; `E25-log.md` T30 to T44): no probe, the long
  run nor v23 passed #2 (AI-Q18, AI-Q20); increment 10, the ceiling (`h3 ai ceiling`): against
  the fair actor +0.085 legitimately (+0.115 seeing all), #2 +0.026 of it, its regret spread over
  every kind of decision (casts the costliest a decision, missed moves the largest sum). A
  `hexconv` run sets `accumulate = 4`, `chunk_align = 32` (T31); a long run stops early (`[gate]
  futility`, T36); a bench A/B sets `same_start` (T38b; `TRAPS.md`, Python). **Paused after
  increment 10** (the user at T45, AI-Q23): increment 11 is expert iteration when E25 resumes.
- **Open pull requests:** #1326 `ai/e31-t3c` (T3c). Merged: #1312 (T3b), #1305 (T3a), #1287 (T3, the checkpoint and increment 3's cut), #1283
  (`shared/e31-i3`: the original-data examples by scope, the README's row, ADR-0030's notes), #1273 (T2k), #1269 (the README's row, increment 2 closed), #1254
  (T2j), #1226 (T2i), #1222 (T2i0), #1212 (T2h), #1208 (T2g), #1203 (T2f), #1197 (T2e), #1192,
  #1190 (T2d), #1184 (T2c), #1177 (T2b), #1172 (T2a), #1163 (the shared module PR).
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v24 (E09 T59a), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 4 and memory
  encoding v9 (`MEMORY_ENCODING_VERSION`, E31 T3c: the builds' errand, the kept marks) (`docs/08-work-process.md`,
  "Versions"). Next ids: AI-Q48, AI-QUIRK-5 (AI-QUIRK-1 reserved for the slips), AI-STUB-32
  (-27 the battle lane's #1292);
  CPU-SIM-013, CPU-STA-009, CPU-SPL-008, CPU-SKL-004, CPU-ART-012, CPU-ARM-009, CPU-TWN-012,
  CPU-OBJ-013, CPU-PTH-008, CPU-PLN-009, CPU-WLK-012, CPU-TRN-007, CPU-TRD-006; the survey's
  §5.5 #83.
- **E31 in progress** (the original's computer player; refined 2026-11-21, AI-Q22:
  `docs/epics/E31-original-computer-player.md`, record `E31-log.md`, closed increments
  `E31-archive.md`, the survey `docs/rules/surveys/E31-computer-player.md`, the design note
  `E31-design.md`). **Increment 1 closed 2026-11-24** (AI-Q31): the reading (255 functions,
  T1a1a to T1a4) and the survey's close §5 (T1b: the rules by phase, the hidden reads, nine rule
  rows in the battle, adventure and town lanes' inboxes, the gaps by epic, the 61 quirk candidates
  classified). **ADR-0030** (accepted 2026-11-25, AI-Q32): a module `h3_game::computer` of
  `h3-game` for now, refactored into a crate later; the memory the policy's; every battle fought
  until the battle lane decides; `SignedX87`; AI-QUIRK-1 for the slips. **Increment 2 closed
  2026-12-01** (refined AI-Q32; T2a to T2k, the task list in `E31-archive.md`, the records in
  `E31-log.md`): the frame, the simulated combat (`h3_battle::estimate`, `cross-lane`), the
  start's records, the spells', skills', artifacts', army, town and object values, the
  computer's search (`h3_adventure::search`, `cross-lane`), the planning and the walk
  (`computer/`, memory v6, policy v2; `computer-turns-towns-36` about 89 M Ir, 8 ms a turn), and
  trace T-A (T2k, AI-Q44: the neutral map; the original under Wine with `xdd.c` section 12's hooks
  and the engine's noise forced, `clients/capture/h3trace.py`; `h3 ai trace` with the memory's
  opt-in record): days 1 to 3 equal but for one slip, the Grail's building in the demand (§5.5
  #80, AI-STUB-26, stubbed by AI-Q45).
  **Increment 3 refined 2026-12-01** (AI-Q46: increment 2 accepted at its checkpoint; seven tasks
  T3a to T3g in the epic file; the original's building ids a harvested field on the town pack's
  buildings, built `cross-lane` at T3c's start, the town and battle lanes told). **T3a done** (the
  trades, the run's real purchases, the formation, the frame's errands, memory v7; no caller yet;
  AI-Q47: the computer's trade at its own lot a faithful quirk, the town lane's). **T3b done** (the
  defence recruits of the start and the middle as errands, the middle's start, the join without
  room; policy v3, memory v8; AI-STUB-30 the reward stacks' order). **T3c done** (the build
  choice: the excluded creatures, the values by the town pack's original ids, the score, the
  day's builds paid with trades as an errand, the two-day mark kept by the policy, the Grail's
  slip cost in the demand; policy v4, memory v9; AI-STUB-26 lifted, AI-STUB-31 the victory
  values). **Next: T3d**, the hires and the middle whole (`QUEUE.md`).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-02 — E31 T3c: the build choice

- A cloud clone; the PC's engine set staged at the start (no Wine set), gone soon after. A split
  at the values/choice seam proposed (`AskUserQuestion`); the user took T3c whole. The main
  session read the deciding sites and built it itself; the setup's baseline was already verified
  on `master` (light gates only). The memory tests' byte offsets moved with the marks; h3-sim's
  garrison test and `turn_bound` follow the middle's builds. The scoped verify (no original
  data: its debug sweep takes hours) passed every step but coverage, which stopped on `h3-map`'s
  known failing view property (a new seed into the adventure lane's inbox note); the touched
  computer files measured at 100 % with `cargo llvm-cov`. The original-data sweep by hand in
  release: 800 games, 642 251 commands, no refusal or stall.

### 2026-12-02 — E31 T3b: the defence recruits, the join without room

- A cloud clone; the PC's engine set staged at the start (no Wine set), gone soon after. T3b
  taken whole without a split (the user: a couple of small tasks or one bigger a session). The
  main session read and built it; edits made in the main clone during the setup's baseline were
  moved to a worktree at once (the routine: never edit the clone while its baseline runs). The
  baseline ran without the original-data step: the setup looks for `extracted/` in the staging
  folder, which holds `extracted.tar`. `computer-turns-towns-36` re-baselined (−34.9 %: the games
  changed, the folds' searches +0.2 G).

### 2026-12-01 — E31 T3a: the trades, the purchases, the formation, the errands

- A cloud clone; the PC's engine set staged at the start (no Wine set), gone before the end. The
  user took T3a whole (`AskUserQuestion`) and answered AI-Q47 (a faithful quirk). The main session
  read the deciding sites (the factor, the trades, the run) and wrote a fixed brief; one worker
  built it; a server restart ended the worker after its last commit, the main session finished
  (the docs, the bench, the PR). The setup's full baseline stopped at its last step (original data)
  to free the disk; `h3-map`'s flaky view property and the lane-only encounters bench's drift found
  on `master` (the adventure lane's inbox; re-baselined). `master` was red on `h3-sim`'s town-map
  play test since #1288: the battle lane's #1292 disabled it (AI-STUB-27, the user's decision; the
  restructuring is in the inbox); T3a's stubs became AI-STUB-28 and -29.
