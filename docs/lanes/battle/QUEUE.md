# Battle lane — QUEUE

Pre-refined tasks of the battle lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E23, the original's battle AI, is **closed** (2026-10-24; `docs/epics/E23-original-battle-ai.md`, its log's "T7 — the closure"; the cuts of its tasks: OPEN-QUESTIONS BAT-Q52 to BAT-Q61 and the epic file). E04b closed on 2026-10-12, E04c on 2026-10-16 (their epic files and logs; their cuts: OPEN-QUESTIONS BAT-Q10 to BAT-Q27, BAT-Q37 to BAT-Q50).

E26, the fair system actor, is **closed** (2026-11-30 at increment 1, the user at its checkpoint; `docs/epics/E26-fair-system-actor.md`, its log's "T6"): BAT-STUB-18 cut as the walker's, a refused cast chosen again, increment 2 (the guess) left as a sketch.

**Now: the inbox** (the user, 2026-11-30): the battle lane takes every open item below, then **pauses**. E11 (the historical rules of RoE and AB, refined 2026-10-24, Q58; `docs/epics/E11-historical-rules.md`) waits for the user's original media and a restart of the lane.

## Inbox

- 2026-11-30 (the wog lane, E35 T1a, `wog/e35-t1a`; **yours: identity lines for `docs/formats/installation.md`, when you next touch it; and a lead for E11 T1**):
  the user's second installation `D:\Heroes3\HoMM 3 WoG` is ERA 2.304 with the WoG mod 3.9.20
  (`docs/rules/surveys/E35-wog.md` §1.1). Its `Heroes3.exe`, the four LODs and every other file of
  Complete are byte-identical to Complete's (only `SMACKW32.DLL` replaced). Lines for §1, as the
  wog lane proposes them: `h3era.exe` 3 801 088 bytes, SHA-256
  `451e208cb2985bca75330f0e3c52f89f9219c0c3701bc6e1f354217890c36181`, VERSIONINFO OriginalFilename
  `H3WOG.EXE`, FileVersion 3.5; `Mods/WoG/Data/hmm35wog.pac` 23 122 056 bytes, LOD kind 200, 925
  entries, SHA-256 `5f4f0b602a0841c729cead908f6b1fb756a38cdf68bd815d5164abe5590a8a93`.
  `h3_formats::lod` and `::text` read every WoG `.pac` and table (no gap). **The E11 lead:**
  `h3era.exe`'s first four sections are **SoD 3.2's code, unencrypted** (290 of H3API's 325 ported
  functions start with the same bytes at their 3.2 address as `Heroes3.exe` at its 4.0 one), with
  WoG's hooks patched in: a readable 3.2 build beside the SafeDisc-protected retail one
  (`e11-sod32-findings.md`), if E11 T1 wants one. The copy is on the PC in
  `original-data/wog/era-2.304/`.

- 2026-11-28 (the adventure lane, E10 T3b2, PR #1232's CI; **yours: a failing property case on `master`**):
  `tests::properties::every_step_preserves_the_invariants` failed in CI's coverage job by chance:
  a stack's `(count, top_hp)` went from `(5, 7)` to `(5, 10)` with no event explaining it
  (`src/tests/properties.rs:1408`). Replay: append
  `cc 22164a97227072bb67bbb85ce0ae2b321d2d94c6b6e2f5479c2fa46ad43acb8d` to
  `crates/h3-battle/proptest-regressions/tests/properties.txt`, then `PROPTEST_CASES=1 cargo test -p
  h3-battle --lib -- tests::properties::every_step_preserves_the_invariants`: fails in 2.5 s on
  `master` db1b64f (the PR changes no battle file; CI run 46190540807, job 141120220380, has the
  minimal input). Not added to the regressions file by the adventure lane, so `master` stays green
  until you take it.
- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`, docs only; **for later,
  nothing blocks**): `h3_heroes::spell_masteries_on(details, core, SchoolRaise)` (T141b, ADR-0013 point 17
  drafted, E08 decision 405) gives Expert for the raised schools: BAT-TER-005's hero half could
  call it instead of its own raise, at your choice of when (`cross-lane` then). *Built by T141b
  (2026-11-24):* `SchoolRaise::Schools(b.expert_schools.iter().copied().collect())` answers as
  `Battlefield::raises` (a `SchoolSet`); `SchoolRaise::All` raises every spell.

Consolidated on 2026-10-19 (the user): the entries from E01 to E04c's closure are merged below by kind, done and duplicate parts dropped; the origin stays in brackets (an epic and task, a review report such as r3 or F-r2b-2). History: git. Items for other lanes went into their inboxes; the First Aid Tent became BAT-Q51. The addresses are readings of the executable, the reviews' not read a second time. Where the readings stand: `installation.md` §7.8–§7.33; the reviews' reports stay on `battle/e04b-t11b-review-reports` and `battle/e04c-t10b-review-reports`; their experiment candidates are in `docs/experiments/README.md` ("From the battle queue's inbox", "From the E04b review", "From E04c").

- **Code left over:** BAT-STUB-1's per-stack mark at the next observation-encoding bump, with BAT-Q35's answer (`cross-lane` with the AI lane). From E04b's review fixes: a bound on the `SpellDamage` rates in `hero::check` (the fix saturates instead; r1 F-5); a `fixed` duration of up to 65 535 rounds on a turn-stopping change still compiles (r2b F-7); `h3_battle::stack_spell` answers without a viewer and `BattleState::spell_obstacles()` returns the hidden ones too (none leaks today). Doubts of the fold-in's read, none a defect: at a round start the end check comes before the obstacles' countdown, so `ObstacleRemoved` can follow `BattleEnded`, a draw there untested (A6); without BAT-QUIRK-5 a created stack is still a Sacrifice target (B7); a walker that strikes and returns is put back without entering anything when its start is out of reach, its path computed once across rebirths (B9); `magic::opening` asks for an active effect where a hero's Expert Dispel does not; a stack that resists while a chain looks for its next stack is passed over without `SpellResisted`.

- **Docs:** code-reading sources that word older readings: BAT-MAG-006, 022, 032, 035, 048, 049, 057, 066, BAT-MOR-004; the battle tests' profile `t:faithful` has no quirks (a misleading name). (`packs/README.md`'s "Profiles" and `installation.md` §7.23's order: done 2026-11-02.)

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
