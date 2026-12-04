# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T1a — the original's town screen read

- **Scope:** the code reading of the original's town screen, what T2 draws (no capture, nothing
  built): the town manager's init `town_screen_init` 0x5C63C0, `town_dialog_create` 0x5C34D0
  (read so far only at its start), `town_screen_pieces` 0x5C33F0 and `town_screen_load` 0x5C6870;
  the town's view (the background by faction, each building's DEF, place and draw order, which
  building of a chain stands for the built set, the animations and their clock, the outlines and
  hit areas, the hover's name in the status bar, the right-click description), the panel below
  (the town's picture and name, the hall's and the fort's icons, the income, the two bars with
  their heroes' portraits and flags, the town list, the resource bar and the date, the buttons),
  the screen's music and sounds; each reading compared with VCMI 1.7.5 (its town screen and the
  factions' configs) as the design notes' conventions say, a difference an `MCL-Q<n>` from
  MCL-Q300. The windows of the hall, the fort, the guild and the buildings are read in their own
  tasks (T4 to T6).
- **Acceptance:** `E24-design-m7.md` §7.1 onward (the screen's layout, the buildings' rules of
  drawing, the panel); the readings in `docs/exe/map.toml`; the buildings' table per faction
  (identifiers and numbers only: the DEFs' names, places, draw order, outlines; ADR-0009) committed
  under `clients/map/` in a format queued for M7's review list (*provisional*); the situations T1b
  must record listed; the log's "M7 T1a".
- **Depends on:** T0 (done). **Status:** ready (the user, T0: this session after T0).

### E24 M7 T1b — the original's town screen recorded

- **Scope:** the harness's town screen situations and sequences (an additive change of the common
  harness: a situation's town with its buildings and heroes written through `h3_map::writer`, the
  town screen opened as E09's reads open it, `h3adv`'s `town_screen`), recorded under Wine: a town
  per faction with every building and with few, the bars with a visitor and a garrison hero, the
  animations over time, the hover over a building, a right-click; nothing drawn by the client yet.
- **Acceptance:** the recordings T1a listed, kept as the lane keeps its situations and timelines;
  the log's "M7 T1b".
- **Depends on:** T1a. **Status:** waiting (T1a); cut with the user at its start.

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
