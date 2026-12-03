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
- **Open pull requests:** #1333 `ai/e31-t3d` (T3d, `cross-lane`). Merged in increment 3: #1326 (T3c),
  #1312 (T3b), #1305 (T3a), #1287 (T3), #1283 (`shared/e31-i3`); the earlier ones in `E31-log.md`.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v24 (E09 T59a), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 5 and memory
  encoding v10 (`MEMORY_ENCODING_VERSION`, E31 T3d: the middle's hire and gifts) (`docs/08-work-process.md`,
  "Versions"). Next ids: AI-Q49, AI-QUIRK-6 (AI-QUIRK-1 reserved for the slips), AI-STUB-32
  (-27 the battle lane's #1292);
  CPU-SIM-013, CPU-STA-009, CPU-SPL-008, CPU-SKL-004, CPU-ART-012, CPU-ARM-009, CPU-TWN-016,
  CPU-OBJ-013, CPU-PTH-008, CPU-PLN-009, CPU-WLK-012, CPU-TRN-007, CPU-TRD-006; the survey's
  §5.5 #84.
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
  values). **T3d done** (the hires with the
  prospects on the policy's copies, the allies' gifts, the middle whole; policy v5, memory v10;
  AI-STUB-3 lifted; AI-Q48: `GameState::away_hero` and `computer_search_as` `cross-lane`; AI-QUIRK-5
  the prospects' absent guard). **Next: T3e**, the town visit (`QUEUE.md`).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-02 — E31 T3d: the hires, the gifts, the middle whole

- A cloud clone; the PC's engine set staged at the start (the executable, the four LODs,
  `maps.tar`, `extracted.tar`; no Wine set). T3c was merged already (#1326). The user took T3d
  whole over a proposed split and approved two small public reads `cross-lane` (AI-Q48). The setup's
  full baseline was stopped in its coverage step to free the disk (11 GB left; CI's run on `master`
  is the record). The main session read and built it; `computer-turns-towns-36` +88 % (more heroes
  walk: the hires), re-baselined naming that cause.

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
