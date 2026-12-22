# E24: open questions where ours is not the original's yet

2026-12-22, from `docs/OPEN-QUESTIONS.md` at 7404be8fe8. Most visible first. The rule: build the original's, unless it is a slip, an exploit, a security matter, or a case the original does not have.
**43 questions: 30 Original, 1 split (Q152), 12 Keep ours.** "Needs engine" or "needs server" means that the client is not told the fact today.

| MCL- | The original | Ours now | Recommendation | Size | Work of |
|---|---|---|---|---|---|
| Q87 | A click or key during a hero's walk stops it after the current step. | The walk always runs to its end. | Original (you said so on 2 December) | needs server (engine's half done) | last task |
| Q39 | Each step lifts the fog around it and takes its movement points. | The whole walk's fog lifts at the first step; the points fall at the last. | Original | needs engine and server | last task |
| Q88 | A click on any reachable tile shows the path, later days in red, and keeps it for the next days. | Only tiles reachable today give a path. | Original (you said so on 2 December) | medium (engine's part done) | last task |
| Q168 | Your turn's time starts when your screen begins your turn. | It runs while you still watch the others' walks or a battle's result. | Original: the server waits for your screen, 15 s at most | needs server | M8 |
| Q167 | "Your time has expired" never costs time: the next turn starts only after the box closes. | On a server your next turn's time can run under the box. | Original: solved by Q168, the box keeps its OK or 15 s | needs server (with Q168) | M8 |
| Q96 | Each battle draws one of 8 opening sounds and one of 4 tracks. | Every battle opens with the same sound and the same track. | Original | small | last task |
| Q42 | A second visit to a Learning Stone, Star Axis, Library and the like says "already visited"; the Library also refuses low levels. | Nothing appears. | Original | needs engine | last task |
| Q40 | An ordinary week's and month's name is drawn at random. | The names come in a fixed order. | Original, the same name for all players | needs engine | last task |
| Q37 | The cursor shows the days to a far tile and swords over a defended town; a visited bank's hint names its guards. | None of these three (the swords beside monsters are built). | Original | needs engine | last task |
| Q44 | An enemy hero is seen stepping out of the fog and back into it. | He appears on his tile, and stays standing where he was last seen. | Original | needs engine | last task |
| Q58 | Heroes on the map face the way they last moved. | A hero whose move you did not see faces right. | Original | needs engine | M8 |
| Q43 | On a computer's turn the hourglass fills as its heroes use up their movement. | It rises one notch for each step you see. | Original, sending only the glass's level, no numbers | needs engine and server | last task |
| Q45 | On a computer's turn the view goes to each of its heroes in sight, even one that stands still. | Only to heroes that walk. | Original | needs engine | last task |
| Q46 | A computer's hero taking something beside him is shown: view, turn, fading, sound. | The object is just gone at the next turn shown. | Original | needs engine | last task |
| Q171 | A hero with many spells acts at once in battle. | Over a server he waits, about two seconds with twenty spells, each turn. | Original: no wait | needs server | M8 |
| Q49 | A map battle's obstacles depend on the tile: the same place, the same battlefield. | Other obstacles, drawn by our engine. | Original, the obstacles only, never the dice | needs engine | last task |
| Q63 | Monsters asking gold to join name their exact number. | The box names the lowest number of their size word (20 where 35 stand there). | Original | needs engine | last task |
| Q48 | A freed abandoned mine names its real resource. | "Abandoned Gold Mine, 1000 gold" over a picture of wood. | Original | needs engine | last task |
| Q85 | A looted bank's box names the strongest guard you beat. | It says "creatures". | Original | needs engine | last task |
| Q310 | The Thieves' Guild shows each computer's style: Warrior, Builder or Explorer. | A computer's line is empty; humans show "Human". | Original, once computers have a style | needs engine | M7 |
| Q152 | A human leaves in a battle: as attacker his turn is undone and replayed by the computer; as defender he counts as retreated. | The computer fights on for him. | Defender: Original. Attacker: keep ours, exploit (quitting takes a lost battle back) | needs server | M8 |
| Q172 | No such case: a lost machine never comes back. | Back after a restart, your open level-up or chest is answered for you. | Original's rule: show the box, the player chooses | medium | M8 |
| Q108 | Enter on the map moves the view, probably to the selected hero (recorded, not read). | Nothing happens. | Original | small, after a reading | last task |
| Q78 | After a battle the map's track starts from its beginning (your ear; other cases unknown). | It goes on where it stopped. | Original, after one more listening | small | last task |
| Q38 | Some maps' starting town list has another order (Hoard's Red: Fortress before Castle). | Always the map's order. | Original | small, after a reading | M7 |
| Q100 | A colour marked computer-only can never be a human's. | Refused on the scenario screen, still allowed in a server game made without it. | Original | small, in the server | M8 |
| Q92 | The Swan Pond's box shows first; the movement bar empties when it closes. | The bar is empty already under the box. | Original | small, with Q39 | last task |
| Q82 | A hero's walking pose at a hot seat's turn start and after unseen moves (not read). | Another pose in some of these moments. | Original | small, after a reading | last task |
| Q81 | After a hot seat's battle the water moves on 10 to 30 ms later than after other battles. | One timing for all. | Original, if a reading confirms it | small, after a reading | last task |
| Q83 | Attacked by a computer, you can use Auto Combat. | Greyed, but only in our recorded test games: their computer counts as human. | Original | small, in the server | last task |
| Q41 | A chest's box shows both amounts, gold and experience. | Right in play; in a replayed record the part not taken has no amount. | Original | small | last task |
| Q146 | A machine that loses its connection says so and leaves the game. | A line in the chat; the client reconnects by itself, and you play on. | Keep ours: no such case | none | M8 |
| Q147 | In a battle the news of a lost connection is thrown away: you fight on against nobody. | It reconnects in a battle too. | Keep ours: slip (the game hangs) | none | M8 |
| Q126 | Search joins the first game found at the address. | Search lists that server's games; you pick one or host. | Keep ours: no such case (a machine had one game, a server many) | none | M8 |
| Q128 | Without a network the Multiplayer dialog closes. | With the server down it stays open, so that you can search another. | Keep ours: no such case | none | M8 |
| Q131 | "ping" in the setup's chat is answered by every other player's machine. | One answer, the server's, under your own name. | Keep ours: no such case, as you chose for the map's chat (Q106) | small: name the server | M8 |
| Q140 | Chat lines sent while guests wait at Begin are lost; the map's chat starts empty. | Those lines open the map's chat. | Keep ours: no such case (you kept these lines, Q117) | none | M8 |
| Q105 | On another's turn your town hall marks what that player can afford. | It marks what you can afford. | Keep ours: security (it shows his treasury) | none | M8 |
| Q30 | The new day's sound starts twice at once, so it is louder. | In play it starts once. | Keep ours: slip | none | last task |
| Q95 | Switching windows at the wrong moment leaves the old music on for a whole battle. | The new track always comes. | Keep ours: slip | none | M8 |
| Q93 | Under a map's level limit the Sirens' box promises more experience than the hero gets. | It names what he gets. | Keep ours: slip | none | last task |
| Q302 | A "%" in a town's name comes out garbled. | The name as the map gives it. | Keep ours: slip | none | M7 |
| Q177 | No such case: a dropped player is gone for good. | Each drop and return is a chat line, however often. | Keep ours: no such case | none | M8 |

## Unsure

- **Q152:** the split is mine. The entry recommends ours for both; ending the battle as the defender's retreat gives the attacker a cheap win, as in the original.
- **Q37:** the swords tell an enemy town is defended even when you have no other means of knowing; I count it as known play, not as a leak.
- **Q44:** the server must name one tile that you do not see; the original shows the hero there, so I count it as no leak, but it changes a binding decision (ADR-0016).
- **Q131:** the server could pass the ping on to the others, so the original's could be built (needs server); I followed your answer to Q106.
- **Q92:** the entry calls it a missed redraw; every other such place also changes the bar after its box, so I read it as just how it is.
- **Q93:** if you see the number as the lost troops' worth and not as a promise, it is the original's (needs engine).
- **Q78, Q81, Q82, Q108, Q38:** what the original does is not fully known; a listening or a reading comes first.
- **Q172:** no original to copy; I applied its rule that the player always chooses.

## Left out

- **Ours is the original's already:** Q29, Q31, Q32, Q33, Q34, Q35, Q70, Q71, Q72 (its doubled sound goes with Q30), Q73, Q74, Q76, Q77, Q79, Q80, Q86 (the floor at 0, built since), Q109, Q122 (the original's words, with the server's address), Q123, Q124, Q125, Q127, Q130, Q174, Q301.
- **No difference a player sees** (where a fact or a text comes from): Q59 (its visible part is Q42), Q64, Q68, Q69.
- **By the brief:** Q178; Q200, Q201, Q202, Q205 to Q211, Q214, Q215, Q255.
- **Answered since:** none of the 43 is in `QUESTIONS-ANSWERED.md`, here or on the M6 branches.
