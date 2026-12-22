# E24 M6's review list, final (for `docs/epics/E24-map-client.md`, "## Review lists")

Compiled 2026-12-22 from the draft of 2026-12-21 (`master` at 21a32310a), the fixers' reports F1 to
F5 and the design notes' §6.41 to §6.55, checked against `map-client/e24-m6-closure` (1cba99ba5). All
*provisional*: the agents' choices, for you to accept or change. Left out: what you answered
(MCL-Q203, Q204, Q212, Q213, Q215 to Q231, Q235 to Q239, Q245 to Q249, Q255), what the closure's fixes
settled, test layout and campaign-only parts. "Not recorded": no capture of the original shows the
case, ours follows the reading of its code. 54 entries: 29 choices, 11 questions, 14 stubs.

**M6's** (queued for its closure, T8):

## Every window

1. **A turn's time running out with a window open:** the window closes by itself with its Cancel,
   nothing bought or cast, then the "Your time has expired" box. An artifact on the pointer goes back
   where it was picked up; the original gives it to the hero's first free place, or at a meeting to
   the visitor (§6.50; kit part 6).
2. **What the game refuses** (a move, a hire, a purchase) shows no box: play's report alone names it,
   and the window stays open as it was (for example Recruit in a Tavern with a hero on its tile). A
   refused artifact move puts the artifact back (§6.11, §6.35, §6.52).
3. **A box held by the right button** ends at that button's release or at a left click, which does
   nothing else (the original's). A key let go meanwhile lets its button go without a click; the
   original leaves it pressed. The town screen's own held boxes end at the release alone (§6.52).
4. **The creature in its dialog** moves over the hero screen, the army dialog, the meeting, the Altar
   and the Hill Fort, as the original's; opened from the hire dialog it stands still (§6.4, §6.54).
5. **No fade:** the windows open and close at once, the map standing still under them and drawn again
   at the close; not recorded in play (§6.4, §6.11, §6.20, §6.22).
6. **The windows' hotkeys** are the original's letters, fixed in the code; only the spell book's can
   be changed in a player's key file. Split's own key (D) does nothing in the army dialog and at a
   garrison; its button, Shift and Ctrl work (§6.3, §6.11, §6.21, §6.52).
7. **Over a server** the spell book, a cast's targets, the Tavern's rumour and the Thieves' Guild wait
   for the answer and take no input meanwhile, Escape neither, with no sign of it. M6's windows were
   tested over a server, never played there by hand (§6.22, §6.30, §6.35, §6.36).

## Hero screen

8. **Dismiss:** after the yes the screen closes, the hero dissolves off the map with its sound, the
   lists and the minimap are drawn again and no hero is selected. Read, not recorded (§6.11; kit
   part 3).
9. **An artifact on the pointer** is the window's alone: the game gets one move, at the drop. A swapped
   artifact therefore stays, for the game, where the held one came from until it is dropped too, and
   a combination is asked before the move is made (§6.12 to §6.14).
10. **Opened from a meeting, the army dialog or a garrison's exchange,** its list of heroes opens every
    hero, but one the dialog does not hold is shown only, its controls off; the original takes its
    moves too (§6.54).

## Spell book and casts

11. **The pages turn without their animation,** whatever "Animate SpellBook" says (on by default in the
    original), as in the battle's book (`h3_ui::book`).
12. **The map goes on at once after a cast;** the original waits until the spell's sound has ended (Fly,
    Water Walk, Disguise, Visions, Town Portal's and Dimension Door's landings) (§6.23, §6.25, §6.29).
13. **A cast refused for a reason the original has no box for** (too few points at the target's choice,
    say) closes the book or the target's dialog with nothing shown, free of charge (§6.29, §6.50).
14. **Visions** costs its points and shows its box, but nothing uses its level yet: a monster's box and
    a hero's quick view come with the adventure screen's next work (§6.29).
15. **After the cast:** Scuttle Boat's pointer stays until the mouse reaches another tile (the
    original's, recorded); every other cast gives the map's pointer back. After a jump that leaves
    hardly any movement, whether the hero "may still move" is what the path search reaches, not the
    original's cheapest step (§6.27, §6.51).

## Meeting

16. **The Scholar's box** before the meeting (who taught and learned which spells, at most eight
    pictures) is built from the code, not recorded; seen in play (§6.54).
17. **A worn artifact cannot be swapped onto the other hero's combination** where that one does not fit
    back on the giver: the place stays dark, no message; by way of the backpack it goes. The original
    swaps it (§6.54).
18. **An ally's backpack,** turned by its arrows, turns in the window alone and is as before at the next
    meeting; the original reorders the ally's own (§6.54). His creatures' morale counts the Angelic
    Alliance only when the hero met wears it: we are told of no other of his heroes (§6.19).
19. **In a network game** the meeting has no chat and none of the original's trade arrows and button,
    and the other player sees nothing of it (§6.16; design-m8 §8.28).

## Altar, Hill Fort, view of the world, combinations

20. **The view of the world** opens by View Earth and View Air alone: the V key and the adventure
    options' button for the plain view are not placed yet (§6.46, §6.47).
21. **The question to assemble a combination after a gain** (a purchase, a pickup, a reward), answered
    yes in a market or before a level-up, is carried out once that window closes; nothing on the
    screen shows the difference. Two combinations completed by one gift, more than seven artifacts in
    one reward and a new game's bonus artifact are not covered (§6.48).

## Tavern, markets

22. **A hire at a map's Tavern** shows on the map as the dialog closes: the new hero on the Tavern's
    entrance facing right, the lists, the gold; the visiting hero stays selected. Not recorded (§6.35).
23. **What the Tavern tells:** a rumour about the leading player names him by his colour even where the
    hot seat has a typed name (the original shows the name); an offered hero's screen, held by the
    right button, has skills, morale and luck computed without bonuses (§6.34, §6.35).
24. **The Tavern's film** comes from the installation's `Data\Video.vid`; without it its place stays
    empty, told in play's report alone. Back from the Thieves' Guild it goes on where it stood (§6.35,
    §6.36).
25. **Markets:** a player given resources gets no message (the original sends one in a network game, not
    read). With other packs' content: a creature the original does not know is left out of the
    Freelancer's Guild, a pair without a price trades nothing, a price of 0 shows "1/0" (§6.37 to
    §6.39).

## Army, hire, the map's visits

26. **A hire that leaves its dialog open** (a War Machine Factory's) changes the map's army panel and
    resource bar only at the close; the original draws the panel after each purchase (§6.4).
27. **Small differences on the map:** a random dwelling is drawn and named as what it became, but both
    its front tiles count as its entrance; a game's record played back shows no boat dialog, the boat
    appears at the walk's end; on a RoE map the four elementals keep their town's frame where the
    original has the neutral one (§6.2, §6.31, §6.53).

## Never seen in the original, and formats

28. **Not recorded:** the RoE and AB forms of the hero screen, the meeting and the Altar; bad morale's
    and bad luck's boxes; a Spell Scroll's; an anti-magic garrison's picture; Town Portal to the other
    level, with every town visited or to an ally's town; Dimension Door from a boat; a University
    visitor of eight skills; a press on one item released over another. A guess: the status line names
    the item under the mouse again after a click or a drop (seen, its cause not read) (§6.6 to §6.54).
29. **Formats:** `clients/map/layouts/adventure.toml` has a table per window (pictures and fonts, the
    places in the code); an artifact's and a spell's picture is found by its number in the pack, so a
    pack that reorders them shows wrong ones; the server's answer on a cast's targets also carries
    the refusal shown before the target's dialog (§6.3 to §6.47; §6.30, protocol v145).

## Open questions (`docs/OPEN-QUESTIONS.md`, "Map client sub-lane 1")

None blocks anything; (a) is what is built. The recommendation is to change three (Q200, Q206, Q207).

- **MCL-Q200**, a lone creature is named in the plural on the map ("Beholders"): (a) the original's; (b)
  by the count, as in battle. Recommended **(b)**.
- **MCL-Q201**, the army dialog's status line keeps the last text over the portrait, is empty over OK:
  (a) the original's; (b) texts of their own. Recommended (a).
- **MCL-Q202**, a split to a hero with a single stack must leave one creature in the group: (a) the
  original's; (b) no such bound. Recommended (a).
- **MCL-Q205**, an artifact dropped past the backpack's end: (a) goes to the end; (b) the game keeps the
  original's gaps; (c) the gap drawn until the screen closes. Recommended (a).
- **MCL-Q206**, the spell points' maximum stays old after a Knowledge artifact is moved: (a) the
  original's; (b) drawn again. Recommended **(b)**.
- **MCL-Q207**, the meeting's backpacks stay as drawn after a portrait's hero screen changed them: (a)
  the original's; (b) drawn again. Recommended **(b)**.
- **MCL-Q208**, the meeting's middle pictures tell the visited hero's skills, and a right press on a
  portrait opens its hero screen: (a) the original's; (b) both changed. Recommended (a).
- **MCL-Q209**, the meeting's selection frame vanishes at a backpack arrow's click, the stack still
  selected: (a) the original's; (b) the frame drawn again. Recommended (a).
- **MCL-Q210**, the meeting's status line is empty after every press until the mouse moves: (a) the
  original's; (b) the text kept. Recommended (a).
- **MCL-Q211**, the meeting's OK gives an artifact on the pointer to the visitor, whoever it came from:
  (a) the original's; (b) back to its own hero. Recommended (a).
- **MCL-Q214**, a team-mate's hero met in a hot seat: (a) gifts alone, as with every ally; (b) taking
  allowed, as in the original; (c) an option. Recommended (a).

## Open stubs of M6 (`docs/stubs.toml`)

- **MCL-STUB-7:** the kingdom overview, the quest log and the adventure options (dig, puzzle map, plain
  view of the world) show a notice; no milestone has them yet.
- **MCL-STUB-102:** a hero's biography written by the map's author is not shown (his type's, or his
  name); the engine's view lacks it.
- **MCL-STUB-103:** the Quest Log button does nothing on the hero screen and at the meeting.
- **MCL-STUB-106:** over a server no artifact can be moved on the hero screen or at a meeting, nor the
  backpack turned (the sixth artifact on is not seen); the server needs a query (M8).
- **MCL-STUB-108:** the map's spell book does not remember the page the battle's was left on.
- **MCL-STUB-115:** the Spell Book pressed at the Altar opens nothing; the original opens the book.
- **MCL-STUB-120:** the view of the world's minimap marks an unexplored mine or town by its entrance
  tile, not its whole shape; a change of the wire.
- **MCL-STUB-121:** the view of the world's puzzle map button shows a notice.
- **MCL-STUB-125:** a beaten hero's artifacts that complete a combination ask nothing after the battle;
  the hero screen's right press assembles them.
- **MCL-STUB-126:** no held box over the creature's dialog opened from the hire dialog, the Hill Fort,
  the Altar or the town screen's bars.
- **MCL-STUB-134:** a map's own rumour is an empty frame for a player who joined by the server without
  the map's file; the server is to send the text.
- **MCL-STUB-135:** a click on an own or an ally's Shipyard from afar shows the ship pointer and does
  nothing; the original opens the boat dialog.
- **MCL-STUB-136:** the Scholar's box with an ally's hero tells only what your own hero learned, none
  where only the ally's did; the engine tells an ally's lessons to him alone.
- **MCL-STUB-137:** over a server every map is shown as a Shadow of Death map (its hero screen, the
  fifth misc place, the combinations' questions); the server is to tell the map's kind.

The town's market screens (the Conflux's button to the Artifact Merchants, a town's Freelancer's Guild)
are M7's T6e3's to host, and on M7's list. No `missing` row of M6's in `docs/exe/sounds.toml`.
