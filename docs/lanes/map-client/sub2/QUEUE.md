# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T1b2 — the original's town screen recorded: the sequences

- **Scope:** the town screen's sequences under Wine on T1b1's stills' staging (`h3map.py town`,
  its frozen clock from the opening's click): the opening's fades and its status bar ("Town
  Screen" until the mouse moves), every frame step's time and the pieces' counters over at least
  two seconds (MCL-Q301's first steps on the screen), the mouse over a building (the outline at
  the next step, under the later pieces; the status text), over a display piece and off every
  piece, Town Outlines off; the hover over each panel item (design §7.8); a right press held on a
  building (a Rampart's Fountain, a dwelling), the icons, a cell, its text, the eighth cell (mute),
  a list slot (the quick view), an arrow and the resource bar, a left press on the resource bar
  and on an arrow; a stack selected then Split; a switch by a slot, by Up and by Down (the fades,
  the list's top, the status bar emptied); Space with both heroes; the closing by Exit, Enter
  and Escape (the fade); the music at the opening and across a switch to another faction and to
  the same one. Design §7.5 and §7.11 list them.
- **Acceptance:** each sequence recorded twice, its timeline the same, kept as the map's
  sequences keep theirs (numbers only); the log's "M7 T1b2".
- **Depends on:** T1b1 (done 2026-12-04: the log's "M7 T1b1"). **Status:** ready; cut with the
  user at its start.

### E24 M7 T2 to T8 (outline; each written in full and cut with the user at its start)

- **T2** the town screen drawn and animated as recorded (every still and timeline of T1b exact:
  the view, the buildings, the panel, the outlines and status texts, the descriptions).
- **T3** the town screen in play: the map's three entries with `TownCommand::Open` (its Vortex's
  and learning's boxes), the town list's switch, Exit back to the map, the music and sounds, the
  bars' heroes (`TownCommand::Heroes`); the town's notice gone, `MCL-STUB-7` narrowed to the
  windows not built yet.
- **T4** the hall and its builds (`TownCommand::Build` with `GameQuery::TownOffer`, the static
  facts from the engine's ruleset; the new building shown).
- **T5** the fort's window and the Mage Guild with the book's purchase (`BuySpellBook`); a
  dwelling's hire M6's recruit dialog (its notice until merged).
- **T6** the town-only windows (the Blacksmith and the Ballista Yard, the Skeleton Transformer,
  the description boxes), the Thieves' Guild's window, the town events' boxes, M6's dialogs hosted.
- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`; **for your town screen**):
  the battle's and the map's message boxes are one (`h3_ui::message`: `layout` now takes
  `(layout, (medium, small), text, style, picture, (player, bugs))`, and `Style::Popup` for a
  right-click's popup) and the creature dialog is `h3_ui::stats` (the battle's, unchanged). Its
  Dismiss and Upgrade come at M6 T1b; its seam for the town's Upgrade (protocol v101) is told
  here then.

- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): from E09 T69 a team's explored tiles can be lost (the Cover of Darkness hides a disc
  of radius 20 on each new day from day 2, decision 247; a new adventure event `TilesHidden`): the
  map's fog must take tiles back. From T70 a town's creature upgrade (`TownCommand::Upgrade`,
  the original's creature dialog with its Upgrade button, also from the Kingdom Overview).

- 2026-11-11 (the town lane, E09 T19c2, branch `town/e09-t19c2`; **for the town screen's
  builds**, when your viewer offers them): construction is in the game (E09 increment 2). The
  owner builds with `GameCommand::Town(TownCommand::Build { town, building })`, one a town a day
  (TWN-BLD-001 to -007; a refusal is a typed `TownCommandError`, the state unchanged). The hall's
  offer for a client is `GameState::town_offer(rules, player, town)`: `TownOffer { possible,
  buildable, payable }` (the hall's never against not now, now, and within the treasury; the
  owner's town only). Each build, the owner's or a town event's, is told as `GameEvent::TownBuilt
  { player, town, building, event }` (`event`: the town event's place in the town's list, `None`
  for the command), then `TownChanged` to each viewer whose view moved (the owner's buildings;
  everyone's day's mark, fort and Capitol; TWN-VEW-004). The town events fire at their owner's
  turn start (`TownEventFired`; day 1's of the first group in
  `GameState::town_events_at_start`). The golden replays `builds-*` on
  `fixtures/maps/e09-builds-36.h3m` play all of it. Nothing to act on before your town screen
  builds.
