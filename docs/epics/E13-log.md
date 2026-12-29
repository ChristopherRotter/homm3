# E13 — log

The record of E13's tasks (`docs/epics/E13-adventure-ai.md`), one section per task, newest last.
Grep the task id (`## T1`); never read whole.

## T1 — the start: measurements, the shape, the cut (2026-12-28, increment 1)

- **Measured** with a throwaway program on `master` 8c19b39 (`h3-cli`'s generator, `h3_sim::computer`'s
  host, release build, four threads on the sandbox's four CPUs; the shipped maps were not staged).
  Whole 1v1 games on generated S maps (`base:faithful`'s generator, water and monsters drawn), the fair
  player (policy 43) on both seats, to day 112:

  | | seats computers, `faithful` | seats human, `faithful` | seats computers, `strict-fixed` |
  |---|---|---|---|
  | games (map seeds) | 100 (100 to 199) | 60 (100 to 159) | 60 (100 to 159) |
  | won before day 112 | 85 | 55 | 54 |
  | days, median (mean) | 41 (50) | 23 (34) | 35 (42) |
  | player turns a game, mean | 99 | 67 | 82 |
  | CPU a game, mean (median) | 1.11 s (0.62) | 0.75 s (0.40) | 1.00 s (0.51) |
  | of it battles | none fought | 0.06 s | 0.10 s |
  | battles fought a game | 0 | 22 | 20 |

  The difficulty followed the map seed's last digit, as in `h3 ai duel`. The first column fights
  no battle: with no human side they are decided at their start (GAM-BAT-018).
- **So the fair system actor can fight every battle in training** (decision 6): 8 to 10 % of a game.
- **A player turn** (first column): 29 commands at the mean, 18 of them moves; 1.8 heroes, 44 objects
  seen (95 % at most 92), 114 tiles in a hero's reach. Queries, mean: the observation 84 µs, the legal
  commands 12, a hero's reach 41, a fair world 116, a clone of the game 1.3. Making and importing a map
  0.11 s, building its game 0.3 ms.
- **What the fair player itself weighs** (60 games, seats human, Hard, its trace): 19.4 plannings a
  turn, 77 % of them replans on the way; 4.5 first plannings a turn, with 6.8 candidates at the mean,
  3 at the median, 25 at 95 %, 116 at most. Of all plannings 39 % have two candidates or more. A call
  with a planning costs 0.42 ms at the mean (median 0.31), any other 0.18.
- **What it means for training:** about 4 to 5 questions a turn give roughly 150 a seat and game, an
  estimate until T3 counts them. At 0.75 s of CPU a game, twelve cores play about 16 games a second at
  the sandbox's speed, some 4 800 samples a second with both seats learning: about the rate E06's
  network trained at (5 000 on the user's machine), so neither side waits long for the other.
- **The shipped maps:** six are 1v1 on S (T7b2 of `E31-log.md`), and every trial game on one of them
  (A Warm and Familiar Place) was a draw: too few to train on and hold out.
- **The user's answers** (AI-Q105): decisions 9 to 12 of the epic file. The ADR draft:
  ADR-0034 since its acceptance (AI-Q106).
- **Read for it:** the port's planning and walk (`plan.rs`, `plan/reach.rs`, `walk.rs`, `turn.rs`): the
  question belongs in `turn::hero_turn` between `search_and_walk`'s outcome and `Walk::start`; a held
  goal is a walk whose `replan` is skipped; the list is `Planner::candidates`' loop at the cap's
  budget without its value test. The port draws its noise before the question, so taking its own
  choice leaves its stream as it was.
- **Found:** `scripts/sandbox-setup.sh` stops when the image's `stable` is not the pinned toolchain
  (1.100.1 against 1.97.0); `static.rust-lang.org` answers now, so `rustup` installs the pinned one at
  the first `cargo` or `rustc` call in the clone, and the script passes when run again.

## T2 — the goal question (2026-12-28, increment 1)

- **Built** (`h3_game::computer`, ADR-0034 points 1 to 4): `choose_or_ask`, `choose_fair` with a goal
  question (`goals.rs`; the list `plan/goals.rs`). It gives a command or `Reply::Question`; the question
  stays open in the memory (`Memory::question`, encoding **v26**) until a call names a row: 0 the port's
  own choice, 1 the stay, 2 on the places. `POLICY_VERSION` stays 43.
- **Why the memory holds it.** The planning has drawn its noise and written its plan when the question
  opens, and the port's own walk is kept beside it: row 0 resumes that walk, so its game is
  `choose_fair`'s with nothing planned twice, and a game can be saved or forked while a question waits.
- **A chosen place's walk** is the port's `Walk` with the other players' heroes in sight at its start
  kept (`Walk::chosen`): no replan; it ends where the port's does, and when a hero not among them comes
  into sight. The stay is the port's "no destination": the hero done for the day, its plan dropped (a
  reveal that wakes the port's heroes wakes it too, and it is asked again).
- **Beyond the draft's words:** the Grail target is a place (also on the hero's own tile, where it
  digs), or no answer but the port's could dig; the last goal is one field of the question, not a mark
  on a row; a hero with no place and no choice of the port's is not asked.
- **Tested:** `h3-sim`'s property tests on random towns (the first row gives `choose_fair`'s command,
  memory and stream at every command; random rows are never refused and each turn ends within
  `turn_bound`; two games alike to a player ask the same), `h3-game`'s unit tests for the rest.
- **Measured** on generated 1v1 S maps (E14's generator, seats human, the difficulty by the seed's last
  digit, to day 112) with a throwaway program, release build:

  | | first row on both seats, `faithful` | the same, `strict-fixed` | red random, `faithful` | red one of its five nearest, `strict-fixed` |
  |---|---|---|---|---|
  | games (map seeds) | 60 (from 10000) | 59 (from 10100) | 58 (from 10200) | 60 (from 10300) |
  | questions | 17 097 | 21 923 | 10 078 | about 15 400 |
  | a turn, mean (95 %, most) | 4.3 (11, 25) | 4.8 (12, 31) | 4.4 (9, 17) | 6.2 (13, 30) |
  | a seat and game, mean | 142 | 186 | 174 | 257 |
  | rows, mean (95 %, most) | 33 (72, 128) | 43 (102, 128) | 28 (65, 118) | not counted |
  | places left out, most (95 %) | 15 (0) | 25 (0) | 0 | not counted |
  | differs from `choose_fair`, or refused | none | none | none | none |

  T1's estimate of 150 questions a seat and game holds. About 8 of the places lie within the day's
  points. Forty more games each of the first row (from 10400) and of a random red (from 10500) on the
  final code: again none differs, none refused; one question in a thousand leaves places out, and the
  port's own choice is on no other row in 1.4 % of its questions (3 % in the random games), above all
  its step off the entrance the hero stands on (CPU-PLN-006). A seat of random rows won four games of
  158 (twelve ended at day 112) against the fair player: a policy starts from the first row, not from
  chance.
- **What it costs:** a call that asks and its answer 1.3 ms at the mean, `choose_fair`'s there 0.66; the
  list itself a sixth of the policy's instructions. The computer's own turn is unchanged:
  `computer-turns-towns-36` 19 972 246 069 Ir for `master`'s 20 105 607 487 (−0.66 %; +0.09 % before
  the last edits of the list; the baseline 19 973 219 355).

## T3 — the game as an environment (2026-12-28, increment 1)

- **Built** (`h3_sim::goals::GoalEnv`, ADR-0034 point 5): one game played from goal question to goal
  question. `step` answers the open question with a row's number, then every seat's commands and every
  battle are the env's own until the next question or the episode's end. The learner's seats are any of
  the game's players (both: self-play), marked human whatever the setup says, every other marked a
  computer; all play as the fair variant. The day limit is a parameter (0: none). `outcome` gives each
  player won, lost or drawn; `questions` and `commands` count.
- **On the one host.** `Host::next_or_ask` is `Host::next` with some seats asked; `next` is it with
  none, so there is one order of seats, streams and battles, not two. A seat in the faithful variant is
  asked nothing, whoever wants it: it reads what its player may not know.
- **An ended game without a winner** is a loss for the player it beat (defeated while another stands, or
  its team's special loss), else a draw, as is the day limit's cut. T5's reward reads this.
- **Tested** (`goals/tests.rs`): the first row's game is the host's, command for command and in its last
  state, on the five committed maps and on random towns at every difficulty, with the learner on either
  seat, both and none; a fork at a question plays on alike and leaves its env alone; random rows never
  fault; refusals change nothing; the outcomes.
- **Measured** (policy version 43) on generated 1v1 S maps, release build, a throwaway program, four threads at once; one
  seat the learner's, by the seed's parity, but in the last column both:

  | | first row, Hard | first row, Expert | the same maps, `strict-fixed` | random rows, all five | first row on both seats, all five, `strict-fixed` |
  |---|---|---|---|---|---|
  | games (map seeds) | 140 (from 11100 and 11400) | 70 (from 11100) | 70 (from 11100) | 60 (from 11200) | 24 (from 11300) |
  | questions a seat and game, mean (median, 95 %, most) | 140 (102 and 105, 308 and 340, 712) | 154 (127, 408, 781) | 142 (114, 356, 712) | 164 (94, 541, 678) | 159 (120, 518, 715) |
  | a seat and day, mean | 5.0 | 4.2 | 4.2 | 3.6 | 4.6 |
  | won, lost, drawn | 79, 59, 2 | 13, 56, 1 | 16, 50, 4 | 0, 50, 10 | (both the learner's) |
  | differs from the host's game | none | none | none | (not compared) | none |

  Every draw is the day limit's. 67 games forked at their fiftieth question ended alike.
- **The baseline to beat.** The fair player's own goals in the learner's seat score **0.57 ± 0.08 at
  Hard** (a draw a half), near level with its 5 000 more gold, and **0.19 ± 0.09 at Expert**, where the
  computer has more gold a day, movement and starting goods (GAM-DIF-001, -002, ADV-MOV-014). That the
  computer's battles are simulated there is not the main reason: with every battle fought
  (`strict-fixed`) it is 0.26 on the same maps. So decision 12 holds, and T7 reports the first row beside every score, difficulty by
  difficulty.
- **What it costs:** 0.83 s a game at Hard (median 0.55) for the host's 0.73 on the same maps; a fork
  13 µs. `POLICY_VERSION`, the encodings and the replays are untouched.

## T4 — what the agent sees (2026-12-28, increment 1)

- **Built** (`h3_sim::goals::observation`, `GoalEnv::observe_into`; ADR-0034 point 6), version 1: 4 250
  numbers in five blocks, the globals (34), 16 own heroes (22 each, the asked one first), 8 other heroes
  (15), 16 towns (18), the question's 128 rows (27, an answer the row's number). Each column is a named
  constant with its meaning beside it (`global`, `hero`, `other`, `town`, `goal`): that is the
  description, not repeated here. Raw numbers, as the battle observation's; places relative to the asked
  hero.
- **Nothing the player may not know**: all of it is read from `h3_game::observe`, the player's own day's
  income and the question. A count known by its word is the word's middle, as in the player's world.
  Another player's garrison hero is not told: the world cannot show it (its property 1's gap).
- **The fair player's lost fights are flags.** It writes a lost fight as −1 000 000 000, and that reaches
  a goal's value, danger and fight: in games of random rows about half of the dangers that are not 0. A network
  fed that number learns nothing else from the column. Each has a flag beside it (`VALUE_LOST`,
  `DANGER_LOST`, `FIGHT_LOST`) and is 0 there; what is left is at most about 5 000 000 (a goal that
  wins or loses the game).
- **Tested** (`goals/observation/tests.rs`): at every question of games on the five town maps and seven
  object maps, and on random towns at every difficulty, each block against the game it was read from,
  and the player's world of the game (`GameState::world`, another seed) giving the same numbers.
- **Measured** on 40 generated 1v1 S maps at Hard (seeds from 11600, the first row, 7 312 questions):
  0.11 ms an observation (95 %: 0.16), beside about 6 ms of game a question. At most 5 own heroes, 5
  others and 7 towns at once, so no row is left out on S. The median value is 576, the 95 % 100 000 (a tile
  that uncovers fog, when the fair player is set on exploring), the danger and the fight some thousands: the trainer needs a logarithmic scale.
- **Left out of version 1**, for a measurement to ask for: a hero's skills, artifacts and spells, a
  town's buildings, the objects no hero reaches, where an enemy hero was last seen, a picture of the map.
