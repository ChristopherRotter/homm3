# E24 M6's review list (draft for the closure, T8)

Compiled 2026-12-21 at `master` 21a32310a from `docs/epics/E24-design-m6.md` (§6.1 to §6.40),
`docs/epics/E24-log-m6.md` and the code. All *provisional*, the agents' choices. Left out: what the
user answered (MCL-Q203, -Q204, -Q212, -Q213, -Q216 to -Q228) or chose at a task's start, test
layout, what a later section replaced, and campaign-only parts (no campaigns yet). M6 is still open:
T6e (the Hill Fort) and T6f (the Altar of Sacrifice) add their own items. "Not recorded" means no
capture of the original shows the case: ours follows the code reading or a guess.

**M6's** (queued for its closure, T8):

## Every window (shared choices)

- The creature in the creature dialog stands still in play over the army dialog, the hero screen,
  the meeting, the hire dialog and the Freelancer's Guild; the original's moves. The town screen's
  moves since M7 T6d4 (design-m6 §6.1; `recruit_play.rs`, `town_play::creature_steps`).
- A timed turn that runs out with a window open: the window stays, its later moves refused in play's
  report alone, the expiry's box only after its close; the original closes the window with its
  Cancel (§6.32, §6.37 to §6.40 "Left"; `dialogs.rs`; survey `E16-timer-survey.md` §4).
- A move, hire or purchase the engine refuses is told in play's report only: no box, the window
  drawn again and left open (e.g. a Tavern's Recruit with a hero on its tile). A session's error
  closes the window, also without a box (§6.11, §6.20, §6.35; every `*_play.rs`).
- The windows open and close without a fade, the map standing still under them and drawn again whole
  at the close; not recorded in play (§6.4, §6.11, §6.20, §6.22).
- A server's game is taken for a Shadow of Death map (the wire names no map kind): a RoE or AB map
  played over a server shows SoD's hero screen and meeting, the fifth misc position and the
  combinations' questions (§6.11; `play.rs` `sod_map`).
- Over a server, the spell book, a cast's targets, the Tavern's rumour and the Thieves' Guild wait
  for the answer with the inputs dropped and no cursor or hint for it. No window game has played
  M6's windows over the wire (§6.22, §6.29, §6.30, §6.35, §6.36).
- While a right button's popup is held, every other input is dropped and the cursor hidden (the
  Tavern's held hero screen keeps the arrow); not recorded for a pointer moved under it (§6.35,
  §6.38).
- The windows' hotkeys are the original's, fixed in the code (the hero screen's L, T, B, D, Q, the
  hire's M, the Tavern's T, the market's Left and Right); only the spell book's are in the user's
  key table (§6.11, §6.21).
- **Format:** `clients/map/layouts/adventure.toml` has a table per window (`[split]`, `[army]`,
  `[recruit]`, `[hero]`, `[meeting]`, `[book]`, `[town_gate]`, `[shipyard]`, `[university]`,
  `[tavern]`, `[market]`): pictures and fonts; the items' places are in the code (§6.3 to §6.40).
- **Format:** an artifact's and a spell's picture is found by its number in the pack (the original's
  order), a worn position by the rules' slot and rank: a pack that reorders them shows wrong
  pictures (§6.6, §6.21; `hero.rs`, `book.rs`).

## Army and recruit

- A hire that leaves the dialog open: the map's status window and resource bar change only at the
  close; the original draws the status window's army after each purchase. The cards' creatures move
  by the client's own random draws (§6.4).
- Split's hotkey (D) does nothing in the army dialog and at a garrison (the original's Split has
  it); the button and Shift work (§6.3; `army.rs`).
- The four elementals keep their town's frame in the split dialog, the hire's cards and a creature's
  dialog on a RoE map; the original draws the neutral one there (§6.2, §6.4).
- An anti-magic garrison's exchange shows the ordinary garrison's picture, as the code reads; not
  recorded (§6.15).

## Hero screen

- A dismissal in play (the screen closed, then the hero dissolved off the map with its sound, the
  lists and the minimap drawn again, no hero selected after it) is read, not recorded (§6.11).
- An artifact on the cursor is the client's alone: the engine gets one move at the drop, a swapped
  one stays in the engine where the held one came from; a combination's question at a drop is asked
  before the move is sent (§6.12, §6.13).
- After a button's click, an artifact's drop or (at a meeting) a portrait's hero screen, the status
  line names the item under the mouse again: seen in the recordings, its cause not read (§6.10,
  §6.12, §6.17).
- The RoE and AB forms of the hero screen and the meeting (their older backgrounds, no fifth misc
  position, no combination question) are built from the code, not recorded (§6.6, §6.9, §6.16).
- Not recorded: bad morale's and bad luck's texts and boxes, and a Spell Scroll's right press (its
  spell's name and picture), at the artifact sale too (§6.7, §6.8, §6.9, §6.40).

## Meeting

- A network game's meeting has no chat and none of its trade's arrows and button (302); the other
  player does not see the meeting (§6.16; design-m8 §8.28 "Not kept").
- An ally's stack's creature dialog takes the Angelic Alliance into its morale only when the met
  hero wears it: the view does not tell the ally's other heroes' artifacts (§6.19; `creature.rs`).
- A meeting with an ally's hero is recorded and tested but was not played in a window game (§6.20).
- OK with an artifact held that completes a combination on the visitor: remembered as asked, as the
  hero screen's close; not recorded (§6.20).
- Over an empty skill place the original's status line shows its last formatted text; after a held
  creature dialog or a right-pressed portrait ours may show another one (§6.17).

## Spell book and casts

- The book's page turns are not animated on the map: the option "Animate SpellBook" (on by default
  in the original) does nothing there, as in the battle's book (`h3_ui::book`; not in §6.21).
- The game does not wait for a cast's sound: the original holds the map until the sample ends, ours
  goes on at once (§6.23, §6.25, §6.29).
- A cast refused for a reason the original has no box for (the host's words, too few points at the
  target's choice) closes the book or the dialog free with nothing shown (§6.29, §6.30).
- A target dialog or Town Portal's list stays open after the choice until the engine answers, its
  clicks and its Cancel dropped meanwhile (at once in a local game; §6.30).
- Town Portal to the other level (the old view dissolved into the new one, the level button changed
  at once) is not recorded (§6.25).
- Not recorded either: Town Portal's list when every town has a visitor (Cancel alone works) and
  with an ally's town; Dimension Door from a boat and closed by Escape; Fly cast when already on
  (nothing happens) (§6.23, §6.27, §6.28).
- Summon Boat's failed draw (337), Scuttle Boat's (338) and Dimension Door's wrong tile (71) are
  recorded, but in play covered by tests alone (§6.29, §6.30).
- **Wire:** `GameQuery::CastTargets` (protocol v145) also tells the refusal the original shows
  before its target dialog: the agent's addition to the query the user chose (§6.30).

## Shipyard

- A click on an own Shipyard from afar shows the boat cursor and does nothing; the original opens
  the boat dialog there. A click with no hero selected (ADVEVENT 189's box) neither (§6.31).
- A game's record played back shows no boat dialog: the boat appears at the walk's end (§6.31).

## University

- Not recorded: a hero of eight skills at a skill its class cannot learn (the text by MCL-Q221), a
  press on one item released over another (the market's too), Enter and Escape while the mouse holds
  a button (§6.32, §6.37).

## Tavern and guild

- A hire on the map is told at the dialog's close (the new hero on the Tavern's entrance facing
  right, the lists, the gold), the visiting hero still selected; not recorded (§6.35).
- An offer's held hero screen computes its skills, morale, luck and spell points in the client with
  the engine's functions and no bonuses: the view gives a tavern hero no such facts (§6.34).
- A rumour about the leading player names it by its colour, also where the hot seat has a typed name
  (the original's shows that name) (§6.35).
- A map's own rumour shows empty where the client has no map file (a server's game it joined). Only
  random text rumours are recorded: a map's, a leader's and the Grail's are unit-tested (§6.34,
  §6.35).
- The Tavern's clip comes from the installation's `Data/Video.vid`, else the repository's
  `original-data/tavern-videos.vid`; with neither the place stays bare, told in the report (§6.35).
- Back from the Thieves' Guild the Tavern's dialog is drawn again whole with the status line's text,
  its clip going on; read, not recorded (§6.36).

## Market

- The player given resources gets no message; in a network game the original sends one to a human
  (0x5ED610, not read) (§6.37).
- The town's cases wait for M7's T6e3 to host them: a Conflux's Marketplace shows the button to the
  Artifact Merchants, which the original leaves out; a town's Freelancer's Guild and Artifact
  Merchants' purchase are built, not recorded (§6.38 to §6.40).
- Max is drawn with Trade's arrows, as recorded (two DEFs share their frames' names): a rule for
  that one pair; how the original's loader shares frames is not read (§6.37).
- Content from other packs: a stack whose creature has no original number is left out of the
  Freelancer's Guild; a pair without a price trades nothing; a price of 0 shows "1/0" (§6.38,
  §6.39).

---

## (a) The sub-lane's open questions (`docs/OPEN-QUESTIONS.md`, "Map client sub-lane 1")

Twelve; every one is built as the original's, but MCL-Q205 and MCL-Q214.

- MCL-Q200, the map's creature dialog names a stack of one by the plural: (a) the original's; (b) by
  the count, as the battle's. Recommended (b). Built (a), in both profiles.
- MCL-Q201, the army dialog's status line over the portrait (the last text stays) and the OK
  (empty): (a) as built; (b) their own texts. Recommended (a). Built (a).
- MCL-Q202, a split into a hero with a single stack leaves one creature in the group: (a) as built;
  (b) no such bound. Recommended (a). Built (a).
- MCL-Q205, an artifact dropped past the backpack's end: (a) put at the end; (b) the engine keeps
  the original's gaps; (c) the client draws the gap until the close. Recommended (a). Built (a).
- MCL-Q206, the spell points' most stays old after a Knowledge artifact's move: (a) the original's;
  (b) drawn again. Recommended (b). Built (a), in every profile.
- MCL-Q207, the meeting's backpacks stay as drawn after a portrait's hero screen: (a) the
  original's; (b) the whole screen drawn again. Recommended (b). Built (a), in every profile.
- MCL-Q208, the meeting's middle pictures tell the visited hero's skills, and a portrait's right
  press opens its hero screen: (a) as built; (b) both changed. Recommended (a). Built (a).
- MCL-Q209, the meeting's selection frame vanishes at a backpack arrow's click: (a) as built; (b)
  the frame drawn again. Recommended (a). Built (a).
- MCL-Q210, the meeting's status line is empty after every press until the mouse moves: (a) as
  built; (b) the text kept. Recommended (a). Built (a).
- MCL-Q211, OK gives an artifact on the cursor to the visitor, whoever it came from: (a) as built;
  (b) back to its own hero. Recommended (a). Built (a); only an own hero's can be held.
- MCL-Q214, a hot seat's team-mate's hero at a meeting (the original lets its things be taken): (a)
  gifts alone; (b) taking allowed; (c) an option. Recommended (a). Built (a).
- MCL-Q215, the meeting's background is blue with an ally: (a) copied; (b) the viewer's colours; (c)
  an option. Recommended (a). Built (a).

## (b) The open stubs of M6 (`docs/stubs.toml`)

- MCL-STUB-7, what is left for M6: the Hill Fort and the Altar of Sacrifice are a notice (lifted by
  T6e and T6f); the kingdom overview, the quest log and the adventure options (the dig, the puzzle
  map) too, unplaced (no milestone); the other notices are fallbacks or M7's (its T6e2 to T6e4).
- MCL-STUB-101, no held morale or luck text over the army dialog's creature dialog (nor over the
  hero screen's and the meeting's: the code takes no right press there): lifted when that dialog
  lays it out.
- MCL-STUB-102, a map's own biography of a hero not shown (the type's, or the name): lifted when the
  engine's view carries it.
- MCL-STUB-103, the Quest Log button does nothing on the hero screen and at the meeting: lifted when
  a milestone places the quest log.
- MCL-STUB-106, a server's client moves no artifact on the hero screen or at a meeting: lifted by a
  query for the held artifact's reads (M8, with the server lane). As the code reads now, a pick-up
  there closes the window instead (`play.rs` `Viewed::artifact_moves`; not run).
- MCL-STUB-108, the map's spell book does not share its last page and bookmark with the battle's:
  lifted when the battle client takes and gives back the map's memory.
- MCL-STUB-109, View Earth and View Air show a notice and are not cast: lifted when play draws the
  view of the world; the engine casts both since E12 T34b (protocol v147), so only the drawing is
  missing.
- MCL-STUB-111, no combination question after a Black Market purchase, a pickup or a reward (SoD):
  lifted when the question is asked after such a gain.

## (c) The sound ledger's rows not built (`docs/exe/sounds.toml`)

M6's own areas (`spellbook`, `hero`, `dialogs`): no `missing` row, two `stub` rows.

- 0x41C5D4 `adventure_spell`, `view.wav`, View Earth cast: `stub`, MCL-STUB-109.
- 0x41C685 `adventure_spell`, `view.wav`, View Air cast: `stub`, MCL-STUB-109.

Beside them, on what M6's visit windows and shared dialogs touch, other owners':

- 0x4AAB70 `visit_and_update`, the last track asked again at a visit's end: `missing` (the lane,
  M5).
- 0x5D83D1 `town_tavern_click`, `buildtwn.82M`, a hire in a town's Tavern: `stub`, MCL-STUB-7 (M7).
