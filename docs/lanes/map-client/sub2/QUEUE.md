# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T5 — the fort's window and the Mage Guild (written in full 2026-12-08 at its start)

T1 to T4 done (the log's "M7 T1a1" to "M7 T4d2"; design §7.1 to §7.30). The fort's window from
the Fort, Citadel or Castle with its rows' hire, a dwelling's and a horde's hire from the town
screen (M6's recruit dialog, merged), and the Mage Guild's window with its spells' boxes and the
spell book's purchase (`BuySpellBook`) (epic M7, decisions: the static facts from the engine's
ruleset, the dynamic from the view, faithful first). Four parts in the M7 order; each may be cut
again at its start. Branches `map-client/e24-m7-t5<part>`.

- **T5a** the code read, taken whole by the user: **done** (design §7.31; the log's "M7 T5a": the
  fort's window, its rows, clock, hover and presses; the dwellings' hire; the guild's window, its
  fill, hover, presses and the book's offer; VCMI compared; T5b's list). **T5b** recorded, taken
  whole by the user: **done** (design §7.32; the log's "M7 T5b": `h3map.py fort` and `guild`, 25
  and 18 stills, twelve sequences, each twice; the reading settled throughout). Then **T5c**:
- **T5c** drawn, cut by the user at its start: **T5c1** the stills, **done** (design §7.33; the
  log's "M7 T5c1": `town::fort`, `town::guild`, `h3-map-view fort` and `guild`, 41 of 43 exact).
  **T5c2** the sequences, taken whole by the user: **done** (design §7.34; the log's "M7 T5c2":
  the twelve sequences and the guild's two book stills exact, `town::sequence`'s windows, the
  hire hosted in the replay, the fort's `generator`; MCL-Q308 asked). Then **T5d**:
- **T5d** in play, cut by the user at its start: **T5d1** both windows on the town screen in play
  and the book bought, **done** (design §7.35; the log's "M7 T5d1": the fort's and the guild's
  facts from the view, `BuySpellBook` through the session, the question's buttons, a hire's click
  its notice; `town-windows` and `town-book` played exact). Then **T5d2**:
- **T5d2** the hires in play: a dwelling's, a horde's, a fort's row's and the Portal's hire
  through M6's recruit dialog (`recruit_play`'s, hosted over the town screen and over the fort:
  `Window::Hire`, its cards on the shared deadline, the parent's Exit disabled), a town's dialog
  closed after a purchase (MCL-Q308: the client's `Close`), the facts after it (the bars, the
  fort's row count at its next step, both resource bars), the map told at the close (the armies);
  play games of each hire read back exact; the hire's notice gone (`MCL-STUB-7` narrowed to T6's
  buildings).

### E24 M7 T6 to T8 (outline; each written in full and cut with the user at its start)

- **T6** the town-only windows (the Blacksmith and the Ballista Yard, the Skeleton Transformer,
  the description boxes), the Thieves' Guild's window, the town events' boxes, M6's dialogs hosted.
- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

- 2026-12-09 (the lane, E24 M8 T4b, `map-client/e24-m8-t4b`; **nothing to change; merge `master`
  before your next push**): `host::Host` has three more methods (`seat_number`, `whole`, `wait`;
  `Local`'s: the number itself, `true`, `false`), `Remote::wait` is the trait's now, and
  `crate::script` and `play::in_turn` are generic over the seats' host; the hot seat's behaviour is
  unchanged (its tests as before). Protocol v132: `CreateMapGame` and `UploadMap` carry
  `computers` (design-m8 §8.17).

- 2026-12-09 (the lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  details when they changed (`ServerMessage::GameDetails`, protocol v130, design-m8 §8.15;
  `SRV-STUB-7`, `-8` lifted), so the seat's view holds a new day's spell points, an artifact's place
  and a level-up's offered levels. A tavern's heroes' spell points stay as told (`SRV-STUB-6`, the
  user's call: no view reads them yet); a tavern window that shows them would need it lifted.

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v129, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c2b2, `map-client/e24-m6-t3c2b2`; **for the town
  screen's hero screen, when you host it; nothing to change now**): play's hero screen takes the
  artifacts' moves (design-m6 §6.14): `crate::hero_play::HeroScreen` reads them through the
  session (`window::Session::artifact_moves`, `artifact_held`: `Host::artifact_held`, G,
  `MCL-STUB-106`) and keeps the player's combinations there (`Session::combinations`,
  `remember`); a host of it forwards `Dialog::artifact` (the held artifact as the cursor, type 4,
  `timeline::ARTIFACT_CURSOR`), as `army_play` does. Play takes `--drawn-cursor`
  (`h3play.py run --drawn-cursor`) for a run whose frames read back must hold the cursor.

- 2026-12-08 (the lane, E24 M8 T3b, `map-client/e24-m8-t3b`; **for your screens, nothing to
  change; merge `master` before your next push**): protocol v126 tells the map's texts
  (`OfferKind::OpenBox { text }`, `Fight { text, guards }`, the events' `text`; design-m8 §8.12):
  `window::Session::bodies` and `paint::Bodies` are gone, `Session::sod` tells the hero screen's
  edition (`sod_map`), `Ask::OpenBox` carries its own text; `paint::for_live` and `live_walks`
  take no map bodies (`MCL-STUB-28` lifted).
- 2026-12-08 (the lane, E24 M8 T3a, `map-client/e24-m8-t3a`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its open decision
  whole (`ServerMessage::GameDecision`, protocol v123, design-m8 §8.11; `SRV-STUB-5` lifted), so
  `Host::decision` is gone: `HotSeat::decision` and `Session::decision` read the seat's own view,
  and `Session::view` shows a hire, a market, a University, an Altar or a Hill Fort open with its
  view (`recruit_play::hire_view` is the view). `Host::facts` and `Host::army` stay until T3c
  and T3d.
- 2026-12-08 (`map-client-sub1`, E24 M6 T3c1b, `map-client/e24-m6-t3c1b`; **for your town screen's
  hero portraits, when you take them; nothing changed in your paths**): the hero screen is hosted
  in play (design-m6 §6.11): `crate::hero_play::HeroScreen::open(session, fixed, hero)` lays out
  the viewer's hero's screen from the engine's view, takes the window's inputs
  (`HeroScreen::input` with the session: each move the session's `manage`, the screen from the
  view after it), draws over any frame (`draw`) and tells its close (`closed`, `dismissed`). The
  town screen's portraits open it as the original does with `hero_screen_no_dismiss`
  (`town_garrison_click` 0x5D4EBF, 0x5D4F13: edx 1): `hero_play::Fixed { no_dismiss: true, .. }`,
  as the army dialog's portrait does over its dialog (`crate::army_play`, `take_hero`: the screen's
  inputs until it closes, then the dialog again from the view). The town screen's own refresh after
  it and the map's after its close are yours (the original: `adventure_full_update(0, 0)`, the
  dialog drawn again). Until then its portraits keep `Notice::Hero`.

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b2b2, `map-client/e24-m6-t3b2b2`; **for your town
  screen's heroes, when you draw their right press; nothing changed in your paths**): the hero
  quick view (`hero_displayed_army` 0x52EAD0 at level 2, read whole: design-m6 §6.9) is built:
  `h3_map_view::hero::Quick` (an own hero's: `hero::of`'s `Screen::quick` makes one per listed
  hero from the view, `quick_of`'s reads), `hero::quick_view` (its items' `Shown`, over
  `status::hero_quick_view`: the status window's hero with the army packed, the background in
  the owner's colours) and the layout's `[hero_quick_view]` (`AdventureLayout::hero_quick_view`,
  at the hero screen's (420, 370)). `town_screen_proc` holds the same dialog at **(320, 370)**
  (0x5D40BB and 0x5D4138, its two heroes' portraits): place it there. Also `hero::artifact_box`
  (`artifact_box` 0x4D9A00: an artifact's description at y 28, a scroll's spell's picture), the
  market's and the altar's artifacts' box too.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).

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
