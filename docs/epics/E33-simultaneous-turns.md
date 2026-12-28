# E33 — Simultaneous turns, timers and tournament rules

Status: **refined** (2026-12-29, with the user, ADV-Q82); M1 refined, M2 to M6 sketched; not
started. Lanes: **adventure** (the epic, M1, M2, M5), **server** (M3, hosting in M4),
**map-client** and **client** (what a player sees). Split from E29 (its decision 1); takes over
the engine's simultaneous play (ADR-0017 point 7; E12 decision 3).

## Goal

Players of a network game play their turns at the same time for as long as their days cannot touch,
and wait for each other only when they can. Beside it the timers and the tournament features of the
HD mod (baratorch's, 5.8), each a choice of a game's setup. With nothing chosen a game is the
original's: one turn after the other, its turn duration, its rules.

## Decisions

Settled before (binding):

1. **HD's online lobby is not built** (E29 decision 1): the project has its own server (E16, E28).
2. **HD is read as the base game is** (E29 decision 5): its DLLs under `docs/exe/README.md`'s rules;
   addresses, our names and findings in our own words are committed, never a binary, a listing or
   its texts. The installation stays untouched.
3. **One world, on the server** (ADR-0004, ADR-0008, ADR-0018): commands of all players come in one
   order, which is the journal and the replay. HD's model, a copy of the game per player merged at
   the day's end, does not fit it.
4. **The original stays the default**: everything here is off until a setup chooses it.

The user, 2026-12-29 (ADV-Q82):

5. **Two goals: as much play in parallel as possible, and no race.** Nobody has to move a hero away
   before it is attacked, or be first at a treasure. The rule made of it (the agent's form, shown to
   the user before the second round): **a day's result is the one turn order gives for the same
   commands, never the one the faster click gives.** The earlier colour never waits for a later one
   and has the first right to whatever both can reach.
6. **What waits is the whole player.** A player whose day overlaps an earlier colour's starts its
   turn when that colour has ended its own; all others start with the day. Not chosen: each hero and
   town by itself (recommended: less waiting); only the contested tiles (they show how far a hidden
   enemy can go).
7. **The check is so wide that it cannot miss.** It counts all a player could do that day: the
   spells its heroes can cast, the bonuses they can reach, the heroes it could hire. It errs only by
   making somebody wait for nothing; nothing is refused or taken back. What that costs is measured
   first (M1 T5). Not chosen: walking alone, repaired by turn order (the later hero's day undone);
   walking alone, the surprise refused. HD's own rule, the later colour's day cancelled and
   played again, was not chosen in the first round either.
8. **Players see each other live**, as far as their fog allows. Not chosen: HD's, the others' moves
   shown when the day is over.
9. **Computers take their turns in colour order, by the same rule.** Not chosen: after all humans
   (recommended). With decision 6 a computer plays whole turns as today, so its player (E31) does
   not change.
10. **In scope:** the timers, the Tournament Rules switch, the PvP start options. **Not:** PvP
    neutral combat (the opponent plays the neutral creatures).
11. **E33 surveys its own features, now**; it does not wait for E29's survey of plain HD, which
    leaves them out. Not chosen: waiting for E29's, widened to HD under HotA; no code reading.
12. **Simultaneous turns are built first, the timers beside them** (M2 and M3), then the rest.

Defaults (the agent's; the user confirms them at M1's checkpoint):

13. **Contact is judged anew each day.** Two players who drift apart play in parallel again. (VCMI
    keeps a contact for the rest of the game, HD ends the mode.) It follows from decision 5's first
    goal.
14. **Every pair is judged alike, allies too.**
15. **A network game's players only:** each human on a connection of its own. A hot seat has one
    screen, so it keeps turn order.
16. **The setup says how long:** through a day, as HD's, or the whole game.
17. **A waiting player is told what turn order tells today:** whose turns are running. From that it
    can tell that an enemy may be a day away; every form of the rule tells at least this.

## How it works

At each day's start the engine works out for every player the **bound** of its day: every tile it
could enter, touch or change something on. Two players are **in contact** when their bounds meet. A
player's turn starts once every earlier colour in contact with it has ended its turn; without such a
colour it starts with the day. The day ends when all have ended. The waits cannot lock up: a player
only ever waits for an earlier colour.

*Example.* Red, Blue, Tan and Green; Red and Blue are in contact, Blue and Tan too. Red and Green
start with the day. Blue starts when Red has ended, Tan when Blue has. If all are in contact, the
day is the original's. If none are, all four play at once.

**What follows from it:**

- A player is attacked only while it waits or after it ended its turn, never in the middle of it.
- Two players who act at the same time cannot touch the same thing on the map, so their commands
  commute: any order gives the same state. This is the target ADR-0017 point 7 left open, and M2's
  property test.
- A replay needs nothing new for it: the journal has the order.

**What the bound does not settle by itself** (M1 T4 completes the list, M2's design answers it):

- **Things without a place.** The taverns' free heroes: a hire's replacement is drawn at once from
  the types nobody holds (TWN-TAV-004), so who hires first changes the other's draw. The Artifact
  Merchants' stock: one for all towns (TWN-STK-002). HotA has a pool of heroes made for
  simultaneous turns (`HeroesEnabledForSimTurnsPools`), so it met the first; T1 reads how.
- **Effects at a distance.** A visited Cover of Darkness hides tiles another team could be walking
  over (ADV-INF-003): its disk belongs to the bound. A player's defeat changes what it owned.
- **Gifts.** A player can send resources to any other (`Transfer`). Turn order decides on which day
  the other can spend them.
- **A turn that starts late.** An earlier turn may bring a waiting player something: an ally's
  artifact, a level or a spell from a battle it defended. Its bound, taken at the day's start, must
  still hold against those already playing.
- **A third player between two.** Blue and Tan can each reach a different hero of Red's and not each
  other: both could attack Red at once. Proposal: they are then in contact.
- **A level-up holds the whole game today** (GAM-DEC-002). It must hold only those it concerns.
- **What allies share:** the explored tiles. An ally's step can open a path for an earlier colour.

**One difference from turn order stays**, from decision 8: an earlier colour sees a later one's
moves of the same day before its own turn is over. It can change nothing the other touched.

## What is known (2026-12-29)

**The engine** (`h3-game`): the schedule is a list of turn groups (ADR-0017 point 3); only tests
build a group of two (`set_schedule`). A random stream per player, open decisions by owner. The
schedule has to become "who waits for whom". **The server** (E16 M5): a turn duration per offer (the
original's eleven), a level-up's time, chess clocks for a battle between players (Fischer's; SRV-Q31
to SRV-Q33), each player's timer by itself.

**HD** (its pages, read 2026-12-29:
[simultaneous turns](https://sites.google.com/site/heroes3hd/eng/simultaneous-turns-st),
[changelog until 2023](https://www.sites.google.com/site/heroes3hd/eng/changelog),
[changelog since](https://h3hota.com/HD/Update/changelog_en.txt)): the host sets the last day; since
2016 more than two players, in any colours; the players can end it early. When one player attacks or
captures what is another's, the mode stops at once; when both used the same object, it shows after
both have ended. Either way the later colour (blue) plays its day again. HD's page names a prediction
of contact as a wish.

**VCMI 1.7.5** (`server/processors/TurnOrderProcessor.cpp`): contact per pair where the ranges of two
players' heroes or their owned objects meet at the day's start, guards ignored; spells and Stables
are not counted, and what comes of them is refused.

**Where HD's code sits** (the names in the installed 5.8 files; no code read yet):

| | plain HD (`HD_SOD.dll`, `HW_SOD.dll`) | under HotA (`HD_HOTA.dll`, `HW_HOTA.dll`) |
|---|---|---|
| Simultaneous turns | a request to HD's service, texts that say who may use them | contact checks at gates and monoliths, the early end, the pool of heroes |
| Timers | casual | casual, competitive |
| Tournament Rules | all named below | retreat after a cast, buildings, upgrades, recruits |
| Start options | all named below | coin flip, gold transfer, random against random |

E29 took plain HD for the reference of all this; the table says it cannot be for simultaneous turns.
Five text keys of the mode (`SimTurnOver` and others) are named in none of the files: how they are
reached is T1's to find.

**The Tournament Rules, by their texts:** no retreat or surrender after a cast in round 1; no
digging before month 2; objects closed; buildings, upgrades and recruits barred; adventure spells
barred on small and medium maps; high spells from scrolls only with a Mage Guild. **The start
options:** coin flip, gold transfer, random against random town, banned objects (Obelisks,
Cartographers, Hill Forts, Trading Posts), always a second dwelling level and a second hero stack, a
Mage Guild rebuilt, "Wars of Mages". The conditions and numbers are T3's.

## M1 — The survey and the measurement (refined; adventure lane)

No rule and no client code. The survey is `docs/rules/surveys/E33-hd-multiplayer.md`. T1 to T3 need
HD 5.8's DLLs from the user's HotA installation, staged into `original-data/`; T4 and T5 need no
original file but the shipped maps. T1 to T4 stand by themselves; T5 follows T4.

- **T1 — HD's simultaneous turns, read.** Who can play at once (humans, computers, how many), the
  setting's range, each place where contact is tested and what counts, the heroes' pools, gifts,
  what the players see of each other, the early end, saves and loads. Not the merge and the replayed
  day: decisions 5 and 7 replace them. A contact HD tests and this file does not name is the find
  that matters most.
- **T2 — The timers, read.** Casual and competitive: their parts, ranges and presets; when each part
  runs and what refills it; what happens at its end on the map, in a battle with neutrals, in one
  between players, in the tactics phase and in an open window. Set beside what the server has
  (SRV-Q31 to SRV-Q33), with what would change. For M3.
- **T3 — The Tournament Rules and the start options, read.** A table: each rule's condition and
  numbers, in which adapter, whether it needs HotA's content (then E34's), its owner (adventure,
  town, battle, the setup, a client alone) and its form (an option or a switch, ADR-0031). The rules
  the players' communities play by are named beside it where they differ.
- **T4 — What two players can both write.** Every command kind and every step of a turn's start and
  end, from the code: what it writes that is not its player's, and where: inside the bound, at a
  distance, without a place. It replaces the inventory in `E08-archive.md`. Each row with a
  proposal.
- **T5 — The waiting, measured.** The bound as a prototype in `h3-cli`'s adventure part, over whole
  games of the fair computer player (E31) on generated maps (two to eight players, each size) and on
  shipped ones. Per day: which pairs are in contact, how many turns start with the day, how long the
  longest chain of waits is. Four variants side by side: the wide bound and walking alone, each by
  whole player and by single hero and town. Also which part of the wide bound (Town Portal,
  Dimension Door, boats, hires) makes the contacts. The limit: a computer explores and attacks
  unlike a human.
- **T6 — The checkpoint with the user.** T5's numbers first: decisions 6 and 7 stand or are asked
  again. Then the defaults 13 to 17, T4's proposals, the lists of T2 and T3 (what is built), the
  draft of ADR-0017's amendment (points 3 and 7), M2 and M3 refined.

Exit: every feature of decision 10 with its conditions, numbers, source and owner; the list of what
two players can both write complete against the code; the waiting known in numbers per variant; M2
and M3 refined with the user.

## M2 to M6 — Sketched

- **M2 — Simultaneous turns in the engine** (adventure lane). The bound, contact, the schedule as
  waits, the level-up's hold narrowed, T4's shared things, the setup's option; `GAM-*` rules with
  their tests. Exit: a property test plays random days of random commands in random orders and
  always gets the state of turn order; every golden replay without the option keeps its hash; the
  bound's cost at a day's start is inside its bench gate.
- **M3 — The timers** (server lane, beside M2). Casual and competitive as an offer's choice beside
  the original's turn duration; a clock per player, several at once. It starts after T2.
- **M4 — Played over the network** (server and map-client lanes, after M2). The server hosts turns
  that run at once, computers with them; the wire; the map client: one's own turn while others
  play, the waiting shown, the setup's choice beside the original's screen, the clocks. Exit: two
  people and two computers play a week at the same time, meet, wait in turn order, part and play in
  parallel again.
- **M5 — The Tournament Rules** (adventure, town and battle lanes): T3's list as options, each
  refused by the engine and said by the client.
- **M6 — The start options** (adventure lane and the clients): T3's list in the setup, the draws
  from the setup's stream on the server.

M5 and M6 need nothing of M2 to M4.

## Non-goals

- HD's lobby, its ranked rules (a declared victory, draws, restarts) and its saves' passwords.
- PvP neutral combat (decision 10); a hot seat at the same time.
- Simultaneous turns in the training environment (E13): it keeps turn order.
- Ranked whole games (E16 "Later"); they can choose these options once both exist.

## Risks

- **The wide bound may put players in contact early.** Town Portal and Dimension Door reach far, and
  a boat opens a coast. T5 says how early, before anything is built; the variants not chosen are the
  way out.
- **A thing both can write is overlooked.** Then a race is left. M2's property test is the guard; it
  finds only what its random days do, so T4's list drives its generator.
- **A day's start gets dearer:** a wide search per hero, on the largest maps with eight players.
- **HD's code may hide more than its names show** (the five keys above). T1 may end with a page's
  word instead of a reading, labelled so.

## Later (other epics)

A single player's computers playing while the human does (the rule allows it, nothing plans it);
HotA's tournament rules that need its content (E34); watching such a game (E28's "Later").
