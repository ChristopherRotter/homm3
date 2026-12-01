# Battle lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **The lane is paused** (the user, 2026-11-30); its filed inbox finished 2026-12-01 (the user chose
  all of it: the 118th session's entry). Restart it with E11 (`docs/epics/E11-historical-rules.md`,
  Q58: T1 with the user's RoE and AB media), with the user's answers to BAT-Q67 to BAT-Q77 and
  batch 2i's results, or the user's choice.
- **Open pull request (watch until merged):** the one on `battle/inbox-readings` (the readings,
  the fixes, batch 2i, this HANDOFF; `cross-lane`). Merged 2026-12-01: #1275 (`exe.py switch`,
  `BattleSetup.leave_question`, ADR-0013 point 7, ADR-0027 point 15), #1276 (BAT-Q65 (b)).
- E26 closed 2026-11-30, E23 2026-10-24. E05, `h3-sim` and `h3-ffi` are the AI lane's (AI-Q1),
  `h3-heroes` the adventure lane's.
- **Open:** BAT-Q28 (rows 1, 3, 5, 6, 11, 12), BAT-Q32, BAT-Q35, BAT-Q58, BAT-Q66, BAT-Q67 to
  BAT-Q77 (the readings' and BAT-Q65's; batch 2i decides most), BAT-STUB-1, BAT-STUB-19, Q43.
  **Batch 2i** (`docs/experiments/README.md`): 24 rows in three hot-seat sessions, for the user.
- **Versions:** battle state hash v57 (BAT-Q65), battle part hash v8, `h3_battle_ai::POLICY_VERSION`
  21 (E-1: the threat records on the pathfinder's marks); the AI lane's replay format v33; shared:
  core ruleset hash v54, protocol v93. Next ids: BAT-Q78, BAT-QUIRK-31, BAT-STUB-20, BAT-AI-028,
  BAT-TER-007, BAT-SIE-030, BAT-WAR-010; survey D-24, S-30.
- Working agreement: increments with a user checkpoint (Q41); the user confirms seams and ADRs;
  batches by the user or an agent; small increments (2026-10-19).

## Standing traps

Moved to `TRAPS.md`, in four groups: **Battle code** (paths, stack ids, two-hex stacks, relations, abilities, hero spells, dead stacks' effects, hidden information, and the computer's walker, scores, odds, casts and predictions), **Tests**, **Packs, replays, benchmarks** (a behaviour change or a quirk flag re-hashes the golden replays and baselines) and **Process**. Area traps live where they are used: experiments `docs/experiments/README.md`, replays `fixtures/README.md`, packs `packs/README.md`, code reading `docs/exe/README.md`.

## Recent sessions

### 2026-11-30 to 12-01 (118th) — the filed inbox finished

The user chose all of it; sub-agents by task. `exe.py switch` follows `dec` and signed `add` (#1275).
BAT-Q65 (b) built (#1276): only the automatic Ballista asks (§7.68), BAT-Q77. The filed points read
in `Heroes3.exe` (§7.63 to §7.67): questions BAT-Q67 to BAT-Q76, batch 2i; fixes built (the
surrender's halving first, an obstacle off another's anchor, Fire Shield's order, stage 1 at a rate
of 0, a turret without shots a shooter, the Faerie Dragon's key under the Orb, the threat records
on the pathfinder's marks, a berserk walk searching anew); 261 automatic rounds in one command
measured (about 2 ms, no bound); the draw-order points not built (the battle's stream is not the
original's). Nothing half-done.

### 2026-11-30 (117th) — E26 closed, the inbox filed, the lane paused

E26's checkpoint with the user: the shooter's cut, a refused cast chosen again (the hero's
without its spell, a creature's as the stack's action; found as the AI lane's stalled game),
the epic closed without increment 2. The invariants property's chance failure fixed (a Cure's
event). The inbox filed: notices archived, E11 leads into E11, readings to the experiments
README, the tooling to BACKLOG, E31 T1b answered by the user (1 and 2 a faithful quirk, 3 the
adventure AI's); its code items done or decided (the archive's note). Nothing half-done.

### 2026-11-15 (116th) — the inbox

The user chose the whole inbox but CLT-Q63 (a), which became a question (BAT-Q65). Built: the
start split (CLT-Q69 (a)); G1 across the wire (v69, ADR-0013 point 9 in a `shared/` PR); the
world property's siege case (a hypnotized stack under the other hero's guessed defences: a known
gap, BAT-STUB-19). Read: Acid Breath has nothing a dispel could end; the Angelic Alliance joins
for any of the player's heroes (against VCMI and the wiki: BAT-Q66); the Stronghold's obstacle
branch (the draw queued for E11). Kept: the Catapult's draw (stream only). No battle hash moved.
