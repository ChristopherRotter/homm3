# ADR draft: The adventure agent's environment: goals over the fair computer player

- Status: Proposed (E13 T1, 2026-12-28; the user reviews it before E13 T2 builds it)
- Date: 2026-12-28
- Deciders: the user (the shape: AI-Q105); drafted by the ai lane's agent

<!-- Working detail and the measurements: docs/epics/E13-log.md T1. Numbered in a `shared/` pull request. -->

## Context

E13's agent chooses goals and a deterministic executor carries them out (E13 decision 5). E31 left a
whole player: `h3_game::computer`'s fair variant (ADR-0030) walks, fights, trades, builds and manages
armies on what its player may know. The user chose it as the executor's hands (AI-Q105): the policy
picks each hero's goal first, each town's build and hire later. Its own choice of a goal is narrow: a
hero's first planning lists 3 candidates at the median, and 61 % of all its plannings, most of them
replans on the way, have at most one. The flat action encoding (v31) stays for replays, tools and the
random agent.

## Decision

1. **A second entry that asks.** `h3_game::computer` gains an entry beside `choose_fair` that gives
   either the next command or a *goal question*, and takes the answer at its next call. It asks where
   a hero with points left would plan its walk (CPU-PLN-008), never inside a walk's replans. Only the
   fair variant asks: the faithful one reads what its player may not know.
2. **The question's list** (*goals*), in a fixed order: the fair player's own choice; staying for
   today; then each place the hero's search reaches in its world, by cost, then tile: the entrance of
   every seen object, town and hero, whatever the port thinks it worth, and the tiles that uncover
   fog. At most 128 rows; rows left out are counted in the output, never dropped silently. Each row
   carries the port's numbers (value, cost, days, danger, its fight answer).
3. **A chosen goal holds.** The port's walk goes to it without replans and ends when it arrives, the
   day's points run out, a step is refused, or another player's hero comes into sight. A hero with
   points left is asked again; the next day it is asked anew, its last goal marked in the list.
4. **Two properties hold it to E31.** An agent that always takes the first row plays
   `choose_fair`'s game, command for command; `choose_fair` itself is unchanged (no `POLICY_VERSION`
   bump). Every answer gives legal commands only and a turn ends within a bound (ADR-0030 point 3).
5. **The batch** (`h3-sim`, C ABI v39) follows ADR-0025 points 1 to 4: N games a handle, one call,
   automatic reset, threads that never change play. A seat is the learner's, or the fair computer
   player's (`Variant::Fair`); the faithful one is refused in training (E31 decision 3). The learner's
   seat is marked human: its battles are fought, not simulated at their start (GAM-BAT-018), by the
   fair system actor on every side (E13 decision 6). Each call gives, per game, the seat asked, its
   observation and goals, both seats' reward and potential, done, truncated and the seeds.
6. **The observation, v1, is a set of rows, no picture of the map**: the player's own numbers (day,
   treasury, income), its heroes, the other heroes it sees, the towns it sees, and the goals with
   their place relative to the asked hero. All of it from the player's projection or its world.
   Map planes come in a later version only if a measurement asks for them.
7. **The reward is the outcome**: +1 won, −1 lost, 0 for a draw or a game cut at its day limit (112).
   The potential of the shaping is `(W_own − W_other) / (W_own + W_other)`, W the value of armies,
   heroes, towns and income; the trainer adds its differences with a weight that falls to 0 by half
   the run (γ 1). W's weights are E13 T5's. Reward and potential read the whole state: training
   signals, never an agent's input.
8. **Maps come from the caller** as `.h3m` files, imported in `h3-ffi`; the batch knows no generator.
   Training plays maps of the original's generator (E14), 1v1 on S, map seeds from 10 000 on. Held
   out, checked as ADR-0026 point 4 does: map seeds 0 to 299 (`h3 ai duel`'s) and the six shipped
   1v1 S maps.
9. **The evaluation**: against the fair computer player, each map twice with the colours swapped, the
   pair the unit (as `h3 ai duel`), both profiles, the target at Hard, the other difficulties beside
   it.

## Consequences

- The agent starts level with the fair player instead of below a random one, and the fair player can
  teach it (its own choice is a row of every question).
- What the policy may not choose, it cannot improve: the towns, armies, trades and answers stay the
  fair player's until a later increment opens them the same way (a question, its list, the own choice
  first). An executor of its own, with all of it learned, is a possible follow-up epic (E36).
- A question costs the port's planning (about 0.3 ms), so games against the computer and self-play
  cost about the same.
- A change of the fair player's choices changes the environment: a training record names
  `POLICY_VERSION`.
- The memory's encoding moves if it holds an open question (v26), decided in T2.

## Alternatives considered

- **Only the port's own candidates** (re-ranking them): fastest, but bounded by what it considers.
- **A new executor in `h3-sim`, all of it learned**: the highest ceiling, the largest build, and an
  agent that starts far below the fair player; backlog (E36).
- **Heroes and towns opened together** before the first training run: a later first result.
- **Asking inside the replans too**: about 19 questions a turn instead of 4 to 5, most of
  them where the port itself sees one candidate.
- **Map planes in v1**: larger and slower to train on the GTX 1070, before anything shows a need.
