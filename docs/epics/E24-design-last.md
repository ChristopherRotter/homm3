# E24 design notes, the last task

Working detail of E24's last task (`docs/epics/E24-map-client.md`, "The last task"; the sub-lane
`map-client-sub1`): its code readings, formats and layouts, as section 9 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with VCMI 1.7.5 and
confirmed by captures); decisions live in the epic file, done tasks in full in [`E24-log-last.md`](E24-log-last.md).
Each increment L<n> has the sections §9.<n>0 to §9.<n>9 (L1: §9.10 to §9.19; L12: §9.120 to §9.129), under its heading.

## L1 — The visits that tell nothing (§9.10 to §9.19)

A visit's way of telling is **one**: the engine's events and the visitor's own view (`engine::Visit`) are read by the
object's class into a find, a question or a fight (`engine::visits::told`), laid out as boxes and gains
(`Painter::record_finds`, `timeline::Found`), and played by the loop at the walk's end. §9.14 says how to add to it.

### §9.10 The safety net: a visit's end shows the engine's treasury

- **Read.** `visit_and_update` 0x4AAAA0 ends every human's visit with `minimap_redraw`, both lists,
  `status_window_choose` and `resource_bar_update` (1, 1): whatever a handler gave, the bar is right after it.
- **Built.** Play's host tells the view's loop the viewer's treasury after every reply
  (`h3_map_client::purse::Purse`; `reach::Hosted::treasury`, from the asking question's millisecond on, so that the
  headless loop plays the same); `Loop::visit_redraws` shows the last told (`Loop::purse`), after a visit that tells no find
  too. Before a box's OK the bar stands as the original's. The viewer's own treasury alone: the session's view knows no other.
- A find with no box, and an object only taken (`visits::Told::Taken`), show what their events gave (`visits::given`:
  resources, skills, spell points against what the hero held) in place of dropping it.
- Play's report holds the bar against the treasury each time the map comes to rest after a new one (`Purse::rest`).

### §9.11 The objects that give what they hold, and the Scholar

`finds::gifts`: `Gift` (class, artifact or scroll's spell, resources) and `Lesson`. The box is the handler's: the artifact's
picture (type 8, a scroll's spell type 9) before the resources' (their own types; a Sea Chest's gold beside an artifact type
36). In play what was given is the visit's events; nothing given is told by the object taken, `ObjectEmpty`, or the
visitor's view knowing the object emptied.

| Class | Handler | ADVEVENT |
|---|---|---|
| 109 Water Wheel | 0x4A7DE0 | 164, empty 165 |
| 55 Mystical Garden | 0x4A3BC0 | 92, empty 93 |
| 39 Lean-to | 0x4A31A0 | 64, empty 65 |
| 105 Wagon | 0x4A69B0 | 154, an artifact 155, empty 156 |
| 12 Campfire | 0x4A1120 | 23 |
| 29 Flotsam | 0x4A2230 | 52 to 54 by the amount, empty 51 |
| 82 Sea Chest | 0x4A5030 | 118, with an artifact 117, empty 116 |
| 86 Shipwreck Survivor | 0x4A52A0 | 125, a full backpack 126 |
| 93 Spell Scroll | 0x4A5EA0 | 135 |
| 101 treasure chest's artifact | 0x4A6520 | 145 |
| 22 Corpse | 0x4A5480 | 37 and the artifact's name, empty 38; a full backpack GENRLTXT 47 with 1 000 gold |
| 81 Scholar | 0x4A4DC0 | 115 with the lesson's picture |
| 5, 93 with a full backpack | 0x49F7E0, 0x4A5EA0 | 2, the object stays |

**From the recordings** (`find-pickups`, `find-full`, `find-full-sea`): a Campfire's box shows the gold first (0x4A1161), then
the resource; what a taken object gives stands on the resource bar at its box's close, before its dissolve (`give_resource`
0x4E3600 draws the bar; `Loop::found_done`); a Corpse visited again from beside tells its empty box; the hero is drawn turned to
the object before the box opens (`visit_from_neighbour` 0x480240's `view_draw_here`, `view_show_step`; `Loop::beside_start`: seen
only where the step before left the view on the hero). A Scholar's spell or skill the hero cannot take becomes the word's primary
skill (0x4A4ECF; the engine's in play).

The full backpack in play is a visit from beside such an object with no event, no question and no battle: the engine's one
reason to leave it.

### §9.12 What a visit teaches: the Shrines, the Witch Hut, the Magic Well

- **Shrine** (88 to 90, `visit_shrine` 0x4A5610): ADVEVENT 127 to 129 by the level, then 174 known, 131 no Spell Book worn,
  130 above the hero's Wisdom, tested in that order. **Witch Hut** (113, 0x4A8080): 171, 172 known, 173 eight skills, 190
  nothing to teach. **Magic Well** (49, 0x4A3730): 77, 78 today already, 79 full; both lists after 77 and 79.
- In play a refusal has no event of its own: the object's spell or skill is what the visitor's view knows after the visit
  (`Held::taught`, `engine::played::taught`, by the object whose mask the walk's last tile is in), the reason by the hero's own
  details (`Held::knows_spell`, `knows_skill`, `book`). It needs the engine to tell the visitor what it learned (L5's
  `ObjectKnown`): without it nothing is told, never a guess.
- A Shrine with no spell to give tells nothing here (the original's box names a spell it does not have).

### §9.13 The recordings' facts

Recordings take a find's facts from the live part at 0 (`Find::of` and its words). New: a visit's `word` in a situation
(`VisitSpec::word`), a scroll's `spell`, `[hover]`'s `refused` (`[[object, 1 no book, 2 Wisdom, 3 eight skills]]`) and
`full_backpack`; `prisons` and an object's `level` in a situation; and two tables the harness writes where they happen:
`[[leap]]` (`to`, `revealed`, `army`) and `[[freed]]` (`hero`, `id`, `own_name`, `kingdom`), read by `timeline::Took::read`.

### §9.14 The way of telling (for the next builder)

1. **Read the visit**: `engine::played` keeps each visit's events, answers, battle and the hero as it stood before
   (`Held`). A fact the events lack comes from the view, before or after; add it to `Held`, never a rule of the client's.
2. **Name it**: a class's arm in `visits::shown` gives `Told::Find { find, gain, taken, flag }`. A find's box is
   `finds::Find::told` (text key and pictures); a box of its text alone is one more `finds::plain::Plain`.
3. **What it changes besides** (a town taken, a hero freed, a jump) goes beside the finds by its walk: `timeline::Took`,
   filled by `engine::played`, applied by the loop where the handler does (`Loop::found_done`, `take_then`).
4. **Its end** is `Loop::visit_redraws`: the treasury is right there by itself. A battle's rest (L4) ends the same way.
5. **A recording's twin**: the class in `finds::CLASSES` with its reading in `Find::of`, a situation and a sequence.

### §9.15 The marks the mouse-over shows (`MCL-STUB-23`, `-25` lifted)

- With each reach the host gives where a hero stands comes what the engine's view holds of the objects with that hero selected
  (`engine::learnt`: every mark by its rule, the contents; `Hosted::hints`), laid over the start's by `Hover::learn`. So an
  asked object's mark, a Keymaster's Tent's key, a once-mark a battle dropped, another hero's marks and a Shrine's spell are
  the engine's at once, a hot seat's as a server's. Between two reaches a find's own mark shows as before (`Hover::mark`).
- With a town selected a mark a hero keeps is not shown (`Hint::unselected`; design §4.11).
- A mine's or a bank's guards follow `GuardsChanged` (`Sighted::guards`, `Hover::guards`), so a mine whose guards were beaten
  sounds `flagmine.wav` at a revisit.

### §9.16 The boxes of their text alone, and the Prison

`finds::plain`: the Prison (62, `visit_prison` 0x4A3EB0: ADVEVENT 102 freed, 103 eight heroes, 104 the prisoner gone), a
Whirlpool's losses (111, `whirlpool_losses` 0x4ACAA0: 168), a one-way monolith's exit (44: 70), a Subterranean Gate without a
pair (103: 153).

The freed hero (`Took::freed`, `engine::after::freed`: the hero come and the kingdom's list, from the views before and after
the visit): after 102's OK the view is drawn, the Prison taken off, the hero put on its entrance facing right, last in the list,
the view drawn again and dissolved between the two with a pickup's sound; then the hero list drawn and the whole screen shown
(`Then::Freed`). The window notes it for its walks (`note_freed`).

### §9.17 The viewer's own hero put elsewhere (monolith, gate, Whirlpool)

- **Found.** Before L1 play showed no such jump: the hero stayed on the entrance and its next walk was refused
  (`NotNeighbour`), checked with the base's client on a two-monolith map.
- **Read.** `visit_monolith_one_way` 0x4A8230 and `_two_way` 0x4A8390 (after `hero_walk_end`), the gate 0x4AA35E and the
  Whirlpool 0x4A95A5 call `hero_relocate` 0x41D930 with the exit and 0, 1, 0, as Town Portal does; the sound `telptout.wav`
  for a monolith, none for the two others. A monolith without a free exit tells nothing.
- **Built.** The exit is the engine's `HeroTeleported` (`Took::leaps`); `timeline::leaps` holds the drawing Town Portal, Dimension
  Door and the jump share: the view on the hero, the path cancelled, the hero and the view on the exit (the level's button
  with it), the tiles shown there, the view's rectangle dissolved in, the wait for the sound (`Hosted::leaps`), the landing's
  tail, then the visit's end. A Whirlpool's box and its losses (`visits::whirlpool`) come first.
- **An exit another hero stands on** (`visit_hero` 0x4A2800 from the entrance, then `hero_relocate` where the mover still
  stands): the meeting's window or the battle first (`paint::placed` on the exit's hero), the beaten hero dissolved off the
  exit, then the jump (`Loop::visited`, `defender_hero`). A Whirlpool's box before such a battle is missing (`MCL-STUB-155`).
- **A monster's zone on a teleporter's entrance** (a guarded monolith): the battle told on the monster, as where a walk stops on
  the lawn (`paint::placed`), its dissolve, then the jump. Every other entrance in a monster's zone (a mine's, a dwelling's)
  still takes the plain cut to the battle with nothing after it on the map: the fight and the rest are L4's.
- **Checked** on the eleven golden replays of the teleporters as records (`h3-server record`, `h3-map-view record`): 20 of the
  22 views play to their end. Two stop at a hero's walk after a jump by **Space**, which the record player passes over
  (`MCL-STUB-156`; play shows it).

### §9.18 Sounds, and what is left

- **Sounds:** the visits' own (`visit_sound` 0x4AB410, by class, as before); a pickup's `pickup%02d.82M` where the object is
  taken (0x4A4165 the Prison's, 0x4A5208 a Sea Chest's, the Flotsam's: checked for these classes); `telptout.wav` at a
  monolith's jump (0x41DA33).
- **Left to L5:** the "already visited" boxes of the Arena, both Schools, the Tree of Knowledge and the Library's refusal, and
  the events §9.12 and the empty Corpse, Lean-to and Wagon stand on.
- **Left:** a Seer's Hut's and a Quest Guard's boxes in play (`MCL-STUB-154`): their texts are the session's.
- **Left:** the box before a battle on a Whirlpool's exit (`MCL-STUB-155`), Space's visit in the record player (`MCL-STUB-156`).

## L2 — The computers play in a local game (§9.20 to §9.29)

*Nothing yet.*

## L3 — The right mouse button on the adventure screen (§9.30 to §9.39)

*Nothing yet.*

## L4 — After a battle (§9.40 to §9.49)

*Nothing yet.*

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

*Nothing yet.*

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

*Nothing yet.*

## L7 — A click or a key stops a walk (§9.70 to §9.79)

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

*Nothing yet.*

## L9 — The quest log (§9.90 to §9.99)

*Nothing yet.*

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
