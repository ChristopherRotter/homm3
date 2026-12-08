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
- **Open pull requests:** #1534 `ai/e31-t5c` (T5c; watch it until it merges); #1526 (T5b) and
  #1520 (T5a) merged 2026-12-08. Increment 4's (#1361 to #1457, #1403 `shared/`) in `E31-log.md`.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v29 (E09 T79b, `cross-lane`), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 20 (E31 T5b: the victory town's hold, the flight's
  stand-up) and memory encoding v16 (`MEMORY_ENCODING_VERSION`, T5b: the visit's hold flag and
  stages) (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q63, AI-QUIRK-6 (AI-QUIRK-1
  reserved for the slips), AI-STUB-41 (-27 the battle lane's #1292);
  CPU-SIM-014, CPU-STA-009, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-025,
  CPU-OBJ-013, CPU-PTH-008, CPU-PLN-009, CPU-WLK-012, CPU-TRN-007, CPU-TRD-006, CPU-ANS-014; the survey's
  §5.5 #87.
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
  Grail's slip ported; the property tests over the towns; AI-Q49 not reproduced. **Increment 4 closed 2026-12-07** (refined AI-Q52, closed AI-Q59; T4a to T4e2, the task list in
  `E31-archive.md`, the records in `E31-log.md`): the offers' and choices' answers, the visits'
  purchases, the exchanges and the level-up (ADV-STUB-8 narrowed), a computer side's retreat facts
  and leave question (ADV-STUB-9 lifted) and the attacker's split; AI-QUIRK-1 with every §5.5
  slip to #86 built both ways or settled (AI-Q53 to AI-Q58); no open decision left to the default
  on the shipped maps; trace T-A's days 1 to 7 equal with four one-sided fights (T4e2: a guard's
  attack drops the kept plan, the visit's less 1 lost without points before its gain).
  **Increment 5 refined 2026-12-07** (AI-Q60, T5; the epic file's "Increment 5"): E10's stubs
  first (T5a, T5b), the host and the env's seats (T5c), the server's seats `cross-lane` (T5d),
  the sweep to day 28 and its fixes (T5e, T5f…), the Grail and trace T-B after E09's T82 (T5g,
  T5h; X2 dropped), the close with the budget per map size (T5i). T5a done (AI-Q61: the
  conditions and the teams in the values, §5.5 #6 built); T5b done (the victory town's hold,
  §5.5 #26 built, AI-STUB-33 lifted; F4's stand-up); T5c done (AI-Q62: `h3_sim::computer::Host`,
  `AdventureEnv::with_computers`; its C ABI and `h3env` moved to E13's increment 1). **Next: T5d**
  (the server's seats, `cross-lane`).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-08 — E31 T5c: the host and the env's computer seats

- A cloud clone; the PC's engine set staged at the start; the VM restarted during the setup's
  baseline (`master`'s CI red on `bench-check` only: four adventure workloads moved by #1523 and
  #1524, #1527 re-baselines them). The user (AI-Q62): Rust only, the C ABI and `h3env` to E13;
  the neutral seat nameable. `h3_sim::computer::Host` (`play` on it, the same games),
  `AdventureEnv::with_computers` (`StepError::Hosted`, `::Computer`, `fault`, `reset_journaled`);
  the map-client and client lanes' inboxes; the env's rules and setup behind one `Arc` (the
  `fork-*` workloads −0.5 % on `master`). No version moved. PR #1534 (`ai/e31-t5c`).

### 2026-12-08 — E31 T5b: the victory town's hold and F4's stand-up

- A cloud clone; the PC's engine set staged at the start (equal but `maps.tar`, the PC's newer
  copy). T5b whole: `ai_victory_town_hold` 0x525200 and `garrison_merge` read again,
  `computer/visit/hold.rs` (CPU-TWN-024, §5.5 #26 both ways), `Walk::stretch`'s `up_off` gone;
  `POLICY_VERSION` 20, memory v16. The bench −0.39 % on `master` (the same games); the release
  sweep's 800 games clean. PR #1526 (`ai/e31-t5b`).

### 2026-12-07 — E31 T5a: the scenario's conditions in the values

- A cloud clone; the PC's engine set staged at the start (all equal). The user took T5a whole and
  chose #6's fixed side and the kind's lane (AI-Q61). Ten sites re-read, #6 blind-confirmed;
  `computer/conditions.rs` (CPU-SIM-013), AI-STUB-9, -16, -18, -31 lifted, `POLICY_VERSION` 19;
  the bench +0.38 % on `master` (the same games). The computer's kind and movement bonus in the
  adventure lane's inbox. PR #1520 (`ai/e31-t5a`).
