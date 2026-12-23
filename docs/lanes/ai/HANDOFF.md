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
- **Open pull requests:** none. The batch below is on the branch `claude/inspiring-bohr-cio9ld`,
  without one (the user opens or asks for it; it needs the label `cross-lane`).
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v31 (E12 T28a, `cross-lane`: the information spells' casts), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 43 (39 the
  batch of 2026-12-22, 40 AI-Q101, 41 AI-Q102, 42 AI-Q98, 43 T7f5) and memory encoding v25 (`MEMORY_ENCODING_VERSION`)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q104, AI-QUIRK-8
  (AI-QUIRK-1 reserved for the slips), AI-STUB-46; CPU-SIM-015, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-016,
  CPU-ARM-011, CPU-TWN-030, CPU-OBJ-018, CPU-PTH-010, CPU-PLN-013, CPU-WLK-016, CPU-TRN-008,
  CPU-TRD-006, CPU-ANS-014, GAM-BAT-019 (the adventure lane's file); the survey's §5.5 #92, §5.2 #47.
- **E31 in progress** (the original's computer player; refined 2026-11-21, AI-Q22:
  `docs/epics/E31-original-computer-player.md`, record `E31-log.md`, closed increments
  `E31-archive.md`, the survey `docs/rules/surveys/E31-computer-player.md`, the design note
  `E31-design.md`; **ADR-0030** accepted 2026-11-25, AI-Q32). Increments 1 to 6 closed
  (2026-11-24 AI-Q31, 2026-12-01 AI-Q45, 2026-12-03 AI-Q51, 2026-12-07 AI-Q59, 2026-12-10 AI-Q76,
  2026-12-16 AI-Q93; scopes, task lists and each task's line in `E31-archive.md`). Increment 5
  played whole games (the host and the env's seats `h3_sim::computer::Host`, the server's
  handed-over colours, the sweep `h3 ai sweep`, the Grail, trace T-B, the budget per map size in
  ADR-0030 point 13: each game's mean turn at most 50, 160, 200 and 300 ms on S, M, L and XL, no
  turn over 1 s). Increment 6 built the fair variant: the player's world (`GameState::world`,
  survey §5.2's 46 hidden reads, `E31-design.md` §5), `choose_fair` on it with the human's fog,
  every host's choice (`h3_game::computer::Variant`), the world's cost cut; T6g swept both
  variants (1 600 games each to day 28: the fair one with AI-STUB-45 alone, the budget held).
  **Increment 7** (fair against faithful head to head, the closure) refined 2026-12-21 (AI-Q94:
  T7a to T7f, the head to head's maps, settings and neutrals in the epic file); T7a done
  (AI-STUB-45 lifted); T7b cut in two (AI-Q95), T7b1 done (`h3_sim::computer::Host::seated`: a
  variant each seat, an unowned side by its foe's), T7b2 done (`h3 ai duel`;
  a trial run gave the fair variant about 0.24).
  Built and merged on the branch since (2026-12-22): the fair player's faults and guesses (T7c1 to
  T7c4), the stubs and rules of T7d1 to T7d8 (AI-STUB-8, -27, -37, -38, -42, -44, the quick battle,
  the defender's split), its turns two to four times faster (T7c6), its own account for what the engine
  gives its seat (T7d12, AI-Q101), a gate closed to a hero that came back through it (T7d13, AI-Q102).
  **The score of policy 41** (T7c8): 0.541 ± 0.038 on 200 generated maps (0.5 is parity), 0.412 ± 0.049
  on the six shipped ones.
  **Next:** T7f, the closure. The fair variant is the default (T7e, AI-Q100): name
  `--variant faithful` where the original is meant. Both variants
  hold the turn budget on every shipped map (T7c9).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-22 — E31 T7c and T7d: the fair player mended, made fast and measured

- A cloud clone at `master` 8a3bfd0, `master` merged in often (the last at protocol 160); the
  executable, the maps and the text tables staged, no LODs (the original-data step cannot run here).
  Up to eight workers at once, one worktree each, one integration branch (`wip/e31-int`). The user: AI-Q96
  and AI-Q99 to AI-Q102. The fair variant's lost games gave four faults, an ablation one bad guess:
  0.242 to parity on generated maps. Its turns broke the budget, so the world and the planning were
  cut by instruction counts (the wall clock of the shared machine was no measure). Records:
  `E31-log.md` T7c1 to T7f2.
  **In progress:** T7f, with the user: the open stubs. T7f5 (AI-STUB-17 and ADV-STUB-8 lifted, AI-Q103)
  is done on `wip/e31-tail`, T7f4 (TWN-STUB-18) on `wip/e31-guild`: a pull request of their own after
  #1805, `cross-lane`. `shared/` #1804 is merged;
  open: #1805 (this branch, `claude/inspiring-bohr-cio9ld`, `cross-lane`).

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
