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
- **Open pull requests:** #1382 `ai/e31-t4b` (T4b, `cross-lane`; CI red only where `master`'s
  3ce078d is: `week-start-taverns-36` +2.05 %, #1383's, and `h3-view`'s `seen.rs` region, #1380's;
  merge `master` in once they land); see the newest session. Merged in
  increment 4: #1369 (T4a), #1361 (T4); in increment 3: #1358 (T3g), #1352, #1348 (T3f), #1339 (T3e), #1333 (T3d), #1326
  (T3c), #1312 (T3b), #1305 (T3a), #1287 (T3), #1283; the earlier ones in `E31-log.md`.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v24 (E09 T59a), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 10 (E31 T4b: the
  purchases, the exchanges, the level-up) and memory encoding v13 (`MEMORY_ENCODING_VERSION`, T4b)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q53, AI-QUIRK-6 (AI-QUIRK-1 reserved for
  the slips), AI-STUB-40 (-27 the battle lane's #1292);
  CPU-SIM-013, CPU-STA-009, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-024,
  CPU-OBJ-013, CPU-PTH-008, CPU-PLN-009, CPU-WLK-012, CPU-TRN-007, CPU-TRD-006, CPU-ANS-011; the survey's
  §5.5 #86.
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
  **Increment 3 closed 2026-12-03** (refined AI-Q46, closed AI-Q51; T3a to T3g, the task list in
  `E31-archive.md`, the records in `E31-log.md`): the trades and the errands, the defence recruits,
  the build choice on the original's building ids, the hires and the gifts, the town visit, the
  equipped value and the Artifact Merchants; trace T-C equal on days 1 to 7, T-A again with the
  Grail's slip ported; the property tests over the towns; AI-Q49 not reproduced. **Increment 4
  refined 2026-12-03** (AI-Q52; the answers and the fights, every slip of AI-QUIRK-1, trace T-A to
  day 7: T4a to T4e in the epic file and `QUEUE.md`). T4a done (the yes or no and the picks),
  T4b done (the purchases, the exchanges, the level-up; the meeting loop gone). **Next: T4c.**
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-03 — E31 T4b: the purchases, the exchanges, the level-up

- A cloud clone; the PC's engine set staged at the start (the PC needed for nothing after). The
  user took T4b whole over a proposed split (purchases; exchanges and level-up). The setup's
  baseline ran the light gates (CI's fingerprint on `master`). Three gaps the engine's open
  dialogs or rules leave, stubbed and sent to their lanes' inboxes: the dwelling's trades and
  replaced stacks (AI-STUB-38, the town lane's AI-Q47 port), an ally's meeting (AI-STUB-39, the
  adventure lane's call), ADV-STUB-8 narrowed rather than lifted (the default's other reads). The
  original-data sweep in two release shards; the meeting loop gone.

### 2026-12-03 — E31 T4 and T4a: increment 4's refinement, the yes or no and the picks

- A cloud clone; the PC's Wine set staged at the start (58 files, all equal) for the tasks after
  it; the setup's apt hung on llvm-20 and was stopped (the toolchain's llvm-tools serve), no
  baseline (CI green on `master`). T4: about 2.5 KB of code; the user (AI-Q52): five tasks,
  every slip in this increment, ADV-STUB-8 and -9 `cross-lane`, the trace's guards one-sided
  (#1361, merged). T4a whole at the user's choice over a split; the visit-here loop traced to a
  meeting through a gate (T4b's).

### 2026-12-03 — E31 T3g: trace T-C, the property tests over the towns

- A cloud clone; the PC's Wine set staged at the start (58 files, all equal), its tools gone soon
  after. The user took T3g whole over a proposed split at the first diff. The setup's baseline
  duplicated CI's and was stopped. T-C's map tuned on the engine's side; the first diff's five
  differences were harness slips; then every row of days 1 to 7 equal, and T-A too without the
  Grail cost zeroed. The towns' property test found a level-up inside an errand (fixed, policy v8).
  At the checkpoint the user closed increment 3 (AI-Q51) and AI-Q49 (not reproduced).
