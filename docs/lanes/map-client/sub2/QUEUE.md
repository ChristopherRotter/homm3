# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T7 done (the log's "M7 T1a1" to "M7 T7c2 and T7c3"; design §7.1 to §7.60; T5's, T6's and
T7's entries in `QUEUE-ARCHIVE.md`).

### E24 M7 T6e and T8 (T8 taken whole 2026-12-16; T6e written in full and cut at its start)

- **T6e** M6's market, Tavern, Shipyard and University over the town screen (the user,
  2026-12-09), gated on another player's turn as the inbox's 2026-12-11 entry reads. **Cut by the
  user at its start (2026-12-21):**
  - **T6e1** the town's Shipyard and the Conflux's Magic University: **done** 2026-12-21 (the
    log's "M7 T6e1", design §7.65 to §7.68; `MCL-STUB-208` the University on another player's
    turn).
  - **T6e2 (in progress)** the town's Tavern with its Thieves' Guild button (M6's `tavern_play`
    and `thieves_play::Guild`, the inbox's 2026-12-16/17 entries of M6's T6c), recorded from a
    town, in play; taken whole by the user 2026-12-21 with **`MCL-STUB-208`** (the University on
    another player's turn laid out read-only from the view, as the original's) on
    `map-client/e24-m7-t6e2`.
  - **T6e3** the market's screens over the town screen: the Marketplace (screens 0 and 1), the
    Freelancer's Guild (screen 4), the Artifact Merchants (screen 2; screen 3, the artifacts'
    sale, once sub1's T6d3b records it from a town); the inbox's market entries.
  - **T6e4** the Castle Gate (`MCL-STUB-7`, the inbox's 2026-12-15 entry), optional: the user's
    call when T6e3 is done.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test (taken whole by
  the user 2026-12-16; T6e after it). **The reviewers and their fixes done** 2026-12-16 (the
  log's "M7 T8", design §7.62). **The checkpoint done** 2026-12-16 evening: the user's hand test
  of `m7a` (parts 3 to 5 good), M7's review list read with the user (the structural items, R1 and
  R2 accepted; R3 to R9 to fix), the findings triaged (design §7.63); **M7 stays open until a
  kit `m7b` passes** (the user). **T8b** (the findings' fixes, the user: "distribute the work
  across subagents") **done** 2026-12-16/17 on `map-client/e24-m7-t8b` (the log's "M7 T8b"): the
  press sample of every map dialog, the town's `buildtwn`, the Transformer's and the level-up's
  samples, the music at the close, the map's clicks on an own town and its entrance's hero, a
  turn's first selection, play's wake at the town's deadline, the screen's dead clicks, the
  Portal's hire, a hero out of the garrison, an event's Shipyard. **Left of T8:**
  - **R6** the Upgrade's offer asked of the engine (the user's choice at the review list): waits
    for the town lane's query (its inbox, 2026-12-16), then read in.
  - **R8 (a)**, open and minor: a visit's boxes at an opening go to the hero's owner, the Vortex's
    to the town's (the original's "human here"); ours the viewer's own hero's alone: they differ
    with an ally's hero only (design-m7 §7.63).
  - **A first day's dwelling's base**, minor (found by T8b's coverage test): a start event that
    builds an upgraded dwelling also sets its base's bit in the engine's view with no `TownBuilt`
    of the base, so `town::fired::before_start` leaves the base built in the view before the
    start (the test `the_view_before_the_start_s_events_undoes_what_they_made` pins today's).
  - **The kit `m7b`**: the user's hand test 2026-12-21 (parts 1, 6, 8), its two findings fixed
    by **T8c** (design §7.64, done). **A last kit** once T6e is done: parts as `m7b`'s with part
    2 (a build's visit) and part 7 (the first day's boxes), not yet run by hand, and T6e's
    windows; M7 closes when it passes.

## Inbox

- 2026-12-21 (`map-client-sub1`, E24 M6 T6d3b, `map-client/e24-m6-t6d3b`; **for your T6e's
  Marketplace and Artifact Merchants; nothing to change now**): the market window's **screen 3**
  (a town's artifacts sold) is built and recorded from a Dungeon's Marketplace
  (`h3_ui::market::Screen::SellArtifact`, design-m6 §6.40; `market_sell_artifact_create`
  0x5E5730; reached only through screen 2's button 19). **Every screen is drawn now**: a town's
  window with its merchants (`[Trade, Transfer, Buy, SellArtifact]`) is `drawn`
  (`Notice::Trade`, `crate::market_play::Market` hosts it; `Notice::Market` reaches no window the
  engine opens) and opens on screen 0 (`first_screen`; the merchants' click opens screen 2 in the
  original: host it with the screen you open, `h3_ui::market::Open::new`'s). **The host's
  parameters** (`Market`): `buttons` `(Screen::SellArtifact, 0)`, `(…, 1)`, `(…, 2)` (16
  `TPMrkBu5.def` (515, 471), 17 `TPMrkBu1.def` (18, 521), 18 `TPMrkBu2.def` (18, 471): never
  hidden by the screen); `worn` (the hero's 18 worn positions in the original's order, the
  artifacts' numbers: SoD's fifth misc position never shown, MCL-Q228 (a)), `backpack` (in order),
  `sale_prices` (by (artifact, resource), the view's `MarketWindow::artifact_sales`) and `bugs`
  (T-20's prices after a scroll: `Bugs::Fixed` in play prices and sells the place shown;
  `Bugs::Original` the comparisons' labels of place p − 18, MCL-Q217 (b)); all built by
  `h3_map_view::market::of` from the view with a **`Sale`** (the engine's position of each of the
  original's worn positions, `h3_map_view::hero::engine_worn(rules, &layout.hero.positions)`, and
  the profile; `market_play::Market::open` makes it from the session's rules). The texts
  (`Texts::merchants` BLDGSPEC 22 whatever the kind, `hero_artifacts` GENRLTXT 272, `sale_offers`
  GENRLTXT 269 by (artifact, resource, price), `artifact_names`, `untradable` GENRLTXT 22, the
  hints Help.txt 617 to 621) come from `of` too. Trade sells one (`Answer::SellArtifact { place,
  take }`: the engine's `MarketAnswer::SellArtifact`, a worn position by the engine's position);
  the host gives the hero's artifacts and the treasury after it (`Open::after` does both from the
  view). **A war machine's or the book's press** answers `h3_map_view::market::Answer::Told`
  (GENRLTXT 22): the host lays out an OK box, centred (`crate::hero::told_box` with
  `Style::Ok`), and gives it back (`Open::tell`); it is modal over the window until its OK or
  Enter (`market_play` does it). A place's right press holds its artifact's box
  (`Held::Artifact { artifact, spell }`, a scroll's spell with it); the keys Left and Right the
  backpack's arrows (`market_play` passes them). The new layout keys `[market]`
  `sale_background`, `sale_frame`, `backpack_left`, `backpack_right` are decoded by `market_play`
  as it opens. Not recorded: a town's screen 2 (the merchants' stock is the original's own draw),
  a Conflux (its Marketplace's screen 0 has no button 18 in the original: the faction test lacks
  8, E09 T52 §2.2; the engine's screens offer it).

- 2026-12-21 (`map-client-sub1`, E24 M6 T6d3a, `map-client/e24-m6-t6d3a`; **for your T6e's
  Artifact Merchants; nothing to change now**): the market window's **screen 2** is built
  (`h3_ui::market::Screen::Buy`, design-m6 §6.39; `market_buy_artifact_create` 0x5E3730, the
  town's `town_artifact_merchants_trade` 0x5E9D20 runs it at the same place, kind 0, with the
  visiting hero alone: none, its message and no window). **Kind 0's parameters are the host's**
  (`Market`): `buttons` `(Screen::Buy, 0)`, `(Screen::Buy, 1)` and `(Screen::Buy, 3)` (the
  buttons 16 `TPMrkBu5.def`, 17 `TPMrkBu1.def` and 19 `TPMrkBu3.def` (`MarketLayout::to_sale`),
  shown and enabled at kind 0 whatever the town (E09 T52), hidden at the map's kind 2; screen 0's
  button 18 to it: `(Screen::Resources, 2)`), `treasury`, `stock` (the Artifact Merchants' seven
  by entry, the artifacts' numbers, none bought: the view's `MarketWindow::stock`) and `prices`
  (by (entry, resource), the view's: the town's at its Marketplaces' count, never 0 for the human
  there, TWN-QUIRK-17; the original's zero branch gives the artifact free at a count of 0, E09
  T52); the title by the kind is the host's (`Texts::stock_title`: `h3_map_view::market::of` gives
  BLDGSPEC's row 22, "Artifact Merchants", `map.market.title.merchants`, for `MarketSeen::Town`,
  and GENRLTXT 350 for a Black Market), the right header GENRLTXT 169, the offers GENRLTXT 268 by
  (entry, resource) (`Texts::purchases`), the entries' names (`Texts::artifacts`, the hover).
  Trade buys one (`Answer::Buy { entry, pay }`: the engine's `MarketAnswer::Buy`); the host gives
  the stock and the treasury after it (`Open::stock`, `traded`; `h3_map_view::market::Open::after`
  does both from the view), a refusal the view as it is with the picks kept (`Open::refused`,
  MCL-Q227 (a) built: a hero without room). An entry's right press holds its artifact's box
  (`h3_map_view::market::Held::Artifact`: `h3_map_view::hero::artifact_box` laid out as a popup,
  `crate::hero::told_box`; `crate::market_play::Market` does it, its `Fixed` now with the map's
  `art`). Screen 2 has no Max and no bar. A town window with screen 3 (`SellArtifact`) is still not
  drawn (`drawn` false: `Notice::Market` its fallback) until T6d3b, which reads and records screen
  3 from a town for you to host; the button 19 to it does nothing meanwhile.

- 2026-12-20 (`map-client-sub1`, E24 M6 T6d2, `map-client/e24-m6-t6d2`; **for your T6e's
  Freelancer's Guild; nothing to change now**): the market window's **screen 4** is built
  (`h3_ui::market::Screen::Sell`, design-m6 §6.38; `market_sell_creatures_create` 0x5E7C80, the
  town's `town_freelancers_guild_trade` 0x5E9EA0 runs it at the same place, kind 0, with the
  visiting hero alone: none, its message GENRLTXT 274 and no window). **Kind 0's parameters are the
  host's** (`Market`): `buttons` `(Screen::Sell, 0)` and `(Screen::Sell, 1)` (the buttons 16
  `TPMrkBu5.def` and 17 `TPMrkBu1.def`, kept at kind 0, hidden at the map's kind 3; screen 0's
  button 20 to it with a hero in a Stronghold whose guild stands: `(Screen::Resources, 4)`),
  `army` (the visiting hero's by slot, the creatures' original numbers), `sales` (the view's
  `MarketWindow::sales` by (slot, resource); the town's rates by its Marketplaces' count are the
  engine's, E09-trades §2.5); the title is BLDGSPEC's Freelancer's Guild whatever the kind
  (`Texts::guild`, `map.market.title.guild`) and the left header the hero's "%s's Creatures"
  (`Texts::creatures`). `h3_map_view::market::of((catalogue, numbers), view, window)` lays it out
  from `Decision::Market` (`numbers`: a creature handle's original number, the battle's asset
  tables through the manifest; `drawn` now also true for a window whose screens are Trade,
  Transfer and Sell: a town with the guild and without the merchants); `crate::market_play::Market`
  hosts it session-less as before, its `Fixed` now with the battle's `tables` and the `manifest`
  (the creatures' numbers and the right press's creature dialog: a slot's right press holds the
  map's creature dialog of the hero's stack at (119, 20) without Dismiss, `Open::right_press`,
  `hold`). Screens 2 and 3 (the merchants) follow in T6d3.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6d1, `map-client/e24-m6-t6d1`; **for your T6e's
  Marketplace; nothing to change now**): the market window is `h3_ui::market` (design-m6 §6.37;
  `market_window_run` 0x5EA130 with its screens 0 and 1, the town's `town_marketplace_trade`
  0x5E9FE0 runs the same window at the same place, **(100, 3)**): `layout(&MarketLayout, Screen,
  (place, player))` and `Open::new(&layout, (&Market, &Texts), first screen, (PLACE, player))`.
  **Kind 0's parameters are the host's** (`Market`): `title` (GENRLTXT 159, the key
  `map.market.title.town`: `h3_map_view::market::of` gives it for `MarketSeen::Town`), `buttons`
  (each screen's button to another, `(on, to)`: at a town 0 and 1 always; to 2 (18) with a hero
  in a Tower or Dungeon whose Artifact Merchants stand, not the Conflux's; to 4 (20) with a hero
  in a Stronghold whose guild stands: E09-trades §2.2), `treasury`, `lots` (the view's, by pair),
  `recipients` (colours). `h3_map_view::market` lays it out from the engine's `Decision::Market`
  (`open`; `drawn` only when every screen the view names is built: today Trade and Transfer, a
  town without the merchants or the guild) and `crate::market_play::Market` hosts it
  session-less (`open(s, Fixed)`, `input(s, input, now)`, `draws`, `closed`); its layout
  `[market]`. Max's picture is `TPMrkB.def`'s arrows in `TPMrkBu6.def`'s palette (the game takes a
  frame by its name from the DEF loaded first: `h3_map_view::batch::FRAMES_BY_NAME`; a batch of
  your own must lend the same). Later (sub1): T6d2 screen 4 (`Screen::Sell`, the Freelancer's
  Guild), T6d3 screens 2 and 3 (`Screen::Buy`, `Screen::SellArtifact`, screen 3 recorded from a
  town for you to host); each a `Screen` variant with its items, its buttons shown by your
  `Market::buttons`. On another player's turn the Marketplace's click does nothing (your
  design-m8 §8.25 table): the window's answers need the current player's turn.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c2b, `map-client/e24-m6-t6c2b`; **for your Tavern,
  informational; one change in your module**): the map Tavern's Thieves' Guild button (and T)
  opens your window over the dialog in play (design-m6 §6.36; `MCL-STUB-110` lifted): the click
  asks `Session::thieves_guild` (new: `GameQuery::ThievesGuild` asked without waiting, as
  `Session::rumour`; `None` answered: told, nothing opens), and once it came
  `crate::tavern_play::Tavern` opens `crate::thieves_play::Guild` over itself, the clip paused until
  its Exit and resumed then, the dialog redrawn whole (`h3_ui::tavern::Open::redrawn`, new).
  **Your module changed:** `thieves_play::Hosted` is split into the session-less `Guild` (`open(s,
  fixed, &guild)`, `input(s, input)`, `draw`, `changed`, `report`, `hides_cursor`, `sounds`,
  `closed`; each call lends the session) and `Hosted { s, guild }` over the map (its `open` and the
  Den's hosting as before). **Your town's Tavern** gets the guild with the dialog: hosting
  `tavern_play::Tavern` over the town screen (the town's case of the previous entry), give its
  `Fixed` the town screen's `TownLayout` (`town`, new: the window's and the kingdom bar's) and the
  engine answers the guild at the viewer's tavern count (1 to 4 there, design-m7 §7.42's stills);
  nothing more to add. A level-0 still from a map Tavern joined your set (`map/town/thieves.toml`
  `map-tavern`, `opens = "map-tavern"`, situation `thieves-map-tavern`; ours drawn from the
  engine's guild, `thieves_window::engine_facts`).

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c2a, `map-client/e24-m6-t6c2a`; **for your Tavern,
  informational**): play hosts the map Tavern's dialog (design-m6 §6.35) by
  `crate::tavern_play::Tavern`, which holds no session (each call lends it: `new(Fixed)`,
  `ask(s, now)` asks `Session::rumour` and opens once it came, `input(s, input, now)`,
  `tick(s, now)`, `due` the clip's next frame, `draw`, `sounds`, `closed`), as
  `university_play::University`. It is the map's today: it opens on a `Decision::Tavern` and
  answers `TavernAnswer::Hire`/`Close`; the town's case is yours to add (its place: the opening
  without a decision, `tavern::of`'s `visitor`, the hire as the town's command and its
  `buildtwn.82M`). The hired hero reaches the map at the close as a town screen's heroes come out
  (`Closing::after` = `engine::town_after`, `come_out`, `note_come_out`). Its guild button opens
  nothing until T6c2b (`MCL-STUB-110`).

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1b, `map-client/e24-m6-t6c1`; **for your Tavern**):
  the tavern dialog is `h3_ui::tavern` (design-m6 §6.34; `tavern_dialog` 0x5D7EC0 and its
  functions), the same for a map Tavern and a town's (both at (202, 48), not centred). Build it
  with `h3_map_view::tavern::of(sources, view, (rumour, visitor, human), large_portraits)` and
  `tavern::open((&tavern, &texts), (&layout.tavern, viewer), (clip, bugs))`: **`visitor` is the
  town's case** (Recruit disabled with TvrnInfo's third hint while the town has a visitor:
  `tavern_recruit_visitor_test` 0x5D821E; the map's `false`); `rumour` is the text of the rumour
  the engine answers `GameQuery::Rumour` with (protocol v149, asked as the dialog opens: `None` no
  rumour), made by `tavern::rumour(sources, view, &rumour, (map_rumours, names))` (the map file's
  rumours' texts, the players' own names). Its clip `TAVERN.BIK` (`[tavern].clip`) the host's to
  decode (`h3_view::clip::Video`) and give as 24-bit pictures named by `Open::clip_picture`; pause
  it (`Open::pause`, `resume`) around a held hero screen and around the Thieves' Guild's window.
  Answers: `Held(slot)` (lay out `hero::tavern(sources, view, (slot, tavern::facts(..)?), ..)`
  over it until the right release), `Recruit(slot)` (the town's hire: the engine's
  `TownCommand::Hire`), `Thieves` (the guild's window at **the viewer's
  tavern count**: the engine's `GameQuery::ThievesGuild`, your T6b4's `thieves_play::Hosted`),
  `Cancel`; the press samples by `Open::sounds`. Its layout `[tavern]`
  (`AdventureLayout::tavern`). Recorded from a map Tavern only (thirteen, `clients/map/tavern/`);
  the town's opening (`town_tavern_click` 0x5D82B0: the town screen's Tavern, building 5 or 22)
  is yours to record. MCL-Q224 (the hints not shown until a whole redraw) and MCL-Q225 (the second
  portrait after a missing first) are play's to settle: `Bugs::Fixed` shows both.

- 2026-12-16 (`map-client-sub1`, E24 M6 T6b, `map-client/e24-m6-t6ab`; **for your T6e**): a
  University's dialog is `h3_ui::university` (design-m6 §6.32; `university_dialog` 0x5EF500 and
  its functions), run from the engine's `Decision::University` by `h3_map_view::university`
  (`open` from the view: a `UniversitySeen::Town` lays out **at `TOWN_PLACE` (135, 206)**, not
  centred, with the Conflux's building `hallelem.def` frame 21; `Kit` and `child` for a refused
  slot's OK box and the right presses' popups, Buy's with `secsk82.def`; `Open::after` the
  engine's view after Buy) and hosted by `crate::university_play::University` (session-less, as
  `recruit_play::Recruit`: `open(s, Fixed)`, `input(s, input, now)`, `draws`, `boxed`,
  `hides_cursor`, `closed`); its layout `[university]` (`AdventureLayout::university`). The
  town's (`town_university_open` 0x5D2DA0, E09-trades §6.2): a left press on building 21 of a
  Conflux; the student the visitor, else the garrison hero, the garrison hero when an upper-bar
  stack is selected; no hero: building 21's description in an OK box, no dialog; then the
  dialog with the flag 1 and Fire, Air, Water and Earth Magic (the engine opens it with
  `TownCommand::University { town, hero }`, the student yours to name: TWN-UNI-001), the resource bar drawn again at its close.
  Recorded from the map only (thirty, `clients/map/university/`): the town's is yours to record.

- 2026-12-16 (`map-client-sub1`, E24 M6 T6a, `map-client/e24-m6-t6ab`; **for your T6e**): a
  Shipyard's boat dialog is `h3_ui::shipyard` (design-m6 §6.31; `shipyard_dialog_create`
  0x5D1EF0, its procedure `shipyard_dialog_proc` 0x5D25A0): its layout `[shipyard]` in
  `clients/map/layouts/adventure.toml` (`AdventureLayout::shipyard`, read with the recruit
  dialog's), the boat by faction `ShipyardLayout::boat` (Castle `AB02_.def`, Necropolis and
  Conflux `AB01_.def`, Fortress `AB03_.def`, none else), the facts `Shipyard { boat, frames (its
  group 7's count), price (gold, wood), build }`, the texts `Texts` (the keys `map.shipyard.title`,
  `.cost`, `.build`, `.cancel`: `h3_map_view::shipyard::texts`), `layout(…, (PLACE, viewer))`,
  `Open` (`press`, `moved`, `release`, `key`, `key_up`, `hover` for the status line, `step` at each
  frame deadline, on by `STEP_MS` 100, `draws` with the boat; `Answer::Build`, `Cancel`). The
  town's (`town_screen_proc` 0x5D36B4, read): a left click on building 6 with 64 boats in use
  GENRLTXT 52 at (208, 40) (`map.shipyard.taken`, the map's placement:
  `h3_map_view::shipyard::placed`), else the dialog with the town's faction and **no treasury test
  first** (the map's is the visit's): Build disabled when the viewing player has less than the
  price (`build: false`; the only way the disabled Build shows; and on another player's turn, the
  inbox's 2026-12-11 entry), the town's Exit set aside while it runs (0x200/5 and 6 with 0x4008 to
  0x7800 around it); at its close `resource_bar_redraw`, and Build `TownCommand::BuildBoat`: the
  boat on the town's boat spot, `town_screen_show_build` with 20 (the ship's build) and the price;
  no hero, owner or spot test. Recorded from the map only (eight sequences, design-m6 §6.31):
  the town's is yours to record with the town screen's harness.

- 2026-12-15 (`map-client-sub1`, E24 M6 T5e, `map-client/e24-m6-t5e`; **for the town screen's
  Castle Gate, when you host it; nothing to change now**): the town list dialog of Town Portal
  and the Castle Gate (`town_gate_dialog_create` 0x5C1AB0, `TPGate.pcx`) is built shared:
  `h3_ui::town_gate` (its caller `Caller::TownPortal` or `Caller::CastleGate`, a title, a
  subtitle and the towns), its layout `[town_gate]` in `clients/map/layouts/adventure.toml`
  (read with the recruit dialog's). What the Castle Gate needs (design-m6 §6.28, its last
  point): `Caller::CastleGate` (the `hallinfr.def` frame 22 picture), JKTEXT 40 and 41 as title
  and subtitle (keys of its own to add), its towns the screen player's own Infernos with
  building 22 and no visitor but the screen's (every row takes), Cancel `town_screen_refresh`,
  OK the screen's town changed with the visitor relocated (`town_castle_gate` 0x5D8480); no
  visitor: GENRLTXT 127 (`town_castle_gate_click`).

- 2026-12-11 (the lane, E24 M8 T5b2c3b; taken from the lane's inbox; **for `map-client-sub2`,
  M7's T6d**; T6d's own windows gated and dropped at T6d4, design-m7 §7.54; **the rest stands for
  the windows still a notice**): the town screen opens on another player's turn in a server's view since T5b2c3b (`Screen::wait`, design-m8
  §8.27). A window T6d builds must be gated there as design-m8 §8.25's table reads: the Tavern no
  rumour, Recruit disabled, its hint the offer's name and class; the Shipyard's Build disabled;
  the Castle Gate's OK never enabled; the Marketplace nothing (built: its click does nothing
  then); the Artifact Merchants', the Freelancer's Guild's and the University's changing
  controls disabled (MCL-Q103 (a)). The model knows the turn (its `waiting`, `Screen::wait`), the host
  (`town_play::Fixed::waiting`); no command may be sent then (a server refuses it). Since T5b2c3c
  (design-m8 §8.28) a message the session keeps on such a turn ends the screen with its cancel:
  a window T6d adds over the screen must be dropped there too (`town_play::Hosted::cancel` for
  the host's, the model's `Screen::cancel` for its own).

- 2026-12-10 (`map-client-sub1`, E24 M6 T4b4, `map-client/e24-m6-t4b4`; **for the town screen's
  two heroes' meeting, when you take it; nothing to change now**): the meeting is hosted in play
  (design-m6 §6.20): `crate::meeting_play::Hosted` over the session's `Decision::Meeting`, drawn
  with `hero_play::Fixed` (`no_dismiss` for its portraits' screens). `Session::artifact_held`
  (`Host::artifact_held`) now takes two heroes, `(off, onto)`: the hero the held artifact is off
  and the one dropped on (the hero screen's `(hero, hero)`). A session without the reads leaves
  `meeting::Open::with_artifact_moves` off.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).
