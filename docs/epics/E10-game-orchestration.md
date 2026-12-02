# E10 — Game orchestration: teams, the scenario's conditions and its end

Status: **in progress** (refined 2026-11-21, the user, ADV-Q62). E10 opened in the adventure lane once E08 closed with increment 15 (E08 decisions 394, 396; E08 T145, 2026-11-27). **Increment 1** (the teams and the game's end) closed on 2026-12-01 (T7; its scope, decisions 8–32 and tasks in `E10-archive.md`, its design note in `E10-design.md`); increment 2's survey **T8a** done (2026-12-02, `docs/rules/surveys/E10-conditions.md`); **next:** **T8b** (the design note, the drafts, the cut; the checkpoint), `docs/lanes/adventure/QUEUE.md`. E08 built E10's players, turns, battle integration and projections in `h3-game` (ADR-0017); what is left is listed here. Done tasks get one line in their increment's list; their records are in `E10-log.md`.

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

Decisions 8 to 32 were increment 1's: `E10-archive.md` (cited as "E10 decision N"). The decisions from 33 on go here.

33. **T8a's cut: whole** (the user, 2026-12-02, at T8a's start after the reading was measured: about 5.4 KB of unread code in ten functions, the census of the 160 maps, VCMI and the wiki). Not chosen: two parts, the original first and our side next (recommended); two parts, the score first.

## Closed increments

Their scope, decisions and task lists are in `E10-archive.md` (cited as "E10 decision N"; `git grep -n 'decision 22' docs/epics/E10-archive.md`); increment 1's design note stays in `E10-design.md` (§1 to §21), the record of every task in `E10-log.md`. Decisions 1–7 above and those from 33 stay here.

| Increment | Closed | Tasks | Decisions | Content |
|---|---|---|---|---|
| 1 | 2026-12-01 | T1a–T7 | 8–32 | the teams and the game's end: the map's teams in the setup and the state (`allied` at every site, one explored layer a team), the allies' meeting with gifts only, the team's views and knowledge, an ally's dwelling read-only and an ally's town (its trades, its siege), the check at the original's moments, elimination by the standard loss and the seven days with their warnings, a defeated player's steps and loops, the verdict (a conquest, no human left), every command refused after the end with `GameOver` last, the host's hand-over, the fixtures' switch, the env's terminal, protocol v94, replay format v33; batch GAM-1 (every row as read but GAM-1-7, `ADV-QUIRK-62`); `ADV-QUIRK-59` to `-62` |

## Increment 2: tasks

- **T8a done** (2026-12-02): the survey `docs/rules/surveys/E10-conditions.md` (the record and its read, the start's settling, each goal's and loss's test, the census, the score's float step, the objects' ids, `TWN-STUB-16` and `ADV-STUB-9`, VCMI and the wiki, D-85 to D-90, A-59 to A-63, batch GAM-2's plan, the interfaces' sketch, T8b's eight questions); record in `E10-log.md`.
- **Next:** **T8b** (the design note, the ADR drafts and the cut; the checkpoint), `docs/lanes/adventure/QUEUE.md`.

## Increments (sketch; the cut of each decided at its refinement, as E08 decision 48)

1. **The teams and the game's end** (closed 2026-12-01; `E10-archive.md`).
2. **The special victory and loss conditions and the score.** The import's conditions into the setup (their towns, heroes, monsters and artifacts by the game's ids), the eleven goals and their "standard also" and "computer too" flags, the three losses (a town, a hero, the time); the original's rewrite of the "standard also" flag (`victory_standard_set` 0x4BF780: goal 5 always, goals 0, 4 and 10 by the colours left; the adventure queue's inbox, 2026-11-17); the "defeat a hero" goal counted only for the viewing team's defeat (`scenario_victory_test` 0x4F15E0, 2026-11-13: a rule or a quirk to classify); the hero the loss names kept from dismissal (`TWN-STUB-16`); `ADV-STUB-9`'s condition fact (decision 6); the won scenario's score (CLT-Q105: 200 − (days + 10) / (towns + 5), + 25 for the Grail dug up, + 25 for a conquest, times the difficulty's factor, truncated; E27 design §5.5) and the values the end messages take (§5.2).
3. **The starting bonus and the handicap.** The bonus (gold, a resource, an artifact, or random) and its draw, what Artifact gives a colour with no hero (E27 design §3.17), no Resource under a random town (§3.9), the amounts the popups state; the handicap's three levels (game +0x1F6A8; §26.3); the shell's `CLT-STUB-9` and `CLT-STUB-10` lifted, the begin's hand-over (`h3-battle-client`'s `begin::Game::bonuses`).

## Inputs

- The adventure lane's queue inbox: the client lane's notes of 2026-11-12 (E27 M0, CLT-Q79, CLT-Q81: what `GameSetup` lacks), 2026-11-12 (E27 M1 T1b3b: the end flag `scenario_ended` 0x6972B8, the shell's needs), 2026-11-13 (E27 M1 T3: the defeat-a-hero reading, the score), 2026-11-17 (E27 M3 T2a: the flag's rewrite), 2026-11-19 (E27 M3 T7: the bonus kept across a map change); the map client lane's of 2026-11-19 (E24 M4 T4a1: the seven days' banishment).
- `docs/epics/E27-design.md` §3 (the setup's readings), §5 (the end screens, the score), §21.1, §26.3.
- The server lane: E16's "Later" (removing a player, a game's end).

## Risks

- Elimination touches every system that iterates players (the day, the week, the turn order, the views, the server's seats): a defeated player must leave each without a stale reference.
- The conditions name objects by position in the file; the game's ids must survive captures, removals and an object that is replaced (a town's capture, a monster's defeat).
- The original's oddities (the flag's rewrite, the defeat-a-hero counting) may need quirk classifications with real gameplay impact: asked at each survey's checkpoint.
