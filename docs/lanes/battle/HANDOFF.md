# Battle lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **Next: E34's batch B**, HotA in battle (`docs/epics/E34-hota.md`), released 2026-12-29 (E34 decision 13; the inbox's entry).
- Before it the lane was paused (the user, 2026-11-30); its inbox was swept on 2026-12-28. Left, all in
  `QUEUE.md`: **WOG-Q5** (the SoD battle bugs ERA fixes, waiting for ERA's files) and **BAT-2i** (the open experiments, an agent's under Wine with the original files, OV-2 first).
  After batch B: these, E11 (`docs/epics/E11-historical-rules.md`, Q58: T1 with the
  user's RoE and AB media; its differences are ADR-0031's switches), or the user's choice.
- **Open pull request:** the inbox sweep's combined pull request,
  branch `adventure/inbox-sweep-2026-12-28` (`cross-lane`). #1292 merged on 2026-12-01.
- E26 closed 2026-11-30, E23 2026-10-24. E05, `h3-sim` and `h3-ffi` are the AI lane's (AI-Q1),
  `h3-heroes` the adventure lane's.
- **Open:** BAT-Q28 (rows 1, 3, 5, 6, 11, 12), BAT-Q32, BAT-Q35, BAT-Q58, BAT-Q66, BAT-Q67 to
  BAT-Q77 (the readings' and BAT-Q65's; batch 2i decides most), BAT-STUB-1, BAT-STUB-19, Q43.
- **Versions** (2026-12-28, from the code): battle state hash v57, battle part hash v8, pack format
  v56, `h3_battle_ai::POLICY_VERSION` 22; the AI lane's battle replay format v33; shared: core ruleset
  hash v56, protocol v169, the quirk registry's 97 positions (next `QuirkFlag(97)`). Next ids:
  BAT-Q78, BAT-QUIRK-31, BAT-STUB-26 (20 to 24 unused), BAT-AI-028, BAT-TER-007, BAT-SIE-030, BAT-WAR-010; survey
  D-24, S-30.
- Working agreement: increments with a user checkpoint (Q41); the user confirms seams and ADRs;
  batches by the user or an agent; small increments (2026-10-19).

## Standing traps

Moved to `TRAPS.md`, in four groups: **Battle code** (paths, stack ids, two-hex stacks, relations, abilities, hero spells, dead stacks' effects, hidden information, and the computer's walker, scores, odds, casts and predictions), **Tests**, **Packs, replays, benchmarks** (a behaviour change or a quirk flag re-hashes the golden replays and baselines) and **Process**. Area traps live where they are used: experiments `docs/experiments/README.md`, replays `fixtures/README.md`, packs `packs/README.md`, code reading `docs/exe/README.md`.

## Recent sessions

### 2026-12-28 (120th) — the inbox sweep

One of six parallel sessions, without the original files. The review entries looked at and archived
(`QUEUE-ARCHIVE.md`'s first note has the findings). Fixed: a search agent's world of a hidden battle kept the
other side's real hero for the simulation. Origin comments on three ports from VCMI; BAT-END-004 names
GAM-BAT-017; under the Hourglass a negative luck is 0 too (policy version 22). Task BAT-2i cut.
Beside it, with the user's `Heroes3.exe`: the original's obstacles for a tile (MCL-Q49, BAT-GEO-004), which
moved 45 golden games (`crates/h3-cli/tests/adventure_replays.rs`, "The original's obstacles").
Nothing half-done.

### 2026-12-01 (119th) — E18's inbox

The user chose all of it, the counts' rows all now, `h3-ffi` cross-lane. Scenarios carry `ranking`
and `[scenario.options]`; `compile_setup`; `h3-ffi` and `bench-computer` on a setup. War machine
kinds (CT-4 to CT-6, CT-10): roles from data, a kind its role's place or a `[[war_machine]]` row,
capacity four; SoD's hashes kept. CT-7, CT-14, CT-15, CT-29 built, the other rows checked
(`QUEUE-ARCHIVE.md`'s entry). E11's T4 folded into ADR-0031. WOG-Q5 prepared (item 1 an ERA
rule, the user). `h3-sim`'s town-map test disabled at the user's word (AI-STUB-27, lifted 2026-12-22).

### 2026-11-30 to 12-01 (118th) — the filed inbox finished

The user chose all of it; sub-agents by task. `exe.py switch` follows `dec` and signed `add` (#1275).
BAT-Q65 (b) built (#1276): only the automatic Ballista asks (§7.68), BAT-Q77. The filed points read
in `Heroes3.exe` (§7.63 to §7.67): questions BAT-Q67 to BAT-Q76, batch 2i; fixes built (the
surrender's halving first, an obstacle off another's anchor, Fire Shield's order, stage 1 at a rate
of 0, a turret without shots a shooter, the Faerie Dragon's key under the Orb, the threat records
on the pathfinder's marks, a berserk walk searching anew); 261 automatic rounds in one command
measured (about 2 ms, no bound); the draw-order points not built (the battle's stream is not the
original's). Nothing half-done.
