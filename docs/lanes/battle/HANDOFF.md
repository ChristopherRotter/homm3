# Battle lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md` (read the group for the area you touch).

## Current state

- **The lane is paused** (the user, 2026-11-30): E26 closed, its inbox filed and its code items
  done; restart it with E11 (`docs/epics/E11-historical-rules.md`, Q58: T1 with the user's RoE
  and AB media) or the user's choice. E23 closed 2026-10-24.
- **E26, the fair system actor, closed 2026-11-30** at increment 1 (`docs/epics/E26-fair-system-actor.md`,
  its log's T6): `h3_battle_ai::choose_fair` (BAT-AI-025); at the checkpoint a hypnotized shooter
  leaves itself out (BAT-STUB-18 closed, BAT-Q58 now names the shooter), and a cast the battle
  refuses is chosen again (ADR-0027 point 3 amended; the AI lane's stalled game); increment 2,
  the guess, left as a sketch. `POLICY_VERSION` 20.
- **Open pull requests (watch until merged):** [#1247](https://github.com/ChristopherRotter/homm3/pull/1247) (`battle/e26-closure`, `cross-lane`: the
  AI lane's bots reports, BACKLOG, README, ADR-0027), [#1249](https://github.com/ChristopherRotter/homm3/pull/1249) (`battle/invariant-hp`: a Cure that
  gives back Poison's hit points names the stack), [#1250](https://github.com/ChristopherRotter/homm3/pull/1250) (`battle/inbox-2026-11-30`, stacked
  on #1247, labelled `cross-lane` for it: the inbox filed, this HANDOFF; merge `master` into it once #1247 is merged).
- E05, `h3-sim` and `h3-ffi` are the AI lane's (AI-Q1), `h3-heroes` the adventure lane's.
- **Open:** BAT-Q28 (rows 1, 3, 5, 6, 11, 12), BAT-Q32, BAT-Q35, BAT-Q58, BAT-Q65 (the user's
  design choice), BAT-Q66 (an experiment row first), BAT-STUB-1, BAT-STUB-19, Q43. The readings
  and experiment candidates of the old inbox: `docs/experiments/README.md`, "From the battle
  queue's inbox, 2026-11-30".
- **Versions:** battle state hash v56, battle part hash v8 (E08 T124a; the encodings, replay
  format v32 and C ABI are the AI lane's), `h3_battle_ai::POLICY_VERSION` 20; shared: core
  ruleset hash v53, pack format v53, protocol v69, quirk flags 67 (56 to 67 the rmg lane's, E14; the faithful hashes moved with them). Next ids: BAT-Q67, BAT-QUIRK-31, BAT-STUB-20, BAT-AI-027, BAT-TER-007,
  BAT-SIE-030, BAT-WAR-009; survey D-24, S-30.
- Working agreement: increments with a user checkpoint (Q41); the user confirms seams and ADRs;
  batches by the user or an agent; small increments (2026-10-19).

## Standing traps

Moved to `TRAPS.md`, in four groups: **Battle code** (paths, stack ids, two-hex stacks, relations, abilities, hero spells, dead stacks' effects, hidden information, and the computer's walker, scores, odds, casts and predictions), **Tests**, **Packs, replays, benchmarks** (a behaviour change or a quirk flag re-hashes the golden replays and baselines) and **Process**. Area traps live where they are used: experiments `docs/experiments/README.md`, replays `fixtures/README.md`, packs `packs/README.md`, code reading `docs/exe/README.md`.

## Recent sessions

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

### 2026-11-03 (115th) — CLT-Q40 carried, seam to wire

The user chose the source on the effects, `h3-heroes`' derivation with it and every source kind
(BAT-Q64). Built across the lanes: contracts, battle (state v55, public observation, unclamped
values computed in `materialize`: on demand they cost the AI batch +4 %), scenario and replay files
(v32), wire (v37), the clients' call sites; replays rehashed, benches within 0.2 % of `master`.
ADR-0013 points 3 and 9, ADR-0023 point 2 amended. Nothing half-done.
