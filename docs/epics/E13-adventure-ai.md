# E13 — Adventure AI (hierarchical)

Status: **in progress**, increment 1 (started 2026-12-28, AI-Q105; refined in shape 2026-11-21,
AI-Q21) · Lane: **ai** · Record: `E13-log.md` · The environment's contract: ADR-0034
(`docs/adr/0034-adventure-agent-env.md`, accepted 2026-12-28, AI-Q106)

## Goal

An adventure agent that plays a whole game of the original's rules on real maps, through the
adventure env (`AdventureEnv`, `h3-sim/src/adventure/`), and beats the original's computer
player (E31). It decides at the level of goals. A deterministic executor turns each goal into the
game's legal commands. Its battles are played by a battle policy. It is legitimate: it reads only
its player's projection (`docs/06-security.md`, "Information hiding"), as the battle agent does
(ADR-0025 point 5).

## Decisions at the refinement (the user, 2026-11-21, AI-Q21)

1. **A game that ends is E10's, all of it.** E13 does not start before E10 (victory and defeat,
   teams, diplomacy, the setup beyond the import) is done. No sim-only end condition and no
   piece of E10 pulled forward for E13. Not chosen: the original's standard defeat rule pulled
   forward alone; a day limit with a score in the sim layer.
2. **The ai lane owns E13** (`lanes.toml`): the env, its encodings, the C ABI and the trainer are
   already its own. It takes E13 after E25's increment 10 and after E31. Not chosen: a new lane
   in parallel (the GPU would be shared, `h3-sim` and `python/` split); the adventure lane.
3. **The target is the original's computer player, ported first** as its own epic, **E31**, in
   the ai lane. It reads the adventure AI of `Heroes3.exe` (the computer players' turns) and
   ports it as a policy outside the game state, as E23 did for battle. Its code reading can
   start before E10 is done. Not chosen: heuristic bots and self-play alone as the target; VCMI's
   AI as the reference (both may still be ladder rungs).
4. **Faithful first, fair later** (E31). The port reads first what the original reads, which may
   be state hidden from its player: the fog of war is widely reported to be ignored, and the code
   reading confirms or refutes this. A fair variant then decides only on its player's projection,
   as E26 did for battle. *Agent's reading, as ADR-0026 point 8 amended for battle (E25 decision
   2):* the faithful one is a target and ladder opponent only and trains no agent; the fair one
   may train and becomes the game's default computer player. Confirmed at E31's refinement
   (AI-Q22, E31 decision 3).
5. **Macro-actions over a deterministic executor** (`docs/07-simulation-and-ai.md` §3). The
   policy chooses a goal, for example: go to an object, a hero or a town; build; recruit; split or
   merge armies; trade; end the hero's or the player's turn. An executor in `h3-sim` (pathing,
   sequencing, a visit's answers) carries it out as the game's legal commands, so every step is
   still validated by the game. The flat per-tile action encoding (v17 today) stays for replays,
   tools and the random agent. The macro set, its masks and the executor's design are the first
   increment's. *Amended 2026-12-28 (decision 10): the executor is E31's fair player, in
   `h3_game::computer`, not a new one in `h3-sim`.*
6. **Battles: the fair system actor in training, the battle agent at evaluation.** During
   training the fair system actor (the battle lane's, E26) plays every side of every battle,
   inside the engine's step. At evaluation the battle agent (E25's current best, `e25-structure-1`
   #2 today) plays the adventure agent's own battles, so strength is measured with the real
   battle AI. Whether to fight or flee is the adventure's question (`docs/07` §1).
7. **The reward: the game's outcome, with an annealed shaping.** The objective is winning (+1,
   −1, a draw or a cut game 0). A potential-based shaping term (for example army value, towns,
   heroes and income against the opponent's) helps early training and anneals to zero, so the
   final agent optimizes only the outcome. The potentials and the schedule are decided at E13's
   start.
8. **First scale: 1v1 on the shipped small maps.** Two players on S-size (36 × 36) shipped maps,
   the others closed, a held-out set for evaluation. More players, teams and larger maps come in
   later increments; generated maps join when there are generators: E14 (the original's random
   map generator, the rmg lane) and E30 (the custom objective-driven generator, built on
   E14). The epic is no longer titled "training on generated maps". *Amended 2026-12-28
   (decision 9): generated maps from the start, the shipped ones held out.*

## Decisions at the start (the user, 2026-12-28, AI-Q105; the measurements: `E13-log.md` T1)

9. **Training on generated maps, the shipped ones held out.** 1v1 on S maps of the original's
   generator (E14) from the start; the six shipped 1v1 S maps and a fixed set of generated ones are
   for evaluation only. Not chosen: four of the six shipped maps to train on and two held out; both
   kinds mixed in training.
10. **The policy chooses goals, E31's fair player is its hands.** The policy picks each hero's goal
    from a wide list that holds the fair player's own choice, later each town's build and hire; the
    fair player's routines carry it out and do the rest. More choices are opened later. Not chosen:
    only the fair player's own candidates re-ranked. **A new executor with everything learned enters
    the backlog as a possible follow-up epic** (E36).
11. **Hero goals end to end first.** Increment 1 brings the goals alone up to Python and an
    evaluation, increment 2 trains on them, increment 3 opens the towns' choices. Not chosen: heroes
    and towns opened together before the first training run.
12. **The target is judged at Hard**, where the two seats' resources are the nearest to level (15 000
    gold for the agent, 10 000 for the computer, the rest equal); the other four difficulties are
    reported beside it. Not chosen: the mean over all five; Impossible.

## Prerequisites (each another epic's or lane's)

- **E10** whole (the adventure lane): the game's end, the teams, the setup's choices. *Done
  2026-12-05.*
- **E31** (this lane): the faithful computer player, then the fair one. *Done 2026-12-23.* What it
  leaves here: `h3_game::computer` (`Variant`, the fair one the default) under ADR-0030, its turn's
  budget in point 13; the env's computer seats (`AdventureEnv::with_computers`) and a host with a
  variant a seat (`h3_sim::computer::Host::seated`); `h3 ai duel`, swapped pairs on generated and shipped
  1v1 S maps with their score's interval; the baseline between the two variants (`E31-log.md` T7c8);
  a game as its player knows it (`GameState::world`); and the eight stubs of `docs/stubs.toml` with this
  epic, where that player still differs from the original.
- **E09** (the town lane): the towns' economy far enough that a game is the original's. *Done
  2026-12-15.*
- The AI queue's inbox notes for E13 ("For E13": the env's ABI, both mask heads read in one step, the
  current state's queries in the env; what the observation should show).

## Increments

| Increment | State | Content |
|---|---|---|
| 1 | in progress | the goals' environment, up to Python and an evaluation (below) |
| 2 | sketch | the first training run on the user's machine and its reading: a network over the rows, the fair player's own choice as its start (a prior or a clone, decided then), self-play with the league and the gate of ADR-0026 |
| 3 | sketch | the towns' choices opened the same way: build, hire, recruit |
| 4 on | as measured | further choices (armies, answers, retreat), the battle agent in the agent's battles (decision 6), a richer observation, larger maps and more players, E30's maps |

### Increment 1 — the goals' environment

**Done when** a Python program can play a batch of games choosing hero goals against the fair player,
the first row played throughout gives the fair player's own game command for command, and the scripted
baselines have a score with its interval on the held-out maps.

- **T1** the measurements, the decisions, the ADR draft, this cut. *Done 2026-12-28 (`E13-log.md`
  T1); the draft accepted as ADR-0034 (AI-Q106).*
- **T2** the goal question in `h3_game::computer` (ADR-0034 points 1 to 4). *Done 2026-12-28
  (`E13-log.md` T2): `choose_or_ask`; about 4.5 questions a turn, 33 to 43 rows at the mean, the cap of
  128 enough for more than 95 % of them.*
- **T3** the game as an environment in `h3-sim`. *Done 2026-12-28 (`E13-log.md` T3):
  `h3_sim::goals::GoalEnv`, one game from question to question; about 140 questions a seat and game at
  Hard, where the first row scores 0.57 ± 0.08 against the fair player (0.19 at Expert).*
- **T4** the observation v1 and the goals' rows (point 6). *Done 2026-12-28 (`E13-log.md` T4):
  `h3_sim::goals::observation`, 4 250 numbers in five blocks, each column named and documented there;
  two games alike to a player are seen alike.*
- **T5** the reward, the potential and its weights (point 7), and the batch: many games, automatic
  reset, threads, a bench workload in `benches/ai/`.
- **T6** the C ABI v39 and `h3env`'s binding, maps given as files (point 8), the held-out check.
- **T7** the scripted baselines (the first row, a random goal, a greedy collector, a rusher) and the
  evaluation runner (point 9) with their scores.
- **T8** the checkpoint: the exit criteria's target set, increment 2 refined, the environment as built
  written into `docs/07-simulation-and-ai.md` §1 (a shared path).

## Exit criteria (the target set at increment 1's checkpoint)

A win rate against E31's fair computer player above a target the user sets with the baselines'
scores, at Hard (decision 12), on the held-out maps (decision 9), with the battle agent playing the
agent's battles; the agent still beats every scripted baseline. Verified as E06 and E25 were (the evaluation gate,
ADR-0026 point 7).

## Not in E13

The original's computer player itself (E31). The game's end and setup (E10). The map generators
(E14, E30). A stronger battle agent (E25). Simultaneous turns (E08, not placed).

## Risks

- **Horizon.** A game lasts about 20 to 40 days at the median, an estimated 150 questions a seat
  (`E13-log.md` T1); its reward comes at the end. The simulation is about as fast as the network
  trains on the user's machine, so neither waits long for the other.
- **The fair player's limits become the agent's** (decision 10): what the policy may not choose stays
  as the fair player does it. If increment 3 shows a plateau for that reason, E36 is the way on.
- **Shaping that does not anneal away** can leave a collector that does not win: the shaping is
  potential-based and goes to zero by a fixed point of the run.
- **The held-out shipped maps are six**, one of them drawn in every trial game: their score speaks
  for these maps only, so the held-out generated maps carry the target.
