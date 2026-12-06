# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T3 — the town screen in play (cut by the user at its start, 2026-12-06: T3a, T3b)

Offered in two at the bars (or three, or whole); the user took two, T3a first. The facts found at
the cut: the engine's view has what the screen shows but the growths' map inputs (`TownBuildings`:
`built` by the faction's town record's index, `available`, `portal`, `pond`; `TownOwnerFacts`:
hall, income; `Garrison::army` by slot for the owner's team; `GarrisonHero` with its `OwnMapHero`;
the visitor the own hero on the entrance); `h3_game`'s `GrowthInputs` are no view's fact. The
engine's `Open` runs the Vortex, then the learning (E09 design §90); a hero's entry already ran
both at its visit's end (§89), so it sends none. The original's opening runs
`town_visit_buildings` 0x5BD8E0 at `town_screen_init`'s end (0x5C65C5, after the load's fades):
the Vortex's box GENRLTXT 580, the Stables' 581, the hero buildings' 582 to 586 (`docs/exe/
map.toml`); `town_heroes_learn_spells` 0x5BE030 shows nothing.

#### E24 M7 T3a — the town screen in play, read-only

- **Scope:**
  - **The town from the engine's view:** the screen's facts (beside `town::still::Still`, owned;
    the kept parts' pipeline of `h3-map-client`'s `town_frames` shared, not copied) from the
    screen player's `GameObservation`: the town's faction, standing set (the engine's `built`
    through the town part as `h3_game` derives it, mapped to the original's building ids by the
    faction's town record), hall, income, garrison by slot, its hero, the visitor and their
    armies, the cells' creatures and counts, the Portal, the Pond; the list (the player's towns in
    its order), the resource bar and the date (the kingdom's); the growths by `town::growth::of`
    from the engine's ruleset (a map input it lacks: **MCL-Q303** with a note in the town lane's
    inbox, built plainly meanwhile); a list slot's quick view of any town from the view; the ship
    none (MCL-Q300 (c)).
  - **The three entries** (`Notice::Town` today: `timeline`'s `town_slot` and `screen_at`,
    `engine::visits`' `Told::Notice`): the town screen hosted in play's window as a battle is (the
    map faded out, the screen's own clock, frames and cursor from `town::sequence::Screen` with
    the window's inputs, the map still under it); the picture's and the map click's opening send
    `TownCommand::Open` through the session (`HotSeat`/`Host`, never around it), a hero's entry
    none; the boxes the opening's and the entry's events tell (the Vortex's, the Stables', the hero
    buildings') shown where the original shows them (read; recorded once each kind T3a shows).
  - **The switch** (a list slot, Up, Down): the target's facts from the engine's view (the model's
    `Opening::after` given by place in play; the recordings' queue as it is); whether the
    original's switch visits read first (if it does, its `Open` sent too).
  - **Exit** (its click, Enter, Escape): the screen's closing (§7.9), the map back where it left
    off (its redraw and fade in, `manager_run` 0x4B0C70), the visitor selected when the shown
    player's (`town_screen_open` 0x5BE210's `hero_select`).
  - **The music:** the faction's track at each load through play's audio player
    (`Opening::music`), the map's track back after the closing.
  - **Not in T3a:** the bars' moves (T3b: refused in play as in the model, told in play's report,
    *provisional*); a building's left click keeps its window's notice (T4 to T6).
- **Acceptance:** the Definition of Done (`docs/05-testing.md`); the 18 sequences and 28 stills
  still exact (`h3map.py drawn`); play opens, switches and closes the town screen from each of
  the three entries on a committed map (`h3play.py run`), every command the engine's, its frames
  compared with the original's recordings where the town and the inputs are the same (the
  opening, a switch, the closing); the boxes recorded and exact; `MCL-STUB-7` narrowed (the town
  screen played, its buildings' windows noticed); design §7.20, the log's "M7 T3a", the epic's
  line; coverage 100 % (`h3-map-view`, `h3-ui`), `clients/scripts/check.sh --no-coverage`, the
  scoped verify with no failing step.
- **Depends on:** T2 (done). **Status:** in progress (`map-client/e24-m7-t3a`,
  2026-12-06T10:35Z).

#### E24 M7 T3b — the bars in play

- **Scope:** the heroes' moves (`TownCommand::Heroes`: Space, a portrait's click, `town_garrison_
  click`'s modes 7 to 9, with their refusals' boxes, TWN-ROW-002 to -004) and the creature moves
  (modes 1 to 5, shared with M6's army dialog: the engine's `Move`, `Split`, `Dismiss` on
  `ArmyRef::Garrison` and the garrison hero's army through `Session::manage`; M6's split and
  creature dialogs hosted over the town screen, its Upgrade T6's: the inbox's M6 T1b1b, T1b2,
  T1c2 notes); the screen's facts again from the engine's view after each move; Space's second
  press (§7.13's open point: a game's own garrison hero swapped twice, both fields read);
  `MCL-STUB-7` narrowed to the windows not built yet.
- **Acceptance:** the Definition of Done; `drawn` unchanged; the moves and Space twice recorded
  and exact; play's moves the engine's.
- **Depends on:** T3a. **Status:** waiting (T3a).

### E24 M7 T4 to T8 (outline; each written in full and cut with the user at its start)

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

- 2026-12-06 (the lane, E24 M8 T1b, `map-client/e24-m8-t1b`; **for your screens, nothing to
  change; merge `master` before your next push**): the hot seat's host moved out of
  `hot_seat.rs` into `h3_map_client::host` (design-m8 §8.2, "The seam as built"): the trait
  `Host` (a seat's command or query in, decoded frames out; the reads the wire lacks named with
  their stubs: `decision` SRV-STUB-5, `facts` MCL-STUB-100, `auto` MCL-Q98) and the in-process
  `Local`. `HotSeat`'s methods are as before (`decision`, `facts`, `query`, `play`, `seat`,
  `turn`, …); `hot_seat::{clock, TURN_MINUTES, UNLIMITED}` re-exported. `turn`, `held` and
  `held_over` now read the seats' views, the battle held its frames. A screen that needs another
  read of the engine adds it to `Host` (W, or G with its stub) and `HotSeat`, never a read of the
  session's state in `hot_seat.rs`.

- 2026-12-05 (`map-client-sub1`, E24 M6 T2b, `map-client/e24-m6-t2b`; **for your town screen's
  recruitment and its Portal of Summoning**): the recruit dialog is built whole for a source the
  engine names (design-m6 §6.4): open it on the engine's `Decision::Hire` with
  `h3_map_view::recruit::open(sources, view, (&layout.recruit, player), memory)` (any `HireSeen`,
  `HireSeen::Town { town, index }` included; read-only for a town not the viewer's), drive it with
  `recruit::Open`'s inputs, send its `Answer::Command` (`HireAnswer::Buy`, `Close`) and give it
  the engine's view after with `Open::after(sources, view, refused)` (`After::Shown`, `NoRoom`:
  open `recruit::child(.., Opening::NoRoom)`, a town's GENRLTXT 18 "no room in the garrison",
  `Closed`); a card's creature dialog is `recruit::child(.., Opening::Creature { card, held })`
  (`creature_type_dialog_create` 0x5F4210, `h3_ui::stats::Form::Type`, also the Altar's and the
  Skeleton Transformer's). In play `h3_map_client::recruit_play` hosts it over the map (a
  `dialogs::Dialog`; the hire from `Session::decision`, SRV-STUB-5, the hero's army after it from
  `Session::army`, `Host::army`, SRV-STUB-9): reuse it over the town screen. **The town's own rule to add on your side:**
  the original closes a town's dialog after any purchase, even of two creatures (the upgraded and
  the base one): `recruit_dialog_proc` 0x550CBB tests +0x48 == 98, which `recruit_dialog_init_town`
  0x551560 sets (not +0x90, which the dialog never reads), while the engine keeps a hire of two
  creatures open: send the `HireAnswer::Close` after a purchase the engine took from a town.
  The Portal of Summoning's +0x9C (its no-room box) is not read: `recruit_dialog_init` 0x551350's
  caller there decides it.

- 2026-12-05 (`map-client-sub1`, E24 M6 T1c2, `map-client/e24-m6-t1c2`; **for your M7 T2c, the
  bars' clicks**): `town_garrison_click` 0x5D4C10's modes 1 to 5 are read whole (design-m6 §6.3,
  "The clicks") and built for the army dialog in `h3_map_view::army` (*provisional* there until
  your T2c shares them): view (its creature dialog at (119, 20), the Dismiss for a bar that is
  not the lower or a lower army of more than one stack; with a town and the flag 0 the town is
  passed, so the Upgrade shows: yours), merge and move or swap (the engine's `Move`), the hero
  screen, split (`split_dialog`'s flags: 1 for a bar that is not the upper, or the upper of a
  town whose garrison hero +0xC is set; `h3_map_view::split::Shared`, its bounds `split::bounds`,
  MCL-Q202), and their common end (nothing selected, the split mode off, both bars drawn again,
  Split disabled, then the hover again). The windows a click opens are the host's
  (`army::Opening`, `army::child`, `Open::give`), each move the host's command then the engine's
  view again (`Open::refresh`). `h3_map_view::creature::open` takes a stack's place now
  (`creature::At { whose, slot }`, `Whose::Hero(hero)` or `Whose::Group`, the army dialog's group
  with no hero: the creature's own numbers, the engine's `base_morale` with no hero); a town's
  garrison without a hero is the same case (a `Whose` of its own). In play the dialog is hosted
  over the map (`h3_map_client::army_play`, a `dialogs::Dialog`), its moves through the session's
  new `Session::manage` and `Session::view`.

- 2026-12-05 (`map-client-sub1`, E24 M6 T1b2, `map-client/e24-m6-t1b2`; **for your town
  screen's garrison bars**): the split dialog (`split_dialog` 0x449E90, design §6.2) is
  `h3_ui::split` (its items, bar, edits, OK and Cancel: `layout`, `Open`) with the map's builder
  `h3_map_view::split::open(sources, view, (hero, from, to), (layout, player))`, at its own place
  (177, 20) whoever opens it; its OK's counts become the engine's command in `Open::command` (a
  `Move` when a side is left empty, else `ArmyCommand::Split`). It builds from an own hero's army
  with the hero screen's bounds (`Split::keep` (0, 0)); a town's bars (a garrison's army, the
  town's flags to `split_dialog`, read with T1c's army dialog) need `ArmyRef`'s town or garrison
  and the caller's `keep`. Recorded over the original's hero screen (`h3map.py split`, the
  runbook's "The split dialog").

- 2026-12-04 (`map-client-sub1`, E24 M6 T1b1 part two, `map-client/e24-m6-t1b1b`; **for your
  town screen's creature dialog**): the map's creature dialog is
  `h3_map_view::creature::open(sources, view, ((hero, slot), modal, (dismiss, upgrade)), (layout,
  place, player, sizes), question, memory)`; a town opens it with `upgrade` `Some(enabled)` (the
  Upgrade on `Box46x32.pcx` at (74, 236), `iViewCr.def`; disabled while the cost exceeds the
  treasury, E09 survey §8.3) at its own place (the town screen's caller's, not the hero screen's
  (119, 20)), and answers [`Answer::Closed`]`(h3_ui::stats::UPGRADE)` with `TownCommand::Upgrade {
  town, army, slot, target }` (protocol v101; the legal listing names each affordable upgrade's
  target). It builds from an own hero's facts today (`HeroInfo::facts`); a garrison's stack
  without a hero needs a builder of its own (the record's numbers alone: no hero passed,
  0x5F3E11). Recorded over the original's hero screen (`h3map.py creature`, the runbook's "The
  creature dialog"): its entries take the hero screen's slot; a town's would take the town
  screen's bars (`h3adv.SCREEN_ITEMS["town"]`).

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
