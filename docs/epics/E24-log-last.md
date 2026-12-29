# E24 log, the last task: done increments in full

The full record of E24's last task (L1 to L12; the sub-lane `map-client-sub1`). **Not start-of-session reading:** the
epic file keeps one line per done increment; read the matching section here when a task builds on an earlier one or a
decision is questioned.

## L0 — T0, the list with the user (2026-12-28)

The user, 23:00 and 23:26: finish the whole list, the work spread over sub-agents in parallel (the holidays' token allowance;
"one agent at a time" and "no large sub-agents in parallel" lifted for this run, packages kept sensible). His answers:

- **`cross-lane` consent for the whole list:** engine, wire and server (L5, L6, L7, L9), the client lane's crates (L2, L11),
  ADR-0016 point 6 amended for MCL-Q44 (a), **and the three items that waited for other lanes** are built here too: the town
  list's order (`MCL-STUB-216`, town), an ally's request for resources (`MCL-STUB-152`, ai), a map battle's obstacles
  (MCL-Q49 (a), battle). Those lanes are told in their inboxes.
- **He merges every pull request himself;** the branches are stacked so that work goes on meanwhile.
- **`HORSE2x` on a road** (L11, MCL-Q11 (c)): wanted, an option, **off by default**; the comparisons use the original's.
- The list itself stands as proposed, L1 to L12; the order is the run's: what shares code goes one after the other.

### The run's ids

| Increment | Questions | Stubs | Quirks |
|---|---|---|---|
| L1 | MCL-Q500 to Q507 | MCL-STUB-154 to -156 | MCL-QUIRK-101 to -105 |
| L2 | MCL-Q508 to Q515 | MCL-STUB-157 to -159 | MCL-QUIRK-106 to -110 |
| L3 | MCL-Q516 to Q523 | MCL-STUB-160 to -162 | MCL-QUIRK-111 to -115 |
| L4 | MCL-Q524 to Q531 | MCL-STUB-163 to -165 | MCL-QUIRK-116 to -120 |
| L5 | MCL-Q532 to Q539 | MCL-STUB-166 to -168 | MCL-QUIRK-121 to -125 |
| L6 | MCL-Q540 to Q547 | MCL-STUB-169 to -171 | MCL-QUIRK-126 to -130 |
| L7 | MCL-Q548 to Q555 | MCL-STUB-172 to -174 | MCL-QUIRK-131 to -135 |
| L8 | MCL-Q556 to Q563 | MCL-STUB-175 to -177 | MCL-QUIRK-136 to -140 |
| L9 | MCL-Q564 to Q571 | MCL-STUB-178 to -180 | MCL-QUIRK-141 to -145 |
| L10 | MCL-Q572 to Q579 | MCL-STUB-181 to -183 | MCL-QUIRK-146 to -150 |
| L11 | MCL-Q580 to Q587 | MCL-STUB-184 to -186 | MCL-QUIRK-151 to -155 |
| L12 | MCL-Q588 to Q595 | MCL-STUB-187 to -189 | MCL-QUIRK-156 to -160 |

## L1 — The visits that tell nothing

*Nothing yet.*

## L2 — The computers play in a local game

*Nothing yet.*

## L3 — The right mouse button on the adventure screen

2026-12-28/29, builder `l3`. Design: §9.30 to §9.34.

**Read.** `panel_right_click` 0x402E70 and `object_popup_text` 0x4137C0 whole (with its two quest texts 0x5743E0,
0x572E40), the start of `tile_click_path` 0x40A5D0, `garrison_quick_view_create` 0x5307D0's box and colours,
`quick_view_place` 0x530CA0, `terrname_load` 0x5B92A0, `level_up_dialog_proc` 0x4F9780's right press again,
`choice_frame_popup` 0x4F0B20 whole. Two readings the recordings corrected or settled: a press past the map's edge shows
nothing (the text's own case for it is never reached), and an empty list slot, its bars and the status bar show nothing.

**Built.**
- `h3-map-view`: `popup::text`, `popup::towns`, `popup::pictures`, `engine::popups`; `timeline::popups` (what lies under
  the mouse; a text held over a box). `h3-map-client`: `popup_play`, the painter's `popups`. `h3-ui`:
  `MessageBox::picture_at`.
- A level-up's descriptions over the map, the town screen and the Altar.
- Engine and wire (`cross-lane`): `h3_adventure`'s `AdventureState::tile_glance`, `h3_game::tile_glance`,
  `GameQuery::Tile` and `GameAnswer::Tile`, protocol v169, rule ADV-INF-009, `docs/06-security.md`'s projections.
- Harness: a held text, a town's and a garrison's quick view, a box's pictures' frames in the `[[popup]]` tables.
- `MCL-STUB-146` lifted. New: `MCL-STUB-160` (a quest's text in play waits for L9's seers), `MCL-STUB-161` (a box's
  pictures over the other windows). Questions MCL-Q516, MCL-Q517.

**Recorded** (each twice, every frame exact both times, its timeline as ours; kept with their digests): `popup-ground` (each
terrain, special grounds, an event, a Hole, the dark, past the edge), `popup-visits-a`, `popup-visited-a`, `popup-visited-b`,
`popup-owners`, `popup-banks`, `popup-teach`, `popup-quests` (every class of the hints), `popup-panels` (every panel item, both
lists' rows, the empty slots and places that show nothing), `popup-towns-0` to `-3` (the levels 0 to 3 of own, ally's,
enemy's and neutral towns and garrisons), `popup-garrison-colours`, `level-up-help`, `popup-box-chest`, `-event`, `-hut`,
`-shrine`, `-artifact`, `-school`, `-temple`, `-fortune`; over the town screen `dungeon-level-help`. The recordings corrected
four readings: nothing past the map's edge, the help boxes' place (their right edge at 592), the default cursor under a
held text, a garrison's box in the last town's colours.

**Played** (PLAYED)

**Sounds:** none: no popup plays a sample, nor does the press; no row of the ledger changes.

**Checks** (CHECKS)

**Left.** `MCL-STUB-160` once L3 and L9 are joined: the `[hover]` table's `quests` rows from the view's `quests` with
`QuestLogEntry::seer` and `variant` (`engine::hover::table`); the texts and the recording (`popup-quests`) are there.
`MCL-STUB-161`.

## L4 — After a battle

*Nothing yet.*

## L5 — What the engine must tell: texts and lists

*Nothing yet.*

## L6 — A computer's turn as the original shows it

*Nothing yet.*

## L7 — A click or a key stops a walk

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map

*Nothing yet.*

## L9 — The quest log

*Nothing yet.*

## L10 — The Kingdom Overview

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
