# Hand test m6b: two players meeting, gifts, and waiting for sounds (E24 M6)

Six parts, about 15 minutes. You can do each part alone, on another day too. Every step was played in the
sandbox before. Please look for what it cannot show: two real windows side by side, your sound, and how it
feels.

**Start:** unzip the folder `m6b` anywhere. Parts 1 to 3 are `m6b-net.cmd`, part 4 is `m6b-sounds.cmd`, part 5
is `m6b-sounds-off.cmd`, part 6 is `m6b-start.cmd`. Your game is taken from `D:\Heroes3\HoMM 3 Complete` and
only read. Another folder: `m6b-net.cmd "X:\folder"`, and so for the others.

**If Windows asks:**

- "Windows protected your PC": press "More info", then "Run anyway".
- The firewall, about `m6b-server.exe`: press **Cancel**. The kit's server talks to your own PC only, so the game
  works all the same. The question should not come at all; if it does, please note it.

**Good to know:** Escape on the map leaves the game, with no question. To begin again, start the `.cmd` again:
the same game begins anew.

**Results:** put an x or a few words after each "Result", then send this file back. Send the folder `out` too when
something was wrong.

---

## The two windows (for parts 1 to 3)

Start `m6b-net.cmd`. A small black window opens, then two games, one on top of the other. Leave the black window
open.

- **Red's window** has red frames and "Red" in its title. It is Red's turn all the time. Red has the heroes
  **Orrin** and **Rion**.
- **Blue's window** has blue frames. Blue only waits. Blue is Red's ally and has the hero **Mephala**.

Put them side by side: click Red's title bar and press **Windows key + ←**, then Blue's and **Windows key + →**.

**To change windows, always click the other window's title bar first.** A first click inside it may do nothing but bring
it to the front. Only the window in front has sound.

At the end: close what is still open, then Escape on the map, in both windows. Then press a key in the black window.

## Part 1: the meeting (4 minutes)

1. **Red:** click Mephala, the blue hero to the right of Orrin, twice. Orrin walks to her.
2. **Red:** take the axe from Orrin's hand and move it about. Look at Blue's window. Then put it into Mephala's
   empty hand.
3. **Red:** click Orrin's griffins, then an empty place in Mephala's army. Now try to take her bow, and her
   centaurs.
4. **Red:** press the button "Receive From Ally" at the top.
5. **Blue:** give Orrin the sword from Mephala's backpack, into his empty hand, and her centaurs, onto an empty
   place. Then press the button.
6. **Red:** OK.

*See:* the meeting opens in **both** windows. The big arrows show who may give: to the right it is Red, to the left it is
Blue. The button works only for the one who may give. While the axe is on the pointer it is gone from Orrin's hand in
Blue's window too. Each gift shows at once in both windows. You can give, but never take. At the end both windows
show the map.
*Hear:* Orrin's horse, and a click at the button.

Result: ok

## Part 2: a window in the way, the chat, a third hero (4 minutes)

1. **Blue:** click Mephala's picture at the right. Look at the map, then click the picture again: her hero screen opens.
   Leave it open.
2. **Red:** click Mephala on the map, twice.
3. **Red:** press **Tab**, type a few words, Enter. **Blue:** the same.
4. **Red:** click Orrin's portrait at the top, then **Rion**, the second picture at the right. Put his helmet into his
   backpack. OK.
5. **Red:** press "Receive From Ally". **Blue:** take the helmet from Mephala's backpack, keep it on the pointer, and
   press OK.
6. **Red:** take the ring from Orrin's backpack, keep it on the pointer, and press OK. Click Orrin's picture at the
   right: his hero screen. Close it with OK.

*See:* at 1, after the first click, the map shows both heroes, each in its own place. At 2 Mephala's screen closes by
itself and the meeting opens. At 3 each line shows in both windows, in green, between the two armies. At 5 only
Blue's meeting closes, and Red may give again. The helmet is back in Mephala's backpack. At 6 the ring is back in
Orrin's.
*Hear:* a short sound at each line you type.

Result: ok

## Part 3: gifts (2 minutes)

1. **Blue:** click the town's picture at the right, twice: the town opens. Leave it open.
2. **Red:** open the town Kingsbridge the same way. Click the market (the coloured tents), then the button at the lower
   left with the giving hand.
3. **Red:** click the gold, then Blue's flag, then the button with the growing bars (all of it), then the handshake.
4. **Blue:** press OK on the message.
5. **Red:** send the wood the same way. **Blue:** touch nothing for 15 seconds.

*See:* "Red sends you a gift" comes at once, over Blue's open town. Blue's gold and wood at the bottom change only as
the message closes: 20000 becomes 40000, 20 becomes 40. The second message closes by itself.

Result: ok

## Part 4: the game waits for its sounds, as the original (`m6b-sounds.cmd`, 2 minutes)

One window, two players in turn. Please turn your sound on.

1. Press OK on "Red's turn" **as soon as you see it**: the fanfare starts with the box, and once it is over there is
   nothing to wait for. Click about on the map at once.
2. Press **C**, click *Fly*. Click the grass at once.
3. Click the town's picture at the right, twice. Click the building at the far left, then the Tavern, then
   build it. Press OK at the lower right at once.
4. Press **E**, OK. OK on "Blue's turn", quickly again.

*See and hear:* each time the game stands still until the sound is over, and your click is answered after it: up to four
seconds after "Red's turn" and "Blue's turn" (the screen stays dark), one second after Fly, two after the Tavern.
*Please judge:* does a wait end with its sound, not before and not long after?

Result: ok

## Part 5: the same without the waits (`m6b-sounds-off.cmd`, 2 minutes)

The same steps as part 4.

*See and hear:* the same sounds, but the game answers at once and the sound plays on.
*Please judge:* does this feel like the HD version you know? Which of the two do you want for yourself?

Result: ok; town build apparently now waits for animation, which is almost as long as the sound

## Part 6: a combination completed at the start (`m6b-start.cmd`, 1 minute)

1. A question comes over the loading picture. Press OK.
2. On the map, click the first hero's picture. Then Escape, Escape.

*See:* the question names the Elixir of Life. The loading bar goes on after your OK. The hero wears the Elixir.
*Hear:* the click of the OK. There is no music before the map.

Result: as described, but this seems to be a bug in the original; the quesiton should only appear inside the game, at the start of the player's turn

---

**What we could not compare:** we have no recording of a network game of the original. The meeting, the gifts and the
chat (parts 1 to 3) are built from reading the original program. If you remember something otherwise, please write it
down. The same goes for the place of the wait after a building in part 4.

**Known, and it will change:** today Blue's view follows Red's hero as he walks. Later your view will stay where you
leave it, and the others' moves are shown at the start of your turn.

**Not built yet, no fault:** the options, the kingdom overview, the quest log and the adventure options (nothing
happens, or a box says so).
