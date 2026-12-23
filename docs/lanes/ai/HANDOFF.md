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
- **Open pull requests:** this branch's pull request (E31's closure and T7f6; the label
  `cross-lane`) and `shared/e31-close`'s, the shared documents' lines.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v31 (E12 T28a, `cross-lane`: the information spells' casts), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 43 (39 the
  batch of 2026-12-22, 40 AI-Q101, 41 AI-Q102, 42 AI-Q98, 43 T7f5) and memory encoding v25 (`MEMORY_ENCODING_VERSION`)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q105, AI-QUIRK-8
  (AI-QUIRK-1 reserved for the slips), AI-STUB-46; CPU-SIM-015, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-016,
  CPU-ARM-011, CPU-TWN-030, CPU-OBJ-018, CPU-PTH-010, CPU-PLN-013, CPU-WLK-016, CPU-TRN-008,
  CPU-TRD-006, CPU-ANS-014, GAM-BAT-019 (the adventure lane's file); the survey's §5.5 #92, §5.2 #47.
- **E31 done 2026-12-23** (the original's computer player: `docs/epics/E31-original-computer-player.md`,
  record `E31-log.md`, closed increments and the closure's audit `E31-archive.md`, the survey
  `docs/rules/surveys/E31-computer-player.md`, the design note `E31-design.md`, the contract
  **ADR-0030**). `h3_game::computer` plays whole games in two variants (`Variant`): **the fair one is
  the default** (AI-Q100), so name `--variant faithful` where the original is meant. The score
  (`h3 ai duel`, T7c8): 0.541 ± 0.038 on 200 generated maps (0.5 is parity), 0.412 ± 0.049 on the six
  shipped ones; both variants inside the turn budget on every shipped map (T7c9). Its eight open stubs
  are E13's now; its small leftovers: `QUEUE.md`, "Left over from E31".
- **Next: the user's to name.** **E13** (the adventure agent, `docs/epics/E13-adventure-ai.md`): refined in
  shape, it waited for E31 alone, its increments are cut at its start. Or E25's increment 11 (expert
  iteration), paused for E31.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-22 and 23 — E31 T7c to T7f: the fair player mended, made fast and measured; E31 closed

- A cloud clone at `master` 8a3bfd0, `master` merged in often; the executable, the maps and the text
  tables staged, no LODs (the original-data step cannot run here). Up to eight workers at once, one
  worktree each, one integration branch (`wip/e31-int`). The user: AI-Q96 to AI-Q104. The fair variant's lost
  games gave four faults, an ablation one bad guess: 0.242 to parity on generated maps. Its turns broke
  the budget, so the world and the planning were cut by instruction counts (the wall clock of the shared
  machine was no measure). Merged: #1804, #1805, #1809, #1812.
  **The closure** (T7f, docs only): the audit (`E31-archive.md`) found nothing of the exit missing, with three
  notes: the score by difficulty is policy 40's, the turn times are 41's, and five parts of the fair
  variant were never measured alone. Increment 7 archived, the stubs handed on, survey §5.3 and §5.4
  marked, the queue cut to what is open. Beside it T7f6 (AI-Q104): the map's AI tactic sets a computer's
  kind (ADV-QUIRK-95; map import v43); 37 of 170 games on the 17 maps that set one play differently.

### 2026-12-21 (night) — E31 T7b2: the head-to-head harness

- A cloud clone at `master` 434e721 (#1746 merged; the setup's light gates on CI's fingerprint);
  the PC's engine set staged at the start, the PC off after. Slip at the start: `git status` and
  `git log` ran in the user's repo folder again, before the skill was loaded (no lock left).
  Built `h3 ai duel` (`ai/duel.rs`), the sweep's runner shared (`ai/games.rs`,
  `sweep::play_out`); no version, hash or choice moved. A trial run of 320 games without a
  refusal or a hang: the fair variant 0.242 ± 0.046 generated, 0.217 ± 0.047 shipped, no win on the six
  shipped maps: T7c asks first whether that is the hidden information or a fault. Scoped
  verify: all pass but `master`'s 4 coverage regions; `h3-cli`'s clippy and tests by hand.

### 2026-12-21 (evening) — E31 T7b1: the host with a variant per seat

- A cloud clone at `master` f8d6744 (#1739 merged; the setup's light gates on CI's fingerprint);
  the PC's engine set staged at the start. Slip at the start: `git status`/`git log` ran in the
  user's repo folder again (no lock left). AI-Q95: T7b cut, T7b1 the host now, T7b2 the duel
  next. ADR-0030 point 14 amended (#1740, `shared/`): a variant per seat, an unowned side by its
  foe's. `Host::seated`, `variant_of` (replacing `variant()`), `unowned_variant`; one-variant hosts
  unchanged, no version moved. Two tests. Scoped verify (ai, original data): all pass but
  `master`'s 4 coverage regions (its `h3-sim` example stopped after 19 min in debug, then passed
  in release in 33 min: 800 games); bench-check passes. `master` 19f98a3 merged in. PR #1746.
