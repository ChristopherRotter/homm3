# RMG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E30** (the custom map generator; `docs/epics/E30-custom-map-generator.md`, decisions 1 to 29, ADR-0032): **done**
  (2026-12-29), increments 1 to 7. `h3 rmg generate --preset sod:default` makes maps at a layout cost of 3.3 % for the original's 14
  to 16 %, at about twice its time, by our own balance measure 13 % unfair for its 23 (two players); `sod:fair` 6 % at about six
  times.
- **The verdict** (increment 7, `E30-log-verdict.md`, "T7d"; 12 000 games of E31's fair player): both presets meet all six goals of
  decision 28. "More even than the original's" may be said of `sod:fair` on M alone, **and only with its caveat:** custom M maps leave
  more games undecided (22 and 23 % for 12 %), which lowers the spread; over the decided games alone the lead is 1.7 standard
  errors, not 2.6. On S it may not be said.
- **Next: E34's batch R**, HotA's generator (`docs/epics/E34-hota.md`), released 2026-12-29 (E34 decision 13; the inbox's entry). Left for later, both change the custom maps and need new games: increment 5's trade
  for `faithful`'s large sizes, and half the measured armies in place of decision 18's estimate (T7d, 3). The verdict is run
  again by `h3 rmg games` and `--judge` (`E30-log-verdict.md`, "The commands"), about 15 hours of one thread.
- **The E30 branches on GitHub** (backups without pull requests; the user allowed all of `e30/*`, 2026-12-22), each with its
  record `docs/epics/E30-log-<name>.md`: `borders`, `optimisers`, `look`, `balance`, `research` (increments 3 and 4's
  research), `obstacles`, `objects`, `joined`, `joined-fill`, `joined-flood` (the prototypes of increments 5 and 6, one lab in
  the end), `inc4` (the base of what is built now), `fair`, `guise`, `flood`, `fairest`, `seas` (the seas by map size
  and ruleset), `close3` (T3d). A branch without new commits of its own is not pushed.
- **E14** (the original's generator, the same map per seed): **done** (2026-12-03, decision 39;
  `docs/epics/E14-original-map-generator.md`, its archive and log; ADR-0029).
- **Open pull requests:** increment 7's closing one from `claude/funny-mayer-ky65j0` and the shared one, ChristopherRotter/homm3#1858 (README, global HANDOFF, BACKLOG, ADR-0032), both opened 2026-12-29, either first. Nothing else is owed.
- **Owns** (`lanes.toml`): `crates/h3-rmg/`, `crates/h3-pack-rmg/`, `h3-map`'s `src/generated*`, `h3-cli`'s `src/rmg/`, `benches/rmg/`, the packs' `rmg.toml`, `rmg-presets.toml` and `rmg-look.toml`, the RMG rules and quirks, E14's and E30's epics, surveys and experiments, this folder.
- **Versions:** `RMG_RULESET_HASH_VERSION` 8, `RMG_GENERATOR_VERSION` 2 (T7e: `strict-fixed`'s maps moved); the core's `RULESET_HASH_VERSION` 56 (shared). `CrtRand` has none. `RMG_OBJECTIVE_VERSION` 5 (ADR-0032 point 8: raised once in a pull request that gives another objective map for the same inputs).
- **Ids:** questions `RMG-Q<n>` (next 8; none open), quirks `RMG-QUIRK-<n>` (next 35; **none open**), stubs `RMG-STUB-<n>` (next 6; none open), E14's decisions closed at 39, E30's at 29; objectives `RMG-AIM-<nnn>` (next 014; 020 to 029 the balance's and the attempts', 040 to 049 the look's; 030, 031 the redraws and recounts; 060, 061 the passages and the moves). Registry: 80 of 128 positions taken (52, 53, 56 to 72, 74 to 79 the rmg lane's flags, 73 the town lane's); `faithful`'s core hash `0x6b2b44bcc8ee8b09` (E14 T7e), `strict-fixed`'s `0x0bd901a144728cc7`.
- **Waiting on other lanes:** the ai lane's Dimension Door the walk does not cast (its inbox, 2026-12-29; harmless here); the ai lane's slow `original_data` example (its inbox, 2026-12-01); the town lane's review of the RoE Conflux import (its inbox, T7e).
- **Working agreement:** a checkpoint with the user per increment (E30 decision 8); tokens first; a big task cut at a seam with the user, worker sub-agents allowed for its parts (2026-11-23); a couple of small tasks or one bigger per session (2026-11-24); quirk candidates asked one by one with their context and consequences (the user, 2026-11-30).

## Recent sessions

### 2026-12-22 to 29 — E30 increments 2 to 7, the epic closed (`claude/funny-mayer-ky65j0`)

A coordinator with parallel workers, as the user asked; #1761, #1773, #1774, #1803, #1806, #1813, #1823, #1831 and #1854 merged; nothing staged. Increment 2: the
settings with presets and tries, the integer model, the search, the census. Increment 3: the borders' repair, the
better search, a sea or none, step 13 at a fourteenth of its instructions with the same maps. Increment 4: the
balance and the look in the generator, the attempts, the seas. Increment 6: redraws and recounts, `sod:fair`. Increment 5: the passages hold, the obstacles'
search. An independent review each (two of increment 5), all findings mended: a hang, a zone in pieces, a player without a
town, ways round guards. Increment 7: the pilots, the tool that judges, the verdict's games and
four questions about them (T7d). Records: `docs/epics/E30-log.md` and `E30-log-*.md`.

### 2026-12-21 (2) — E30 T1c and T1d (`claude/zealous-cannon-c9ecvw`)

The same chat; #1749 and #1756 (T1c) merged; nothing staged. The lab: a lab-only entry of `h3-rmg` (feature `lab`), a float model of step 2's cells, three variants. The original's cost 13.1, its best of eight seeds 9.4, the input's approach 7.4, `hybrid` 6.4, all but the first in about the budget's time; the least zones need no floor. Play's build makes the same maps. T1d: the ADR draft (integers measured at 1.5 to 1.7 times the floats' time) and the checkpoint (RMG-Q5): accepted, the sea and the template by name added, increment 2 cut. Full record: `docs/epics/E30-log.md`, `## T1c`, `## T1d`.

### 2026-12-21 — E30 T1a and T1b (`claude/zealous-cannon-c9ecvw`)

A new chat in a cloud session; #1378 merged; nothing staged (port-only work). T1a: `StepState` carries the kept template and step 6's `Connected`, which records each connection's `Way`s; `LayoutMeasure` over them, eleven objectives in ten-thousandths; `generate`'s output unchanged. T1b: 8 606 cases measured and the original's time per size. Teleports come almost only from zones that do not meet; zone sizes barely follow the template. Full record: `docs/epics/E30-log.md`.
