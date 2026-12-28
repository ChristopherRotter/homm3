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
  `docs/lanes/ai/adr-drafts/adventure-agent-env.md`.
- **Read for it:** the port's planning and walk (`plan.rs`, `plan/reach.rs`, `walk.rs`, `turn.rs`): the
  question belongs in `turn::hero_turn` between `search_and_walk`'s outcome and `Walk::start`; a held
  goal is a walk whose `replan` is skipped; the list is `Planner::candidates`' loop at the cap's
  budget without its value test. The port draws its noise before the question, so taking its own
  choice leaves its stream as it was.
- **Found:** `scripts/sandbox-setup.sh` stops when the image's `stable` is not the pinned toolchain
  (1.100.1 against 1.97.0); `static.rust-lang.org` answers now, so `rustup` installs the pinned one at
  the first `cargo` or `rustc` call in the clone, and the script passes when run again.
