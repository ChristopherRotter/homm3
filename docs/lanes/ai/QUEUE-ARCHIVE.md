# AI lane — QUEUE archive

Finished history and informational notices moved out of `QUEUE.md` on 2026-10-24, verbatim, so that the queue holds only what is open. Nothing here is a task. Grep it when a doc, a decision or a commit cites an entry (`git grep -n 'T21b' docs/lanes/ai/QUEUE-ARCHIVE.md`). New finished items are appended at the top of their section.

## Completed tasks (the "Tasks" text as it stood on 2026-10-24)

**E31's task text at its closure** (moved 2026-12-23, T7f; the records `E31-log.md`):

**E31** (`docs/epics/E31-original-computer-player.md`, AI-Q22; refined 2026-11-21): in progress
(since T45, AI-Q23); **increment 1 closed 2026-11-24** (AI-Q31), **increment 2 closed
2026-12-01** (T2k, AI-Q44, AI-Q45), **increment 3 closed 2026-12-03** (T3g, AI-Q51; AI-Q49 not
reproduced), **increment 4 closed 2026-12-07** (T4e2, AI-Q59), **increment 5 closed 2026-12-10**
(T5i, AI-Q76: 1 600 games to day 28 without a problem, the budget per map size), **increment 6
closed 2026-12-16** (T6g, AI-Q93: the fair variant; 1 600 games of each variant to day 28, the
budget held); their tasks in
`QUEUE-ARCHIVE.md` or `E31-archive.md`, their records in `E31-log.md`.

- **E31 increment 7** (fair against faithful head to head, the closure; refined 2026-12-21, AI-Q94;
  the epic file's "Increment 7": its decisions and task table). Done: T7a, T7b, T7c1 to T7c4 (the
  fair variant's lost games read, four faults fixed; three guesses of its world changed; the audit),
  T7c5 to T7c8 (the scores of policy 33, 40 and 41, the turns' cost cut), T7c9 (both variants'
  turn times, inside the budget), T7d1 to T7d8 (the rules and stubs built before the full run),
  T7d12 (the fair player pays for what its seat is given, AI-Q101), T7d13 (a gate closed after a
  trip and back, AI-Q102), T7e (the fair variant the default, AI-Q100), T7f1 and T7f2 (the full
  checks and the benches' baselines). Left:
  - **T7f**, the closure.
- **After E12's increment 4** (the adventure lane's T38 to T41, `docs/lanes/adventure/QUEUE.md`):
  **the computer policy's half**. Its pull requests change the policy's code themselves
  (`cross-lane`) and close `AI-STUB-25` (T38, the free Dimension Door), `-24` (T38, T39, the fog and
  the flyer's stop), `-5` (T40, the patrol's five places) and `-39` (T41, the meeting with an ally's
  hero). Left for this lane: a review of each against the original, the traces compared again
  (`docs/epics/E12-design.md` §72), and whatever of the four stubs a task leaves open. The fair
  variant asks for none of the computer-only abilities (there, "The inboxes").

**E31 increment 7, T7a to T7d8's task text** (moved 2026-12-22; T7c, T7e and T7f stay in `QUEUE.md`; the records `E31-log.md` T7a to T7d8):

- **E31 increment 7** (fair against faithful head to head, the closure; refined 2026-12-21,
  AI-Q94; the epic file's "Increment 7": its decisions and task table). T7a done (AI-STUB-45
  lifted); T7b cut in two (AI-Q95), T7b1 done (`Host::seated`, a variant each seat; ADR-0030
  point 14 amended, #1740), T7b2 done (`h3 ai duel`). **Next T7c**, the measurement
  (`TRAPS.md`, "The duel"): from T7b2's trial run (`E31-log.md` T7b2: the fair variant about
  0.24 generated, 0.22 shipped with no win in 120 games, 112 days) (1) read a few of the fair
  variant's lost games first: is the gap the hidden information's or a fault of the variant's?
  A fault is fixed before the full run. (2) The day limit and the number of maps (the interval
  wanted) from the trial's ends. (3) The full run, both variants' turn costs against point 13
  (Good to Go watched). (4) The checkpoint on the gap, which cuts T7d. Then T7d the guesses
  (AI-STUB-44), T7e the callers' defaults, T7f the closure.

**E31 increment 5, T5a to T5i** (moved 2026-12-10, done: `E31-log.md` T5a to T5i; increment 5 closed, AI-Q76):

- **E31 increment 5** (whole games to a day limit; refined 2026-12-07, AI-Q60, T5: the epic
  file's "Increment 5", the record `E31-log.md` T5), one session each, in this order (T5a done,
  AI-Q61; T5b done; T5c done, AI-Q62: its C ABI and `h3env` moved to E13's increment 1; T5d1
  done, AI-Q63: T5d cut in two; T5d2 the server lane's, AI-Q64; T5e1 done; T5e2 done, AI-Q65:
  its findings in `E31-log.md` T5e2; T5f1 done, AI-Q66: the round-30 rule, the sweep all
  computers; T5f2 done, AI-Q67; T5g done, AI-Q68, AI-Q69: the Grail, `E31-log.md` T5g; T5f3
  done, AI-Q70: the walk's stretch priced live, `E31-log.md` T5f3; T5h done, AI-Q71 to AI-Q74:
  trace T-B equal on days 1 to 7, AI-STUB-32 lifted, the movement bonus and the puzzle's masks
  `cross-lane`, `E31-log.md` T5h):
  - **T5i** — the close: the sweep again, the budget per map size at the checkpoint (ADR-0030
    point 13, `shared/`), the stubs' list, the exit's audit. **Next.**

**E31 increment 3, T3a to T3g** (moved 2026-12-03, done: `E31-log.md` T3a to T3g; increment 3 closed, AI-Q51):

- **E31 increment 3, the towns** (refined 2026-12-01, AI-Q46; the epic file's "Increment 3",
  its record `E31-log.md` T3): seven tasks by dependency, about one session each, T3a and T3b
  small enough to pair. **T3a done** (2026-12-01: the trades, the run's real purchases, the
  formation and the frame's errands, `E31-log.md` T3a; no caller yet; AI-Q47 the computer's own
  trade lot a faithful quirk for the town lane). **T3b done** (2026-12-02: the defence recruits
  of the start and the middle, the middle's start, the join without room; `POLICY_VERSION` 3,
  memory v8; `E31-log.md` T3b). **T3c done** (2026-12-02: the build choice, the original's
  buildable-now set and the Grail's slip cost, the two-day mark kept by the policy;
  `POLICY_VERSION` 4, memory v9; `E31-log.md` T3c). **T3d done** (2026-12-02: the hires with
  the prospects, the allies' gifts, the middle whole; `POLICY_VERSION` 5, memory v10; AI-Q48;
  `E31-log.md` T3d). **T3e done** (2026-12-03: the town visit, the exchange carried out, the
  recruits and the dwelling, the guild, the book, the war machines, the University; `POLICY_VERSION`
  6, memory v11; AI-Q49 for the checkpoint; `E31-log.md` T3e). **T3f done** (2026-12-03: the
  equipped value with the stacks' morale and luck read whole, the arrangement after a gain as the
  human's artifact moves, the Artifact Merchants at the human's prices; the visit's two-hero
  exchange an asymmetry stubbed, AI-Q50; `POLICY_VERSION` 7, memory v12; `E31-log.md` T3f).
  **T3g done** (2026-12-03: trace T-C days 1 to 7 equal in every row, T-A again without the Grail
  cost zeroed; the property tests over the towns and their bug, a level-up inside an errand;
  `POLICY_VERSION` 8; `E31-log.md` T3g). **Next:** increment 3's checkpoint with the user
  (AI-Q49; the exit's rows not reached on T-C: the merchants' purchases, the guild's levels, the
  University, the gifts), then increment 4's refinement.

**E31 increment 2, T2b** (moved 2026-11-25, done: `E31-log.md` T2b; not cut, AI-Q33):

  - **T2b — the simulated combat, the sides and the melee** (next; survey §2.2; the epic file's
    table: `sim_combat_start` 0x423EE0, `sim_side_build` 0x424120, the walls, the speed, the
    damage taken and spread, the wipe, the hold, the finish, the engagement, the run, the stack
    lists, `sim_apply_losses` 0x424880; about 2 700 of the original's instructions): measure its
    size at the start and confirm a cut by size; its values through `SignedX87` / `X87`;
    `Heroes3.exe` staged for the blind re-reads. T2a's frame (`h3_game::computer`,
    `h3_sim::computer::play` and its property tests, `h3 ai computer`) is its harness.

**E31 increment 2, T2a** (moved 2026-11-25, done: `E31-log.md` T2a):

  - **T2a — the frame** (survey §1.1 to §1.4, §1.6; ADR-0030 points 2, 3, 5, 13; about 1 400 of the
    original's instructions): `h3_game::computer::choose` and `Memory` (a plain value, its
    canonical encoding and hash), `POLICY_VERSION`; the turn's loop of `ai_player_turn` 0x525E80
    (the phases, the heroes' order of `ai_next_hero` 0x526A90, both passes, the done marks, the
    end), each hero's turn done at once until T2i and T2j, then `EndTurn`; an open decision answered
    by `default_answer` behind a stub until increment 4. The property tests (random maps, five
    shipped maps, all five difficulties: every command legal, a turn ends within a bound of
    commands, the same command for the same state, memory and stream), the benchmark's workload in
    `benches/ai/`; the `CPU-TRN-` ids. Measure its size at the start; then tell the map-client lane
    the entry point (its inbox: `MCL-STUB-5`'s hot seat, one command a call, the battle side by the
    host's seat). `Heroes3.exe` staged for the blind re-reads where a step is unclear.

**E31 increment 1, T1a1 to T1b** (moved 2026-11-24, done: `E31-log.md` T1a1a to T1b; increment 1 closed, AI-Q31):

- **E31 T1a1 — the frame, in three parts** (AI-Q24): **done** 2026-11-23 (`E31-log.md` T1a1a
  to T1a1c; the survey's §1).
- **E31 T1a2 — the values, in four parts** (AI-Q25: T1a2b to T1a2d read by sub-agents):
  **done** 2026-11-23 (`E31-log.md` T1a2; the survey's §2).
- **E31 T1a3 — the towns and the answers, in four parts** (AI-Q26): **done** 2026-11-24 (T1a3c
  and T1a3d each in two, one half read by a sub-agent, AI-Q27, AI-Q28; `E31-log.md` T1a3a to
  T1a3d; the survey §3, the table of choices and rules §3.6).
- **E31 T1a4 — the rest of the code, in three parts** (AI-Q29: T1a4a and T1a4b read by
  sub-agents): **done** 2026-11-24 (`E31-log.md` T1a4; the survey §4: every function in a phase,
  the draws, the floats, what persists). **T1a done.**
- **E31 T1b — the survey finished, the ADR draft, the checkpoint** (the epic file's T1b row):
  each phase's rules, the hidden reads in one list, the asymmetries (§3.6's rows into the lanes'
  inboxes), the engine's gaps per epic; the ADR draft; the trace's plan; increments 2 to 7 cut
  with exit criteria; the checkpoint AI-Q23. The second look at the quirk candidates of §1 to §4
  (T1a4 alone 23; the turn start's reseed through the Grail target, §4.4, and the records set
  only at the program's start, §4.6, want a confirmation experiment). Measure it at its start
  and confirm a cut by size (the user, 2026-11-23 and 2026-11-24: a couple of small tasks or one
  bigger one a session).
- **E31 T1b** done 2026-11-24 (AI-Q30, AI-Q31; `E31-log.md` T1b).

**E25 increment 8, T36** (moved 2026-11-18, done: `E25-log.md` T36; T36 and increment 8 closed):

- **T36 — The long run and its checkpoint** (refined 2026-11-16, decision 4; the user's choice
  at T35, of four offered: not #2's regime nor the anchor's at 40 M, about 37 and 42 hours, nor
  E25 closed on #2): **`e25-anchor-1` resumed from 2 M to 20 M**, its config as built for 20 M
  (`configs/e25-anchor.toml`: #2's settings with #2 for the fair actor as the imitation loss's
  teacher: T27's clone, the loss 0.5 falling to 0 at 10 M, the rate 2.5e-4 annealed to its floor
  1.25e-5 at 20 M, reward v1; T34 (b) at 2 M: #2's level, 0.496 ± 0.002 head to head, its
  entropy 1.35). T35's read: the outcome's weight moves nothing, reward v1
  stays. **Run** 2026-11-18 (`E25-log.md` T36: 20 M in 1 185 minutes; both gates rejected the
  learner against its 2 M network, so `best.pt` is T34's): **the 20 M network's measures next**
  (the commands below, on `checkpoint.pt`; the files uploaded with the record were T34's).
  - **Its question:** does a taught run pass #2's plateau once the teacher's loss ends (T34 (b)
    reached #2's level in 2 M, leaving 18 M; T33: PPO from #2 itself did not pass it).
  - **The measures:** (a) the fixed head-to-head of the run's promoted network (`best.pt`)
    against #2 (± 0.002); (b) its ladders (500 a kind): the report set against all five
    opponents and the neutral set; (c) the update records (the teacher's agreement, the
    entropy, KL, clip) beside #2's run at the same samples. If the run's last gate rejected its
    learner, (a) and (b)'s system rows for `checkpoint.pt` too.
  - **The rule, stated before it runs** (decision 1 of increment 8): against the faithful
    (all-seeing) actor a win rate beyond its interval (the rate less its 95 % half-width above
    0.5, about 0.519 at 500 a kind) and a positive value, decision 1's other parts kept (the
    neutral set's value above +0.285, a win rate above 0.5 and a positive value against Random,
    Aggressor and Greedy; the fair actor beside): **the aim met**, the network the current best,
    E25's exit criteria checked at the checkpoint. Not met, but (a) above #2 by more than two
    standard errors (at least 0.504): the current best, E25's next step at the checkpoint. Within
    or below: #2 stays; the taught regime does not pass the plateau at 20 M; the checkpoint
    decides between closing E25 on #2 and another lever (expert iteration in Rust, an exploiter
    league).
  - **Budget:** about 19 hours (T34 (b): 2 M in 129 minutes with the teacher, 260 samples a
    second, to 10 M; then T33's 300 without it; the two gates at 10 M and 20 M; the measures
    about 20 minutes). Parts under 2 hours: Ctrl-C, then the same `--resume` line (its `--set`
    a no-op once applied).
  - **The user's commands** (from `python/`; the run done; `best.pt` is T34's 2 M network,
    measured, so these measure the 20 M one; any earlier `*-20m.json` may be overwritten):

        uv run --group train python -m h3env.train.gate --candidate runs/e25-anchor-1/checkpoint.pt --best runs/e25-structure-1/best.pt --device cuda --fixed --json runs/e25-anchor-1/head-to-head-20m.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-anchor-1/checkpoint.pt --device cuda --json runs/e25-anchor-1/ladder-20m.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-anchor-1/checkpoint.pt --set neutral-v1 --device cuda --json runs/e25-anchor-1/neutral-20m.json

    The upload: the three `*-20m.json` (the record and metrics are in; no network). **Acceptance:**
    the record committed (`python/records/e25-anchor-1.json` replaced: the same run, its 20 M
    segments), the measures under `python/records/anchor/` (`e25-anchor-1-*-20m.json`), the
    read in `E25-log.md` T36, E25's next step agreed with the user.

**E25 increment 8, T35** (moved 2026-11-16, done: `E25-log.md` T35; T35 closed):

- **T35 — The probes' checkpoint** (the user, 2026-11-15; `E25-log.md` T35): of four offered
  (the anchor resumed to 20 M; the anchor's regime or #2's at 40 M), **the outcome's weight
  probed first**, decision 6 amended (T30's read: #2 keeps more army than the fair actor in the
  hero battles but wins as often; reward v1 prices the army, the target counts the wins).
  **Prepared, the user's GPU next.**
  - **The probe** `e25-win-bonus-1` (`configs/e25-win-bonus.toml`, test
    `test_increment_8s_win_bonus_probe_is_the_annealed_arm_with_the_bonus`): T33's annealed arm
    (2 M from #2, a quarter of the rate falling to #2's floor, the bonus at 0, seed 1; level with
    #2 at 0.5029 ± 0.0020) with `[ppo] win_bonus` 0.1 (new: a decided battle's last transition
    of each learning side gains 0.1 for its side's win and loses it for its loss, a draw 0, a cut
    battle none; tests `test_the_win_bonus_weighs_only_each_decided_battles_last_transitions`,
    `test_an_outcome_is_a_win_a_loss_or_neither_for_its_side`). Reward v1 lies in [-1, 1], #2's
    hero battles about ±0.09 a seat: the bonus about a seat's value. The evaluation stays
    reward v1.
  - **The measures, T33's:** (a) the fixed head-to-head against #2; (b) the ladders against both
    system actors (500 a kind, ± 0.019; the hero battles' seats against #2's 0.707 and 0.306)
    and on the neutral set; (c) the update records (entropy, KL, clip, the attacker's wins by
    kind) beside `e25-continue-anneal-1`'s.
  - **The rule, stated before it runs:** (a) above the annealed arm's 0.5029 by more than two
    combined standard errors (about 0.006, so at least 0.509), with (b) a positive value against
    the fair actor and the neutral set's above the fair actor's own +0.285: the bonus pays, and
    the long run trains with it (its size, start and length agreed then). Within: the bonus moves
    nothing at this rate and length, reward v1 stays, and the long run is one of the three
    offered. Below by more than two: the bonus costs; reward v1 stays.
  - **Budget:** about 2 hours (T33's round 2: 79 updates, 114 minutes; the measures about 10),
    beyond decision 3's 20 by about 1. Parts under 2 hours: Ctrl-C, then `--resume`.
  - **The user's commands** (from `python/`; `--device cuda` on the user's card):

        uv run --group train python -m h3env.train --config configs/e25-win-bonus.toml --init-from runs/e25-structure-1/best.pt --out runs/e25-win-bonus-1
        uv run --group train python -m h3env.train --resume runs/e25-win-bonus-1
        uv run --group train python -m h3env.train.gate --candidate runs/e25-win-bonus-1/checkpoint.pt --best runs/e25-structure-1/best.pt --device cuda --fixed --json runs/e25-win-bonus-1/head-to-head.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-win-bonus-1/checkpoint.pt --opponents system,system-all-seeing --device cuda --json runs/e25-win-bonus-1/ladder.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-win-bonus-1/checkpoint.pt --set neutral-v1 --device cuda --json runs/e25-win-bonus-1/neutral.json

    The upload: `record.json`, `metrics.jsonl`, `head-to-head.json`, `ladder.json`,
    `neutral.json` (no network). **Acceptance:** the record and the measures committed
    (`python/records/e25-win-bonus-1.json`, `python/records/win-bonus/`), the read in
    `E25-log.md` T35, the long run agreed with the user, T36 refined.

**E25 increment 8, T34** (moved 2026-11-15, done: `E25-log.md` T34; T34 closed):

- **T34 — Training regimes: the search at play and the KL anchor to #2** (refined 2026-11-15,
  decision 3, T32's read; the arms the user's, of four offered: not #2 distilled into a fresh
  96 × 6, whose best case is #2's level, nor straight to T35; **(a) done** 2026-11-15, `E25-log.md`
  T34: no gain at N 16 (0.508 against #2's sampled 0.511) nor N 64 on the hero battles (+0.003,
  inside the interval), so the long run is PPO's; **(b) the user's GPU next**).
  - **(a) The search at play** (the sandbox's CPU, no GPU hours): `h3env.search --report` with #2
    (`runs/e25-structure-1/best.pt`) over its side's worlds (ADR-0025 point 12a), T1c's settings
    (N 16, W 8, k 16, seed 1, T1a's terminal), against the fair actor on the report set v1 (500
    a kind and seat), #2's sampled policy beside it on the same episodes; then N 64 on the hero
    battles' first 200 a seat (`--kinds hero`, new). T1c found no gain with `t7-1` (its values
    told the actions apart by hundredths); #2's critic explains 0.80 of the returns' variance
    (T33), and the hero battles hold its margin (T30). The search runs `hexconv` (test
    `test_the_report_searches_a_structured_network_on_the_kinds_asked`); 56 ms a decision at N 16
    on the sandbox's 4 cores with #2's network size (T1c's `t7-1` 42).
    - **The measures:** the search's and the sampled policy's win rate and value, by kind and
      seat; the cost a decision, the fallbacks, the truncations (a world scores a cut 0, T1c).
    - **The rule, stated before it runs:** the search **gains** if its win rate lies above the
      sampled policy's by more than the interval (0.019 on the report set; 0.031 on the hero
      battles alone, 1 000 games): then T35's question is the search at play as the agent
      (exit criterion 2 allows it) or expert iteration (design §14's T8d, the search in Rust).
      Within it: T1c's verdict holds for #2 too, and the long run is PPO's.
    - **Budget:** about 1.8 hours at N 16 (T1c's 113 637 decisions at 56 ms), about 1 at N 64.
  - **(b) The KL anchor to #2** (the user's GPU): `configs/e25-anchor.toml` (test
    `test_increment_8s_anchor_is_structure_1s_run_taught_by_its_best`): #2's own run
    (`e25-imitate-structure.toml`: from T27's clone, seed 1, the imitation loss at 0.5 falling to
    0 at 10 M) with #2 as the loss's teacher (`[ppo] imitation_teacher`, new: a saved network's
    draws label the learner's decisions, from a generator of its own, checkpointed; test
    `test_a_network_teacher_labels_the_learners_decisions_with_its_own_draws`), so the term is in
    expectation the cross-entropy to #2's policy; its first 2 M samples at #2's run's rate and
    weight, T31's update speed. Its first rollout is #2's run's (the same start, seed and draws).
    - **The measures, T33's:** (a) the fixed head-to-head against #2 (score and standard error,
      about 0.002); (b) the ladders against both system actors (500 a kind, ± 0.019) and on the
      neutral set; (c) the update records: the teacher's agreement (the learner's draw against
      #2's), the imitation loss (its floor #2's entropy, about 1.0 nats), entropy, KL, clip,
      beside #2's run's first 2 M (T33's table: the fair actor's agreement 0.70, entropy 0.70,
      KL 0.012).
    - **The rule, stated before it runs:** (a) within two standard errors of 0.5 or above, with
      (b) inside #2's interval: the anchor brings T27's clone to #2's level in a tenth of #2's
      samples, and T35 weighs a long run from the clone taught by #2 (its samples spent past #2's
      level) against #2's regime; below by more than two standard errors: 2 M of the anchor do
      not reach #2, and the long run keeps #2's regime (the fair actor's loss ending at its
      horizon); (a)'s distance and (c)'s curves say how far it got.
    - **Budget:** about 2 hours (79 updates of about 71 s, T33's, and #2's pass in the rollouts,
      a few per cent; the measures about 15 minutes). Parts under 2 hours: Ctrl-C, then
      `--resume`. With (a) on the sandbox, decision 3's 3 hours for the regimes.
  - **The user's commands** (from `python/`; `--device cuda` on the user's card):

        uv run --group train python -m h3env.train --config configs/e25-anchor.toml --init-from runs/clone-3/students/hexconv-n-96x6-a.pt --out runs/e25-anchor-1
        uv run --group train python -m h3env.train --resume runs/e25-anchor-1
        uv run --group train python -m h3env.train.gate --candidate runs/e25-anchor-1/checkpoint.pt --best runs/e25-structure-1/best.pt --device cuda --fixed --json runs/e25-anchor-1/head-to-head.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-anchor-1/checkpoint.pt --opponents system,system-all-seeing --device cuda --json runs/e25-anchor-1/ladder.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-anchor-1/checkpoint.pt --set neutral-v1 --device cuda --json runs/e25-anchor-1/neutral.json

    The upload: for (a) `runs/e25-structure-1/best.pt`; for (b) the run's `record.json`,
    `metrics.jsonl`, `head-to-head.json`, `ladder.json`, `neutral.json` (no network).
    **Acceptance:** the records committed (`python/records/e25-anchor-1.json`, (b)'s measures
    under `python/records/anchor/`, (a)'s under `python/records/search/e25-structure-1-*.json`),
    the read in `E25-log.md` T34, T34 closed, T35 next.

**E25 increment 8, T32** (moved 2026-11-15, done: `E25-log.md` T32; T32 closed):

- **T32 — Architecture probes on the cloning bench with its ladder** (refined 2026-11-13,
  decision 3, T30's ranking, T33's read; the arms the user's, "mixed"; **prepared, the user's GPU
  next**). One bench run, `configs/distill/e25-arch.toml` (test `test_increment_8s_architecture_
  bench_is_t26bs_with_three_arms_beside_its_control`): T26b's sweep (the fair actor teaching on
  `e25-neutral.toml`'s mix, 4 M samples, two passes, seed 7, the held-out set of 16 384
  decisions) with four `hexconv` normalised students, each with the mask, the order and the
  attack hex, warm-up 131 072, decay 0.01: the control `hexconv-n-96x6-a` (T26b's winner, #2's
  network, 1e-3; T26b's 0.755 at 4 M again), `-96x6-lr2` the control at 2e-3, `-128x6` wider
  (about 1.34 times the control's sample-pass, T24's grid), `-64x10` deeper (about 1.1 times).
  At the end each student's ladder against both system actors on the report set v1 and on the
  neutral set v1 (500 a kind, T27's).
  - **The measures:** (a) the held-out agreement at 4 M, by category, beside the entry's
    cross-entropy, the value's explained variance, the µs a sample-pass and the peak MB (the curve
    every 0.5 M); (b) the ladders (± 0.019 against the fair actor).
  - **The rule, stated before it runs:** an arm replaces the control as the long run's network
    if it leads it by at least 0.02 agreement at 4 M (T26b's margin) and its ladder against the
    fair actor lies no more than the interval (0.019) below the control's; of several, the
    highest agreement (within 0.01 of it, the cheaper). Else the control stays, and T35's long run
    starts from T27's 16 M clone of it (`runs/clone-3/students/hexconv-n-96x6-a.pt`, #2's start).
    The rate arm leading the control by at least 0.01 sets 2e-3 for the winner's long clone. A
    new network's long clone (16 M on T27's bench, about 6 to 8 hours) comes before T35's run;
    T34's distillation of #2 into it beside.
  - **Budget:** about 7 hours (the students' passes 4 M × 2 at about 683, 683, 917 and 757 µs:
    6.8 hours; the teacher about 4 minutes; the ladders about 20), in parts under 2 hours:
    Ctrl-C, then `--resume`. Decision 3's 8 hours for the architectures. The peak about 4 GB
    (`-128x6`, T24's grid with T26b's keys), under the cap; a wider winner's PPO chunks need
    timing at T35 (the control's peak 5.5 GB at 1 024 rows, T31).
  - **The user's commands** (from `python/`):

        uv run --group train python -m h3env.train.distill --teacher system --config configs/distill/e25-arch.toml --out runs/arch-1
        uv run --group train python -m h3env.train.distill --resume runs/arch-1

    The upload: `runs/arch-1/report.json` and `metrics.jsonl` (the networks stay on the user's
    machine). **Acceptance:** the report committed as `python/records/distill/arch-1.json`, the
    read in `E25-log.md` T32, the long run's network named for T35, T32 closed.

**E25 increment 8, T33's round 2** (moved 2026-11-13, done: `E25-log.md` T33; T33 closed):

- **T33 — PPO's settings by short continuations from #2** (refined 2026-11-11, decision 3,
  T30's ranking; **in progress: round 1 done, round 2 prepared, the user's GPU next**). Each arm
  is 2 M samples from #2 (`--init-from runs/e25-structure-1/best.pt`; #2's run's config
  `e25-imitate-structure.toml`, seed 1, T31's update speed, the bonus at 0; the run's own ladders
  cut to 1 episode a kind, no final one: the learner is measured after it).
  - **Round 1 done** (`E25-log.md` T33; the records `python/records/e25-continue-*.json`, the
    measures `python/records/continue/`): no arm gains; head to head against #2 the bonus at 0
    0.494, a quarter of the rate 0.493, the imitation loss held 0.478 (± 0.002); the ladders
    inside #2's interval. Each arm ran at 5 to 20 times #2's final rate against #2's annealed
    endpoint; the entropy rose without the bonus.
  - **Round 2** (the user, 2026-11-11, on round 1's read): **`e25-continue-anneal-1`**
    (`configs/e25-continue-anneal.toml`; test `test_increment_8s_annealed_arm_is_the_quarter_
    rate_falling_to_structure_1s_floor`): `e25-continue-lr-1` with the rate falling linearly from
    6.25e-5 to #2's floor 1.25e-5 over the 2 M (reached at 1.6 M). Its 2 M ends at the floor, so
    it does not resume into a long run.
  - **The measures, as round 1's:** (a) the fixed head-to-head against #2 (score and standard
    error, about 0.002); (b) the ladders against both system actors (500 a kind, ± 0.019) and on
    the neutral set; (c) the update records (entropy, KL, clip). **The rule, stated before it
    runs:** (a) above 0.5 by two standard errors with (b) inside #2's interval: more PPO from #2
    pays once annealed, and T35's long run may start from #2 at a quarter of the rate, annealed;
    within two standard errors of 0.5 or below: #2 sits at this setup's plateau, and the long run
    starts from T32's best clone.
  - **Budget:** about 2 hours (79 updates of about 83 s, round 1's 112 to 116 minutes; the
    head-to-head 5 to 10 minutes, the ladders about 4). Parts under 2 hours: Ctrl-C, then
    `--resume`. Round 1 and 2 together about 8 hours, decision 3's for PPO's settings.
  - **The user's commands** (from `python/`; `--device cuda` on the user's card):

        uv run --group train python -m h3env.train --config configs/e25-continue-anneal.toml --init-from runs/e25-structure-1/best.pt --out runs/e25-continue-anneal-1
        uv run --group train python -m h3env.train --resume runs/e25-continue-anneal-1
        uv run --group train python -m h3env.train.gate --candidate runs/e25-continue-anneal-1/checkpoint.pt --best runs/e25-structure-1/best.pt --device cuda --fixed --json runs/e25-continue-anneal-1/head-to-head.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-continue-anneal-1/checkpoint.pt --opponents system,system-all-seeing --device cuda --json runs/e25-continue-anneal-1/ladder.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/e25-continue-anneal-1/checkpoint.pt --set neutral-v1 --device cuda --json runs/e25-continue-anneal-1/neutral.json

    The results stay in `runs/e25-continue-anneal-1/` on the user's machine (a session linked to
    it reads them there). **Acceptance:** the record and the measures committed as round 1's, the
    read in `E25-log.md` T33, the arms ranked for T35, T33 closed.

**E25 increment 8, T33's round 1** (moved 2026-11-11, done: `E25-log.md` T33; round 2 stays in
the queue):

- **T33 — PPO's settings by short continuations from #2** (refined 2026-11-11, decision 3,
  T30's ranking; **in progress: round 1 prepared, the user's GPU next**). Each arm is **the first
  2 M samples of a 20 M run from #2** (`--init-from runs/e25-structure-1/best.pt`; #2's run's
  config `e25-imitate-structure.toml`, seed 1, at T31's update speed; `lr_horizon` 20 M, so the
  arm T35 picks resumes into the long run with `--set samples=N`, no sample lost; the run's own
  ladders cut to 1 episode a kind, no final one: the learner is measured after it).
  - **Round 1** (three arms; test `test_increment_8s_continuations_are_structure_1s_run_with_
    their_settings`): (1) `e25-continue-1` (`configs/e25-continue.toml`): the entropy bonus at 0,
    no imitation loss; (2) `e25-continue-imitate-1` (`e25-continue-imitate.toml`): (1) with the
    imitation loss held at 0.05 (`[ppo] imitation_floor = 1`, new; at #2's cross-entropy to the
    fair actor, 3.3 nats, the term about the policy loss's size); (3) `e25-continue-lr-1`
    (`e25-continue-lr.toml`): (1) at a quarter of the learning rate (6.25e-5, #2's own at 15 M).
    **Round 2** (one arm, refined on round 1's read): the epochs (2 against 4: the update's 67 s
    about halved) or the bonus's control (#2's 0.01).
  - **The measures, stated before it runs:** (a) a head-to-head of fixed size, the learner at
    2 M (`checkpoint.pt`) against #2 on all 4 000 pairs of the gate set (`h3env.train.gate
    --fixed`, new): the score and its standard error (about 0.005); (b) its ladder against the
    fair and the all-seeing actor (the report set v1, 500 a kind, ± 0.019) and on the neutral set
    (500 a kind); (c) the update records: entropy, KL, clip, the teacher's agreement (arm 2). The
    run's own end gate (the SPRT) is recorded beside. An arm **gains** when (a) lies above 0.5
    by two standard errors and (b) against the fair actor stays within its interval of #2's
    0.511; the arms are ranked by (a).
  - **Budget:** about 2 hours an arm (about 78 updates of 83 s, T31; the head-to-head about 2
    minutes, the ladders a few): round 1 about 6 hours, round 2 about 2 (decision 3's 8 for
    PPO's settings). Parts under 2 hours: Ctrl-C, then `--resume`.
  - **The user's commands** (from `python/`; for each arm its `<config>` and `<run>`, the three
    pairs above; `--device cuda` on the user's card):

        uv run --group train python -m h3env.train --config configs/<config>.toml --init-from runs/e25-structure-1/best.pt --out runs/<run>
        uv run --group train python -m h3env.train --resume runs/<run>
        uv run --group train python -m h3env.train.gate --candidate runs/<run>/checkpoint.pt --best runs/e25-structure-1/best.pt --device cuda --fixed --json runs/<run>/head-to-head.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/<run>/checkpoint.pt --opponents system,system-all-seeing --device cuda --json runs/<run>/ladder.json
        uv run --group train python -m h3env.train.ladder --checkpoint runs/<run>/checkpoint.pt --set neutral-v1 --device cuda --json runs/<run>/neutral.json

    The upload: each run's `record.json`, `metrics.jsonl`, `head-to-head.json`, `ladder.json`,
    `neutral.json` (no network). **Acceptance:** the records committed (`python/records/
    <run>.json`, the measures under `python/records/continue/`), the read in `E25-log.md` T33,
    the arms ranked for T35.

**E25 increment 5, T16** (moved 2026-11-02, done: `E25-log.md` T16):

- **T16 The cloning bench.** *Scope:* a C ABI call giving the system actor's choice (either
  sight) for an env's side to move as an encoded action (`h3_sim::action::encode`; the entry and
  the cast heads), its count of choices the encoding cannot express; a clone mode of the
  distillation bench (`h3env.train.distill`, T7b) whose teacher is the fair actor playing both
  sides through external seats on T17's training distribution (the player kinds plus the neutral
  kinds at E06 T7's third): the student (`e25-sharp-1`'s network) learns its heads by
  cross-entropy and its value on the returns (reward v1, γ 1); held-out agreement per category;
  the student saved as a run's network file for `--init-from`; its ladder (how near the clone
  plays to the fair actor). The sandbox's CPU for the checks, the bench's length agreed with the
  user. *Depends on:* T14 (done). *Status:* next (needs no upload).

**E25 increment 5, T15** (moved 2026-11-02, done: `E25-log.md` T15):

- **T15 The ladder at the switch.** *Scope:* `e25-sharp-1` #2 (its `best.pt` uploaded by the
  user, as at T12) on the report set against both system actors and on the neutral set with the
  fair defender, beside the bots' regenerated tables: increment 5's starting point and the new
  neutral target (the fair actor's own value in the player's seat: +0.285, T14). In the
  sandbox's CPU. *Depends on:* T14 (done). *Status:* next, when the user uploads the `best.pt`.

**E25 increment 5, T14** (moved 2026-11-02, done: `E25-log.md` T14):

- **T14 The switch.** *Scope:* `Policy::System` plays `h3_battle_ai::choose_fair`, a new
  `Policy::SystemAllSeeing` plays `choose` (the neutral kinds' defender stays `Policy::System`,
  so it becomes the fair one); `H3_SEAT_SYSTEM` (4) the fair actor, a new
  `H3_SEAT_SYSTEM_ALL_SEEING` (5), C ABI v36 (`h3.h`, `_ffi.py`, `batch.py`'s seat names
  `system`, `system-all-seeing`); `h3 ai eval`'s `POLICIES` and its default both,
  `NEUTRAL_DEFENDER` the fair one; records tell the two apart (the engine's identity in
  `_ffi.py` and `h3 ai eval --json` names the system seat's sight; a record without it read as
  all-seeing, `test_evaluate.py` checks it); `run.trainable` refuses only the all-seeing actor (no
  config reaches it today) and `ppo.resume` refuses a run started before the switch whose mix
  had a system seat (its opponent would change under it); the bots' tables regenerated
  (`python/records/README.md`: both columns in `bots-report-v1.json`, the fair defender in
  `bots-neutral-v1.json`: the neutral target re-measured); `batch-system-neutral-v1` re-baselined
  (its description names `choose_fair`) and an all-seeing twin if the gate should keep
  measuring `choose` (agent's choice); the docs (`TRAPS.md`'s Environment group,
  `docs/07-simulation-and-ai.md` §1.2's lines go into the inbox's E25-closure note). Check
  `h3-sim`'s replays and the golden ones for a system seat first (`TRAPS.md`: `verify --scope ai`
  skips them; run `cargo xtask determinism`). *Acceptance:* the seats play the named actor (a
  test where they differ: a hero battle); the scoped verify; CI. *Depends on:* T13 (done).
  *Status:* next.

**The closed epics' summary** (moved 2026-11-02 from the queue's head, verbatim):

**E05** (`docs/epics/E05-battle-env.md`) closed 2026-10-20 (record: `E05-log.md`; the environment as built: `docs/07-simulation-and-ai.md` §1.1). **E06** (`docs/epics/E06-battle-ai.md`, AI-Q8) closed 2026-10-27 (T1 to T9 in 8 increments; record `E06-log.md`, the design note kept there; the training pipeline as built: `docs/07-simulation-and-ai.md` §1.2): the battle AI v1 is `t7-1`, on the closing engine 0.830, 0.550, 0.530 against Random, Aggressor, Greedy at +0.273, +0.029, +0.010 and the neutral set's value +0.244 (decision 7's targets as revised, met), the system actor 0.628 against it (E25's target). The tasks' history is in `QUEUE-ARCHIVE.md`.

**E25 increment 2, T4b** (moved 2026-10-29, done: `E25-log.md` T4b):

- **T4b The A/B.** *Scope:* on the user's machine, `e25-bound-1` (`configs/e25-bound.toml`, T4a:
  `[network] tactics_rounds = 1`; 20 M unless agreed otherwise) against `e25-shaping-1`: the
  record committed and read, the ladders, the tactics share and cuts
  (`records/inspect/battles.py` on both networks), samples per second. *Depends on:* T4a (done
  2026-10-28); the user. *Status:* next (the user's run).

**E25 increment 2, T4a** (moved 2026-10-29, done 2026-10-28 in #558: `E25-log.md` T4a):

- **T4a The tactics bound.** *Scope:* the agent bounds its own tactics phase (its mask; the rules
  unchanged, BAT-TAC-002 has no limit): a config key, off by default, after which only
  `EndTactics` is left (proposed: after its stacks' first round of the phase, each placed or
  passed once; its exact form the agent's choice, tell the user). The bound is part of the agent:
  rollouts and league members, gates, ladders, `inspect` and the search play the network
  bounded from its checkpoint's config. Python only, unless the observation lacks what the bound
  needs (then say so first: an encoding or ABI change). T4b's config `configs/e25-bound.toml`
  (`e25-shaping.toml` with the bound). *Acceptance:* tests that a bounded agent ends its phase at
  the bound in rollouts and evaluation, that unbounded play is unchanged, and the config's
  load; `E25-log.md` T4a. *Depends on:* T3 (done 2026-10-28). *Status:* next.

**E25 increment 1, T3** (moved 2026-10-28, done: `E25-log.md` T3):

- **T3 Increment 1's checkpoint.** *Scope:* T1c's read (`E25-log.md` T1c: no gain, the guess
  costs nothing measurable, the network's evaluation limits the search) and T2b's put to the
  user; increment 2 chosen among the epic's candidates and refined. *Depends on:* T2b (done
  2026-10-28: shaping +0.04 against Aggressor, Greedy and the system actor, a tail of long
  battles; `E25-log.md` T2b). *Status:* next (the user).

**E25 increment 1, T2b** (moved 2026-10-28, done: `E25-log.md` T2b):

- **T2b The A/B runs.** *Scope:* on the user's machine, the control (`configs/e25-control.toml`:
  `t7-1`'s settings with the player kinds alone, no neutral battles, the user at T2a) and the
  same with shaping (`configs/e25-shaping.toml`), their length agreed when prepared (20 M
  samples in the files, `t7-1`'s); the records committed, the ladders (the system actor and the
  neutral set included) against `t7-1`'s. *Acceptance:* both records committed and read in the
  log. *Depends on:* T2a (done 2026-10-28); the user. *Status:* waiting (the user's machine).

**E06 increment 8, T9 the closure** (moved 2026-10-27 at T9d, E06 closed):

**E05** (`docs/epics/E05-battle-env.md`) closed 2026-10-20 (record: `E05-log.md`; the environment as built: `docs/07-simulation-and-ai.md` §1.1). **E06** (`docs/epics/E06-battle-ai.md`, AI-Q8; design `E06-design.md`, record `E06-log.md`): increments 1 to 7 done by 2026-10-27; the battle AI v1 is `t7-1` (20 M samples, a third neutral): 0.828, 0.551, 0.528 against Random, Aggressor, Greedy at +0.273, +0.029, +0.010, the neutral set's value +0.245 (decision 7's targets as revised 2026-10-27, met), the system actor 0.374 (E25's target). The tasks' history is in `QUEUE-ARCHIVE.md`.

**Increment 8, T9 the closure** (refined 2026-10-27; the epic file's task list, E05's T9 as the
pattern). T9a, the audit, done 2026-10-27 (`E06-log.md`): exit criteria 1 to 5 met, E06's
leftovers sorted into the inbox below.

T9b, the review, done 2026-10-27 (`E06-log.md`): 14 findings verified, the fixable ones
fixed; the user: T8c inconclusive (E25 measures again), the world's gaps to AI-STUB-1.

- **T9c The verifies** (the user's machine, next; exit criterion 6 as amended 2026-10-27):
  `cargo xtask verify --with-original-data` and `uv run --group train pytest` on Windows (Linux:
  CI's full verify and the sandbox's Python tests, T9b), and `t7-1`'s final ladder again on
  today's engine (T9a: it played the system actor's `POLICY_VERSION` 18, the bots' tables 19),
  one PowerShell script once this pull request merged; the user uploads its summary, logs and the
  two ladder files.
- **T9d The closure:** `shared/e06-closure` first (BACKLOG E06 done and its E25 row and note:
  T8c inconclusive; the env doc's training pipeline as built; ADR-0026's detail line; ADR-0025
  point 12a: "one known gap" becomes AI-STUB-1's gaps, and the C ABI refuses a world of the side
  not to move), the design note at closure, the epic file done.

**E06 increment 7, at its checkpoint** (moved 2026-10-27, the user: E06 closes, T9 next):

**Increment 6** closed 2026-10-26 (T6b to T6e; its task list in `E06-archive.md`): both levers
negative, the system actor as an opponent (T6c, `t6b-1`) and the kill preview in the network
(T6e, `t6d-1`: the targeting better, the ladder unchanged; AI-Q7 closed, the preview off by
default).

**Increment 7, T8 the search** (refined 2026-10-26, the user: the plateau taken as shown; design
§14): T8a (the design, ADR-0025 point 12's amendment as a draft) done 2026-10-26; the user
accepted the draft (`docs/lanes/ai/adr-drafts/0025-amendment-search.md`) the same day, its move
into ADR-0025 due with the next `shared/` change. T6f (the turn order as an input, observation
v22) and T8b (the plumbing, C ABI v34) done 2026-10-27 (#493); T6g (the user's run `order-1`)
and T8c (the search measured in the sandbox with `order-1`'s best, its σ fixed) done 2026-10-27,
both negative (E06-log). **Next: the user's checkpoint** (E06-log T8c, "Put to the user"): close
increment 7 and decide E06's end (the agent's recommendation: decision 7's targets revised to the
evidence, then T9 with `t7-1` as the battle AI v1), or T8d with the tree in Rust, or the
true-world search as a diagnostic; and AI-STUB-1 (a world's gap against ADR-0025 point 12a),
which matters only for T8d.

- **Optional, the user's machine** (T8c's rows the sandbox left out): `uv run --group train
  python -m h3env.search --report --best runs/t7-1/best.pt --device cuda --opponent greedy
  --simulations 64 --json runs/t8c-greedy-64.json`; with `--opponent system` for the report
  set's whole 500 per kind.

- **Candidates kept** (not now): `[network] order` (T6g: no gain, off by default);
  potential-based shaping (also against the wandering T6e found: the tactics phase's placements
  and moves cost nothing at γ 1); the 60 M run at T7's mix
  (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours); the mana run `t5-4`
  (`configs/e06-mana.toml`, about 75 minutes).
- Later (design §10): T5's rest (throughput, the observations in place), T9.

**E06 increment 6, T6d's stage** (moved 2026-10-26 at T6e's checkpoint):

**Increment 6** (refined 2026-10-26, the user: the system actor as a training opponent in the
player kinds; every side stays human): T6b and its run T6c done 2026-10-26, negative (`t6b-1`
at `t7-1`'s ladder). The user's next lever: AI-Q7 (b) part 2, T6d (`[network] preview`,
`configs/e06-t6d.toml`) done 2026-10-26. **Next: T6e, the A/B run on the user's machine**
(`uv run --group train python -m h3env.train --config configs/e06-t6d.toml --out runs/t6d-1`,
20 M samples; the user uploads `record.json`, `best.pt`), then `python -m h3env.train.inspect`
on its best and the checkpoint against `t7-1` (AI-Q7: keep the preview only if it measurably
helps).

- **Candidates at T6e's checkpoint:** potential-based shaping; runs: 60 M at T7's mix
  (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours: whether PPO plateaus, T8's
  trigger: three 20 M runs, `t5-3`, `t7-1`, `t6b-1`, end at the same ladder); the mana run
  `t5-4` (`configs/e06-mana.toml`, about 75 minutes). Not the casts' exploration or the mana
  price (T6a), nor more of the system actor as an opponent (T6c).
- Later (design §10): T5's rest (throughput, the observations in place), T6, T8, T9.

**E06 increment 6, T6b's stage** (moved 2026-10-26 at T6c's checkpoint):

**Increment 6** (refined 2026-10-26, the user: the system actor as a training opponent in the
player kinds, decision 9 amended; every side stays human, the let-off question answered): T6b
(`[league] system_share`, `configs/e06-t6b.toml`) done 2026-10-26. **Next: T6c, the A/B run on
the user's machine** (`uv run --group train python -m h3env.train --config configs/e06-t6b.toml
--out runs/t6b-1`, 20 M samples; the user uploads `record.json`, `metrics.jsonl`, `best.pt`),
then `python -m h3env.train.inspect` on its best and the checkpoint against `t7-1`.

- **Still candidates at T6c's checkpoint:** AI-Q7 (b) part 2 (the network reads
  `batch.preview` beside the entry mask, an opt-in `[network]` key, the rollout keeps it; an
  A/B config; unblocked since the battle lane's #458 previews a turret's shot as it is made);
  potential-based shaping. Not the casts' exploration or the mana price (T6a). Runs: 60 M at
  T7's mix (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours: whether PPO
  plateaus, T8's trigger); the mana run `t5-4` (`configs/e06-mana.toml`, about 75 minutes).

**E06 increment 6's choices** (moved 2026-10-26, the user chose the system actor as an opponent):

**Next: increment 6's lever** (the user's choice at T6a's checkpoint):

- **Increment 6's choices** (put to the user at T7d; T6a's evidence beside each):
  - Code: the system actor as a training opponent in the hero kinds (a change of decision 9:
    the agent never met it there and does not adapt to it; its ladder row then measures a
    training opponent; **the agent's recommendation**, A/B against `t7-1`'s settings); **AI-Q7
    (b) part 2** (the network reads `batch.preview` beside the entry mask, an opt-in
    `[network]` key, the rollout keeps it; an A/B config against `t7-1`'s settings; the
    targeting slack says yes, the turret's preview first, the battle lane's inbox);
    potential-based shaping. Not the casts' exploration or the mana price (the hero casts as
    much as the system actor's).
  - Runs on the user's machine: 60 M at T7's mix (`configs/e06-t7.toml --set
    samples=60_000_000`, about 4 hours: whether PPO plateaus, T8's trigger); the mana run
    `t5-4` (`configs/e06-mana.toml`, about 75 minutes).

**E05** (`docs/epics/E05-battle-env.md`) closed 2026-10-20 (T1 to T9 in six increments; the
record in `E05-log.md`, the environment as built in `docs/07-simulation-and-ai.md` §1.1).

**E06** (`docs/epics/E06-battle-ai.md`) refined 2026-10-20 (AI-Q8): it starts beside E23, the
neutral share waits for E23's side without a hero. Increment 1 done 2026-10-20: T1 and T2a
(ADR-0026, design `E06-design.md`), T2b1 (the full checkpoint and `--resume`; its pending gate and
`--init-from` moved to T3b), T2c (C ABI v31). Increment 2 done 2026-10-20: T3a (the held-out
sets v1, the bots' table), T3b (the SPRT gate, promotions, ladders, `--init-from`; the user's
hour `t3b-1`: evaluation 21.4 %, stalling suspected, AI-Q9). Increment 3 done 2026-10-22: T4a
(the league), T4b (the user's runs `t4-1`, `t4-2`: γ 1.0 ends the stalling, AI-Q9; the best
plays 0.839, 0.578, 0.559 against Random, Aggressor, Greedy; `E06-log.md`).

**Increment 4** done 2026-10-23 (`E06-log.md`): T5a (the entity network), T5b (`t5-1`
stalled: both sides hid), T5c (the truncation penalty, the user's amendment of decision 10), T5d
(`t5-2`, `t5-3`: the entity network parked; the MLP with the penalty reached 0.832, 0.557,
0.533 in 20 M samples and 70 minutes, near `t4-2`'s 60 M).

**Increment 5** done 2026-10-23 (`E06-log.md`): T7a (#420), T7b (the system actor's seat, C
ABI v32; #421), T7c (the trainer's neutral share, the neutral set v1, the system actor on the
ladder; #426), T7d (`t7-1` at a third neutral: the report set as `t5-3`'s, 0.828, 0.551, 0.528;
the system actor 0.374; the neutral set 0.972, value +0.245 against the target +0.285). Beside
it T5's rest: the mana price's preparation (#429) and AI-Q7 (b) part 1 (C ABI v33, #432).

**T6a** (the behaviour analysis) done 2026-10-23 (`E06-log.md`, T6a): `python -m
h3env.train.inspect` (rerun it at every checkpoint); on `t7-1`'s best the hero casts as the
system actor's does, the agent plays alike against the system actor and Greedy, waits (3 %)
and defends (1 %) less than the system actor (7 %, 3 %), loses mostly defending; targeting
leaves a quarter of the previewed kills.

## Notices from other lanes and finished items, newest first

**Moved at E31's closure** (T7f, 2026-12-23), verbatim and in the queue's order: what E31 answered, what
is done, and the other lanes' notices for review or information; what they leave open stands in
`QUEUE.md` ("For E13", "The census").

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`, docs only; **small, no hurry**): E31's traces b
  and c are played and evaluated (`E31-log.md`, T5h and T3g; the catalog's sources), but `experiments/results/` holds
  `E31-trace-a.md` alone: `E31-trace-b.toml` and `-c.toml` look like batches still to be played. Their results files, or
  a line in the specs that says where the results are.
  Settled at E31 T7f (2026-12-23): the specs say where the results are (`E31-log.md` T2k, T3g, T4e2,
  T5h), and `E31-trace-a.md` that it was never filled in.

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **MCL-Q310 answered by the user: the
  original's**): the Thieves' Guild names each computer's style (Warrior, Builder, Explorer: the original's ai_type,
  `TWN-STUB-18`, E31's; the engine's part done at E31 T7f4); E24 M7 T9 shows it. Also asked of the adventure lane (its inbox), in
  your `h3_game::computer`: MCL-Q43, Q45 and Q46, what a viewer is told of a computer's turn.
  Answered at E31 T7f4 (2026-12-23): the kinds are shown; MCL-Q43, -45 and -46 are E24's ("The last
  task").

- 2026-12-22 (the adventure lane, E12 T47, `adventure/e12-t47`, `cross-lane` with the user's
  consent, E12 decisions 94 and 95; **changed in your paths, for your review; nothing to do**): a computer's
  flight passes over the water a Derelict Ship or a Cartographer is entered from (ADV-MOV-009,
  `ADV-QUIRK-92`, AI-QUIRK-1's flag), as your search plans it (CPU-PTH-005); before, the walk ended
  there (T39's note below). `Walk::stretch` and `passing` take it in the faithful variant alone
  (`MovePoints::is_a_computer_s_alone`); `POLICY_VERSION` 38, the memory's encoding unchanged. So
  it does over a monster on the water beside the shore, which the search goes past from a place.

- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **nothing changed in your paths; for you to know**): `Manage::Upgrade
  { hero, slot, target }` (GAM-MAN-004): Gelu and Dracon upgrade their stacks anywhere, not only in a
  town (`TWN-STUB-32` lifted). It is listed per hero (`legal_management`), as every management
  command, so `legal_commands`, the env's actions and its masks are as they were: a policy of the
  env reaches it only in a town (`TOWN_UPGRADE`). The original's computer has none: no function of
  its reads the specialty table 0x679C80 (survey `E09-hero-buildings.md` §8.5), so `h3_game::computer`
  gives none.

- 2026-12-22 (the adventure lane, E12 T44, `adventure/e12-t44`, `cross-lane` with the user's
  consent, E12 decisions 88 and 89; **changed in your paths, for your review; nothing to do**):
  a map garrison's exchange names its garrison without an object index. `ArmyRef::MapGarrison` is a
  unit (the open exchange's garrison), so `computer/`'s `Bar::MapGarrison`, `Side::Garrison` and
  `Met::Garrison` are units too, read through `GameState::exchange`; `choose_fair` maps nothing
  back (`in_game` and `index_from_world` gone; ADR-0030 point 14's line). `POLICY_VERSION` 37,
  `MEMORY_ENCODING_VERSION` 22 (the errands' garrison without its u32); no choice moves. The world
  tests' stated gap for the index is gone.

- 2026-12-22 (the adventure lane, E12 T40, `adventure/e12-t40`, `cross-lane` under E12 decision 89;
  **for your review**): `AI-STUB-5` is lifted: a hero with a patrol from the map (GAM-HER-007,
  `AdventureState::patrol`) keeps to it in the policy's five places (CPU-TRN-003, -004, CPU-PLN-002,
  -003, -008, -009), `POLICY_VERSION` 36; the memory's encoding stays. The policy keeps to it on
  every seat it plays; no rule of the engine reads it, so an agent moves such a hero freely. The
  fair variant sees its own heroes' patrols alone (`OwnHeroView::patrol`, the world's table), so a
  tavern's hero that kept an old one counts as free in its hire's prospects.

- 2026-12-22 (the adventure lane, E12 T39, `cross-lane` with the user's consent (E12 decision 89);
  **changed in your paths, for your review; nothing to do**): `AdventureCommand::FlyTo` (ADV-MOV-016),
  a flyer's `Walk` and its stop in one command. `computer::walk`: `Walk::passing` gives it for a
  flyer's stretch onto a tile beside a monster its walk goes on from; where the engine has no such
  walk, or the step leaves no points, the stop is a guard's end (CPU-WLK-003 amended); a flight the
  engine refuses ends the walk (water a Derelict Ship is entered from, D-46: ADV-Q80); `AI-STUB-24`
  closed; `POLICY_VERSION` 35, the memory's encoding unchanged. `h3-sim`: the adventure replay
  format v42; `FlyTo` is in no listing, so the env's action encoding stays (`encode` gives none for
  it, as for `Walk`).

- 2026-12-22 (the adventure lane, E12 T41, `adventure/e12-t41`, `cross-lane` with the user's
  consent (E12 decisions 88, 89); **changed in your paths, for your review; nothing to do**):
  `AI-STUB-39` lifted. (1) A meeting with an ally's hero exchanges as with an own one
  (`computer/turn.rs::meet`, `meeting.rs`, `equip.rs`; CPU-ANS-010, CPU-ART-014), where the engine
  takes it (GAM-TEM-003 under `ADV-QUIRK-90`: `faithful`, a seat not human); each hero is valued by
  its own owner's reads (the Alliance, the resource weights: a computer ally's by `start::weights` on
  the state now, a human's zeros). The fair variant leaves an ally's hero at once, as before. (2) A
  Black Market's purchases are planned and paid at the original computer's own price (CPU-ANS-009,
  ADV-MKT-007, `ADV-QUIRK-92`, AI-QUIRK-1's flag), by the window's trader you read already. (3) A
  computer's side fights in the loose formation (GAM-BAT-001). `POLICY_VERSION` 34. The traces of the
  original (T5d) are to be compared again after T38 to T41.

- 2026-12-22 (the adventure lane, E12 T38, `cross-lane` with the user's consent (E12 decision
  89); **changed in your module, for your review; nothing to do**): `Walk::stretch` moves a
  stretch over tiles its player has not explored where the rules let a computer's seat into the
  fog (ADV-MOV-015, `ADV-QUIRK-89`: `faithful`), and the walk's Door is the original's for such a
  seat under AI-QUIRK-1 (no movement points asked or taken, out of an anti-magic garrison too:
  ADV-SPL-007). `AI-STUB-25` closed, `AI-STUB-24` narrowed to the flyer's guard and the step not
  paid in mid-flight (E12 T39); CPU-WLK-003 and -005 amended; `POLICY_VERSION` 33. The fair
  variant asks for neither (`Ctx::original`: no stretch into the fog, no Door a human's cast would
  be refused), but its Doors on a computer's seat are free too, the engine's rule by the seat. The
  plan still prices a Door's leg at 300 or 200 (survey §5.5 #58), the original's own slip, kept.

- 2026-12-22 (the adventure lane, E12 T37, `shared/e12-t37`, `cross-lane` with the user's
  consent (E12 decision 89); **changed in your paths, for your review; nothing to do**): two
  fix-optional quirk flags for the original computer's own map rules,
  `quirk.adventure.computer_moves_into_the_fog` (`COMPUTER_MOVES_INTO_THE_FOG`, `QuirkFlag(94)`,
  ADV-QUIRK-89) and `quirk.adventure.computer_takes_from_allies` (`COMPUTER_TAKES_FROM_ALLIES`,
  `QuirkFlag(95)`, ADV-QUIRK-90), the registry's 96 positions, on in `faithful`, off in
  `strict-fixed`; no code reads them before E12 T38 and T41; moved `faithful`'s core hash
  (0xa9a25bc40a5d6548 → 0xcc8b571ff7f40c08); `strict-fixed`'s, the synthetic
  pack's and every part hash unchanged. In your paths: both bot
  reports' `engine.core` (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`,
  regenerated: nothing else moved); AI-QUIRK-1's row in `quirks-ai.md` names `ADV-QUIRK-92` (its
  flag's use in the map's rules: the free Dimension Door, the loose side, the Black Market's
  price); ADR-0030 points 11 (the computer-only rules follow the seat's `human` flag; the patrol is
  the policy's own; the fair variant asks for none) and 14 (no object index in a command from E12
  T44). T38 to T41 and T44 then change `h3_game::computer`, each with its own note here.

- 2026-12-21 (the adventure lane, E12 T35, `shared/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **changed in your paths, for your review; nothing to do**): one
  fix-optional quirk flag, `quirk.adventure.world_view_hero_hides_object`
  (`WORLD_VIEW_HERO_HIDES_OBJECT`, `QuirkFlag(93)`, ADV-QUIRK-88), the registry's 94 positions,
  on in `faithful`, off in `strict-fixed`, read by the world view; moved `faithful`'s core hash
  0xb2c741512b0dece8 → 0xa9a25bc40a5d6548; `strict-fixed`'s, the synthetic pack's and every part
  hash unchanged. In your paths: both bot reports' `engine.core`
  (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`, regenerated: nothing else
  moved). The env builds no world view (the cast's event is a head), so no observation moves.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1a, `map-client/e24-m6-t6c1`, `cross-lane` with the
  user's consent; **changed in your paths, for your review; nothing to do**): the tavern's rumour
  (design-m6 §6.33; GAM-RUM-001 to -005). In your paths: `crates/h3-cli/src/ai/census.rs`
  (`GameSetup::rumours: 0` in its literal) and the two bot reports' `engine.adventure` line
  (`0x37cafd4eb7bf5ecf`, the adventure part v37; nothing else moved). The env's observation and
  action encoding are unchanged: the rumour is a query to a human player whose tavern may open,
  drawn from its own stream (`StreamId::RUMOURS`), so no game's course moves; a world
  (`GameState::world`) holds no rumour.

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` with the user's
  consent; **changed in your crate, for your review; nothing to build**): View Earth and View Air
  are cast (ADV-INF-010, -011; `ADV-STUB-19` closed): the env's cast codes 7 and 9 (encoding v31)
  are legal where `legal_commands` lists the cast, so the random agent draws them (two doc comments
  in `adventure/action.rs` and `tests/casts.rs` updated; no test moved). Each cast tells
  `AdventureEventKind::WorldViewed { hero, effect, mastery }` to the caster's owner alone; the
  event holds no view (decision 76): a reader builds it after the command with
  `AdventureState::world_view(part, player, (effect, mastery))`. The observation encoding is
  your call (v23 kept: nothing reads the event). The computer never casts them (unchanged).

- 2026-12-16 (the map-client lane, E24 M8 T6c stage 2, `map-client/e24-m8-t6c`, `cross-lane`
  with the user's consent; **in your paths; for your review, nothing to do**; the pull request to
  come, design-m8 §8.39): `h3-game`'s `start_battle` still gives a computer side alone its retreat
  facts and the leave question; the new `GameState::battle_retreat_facts` gives a host a human
  side's facts (`computer::retreat_facts`) when it decides for it, Auto Combat's or a quick
  combat's (MCL-Q111 as the user refined it, GAM-BAT-015 amended, CPU-ANS-011's summary noted); a
  battle is also hidden when every human side's player has Quick Combat on (GAM-BAT-017). In your
  paths: `computer/battle.rs`' docs, its tests (a take-over's side has neither facts nor question;
  `a_human_sides_facts_are_computed_for_its_host_at_its_decision`: the query, a siege's town left
  out), `h3-sim`'s `adventure/action.rs` (`GameCommand::QuickCombat`, a setting, no entry) and
  `adventure/tests/hiring.rs` (replay format v41). Your sweep's battles (every colour a computer)
  and the RL batches' (both sides human) are unchanged: no battle's start computes a human side's
  facts.

- 2026-12-16 (`map-client-sub1`, E24 M6 T5f2, `cross-lane`, MCL-Q220 (a); **for your review,
  nothing to do**): under `faithful` `h3_game::legal_cast_targets` lists Dimension Door's caster's
  own tile (ADV-QUIRK-86), so the env's door masks (`h3-sim/src/adventure/action.rs`) hold it;
  `computer/walk/door.rs` never targets its start. The faithful core hash moved with the flag
  (`shared/e24-m6-t5f2-door-quirk`): both bot reports' `engine` line patched, regenerated on the
  branch with nothing else moved; `h3-sim`'s tests pass unchanged.

- 2026-12-15 (the town lane, E09 T91e, `town/e09-t91e`, `cross-lane` with the user's consent;
  **in your paths; for your review, nothing to do**): `h3_towns::Town::available_all` is gone
  (`TWN-STUB-30` lifted): `h3-cli`'s `ai/trace.rs` lists a town's recruits as the part's
  `indexes()` first counts (`Town::counts`; SoD's 14, the original's +0x16 as before). And your
  E31 T6e3's `h3-towns` `world.rs` (merged meanwhile): a world's town shown its buildings keeps
  the part's `indexes()` counts, the view's since T91e (`as_shown`; the module doc says so), and
  its test `a_world_keeps_the_views_counts_and_none_past_the_part` replaces
  `a_world_keeps_no_count_past_the_views` (a count past SoD's 14 now kept, one past the part's
  indexes not).

- 2026-12-15 (the adventure lane, E12 T28a, `adventure/e12-t28a`, `cross-lane` with the user's
  consent, E12 decision 63; **in your paths; act on the observation when you choose**): the env's
  action encoding **v31**: `h3-sim`'s `CAST_SPELLS` follows `AdventureSpell::ALL` 6 → 10 (Visions,
  View Earth, Disguise, View Air: codes 6 to 9, tile 0 alone), so every entry from `TOWN_MARKET`
  on moves by 32 (`ENTRY_COUNT` 225 → 257); the module doc's version paragraph and the env's tests
  (`tests.rs`' layout, `tests/casts.rs`' ten spells) moved with it. The four's entries are never
  legal yet: the game refuses their casts and leaves them out of the listing (`ADV-STUB-19`) until
  E12 T28b (Visions, Disguise) and T34 (View Earth, View Air). The adventure part v35 moved
  `engine.adventure` in both bots' tables (regenerated, nothing else moved) and the computer's
  test fixtures' `SpellParams` (`computer/plan/tests.rs`, `plan/portal/tests.rs`:
  `visions_min_radius`). The observation of a cast's result (the day levels in the own view at
  T28b, `WorldViewed` at T34) stays your call (E12 decision 63).

- 2026-12-15 (the town lane, E09 T91d2b, `town/e09-t91d2b`, `cross-lane` with the user's
  consent; **in your paths; for your review, nothing to do**): a town record may now hold more
  than seven creature lines and several of one level (`MAX_LINES` 15; E18's tree, E09 design
  §169). The computer's SoD tables by level read the level's first line,
  `TownRecord::first_line(level)` (`TWN-STUB-28`, E34's): `computer/build.rs`'s dwelling and
  upgrade values, `artifacts.rs`'s dwelling creature, `visit.rs`'s dwelling. SoD's results and
  your games unchanged (`computer-turns-towns-36` +0.05 %); `TownEvent::creatures` is a `Vec` by
  line.

- 2026-12-15 (the adventure lane, E12 T26, `adventure/e12-t26`, `cross-lane`, E12 decision 7;
  **in your paths; for your review, nothing to do**): `AI-STUB-10` and `AI-STUB-20` lifted and
  closed in `h3_game::computer` (E12's increment 3 design note §41). The Eye value
  (`vision::eyes`, CPU-STA-001: radius 10 over `AdventureState::magi_eyes`, 1 000 000 with the
  turn's flag; an Eye whose entrance a hero stands on left out, the original reading the tile's
  class as stored, a reading of `ai_eyes_value` 0x429910 whole), written first by
  `start::recorded` (a new `flag` argument, `turn.flag` from the fold); the walk's refresh
  (CPU-WLK-009, the flag clear, the walking hero lifted); a Hut's visit zeroes it (`walk::visit`
  through `objects::beneath`, CPU-WLK-003); `Class::{CoverOfDarkness, EyeOfTheMagi,
  HutOfTheMagi}` (15, 27, 37) in `Class::of`, the Hut worth the record's Eye value, the other two
  0 (CPU-OBJ-016 new); the scouting table and the claims read the numbers by their default arms
  (`plan/reach.rs` in its doc only). No encoding moved (the Eye value already the record's i32); no
  shipped map holds the three objects before T27's import, so no game, replay or bot table moves;
  `computer-turns-towns-36` measured once against `master` (the log, E12 T26).

- 2026-12-14 (the adventure lane, E12 T23, `shared/e12-t23`, `cross-lane`, E12 decisions 16, 17;
  **in your paths; for your review, nothing to do**): two fix-optional quirk flags,
  `quirk.adventure.visions_popup_no_easy_raise` (`VISIONS_POPUP_NO_EASY_RAISE`, `QuirkFlag(90)`,
  ADV-QUIRK-82) and `quirk.adventure.disguise_to_allies` (`DISGUISE_TO_ALLIES`, `QuirkFlag(91)`,
  ADV-QUIRK-83), the registry's 92 positions, on in `faithful`, off in `strict-fixed`, no code reads
  them before E12 T31 and T33, moved `faithful`'s core hash (the SoD set) `0x068bfd0b307f4466` →
  `0xd0974f1504391ae2`; `strict-fixed`'s, the synthetic pack's and every part hash unchanged; the
  core ruleset hash version stays v55. In your paths: both bot reports' `engine.core`
  (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`, regenerated: nothing else moved).

- 2026-12-11 (the town lane, E09 T90b, `town/e09-t90`, `cross-lane` with the user's consent,
  ai included; **changed in your files, for your review; an entry yours to decide**): `h3_game::legal_commands` lists `TownCommand::Switch {
  town }` (TWN-GLD-005: the town screen's switch, the visitor and the garrison hero learning the
  guild's spells, no visit) right after the town's `Open`, only where a visitor stands and a hero
  there would learn; `Open` is then listed too and gives at least as much, so the env has **no
  entry** for it (design §168.3, the action encoding stays v30) and `rollout::choose` now leaves it
  out of its draw (a drawn command without an entry ends the turn; no random game moved); the
  hiring test's replay format pin is 40. An entry is yours to add if a policy should ever prefer
  the learning without the visit.

- 2026-12-11 (the town lane, E09 T89b2, `town/e09-t89b2`, `cross-lane` with the user's consent;
  **built in your files, for your review; one pointer owed**): TWN-MKT-006 (`TWN-QUIRK-38`,
  under your AI-QUIRK-1's flag): at a town's window a player not human trades at the original
  computer's own lot (`MarketParams::computer_lot`), gains its gain (`h3_adventure::Trader::gain`:
  a sale for gold at n = 75 or 150 one short at times, T-47) and buys at the merchants for its
  own price (`computer_artifact_price`); `h3_game::town::market::trader` picks the window's
  `Trader`. Switched in your files in the same pull request: CPU-TRD-004 (`trades` takes the
  trader; the surplus' lots `surplus_lots`, T-47's trunc(trunc(surplus / f) × f), and the gain),
  CPU-TWN-023 (`visit::price` and `Stock` carry the trader; a Black Market's window stays the
  human's), `POLICY_VERSION` 27, `computer.toml`. Yours: AI-QUIRK-1's entry the pointer to
  `TWN-QUIRK-38` (owed since T89b1); CPU-OBJ-011's `objects/visits.rs` `market_price` (a Black
  Market's value) computes the computer's price itself and could read
  `MarketParams::computer_artifact_price` if the adventure lane gives the Black Market the
  computer's window; the hire's trades (`AI-STUB-38`) as decision 325 told.
  The pointer owed stands in AI-QUIRK-1's entry since.

- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`; **for information**): map import
  **v39** types the shipped maps' 265 Seer's Huts and 114 Quest Guards (and the generated Seers), so
  your computer values and answers them there (T18's CPU-OBJ-014, -015, CPU-ANS-005) and the
  guards' price enters its search; the quests' artifacts are banned from the build's draws. The
  bots' reports did not move (`report-v1`, `neutral-v1` regenerated); the sweep's maps may: the
  next sweep measures them.

- 2026-12-10 (the adventure lane, E12 T18b, `adventure/e12-t18b`, `cross-lane` by E12 decision 7;
  **for information; one id taken**): in your paths: `computer/objects/seer.rs` (new: the Seer's
  Hut's value `ai_seer_hut_value` 0x5735A0, its reward's `seer_reward_value` 0x573A70 and the hut's
  answer at 0x5738FF, **CPU-OBJ-015**, so your next CPU-OBJ is 016), `objects.rs` (`Class::SeerHut`,
  83; the Quest Guard stays `Other`), `quests.rs` (`checked`: the quest's tests and price past the
  visited test, shared with `guard`), `answer.rs` (a Seer's Hut's question weighed; `offered`
  `pub(super)` for the hut's tests), `objects/visits.rs` (`reads` `pub(super)`), `vision.rs`' doc;
  `computer.toml` (CPU-OBJ-015 new, CPU-OBJ-014's last sentence). The luck reward is valued as luck,
  a recorded deviation in CPU-OBJ-015 (the original's value is unwritten bytes). **`AI-STUB-20`
  narrowed** to the Hut of the Magi (E12's increment 3). `computer-turns-towns-36` +0.054 % against
  `master` (b544cd8; the same shape, the allocator), not re-baselined; no map types a Seer's Hut
  before E12 T19.

- 2026-12-10 (the adventure lane, E12 T18a, `adventure/e12-t18a`, `cross-lane` by E12 decision 7;
  **for information; one id taken**): in your paths: `computer/quests.rs` (new: `price`, a quest's
  price to a player, **CPU-OBJ-014**, so your next CPU-OBJ is 015; `guard`, the search's Quest Guard
  case, CPU-PTH-005), `plan/reach.rs`' `Asks::quest_guard` (the new `h3_adventure::SearchAsks`
  method, default none), `answer.rs` (a Quest Guard's question accepted, CPU-ANS-005; a Seer's Hut's
  still declined until T18b, `ADV-STUB-25`), tests in `quests/`, `plan/` and `answer/`;
  `computer.toml` (CPU-OBJ-014 new, CPU-PTH-005 and CPU-ANS-005 amended). **`AI-STUB-23` lifted**
  (its `stubs.toml` entry removed): drop it from your HANDOFF's open stubs. `computer-turns-towns-36`
  +0.023 % against `master` (d4e200b), not re-baselined. T18b (the Seer's value, `AI-STUB-20`'s hut)
  follows, also `cross-lane` in `objects.rs` and `answer.rs`.

- 2026-12-10 (the town lane, E09 T86, `town/e09-t86`, docs only; **one stub to narrow; for your
  planning**): increment 9's checkpoint `TWN-Q52` (E09 decisions 320 to 331; design note
  `E09-design.md` Part K §161 to §176). (1) **The every-second-day build is your policy for good**
  (decision 324, the user: the weaker player's policy, nothing the engine should know about):
  TWN-BLD-004 stays one build a day for every player; CPU-TWN-011's `build::marks` is no stand-in
  any more (its docs, nothing to drop). (2) **The trades inside a hire stay yours** (decision 325):
  made at a town window before the visit at the rule's lot; narrow `AI-STUB-38` to the order (a
  guarded dwelling's trades before its fight; a later offer's before an earlier purchase; *done
  at E31 T5h*). Note: `QuirkFlag(87)` is AI-QUIRK-6's since #1611 (E31 T5h): the town lane told. (3)
  **The user's rule for computer rules** (decision 323): every rule for a computer player is a slip
  under AI-QUIRK-1's flag or a matter of fairness with its own flag (as BAT-QUIRK-27). The town
  lane's T89 builds `TWN-QUIRK-38` (the market lot, the merchants' price, T-47's one gold short at
  75 and 150 gold a unit, the gate's 100 points and no arrival) under
  `quirk.computer.original_ai_slips`, widening AI-QUIRK-1's scope to the computer's own computations
  of a human's action (its entry gains the pointer then), each slip after a blind re-read, and
  switches CPU-TRD-004 and CPU-TWN-023 in the same `cross-lane` pull request; the town exchange
  (`TWN-QUIRK-40`, `QuirkFlag(88)`) makes `AI-STUB-36` liftable, the gate's points `AI-STUB-22`. (4)
  T87 closes a town's hire after any purchase (MCL-Q308; your `Step::Close` follows in that pull
  request) and adds `AdventureState::merged_visitor` (`AI-STUB-40` lifted).

- 2026-12-10 (the town lane, E09 T85, docs only; **for your planning, nothing to do**): E09's
  increment 9 (its last; decisions 315 to 317) takes every town item of yours in our inbox: AI-Q47's
  lot with E31 T4b's trades inside a hire (`AI-STUB-38`), the computer-only team's second-day build
  (CPU-TWN-011's stand-in), AI-Q50's exchange (`AI-STUB-36`), the merged-visitor read
  (`AI-STUB-40`), E31 survey §3.6 rows 5 and 7. T86 (one survey and design, one checkpoint) comes
  first; each build tells this inbox when your stand-in can go.

- 2026-12-09 (the adventure lane, E12 T14a, `adventure/e12-t14a`, `cross-lane` with the user's
  consent, E12 decision 51; **changed in your paths, for your review; nothing to do**): the quests'
  kinds `ObjectKind::SeerHut` (tag 55) and `QuestGuard` (tag 56; adventure part v32, the base
  pack's `base:seer_hut` and `base:quest_guard` last) are named `Class::Other` in
  `h3_game::computer::objects`' class match; no map holds one before E12 T19 (the import types
  classes 83 and 215 last), and their values, the price and the guard's case in the search are
  E12 T18's (decision 7). Both bots' records regenerated: only `engine.adventure` moved
  (`22b88c929bdb0238`).

- 2026-12-09 (the town lane, E09 T83b, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309, 312; **changed in your module, for your review; nothing to do**): the computer's
  `own_morale_and_luck` (`computer/artifacts.rs`' `own_sides`, CPU-ART-003) adds its owner's Grail
  buildings' morale and luck (TWN-GRB-002, `town::grail::owner_bonuses`), as the battles now do;
  **AI-STUB-17 narrowed** to the Necromancy share's cap at 1.0, its marker moved to `room`.
  `fight.rs`' simulated battle hero still takes no bonus (`BattleBonuses::NONE`, as before).
  `h3_heroes::BattleBonuses` has two new fields (`..BattleBonuses::NONE` in a literal). Both bots'
  reports regenerate identical.

- 2026-12-09 (the town lane, E09 T83b, `shared/e09-t83b`, `cross-lane` with the user's consent, E09
  decision 311; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.town.grail_any_visitor` (`GRAIL_ANY_VISITOR`, `QuirkFlag(86)`, the registry's 87 positions;
  TWN-QUIRK-36: the Grail's building takes the Grail of the town's visitor whoever owns it, else its
  garrison hero, on in `faithful`; off the owner's visitor, else the garrison hero; read on
  `town/e09-t83` from T83b) moved `faithful`'s core hash (the SoD set) `0x0fade538de3250ff` →
  `0xd73c5ec87b1153bf`; `strict-fixed`'s is unchanged (an off flag sets no bit). No encoding change:
  the core ruleset hash version stays v55. Both bots' records (`python/records/`) regenerated: only
  `engine.core` moved.

- 2026-12-09 (the town lane, E09 T83a, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309 to 311; **for your review; nothing to do**; the pull request opens with T83b):
  `h3_game::legal_commands` lists a town's Grail's building (`TownCommand::Build`, its existing
  env entry) while the town's hero carries the Grail (TWN-GRB-001: free, on any day; the visitor,
  else the garrison hero, an ally's visitor too until T83b's flag), and a battle's end takes the
  Grail from each hero of a side that did not win (TWN-GRB-003). `h3_towns::check_build` takes a
  fifth argument, the Grail's (`computer/build.rs` passes `false`; the original's computer builds
  it at its town's visit, `ai_town_visit` 0x5253D0, not read). T83b adds the Colossus' and the
  Spirit Guardian's morale and luck to `BattleBonuses` (your estimate in `computer/fight.rs`).

- 2026-12-09 (the adventure lane, E12 T13b, `shared/e12-t13b`, `cross-lane` with the user's consent,
  E12 decision 49; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`, the registry's 86
  positions; ADV-QUIRK-81: a Seer's reward that cannot be given is lost with the price, on in
  `faithful`, off in `strict-fixed`; no code reads it before E12 T15) moved `faithful`'s core hash
  (the SoD set) `0x1fd02fa65de7d89f` → `0x0fade538de3250ff`; `strict-fixed`'s is unchanged (an off
  flag sets no bit). No encoding change: the core ruleset hash version stays v55; the synthetic
  pack's unchanged. Both bots' records (`python/records/`) regenerated: only `engine.core` moved.

- 2026-12-08 (the adventure lane, E12 T10, `adventure/e12-t10`, `cross-lane` with the user's
  consent; **changed in your files, nothing to build**): E12 decision 43 (batch MOB-1 row 7, D-98;
  the user: refused for everyone): no hero steps onto, or flies over, another owner's hero on a
  Sanctuary's entrance. The computer's search (`h3-adventure`'s `search/through.rs`,
  `pass_through`) now makes such a hero a leaf in every mode, where the reading's modes 3 to 5 went
  past an enemy's: a recorded deviation in `CPU-PTH-003` and `-005` (`docs/rules/catalog/computer.toml`).
  `computer-turns-towns-36` +0.09 % (malloc; `Search::run` flat); both bot reports unchanged.

- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your test, nothing to build**): `h3_game::DecisionView::Offer` is a
  struct variant, `{ offer, guards }` (a guarded artifact's question's first stack, `GuardsSeen`,
  MCL-Q84 (a)); `adventure/tests/decisions.rs` builds it with `guards: None`. The encodings
  read the offer as before.

- 2026-12-08 (the adventure lane, E12 T9, `adventure/e12-t9`, `cross-lane` with the user's
  consent; **changed in your files, nothing to build**): the adventure part v31 (its `scenery`,
  ADV-OBJ-012) moves its hash: both bot reports' `engine.adventure` lines patched
  (`57634c3cebf459f2`, regenerated with `h3 ai eval`, nothing else moved). The import's class
  rule refuses no shipped or generated map, so no game moves.

- 2026-12-08 (the adventure lane, E12 T8c, `adventure/e12-t8c`; **for your review, nothing to
  build**): class 80 is typed (map import v36; ADV-OBJ-010, -011): every shipped map's Sanctuary
  (127 on 71 maps; the generator's too) is now `base:sanctuary`, no longer a blocker, so the env's
  destinations and the computer's games on such maps meet them (a hero may stand on the entrance;
  another owner's hero there is a walker's blocked tile and a flyer's pass, never a stop). Your
  bot reports did not move (their maps hold none); `h3-sim`'s `original_data` sweep was run once
  in release on the branch (the result in `E12-log.md`, "T8c").

- 2026-12-08 (the adventure lane, E12 T8b, `adventure/e12-t8b`, `cross-lane` with the user's
  consent, E12 decision 7; **changed in your module and catalog, nothing to build**): the search's
  two Sanctuary sites are in `h3-adventure`'s `search/` (0x4B2842 every mode: another owner's hero
  on a Sanctuary only flown over, without a place; 0x4B263F in mode 3: an empty one's entrance the
  same). In your module `Planner::step_off` leaves a hero on a Sanctuary where it stands,
  `number_of` gives the kind class 80 (listed), the object value fixture has a `t:sanctuary`;
  CPU-PTH-003, CPU-PLN-002 and the step-off's row (`computer.toml`) name them; `AI-STUB-23` is the
  Quest Guard's alone. **`computer-turns-towns-36`: +0.20 % against `master` c35daee (the same
  games); after `master` 3996992 (your #1520 among it) merged in, +0.25 % against its file.** No map holds a Sanctuary until E12 T8c (then the env's destinations on such maps
  change, no encoding change). Found: the computer's modes 3 to 5 fly over an enemy's hero on a
  Sanctuary, the human's mouse never (D-98; batch MOB-1 row 7 decides the engine's flyer rule,
  E12 decision 42; the computer's side is the user's choice then).

- 2026-12-07 (the adventure lane, E12 T8a, `adventure/e12-t8a`, `cross-lane` with the user's
  consent, E12 decision 7; **changed in your crate, nothing to build**): the adventure part's new
  kind `ObjectKind::Sanctuary` (ADV-OBJ-010, -011) is named in `computer/objects.rs`' class match
  as `Class::Other` (value 0, the reading's); both bot reports' `engine.adventure` lines patched
  (`80a23a50b07e86d8`, regenerated with `h3 ai eval`, nothing else moved). No map holds a
  Sanctuary until E12 T8c; **E12 T8b** builds the search's two sites (0x4B2842, 0x4B263F), the
  step-off and class 80 in `LISTED` in your module, `cross-lane`, and narrows `AI-STUB-23` to the
  Quest Guard.

- 2026-12-07 (the town lane, E09 T79a and T79b, `town/e09-t79`, one `cross-lane` pull request
  with the user's consent (E09 decision 301); **for your review: your env's layout grew**):
  `legal_commands` lists the Castle Gate (`TownCommand::CastleGate`, TWN-CGT-001) after a town's
  services. `h3-sim`'s action encoding **v29**: its eight entries `CASTLE_GATE_BASE` (209) + the
  hero slot, appended after `TOWN_UPGRADE`'s (`ENTRY_COUNT` 217, no entry moved): the slot's hero
  sent from the town it visits (`visited_town`) to the town whose entrance is the tile in the tile
  head, building 0; legal where a listed gate's source's visitor is the slot's hero
  (`gate_entry`), its tile mask the listed destinations' entrances. An ally's visitor at the
  player's own town (listed with `TWN-QUIRK-29`'s flag on, `faithful`) holds none of the player's
  slots, so its gate has no action (design note §154): the random agent's draw of it ends the turn,
  as any listed command without one. The replay format v37 (`town gate`): your `hiring.rs` pin
  moved.

- 2026-12-07 (the adventure lane, E12 T7, `adventure/e12-t7`, `cross-lane` with the user's
  consent; **for your review, nothing to do**): the base pack's Sign (`base:sign`, ADV-OBJ-009)
  moved the adventure part's hash: both bot reports' `engine.adventure` lines patched
  (`820ff3bf96c03749`, regenerated with `h3 ai eval`, nothing else moved). On a map with Signs
  (66 shipped maps, none of the generated or fixture maps) a hero on a Sign now lists `Revisit`
  and a Sign's entrance is a destination; the encodings are unchanged.

- 2026-12-07 (the town lane, E09 T78a and T78b, `town/e09-t78`, one `cross-lane` pull request
  with the user's consent (E09 decision 300); **for your review: your env's layout moved**): Town
  Portal is cast (TWN-TPT-001 to -003), listed by `legal_commands` below Advanced (no target) and
  by `legal_cast_targets` from Advanced (its towns' entrances in town order). `h3-sim`'s action
  encoding **v28**: `AdventureSpell::ALL` six, `CAST_SPELLS` 5 → 6 (Town Portal code 5), so every
  entry from `TOWN_MARKET` on moved by 8 (`TOWN_MARKET` 153, `ENTRY_COUNT` 209). Town Portal's
  entry is tiled: from Advanced the destination's entrance in the tile head (the mask the hero's
  query), below Advanced tile 0 alone where the cast is listed; tile 0 decodes to the cast without
  a target unless it is one of the hero's targets. `targeted_casts` and the random agent's draw
  include it (from T78a to T78b a drawn untargeted one ended the turn). `ADV-STUB-20` lifted; no
  constant of `python/` names the adventure encoding (its `ACTION_ENCODING` is the battle's v13).
  The computer's own casts stay `AI-STUB-22`'s.

- 2026-12-06 (the town lane, E09 T76, `shared/e09-t76`, `cross-lane` with the user's consent, E09 decision 295; **for your review; one item when you choose**): the core ruleset hash v55 and `quirk.town.castle_gate_any_visitor` (`QuirkFlag(83)`, on in `faithful`): both bots' records regenerated (only `engine.core`, now `d9bdf146153776a6`); the `ArtifactDef` literals of `h3-game`'s `computer` tests given `grail: false`. **Yours when you choose:** `Ruleset::grail_artifact()` names the Grail (the base pack's artifact 2) without its id, for any rule of yours that keys on it.

- 2026-12-05 (the adventure lane, E12's refinement, `adventure/e12-refine`, docs only; **for your planning: `cross-lane` in your module later, nothing to do now**): E12 (the map objects' long tail, `docs/epics/E12-map-objects.md`) builds the Seer's Hut, the Quest Guard, the Eye and the Hut of the Magi, the Cover of Darkness, the Sign and the Sanctuary. The user (E12 decision 7) has the adventure lane lift your `AI-STUB-10` (re-pointed from the closed E08 to E12 in `docs/stubs.toml`), `AI-STUB-20` (its E12 classes; the Obelisk's stays with E09 increment 8) and `AI-STUB-23` itself, `cross-lane` in `h3_game::computer` and the search, in the pull request of the increment that builds each object; you are told at each. The increments are cut after E12's survey (T1, after the adventure lane's F5).

- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning: `cross-lane` in your env later, nothing to do now**): E09 increment 8 (design note `docs/epics/E09-design.md` §154; decision 290, the user) adds 24 env entries, the action encoding 27 → 28: `CAST_SPELLS` 5 → 6 (Town Portal the cast's sixth code, the destination's entrance in the tile head at Advanced and Expert, 0 below; **the stride moves every entry from `TOWN_MARKET` on by 8**), `CASTLE_GATE_BASE + slot` (8; an ally's visitor is not the env's) and `DIG_BASE + slot` (8, as `REVISIT_BASE`); built by T78, T79 and T82 `cross-lane`. The observation gains the obelisk count and the puzzle's projection: masked by the covered pieces, the view's tiles by their place in the view, **never the Grail's place** (decision 284, the user: it can only be inferred); the morale and luck bonuses of the Colossus and the Spirit Guardian (T83) where the hero's are. Your `AI-STUB-15`, `-17`, `-20`, `-22`, `-32` stay yours; T83's input lets `-17` read the +2 (`EffectSource::Building`), T80's marks and T81's projection are what `-15`'s port reads (no Grail tile: the original's computer reads it, the port's question for E31).

- 2026-12-04 (the map-client lane's sub-lane map-client-sub1, E24 M6 T1b1,
  `map-client/e24-m6-t1b1`, `cross-lane` with the user's consent at E24 M6 T0 and, for the moves,
  of 2026-12-04 (one derivation per rule); **for your review**): the map's stack morale and luck
  moved from your paths to `h3_game::facts` (GAM-HER-005), unchanged, so the creature dialog's
  facts and your valuation share one derivation: `equip.rs`' `wears`, `least`, `stack_luck`,
  `SPIRIT_OF_OPPRESSION` and `stack_morale`'s body (kept as a wrapper with its −3..3 clamp);
  `armies.rs`' `ANGELIC_ALLIANCE`, `ANGELS`, `info`, `has`, `faction`, `is_one_of`,
  `raw_alignments` and `base_morale` (kept as wrappers over the army's creatures, `// rule:
  CPU-ARM-001`), `alliance_factions`, `joined` (re-exported); `artifacts.rs`' `own_side` and
  `own_morale_and_luck`'s sum (`facts::hero_morale_and_luck`); `towns.rs`' `alliance_worn`'s test
  (`facts::alliance_worn`); `artifacts/tests.rs` imports `Affects`. Your tests pass unchanged (824
  in `h3-game`); CPU-ARM-001 and CPU-ART-012's summaries may cite GAM-HER-005. PR #1409 touches
  `equip.rs` and `artifacts.rs` near these lines (its imports, `equipped`, `SLIP`): the moves keep
  apart from its hunks.

- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **in your paths, for your review; and for E31's town visit**): (1) **action
  encoding v27**: `TOWN_UPGRADE` (187) and its 13 next, a stack of a town's army upgraded
  (`TownCommand::Upgrade`, TWN-UPG-001), the visitor's army's seven slots then the upper bar's, by
  the town's entrance, building 0 (`ENTRY_COUNT` 201); the decode reads the target back from the
  stack and the town (`upgrade_target`); the transformer's and the upgrade's entries share
  `army_slot` and `army_entry`; `tests/towns.rs`' `an_upgrade_action_names_its_town_by_the_entrance_and_the_stack_by_its_entry`.
  (2) The random agent draws the listed upgrades, so the town map's random games changed (the
  bot reports regenerated). (3) **For E31 (survey `E31-computer-player.md` §3.3, §3.6):** the
  computer's town visit can now issue the upgrade as a command: `TownCommand::Upgrade { town,
  army, slot, target }`, the whole stack, the price `h3_towns::upgrade_price` (the cost
  difference times the count in 64 bits, `TWN-QUIRK-26`: the original's inline 32-bit price
  wraps alike), the target `h3_towns::town_upgrades(town, part).target(creature)`; the visitor's
  army (an ally's town too) or an own town's upper bar.

- 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
  E09 decision 266; **for your planning; nothing in your crates changed**): the Cover of Darkness
  is built (TWN-COV-001): from day 2, at every new day before the income, a team's explored grid
  can lose the disc around a standing Cover of another team (or a neutral one), then every
  player's heroes and owned objects reveal again around themselves; each team that lost tiles is
  told `AdventureEventKind::TilesHidden { count }` (its players alone). The env's observation reads
  the planes, so a lost tile shows hidden; E31's vision and memory (your note of 2026-12-01) now
  meet a shrinking grid. `AdventureReveal` gained `lost` (`LostSight`), `h3_game::GameReveal`
  `lost_garrisons`.

- 2026-12-03 (the town lane, E09 T69a, `town/e09-t69a`, `cross-lane` with the user's consent,
  E09 decisions 264, 265; **in your paths, for your review; a re-baseline to know of**): (1)
  `h3_heroes::necromancy` takes the towns' part (TWN-NEC-001: each Necromancy Amplifier's 1 000
  and Soul Prison's 2 000 bp ever built in the hero's owner's towns, town by town in `TownId`
  order, added one by one in single precision after the artifacts, only with the skill); your
  `computer/fight.rs` (the fight's raising) and `computer/artifacts.rs` (`room`, the artifacts'
  Necromancy room: the original's `hero_necromancy_power` adds the towns for every caller, the
  user's decision 265) pass `crate::town::necromancy::points(state, rules, Some(owner))`. (2)
  The Lookout Tower's build now reveals its 20 for the owner (TWN-SGT-001, told as the capture's
  `TilesRevealed`): on `e09-towns-36.h3m` the computer's games change (9 125 commands for 7 588,
  1 406 answers for 914; without the build's reveal they are `master`'s), so
  `computer-turns-towns-36` is re-baselined at 25 361 379 803 Ir (+19.0 % on `master`'s
  21 307 277 448, same shape: `Planner::destination` 18.12 G to 21.89 G; the new code 1.7 M Ir;
  the release run about 2.2 s). Nothing to do unless your next trace or census reads these games.

- 2026-12-01 (the adventure lane, E10 T6b, `adventure/e10-t6`, `cross-lane` with the user's
  consent, E10 decisions 26 and 28; **in your paths, for your review; the reward stays E13's**):
  the env's terminal (`h3_sim::adventure::env`). `AdventureEnv::new` builds its games **by the
  rules** (no longer endless): `StepResult` gains `result: Option<GameResult>` (the game's, at the
  step that ended it: the episode's terminal, `done` and not `truncated`) and `defeated: Players`
  (the players that step defeated, each told once); `is_done` covers the game's end, `truncated`
  only the day limit; a defeated or ended seat is never `to_move`; `AdventureEnv::result()`.
  `AdventureEnv::endless()` (decision 26) keeps a game and its resets' and forks' endless, for the
  E08 fixture maps (their players start without a town): your tests in `adventure/tests*` call it
  (behaviour as before), `RecordOptions::endless` records a random replay so. The action encoding
  stays v26, the observation unchanged (`GameObservation` already holds the result and the
  defeats). A game built with no human never ends by GAM-END-005 (it plays to one team): give the
  env a day limit, and mark your seats' `human` flags as the game should read them (E10 §21). New
  tests: `adventure/tests/end.rs`. E31's computer player: a defeated colour never acts again.

- 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`, `cross-lane`; **in your paths, for
  your review; for E31**): `adventure/tests/hiring.rs`'s format literal 32 to 33 (and its doc
  line). `h3_game::SystemCommand::HandOver { player }` (GAM-END-008, the host's alone) makes a
  human colour a computer's (`GameState::human` false: the battles' human side, the verdict, the
  turn start's check read it); the env's action encoding stays v26 (no player entry). Adventure
  replay format v33 (`system for <p> hand-over`). The env's terminal is E10 T6b's.

- 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65`, `cross-lane`; **in your paths; for
  your review, nothing to do while the env marks no side**): `BattleSetup.leave_question` (per
  side, default off) hands a marked side's automatic Ballista's turn to it (BAT-WAR-009:
  `Command::Automatic { ask_no_more }`, `Retreat`, `Surrender`). The env leaves it off, so the
  action space, the observation encoding and the speed are as before; `h3-sim`'s `encode_entry`
  maps `Automatic` to no entry, and the observation's `leave_question` is not encoded (encode
  it with an entry if the env ever marks a side). Replay format **v33** (`REPLAY_FORMAT_VERSION`:
  the setup's `leave_question` key and the `automatic` command text); battle state hash v57.
  `POLICY_VERSION` stays 20: the policy's choices on unmarked sides are unchanged (BAT-AI-027
  answers only at a marked side's handed turn).

- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 increment 7 is designed (`docs/epics/E09-design.md` Part I). For the env
  (`cross-lane` at T70): 14 `TOWN_UPGRADE` entries (a town's two rows by seven slots, the town's
  target), the action encoding v27; the observation where its kin are: the Pond's week line, a
  hero's town marks (E08's object marks), the towns' sea points. **The fog can lose tiles** from
  T69 (the Cover of Darkness, decision 247; a new event `TilesHidden`): E31's vision and memory
  assumed it only grows. AI-STUB-19's buildings and marks are built by T67 (the marks are E08's
  object marks of the town's object, decision 246), AI-STUB-17's Amplifier by T69
  (`h3_heroes::necromancy`'s towns input, decision 249).

- 2026-11-30 (the battle lane, E26's checkpoint and closure, `battle/e26-closure`, `cross-lane`
  for your records; **yours: re-baseline `batch-system-neutral-v1`**): `h3_battle_ai::POLICY_VERSION`
  is 20. A hypnotized shooter leaves itself out of its targets (BAT-STUB-18), and the fair actor
  chooses a refused cast again: its hero's without that spell until the battle accepts one or none
  is left, its creature's as the stack's action without a creature cast (ADR-0027 point 3 as
  amended; `Decision`'s parts alike). This answers your E25 T43 note (the stalled siege game).
  `python/records/bots-report-v1.json` and `bots-neutral-v1.json` were regenerated in that pull
  request; your bench `benches/ai/batch-system-neutral-v1.toml` (its defender the fair actor) is
  yours to re-baseline, and a later ceiling or ladder run meets the new version.
  Done since: `batch-system-neutral-v1` was re-baselined (last at E31 T6e4b2) and passes.

- 2026-11-26 (the adventure lane, E08 T144a2, `adventure/e08-t144a2`, `cross-lane` with the
  user's consent; **adventure action encoding v21 taken, for your review; the draw's weight
  yours to change**): five cast entries per hero slot after `SPELL_BOOK` (E08 decision 421:
  `CAST_BASE` 105, `CAST_SPELLS` 5, slot `s`'s behaviour `c` at `105 + 5s + c` in the original's
  order Summon Boat, Scuttle Boat, Fly, Water Walk, Dimension Door; `ENTRY_COUNT` 145;
  `Action::cast`), each naming the core spell the part binds to the behaviour. Summon Boat, Fly
  and Water Walk take tile 0 alone, legal where `legal_commands` lists the hero's cast; Scuttle
  Boat's boat and the door's arrival are the **tile head**'s tile, masked by the hero's query
  `h3_game::legal_cast_targets` (E08 decision 422; `action::cast_targets` for one entry,
  `action::targeted_casts` for a seat's every targeted cast), so no window head (this replaces
  the 2026-11-21 note's two 19 × 17 windows). `decode` hands a targeted cast's tile to `apply`
  whatever it is (its checks refuse with the reason); `encode` gives none for a target with the
  three or none with the two. T144a1's filter in `rollout.rs` is gone and the adventure lane's
  proposal is built, as no answer came: each listed cast one draw among the commands and moves,
  each hero's targeted cast with a target one draw after the moves (a game without casters draws
  as before), its target then uniform among the queried ones. The step cap is unchanged (a
  charged failure spends points, so a turn's casts end). No field for the casts left (design
  §17): the masks say whether a cast is legal, the own hero's day spells hold the door's casts
  made. Tests: `adventure/tests/casts.rs` (`caster_setup`: the Shipyards' duel, every hero with a
  book, the five spells, Knowledge 20), the mask property's kind 5 and its routing of the cast
  entries (`casts::check_cast`). The `random-play-*` workloads: see E08 T144a2's record in
  `E08-log.md` (re-baselined there with their reasons).

**The adventure env** (yours since E08 T45):

- 2026-11-07 (the adventure lane, E08 T103b, `adventure/e08-t103b`; **for when you regenerate
  `census-v1.toml`**): `h3 ai census original-data/install/Maps` counts 1 of the 159 maps on
  `master` and on this branch: every other map stops at `GameState::new` with "object N has an
  owner it may not have" (`SetupError`), as `src/ai/census.rs`' setup plays colour 0 alone while
  the maps' owned objects and towns (typed since E08 T83a and E09 T8a1) belong to other colours.
  `h3-map`'s `original_data` builds each map in a game of its own players (the map's colours whose
  human or computer flag is set); the same would let the census count all 159 again. The committed
  `census-v1.toml` is untouched (no gate regenerates it). T103b's change (the teleporters typed,
  map import v21) should move none of its numbers (their tiles block and are visited as before),
  unchecked while the census stops.

- 2026-10-29 (the adventure lane, E08 T74b, `adventure/e08-t74b`; decision 187, replacing T66b's
  notice of decision 172; **for you: one point to decide, the census below**): increment 8 (boats
  and the sea) moves **no encoding of yours**. The adventure env has no flat observation encoding:
  `AdventureEnv::observation` returns `h3_game::GameObservation` as it is, and its views carry the
  boats since E08 T72 (`AdventureObservation::boats`: tile, type, facing of the empty boats where
  the viewer sees heroes; `HeroView::boat`, a seen hero's boat's type; `OwnHeroView::max_movement`);
  the action encoding keeps v5 (a boarding or a landing is a tile among `legal_moves`). New since
  T73 and T74: the events `Boarded`, `Landed`, `MessageRead`, `BoatRemoved`; battles with a hero in
  a boat on water's terrain and the `deck` battlefield, both in boats on `boats`
  (`AdventureState::sea_battle_ground`). Your census (`h3-cli/src/ai/census.rs`) places every battle
  by `battle_ground` of the defender's tile: only a boat reaches a monster on water (D-46), so such
  a monster's battle is on the deck (`sea_battle_ground(…, 1)`), which the census counts at the
  water tile's own ground; whether it should is yours. When you encode the adventure for learning,
  the boats are in the views. Design: `docs/epics/E08-design.md` §12, §13, §15.

- 2026-12-14 (`map-client-sub1`, E24 M6 T5d2b2, `map-client/e24-m6-t5d2b2`, `cross-lane`, MCL-Q218
  (a) and MCL-Q219 (a) answered by the user; **for your Town Portal walk, E31 T6c2b; for your
  review**): the engine's Town Portal now as the original in two points. A caster's own town (or
  an ally's it stands in) is a legal destination: below Advanced a hero in a town of its team lands
  on the same entrance (300 points and the mana spent, a pointless cast; `legal_commands` lists
  it), from Advanced `legal_cast_targets` lists that town. And the traveller learns the guild's
  spells at its next visit (a `Revisit`, the town's opening, a build), not at the landing (the
  garrison hero alone learns there): your walk's cast (CPU-WLK-014) no longer teaches the
  traveller, nearer the original computer's (AI-STUB-43's text amended: the garrison hero alone).
  No bot report moved.

- 2026-12-01 (shared, E18 T6, the closure; its part (a) stays in the queue):
  (b) **Informational:** both `ReplayHeader`s in `h3-sim` carry `options` (the game options that
  differ from their defaults, compared in `check`; E18 T4, `cross-lane`); a header without them is
  unchanged. Profile-only compiles: `h3-cli/src/ai/bench.rs:199`, `:208`, `ai/census.rs:254`,
  `:261`, `:263` (fine until a workload plays an extension).

- The queue's account of what left it at E06's audit and later:
  Moved to `QUEUE-ARCHIVE.md` as done or informational: the notices of
  E08 T45, T51b, T52, T58 (folded into T55b's below), T70, E23 T4c and T6's last part, the battle
  lane's turret preview (its open point below), the baselines, AI-Q7 and E26 T5's fair system actor
  (folded into T14); at E25 T37 (2026-11-18) every other lane's informational notice of E08 T63a
  to T127b, E09 T8c to T39a and E16 M5 T14; at E31 T3 (2026-12-01) those increment 3's cut absorbed
  or for review only (E08 T133b to T142a, E09 T49a2 to T61, E10 T3a to T4, E14 T4b to T5c).

**Moved earlier**

- 2026-12-06 (the adventure lane, E12 T2, `adventure/e12-t2`, docs only; **for your planning,
  nothing to do now**): the original computer's own map rules from your E31 T1b and T2j notes
  (survey §3.6 rows 3, 4, 6, 9, an ally's hero's exchange, a computer's side always loose) are
  built by E12 increment 4, the last (E12 decision 27), each as the original's, a computer-only
  rule keyed on `human` with a `faithful` entry, as the user took your battle rows 1 and 2; rows 5
  and 7 (the Castle Gate's jump, the Black Market's price) go to the town lane. `AI-STUB-24` and
  `-25` are re-pointed from the closed E08 to E12 in `docs/stubs.toml`; `AI-STUB-5` (the patrol
  radius) and `-39` (the exchange) keep epic E31, their engine rules coming with E12 increment 4
  (re-point them if you prefer). The cut lifts `AI-STUB-23`'s Sanctuary half in increment 1 (T8,
  `cross-lane`, E12 decision 7; an ally's step toward a hero on a Sanctuary played by batch row
  MOB-1-6 first, the owner test meanwhile), `AI-STUB-20`'s Seer and `-23`'s Quest Guard in
  increment 2, `AI-STUB-10` and `-20`'s Hut in increment 3. A battle with no human side records
  the quests' defeats always (A-69 fixed, E12 decision 14): a computer's own quick battle can
  complete a defeat mission.
  Moved 2026-12-22 (E31 T7d8): folded into `QUEUE.md`'s "After E12's increment 4".

- 2026-12-01 (the battle lane, #1292, the user's decision; **yours: a test to restructure**):
  `h3-sim`'s `adventure::tests::towns::the_env_plays_the_town_map_to_its_end_of_days` is
  **disabled** (`#[ignore]`, AI-STUB-27) at the user's word: "the test appears poorly constructed
  if it relies on rare seeds". It needs one random 21-day game meeting every feature at once; since
  #1288 its seed 128 meets no undefended capture and no siege won, and a search of the seeds 1 to
  4 400 (release, 2.3 s each) found none meeting all (the bottleneck: a siege whose step merged
  the garrison into a visitor, about 0.7 % of games; near misses 2566, all but a war machine
  bought, and 1833, 1947, 2011, 2013, all but an undefended capture). Restructure it so that no
  assertion rests on a rare seed (per feature a targeted setup or script, or several seeds each
  asserting what it meets), then lift AI-STUB-27. The rmg lane's note below is answered by this.
  Acted on at E31 T7d7 (2026-12-22): the town map's test in scripts, one a feature, and one random
  game; AI-STUB-27 lifted.

- 2026-12-01 (the rmg lane, E14 T5e; **yours, red CI on `master`**): `h3-sim`'s `adventure::tests::towns::the_env_plays_the_town_map_to_its_end_of_days` fails since the battle lane's #1288 (eleven battle fixes, `POLICY_VERSION` 21) merged: `master`'s CI at a39bc45 (Actions run 46696750138, job `coverage`) and every pull request after it (E14 T5e's #1291 too) stop at `towns.rs:270` with `Played { undefended: 0, sieges: 3, merged: 1, won: 0, lost: 3, … boats: 0 }`: the random play no longer meets an undefended town (nor wins a siege). The battle lane has the same note.
  Answered by the same (E31 T7d7).

- 2026-11-30 (the battle lane's inbox; **the user's answer to E31 T1b's three battle rules**, your
  note of 2026-11-24, survey `E31-computer-player.md` §3.6 rows 1, 2 and 8; nothing to build now,
  for E31's and E13's refinement): (1) a battle without a human side decided by the simulated
  combat and (2) a hidden battle past round 30 decided again by it are **copied as a configuration
  entry, a faithful quirk** (the user: "I view it as a faithful quirk"; the simulated combat is
  already `h3_battle::estimate`, ADR-0030 point 7). (3) The computer defender's army merge and
  split is **the adventure AI's, not the battle's** (stack merging does not happen in battle), and
  its inputs fall under the battle actor's rule (ADR-0027 point 4, E26): what the computer may
  know at that point (that it is attacked, anything of the attacker) is the fair actor's
  question, the all-seeing original the faithful option. The battle lane pauses after its inbox.
  Built: (2) at E31 T5f1 (BAT-END-004, GAM-BAT-016), (1) at T7d6 (GAM-BAT-018, AI-QUIRK-7), (3) at
  T7d5 (CPU-ANS-012).

- 2026-12-15 (the town lane, E09 T92c, `town/e09-t92`, `cross-lane` with the user's consent;
  **in your paths; for your review, nothing to do but the trap**): your inbox note of E31 T6c2b
  (AI-Q80) is built: under AI-QUIRK-1's flag a computer player's Town Portal is the original
  computer's jump (TWN-TPT-004, `TWN-QUIRK-38`; `h3_game`'s `town::travel::computer_portal`,
  `GameState::check_jump`, `h3_adventure`'s `check_computer_portal`, `computer_portal_targets`,
  `computer_portal`): no points minimum, no ground test, the owner's own towns (below Advanced the
  nearest on the hero's level; none if any hero, the caster included, stands on it), the points
  and the cost at the mastery on the destination, no learning, no goal test; the book's
  spell-point test and the boat's refusal kept (your plan's cost + 20 and boat test always pass
  them). `plan/portal.rs`' `answer` is the search's in that form (`refused` the fixed side's
  alone), `destination` takes the rules and follows the form; `walk/portal.rs` reads it.
  **`AI-STUB-43` lifted**, `POLICY_VERSION` 30; CPU-PLN-011 and CPU-WLK-014 amended; tests
  `with_the_slips_a_computer_s_jump_is_the_search_s_wherever_it_lands`,
  `with_the_slips_the_walk_jumps_where_the_human_s_cast_would_not` (`portal_rules_with`). No
  golden replay or bot report moved; `computer-turns-towns-36` not re-measured (no search loop
  touched). Yours: `TRAPS.md`'s trap on Town Portal's answer (`AI-STUB-43`) now holds for the fixed
  side only; a change of TWN-TPT-004 must move `answer` and `destination` with it.
  Acted on at E31 T6f1 (2026-12-15): the trap amended in `TRAPS.md`.

- 2026-12-14 (the adventure lane, E12 T24a, `adventure/e12-t24a`, `cross-lane` with the user's
  consent, E12 decision 67; **in your paths; for your review, nothing to do**): three new kinds,
  `ObjectKind::EyeOfTheMagi`, `HutOfTheMagi { radius }`, `CoverOfDarkness { radius }` (adventure
  part v34; no map holds one before E12 T27 types classes 27, 37 and 15). `h3_game::computer::
  objects`' `Class::of` names the three `Class::Other` (value 0) until E12 T26 gives the Eye's and
  the Hut's values (design note §41, `AI-STUB-10`, `-20`). Both bot reports' `engine.adventure`
  `0x348bb4f3651f282d` → `0x510d7f6f3f3e720c` (regenerated: nothing else moved).
  **Read at E31 T6c2b.**

- 2026-12-14 (the ai lane, E31 T6c2a; **a gap to read and fix, small**): the visit's exchange
  (CPU-TWN-026) and a meeting's (CPU-ART-014) offer (`equip::Arranger::offer`, CPU-ART-013)
  moves the receiver's own artifact "to the end of the backpack first" with no backpack test, so a
  war machine offered onto a machine position displaces the receiver's war machine to the backpack,
  which the engine refuses (HER-ART-005; `CannotPlace(Backpack(0))`): the errand is dropped
  (AI-STUB-28's census). Seen once in T6c2a's sweep (Caught in the Middle, `faithful`, Impossible,
  day 24: 11 drops; `E31-log.md` T6c2a). Read `ai_artifact_offer` 0x433E20's displacement
  (`hero_give_backpack_artifact` 0x4E2F90 refuses a war machine: what the original does then) and
  port it; the shed has the test (`carried`).
  **Done at E31 T6c2b** (AI-Q81: the original loses the machine; fixed, the offer passes such a
  position; survey §5.5 #89).

- 2026-12-10 (the town lane, E09 T89b1, `town/e09-t89b1`, town paths only; **`AI-STUB-22`'s
  gate liftable, yours when you choose; one pointer owed**): TWN-CGT-002 (`TWN-QUIRK-38`, under
  your AI-QUIRK-1's `quirk.computer.original_ai_slips`): `TownCommand::CastleGate` by a player
  whose `PlayerSetup::human` is false, its own visitor, with the flag on, takes the town part's
  `castle_gate_computer_points` (100) off the visitor's points after the move (at least 0, no
  refusal) and makes no arrival (no learning, no buildings' visit: your next `TownCommand::Open`
  on the entrance makes them, as the original's next pick); refusals and listing unchanged; an
  ally's visitor sent under `TWN-QUIRK-29` keeps the human's form. So the search's gate (mode 4's
  count and `town_can_buy` as read) can be offered from an own Inferno (an ally's only where the
  gate stands: `TWN-QUIRK-39`, exploit-fix, `Build` refuses an ally's town), the walk's node
  played as `TownCommand::Build` per missing own gate, then `CastleGate`; §5.5 #58's fixed side
  priced at what the command spends (100 under the flag, else 0). (1) AI-QUIRK-1's entry in
  `quirks-ai.md` owes a pointer to `TWN-QUIRK-38` (its scope now includes the computer's own
  computations of a human's action, decision 323; *done at E31 T6a*). (2) T89b2 (next) switches CPU-TRD-004 and
  CPU-TWN-023 to the computer's lot and price in the same `cross-lane` pull request (the user's
  consent given). *(Acted on at E31 T6c2a, 2026-12-14: the gate's answers and the walk's purchases and jump, CPU-PLN-010, CPU-WLK-013; moved here.)*

- 2026-12-10 (E31 T6a): the two notices below acted on (`AI-STUB-36` and `AI-STUB-40` lifted), moved here.
- 2026-12-10 (the town lane, E09 T89a, `town/e09-t89a`, `cross-lane` with the user's consent;
  **`AI-STUB-36` liftable, yours when you choose**): TWN-ROW-006 (`TWN-QUIRK-40`,
  `quirk.town.computer_town_exchange`, `QuirkFlag(88)`, `faithful` on): a player whose
  `PlayerSetup::human` is false may give `Manage::Artifact` between its own town's visitor (with
  movement points left) and the town's garrison hero outside a decision, above Easy, either way
  (HER-ART-005's move; `h3_game::town::exchange::admits`); `legal_management` lists the partner's
  places exactly then. `computer::visit::machines` above Easy with a garrison hero can run
  `equip::exchanged(visitor, garrison hero)` then `(garrison hero, visitor)` before the machines,
  its steps as `legal_management` lists them (`errand.rs` `accepted`); your sweeps move when you
  lift it. Also (informational) `TWN-QUIRK-42` (`QuirkFlag(89)`): a capture clears the day's build
  mark only when a team with a human takes the town from a team without one (`faithful`; off: kept),
  CPU-TWN-011's marks untouched. T89b (the market's lot and price, the gate's points) switches
  CPU-TRD-004 and CPU-TWN-023 in its own pull request.
- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane` with the user's consent; **one
  stub to close; one line of yours changed**): (1) `AdventureState::merged_visitor(core, part,
  town) -> Option<Vec<ArmyStack>>` is in (design note `E09-design.md` §168.5): the visitor's army
  after TWN-SIE-002's merge, computed through the step `merge_garrison` writes; none without a
  visitor, beside a garrison hero or for a town the map lacks. **AI-STUB-40 is yours to close**:
  `computer/battle.rs::defending` reads it for a hero visiting a town (not
  `computer::armies::Army::merge`, whose 32-bit values and roomier slots differ past the bounds;
  `TWN-QUIRK-41` keeps the engine's 128-bit values in every profile), and `computer/battle/tests.rs`'
  visited-town case expects the merged army; `docs/stubs.toml`'s reason says so. (2) A town's hire
  now closes after any purchase (GAM-DEC-008, MCL-Q308): `computer/armies/run.rs`' `put` no longer
  queues `Step::Close` after a town's `Buy` (the variant kept for the errand's encoding); the bot
  reports did not move.
- 2026-12-08 (E31 T5b): the F4 notice below acted on (`Walk::stretch`'s `up_off` gone), moved here.
- 2026-12-05 (the adventure lane, F4, `cross-lane` in your port; **for your review, one thing to act on when you like**): (1) `h3-adventure`'s `search.rs` gained mode 0 (`SearchMode::Mouse`, the human's route, ADV-MOV-012), the compromise's fog (`SearchFog::Assumed`) and `ADV-QUIRK-71`'s two sides, merged with your T4d3 (#1448: one `slips` field, AI-QUIRK-1 for the computer's searches, `ADV-QUIRK-71` for a route; a route without its slips has no cap on the open list): `computer-turns-towns-36` measured +1.34 % against master's code after #1448 (25 242 706 952 → 25 580 522 077 Ir, the same 6 128 choices: the shared loop's layout, `expand` forced inline into each loop; out of line it was +3.1 %). (2) **The engine now stands a flyer up off the visitable tile of an object not visited from above** (the user, F4; 0x4B2693 keeps the place, your T2i0 re-read confirmed; ADV-OBJ-004, ADV-MOV-009 amended): `Walk::stretch`'s `up_off` workaround and that part of `AI-STUB-24` can go, which will move the computer's games (its bench, the reports).
- 2026-12-07 (E31 T5): the inbox's informational notices below and the two E10 notices the
  increment 5 cut absorbs (E10 T1b, T13b) moved here.
- 2026-12-07 (the adventure lane, E12 T4c, `shared/e12-t4c`, `cross-lane` with the user's consent, E12 decision 34; **for your review, nothing to do**): a data quirk `quirk.content.uland_advanced_wisdom` (`ULAND_ADVANCED_WISDOM`, `QuirkFlag(84)`, the registry's 85 positions; ADV-QUIRK-76: Uland's Advanced Wisdom, on in `faithful`, a gated `[[hero_override]]` gives Basic in `strict-fixed`) and the hero override's `skills` (`HeroPatch::skills`, pack format v55, ADR-0007 point 4) moved base `faithful`'s core hash `0xd9bdf146153776a6` → `0x6c66e4e8aa86d276`, `strict-fixed`'s `0x7f7d965069b0299b` → `0x0975aad5f0879eda` (no encoding change: the core ruleset hash version stays v55; the synthetic pack's unchanged); both bots' records regenerated (only `engine.core`, now `6c66e4e8aa86d276`).
- 2026-12-06 (the town lane, E09 T77b, `town/e09-t77b`, `cross-lane` with the user's consent;
  **for your review; nothing to do now**): `computer/objects.rs`' `Class::of` values the new
  `ObjectKind::Obelisk` (class 57, typed by the map import v34) as `Class::Other`, under your
  AI-STUB-20 (its value stays yours). `AdventureSpell::TownPortal` exists (code 5) but stays
  outside `AdventureSpell::ALL` until E09 T78 builds its cast, so `h3-sim`'s `CAST_SPELLS` and the
  action encoding are unchanged now; at T78 the stride goes 5 → 6 (the town epic's design note
  §154, the encoding v28). The bots' records regenerated: the engine line's adventure part hash
  alone.
- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`, `cross-lane` with the
  user's consent; **for your review, nothing to do**): `h3-cli`'s `src/ai/census.rs` builds a
  `GameSetup`, which gained `hero_looks` (an empty list added); game state hash v47 (the bot
  reports record the adventure part's hash, unchanged).
- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your review; nothing to act on**): `h3_game::Answer::Stop` (a walk in progress's stop, GAM-DEC-014) has no entry in the env (`answer_entry`'s arm: `None`; the env moves with `MoveHero` and holds no walk, the action encoding unchanged); `adventure/tests/hiring.rs`' literal of the replay format moved to 36 (`Walk`, `Step`, `Stop` journaled). `HeroStepped` gains `points` and `owner` (a dropping sink, the env's `NoopSink`, spares their record: `h3_adventure::Sink::RECORDS`). The game state hash v46. The random-play workloads moved +0.04 to +0.05 % against `master`.
- 2026-12-06 (the adventure lane, F5's `shared/f5-stop-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.stopped_flight_unguarded` (`STOPPED_FLIGHT_UNGUARDED`, `QuirkFlag(82)`, ADV-QUIRK-72: a flyer whose streamed walk its player stops on a guarded tile is not attacked; read only by a stopped walk's end, never by `MoveHero` or the env) is on in `base:faithful`: its core ruleset hash moved `0xc33936950aebe30c` → `0x6b6ea8860569c090`; both bot reports regenerated (only their `engine` line moved).
- 2026-12-05 (the adventure lane, F4's `shared/f4-route-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.route_slips` (`ROUTE_SLIPS`, `QuirkFlag(81)`, ADV-QUIRK-71, read only by F4's human route query, never by the computer's modes) is on in `base:faithful`: its core ruleset hash moved `0x00de211bfe1ede6e` → `0xc33936950aebe30c`; both bot reports regenerated, only their `engine.core` moved.
- 2026-12-05 (the adventure lane, E10 T15c, `adventure/e10-t15c`, `cross-lane` with the user's
  consent (E10 decisions 59, 61); **informational, nothing breaks**): each player's handicap and
  drawn bonus are in `h3_game::PlayerView` (`handicap`, `bonus`; GAM-HCP-001, GAM-BON-001),
  public. `AdventureEnv` takes them with its setup as it stands (`PlayerSetup::bonus`, `handicap`,
  none by default; design note §49): no env change was needed, a reset knob like the difficulty's
  is yours if training wants one. In the adventure lane's `replay.rs` of `h3-sim`:
  `PlayerChoices::set_over` (what `Replay::setup` did, now shared with `h3 adventure run --script`
  of a replay file, which keeps the replay's own choices). The bots reports are untouched (no part
  or hash version moved).
- 2026-12-04 (the adventure lane, E10 T13b, docs only; **for your planning (E31 and the env);
  nothing to do now**): E10 decision 54 (the user) builds the computer's difficulty factors in E10's
  increment 3, gated by `PlayerSetup::human`: a computer seat's starting row (GAM-RES-002's computer
  row; E08 decision 16 ends), its gold income × 3/4, 5/4 or 3/2 on Easy, Expert and Impossible and
  its resource raise on Expert and Impossible, in `day_income` (T15a, T15b), with the handicap; so
  the public `day_income` your computer's weights read (E31 T2d) becomes the original's
  `player_daily_income` whole. Not built: the computer's kind draw (P +0x34), yours. A seat's bonus
  and handicap join `AdventureEnv`'s setup choices (none by default) in T15c, `cross-lane` only
  where your build breaks. Design note `docs/epics/E10-design.md` §41, §47, §49.
- 2026-12-04 (the adventure lane, E10 T12, `adventure/e10-t12`, `cross-lane` with the user's
  consent; **in your paths, for your review; nothing to do**): the audit of E10's increment 2
  added one test to `h3-sim`'s `src/adventure/tests/end.rs`,
  `the_scenarios_goal_and_time_end_the_episode` (the duel ended by a resources goal at Red's first
  End Turn, `Goal` for Red with its score; with a one-day time loss at Red's day-2 turn start,
  `TimeOut`, no winner). No env code changed: `StepResult::result` already carried the reasons.
- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, E10 decision 49;
  **informational, nothing to build**): the event goals and losses are tested in play now (a hero
  defeated, a town captured, a monster gone, an artifact carried into an own town; a town or a
  hero lost), so the env's games on maps with those conditions can end by them (`Goal`, `Lost`).
  `legal_management` no longer lists `Manage::Dismiss` for the hero the loss names (refused as
  `ManageError::Critical`); `start_battle` sets `RetreatFacts::wanted` for the side whose hero
  goal 5 names, which `h3-battle-ai`'s retreat reads (ADV-STUB-9's other facts stay yours, E31).
  `h3-sim` and `h3-ffi` build as they were.
- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, E10 decision 47;
  **informational, nothing to build**): the game now ends by the scenario's conditions
  (GAM-VIC-015): `EndReason::Goal { goal, player }` (the goal's player's team the winner, a
  computer's too, the humans then losing), `Lost { loss, player }` and `TimeOut` (no winner); the
  conquest counts only when the victory allows the standard (Island of Fire plays on). The env's
  `StepResult::result` passes them through unchanged (`h3-sim` and `h3-ffi` build as they were);
  a reward or report reading only `winner` keeps working, one matching on `why` meets the three
  new reasons. Goals are tested at a turn's end and a human's turn start now (T10b1b adds the
  moments inside play), so a computer's seat meets a goal only with the map's computers-too flag
  or goals 3 and 4 (GAM-VIC-003).
- 2026-12-02 (the adventure lane, E10 T10a1, `adventure/e10-t10a1`, `cross-lane` with the user's
  consent; **in your paths, for your review; nothing to do now**): `h3_game::GameSetup` gained
  `victory` and `loss` (`h3_game::Victory`, `Goal`, `Loss`; GAM-VIC-001), so your
  `crates/h3-cli/src/ai/census.rs`'s literal gained `victory: Victory::Standard, loss:
  Loss::Standard` (no number it reports moves). Map import v32: a setup imported from a shipped
  map carries its scenario's victory and loss; the build checks them now and settles and keeps
  them from E10 T10a2 (game state hash v44), and from T10b1 a special goal or loss can end an
  env's game (new `EndReason`s, ADR-0017 point 8).
- 2026-12-01 (the town lane, E09 T65, `shared/e09-t65`, `cross-lane` with the user's consent, E09 decision 255; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0xcc3e7f05f5f9ac47` to `0x4d623c166cba313d` (`TWN-QUIRK-24`'s flag `quirk.town.lighthouse_every_owner` registered, position 73; `strict-fixed`'s unchanged; supersedes the hash of E14 T5e's note). `python/records/bots-neutral-v1.json` regenerated (its hash line); no result moved.
- 2026-12-01 (the battle lane, E18's inbox, `battle/inbox-e18`, `cross-lane` with the user's
  consent; **in your paths; for your review, nothing to do**): `h3-ffi`'s `scenario_env` and
  `add_to_batch` compile a scenario with its ruleset setup (`ScenarioDef::ruleset_setup`: the
  profile, the new `ranking` and `[scenario.options]`; `h3_pack_battle::compile_setup`, the
  built-in packs without options files): the built-in packs declare no options, so a scenario
  naming one is refused (`packs: …`); a scenario with a ranking or options shares no ruleset in a
  batch and is not recorded in `rulesets`. `add_encounters` is unchanged (the original packs).
  Tests: `a_scenario_compiles_with_its_ranking_and_options`, `a_ranked_scenario_shares_no_ruleset`.
- 2026-12-01 (the town lane, E09 T65, `shared/e09-t65`, `cross-lane` with the user's consent, E09 decision 255; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0xcc3e7f05f5f9ac47` to `0x4d623c166cba313d` (`TWN-QUIRK-24`'s flag `quirk.town.lighthouse_every_owner` registered, position 73; `strict-fixed`'s unchanged; supersedes the hash of E14 T5e's note). `python/records/bots-neutral-v1.json` and `bots-report-v1.json` regenerated (their `engine.core` lines); no result moved.
- 2026-12-03 (the rmg lane, E14 T7e, `shared/e14-t7e`, `cross-lane` with the user's consent, E14 decisions 36 and 37; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x69e0e2d235178fc9` to `0x6b2b44bcc8ee8b09` (`quirk.rmg.format_content` and `quirk.rmg.edge_walk_chord` registered, positions 78 and 79; `strict-fixed`'s `0x0bd901a144728cc7` unchanged; supersedes the note of E14 T7c3). The two bot reports were regenerated: only their `core` line moved. A branch of yours regenerating them before this merges needs the new hash.
- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for your planning; the env's
  change comes `cross-lane` at E10 T6**): E10 increment 1 (the teams and the game's end) is
  designed (`docs/epics/E10-design.md` §12, §14, §16). The env's step will report the game's
  result (the winning team or none, why) and each player's defeat; a defeated seat or an ended
  game has nothing `to_move`; the action encoding stays v21. **The verdict reads
  `PlayerSetup::human`** (decision 14): once no human is left the game ends, the team left (if
  one) named the winner; a game built with no human plays to one team, so mark the env's seats as
  you mean them. A removed player's colour is **handed to the computer player**
  (`SystemCommand::HandOver`, decision 15): E31's computer player will play such a colour; until
  then the host ends its turns. The teams become readable (`AdventureState::allied`), which
  `AI-STUB-18`'s ally values need (stays yours).
- 2026-12-03 (E31 T3e's original-data sweep; **yours, before increment 5's whole games**): the
  walk's visit here loops. On `Buried Treasure.h3m` at difficulty 3, seed 4 (`h3 ai computer
  --map <it> --games 1 --days 7 --seed 4 --difficulty 3`), blue's hero 6 steps back onto
  (55, 7) on day 7 and then gives `AdventureCommand::Revisit` about 990 times, one overlay point
  each, until its points run out (the turn's 1 027 commands, within its bound). T2j's `VISIT_HERE`
  path (`walk.rs`, `Walk::begin`, `visit_here`): the planning keeps choosing a destination whose
  path starts with a visit of the object the hero stands on. Not seen before T3e only because the
  visits change the games' course. Check the object at the tile and whether the original loops
  as well.
  **Found at E31 T4a:** (55, 7) is a Subterranean Gate whose exit holds blue's other hero: each
  `Revisit` opens a meeting of the two, which the default answer closes with no exchange, so the
  own hero's meeting value stays and the planning picks it again (one point a visit). The
  original's `ai_meeting` 0x525DC0 exchanges there (T4b): check the loop ends with it, also on
  `Dead and Buried.h3m` at difficulty 4, seed 5 (day 18, red's heroes 11 and 4 on the two ends of
  a gate: 3 052 commands in the turn since T4a's answers changed that game's course).
  **Done at E31 T4b:** the meeting's exchange ends both loops (`Buried Treasure.h3m` at
  difficulty 3, seed 4: the longest turn 42 commands; `Dead and Buried.h3m` at difficulty 4,
  seed 5, to day 28: 42).

- 2026-12-02 (the town lane, E09 T67a, `town/e09-t67a`; **for your information; the env's games
  move**): a town's buildings a hero visits now give their gains (TWN-ONC-001: the Wall of
  Knowledge, the Order of Fire, Valhalla, the Cage, +1 of a primary skill; the Academy 1 000
  experience times Learning, with its levels; once a hero and town, E08's object mark of the town;
  TWN-STB-001: the Castle's Stables, the map's 400 points under its week mark), at the visit's
  end, `TownCommand::Open`, every build and a hire, the garrison hero before the visitor. **The
  opening (`TOWN_OPEN`) is listed also where they would give** (decision 175), so the random
  agent's games with such towns change course (no encoding moved; `day-start-guild-36`'s games
  did). For E31's increment 3: the original's `ai_town_visit` 0x5253D0 runs the same visit
  (survey `E09-hero-buildings.md` §2.3); `h3_towns::building_visit` and
  `AdventureState::holds_town_mark` and `takes_town_stables` are the reads. *(Used by E31 T3e, 2026-12-03: the visit's gains come at the step that enters the town; `computer/visit.rs` gives `TownCommand::Open` as the visit's last step.)*

**Moved 2026-12-01** (E31 T3, increment 3's refinement: the notes absorbed, answered or for review only; the original-data step scoped in #1283, the two comments E10 T4 named updated in `ai/e31-t3`):

- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`, `cross-lane`; **in your paths, for
  your planning**): games now end (GAM-END-001 to -007: a player with no hero and no town defeated,
  one with heroes and no town after seven of its own turns; conquest, no human left; every command
  refused after `GameOver`). Until E10 T6 gives the env its terminal, `AdventureEnv` builds its games
  endless (`GameState::endless`, E10 decision 26: the checks run and keep the days, nobody is
  defeated), so no env game ends; T6 removes that and reports the result. Your
  `computer/plan/tests.rs` (`a_hero_on_a_town_waits_there…`) and `computer/walk/tests.rs`
  (`a_hero_walks_to_a_pile…`, E31 T2j's, merged from `master`) make their games endless (decision
  27: a one-team game ends at its first check; a blue with no hero and no town is out at the first
  command's); `examples/original_data.rs` builds its games endless (with the end on, Adventures
  of Jared Haret's games stopped on day 7, its red out, and Island of Fire's on day 1, one team).
  For E31: a defeated player's hero list is
  empty (its heroes in the pool); the comments "none is defeated before E10" at
  `computer/plan/danger.rs:48` and `computer/start.rs:135` are yours to update; the observation
  holds `PlayerView::{human, defeated}`, `GameObservation::{days_without_town, result}`.

- 2026-12-01 (the town lane, E09 T61, `town/e09-t61`, docs and rule markers; **the answer to
  your E31 T1b question, for your planning**): a town's creature upgrade (survey `E31-computer-player.md` §3.3,
  §3.6) is E09's increment 7 (E09 decision 234), beside the buildings a hero visits once
  (`AI-STUB-19`'s) and the other buildings for heroes and the map; its survey is T62, its commands
  and env entries come with its build tasks. Rows 5 (the Castle Gate) and 7 (the computer's
  merchants' price) stay E09's increment 8 and E10. **Optional, seen by T61's audit:** no env
  rollout accepts `TOWN_BOAT` (170): `adventure/tests/towns.rs` asserts `boats == 0` (the town
  map has no boat spot, E09 T59a); the trades map `fixtures/maps/e09-trades-36.h3m` has one (the
  Ossuary's, on a lake) if you want a rollout to play it. Also seen: `verify --with-original-data`
  runs the `original_data` examples in debug, where `h3-sim`'s passed 50 minutes and was stopped
  (your queue notes about 19 in release).

- 2026-12-01 (the rmg lane, E14 T5b): **`cargo xtask verify --with-original-data` now takes over an
  hour in any lane's scope.** Its `original-data` step runs every crate's `original_data` example,
  `h3-sim`'s too (E31 T2a: the computer player on all 160 shipped maps at five difficulties to day 7,
  five to day 28), in a debug build: 59 minutes and unfinished in a cloud sandbox after E31 T2j (the
  walk). Either make it fast enough for every lane's local verify (a release build, fewer maps or
  days outside the ai scope) or run it only in the ai lane's scope (`xtask`'s
  `original_data_examples`, a `shared/` change). Until then the rmg lane runs its own check directly
  (`cargo run -p h3-pack-rmg --example original_data -- original-data/install`). The town lane saw the
  same (its note above).

- 2026-12-01 (the rmg lane, E14 T5c, `shared/e14-t5c`, `cross-lane` with the user's consent, E14 decision 20; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x2f61a695365759ba` to `0x7cb49b851afd2cea` (two `quirk.rmg` flags registered, positions 68 and 69, and the rmg part's object generators, `RMG_RULESET_HASH_VERSION` 7; `strict-fixed`'s `0x0bd901a144728cc7` unchanged; supersedes the note of E14 T4d2). The two bot reports were regenerated: only their `core` line moved. A branch of yours regenerating them before this merges needs the new hash.

- 2026-11-28 (the adventure lane, E10 T3b2, `adventure/e10-t3b2`, `cross-lane`; **in your paths,
  for your review; nothing to do**): `h3_adventure`'s `Find` has a new field `team` (the original's
  tile team bits: a Wagon's and a Warrior's Tomb's knowledge taught to the visitor's team, a
  Corpse's and a Lean To's the player's own; ADV-VIS-006; the pack's `team = true`, adventure
  ruleset part v27): your `h3-game/src/computer/objects/tests.rs`' two `Find` literals pass `team:
  false`; no class or score changed. Also new for a game with teams: `GameEvent::HeroStackSeen` (an
  ally's hero's army slot) and `AdventureEventKind::ObjectKnown` (what an ally's visit taught), and
  `HeroInfo::army` for every ally's hero (GAM-TEM-004); none occurs without teams.

- 2026-11-27 (the adventure lane, E10 T3a, `adventure/e10-t3a`, `cross-lane`; **in your paths,
  for your review; nothing to do now**): the teams. `PlayerSetup::team` is new (the map's teams,
  else each its own; `h3-cli`'s `src/ai/census.rs` literal gained `team: 0`); `h3_adventure::allied`
  (the free function) is now `AdventureState::allied(&self, a, b)`, read by `h3-game`'s
  `computer/` (start, objects' visits and fights) through the state; `AdventureState::explored(p)`
  is its team's layer (one a team, adventure state hash v31). No encoding moved (v23); the
  adventure part's hash did not move, so the bots tables stay. `AI-STUB-18` (the computer's ally
  values) stays yours with the teams now readable (`StaticMap::team`, `GameState::team`).

- 2026-11-27 (the rmg lane, E14 T4b, `shared/e14-t4b`, `cross-lane` with the user's consent, E14 decision 12; **in your paths, for your review; no rule of yours changed**): `faithful`'s core hash moved from `0x7d6081fbb0552a2f` to `0x810a2c4eb5a0373f` (two `quirk.rmg` flags registered, positions 60 and 61; `strict-fixed`'s unchanged). The two bot reports' `core` lines were substituted by hand (no report regenerated). A branch of yours regenerating them before this merges carries the new hash.

- 2026-11-28 (E09 T59b2, `town/e09-t59b2`, `cross-lane` with the user's consent, E09 decision
  229; **in your paths, for your review; adventure action encoding v26 taken**): `legal_commands`
  lists a town's transformations at its Skeleton Transformer (`TownCommand::Transform { town,
  army, slot }`, TWN-TRF-001: each stack that changes, the actor's visitor's army first, then the
  upper bar's, the garrison hero's or the town's garrison, no hero needed) after its University;
  `adventure/action.rs` appends **`TOWN_TRANSFORM` (173) and its 13 next** (`TOWN_ARMIES` 2 times
  `ARMY_SLOTS` 7: army, then slot, by the town's entrance, building 0; `ENTRY_COUNT` 187). A town
  without a hero or a boat spot is now asked of the town part where its record has a Transformer
  (`h3_towns::may_transform`). A new test (`tests/towns.rs`) makes the town map's random town a
  Necropolis for the entries. The replay format is v31.

- 2026-11-28 (E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent, E09 decision
  228; **in your paths, for your review; adventure action encoding v25 taken**): `legal_commands`
  lists a town's Magic University's openings (`TownCommand::University { town, hero }`,
  TWN-UNI-001: for its visitor, then its garrison hero, the actor's, where a skill taught has a slot
  open and the treasury holds the price) after its boat; `adventure/action.rs` appends
  **`TOWN_UNIVERSITY` (171) and its next** (`TOWN_STUDENTS` 2: the town's visitor, then its
  garrison hero, any player's, by the town's entrance, building 0; `ENTRY_COUNT` 173); the
  University's purchases stay E08's `UNIVERSITY_SLOTS`. `UniversityVisit` names its place (`place`,
  the game state hash v42). The town map's games are unchanged (no University stands there); a new
  test (`tests/towns.rs`) makes its random town a Conflux for the entries. The replay format is
  v30.

- 2026-11-27 (E09 T59a, `town/e09-t59a`, `cross-lane` with the user's consent, E09 decision
  227; **in your paths, for your review; adventure action encoding v24 taken**): `legal_commands`
  lists a town's war machines' purchases (`TownCommand::BuyWarMachine`, TWN-SMT-001, each standing
  seller in the record's order) and its boat (`TownCommand::BuildBoat`, TWN-SHY-001) after its
  market window; `adventure/action.rs` appends **`WAR_MACHINE` (168) and its next** (the first and
  the second of the town's record's buildings with a `war_machine`, in the record's order, standing
  or not: a Stronghold's Blacksmith, then its Ballista Yard) and **`TOWN_BOAT` (170)**, each by the
  town's entrance in the tile head, building 0 (`ENTRY_COUNT` 171); `tileless` ends the sale's
  range at `WAR_MACHINE`. **The town map's seed moved** (`tests/towns.rs`): 864 met no siege won
  once the agent bought machines; a search over the seeds 1 to 3 000 found four meeting every
  feature, **128** the one that buys machines (1 223 steps, 4 machines; the map has no boat spot);
  `Played` counts the machines and the boats. The fork test's seed 6 held. The replay format is
  v29.

- 2026-11-27 (E09 T58b, `town/e09-t58b`, `cross-lane` with the user's consent, E09 decision
  226; **in your paths, for your review; adventure action encoding v23 taken**): a town's window
  with the Artifact Merchants sells its hero's artifacts (`MarketAnswer::SellArtifact { place,
  take }`, TWN-MKT-005), and `legal_commands` lists one sale for the cost resource per place that
  sells; `adventure/action.rs` appends the **22 entries from `MARKET_SELL_ARTIFACT` (146)**: worn
  positions 0 to 13 (`SALE_WORN`), then backpack indices 0 to 7 (`SALE_BACKPACK`), tileless
  (`ENTRY_COUNT` 168); `answer_entry`, `listed_only` (the resource the listing's) and
  `service_answer` (the place's sale for the cost resource) know them. The town map's seeds and
  the env's tests held; the replay format is v28 (`adventure/replay.rs`, `tests/hiring.rs`).

- 2026-11-27 (E09 T58a2, `town/e09-t58a2`, `cross-lane` with the user's consent, E09 decision
  225; **in your paths, for your review; adventure action encoding v22 taken**): `legal_commands`
  lists `TownCommand::Market` (TWN-MKT-002) for each own town after its spell book's purchase,
  where the window opens and offers an answer; `adventure/action.rs` appends **`TOWN_MARKET`
  (145)** after the casts, by the town's entrance in the tile head, building 0 (`ENTRY_COUNT`
  146; `tileless` stops the casts at it); the masks, `decode`, `encode`, `Action::town_market`;
  the window's answers are the market's 56 entries, its `Leave` `DECLINE`. The random agent draws
  it as every listed command (`rollout.rs`' docs), so every random game with an owned
  Marketplace changed course: the town map's end-of-days seed is **864** (`tests/towns.rs`, a
  search over 1 to 3 000; `Played` counts the windows and their answers), the fork's 6 still
  holds. The weight of a window in the draw (an agent inside it trades lot by lot until it draws
  `Leave`) is yours to choose.

- 2026-11-26 (E09 T58a1, `town/e09-t58a1`, `cross-lane`; **nothing to do**): a town's market
  window (`TownCommand::Market`) is E08's market decision with `MarketVisit::hero` an `Option`
  and a `place` (`MarketPlace::Object` or `Town`); your entries read neither, so the encoding did
  not move. It is not listed yet (`TWN-STUB-22`): T58a2 lists it and appends the opening's entry
  in your `adventure/action.rs` (`cross-lane`), the market's 56 entries serving its answers.

- 2026-11-25: increment 6 (the town's trades) appends **42 entries** to the action encoding,
  `cross-lane` in your paths at T58a to T59b (design note `docs/epics/E09-design.md` §115; E09
  decision 216): the market's opening (1), the artifact sale by place for gold (22: worn positions
  0 to 13, backpack places 0 to 7; yours to trim at its task), the Blacksmith's machine (2), the
  boat (1), the University's opening (2: the visitor, the garrison hero), the transformation (14:
  the visitor's and the upper bar's seven slots); a town's window reuses the market's 56 entries
  and the University's four, each `Leave` the closing role. Your E31 note's row 7 (the computer's
  merchants' price) stays E10's.

- 2026-11-24 (the adventure lane, E08 T142a, `cross-lane` with the user's consent; **in your
  paths, nothing to do**): `h3_game::GameCommand::Cast` exists; `h3-sim`'s `tileless_entry`
  (`adventure/action.rs`) gives it no entry, and `legal_commands` lists no cast until E08 T144a,
  which brings the encoding's entries (v21, `cross-lane`). The adventure replay format is v26
  (`replay.rs`: the word `cast`); the bot reports' `engine.adventure` line moved (part v26).

- 2026-11-21: E08 increment 15 (design note `docs/epics/E08-design.md` §17, decision 407) gives
  the adventure env's action encoding **v18** at T144a, `cross-lane` in your paths: three casts
  without a target (Summon Boat, Fly, Water Walk) and two 19 × 17 target windows around the hero
  (Dimension Door, Scuttle Boat), masked by `legal_commands` (up to 323 targets each: the random
  workloads' weights and step cap are yours); the own hero's observation gains its day spells.
  Under `strict-fixed` a flight's move may end early at hidden rock (its rest dropped, as an
  event's stop); four new fix-optional flags make `faithful`'s legal moves read hidden tiles.

- 2026-11-22 (E08 T140): increment 15's six fix-optional flags joined the core's profiles
  (`ADV-QUIRK-15`, `-51` to `-55`, `QuirkFlag(45)` to `(50)`, on in `faithful`), so the base
  faithful ruleset hash moved `0x36b98ea152b4db95` to `0x0ee6066a4c802530`: `bots-report-v1.json`
  and `bots-neutral-v1.json` regenerated (only `engine.core` moved). The E25 ceiling records
  (`python/records/ceiling/*.json`) keep the old `core` as the record of their runs (no test reads
  it); nothing reads the flags until E08 T142 and T143.

- 2026-11-23 (E08 T141a, `adventure/e08-t141a`, `cross-lane` in your paths with the user's
  consent, E08 decision 413; **adventure action encoding v20 taken (v19 the town lane's E09 T49b), for your review**): a
  player's hero slots are now its list of heroes' first eight places
  (`AdventureState::listed_hero`; GAM-HER-003: the start list by hero type, then each hero that
  joins the map at the end, each that leaves closing up), not its heroes by id; no entry moves
  (`hero_in_slot`, `revisit_entry`; the test checks the slots against `hero_list`). The casts'
  planned encoding is v21. The adventure part's hash moved (the Prison and the Market of Time):
  `bots-report-v1.json` and `bots-neutral-v1.json` regenerated (only `engine.adventure` moved;
  the ceiling records keep theirs). The observation's `hero_list` is new (protocol v81).

- 2026-11-22 (E09 T49a2, `town/e09-t49a2`, `cross-lane` in your paths with the user's consent,
  E09 decision 193; **adventure action encoding v18 taken, for your review**): `TOWN_OPEN` = 103,
  appended after E08 T135a's entries rather than beside the taverns' (so that no entry moves;
  `ENTRY_COUNT` 104): a town screen's opening by its town's entrance in the tile head, building
  0, one action per `Open` `legal_commands` lists, which it lists only where the opening would
  give the Mana Vortex or a spell (the random games on the town map met none: `h3-sim`'s
  town-map seeds and their counts unchanged). The module's table and docs, `tileless` (its
  answers' range now ends before it), `tile_mask`, `decode`, `encode`, `Action::town_open`, the
  layout test and the mask property's `check_town_heroes`. The adventure lane's v18 above
  (E08 T144a) becomes **v19**, its entries from 104. `SPELL_BOOK` (T49b) is still to come.

- 2026-11-20: E09 increment 5 (the mage guild; design note `docs/epics/E09-design.md` §95, accepted
  at `TWN-Q33`) appends two entries to the adventure env's action encoding, `cross-lane` in your
  paths: `TOWN_OPEN` (T49a; the town by its entrance in the tile head; one action per `Open` the
  legal commands list, only where it would change something) and `SPELL_BOOK` (T49b; the same head;
  listed where the town's guild stands, its hero lacks a book and the treasury holds the price),
  each the next version at merge (one bump when they land together). `h3-sim`'s town-map tests and
  the `*-towns-36` workloads move with them; the guild's draw from the towns' stream (T47a, decision
  179) moves every later towns' draw, so the town-map seeds may move there too.

- 2026-11-21 (the adventure lane, E08 T135a, `adventure/e08-t135a`, `cross-lane` with the
  user's consent, E08 decisions 372, 389; **your paths changed, for your review; adventure action
  encoding v17 taken**): 66 entries appended after the taverns' (`ENTRY_COUNT` 37 to 103): a
  market's `MARKET_TRADE` (one lot of each of 42 pairs, `trade_entry`, `market_pair`),
  `MARKET_SELL` (one lot of a slot's stack for the cost resource) and `MARKET_BUY` (an entry in
  it), an Altar's `ALTAR_ARTIFACTS` and `ALTAR_CREATURES` (its two alls), a Hill Fort's
  `HILL_FORT_UPGRADE` (by slot) and `HILL_FORT_ALL`, each legal where `legal_commands` now lists
  the answer (the module's docs and table, `answer_entry`, `encode`'s listed-only sale, purchase
  and sacrifice, `decode`'s `service_answer`). The decoder's revisit and hire places are bounded by
  their counts (they read every later entry as theirs). Tests: `adventure/tests.rs` (the layout,
  the mask's literal now built from `ENTRY_COUNT`, the property test's ranges), two in
  `adventure/tests/decisions.rs`. An amount head (more lots, a transfer) stays yours. The bots
  tables did not move; random games on maps with a market, an Altar or a Hill Fort now trade,
  sacrifice and upgrade (no fixture map holds one until E08 T135b).

- 2026-11-20 (the adventure lane, E08 T134b1, `adventure/e08-t134b1`, `cross-lane` with the
  user's consent, E08 decision 387; **your paths changed, for your review; adventure action
  encoding v16 taken**): a Hill Fort's decision (GAM-DEC-013) is a new
  `h3_game::Answer::HillFort`, so `answer_entry` maps its `Leave` onto the closing role
  (`DECLINE`) and its `Upgrade` and `All` onto none, no new entry (the module's docs, the test in
  `adventure/tests.rs`); `legal_commands` lists its `Leave` alone until E08 T135a. Also the
  adventure replay format v23 (`adventure/replay.rs`, `answer hill-fort …`); the bots tables did
  not move. Random games now open a Hill Fort's decision on the maps with one and leave it.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane` with the user's
  consent, E08 decision 385; **your paths changed, for your review; adventure action encoding
  v15 taken**): an Altar of Sacrifice's decision (GAM-DEC-012) is a new `h3_game::Answer::Altar`,
  so `answer_entry` maps its `Leave` onto the closing role (`DECLINE`) and its two sacrifices onto
  none, no new entry (the module's docs, the test in `adventure/tests.rs`); `legal_commands` lists
  its `Leave` alone until E08 T135a (encoding the next free then). Also the adventure replay format
  v22 (`adventure/replay.rs`, `answer altar …`); the bots tables did not move. Random games now
  open an Altar's decision on the maps with one and leave it.

- 2026-11-20 (the adventure lane, E08 T133b, `adventure/e08-t133b`, `cross-lane` with the user's
  consent, E08 decision 384; **your paths changed, for your review; adventure action encoding
  v14 taken**): a market's decision (GAM-DEC-011) is a new `h3_game::Answer::Market`, so
  `adventure/action.rs`' `answer_entry` maps its `Leave` onto the closing role (`DECLINE`) and
  its trade, transfer, sale and purchase onto none, no new entry (the module's docs, the test in
  `adventure/tests.rs`); `legal_commands` lists a market's `Leave` alone until E08 T135a appends
  the 67 entries (design note §18, decision 372: v15 then). Also the adventure replay format v21
  (`adventure/replay.rs`, `answer market …`; after the client lane's v20) and the adventure ruleset part v24 (ADV-Q60 (a):
  `[params.market]`'s `cost`): the bots tables' `engine.adventure` lines (`python/records/
  bots-report-v1.json`, `bots-neutral-v1.json`) regenerated. Random games now open a market's
  decision on the maps with one and answer it with its `Leave`.

**Moved 2026-11-25** (E31 T2a, done: the entry point told in the map-client lane's inbox):

**From the map-client lane** (E24 M5 T0, `map-client/e24-m5-t0`, docs only; **for your E31
increment 2, nothing to do now**):

- 2026-11-24: E24 M5's hot seat hosts the game in-process (`GameSession`) and ends a computer
  colour's turn at once (`MCL-STUB-5`) until E31's computer player gives it turns; tell this lane
  the entry point (a policy the host calls per turn, or a `GameSession` hook) when increment 2
  builds it. M4's review item 6 waits for it too: the map client then reads how the original
  shows a computer's turn (`ai_hero_turn` and its callers) for its display.

**Moved 2026-11-24** (E31 T1a4's session; verbatim, acted on: E31 decision 6 now reads E09's
increments 6 to 8):

**From the town lane** (E09 T51):

- 2026-11-24 (E09 T51, `town/e09-t51`, docs only; **for E31's planning, nothing to do now**):
  E09's services are now two increments (`TWN-Q34`, E09 decision 197): **6, the town's trades**
  (the Marketplace's screens with the Artifact Merchants and the Freelancer's Guild, the
  Blacksmith, the town's Shipyard, the Magic University, the Skeleton Transformer) and **7, the
  buildings for heroes and the map** (the buildings a hero visits once, the Stables, the
  Treasury, the Mystic Pond, the Lighthouse, the Necromancy Amplifier, the Cover of Darkness, the
  Lookout Tower); travel and the Grail are **8**. E31's "E09's increments 6 and 7" (its
  decision 6) now reads 6 to 8. Increment 5 (the mage guild) closed with its env entries
  `TOWN_OPEN` and `SPELL_BOOK` as built.

**Moved 2026-11-24** (E31 T1a3d's trim of the inbox; informational, nothing to act on):

- 2026-11-23 (the town lane, E09 T49b, `town/e09-t49b`, `cross-lane` with the user's consent,
  E09 decision 194; **in your paths, nothing to do**): the adventure env's **action encoding v19**
  appends `SPELL_BOOK` (104) after `TOWN_OPEN` (`ENTRY_COUNT` 105): a spell book's purchase at a
  town's Mage Guild (`TownCommand::BuySpellBook`, TWN-GLD-007) by its town's entrance in the tile
  head, building 0, one action per listed purchase (a standing guild, a bookless visitor else
  garrison hero, 500 gold). `tileless`, `tile_mask` (with `TOWN_OPEN` through `guild_command`),
  `decode`, `encode`, `Action::spell_book`, the layout test and the mask property's
  `check_town_heroes`. The random games on the town map buy books, so `tests/towns.rs`' seeds
  moved (its `Played` counts the purchases) and the `*-towns-36` workloads were re-baselined.
  The adventure lane's v19 (E08 T144a) becomes **v20**, its entries from 105.
- 2026-11-20 (the client lane, E27 M4 T3a, `client/e27-m4-t3a`, `cross-lane` with the user's
  consent; **your tests touched, nothing to do**): the adventure replay format v20
  (`Replay::players`, the players' choices) gave four `Replay` literals of `h3-sim`'s
  `adventure/tests` `players: Vec::new()`, `tests/hiring.rs`' version assertion 20, and
  `tests/towns.rs` a test of the choices on the town map
  (`a_replay_keeps_the_players_choices_over_the_import`).

**Moved 2026-11-19** (E08 T128's merge; informational, nothing to act on):

- 2026-11-19 (the adventure lane, E08 T128, `adventure/e08-t128`, `cross-lane` with the user's
  consent; **one line in your file, nothing to do**): `h3-cli/src/ai/tests.rs`' writer `Map`
  literal gains `banned_artifacts: Vec::new()` (`h3_map::writer::Map::banned_artifacts`, E08
  decision 375: the map's bans beside the editor's default ones).

**Moved 2026-11-18** (E25 T37's session; verbatim, informational, nothing to act on):

**From the town lane** (E09 T39a):

- 2026-11-18 (the town lane, E09 T39a, `town/e09-t39a`, `cross-lane` with the user's consent, E09
  decision 149; **the env's action encoding v13, for the adventure agents; the bots tables'
  `engine.adventure` line**): the adventure map's Tavern opens a decision (GAM-DEC-010) whose
  answers map onto the roles, no new entry (`answer_entry`): the hire of tavern slot 0 `FIRST`,
  of slot 1 `SECOND`, its `Close` `DECLINE` (masked by `legal_commands`: the hires that pass,
  then `Close`). The adventure part's hash moved (v22, the two kinds), so both bots tables were
  regenerated (only their `engine` line). Shipped maps with a Tavern or a Den import now when
  nothing else blocks them; no env map or golden holds one.

**From the adventure lane** (E08 T127b):

- 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **a planned
  `cross-lane` change in your paths, consented by the user; nothing changed yet**): E08's
  increment 14 (design note `docs/epics/E08-design.md` §18, E08 decision 372) appends 67 entries
  to the adventure's action encoding at E08 T135a (v13 after E09's v12; the town lane's T39a plans
  v13 too): a market's trade of one lot per resource pair (42, given then wanted in the core's
  order), its sale of one lot for gold per slot (7), its purchase in gold per entry (7), the
  Altar's two "all" sacrifices (2), the Hill Fort's upgrade per slot (7) and `All` (1), one `Leave`
  for the three kinds; no transfer. An amount head stays yours. `legal_commands` lists these
  answers, so a random game may trade many times per visit (your rollouts' step caps).

**From the adventure lane** (E08 T124a):

- 2026-11-17 (the adventure lane, E08 T124a, `adventure/e08-t124a`, `cross-lane` with the user's
  consent, E08 decision 353; **your paths changed, for your information; none of your versions
  moved**): the battle part's hash moved (v8, `bank_positions`; `engine.battle` `c14c573e9d2ee26f`
  → `fdf3b53f6f885cde`), so both bots tables were regenerated (only their `engine` line moved;
  the policy, the encodings and the C ABI unchanged). The battle state hash is v56 (a creature
  bank's flag and supply; no observation field). Your run records under `python/records/` keep
  the hash their runs used.

**From the town lane** (E09 T33b):

- 2026-11-16 (the town lane, E09 T33b, `town/e09-t33b`, docs only; **planned `cross-lane` changes
  in your paths; nothing changed yet**): E09 increment 4 (the Tavern; `TWN-Q18`, decision 120;
  `docs/epics/E09-design.md` §76) appends to the adventure's action encoding `HIRE + s`, s < 2
  (a town's tavern hero of slot s, the town by its entrance in the tile head; v12, T38a) and maps
  the map Tavern's decision onto the answers by role (its two hires the first and second, its
  `Close` the closing role; v13, T39a); no entry for the dismissal (a management command). The
  Thieves' Guild is a query (`h3_game::thieves_guild`, T39b) your agents may read; the observation
  struct gains the viewer's two tavern heroes (`GameObservation::tavern`, T37a). Each with your
  consent at its task.

**From the server lane** (E16 M5 T14):

- 2026-11-13 (the server lane, E16 M5 T14, `claude/quirky-mccarthy-pgu2o6`, `cross-lane` with
  the user's consent; **your path changed, informational**): `h3_game::GameCommand` gains
  `System(SystemCommand)`, the trusted host's commands for a player whose time ran out (ADR-0017
  point 2 amended); `crates/h3-sim/src/adventure/action.rs`' `tileless_entry` gives it no entry
  (the host's, never a seat's; the action encoding is unchanged), and `legal_commands` never
  lists it, so the env's seats and its neutral seat draw as before. The adventure replay format
  is v14 (the adventure lane's version).

**From the adventure lane** (E08 T115a):

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`, `cross-lane` with the user's
  consent; **informational**): `h3_heroes::HeroDetails` lost `bonuses` and `derive_battle_hero`
  takes the battle bonuses beside the details (`h3_heroes::BattleBonuses::NONE` for none): your
  `h3-sim` `encounter/hero.rs` literal and call changed so, no behaviour moved. The adventure's
  heroes hold their bonuses and timed marks in the state (`AdventureState::visit_marks`); the env's
  action encoding is unchanged, the observation's `OwnHeroView` gains `bonuses` and `timed` (yours
  to encode, decision 187). The bots tables are unchanged (the part's hash did not move).

**From the town lane** (E09 T8c1, T8c2, T19c1; T19c1's encoding v9 for the adventure agents):

- 2026-11-18 (the town lane, E09 T38b1, `town/e09-t38b1`, `cross-lane` with the user's consent, E09
  decision 145; **your path changed, for your review; no encoding moved**): a hero that leaves the
  game now comes back (TWN-TAV-006: after its side's retreat or surrender into its owner's tavern,
  its slot drawn from its owner's stream; every other leave's type free with one creature), so the
  random games on the town map changed course: `tests/towns.rs`' end-of-days seed is **2541** (a
  release search over 1 to 3 000, the shortest of ten meeting every feature; 2369 no longer met
  every feature). The fork test's seed 6 holds. A returned hero shows in its owner's
  `GameObservation::tavern` as any tavern hero.

- 2026-11-18 (the town lane, E09 T38a2, `town/e09-t38a2`, `cross-lane` with the user's consent, E09
  decision 143; **the env's action encoding v12, for the adventure agents**): `action.rs` appends
  the two entries `TAVERN_HIRE` (35, 36; `ENTRY_COUNT` 37; `TAVERN_SLOTS`; the design note's
  `HIRE + s`): a town's entrance in the tile head hires the hero in the player's tavern slot `s`
  there (`TownCommand::Hire`, TWN-TAV-003: an own town with a standing Tavern, a hero in the slot,
  fewer than eight heroes on the map, a free entrance, 2 500 gold), the building head 0, masked by
  `legal_commands`' hires (each own town's after its recruitments, before its hero moves);
  `Action::tavern_hire`. A hired hero takes its owner's hero slot by its id. The random agent now
  draws the hires where they are listed (10 to 16 hires a game on the town map), so the town map's
  play and fork tests took new seeds (`tests/towns.rs`: 2369 and 6); the observation is unchanged
  (the slots' heroes are `GameObservation::tavern`, since E09 T37a).

- 2026-11-14 (the town lane, E09 T28a, `town/e09-t28a`, `cross-lane` with the user's consent, E09
  decision 93; **the env's action encoding v11, for the adventure agents**): `action.rs` appends
  the three entries `TOWN_HEROES` (32 to 34; `ENTRY_COUNT` 35; `TOWN_HERO_MOVES`): a town's
  entrance in the tile head moves a hero between its two bars (`TownCommand::Heroes`: 0 the
  visitor into the garrison, 1 the garrison hero out, 2 the two swapped; TWN-ROW-002 to -004),
  the building head 0, masked by `legal_commands`' moves (each own town's after its
  recruitments); `Action::town_heroes`. A garrison hero is off the map: it holds no hero slot
  (the slots are the heroes on the map's). The random agent now draws these moves where they are
  listed, so the town map's play and fork tests took new seeds (`tests/towns.rs`); the army
  commands between the bars have no entry (decision 99's).

- 2026-11-13 (the town lane, E09 T27, `town/e09-t27`, `cross-lane` with the user's consent, E09
  decision 92; **the env's action encoding v10, for the adventure agents**): `action.rs` appends
  the entry `RECRUIT` (31; `ENTRY_COUNT` 32) with `BUILD`'s tile and building heads: a town's
  entrance and a building opens that building's hire dialog (`TownCommand::Recruit`,
  TWN-REC-001, -002: a standing dwelling, horde, or Portal holding a creature), masked by
  `legal_commands`' recruitments (each own town's after its builds); the dialog's purchases are
  the four hire entries as a dwelling's (`HIRE_BASE`), read from `GameState::hire_stock` (any
  source's stock; an upgraded index sells two creatures from one count). `rollout::choose` draws
  every listed recruitment, so random play changed course on every map with an owned town with a
  dwelling (the town map's env tests on new seeds: 70 alone, and 46 for the fork test). A policy
  trained on v9 sees one new entry. Nothing else of yours moved.

- 2026-11-10 (the town lane, E09 T19c1, `town/e09-t19c1`, `cross-lane` with the user's consent,
  E09 decisions 7, 58, 62; **the env's action encoding v9, for the adventure agents**; it replaces
  the town lane's note of T18b2b): `crates/h3-sim/src/adventure/action.rs` appends the entry
  `BUILD` (30; `ENTRY_COUNT` 31) and a third map head, the **building head**
  (`MapAction::building`, `BUILDING_COUNT` 64 = `h3_towns::MAX_BUILDINGS`, a building's index in
  its town's record): `BUILD` with a town's entrance in the tile head (`action::town_tile`) and a
  building builds it (`TownCommand::Build`, TWN-BLD-001), masked by `legal_commands`' builds
  (`building_mask`, also on `AdventureEnv`: after `BUILD` the town's listed buildings, after
  another entry 0 alone at a legal tile; with another entry a building other than 0 decodes to
  nothing). `rollout::choose` draws every listed build (each one choice, as `BuildBoat`'s;
  `drawn_commands` gone), so random play changed course on every map with an owned town (the
  town map's env tests on new seeds 142 and 244; three `towns-36` workloads re-baselined); a
  policy trained on v8 sees one new entry and a new head. Nothing else of yours moved.

- 2026-11-06 (the town lane, E09 T8c1 `town/e09-t8c1` (#750, merged) and T8c2 `town/e09-t8c2`,
  `cross-lane`): `h3_game::GameObservation` gains `towns: Vec<TownView>` (each seen town's public
  facts, its garrison by the viewer's level, the owner's facts at the top level; design note
  `E09-design.md` §17, `docs/06-security.md` "Towns") and `h3_adventure::ObjectView::town`. The
  day's advance pays each owned town's `h3_towns::daily_income` (its hall's gold, the Grail's, its
  silo's resources) from day 2, in the same `ResourceGained` as the mines' and the heroes'
  (TWN-INC-001, -002). Since T8c2 a Rogue in a hero's army shows another team's town within its
  Visions radius at the top level (TWN-VEW-003). The town part's hash (v3 since T8c2) is in the
  adventure replays' headers only. E09 T9 (the env's town fixtures, design §18) comes next.

**From the adventure lane** (E08 T95b, T105b2; the adventure agents' action space grows):

- 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`; **nothing to change, for
  your docs and the observation's encoding**): a map garrison's exchange (GAM-DEC-009, E08 T114a2)
  is answered by `Close` alone (its default too), which `answer_entry` already decodes as
  `DECLINE`: action encoding **v8 is kept** (increment 12's design note §16); the module comment's
  list of roles may name it beside the meeting's and the army dialog's. `GameObservation` gains
  `garrisons` (`h3_game::MapGarrisonView`: each map garrison the player explored, its owner, its
  army at the player's level, its removable flag to the owner's team), yours to encode when the
  adventure gets a flat observation (decision 187).

- 2026-11-10 (the adventure lane, E08 T105b2, `adventure/e08-t105b2`, `cross-lane` with the
  user's consent, E08 decision 268; **the env's action encoding v8, for the adventure agents, and
  a step cap**): `crates/h3-sim/src/adventure/action.rs` appends eight entries `REVISIT_BASE + s`
  (22 to 29, one per hero slot; `ENTRY_COUNT` 30): the hero in slot `s` revisits the entered
  object it stands on (`AdventureCommand::Revisit`, ADV-TEL-008), tile 0 alone as the answers',
  masked by `legal_commands` (which lists one per such hero after the `BuildBoat`s). A revisit
  costs no points, so a turn may revisit without end (the original's space key: a two-way
  monolith re-drawn, a Whirlpool's loss again; increment 11's design note §18): **an agent's
  rollout needs a step cap per turn**, your call (`random_rollout` ends only when another entry is
  drawn). Random play changed course on every map with an entered object (the `random-play-*`
  workloads re-baselined, the town map's env tests on new seeds 36 and 330); a policy trained on
  v7 sees eight new entries.

- 2026-11-05 (the adventure lane, E08 T95b, `adventure/e08-t95b`, `cross-lane` with the user's
  consent, E08 decision 243; **the env's action encoding v7, for the adventure agents**):
  `crates/h3-sim/src/adventure/action.rs` appends four entries `HIRE_BASE + c` (18 to 21,
  `HIRE_SLOTS = 4`; `ENTRY_COUNT` 22): buy the most of creature `c`, in its source's order, of
  the player's open hire dialog (masked by `legal_commands`: a creature of none to buy is
  masked); the dialog's `Close` is entry 10. The most only, as the original's Max then
  Recruit: an amount head is the AI lane's call. A policy trained on v6 sees four new entries,
  masked on every map without a dwelling or a Refugee Camp (no committed map has one before
  E08 T96).

- 2026-11-02 (the adventure lane, E08 T85b2b, `adventure/e08-t85b`, `cross-lane`, decision 203;
  for your information, nothing to do): the adventure env's **action encoding v6** appends
  `BUILD_BOAT` (entry 17; `ENTRY_COUNT` 18): its tile head names a Shipyard by its anchor's tile,
  masked by the `BuildBoat`s `h3_game::legal_commands` lists (ADV-SHY-003: the player's or an
  ally's Shipyard, its boat tile free, the price in the treasury); `decode` builds the command at a
  Shipyard the adventure lets the player use (`AdventureState::buildable_shipyards`), the game
  refusing it out of its turn or without the price. The random agent's draw of a listed
  `BuildBoat` now builds (it ended the turn before); no committed map has a Shipyard, so no
  replay, bench or bots record moves. The same branch brings game state hash v22 (T85b1: the
  month's kind, the timed events) and `GameObservation::month` and `events_today`.

- 2026-10-31 (the adventure lane, E08 T83a, `adventure/e08-t82-t83a`, `cross-lane`; for your
  information, nothing to do): adventure ruleset part v14 (increment 9's seven kinds, the
  calendar, the growth and the months), map import v15, adventure state hash v17.
  `python/records/bots-report-v1.json` and `bots-neutral-v1.json` regenerated: only
  `engine.adventure` moved (`7576c6249341c03a`). Two setup fields reached your test literals:
  `owner: None` in `crates/h3-sim/src/adventure/tests.rs` and `tests/monsters.rs`'
  `ObjectSetup`s, `events: Vec::new()` in `tests/decisions.rs`' and `crates/h3-cli/src/ai/
  census.rs`' `GameSetup`s; no encoding of yours moves.

- 2026-10-30 (the adventure lane, E08 T81b, `shared/e08-t81b`, `cross-lane`; for your
  information, nothing to do): core ruleset hash v51 (four hero effect kinds, two hero parameters,
  a creature's abilities outside battle; pack format v50). `python/records/bots-report-v1.json`
  and `bots-neutral-v1.json` regenerated: only `engine.core` moved (`962e87e7a01056f6`); the
  `e25-*` run records keep the hash they ran with. Nothing reaches the battle's observation or
  your encodings.

- 2026-10-30 (the adventure lane, E08 T77b, `adventure/e08-t77b`; decisions 202, 203; **for
  you: a notice, nothing to do now**): increment 9 (mines, the week and owned objects) adds one
  command, `AdventureCommand::BuildBoat { object_type, anchor }` (a boat from an own or allied
  Shipyard without a visit, no hero named). The user chose (decision 203, as decision 172) that the
  adventure lane makes the **action encoding v6** change `cross-lane` in its task T85b: one entry
  per Shipyard the viewer may use, by its anchor's tile index, masked by `legal_commands`. The
  observation gains the owners, the weekly objects' visited marks, the month's kind and
  `PlayerView::events_today`; no flat observation encoding exists (decision 187), so nothing of
  yours moves there. The army dialog (Leave Guards) and the new offer kind (a boat for a price)
  are typed answers already. Design: `docs/epics/E08-design.md` §8, §14, §15.

- 2026-10-27 (the adventure lane, E08 T63a, `adventure/e08-t63a`, `cross-lane` with the user's
  consent; decision 153; **for you**): **the answers are typed and your action mapping moved with
  them (encoding v5).** `h3_game::Answer` is an enum by decision kind: `Offer(Consent)`
  (`Accept`, `Decline`), `LevelUp(SkillOffer)`, `Close` (a meeting, an army dialog), `Chest`
  (`Gold`, `Experience`), `Arena` (`Attack`, `Defense`), `School` (`First`, `Second`, `Leave`),
  `University` (`Buy(slot)`, `Leave`). `src/adventure/action.rs` maps answers onto entries by role
  (`answer_entry`): 9 an offer's acceptance; 10 a declined offer, a closed meeting or army dialog,
  a School or University left; 11 and 12 the first and second of a level-up's, a chest's, the
  Arena's and a School's answers; **13 to 16 (new) a University's purchase of slot 0 to 3**
  (`BUY_BASE`, `UNIVERSITY_SLOTS`; the user chose the entries now). `decode` takes the listed
  answer of the entry's role, else the offer's or level-up's answer or the purchase, which the game
  rejects; the masks come from `legal_commands` as before, so every decision has a legal entry.
  The new decisions' views (`DecisionView::Choice`, `DecisionView::University { visit, slots }`)
  are in the observation; whether your encoding reads them is yours (this replaces T55b's notice
  of 2026-10-26). The rollout's legal-command order keeps the old games' draws: the twelve golden
  replays recorded the same commands. **A-23 withdrawn** (E08 T58: `legal_moves` never reads events). Design:
  `docs/epics/E08-design.md` §14, §16; ADR-0017 points 6, 8.

- 2026-11-07 (the adventure lane, E08 T102, `shared/e08-t102`, `cross-lane`; for your
  information, nothing to do): core ruleset hash v52 (the hero effect kind
  `whirlpool_protection`; pack format v51). `python/records/bots-report-v1.json` and
  `bots-neutral-v1.json` regenerated: only `engine.core` moved (`e5ac723212bdce02`); the run
  records keep the hash they ran with. Nothing reaches the battle's observation or your encodings;
  increment 11's action encoding v8 (`Revisit`) comes `cross-lane` with T105b.

**Moved 2026-11-02** (E25 T13's session; verbatim, folded into E25 T14 to T16, AI-Q14):

- 2026-11-02 (the battle lane, E26 T5; **for you: the fair system actor exists**):
  `h3_battle_ai::choose_fair(state, ruleset, side, rng)` (ADR-0027 point 4 as amended, BAT-AI-025)
  is the original's computer on its side's world (`BattleState::determinized` without a guess):
  it reads nothing its side may not know (E26 T3's properties), so it may train agents and be
  imitated (E25 decisions 2 and 3, ADR-0026 point 8). The user wants it the default everywhere
  (AI-Q10): `h3-sim`'s `Policy::System`, the adventure env's neutral seat, `h3-ffi`'s batch and
  `h3 ai eval` switch to it, the all-seeing `choose` kept as an option (E25's target stays the
  all-seeing one, decision 1). It equals `choose` only where the other side has no hero and no
  hidden obstacle, so the neutral battles (the player's hero against the System seat) move:
  records naming the opponent by `POLICY_VERSION` (19, unchanged) need its sight too, and
  `benches/ai/batch-system-neutral-v1.toml` moves with the switch. Its cost: +0.8 % Ir per
  decision; its strength: 0.500 against the all-seeing one on random armies with heroes
  (`docs/epics/E26-log.md` T4, `h3 bench-computer --duel 1`).

**Moved 2026-10-29** (E25 T4b's session; verbatim, informational):

- 2026-10-29 (the adventure lane, E08 T70, `shared/e08-t70`, `cross-lane`; for your information,
  nothing to do): core ruleset hash v50 (three hero-effect kinds the adventure reads; no battle
  rule moved): `bots-report-v1.json` and `bots-neutral-v1.json` regenerated in that pull request
  (only `engine.core`, now `ba830fc8f504b846`); the run records keep the hash they ran on.
  ADR-0017 point 8 now holds increment 8's observation (the note below, decision 172).

**Moved at E06's audit** (T9a, 2026-10-27; verbatim, the inbox's other entries sorted by
destination in `QUEUE.md`): done or informational. T58's withdrawal is folded into T55b's entry,
which stays; the battle lane's turret note's open point (`inspect`) went to "For E25"; the
baselines' stronger bot is the system actor in the ladder (E06 decision 12), AI-Q7 closed at T6e.

- 2026-10-27 (the adventure lane, E08 T58, `adventure/e08-t58`; **for you**, correcting the
  T55b entry below): **A-23 is withdrawn.** Batch E7's row E7-23 showed the original's path
  crossing a hidden event, and the re-read found an event's tile no stop for its pathfinder. So
  `legal_moves` never reads events in any profile, and your tile masks reveal nothing of them;
  a step into a firing event ends the move there (the move's outcome). Survey
  `docs/rules/surveys/E08-rewards.md` §15; design §12.

- 2026-10-26 (the adventure lane, E08 T52, `adventure/e08-t52`; **for you**, the entry below):
  **the env plays on through a meeting and an army dialog** in the adventure lane's own test
  (`h3-cli`'s `adventure::tests::the_env_plays_on_through_a_meeting_and_an_army_dialog`: your
  `random_rollout` plays every seat to the day limit after either opened, its first action the
  listed `Decline`). A map for your own test: `fixtures/maps/e08-army-12.h3m` (new), where red's
  first hero (slot 0, tile (3, 5)) meets its mate by one step east and is offered six goblins'
  join without room by one step west (`Action::accept()` then opens the army dialog). The
  adventure lane changed nothing of yours; the management commands still reach agents only
  through `h3_game::legal_management` (the env's encoding has no entry for them).

- 2026-10-26 (the adventure lane, E08 T51b, `adventure/e08-t51b`; **for you**, ADR-0017
  point 8, `E08-design.md` §12): **a meeting and an army dialog are decisions now.** A step
  toward an own hero opens a meeting (`GameState::meeting`), an accepted join without room the
  army dialog (`GameState::army_dialog`; the offer to join is now made whatever room the army
  has); while either is open `legal_commands` lists `Decline` alone (your entry 10, so your masks
  allow it with no change and the rollout never stalls), `default_answer` is `Decline`, no move is
  legal, and the management commands (`legal_management`, no entry of yours) name the two heroes
  or the hero and the group. `GameState::decision` stays the offer's alone: code that declines
  "an open decision" by `decision().is_some()` should also test `meeting()` and `army_dialog()`
  (the adventure lane did so in `h3-cli`'s bench `seek`). New `GameEvent`s (`MeetingOpened`,
  `ArmyDialogOpened`, `DecisionClosed`, `GroupLost`) and `DecisionView::{Meeting, ArmyDialog}`;
  game state hash v13. Your test of the env with a meeting open is T52's (ask: "the env plays on
  through meetings and army dialogs", exit criterion 6).

- 2026-10-24 (the battle lane, `battle/inbox-leftovers`; **for you**, your E06 T6a request):
  **a commanded turret's shot is previewed as it is made** (BAT-DMG-011, BAT-SIE-018):
  `h3_battle::preview` gives its creature's least and greatest damage times its count through the
  target's protections alone (no attack, defense, hero's bonus or penalties), tested against the
  shot's own range. Your measures may count a turret's shots again; the Greedy bot's choices at a
  defended siege with Artillery can change, so regenerate the bot reports when convenient. Also:
  a side without a hero brings no war machines (BAT-WAR-001, the original's 0x463600); `h3-sim`'s
  encounters give machines only with a hero, so nothing of yours moves.
  **The bots' tables: current** (the battle lane regenerated them since, 5b4464f; E06 T6b
  reproduced both byte for byte, 2026-10-26). Open: `inspect` may count a turret's shots
  again (it leaves them out of the strikes).

- 2026-10-23 (the battle lane, E23 T6's last part, `battle/e23-t6`, `cross-lane` with the user's
  consent; **for you**): the replay format is **v30** (`h3_sim::REPLAY_FORMAT_VERSION`: the setup
  names each side's `RetreatFacts` and `attacker_ground`, ADR-0027 point 14; the CLI's file writes
  `[setup.attacker_retreat]`, `[setup.defender_retreat]` and `attacker_ground`, each omitted at
  its default); please take the number into your HANDOFF's versions (it says v29; done, T7c). The battle keeps
  both as hashed state (still v53, not observed). `h3_battle_ai::POLICY_VERSION` is 18: a hero's
  side may now retreat (BAT-AI-024, the original's retreat test; never on Easy, on Normal half of
  its draws; a hero's cast in retreat takes its best damage spell), but only with the facts set: the
  default facts (`RetreatFacts::default()`, no Tavern) never retreat, so the batch's `System` seats
  and the encounters play on as before unless they fill them; the Normal draw moves the policy's
  stream at every hero cast of a side with a hero.

- 2026-10-23 (the adventure lane, E08 T45, `shared/e08-t45`, `cross-lane` with the user's
  consent; **for you**): **the adventure env is yours** (the user at ADV-Q24 and ADV-Q25, E08
  decisions 99 and 103; ADR-0017 point 8): `crates/h3-sim/src/adventure/` (`AdventureEnv`, the
  action encoding v4 and its masks, the rollout, `tests.rs` and `tests/`) moved to you in
  `lanes.toml`, with `ACTION_ENCODING_VERSION` (`docs/08-work-process.md`'s versions table); the
  adventure lane keeps `replay.rs` (the replay model of game commands, `REPLAY_FORMAT_VERSION`),
  `h3-cli`'s `src/adventure/`, the golden replays and `benches/adventure/`. The adventure lane's
  increment 6 (army and hero management) adds no entry to the encoding: its management commands
  reach agents through `h3_game::legal_commands` only. **One check is due by the adventure lane's
  T52** (round 5; `docs/epics/E08-design.md` §12): once T51 opens a meeting or an army dialog as a
  pending decision (each blocks its owner's `EndTurn`, as an offer does), the masks must allow
  `Decline` while one is open, so the rollout and the replays' recorder close it and play on.
  `legal_mask` builds the answers from `legal_commands`, which will list `Decline` there, so this
  may need only a test; the adventure lane tells this inbox when T51 lands. The core ruleset hash moved to
  v48 in the same pull request (two hero-effect kinds the adventure reads): `bots-report-v1.json`
  regenerated (`h3 ai eval --set report-v1 --json`).

- 2026-10-22 (the battle lane, E23 T4c, `battle/e23-t4c`; **for you: the neutral side's policy is complete**, E23 decision 1 and exit criterion 5): `h3_battle_ai::choose(&BattleState, &BattleRuleset, BattleSide, &mut Rng) -> Command` now plays a side without a hero as the original's computer does: shots, melee attacks, moves, waits and defends, and the creature casts (the raise, the Faerie Dragon, the Ogre Mage, the Master Genie). It reads the whole state, draws only from the stream you give it, and validates its choice (a refused one becomes Defend; none is known). `POLICY_VERSION` is 9 (name it in a run record's engine identity). `Policy::System` and the neutral seat can call it now; A12's weights for the neutral share are yours (`E05-log.md` §4.4). A side with a hero still casts nothing and never retreats (BAT-STUB-5, E23 T5 and T6). Cost: within ADR-0027 point 11's budget (≤ 1 ms for the slowest decision; `benches/battle/computer-decisions.toml`).

- **Baselines and AI-Q7:** Greedy value beats Aggressor only 0.519 on the held-out episodes: the
  preview of its own kills buys little without spells or a plan; a stronger baseline (casts, a
  one-ply look at the opponent's reply) is E06's, and AI-Q7 (whether the agents get the preview)
  moved there (T7c; the user, 2026-10-19); AI-Q7 closed at E06 T6e (not kept, off by default).

- 2026-10-27 (the adventure lane, E08 T61b, `adventure/e08-t61b`, `cross-lane` with the user's
  consent; informational, nothing to act on unless a literal of yours is new): `GameSetup` gained
  `banned_spells` and `banned_artifacts` (GAM-SET-003, map import v13); your one full literal,
  `crates/h3-cli/src/ai/census.rs`'s, got `banned_spells: Vec::new()` and
  `banned_artifacts: Vec::new()`. The adventure state hash is v14
  (the build's draws on increment 7's objects, `MapObject::resolved`, and the visits' block,
  `AdventureState::visits`), so a saved state hash of yours moves; no env encoding changed. The
  shipped maps that import whole are 8 now (`Myth and Legend`, `Pandora's Box `, `Unholy Quest`
  join the 5), should a census of yours list them.
- 2026-10-27 (the adventure lane, E08 T61a, `adventure/e08-t61a`; for the next census, `h3 ai
  census`): `ObjectSetup::guards` is no longer a pile's only. Since map import v12 a placed or
  random artifact, a Spell Scroll, a Pandora's Box and an event carry the guards of their message
  records too, so `census.rs`'s `objects()` counts every guarded object as a guarded pile; filter
  by the type's kind (`ObjectKind::Pickup`) to keep `guarded_piles` a pile's count. The shipped
  `census-v1.toml` is unaffected until a re-run. Increment 7's 31 classes are typed now
  (`ObjectKind::Chest`, `Artifact`, …); the census's `_ => {}` arm ignores them.

- 2026-10-27 (this lane, E06 T6f and T8b; for the next `shared/` change):
  `docs/07-simulation-and-ai.md` (shared) should name observation v22 (the turn order block
  after v21's layout, `[network] order`) and C ABI v34's worlds (`h3_batch_determinize`,
  `h3_env_reseed`, a search agent's under ADR-0025 point 12a) under "The batch" and
  "Information"; ADR-0025 point 12a's text with the draft's "As built" (AI-STUB-1).
  Done 2026-10-27 in `shared/e06-search-docs` (E06 increment 7's checkpoint).

- 2026-10-26 (this lane, E06 T8a; for the next `shared/` change): **ADR-0025 point 12a** from
  the draft the user accepted (`docs/lanes/ai/adr-drafts/0025-amendment-search.md`: a search
  agent's worlds), then the draft deleted; T8b builds on it either way.
  Done 2026-10-27 in `shared/e06-search-docs` (E06 increment 7's checkpoint).

- 2026-10-23 (this lane, E06 T5; for the next `shared/` change): `docs/07-simulation-and-ai.md`
  (shared) should name the batch's optional kill preview (C ABI v33: the acting side's previewed
  kills of each legal attack and shot entry, the engine's BAT-DMG-011 preview, what the original
  shows a player) under "The batch" and "Information".
  Done 2026-10-27 in `shared/e06-search-docs` (E06 increment 7's checkpoint).

- 2026-10-27 (the adventure lane, E08 T60a, `adventure/e08-t60a`, `cross-lane` with the user's
  consent; for your information, nothing to do): **`HeroDetails` gained `bonuses`**
  (`h3_heroes::BattleBonuses`, HER-ADV-008: morale and luck until the hero's next battle's end, and
  once-marks). `h3-sim`'s encounter (`encounter/hero.rs`) got `bonuses: Default::default()`; a new
  literal needs it too. Game state hash v15 (the bonuses in a hero's details): the twelve adventure
  replays re-recorded, their commands unchanged. `HeroChange` gained `GainPrimary`, `RaiseSkill`,
  `Bonus` and `ClearBonuses`: a `GameEvent::HeroChanged` may carry them from T62 and T63.

- 2026-10-27 (the adventure lane, E08 T59, `shared/e08-t59`, `cross-lane`; for your information,
  nothing to do): core ruleset hash v49 (the mana ceiling, two adventure flags; no battle rule
  moved): `bots-report-v1.json` and `bots-neutral-v1.json` regenerated in that pull request
  (`h3 ai eval --set report-v1|neutral-v1 --json`); the run records keep the hash they ran on.
  ADR-0017 point 8 now says the env's mapping onto the answers typed by decision (E08 T63,
  `cross-lane`) and that a University's purchase head is your call.

- 2026-10-23 (the battle lane, E23 T7, `battle/e23-t7-rest` on `shared/e23-t7-human` #436, both
  `cross-lane` with the user's consent; **for you**): **`POLICY_VERSION` 19** (the computer's
  neighbour table without the side columns, batch 4b H1; slip 33 under BAT-QUIRK-25) and two
  rules: BAT-WAR-003's automatic tent heals the most hurt stack (no draw any more), and the new
  fix-optional **BAT-QUIRK-27** (`quirk.battle.computer_morale_let_off`, registry position 33, on
  in `faithful`): a frozen stack of a side whose `BattleSetup.human` is false escapes one freeze in
  four (BAT-MOR-004; ADR-0023 point 7 widened). Your batch plays both sides as human players'
  (AI-Q3), so a `System` neutral side in training gets no let-off: set that side's `human` false if
  the original's handicap is wanted (a question for E06). Both bot reports regenerated in the two
  pull requests (#436: only `engine.core`; the battle PR: version 19; the system actor beats Greedy
  0.655, Aggressor 0.681, attacks best on the neutral set, value +0.285). **E23's exit criterion 4
  wants a gated batch workload with `System` seats** (`benches/ai/`; `h3 ai bench` has no `System`
  seat yet): yours to add when it suits; the computer's own cost is `h3 bench-computer` (now with
  `--heroes 1`: the slowest decision 3.0 to 4.1 ms, the 5 ms budget). **The workload: done**
  (E06 T6a's pull request, `benches/ai/batch-system-neutral-v1.toml`); the let-off for a
  `System` side in training is open (put to the user at T6a's checkpoint). **Answered 2026-10-26** (the user, E06 increment 6's refinement): every side stays human, the system actor's too (ADR-0025 point 6; E06 design §12).

- 2026-10-24 (the battle lane, CLT-Q4/Q6, `shared/clt-q4-q6-seam` and `battle/clt-q4-q6-carry`,
  both `cross-lane` with the user's consent; for your information, done in your paths): **replay
  format v31** (`h3_sim::REPLAY_FORMAT_VERSION`: the setup names the battlefield picture's
  variant, each side's player colour and a hero's sex, for viewers; the CLI's file writes
  `background`, `attacker_colour`, `defender_colour` and a hero's `sex`, each omitted when not
  known); your HANDOFF's versions say so. `h3_battle::Observation` gained `background` and
  `colours`, `HeroView` `sex` (your observation test's literal: `sex: None`): read by no rule, so
  the observation encoding stays v21.

- 2026-10-24 (the battle lane, `battle/e04b-batch-2g` on `shared/batch-2g-quirks`, both
  `cross-lane` with the user's consent; for your information): **batch 2g's rules.** In the wait
  phase every stack not done is ordered alike, slower first, and none may Wait (`legal_commands`
  lists no Wait there: your masks follow it); a freeze no longer counts as its side's action in
  the speed tie-break; a hypnotized stack's morale and luck are its controller's; the surrender
  price leaves Basic Resurrection's temporary creatures out; three fix-optional quirks on in
  `faithful` (flags 34 to 36: a breath never reaches a side column, a retaliation spent on a
  striker the Fire Shield killed, a raise finding a two-hex corpse by its rear hex). The shared
  pull request regenerated your two bot reports (their hash lines).

- 2026-10-24 (the adventure lane, E08 T51a, `adventure/e08-t51a`, `cross-lane` with the user's
  consent; for your information, nothing to do now): **`GameCommand::Manage`** (GAM-MAN-001: a
  player's army, formation, flag and artifact commands on its heroes, in its turn). In your
  paths, one line: `action.rs`' `tileless_entry` maps it to no entry, beside `Adventure` and
  `Battle` (decision 99: the encoding's growth is yours). **`legal_commands` does not list the
  management commands** (ADR-0017 point 6 amended, E08 decision 117: listed per hero by
  `h3_game::legal_management`, a split's counts by `h3_game::split_range`), so the masks, the
  random rollout, the replays' commands and the benchmarks stay as they were. T51b opens the
  meeting and the army dialog as decisions: `legal_commands` then gives `Decline` alone while one
  is open (the masks' `Decline`, T45's note). Also: the adventure replay format v6 (the
  management commands' text; the ten replays' headers only).

- 2026-10-24 (the adventure lane, E08 T50, `adventure/e08-t50`; for your information, nothing to
  do now): **a move toward an own hero is legal now** (GAM-MET-001): the step meets it from the
  tile before at the step's price and ends the move, so the reachable-tiles query, `legal_moves`
  and the env's masks list an own hero's tile as a destination, as another player's (a battle).
  The game opens nothing until T51 (`Decision::Meeting`, where the masks need `Decline`: T45's
  note). Also **adventure state hash v11** (each hero's tactics flag) and **adventure ruleset part
  v11** (`max_stack_count`, a stack's most creatures: 1 000 000 in the base pack): the ten
  adventure replays re-recorded with their options, their commands unchanged; `h3-sim`'s tests
  pass unchanged.

- 2026-10-24 (the adventure lane, E08 T49a, `adventure/e08-t49a`, `cross-lane` with the user's
  consent; for your information, done in your paths): **`HeroDetails.worn` is by position**
  (`Vec<Option<ArtifactInstance>>`, one entry per position of `h3_heroes::positions`; ADR-0013
  point 1): `h3-sim`'s encounter hero starts from `wearing(core, &[])` (every position empty)
  before its `AddArtifact`s, which wear each at its first position as before. **Game state hash
  v12** and **map import v9**: the fixture maps `e08-duel-36` and `e08-xl-144` were regenerated
  (a hero's Spell Book on the map's book entry) and the ten adventure replays re-recorded, their
  commands unchanged; the env's tests pass on them. `HeroChange::PlaceArtifact` is new (a move's
  target, T49b); a battle never tells one.

- 2026-10-23 (the battle lane, E23 T6, `battle/e23-t6`, `cross-lane` with the user's consent; for
  your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 17 (16: a commanded Catapult
  aims as the original's computer with Ballistics, BAT-AI-021; 17: a commanded First Aid Tent heals
  the stack that lost the most, BAT-AI-022, and a computer side plays its tactics phase, BAT-AI-023:
  its shooters and walkers place themselves and it ends the phase after a round without a
  placement or after three, where it ended the phase at once). `h3_battle::BATTLE_STATE_HASH_VERSION`
  is 53 (`TacticsRounds`, the phase's rounds the computer counts: public, not observed, no rule
  reads it: no observation, encoding or replay-format change). Name both in a run record's engine
  identity.

- 2026-10-23 (the battle lane, E23 T5b2b, `battle/e23-t5b2b`, `cross-lane` with the user's consent;
  for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 15: in a computer hero's
  Teleport value every stack's first turn asks its creature cast entry (a Faerie Dragon's spell
  from its last activation; with BAT-QUIRK-25 an Archangel's raise test at the active stack's hit
  points), so the hero may teleport another stack or none. A side without a hero is unchanged. `h3_battle::BATTLE_STATE_HASH_VERSION` is 52 (each stack's last drawn spell is
  state, hidden: no observation, encoding or replay-format change; `h3-sim`'s replay header names
  the version). Name both in a run record's engine identity.

- 2026-10-22 (the adventure lane, E08 T41's shared part, `shared/e08-t41`, `cross-lane` with the
  user's consent; for your information, nothing to do): `python/records/bots-report-v1.json`
  regenerated (`h3 ai eval --set report-v1 --json`): flag 30 retired moved `engine.core`
  (`de583eb06ef4dd73`), and `engine.adventure` catches up with T40's adventure part v10
  (`483fb763b1a0ebbf`; #399 left it at v9's). Every rate as before.

- 2026-10-22 (the battle lane, E23 T5b2a, `battle/e23-t5b2a`; for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 14: a computer side's hero now also casts Teleport (the original's value, BAT-AI-020; it still never retreats). A side without a hero is unchanged; a hero's decision stays within the 5 ms budget (the slowest 3.5 to 4.3 ms with every spell in the book). Name it in a run record's engine identity; the function's signature is unchanged.

- 2026-10-22 (the battle lane, E23 T5b1, `battle/e23-t5b1`; for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 13: a computer side's hero now also casts Resurrection, Animate Dead, Sacrifice and Earthquake (the original's values, BAT-AI-019; not yet Teleport, nor retreats). A side without a hero is unchanged; a hero's decision stays within the 5 ms budget. Name it in a run record's engine identity; the function's signature is unchanged.

- 2026-10-22 (the battle lane, E23 T5a, `battle/e23-t5a`; for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 12: a computer side's hero now casts spells (the original's choice, BAT-AI-017, BAT-AI-018; not yet the raises, Sacrifice, Earthquake, Teleport, nor retreats). A side without a hero is unchanged. A decision with a hero's cast takes up to 5 ms (the user's budget; mean 0.43 ms with every spell in the book). Name it in a run record's engine identity; the function's signature is unchanged.

- 2026-10-22 (the battle lane, E23 slip 25, `battle/e23-slip25`; for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 11: in `strict-fixed` (BAT-QUIRK-25 off) the computer's Ice, Magma, Storm and Energy Elementals cast their protection when it beats their attack or shot; `faithful` choices are unchanged. Name it in a run record's engine identity; the function's signature is unchanged.

- 2026-10-22 (the adventure lane, E08 T36b, `adventure/e08-t36b`, `cross-lane` with the user's
  consent; for your information, nothing to do): `h3_map::writer::Map` gained `banned_skills`;
  the census map in `crates/h3-cli/src/ai/tests.rs` says none (one line).

- 2026-10-22 (the battle lane, E23 T4d, `battle/e23-t4d`; for your information, nothing to do): `h3_battle_ai::POLICY_VERSION` is 10: the Master Genie values Cure and Anti-Magic as the original does (a removal's copy, slip 24 under BAT-QUIRK-25; the copy's turns and Hypnotize's map for a shooter in both profiles). Name it in a run record's engine identity; the function's signature is unchanged.

- 2026-10-22 (the adventure lane, E08 T35b, `shared/e08-t35b`, `cross-lane` with the user's consent,
  E08 decision 79; for your information, nothing to do): `python/records/bots-report-v1.json`
  regenerated (`h3 ai eval --set report-v1 --json`) for the core ruleset hash v47 (six adventure
  hero-effect kinds and three adventure flags; nothing the battle reads). Besides `engine.core`,
  two pairs' rewards and two values moved in the fourth decimal (wins unchanged): the battle lane's
  creature-cast change below, not T35b (a regeneration on `master` 25c01bd gives the same table
  but for `engine.core`).

- 2026-10-21 (the battle lane, `battle/creature-cast-mass-target`, `cross-lane` with the user's consent; for your information, nothing to do): `h3_battle::creature_cast_targets` now lists `CastTarget::None` first when a creature's cast takes no target: on Magic Plains the Ogre Mage casts Bloodlust at Expert, its mass version, which `apply` accepts only as `CreatureCast { target: CastTarget::None }` (BAT-MAG-048, BAT-TER-005). `h3-sim`'s action mask (`action.rs`, `rollout.rs`) reads the listing, so it now offers that cast (target index 0) without a change of yours; such a cast lists no stack. The computer's policy cast it already (BAT-AI-014).

- 2026-10-21 (the adventure lane, E08 T32a, `adventure/e08-t32a`, `cross-lane` with the user's
  consent, E08 decision 67; for your information, nothing to do): `h3_map::writer::Map` gained
  `level_limit` (the scenario's, 0 none) and `MapObject::Plain` (a Cartographer), so the test map
  in `crates/h3-cli/src/ai/tests.rs` sets `level_limit: 0`; nothing it counts moves.

- 2026-10-21 (the adventure lane, E08 T29, `adventure/e08-t29`, `cross-lane` with the user's
  consent, E08 decision 63; for your information, nothing to do): `h3_game::GameSetup` gained
  `level_limit` and `banned_skills` (the scenario's), so `crates/h3-cli/src/ai/census.rs` sets
  both to none (`0`, `Vec::new()`) where it builds its one-player setup; nothing it counts moves.
  The adventure part's hash moved (v9: the terrains' costs by Pathfinding level), so
  `python/records/bots-report-v1.json` was regenerated in that pull request (`h3 ai eval --set
  report-v1`): only `engine.adventure` moved (`5db17335c993551f`), every rate as before. The game
  state hash (v10) and the map import (v8) moved too; the core and battle hashes did not.

- 2026-10-21 (the battle lane, E23 T2b, `shared/e23-t2b`, `cross-lane` with the user's consent;
  for your information, nothing to do): BAT-QUIRK-25 (`quirk.battle.original_ai_slips`, registry
  position 29) is on in the faithful profiles, so the faithful core ruleset hashes moved
  (`base:faithful` `0xe6839bfb42ebe118`, `synthetic:faithful` `0x203012933e60e190`; strict-fixed
  unchanged) and `python/records/bots-report-v1.json` was regenerated (`h3 ai eval --set
  report-v1`): only `engine.core` moved, every rate is the same (the flag changes only the
  original's battle AI's estimates, which no bot plays). `h3_battle_ai::POLICY_VERSION` is 2 (the
  Magogs' and Liches' area value, the Cyclops's wall shot); the function is yours at E23 T4.

- 2026-10-20 (the adventure lane, E08 T27, `adventure/e08-t27`, `cross-lane` with the user's
  consent, E08 decision 62; for your information, nothing to do): `h3_heroes::HeroDetails` gained
  `offered` (the levels of the last Wisdom and school offers) and its validation refuses a level
  above the experience's level (HER-EXP-002), so the encounter sampler's heroes now carry their
  level's experience (`crates/h3-sim/src/encounter/hero.rs`: `experience_for`; the module comment
  names `h3_heroes::draw_level_up`, which the sampler's approximation does not use). The battle
  reads no experience: every encounter plays as before and the bots' engine identity (the
  ruleset hashes) did not move. The adventure env's replays moved with game state hash v9.

- 2026-10-20 (the adventure lane, E08 T26b, `shared/e08-t26b`, `cross-lane` with the user's
  consent; for your information, nothing to do): the core ruleset hash moved (v46: the hero
  parameters' level data, the classes' offer intervals, two quirk flags), so
  `python/records/bots-report-v1.json` was regenerated in that pull request (`h3 ai eval --set
  report-v1`, `python/records/README.md`): only `engine.core` moved (`6384653ed1e4c038`), every
  rate is the same. A run record made before it names the old core hash.

**For E06** (training at scale, evaluation, search; the epic's T2 to T5 take them up):

## E31 increment 2 (closed 2026-12-01)

- **E31 increment 2** (refined 2026-11-25, AI-Q32; the epic file's "Increment 2's tasks", its
  record `E31-log.md` T2): the `shared/` pull request #1163 merged first (the module's paths,
  `SignedX87`, ADR-0030). Then, one session each, the leaves first: T2a the frame (done
  2026-11-25), T2b the simulated combat's sides and melee (done 2026-11-25), T2c the casts,
  Necromancy and the fight estimate (done 2026-11-25; the simulated combat now
  `h3_battle::estimate`, AI-Q34), T2d the start's values (done 2026-11-26, not cut, AI-Q35),
  T2e the spells' and skills' values (done 2026-11-26, not cut, AI-Q36; the spell values in
  `h3_battle::estimate`'s `caster.rs`), T2f the artifacts (done 2026-11-26, not cut, AI-Q37; the
  equipped value moved to increment 3), T2g the army and town values (done 2026-11-27, not cut,
  AI-Q38), T2h the object value (done 2026-11-27, not cut, AI-Q39; `tile_index` public,
  AI-Q40), T2i0 the computer's search (inserted and done 2026-11-27, whole, AI-Q41:
  `h3_adventure::search`, `cross-lane`), T2i the planning (done 2026-11-28, whole,
  AI-Q41; `SearchStart::open`, `cross-lane`, AI-Q42), T2j the walk with the exit's property
  tests and the gated benchmark (done 2026-11-30, whole, AI-Q43), **T2k** trace T-A's harness and
  days 1 to 3 (next). Each with its
  `CPU-` ids, tests, coverage 100 %, stubs by epic.
  - **T2k — trace T-A** (next; `E31-design.md` §1, the epic file's table; exit criterion (2):
    every walk of days 1 to 3 equal). What T2j leaves it: heroes walk (`computer::walk`, CPU-WLK-001
    to -011); where the engine cannot do the original's move (`AI-STUB-24`: a stretch onto a tile
    not explored is taken as a step the hero cannot pay; a flyer meets a guard at each move's end,
    the original only at its walk's last step) and where the Door costs the human's points
    (`AI-STUB-25`), a trace diff is that stub's, not a slip. The policy's own writes of a hero's points are the turn's overlay (CPU-WLK-011): the
    original's hero shows one point less after each visit than the engine's state. The release
    `original_data` run of `h3-sim` now takes about 19 minutes (about 4 before T2j).

At E31 T3c (2026-12-02), done (the build choice keys on the ids):

- 2026-12-01 (the town lane, E09 T66, `town/e09-t66`, `cross-lane` with the user's consent, E09
  decisions 256 and 257; **yours: E31 T3c's first step is done**): the user folded AI-Q46's
  building ids into T66. `h3_towns::BuildingDef`/`Building::original_id: Option<u8>` (the
  executable's id, 0 to 43, unique in its record, hashed after the slot) and
  `TownRecord::building_by_original_id`; `h3-pack-towns`' `original_id`; `h3-harvest` writes it
  for every building of the three original packs (each record's ids unique, the dwellings 30 to
  43 by level: `h3-pack-towns`' `the_original_hero_buildings`), the synthetic pack's 23 by hand.
  The town part v11 (also increment 7's eight roles), the goldens' town hash 0x6aa94436113460aa.
  Your `computer/` tests' `BuildingDef` literals got `original_id: None`. AI-STUB-26 can lift
  when T3c keys the demand on it (your survey's correction, the Grail's building 26).

- 2026-12-09 (the town lane, E09 T82a and T82b, `town/e09-t82`, `cross-lane` with the user's
  consent, E09 decision 307; **changed in your crate, for your review; the note you asked for when
  T82 merges**): T80 to T82 are in (the Grail's place, the puzzle, the dig), so `AI-STUB-15`'s
  Grail target can be ported on them. `h3_game::legal_commands` lists a hero's `Dig` (TWN-DIG-001)
  after the revisits for each hero with all its day's points on a diggable tile. `h3-sim`'s action
  encoding **v30**: its eight entries `DIG_BASE` (217) + the hero slot, appended after the Castle
  Gate's (`ENTRY_COUNT` 225, no entry moved), tile 0 alone as a revisit's (`Action::dig`,
  `dig_entry`). `adventure::rollout::choose` draws the listed digs (T82a left them out), and a dig
  ends its hero's day, so every random game changed course: 27 adventure workloads re-baselined
  (random play -4 to -13 %), seeds moved in `h3-sim`'s tests (the town map's siege 29, the
  flyers' five games, the attack's 2 000 draws), `h3-cli`'s rewards fork game and
  `fork-rewards-36` on seed 3, `h3-protocol`'s XL bounds game on seed 39; both bot reports
  regenerate unchanged. The replay format is v39 (`REPLAY_FORMAT_VERSION`, the hiring test's pin).

- 2026-12-08 (the town lane, E09 T81b1 and T81b2, `town/e09-t81`, `cross-lane` with the user's
  consent, E09 decisions 305 and 306; **changed in your crate, for your review; one item for
  `AI-STUB-15`**): (1) `h3_game::GameObservation::obelisks` (`ObeliskCount { visited, numbered }`,
  TWN-VEW-007: the observer's team's marks of the map's numbered Obelisks) in every observation;
  (2) `AdventureEnv::puzzle(player)` (`h3-sim`'s `adventure/env.rs`) builds `h3_game::puzzle` on
  request and keeps nothing (about 24 400 Ir: ask again when the count moves). The projection
  never holds the view's place on the map (decision 284); `h3_game::puzzle_origin` is the
  server's alone and the env must not read it. (3) For `AI-STUB-15`: the puzzle's arithmetic is
  `h3_towns`' (`PuzzleParams::uncovered`, `ranks`, `origin`, `shown`; `Puzzle::pieces`) and the
  player's projection `h3_game::puzzle`; the line you asked for comes when T82 (the dig) merges.

- 2026-12-08 (the town lane, E09 T80, `town/e09-t80`, `cross-lane` with the user's consent, E09
  decision 303; **for your Grail target, AI-STUB-15; nothing to build**): the Obelisks and the
  Grail's place are in the engine. The static map numbers the Obelisks (TWN-OBL-001:
  `StaticMap::obelisks`, `obelisk_count`, `obelisk_number`); a player's team's marks are
  `AdventureState::obelisks_visited` and `has_obelisk`; a visit tells the team
  `ObeliskVisited { hero, object_type, anchor, first }`, and a hero on an Obelisk now lists a
  `Revisit` (a repeat). The Grail's place is drawn at the new game after every other setup draw
  (TWN-GRL-001: `StaticMap::grail`, the tile; `AdventureState::grail_buried`, until T82's dig):
  the engine's alone, never in a view or the observation (decision 284), so a port of the
  computer's `puzzle_map_compute` that reads the true place reads it there. The adventure state
  hash v33 (your replays: hash lines only). The dig follows at T82, with the note you asked for.

- 2026-12-16 (E31 T6g, the session that closed increment 6; AI-Q93), the queue's entry as it stood:

- **E31 increment 6** (the fair variant; refined 2026-12-10, AI-Q77: the epic file's
  "Increment 6", the record `E31-log.md` T6a, T6b), one session each, in this order: T6a done
  (#1634: AI-STUB-40, -36); T6b done (#1639: AI-STUB-19, -34); T6c cut by layer (AI-Q78): T6c1
  done (the search's Castle Gate and Town Portal, `cross-lane`, the asks by default none);
  T6c2 cut by feature (AI-Q79): T6c2a done (the Castle Gate: the answers, the threat fold's built
  gates, the walk's purchases and jump, `POLICY_VERSION` 28); T6c2b done (AI-Q80: Town Portal by
  the engine's cast, the answer narrowed, AI-STUB-22 lifted, AI-STUB-43 and the town lane's
  inbox; AI-Q81: the inbox's war machine, §5.5 #89 fixed; `POLICY_VERSION` 29); T6d done (AI-Q82:
  the world's design, `E31-design.md` §5; built by the ai lane `cross-lane`, plain guesses first,
  the towns up to the highest seen id; ADR-0030 point 14 amended, #1669); T6e cut in four (the
  epic's table): T6e1 done (AI-Q83: whole; `AdventureState::world`, `h3_adventure`'s
  `state/world.rs`, the objects' contents the game's until T6e2; the adventure lane told), T6e2
  done (AI-Q84: whole; `state/world/contents.rs`, `WorldShown` the caller's, survey §5.2 rows 41 to
  45 new, row 27 to T6e4; the adventure and town lanes told), T6e3 done (AI-Q85: whole;
  `h3_towns`' `Towns::world` and `TownShown`, the towns' arms of the adventure part; the town and
  adventure lanes told), T6e4 cut in two (AI-Q86): T6e4a done (#1693; the assembly: `GameState::world`, `h3_game`'s
  `state/world.rs`; the parts given the game's observation, `WorldShown::army` new; the game's
  fields replaced, `HeroPool::world`; the properties; the adventure and town lanes told), T6e4b
  cut in two (AI-Q87): T6e4b1 done (#1698; another hero's points, row 31; the kinds, row 46; the open
  question, row 27, its property gap closed; the adventure lane told), T6e4b2 done (AI-Q88: whole;
  the Grail, rows 4 and 19, with its pairs; the Obelisks the world does not keep counted; the
  cost of the whole world measured, `h3 ai computer --worlds`; the adventure and town lanes told);
  T6f cut in two (AI-Q89): T6f1 done (`choose_fair`, CPU-TRN-007: the port on the world with the
  human's fog, the planner's `fog`; the world only for a player that plays; the property on a
  fixture, the played maps and random towns, every fair command applied); T6f2 done (AI-Q90:
  whole, `cross-lane`; `h3_game::computer::Variant`, one variant a host with its battle and
  neutral seats, the env, `h3 ai computer` and `sweep --variant`, the server's handed-over colours
  in the offer's `Computer` variant); **T6g next**, the close (`h3 ai sweep --variant fair`, the
  budget per map size, ADR-0030 point 13; T6e4b2 measured a
  world at 3.3 ms on XL, a mean turn past 300 ms: a fringe plane built once a world first, then the
  host's cache, `E31-design.md` §5 "The cost").

- 2026-12-16 (E31 T6g: reviewed, the world's guesses as the notes say; both sweeps ran on the merged code):

- 2026-12-16 (the adventure lane, E12 T33, `adventure/e12-t33`; **in your world's design, for
  your review; nothing to do**): Disguise on the hero quick view (ADV-INF-008). A disguised hero's
  view shows every viewer of another team (and its owner's allies under `ADV-QUIRK-83`, on in
  `faithful`, their army by slot then withheld but in their open meeting) its stacks as the
  army's most valuable type by AI value (at Expert the owner's faction's best, factionless for a
  player without one), and from Advanced every count 0 (at level 1 the first word). The facts are
  not disguised. The player's world (`state/world.rs`, ours since T6e4a): a view that shows a
  count of 0 (only Disguise at Advanced or better does) gives `WorldShown::army` none, the type's
  guess, decided from the view alone so that two games the viewer cannot tell apart still give one
  world; every other disguised view is kept as shown (the viewer is deceived as a human is). The
  world keeps no other player's day spells, so **property 1's new gap**: the stacks and army by
  slot of a hero disguised to the viewer (`tests/world.rs`' `comparable` takes them,
  `disguised_to`). Your policy reads what the view shows; if it should weigh a view showing
  counts of 0 (a sure sign of Disguise) differently, that is yours.

- 2026-12-16 (the adventure lane, E12 T32, `adventure/e12-t32`; **in your world's design, for
  your review; nothing to do**): the hero quick view (ADV-INF-007) shows every viewer another
  player's hero's creatures and their counts' words (level 1), and at level 2 (the team, or
  Visions from Advanced) the counts and the hero's facts. The player's world follows it (its rule
  that what a viewer may know changes it in the same change): `WorldShown::army` is now
  `Option<Vec<ArmyStack>>`, the army the game shows (`h3-game`'s `state/world.rs` `quick_army`: the
  team's as it stands, else the stacks packed from slot 0 at their counts or their words' least),
  the type's guess only where none is shown (survey §5.2 row 11 as built). Property 1's new gap:
  another player's hero's facts at level 2 (derived from guessed details). `h3-sim` untouched: the
  env steps with a sink that keeps nothing, so no view is built there; `observe` builds one per
  other player's hero seen. E12 T33 (Disguise) will change what the world can keep of a disguised
  hero's view.
