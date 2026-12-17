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
- **Open pull requests:** #1723 (`ai/e31-t6g`, T6g, `cross-lane`: adventure); watch it until it
  merges. Its CI: every job green but bench-check's `day-start-guild-36` (+2.12 %) and
  `legal-towns-36` (+2.05 %), adventure workloads already past or at their gate on `master`'s own
  CI (+2.13 %, +1.95 %), re-baselined by the adventure lane's #1725 (E12 T34b), merged and
  merged in (`master` 1df5e46; the sweep games' hashes unchanged). #1722 (`shared/e31-t6g`, the README's E31 row, ADR-0030 points 13 and 14) and #1716
  (T6f2) merged 2026-12-16.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v31 (E12 T28a, `cross-lane`: the information spells' casts), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 31 (E31 T6g: the
  fixed side's free Castle Gate jump bounded; 30 E09 T92c, the town lane's) and memory encoding v21
  (`MEMORY_ENCODING_VERSION`, T6g: the turn's towns left by a free gate jump)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q94, AI-QUIRK-7 (AI-QUIRK-1 reserved for the slips), AI-STUB-46 (-27
  the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-029,
  CPU-OBJ-016, CPU-PTH-010, CPU-PLN-012, CPU-WLK-015, CPU-TRN-008, CPU-TRD-006, CPU-ANS-014; the
  survey's §5.5 #90, §5.2 #47.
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
  **Next: increment 7** (fair against faithful head to head, the closure), to refine at its start
  (the epic file's carried items).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-16 — E31 T6g: the close of increment 6

- A cloud clone at `master` d1d5849; the PC's engine set staged. AI-Q91: T6g whole, `cross-lane`
  (adventure), sub-agents for the audit and two diagnoses. The world's cost cut (an XL world
  3.30 → 1.39 ms, no world changed). The first fair sweep's world bugs fixed (a garrison named by
  the game's index, `in_game`; the kept gates' pairs the game's, `Channels::with_gate_pairs`);
  AI-Q92: AI-STUB-45 (a landing on an event's tile), both variants swept. The faithful sweep's
  hang (a free Castle Gate ping-pong without AI-QUIRK-1, on `master` too) fixed (AI-Q93:
  `Turn::gated`, `POLICY_VERSION` 31, memory v21). Both sweeps on the final code: 1 600 games each
  to day 28, the fair one with AI-STUB-45 alone, the faithful one clean; the budget held (Good to
  Go at S's 50 ms watched). Increment 6 closed (archive; the README and ADR-0030 points 13 and 14
  in #1722, merged). PR #1723. Verify in pieces (two VM restarts): all pass but `check-lane`
  (`--cross-lane` ok) and `master`'s 4 coverage regions; bench-check +0.79 %.

### 2026-12-16 — E31 T6f2: every host's choice of variant

- A cloud clone at `master` dddaeaf (#1708 merged); the PC's engine set staged; the setup's
  baseline ran the light gates only. AI-Q90: whole, `cross-lane` (server); the server's
  handed-over colours in the offer's `Computer` variant; a fair host's neutral seat fair.
  `h3_game::computer::Variant` (`choose`, `choose_fair`); `h3_sim::computer::Host` one variant a
  host (`fight`: its battle and neutral seats), `play`, the env's `with_computers(seats, variant,
  seed)`, `h3 ai computer` and `sweep --variant` (one variant a folder); `GameSession::computer`
  takes the variant, `h3-server`'s `whole::variant` from the offer. No version moved. Tests in
  both variants (the host, the env, the CLI, the protocol's handed-over colour). Scoped verify (ai,
  original data): all pass but `check-lane` (`--cross-lane` ok), `master`'s 4 coverage regions and
  the original-data example (stopped after 17 minutes); bench-check passes (+0.79 %); the
  protocol's 286 and the server's 206 tests, workspace clippy, the map client's clippy and remote
  tests pass. #1715 (shared) merged; PR #1716; the server lane told.

### 2026-12-15 — E31 T6f1: `choose_fair`

- A cloud clone at `master` 5f78f3b; the PC's engine set staged; the setup's baseline stopped when
  `master` moved (2dc8704, the town lane's E09 close: `POLICY_VERSION` 30), the branch cut there.
  AI-Q89: T6f cut in two. `choose_fair` (CPU-TRN-007): `choose`'s port (`play`) on the player's
  world with the human's fog (the planner's `fog`, through the frame, the hire and the walk; the
  threat searches have none), the world only for a player that plays (`plays`), its seed from a
  copy of the stream. Tests: `h3-game`'s `computer/tests/fair.rs` (three fair days, the world and a
  pair giving one command), the fog's candidates, the level-up test; `h3-sim`'s `fair_days` on the
  five maps for a week and on random towns, every command applied. No version moved. The inbox's
  E09 T92c note acted on (the Town Portal trap). Scoped verify (ai, original data): all pass but
  `master`'s 4 coverage regions and the original-data example (stopped after 20 minutes, as at
  T6c2b); bench-check passes (`computer-turns-towns-36` +0.79 %). PR #1708.
