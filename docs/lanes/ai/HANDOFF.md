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
- **Open pull requests:** #1716 (`ai/e31-t6f2`, T6f2, `cross-lane`: server, map-client); watch it
  until it merges. #1715 (`shared/e31-t6f2`, ADR-0030 point 14, 06-security) and #1708 (T6f1)
  merged 2026-12-16.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v31 (E12 T28a, `cross-lane`: the information spells' casts), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 30 (E09 T92c, the town
  lane's: the computer's Town Portal under AI-QUIRK-1; 29 E31 T6c2b) and memory encoding v20
  (`MEMORY_ENCODING_VERSION`, T6b: the upgrades' and the building's stages, the upgrade step)
  (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q91, AI-QUIRK-7 (AI-QUIRK-1 reserved for the slips), AI-STUB-45 (-27
  the battle lane's #1292);
  CPU-SIM-014, CPU-STA-010, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-029,
  CPU-OBJ-016, CPU-PTH-010, CPU-PLN-012, CPU-WLK-015, CPU-TRN-008, CPU-TRD-006, CPU-ANS-014; the
  survey's §5.5 #90, §5.2 #47.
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
  `choose_fair`, the close); T6a to T6d done (T6c cut by layer, AI-Q78; T6c2 by feature,
  AI-Q79; T6c2b's Town Portal by the engine's cast, AI-Q80; T6d the world's design, AI-Q82:
  `E31-design.md` §5, the ai lane builds it `cross-lane`, plain guesses first, T6e in four);
  T6e1 done (AI-Q83: `AdventureState::world`, `h3_adventure`'s `state/world.rs`); T6e2 done
  (AI-Q84: the objects' contents and guards, `state/world/contents.rs`; `WorldShown` the caller's;
  row 27 to T6e4); T6e3 done (AI-Q85: the towns' part, `h3_towns`' `Towns::world` and `TownShown`
  the caller's, the adventure part's towns); T6e4 cut in two (AI-Q86): T6e4a done (the assembly,
  `GameState::world` in `h3_game`'s `state/world.rs`, the game's own fields, the properties);
  T6e4b cut in two (AI-Q87): T6e4b1 done (another hero's points, row 31; the kinds, row 46, new;
  the open question, row 27, its property-1 gap closed); T6e4b2 done (AI-Q88: the Grail, rows 4
  and 19, `h3_game`'s `state/world/grail.rs`; the unseen Obelisks counted; the cost measured,
  `h3 ai computer --worlds`); T6f cut in two (AI-Q89): T6f1 done (`choose_fair`, CPU-TRN-007:
  the port on the world with the human's fog); T6f2 done (AI-Q90: `h3_game::computer::Variant`,
  one variant a host, the server's the offer's `Computer`); **next T6g** (the close: the sweep
  with the fair variant, the budget per size; the queue).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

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

### 2026-12-15 — E31 T6e4b2: the Grail in the world, the world's cost

- A cloud clone at `master` 11faddd (T6e4b1's #1698 merged); the PC's engine set staged; the
  setup's baseline verified at once. AI-Q88: T6e4b2 whole; the Grail where the puzzle does not
  single out a placement on a fit whose view shows nothing known; dug only where the viewer is
  shown it as its own. The world's Grail from the viewer's puzzle and observation
  (`state/world/grail.rs`, `WorldShown::grail`), the finder the viewer's; found: property 1 broke
  on any map with an unseen Obelisk (the world's count): the static map counts them now. `h3 ai
  computer --worlds` (`h3_sim::computer::play_with`) times a world a computer's command: 0.075 ms
  on the town map (about 28 % of `choose`'s count), 3.3 ms on XL (a mean turn past 300 ms; the
  fringe test 61 %: for T6g).
  No version moved. Checks: the adventure scope's verify with original data, all pass but
  `check-lane` (`--cross-lane` ok) and `master`'s 4 coverage regions; bench-check passes; `h3-sim`'s
  tests, `h3-cli`'s computer test and the workspace's check pass. PR #1701. The adventure and town lanes told.
