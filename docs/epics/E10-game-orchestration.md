# E10 — Game orchestration: teams, the scenario's conditions and its end

Status: **done** (2026-12-05, T17; decision 64). Increments 1 to 3 are closed (2026-12-01, -04, -05; increment 3, the starting bonus and the handicap with the computer's difficulty factors, by T17's audit); the adventure lane takes its inbox's fixes next (F1 to F5 in `docs/lanes/adventure/QUEUE.md`), then E12's refinement (decision 64). The record of every done task: `E10-log.md`. The closed increments' scopes, decisions 8–64 and task lists, and the original status paragraph: `E10-archive.md`; the design notes: `E10-design.md` (§1 to §54). E08 built E10's players, turns, battle integration and projections in `h3-game` (ADR-0017); the computer player's turns and the facts it reads are E31's (decision 6).

## Goal

A game played to its end as the original plays it: the map's alliances, the players eliminated and the game over by the standard rules, the scenario's special victory and loss conditions, the won scenario's score, and the setup's starting bonus and handicap. Each built as E08's and E09's increments are, on the shipped maps, so that the server lane can end and remove players in a hosted game, the AI lane's adventure env (E13) gets a terminal, and the game shell (E27) and the map client (E24) show the original's end screens and messages from the engine's reports instead of their stubs.

## Decisions at the refinement (2026-11-21, the user, ADV-Q62)

1. **Scope: three parts.** (a) the teams and the game's end, (b) the special victory and loss conditions and the score, (c) the starting bonus and the handicap. **Not in E10:** the computer players' behaviour and the computer player's facts the engine reads for it (`ADV-STUB-8`, `-9`: decision 6; E31's since AI-Q21, the computer's turns there), the tutorial mode (stays in the backlog's inbox, unplaced), campaigns (E20), the saves (E27's, CLT-Q173).
2. **Diplomacy is the map's alliances only**, as in the original: the teams are fixed by the map (`h3_map::Teams`; every colour its own team when the map defines none) and there is no diplomacy during play. Not chosen: teams regrouped by the setup (the shell or the server); dropping the word.
3. **The adventure lane builds E10 after E08** (the user). E08's increment 15 (the Prison, the Market of Time and the adventure spells, refined the same day at T136: E08 decisions 394, 395) is built first; **E08 then closes** (E08 decision 396): its quests (the sketch's item 16, placed after E10 by E08 decision 127) and the items still unplaced (simultaneous play, the other visitables of T97c's census: the information objects outside E09's) move to **E12** (the map objects' long tail), refined after E10. At first this session recorded E08 closing with increment 14; the user chose increment 15 first once the parallel T136 session's refinement came to light. Not chosen: E10 right after increment 14 with E08 kept open; E08 closing with increment 14 (increment 15 to E12); increment 15, then E10, then quests as E08's increment 16; a new lane in parallel.
4. **Increments in this order** (recommended): 1 the teams and the game's end (the server, the env and the end screens need a terminal first); 2 the special conditions and the score; 3 the starting bonus and the handicap. Not chosen: the bonus first (smallest, lifts the shell's stubs early); the order decided at one survey of all three.
5. **Built like E08 and E09** (recommended): each increment with a survey (the code reading of `Heroes3.exe`, the wiki and VCMI, a census of the 160 shipped maps), the ADR amendment drafts with a design note and the cut, the user's acceptance before the build, an experiment batch for the readings at risk, the build in rounds, the replays and gates, an audit of the exit criteria; a user checkpoint per increment and the cut confirmed at each round. Not chosen: one survey for the whole epic, checkpoints only at the ADRs.
6. **`ADV-STUB-8` and `-9` re-pointed to E13** (recommended; since AI-Q21, 2026-11-21, E31's, the original's computer player, as `docs/stubs.toml` says): both read the computer player's state, which needs computer players on the map. The one fact of `-9` that is E10's, whether the scenario's victory condition wants the retreating hero defeated, is built with increment 2 and lifted from the stub then. Not chosen: both kept as E10's outside its increments.
7. *Agent's calls (change freely):* the conditions and the teams live in `h3-game` (the Game context, `docs/03-domain.md`), carried from the map by `h3-map`'s import into `GameSetup` (the reader parses all three already: `Victory`, `Loss`, `Teams`); ADR-0017 is amended per increment; rule ids `GAM-*` in a new group per part; the town lane's `TWN-STUB-16` (a hero the loss condition names may be dismissed) is lifted in increment 2 `cross-lane` with the user's consent, or handed to the town lane's inbox.

## Decisions during the epic

Decisions 8 to 32 were increment 1's, 33 to 52 increment 2's and 53 to 64 increment 3's: `E10-archive.md` (cited as "E10 decision N").

## Closed increments

Their scope, decisions and task lists are in `E10-archive.md` (cited as "E10 decision N"; `git grep -n 'decision 22' docs/epics/E10-archive.md`); the increments' design notes stay in `E10-design.md` (§1 to §21, §22 to §39, §40 to §54), the record of every task in `E10-log.md`. Decisions 1–7 above stay here.

| Increment | Closed | Tasks | Decisions | Content |
|---|---|---|---|---|
| 1 | 2026-12-01 | T1a–T7 | 8–32 | the teams and the game's end: the map's teams in the setup and the state (`allied` at every site, one explored layer a team), the allies' meeting with gifts only, the team's views and knowledge, an ally's dwelling read-only and an ally's town (its trades, its siege), the check at the original's moments, elimination by the standard loss and the seven days with their warnings, a defeated player's steps and loops, the verdict (a conquest, no human left), every command refused after the end with `GameOver` last, the host's hand-over, the fixtures' switch, the env's terminal, protocol v94, replay format v33; batch GAM-1 (every row as read but GAM-1-7, `ADV-QUIRK-62`); `ADV-QUIRK-59` to `-62` |
| 2 | 2026-12-04 | T8a–T12 | 33–52 | the special victory and loss conditions and the score: the map's victory and loss in the setup (map import v32), settled at the build as the original (the standard flag's rewrite, the drops, the victory's artifact out of the draws) and kept with two latches (game state hash v44), each goal and loss tested only at the original's moments for the current player with its human test, the verdict (the goal, the loss, the conquest only with the standard), `EndReason::Goal`, `Lost`, `TimeOut`, the loss's hero not dismissed, the retreat's fact for goal 5's hero, the score per winning human (protocol v100), the conditions' view; batch GAM-2 (every row as read but GAM-2-1: A-60 refuted, `ADV-QUIRK-64` withdrawn); `ADV-QUIRK-63`, `-65` to `-68`, `ADV-STUB-23` |
| 3 | 2026-12-05 | T13a–T17 | 53–64 | the starting bonus and the handicap, with the computer's difficulty factors: `PlayerSetup::bonus` and `handicap` (none by default), the build's per-player step (each seat's row, the human's or the computer's; the bonus from the setup stream before the merchants: Random, gold, the faction's resource, a treasure to the first hero and nothing without one; the handicap's cut at 53 bits), the day's income (a computer's gold factor and resource raise, then the handicap, the Treasuries' interest outside both), the numbers as data (part v28), the state's facts hashed only when set (game state hash v45 extended), replay format v35, the views and the wire (protocol v110), the clients' and the experiment's choices; batch GAM-3 (every row as read); `ADV-QUIRK-69`, `-70` |

## Increments (the cut of each decided at its refinement, as E08 decision 48)

1. **The teams and the game's end** (closed 2026-12-01; `E10-archive.md`).
2. **The special victory and loss conditions and the score** (closed 2026-12-04; `E10-archive.md`).
3. **The starting bonus and the handicap** (closed 2026-12-05; `E10-archive.md`).

None further (decision 64): E10 closes with increment 3.

## Inputs

- The adventure lane's queue inbox (the notes of 2026-11-13 and 2026-11-17, increment 2's, moved to `QUEUE-ARCHIVE.md` by T13b): the client lane's notes of 2026-11-12 (E27 M0, CLT-Q79, CLT-Q81: what `GameSetup` lacks), 2026-11-12 (E27 M1 T1b3b: the end flag `scenario_ended` 0x6972B8, the shell's needs), 2026-11-13 (E27 M1 T3: the defeat-a-hero reading, the score), 2026-11-17 (E27 M3 T2a: the flag's rewrite), 2026-11-19 (E27 M3 T7: the bonus kept across a map change); the map client lane's of 2026-11-19 (E24 M4 T4a1: the seven days' banishment).
- `docs/epics/E27-design.md` §3 (the setup's readings), §5 (the end screens, the score), §21.1, §26.3.
- The server lane: E16's "Later" (removing a player, a game's end).

## Risks

- Elimination touches every system that iterates players (the day, the week, the turn order, the views, the server's seats): a defeated player must leave each without a stale reference.
- The conditions name objects by position in the file; the game's ids must survive captures, removals and an object that is replaced (a town's capture, a monster's defeat).
- The original's oddities (the flag's rewrite, the defeat-a-hero counting) may need quirk classifications with real gameplay impact: asked at each survey's checkpoint.
