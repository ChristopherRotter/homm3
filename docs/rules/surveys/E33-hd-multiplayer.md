# E33 — HD 5.8's simultaneous turns, timers and tournament features (M1)

Date: 2026-12-29. Scope: E33 M1 T1 to T3 (`docs/epics/E33-simultaneous-turns.md`): what baratorch's
HD mod 5.8 does, read from its code; T4's list and T5's numbers follow as sections of their own.
Input, not rules (`README.md`): a fact binds when a building task writes it into the catalog.

## 0. Sources, labels and how to read this

Read from the user's HotA installation (`D:\Heroes3\HoMM 3 HotA`, HotA 1.8.1, HD 5.8, read-only),
staged into `original-data/hd/`. Nothing of HD's is committed: sizes, hashes, addresses, our names
and findings in our own words (E33 decision 2).

| File | Bytes | SHA-256 | Base |
|---|---:|---|---|
| `HD_HOTA.dll` | 2 311 168 | `e404b8f79bb0e313ddaa7ae4863ed260d169b1d6b06bb1ea2068d036404c7da0` | 0x01000000 |
| `HD_SOD.dll` | 1 451 520 | `8b88e3526e1b37c8e2d92c5a549f0a683c8316caad40c270631f93618530d882` | 0x01000000 |
| `HW_SOD.dll` | 305 664 | `91bafa1754ab053adb8ee4596c5dd4c129f09bccb375f54f45413a79b4243d3e` | 0x10000000 |
| `HW_HOTA.dll` | 159 744 | `2ea93574bce1c381ed07b6a8e4cb7ce560f45b0b196cae3f889204dcc4ccd7eb` | 0x10000000 |

- **Addresses:** eight digits are HD's (in `HD_HOTA.dll` unless a line names another file); six
  digits the GOG `Heroes3.exe`'s (`docs/exe/map.toml`); `H:` and six digits `h3hota.exe`'s, the
  build HD patches under HotA (`E34-installation.md` §1).
- **Labels:** *read* (the code at the address), *inferred* (from what the code reads and passes on),
  *open* (looked for, not found).
- **How it was read:** Ghidra 12.1.4's pseudocode as the way in, function by function, each deciding
  place confirmed in the disassembly (the pseudocode loses register arguments,
  `docs/lanes/battle/exe-decompile-trial.md`). HD's calls into the game were named through the hota
  lane's address map (`docs/lanes/hota/tools/hooks/xmap.py`). The tools and their use:
  `docs/lanes/adventure/tools/hd/hd_read.py`.
- **The hidden parts.** Most of HD's hooks are installed in the clear. Those of the simultaneous
  turns are not: their target in the game is worked out at load. So a handler's address is *read*,
  the game function it stands before *inferred* from its arguments, unless a line says otherwise.
  The five text keys the epic missed (`SimTurnOver`, `SimTurnInterrupted`, `SimTurnSoftLanding`,
  `SimTurnOption`, `SimTurnLoad`) are stored encoded, a small decoder each (0x01198420, 0x01198330,
  0x011987A0, 0x01198250); `SimTurnOption` has none and is unused, the setup shows
  `MO_SimTurnThrough` and `MO_MonthWeakDay`.

## 1. Simultaneous turns (T1)

### 1.1 The mode

- **Under HotA only** (read): every entry asks HD's version variable for 9, HotA's (0x01177EF0,
  0x01178710), and the merge asks HotA's own build number for more than 0x1950. Plain HD has the
  texts and no mode.
- **Who** (read, 0x011775A0): the **humans** of a network game, at least two, in any colours. Each
  has a six-byte record (0x01212070): whether an earlier human exists, whether it takes part, the
  human before it, the human after it, two flags of the day's end. The first human in colour order
  is the **lead** (0x012120AE), and it is treated apart everywhere. A human who leaves is taken out
  of the chain and becomes a computer (0x01182ED0).
- **Computers play after all humans, on the merged day** (read): the last human's end of turn runs
  the game's own `next_player_turn` 0x4C6FE0 (0x0117D1A0), which walks the humans first and the
  computers after them. **That order is the original's, not HD's** (§1.8).
- **The setting** (read): a check box, off by default, and a last day typed as three digits, month,
  week, day (0x0118A8E0 to 0x0118AF50; the field holds three characters), turned into a day number
  by 0x010A07D0 ((month − 1) × 28 + (week − 1) × 7 + day; below 1-1-1: off). The default is day 6.
  The mode runs **through** that day. The host alone opens these options; the day goes to the
  others as message 0x1000.
- **The early end** (read, 0x0118C3F0): a button in the game's options, usable while the last day
  lies ahead; **any player's click is enough**, no one is asked. It takes effect at the next day's
  start (the flag 0x0121206A, read at 0x01178710), never in the day.
- **Once over, it stays over:** a contact or the early end sets the last day to 0. There is no way
  back into the mode.

### 1.2 A day

Each machine plays its own player on its own copy of the day's start, saved as a file at the day's
start. The others' moves are **not shown**: the game's network messages of map moves (0x3FD, 0x3FE,
0x41A to 0x426, 3000) are swallowed while the mode runs, and only the lead's are kept in a list
(0x0117C090). When everyone has ended, the lead passes its game on, and each human after it merges
its own day into what it receives (§1.5), in colour order. The last then runs the computers and the
new day.

### 1.3 Where contact is tested while playing

One function, 0x0117D910 (acting player, owner of the thing touched, a reason number), called from
ten places. Nothing happens unless both are humans of the mode and different; **team is never
asked**, so an ally counts like an enemy, and a computer's thing never counts.

| Reason | Handler | What is touched, whose owner is asked | Before (inferred) |
|---:|---|---|---|
| 1 | 0x0117DBF0 | a hero stepped onto: that hero's owner | `visit_hero` 0x4A2800 |
| 2 | 0x0117DE70 | a battle or visit at a tile where a town's entrance is: the town's owner | a function given the tile, two more values and two flags |
| 2 | 0x0117DF30 | a town entered: its owner | the town's visit |
| 3 | 0x0117DFE0 | a mine, class 53: its owner | `visit_object`, by class |
| 4 | 0x0117DFE0 | a garrison, class 33: its owner | the same |
| 5 | 0x0117DD50 | an action in the open town window: the town's owner | *open*: which action |
| 6 | 0x0117DDA0 | an Inferno's Castle Gate (building 22) that led to another player's town: the new town's owner | `town_screen_proc` 0x5D3240 |
| 7 | 0x0117E850 | two heroes meet: the owner who is not the acting player | the exchange of two heroes |
| 8 | 0x0117DFE0 | a Subterranean Gate, class 103, whose exit (`gate_exit` 0x4CDE40) a hero stands on: the hero's owner | `visit_object`, by class |
| 9 | 0x0117E1E0 | a two-way Monolith whose drawn exit a hero stands on | read: `visit_monolith_two_way` 0x4A8390, left at 0x4A84DC |
| 10 | 0x0117E170 | a one-way Monolith likewise | read: `visit_monolith_one_way` 0x4A8230, left at 0x4A837B |

**What is not tested here**, though owned: the anti-magic garrison (class 219; only 33 is compared),
the abandoned mine (220), dwellings, the Lighthouse, the Shipyard. No spell is tested either. All of
it, and every object without an owner, is left to the merge.

### 1.4 What a contact does

- **The lead touches a later player** (read): the others are told (message 0x1004 with the reason),
  the mode ends, **the lead's action goes on**.
- **A later player touches any human** (read): the action is dropped, the others are told, and its
  day is **taken back at once** (0x01179140): the day's start is loaded, the lead's kept messages
  are played into it, and it plays after the lead as in turn order.
- **Every other later player's day is taken back as well**, whoever touched whom (0x0117B250, case
  0x1004), at the end of a battle or a window if one is open. So with three or more humans one
  contact costs everyone but the lead the day.

### 1.5 The merge, the second test

At the day's end a player merges three saves: the day's start, the received game and its own
(0x01168ED0, one copy of the routine per HotA version). Per player, town and hero the record comes
from its owner's side. For everything else each field is compared: changed on one side, that side's
value; **changed on both sides, a conflict** (0x01218C58), even when both wrote the same value.
A conflict takes back the merging player's day and that of every human after it (message 0x1004 with
reason 0); those before keep theirs.

The merge stands in for a list of shared objects: any map object both players used, both hired from
or both fought at is found this way, late, and paid for with a day played again. The fields that
are merged without the test were not listed (*open*; decisions 5 and 7 replace the merge).

### 1.6 Things without a place

- **The taverns' free heroes** (read, 0x011777C0): each day the lead deals them out. Every free
  hero that all the mode's humans may have and that stands in nobody's tavern goes into a list by
  its class; the lists are shuffled, and the heroes of each are dealt in turn, one per human,
  beginning with a player drawn by lot. HotA may give the list itself
  (`HotA.HeroesEnabledForSimTurnsPools`). The deal is sent to all (0x1006), and while the mode runs
  a player's draws see only its own pool and the heroes in no pool (0x0117D6C0 hides the rest). So
  **the classes are shared out evenly and two players can never draw the same hero**; the price is
  that each draws from a part of the list.
- **Gifts** (read, 0x0117C090): `network_gift_received` 0x406BF0 is still answered at once, so
  resources sent reach the other player in its running day. Its own record is its own side's at the
  merge, so a gift is no conflict. *This is a race:* what a gift can still pay for depends on when
  it arrives.
- **The Artifact Merchants' stock:** no code of its own found; two purchases are the merge's
  conflict (*inferred*).

### 1.7 Saves and loads

A game loaded inside the period plays that day in turn order and says that the mode begins the next
day (0x01177EF0, `SimTurnLoad`), since the others' copies of a day in progress do not exist.

### 1.8 What it means for E33

1. **The original's turn order is humans first, then computers**, each group by colour (0x4C6FE0,
   read again; `E08-adventure-core.md` §3; VCMI's too). **Our engine plays all in one colour
   order** (GAM-TRN-001 says so and left it to the turn groups; no stub was registered). E33's
   decision 9 was taken as "in colour order" with that not on the table: ADV-Q83.
2. **HD's contact list holds three cases the epic did not name:** an ally's town window, a Castle
   Gate into an ally's town, and a gate's or Monolith's exit somebody stands on. All three are
   inside decision 7's wide bound if the bound follows gates, Monoliths and Castle Gates and counts
   the tiles beyond them; T4 and T5 take them in.
3. **HD needs both tests** because its first knows only owners. The bound replaces both: a neutral
   object both can reach is a contact in it.
4. **HD's pools answer T4's first open case** without waiting: a fair deal per day keeps "who hires
   first" out of the draw. The deal changes which hero a player is offered against turn order, so
   it is a rule of the mode, not an invisible repair. T4 weighs it.
5. **HD's gift is the kind of race decision 5 forbids.** T4 proposes the rule.
</content>
</invoke>
<invoke name="Bash">
<parameter name="command">cd /home/claude/gh/t && python3 fn.py ../out/hota_plus.ann.c 0117f6c0 0117f7a0 0117f840 0117f8f0 0117f990 0117fa90 0117fc40 0117fd90 0117ff60 01180200 | cut -c1-180 | head -640
## 2. The timers (T2)

### 2.1 The three kinds

The setup's timer is **Classic** (the original's one turn duration, `docs/epics/E16-timer-survey.md`),
**Casual** (HD's name in the code: chess timer) or **Competitive** (chess timer, second version;
`HD_HOTA.dll` alone, so not in plain HD). The kind is 0x021BA951 (0, 1, 2), its times beside it in
milliseconds. Neither of HD's two runs while the game's `flagged_start` (+0x1F69D, probably the
tutorial) or a second flag (H:69779C, a campaign's by its use, *inferred*) is set.

| Part | What it is | Range (0x010A0140) |
|---|---|---|
| **start** | the time a player has in the bank, given once | 0:30 to 59:59 |
| **turn** | added at each turn | 0:30 to 59:59, never above start |
| **battle** | added at each battle that is not against a human | 0:00 to 59:59 |
| **creature** (Competitive) | for each creature's turn in a battle between humans | 0:10 to 5:00; 2:00 if none is given |

The defaults offered, start + turn + battle / creature (0x010015B1): 12:00 + 6:00 +
2:00 / 2:00; 2:00 + 1:30 + 1:00 / 0:10; 2:00 + 1:00 + 0:15 / 0:30; 8:00 + 4:00 + 1:00 / 1:00; 16:00 +
8:00 + 1:15 / 2:00; 16:00 + 8:00 + 2:00 / 2:00; or the player's own. The last ones used are offered
first.

### 2.2 When each part runs and what refills it

- **The bank** (read, 0x0117FC40, 0x0117FD90, 0x0117F7A0). A turn's limit is the bank plus *turn*;
  what is left at the turn's end is the bank for the next. The bank opens at *start* less *turn*, so
  **the first turn lasts *start*, not *start* plus *turn***. Unused time is never lost.
- **Casual waits for the player:** the clock starts when the "your turn" window is closed
  (`HD+.TimerWaitOk`, set by the kind, 0x01186A70). Classic and Competitive start it with the window.
- **A battle against anyone but a human** (0x0117FF60, 0x01180200): the limit grows by *battle* at
  its start and the clock runs on; at its end what was not used of *battle* is taken off again. So
  the battle's time goes first, then the bank's; none of it is saved up.
- **A battle between humans, Casual:** the original's, the clock stands still and the battle has no
  limit.
- **A battle between humans, Competitive:** the attacker's clock stands still and goes on after it
  with what it had. Each creature's turn has *creature* to itself, afresh (0x0117FA90,
  `next_stack_to_act`); nothing is carried over.
- **A save** keeps the kind, the times and every bank; HD's automatic ones store the running
  player's as it stands plus 5 s (0x01184D80).
- **Simultaneous turns:** each machine runs its own player's clock; several run at once. Taking a
  day back stops it (0x01179140).

### 2.3 What happens at its end

| Where | Classic | Casual | Competitive |
|---|---|---|---|
| on the map | the original's end of turn | the same | the same |
| in a battle against a monster, a garrison, a computer | the clock stands still | **nothing**: never over while the battle runs (0x011804E0), the turn ends after it | **the battle is finished by the quick combat** (0x0117F990) |
| in a battle between humans | no limit | no limit | the creature **defends**; in the tactics phase **the phase ends**; an aimed spell is dropped (0x0117F8F0) |
| a level-up's dialog | the original's (at least 15 s) | **nothing**: the time counts on but is never over while it is open (0x011805A0, 0x011804E0) | at least **7 s**, then the original's choice |
| a question or a message | at least 15 s | at least 15 s | at least **7 s** (0x01180F90, 0x01180FE0) |
| the battle's result | the original's | the original's | 7 s (0x0117F840) |
| a popup held open | stays | stays | closed (0x01180D40) |

### 2.4 Beside the server's clock

`h3-protocol`'s `session/game/clock.rs` as built (SRV-Q31 to SRV-Q33, MCL-Q168) has a turn's timer,
started afresh each turn and waiting for the client's word; the level-up's time; and Fischer's clocks
for a battle between players, off by default.

| Point | The server today | For HD's kinds |
|---|---|---|
| Time saved from turn to turn | none | a bank per player, in the state the journal restores |
| The turn's limit | the offer's duration | bank + *turn*; the first turn *start* |
| A battle against no human | the turn's timer runs on | the same with *battle* first; at the end of it all Casual lets it run, Competitive plays it out (which the server does today) |
| A battle between players | Fischer's base and increment, or none | Casual none; Competitive a fresh time per creature's turn, its end a Defend, not the computer for the rest |
| The attacker's timer in it | stopped | the same |
| A level-up | every other timer stops, 60 s | Casual: the owner's time counts on, the dialog has no end; Competitive: 7 s at least. **Several players at once:** it can no longer stop everybody (E33 M2, GAM-DEC-002) |
| The start of the turn | waits for the client's word, at most 15 s | Casual the same, but without an end |
| Several clocks at once | a timer per player exists | needed as it is |

**What M3 has to build:** the bank and its place in the journal; *battle* taken first and given back;
the time per creature's turn with Defend and the end of the tactics phase; a setup choice of three
kinds with the times and their ranges. **To decide at T6:** whether a level-up under Casual may stand
without an end in a hosted game (HD's does; the server's 60 s would bound it), and whether a player
who never closes the "your turn" window may hold up the game (HD's Casual lets him; the server's 15 s
does not).

## 3. The Tournament Rules and the start options (T3)

Addresses here are `HW_SOD.dll`'s, plain HD's, unless a line names `HW_HOTA.dll`. It is a mod of its
own beside HD ("HW rules"), by its content the rules of the HeroesWorld forum's players in code. All
its hooks are in the clear, so the game function each stands before is *read*. Everything is kept as
one word of bits, saved with the game (0x10001DE0).

**The forms** (ADR-0031): an **option** is a choice of the setup (point 5); a **switch** a rule's
variant (point 4). Proposed: `Tournament Rules` is **one** option, as in HD, whose single rules are
switches that it turns on together, so a setup may later name them singly. **None of them needs
HotA's content.** "Under HotA": what `HW_HOTA.dll` keeps of a rule.

### 3.1 The Tournament Rules (one check box)

| Rule | Condition and numbers | Read at | Under HotA | Owner | Form |
|---|---|---|---|---|---|
| **No hit and run** | the attacker may not retreat or surrender in round 1 once it has cast a spell, when both sides have a hero and both players are human; the defender may | 0x10003F10, 0x10003E40; a computer's quick battle 0x10003DA0 | kept | battle | switch |
| **Dimension Door** | one cast a hero and day at every level; at Expert two on XL with an underground and on every larger map | 0x10002810 | kept | adventure | switch |
| **No Dimension Door, Town Portal, Fly on small maps** | size 72 (M) or less | 0x10002810, 0x10002A90, 0x10002C50 | no | adventure | switch |
| **High spells from scrolls** | a spell of level 4 or 5 that the hero has from a worn Spell Scroll alone needs a Mage Guild of that level, built by its **team** at any time in the game or taken with a town; a worn tome of its school lifts it, for level 5 the Spellbinder's Hat too. In battle and for the three map spells | 0x10002720, 0x100031D0 | no | adventure and battle | switch |
| **Chain Lightning and Inferno of their specialists** | on M or less, between two humans' heroes, a hero whose specialty is that spell needs the guild of its level, or two Mage Guilds of level 3 where its team's towns are Strongholds and Fortresses alone | 0x100031D0, 0x100025D0 | no | battle | switch |
| **No digging before month 2** | the key and the button | 0x10003CF0, 0x10003B00 | no | adventure | switch |
| **Closed objects** | Cartographers (class 13) and Hill Forts (35) are not entered | 0x10003760, 0x100037E0 | no | adventure | switch |
| **Monsters never join** | neither free nor for gold; they flee or fight | 0x10003860 | kept, but for monsters with a mark of their own (*open*: which) | adventure | switch |
| **Buildings barred** | Necropolis: the Necromancy Amplifier (21), the upgraded fourth dwelling (40); Conflux: the upgraded first, sixth and seventh (37, 42, 43) | 0x100043A0, 0x10004460 | no (the version test at 0x10014FE0 is never met) | town | switch |
| **Creatures barred** | Vampire Lord (63), Sprite (119), Magic Elemental (121), Phoenix (131): not hired (in a town, *inferred*: the dialog's flag +0x90), not upgraded to | 0x10004F10, 0x10004BA0 | no | town | switch |
| **Necromancy raises Skeletons alone** | whatever the Cloak of the Undead King would give; without the skill the Cloak gives nothing | 0x10005700, 0x10005730 | no | `h3-heroes` | switch |
| **Isra and Vidomina** | heroes 69 and 78 are not offered Necromancy at a level-up while their skill levels sum to less than 23 (all others Expert) | 0x100042B0 | no | `h3-heroes` | switch |
| **The poorest start** | a human at Impossible starts with 5 ore and 2 500 gold (0 and 0 without the rules) | 0x1001BD30, 0x10020FE0 | amounts of its own (`HW.patch.start_res_*`, not read) | adventure (setup) | switch |
| A reminder of the red rush | text alone, in a new week, on maps up to XL without an underground | 0x10003980 | no | a client | – |

Off on **mirror templates** (HD's own symmetric maps; the bit 0x1004A491): the small maps' spells and
the barred buildings and creatures.

### 3.2 The start options, one check box or button each

| Option | What it does | Read at | Owner | Form |
|---|---|---|---|---|
| **Coin flip** | a button of the host: 0 or 1 at random, told in the chat | 0x1002EE10 | server and client | a message; no rule |
| **Gold transfer** | an amount per player, plus or minus, on its starting gold (*inferred*); meant for bids on colour or town | 0x1002C470, 0x100302D0 | adventure (setup) | option per player |
| **Random town** | a button: a town at random among those not struck out (nine marks) | 0x1002EE10 | setup | the draw is the server's |
| **Random against random** | the same for both players at once | 0x1002DA30 | setup | the same |
| **Objects banned** (random maps only) | Obelisks, Cartographers, Hill Forts, Trading Posts: the generator does not make the object's kind (five patches in `rmg_object_generators_create` 0x538B10) | 0x1001BD30 | rmg | options of the generator |
| **Always the second dwelling** | the start's chance for the second dwelling, at 100 | 0x1001BD30 | town (setup) | option |
| **Always the second stack** | the chance for a starting hero's second stack (88) at 100; a bit for the third (25) exists without a check box | 0x1001BD30 | adventure (setup) | option |
| **Mage Guild rebuilt** | in an own town that has not built today and has its guild at the highest level: a level is chosen, its price paid again, its spells drawn anew; it is the day's build. A second box adds the Tower's Library | 0x100312F0, 0x10030D80 | town | option |
| **Wars of Mages** | the starting heroes are of magic classes alone; a hero of a might class stops at level 5; Orb of Inhibition (126) and Recanter's Cloak (83) are not on a random map | 0x1002B870, 0x1002B600, 0x1002B940 | adventure (setup), `h3-heroes`, rmg | option |

`HW_HOTA.dll` has the coin flip, the gold transfer, both random towns and nothing else of this table.

### 3.3 What the communities play by

- **HotA's own rules** for its lobby (<https://h3hota.com/en/rules>, retrieved 2026-12-29)
  keep of all this the **Dimension Door limit** and add zone rules of single templates (no passing
  guards by spell or wings), which no code checks. **Allowed there:** hit and run, monsters joining,
  Cartographers, Hill Forts, the Cloak, any scroll, digging, all upgrades, Necromancy of Isra and
  Vidomina, the red rush. So `HW_HOTA.dll`'s hit-and-run bar is stricter than they are.
- **The SoD players' rules** (HeroesWorld's forum, thread 10593; the page now redirects, seen in a
  search's excerpt alone) name the hit-and-run bar for the attacker, Dimension Door once a day and
  twice at Expert on XL with an underground, Cartographers and Hill Forts closed: as `HW_SOD.dll`.
- **Simultaneous turns** in HotA's lobby run through 1-1-3 to 1-2-2 by template, may be ended early
  or **prolonged** by agreement, and forbid the later player to save by hand. HD has no way to
  prolong them; decision 16's "whole game" makes it needless.

### 3.4 For M5 and M6

1. The switches of §3.1 by lane: adventure nine (two of them in `h3-heroes`), town two, battle two
   and the scroll rule's half. The engine refuses each, the client says why.
2. **To decide at T6:** all of §3.1 as HD's one check box, or HotA's short list (hit and run,
   Dimension Door) as a second choice beside it. Recommended: both, since the players of HotA and
   of SoD play by different ones, and the switches make the second free.
3. **Not worth building** (the agent's view, for T6): the third stack's bit, the reminder text, the
   Tower's Library box alone. The coin flip needs no rule.
4. `HW_HOTA.dll`'s mirror maps (`HotA.Mirror…`) are templates' business, not E33's.
