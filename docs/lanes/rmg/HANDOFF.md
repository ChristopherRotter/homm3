# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E30** (the custom map generator; `docs/epics/E30-custom-map-generator.md`, decisions 1 to 28, ADR-0032):
  phase 1 the layout (increments 1 to 3) is **closed** (2026-12-22, decision 17's thresholds): `h3 rmg generate --preset
  sod:default` makes maps at a layout cost of 3.3 % for the original's 14 to 16 %. Phase 2 obstacles and objects (4 to 6) is
  **closed** (2026-12-29). What is left is the verdict by simulated games (7).
- **Increment 4** (the balance and the look judge every finished custom map, a failed one is made again; seas by the map's
  size and the ruleset; decisions 18, 19, 22, 23, 25) is closed. The custom maps are as fair as the original's, not
  fairer: that is increments 6 and 5.
- **Increment 6** (the fairest of several finished maps, `sod:fair`; the islands' seas; decisions 21 and 26) is closed: custom
  maps are fairer than the original's by our own measure (two players 13 for 23, 0 is fair; `sod:fair` 6). Whether games
  between computer players bear that out is increment 7's question; its pilot has not shown it.
- **Increment 5** (the guards between zones hold, the obstacles' search; decisions 24 and 27) is closed: nobody walks round those guards
  but where the map leaves no other way. The search makes the default no fairer than increment 6 did, as it takes its time from the
  recounts.
- **Next:** **increment 7's games** (decision 28: the goals, and how they are read, fixed before any game; the epic's "The verdict"). They
  run since 2026-12-29 01:07 UTC in the coordinator's sandbox (`h3 rmg games`, build 8739810a2, seeds from 10 000, about 12
  hours on two threads). Lost with the sandbox, they are played again from the merged generator: S and M `--maps 200 --games 5 --days
  112`, L and XL `--maps 20 --games 1 --days 224`, `--same-town true --seed 10000 --generators original,sod:default,sod:fair`, then
  `--judge`. The merged generator makes the same maps on the seeds played (checked, 1 350 of them). The pilots
  (`E30-log-verdict.md`): our measure foretells the winner weakly, and custom maps are not shown to play more evenly
  than the original's.
- **The E30 branches on GitHub** (backups without pull requests; the user allowed all of `e30/*`, 2026-12-22), each with its
  record `docs/epics/E30-log-<name>.md`: `borders`, `optimisers`, `look`, `balance`, `research` (increments 3 and 4's
  research), `obstacles`, `objects`, `joined`, `joined-fill`, `joined-flood` (the prototypes of increments 5 and 6, one lab in
  the end), `inc4` (the base of what is built now), `fair`, `guise`, `flood`, `fairest`, `seas` (the seas by map size
  and ruleset), `close3` (T3d). A branch without new commits of its own is not pushed.
- **E14** (the original's generator, the same map per seed): **done** (2026-12-03, decision 39;
  `docs/epics/E14-original-map-generator.md`, its archive and log; ADR-0029).
- **Open pull requests:** increment 5, ChristopherRotter/homm3#1854 (opened 2026-12-29). Owed after it: a `shared/` one for the README's row, the global HANDOFF, ADR-0032's sentence on the passages and `BACKLOG.md`'s old E30 line.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/`, the packs' `rmg.toml`, `rmg-presets.toml` and `rmg-look.toml`, the RMG rules and quirks, E14's and E30's epics, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 56 (shared). `CrtRand` has none. `RMG_OBJECTIVE_VERSION` 5 (ADR-0032 point 8: raised once in a pull request that gives another objective map for the same inputs).
- **Ids:** questions `RMG-Q<n>` (next 8; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 6; none open), E14's decisions closed at 39, E30's at 28; objectives `RMG-AIM-<nnn>` (next 014; 020 to 029 the balance's and the attempts', 040 to 049 the look's; 030, 031 the redraws and recounts; 060, 061 the passages and the moves). Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (E30 decision 8); tokens first; a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-22 to 29 — E30 increments 2 to 6, 7 begun (`claude/funny-mayer-ky65j0`)

A coordinator with parallel workers, as the user asked; #1761, #1773, #1774, #1803, #1806, #1813, #1823 and #1831 merged; nothing staged. Increment 2: the
settings with presets and tries, the integer model, the search, the census. Increment 3: the borders' repair, the
better search, a sea or none, step 13 at a fourteenth of its instructions with the same maps. Increment 4: the
balance and the look in the generator, the attempts, the seas. Increment 6: redraws and recounts, `sod:fair`. Increment 5: the passages hold, the obstacles'
search. An independent review each (two of increment 5), all findings mended: a hang, a zone in pieces, a player without a
town, ways round guards. Increment 7: the pilots, the tool that judges, the games started. Records: `docs/epics/E30-log.md` and `E30-log-*.md`.

### 2026-12-21 (2) — E30 T1c and T1d (`claude/zealous-cannon-c9ecvw`)

The same chat; #1749 and #1756 (T1c) merged; nothing staged. The lab: a lab-only entry of `h3-rmg` (feature `lab`), a float model of step 2's cells, three variants. The original's cost 13.1, its best of eight seeds 9.4, the input's approach 7.4, `hybrid` 6.4, all but the first in about the budget's time; the least zones need no floor. Play's build makes the same maps. T1d: the ADR draft (integers measured at 1.5 to 1.7 times the floats' time) and the checkpoint (RMG-Q5): accepted, the sea and the template by name added, increment 2 cut. Full record: `docs/epics/E30-log.md`, `## T1c`, `## T1d`.

### 2026-12-21 — E30 T1a and T1b (`claude/zealous-cannon-c9ecvw`)

A new chat in a cloud session; #1378 merged; nothing staged (port-only work). T1a: `StepState` carries the kept template and step 6's `Connected`, which records each connection's `Way`s; `LayoutMeasure` over them, eleven objectives in ten-thousandths; `generate`'s output unchanged. T1b: 8 606 cases measured and the original's time per size. Teleports come almost only from zones that do not meet; zone sizes barely follow the template. Full record: `docs/epics/E30-log.md`.
