# M8's review list (E24, live play against the server)

For the user at M8's closure (T9). Read at `master` b86ddf6: design-m8 §8.2 to §8.44, the stubs
`MCL-STUB-27` to `-41`, the open MCL-Q94 to Q117. T7b3 to T7e (the entry) and T8 (drops, leaving,
the end) are being built and add their own items.

**How to read it.** Each item: what the player or the operator meets; the original's; what was
chosen; where; the recommendation: **accept**, **worth a look** or **better changed**. The eight
marked **[LOOK]** are the ones to read. "Read in the code" marks a gap this list found that no stub
or question names yet; none of them was run.

**Not on it, because you decided them:** the map from the host, each seat told only what it
discovered; the turn's timer running on in battles against monsters and the chess clocks between
players (SRV-Q31 to Q33); battle and level-up times shown as warnings only; the others' walks
waiting behind an open screen (MCL-Q104); Next Hero (Q101); the chat, its ping and names (Q102,
Q106, Q107); Auto Combat by the server and its question at a run-out (Q98, Q110 to Q112); the
host's list relayed and the host's role passed on (Q113, Q114).

## 1. The map from the host (4)

1. **A host's map file's limits.** 1 MiB packed (16 MiB unpacked), sent within 60 s, one upload per
   address and four per server; a refusal names its kind only. The original sends any map it has.
   The largest real map seen is 480 KB. §8.6, §8.7, §8.10. *Accept.*
2. **What the guests see of the host's maps.** The host's word (name, size, players, conditions,
   description) until Begin, when the server compares the uploaded file and refuses another map.
   Not compared: the heroes offered, so a false list can show a wrong offer, never start a wrong
   game. §8.42, §8.43. *Accept.*
3. **What becomes of a custom map.** After the game its players can fetch the file; for a game open
   to spectators anyone can, beside the public replay (a game begun from the setup starts closed).
   Shipped maps are never served, but they are known by a table of 161 files: HotA's 70, or a
   shipped map saved again, count as custom. §8.9, §8.10. *Accept; HotA's maps into the table before
   their format imports.*
4. **No random map from the network screen.** The original's host can set one up and generate it at
   Begin; ours waits for the generator in the shell (E14). §8.42, §8.44. *Accept for M8.*

## 2. What a seat is told (4)

5. **[LOOK] Signs, bottles and map events are silent.** Stepping on a Sign, taking an Ocean Bottle or
   setting off a map's event shows no text in play, in the hot seat too; the original shows a box.
   The server has sent these texts since T3b, but the client does not read them (read in the code;
   only the event has a stub, `MCL-STUB-14`). §8.12. *Better changed.*
6. **The map's texts bounded.** Each cut at 4 KiB, and past 64 KiB in one message the rest are left
   out (the longest shipped text is 1.3 KB). A guards' question names its guards only where the
   original's does, a guarded artifact without a text. §8.12. *Accept.*
7. **Another's hero coming into sight** faces right until its first step; one that teleports into
   sight appears only at its next step; one whose type is not told is not drawn. The original draws
   each at once as it stands. §8.21, MCL-Q53. *Accept; the teleport later.*
8. **Every server game looks like a SoD map** on the hero screen (background, fifth misc slot), an RoE
   or AB map too, since the wire does not name the map's edition. §8.19. *Better changed (small).*

## 3. The others' turns (5)

9. **The look of another player's turn.** The cursor stays shown while a hero walks in sight; a
   computer's turn puts no shield over the minimap (the original does); the turn's panel and the
   computers' music stay on when you select a hero or a town, on a human's turn too. The rest is not
   read for a network game. §8.20, §8.24. *Accept; compare when two originals run (the kit
   `m8-net`).*
10. **Your screens on another's turn.** As the original's, the changing controls off, but: a town
    opened shows no visit's boxes, an army slot's press does nothing, and the hall marks what *your*
    treasury can pay, where the original uses that of the player in turn (MCL-Q105, open). §8.26,
    §8.27. *Accept; MCL-Q105 (a), the original's would leak another's means.*
11. **Allies.** An ally's meeting does not open its exchange screen on your machine, and an ally's
    town clicked on another's turn is not selected; the original does both. Not on the wire yet.
    §8.24, §8.25, §8.28. *Accept for M8; give it a stub.*
12. **The hot seat's replay of the others' moves** (your MCL-Q97 (b); the original replays nothing).
    After the cover, played as a computer's turn: its walk speed, its music, the busy cursor, hidden
    by Blackout Computer. design §5.50. *Accept.*
13. **When the view opens.** `connect`'s window is black until every human has joined; a view opened
    in the middle of another's turn shows no "It's X's turn." line. §8.23, §8.30, §8.34. *Accept; T7e's
    waits replace the black.*

## 4. The clock (5)

14. **[LOOK] Turn time spent before you can play.** The server starts your turn when the one before
    ends. If the others were quick, your own "time has expired" box (15 s) and their walks still
    playing come off your next turn: 45 s of 60 were left in the runs. After a battle between two
    players the result window's time counts too (the original's pause holds through it). §8.31, §8.35,
    §8.37. *Worth a look: suggested, your next turn closes the expiry's box; the server's timer waits
    for the result window's OK, at most some seconds.*
15. **[LOOK] A screen left open in your own turn.** It stays open when the time runs out, its commands
    then refused, the expiry's box only at its close; the original closes it at once. And after 5
    minutes in one without a command the server closes the connection, since no keep-alive goes out
    there. §8.25, §8.33. *Better changed: read the server under these screens as on another's turn.*
16. **Battle clocks as warnings** (your choice; the original has no battle clock). In the battle's log,
    for your own side only: 2.2 minutes, 44 seconds, 9 to 1 of the default 3 minutes (plus 10 s a
    command), the last ones again after a gain; one line of our own words at the end. §8.37.
    *Accept the schedule and the words.*
17. **A level-up's 60 s.** Its warnings use the turn's words ("… remaining in your turn"), sound at
    their time and are seen only once the dialog closed; at the end it closes with the server's choice
    and no box. This time and the battle's are the server's rules': the setup, as the original's, has no
    place to set or show them. §8.38, §8.43. *Accept; T7d could write them in the setup's chat.*
18. **Waiting for another's level-up.** The original's box with a creature walking in place, built from
    a reading only; the creature is another one each time, as the original's (MCL-Q109, open). §8.38.
    *Accept; MCL-Q109 (a).*

## 5. The chat (4)

19. **[LOOK] No chat in a battle.** Nothing can be typed or read there; the others' lines show when the
    map returns. The original's battle screen draws the chat and has an edit line of its own
    (`chat_draw` 0x553D00, `combat_dialog_create` 0x4721D0, in part inferred); it freezes the chat only
    while a battle starts, not "through a battle" as §8.30 and §8.37 say (read in the code and the
    address map; no stub). In a duel both players sit there for
    minutes. *Worth a look: at least the lines in the battle's log, as the clock's warnings go.*
20. **The chat's rules.** 1 to 126 characters, no control characters, seats only (no spectators); never
    recorded, not told again after a re-join, bounded only by the message rate; no whisper in the
    setup. `MCL-STUB-36`: no cheat codes in a single game, an overlong line drawn cut, long lines
    counted as one. §8.29, §8.30, §8.42. *Accept.*
21. **Names after a restart.** From T7 the chat uses the setup's names, but only each client keeps them:
    a client started again shows the colours' names. §8.44, MCL-Q107. *Better changed (small): the
    server keeps the names.*
22. **Enter on the map** with nothing open does nothing; the original's moves the view, probably to the
    selected hero (recorded, not read; MCL-Q108, open). §8.30. *MCL-Q108 (a): read and build it.*

## 6. Drops and the connection (3)

23. **[LOOK] Each command holds the window for a round trip.** A walk, a purchase or a battle's action
    waits for the server's answer with the window standing still: unnoticed on one PC, felt at 100 ms
    or more, up to 60 s on a line gone silent. The design notes it "not asked"; it goes against "no
    freeze". §8.19. *Worth a look: accept for the kit `m8a`, better changed before play over the
    internet.*
24. **A lost connection** ends the window's play today; only the tests' planned drop re-joins, never
    inside a battle (`MCL-STUB-32`), nor when the server cut the seat's record meanwhile
    (`MCL-STUB-38`: every 512 KiB, about 16 days of Judgement Day). The others are told nothing (the
    original writes it in the chat); after 5 minutes the computer has the seat for good (SRV-Q39,
    yours). §8.18, §8.28, §8.32. *T8's; judge with its list.*
25. **[LOOK] No Save, and a game left is lost after three days.** A server's game has no Save and no
    Restart: it pauses 30 minutes after everyone left, any seat resumes it, and after 72 hours it is
    void (`empty_game_ms`, `paused_game_ms`; the server lane's defaults). The original's players save
    and go on weeks later. §8.19. *Worth a look: suggested 30 days or more by default.*

## 7. Battles (5)

26. **[LOOK] An attack from right beside you ends the game's window.** An enemy hero that attacks without
    a step in sight that turn, or that you never saw, stops play with an error (`MCL-STUB-39`; it
    happened in a runner's first try). Heroes ending their turns side by side are common. §8.36, §8.38.
    *Better changed, before the hand test.*
27. **You are attacked while waiting.** No box and no cover: the map switches to the battle at the walk's
    end (the original shows none before it either; its defender's side is not read). A battle already
    over on the server is still played to you. §8.36. *Accept; compare when two originals run.*
28. **Auto Combat over a server.** The surrender offer's time running out retreats (you had said yes to
    leaving); after a server's restart its question may come once more in the same battle; off between
    two humans, as the original's. §8.39. *Accept.*
29. **Quick Combat.** The result window over the map has an empty place where the original plays its clip
    (`MCL-STUB-41`); a hot seat's record lacks the question (`MCL-STUB-40`); the arrow cursor under its
    boxes. The rest of the window compares exact. §8.39. *Accept; the clip worth building later.*
30. **Two sounds still open from M5.** Every battle starts with the same sound and track, where the
    original draws them (MCL-Q96); a track asked for as the window loses the focus still comes, where
    the original goes back to the old one (MCL-Q95). *Q96 (a): vary them, better changed; Q95 (a):
    accept.*

## 8. The setup and the entry (7)

31. **A new guest has no colour** until the host gives one; the original's host gives the first free
    human colour at once when the advanced options are open. §8.41, §8.42. *Better changed in T7d (the
    host's client can send it).*
32. **A guest's town, hero and bonus** show once the server has checked them, a round trip later; a hero
    another colour picked is refused. The original applies them at once and trusts any machine. §8.41,
    §8.42. *Accept.*
33. **What starts over.** Another map or list, or the host's leaving, sets every town, hero and bonus back
    to Random and the handicaps to none; colours stay where the map allows them. A guess at the
    original's order. §8.42. *Accept until the kit `m8-net`'s pictures.*
34. **Leaving and Begin.** A dropped connection leaves the setup, with no seat kept. At Begin a guest
    without a colour is sent away (the original's), colours nobody holds are the computer's. A line lost
    just as the game starts leaves that seat to the computer after 5 minutes. §8.42, §8.44. *Accept.*
35. **[LOOK] Three open questions for the screens being built now.** MCL-Q115: the session lost in the
    setup, (b) a box and the main menu (the original ends the program). MCL-Q116: passwords, (a) the
    field shown but unused, the list's selection kept by game. MCL-Q117: a guest's chat line during
    Begin's wait, (a) kept and shown after (the original drops it). §8.40. *All three as recommended;
    please answer now: T7c to T7e build them.*
36. **A computer-only colour as a human's seat** (MCL-Q100, open). The setup now refuses it; a game made
    without the setup (command line, the server's own maps) still allows it. *(a): refuse it there
    too.*
37. **Rule sets and names.** A host plays under one of the server's rule sets, but the original's Host
    dialog has no place to choose one; T7c must settle it. A game's and a player's name have 1 to 19
    characters; two alike are allowed. §8.8, §8.42. *Accept with the first listed set taken.*

## 9. The server's operator (3)

38. **60 seconds to pick a game.** A connection in no game is closed after `lobby_timeout_ms`, whatever it
    sends: a person reading TCP/IP's list or filling the Host dialog for a minute loses it (read in the
    code; E16's default, set before people browsed). The 5-minute idle limit holds in the setup too. Not
    in the design. *Better changed: some minutes, counted from the last message, or T7c dials again.*
39. **A setup's bounds.** 4 hours without Begin ends it; 512 maps in a list; it counts among the 16 games
    of the server and the 2 of an address; a restart ends it (never journaled). §8.42. *Accept.*
40. **The rules for hosts' maps.** With none configured no one can host. Monsters and computer colours see
    only their own side by default, where the hot seat's and the original's see all. Fixed seeds are for
    tests (a warning at the start). A rule set taken away or a stored map lost voids its games at the
    next restart or resume. §8.2, §8.6, §8.17. *Accept.*
