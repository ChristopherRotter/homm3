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
- **Open pull requests:** #1457 `ai/e31-t4e1` (T4e1); watch it until it merges. Merged in increment 4: #1448 (T4d3), #1441 (T4d2), #1432 (T4d1c), #1418 (T4d1b), #1409 (T4d1a),
  #1403 (T4d1a's flag, `shared/`), #1391 (T4c), #1382 (T4b), #1369 (T4a), #1361 (T4); increment
  3's and earlier in `E31-log.md`.
- **Versions:** battle action encoding v13, observation encoding v23 (E25 T38a: the reach
  block), replay format v33 (BAT-Q65), the adventure env's action encoding v24 (E09 T59a), C ABI
  v38 (E25 T38a; v37 `h3_batch_choice`); the computer player's `POLICY_VERSION` 17 (E31 T4e1: #86 without AI-QUIRK-1, a hero's last
  stack swapped, the mine's Leave Guards) and memory encoding v14 (`MEMORY_ENCODING_VERSION`, T4c: the walk's armed
  phase) (`docs/08-work-process.md`, "Versions"). Next ids: AI-Q59, AI-QUIRK-6 (AI-QUIRK-1
  reserved for the slips), AI-STUB-41 (-27 the battle lane's #1292);
  CPU-SIM-013, CPU-STA-009, CPU-SPL-008, CPU-SKL-005, CPU-ART-015, CPU-ARM-010, CPU-TWN-024,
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
  Grail's slip ported; the property tests over the towns; AI-Q49 not reproduced. **Increment 4
  refined 2026-12-03** (AI-Q52; the answers and the fights, every slip of AI-QUIRK-1, trace T-A to
  day 7: T4a to T4e in the epic file and `QUEUE.md`). T4a done (the yes or no and the picks),
  T4b done (the purchases, the exchanges, the level-up; the meeting loop gone), T4c done (a
  computer side's retreat facts and leave question, ADV-STUB-9 lifted; the env answers its agents'
  handed Ballista turns, AI-Q53; the attacker's split), T4d1a done (AI-QUIRK-1 registered and read, the object and skill
  values' nine slips both ways; T4d1 cut in three at the user's choice), T4d1b done (the artifacts'
  11 both ways, AI-Q54's fixed sides), T4d1c done (the army, town and start values' 6, #14
  unreachable; AI-Q55: #13's fixed side, #69 and #71 `cross-lane`), T4d2 done (the towns' and the
  answers' 9 built; #16 unreachable, #28 and #35 nothing to build, #26 and #31 with AI-STUB-33
  and -34; AI-Q56: #23's and #24's fixed sides), T4d3 done (the planning's and the search's 9
  built, #58 nothing to build; AI-Q57: the fixed sides of #2, #34, #56, #74; its sweep found #86,
  colleagues meeting back and forth under `strict-fixed`, a new slip), T4e1 done (T4e cut in two,
  AI-Q58: #86 built both ways, the user's fixed side the heroes' own skills; a hero's last stack
  swapped in an exchange; the mine's Leave Guards answered, CPU-ANS-013; the shipped maps' census:
  no decision left to the default, AI-STUB-6 narrowed). **Next: T4e2** (trace T-A to day 7 with
  one-sided guards, the increment's exit and checkpoint).
  Then E13 (refined in shape, `docs/epics/E13-adventure-ai.md`) once E10 is done whole.
- Working agreement: increments with a user checkpoint (Q41's pattern); the user reviews ADRs and seams.

## Standing traps

Moved to `TRAPS.md`, in four groups: **Ownership** (cross-lane encodings and replays, what `--scope ai` skips), **The computer player (E31)** (its coverage, its workload, the memory), **Environment** (what an agent sees, the batch, the pool's `unsafe`, benchmarks, the census, the encounter sampler, bots' tables) and **Python** (the trainer's resumable state, uv, PyTorch's pinned build, the sandbox's network).

## Recent sessions

### 2026-12-05 — E31 T4e1: #86, the last stack, the census of the defaults

- A cloud clone; the PC's engine set staged at the start. The user cut T4e in two and chose #86's
  fixed side (AI-Q58). The VM restarted while a question waited (the census ran again). Checking
  the fix found a second loop, a dropped exchange errand (a hero's single stack moved into a free
  slot, refused): fixed in both profiles. PR #1457 (`ai/e31-t4e1`).

### 2026-12-05 — E31 T4d3: the planning's and the search's slips

- A cloud clone; the PC's engine set staged at the start (the PC not needed after). The user took
  T4d3 whole over a proposed cut (the planning's four, then the search's six) and chose four
  fixed sides (AI-Q57). The setup's baseline stopped (CI's run on `master`); the VM restarted
  while a question waited (the `master` bench saved before). The blind re-read agreed on #34,
  #56, #58; faithful's workload −1.40 % on `master` by inlining alone (the same games).

### 2026-12-05 — E31 T4d2: the towns' and the answers' slips

- A cloud clone; the PC's engine set staged at the start (the PC not needed after). The user took
  T4d2 whole over a proposed cut and chose #23's and #24's fixed sides and nothing to build for
  #28 and #35 (AI-Q56). The blind re-read agreed on all but #31's site (the visit's University
  purchase, AI-STUB-34's). The setup's baseline ran the light gates; the workload −0.07 % on its
  base (the same games).
