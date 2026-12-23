# Map client sub-lane 2 — QUEUE archive (E24 M7)

Done tasks of `map-client-sub2`, moved verbatim from `QUEUE.md` by the session that finished them
(`docs/08-work-process.md`, "Keeping the start-of-session reading small"). Newest first.


## The inbox's finished items (moved 2026-12-23, the user's answers, design §7.105: each looked at)

**The results.** The first: the block stands before `input_of`'s `match` since the join (`town_play`,
`holds_box`), nothing to do. The second: the creature stood, but the hire's shared deadline moved on under a
description, under a card's held dialog and under the no-room box, so the first step after their close came up to
100 ms late; built as over the map (`Screen::hire_covered`; read, not recorded).

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`; **for `map-client/e24-m7-t9-press`,
  whoever merges second**): `town_play::Playing::input_of` ends a held box at the left button's press
  (the early `holds_box` block before its `match`; `popup_run_held` 0x602A40, design-m6 §6.59). Your
  branch rewrites that function's left button: keep the block before it.
- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-126`; **for your town screen's hire;
  nothing to change, look once**): `MCL-STUB-126` is lifted (design-m6 §6.49). A right press over the
  creature dialog a card of the recruit dialog runs now holds the description of the item there; the town's
  hire over the screen or the fort runs the same `recruit_play::Recruit`, so it has it too: `hides_cursor`
  is true then, `step_at` steps no creature. `recruit::Answer` has a third thing to lay out, `Described`:
  `town_frames/windows.rs`'s `Hire::drive` got the one match arm it needs to compile (changed, nothing
  laid out, as its `Open`). The popup's rules moved from `creature::Open` into `h3_ui::stats::Modal`
  (`hold`, `describes`, `right_release`, `boxes`), your bars' dialog's behaviour the same. One thing to look
  at: under a description held over the hire's creature dialog the town screen's shared deadline still
  moves on, where the original's popup runs no procedure; the creature stands all the same.

## Done 2026-12-23 (M7 T9's item 13; the log's "M7 T9: the guild's style", design §7.104)

- **T9's item 13, the Thieves' Guild's style of a computer** (Warrior, Builder, Explorer; **MCL-Q310**,
  the user's answer: as the original's). *Small; waits for E31's #1809* (`TWN-STUB-18` lifted there, the
  wire's `GuildPlayer::kind`: the ai lane's note in the lane's inbox comes with it): `Tactic::of`
  (`h3_map_view::town::thieves`) takes the told kind in place of the seat's human flag; until then a
  computer's line stays empty.

## Done 2026-12-23 (M7 T6e, T8 and T9, but for what `QUEUE.md` keeps; T9's record: the log's four "M7 T9" entries, design §7.89 to §7.102; its item 8 void since MCL-Q321 (a))

### E24 M7 T6e and T8 (T8 taken whole 2026-12-16; T6e written in full and cut at its start)

- **T6e** M6's market, Tavern, Shipyard and University over the town screen (the user,
  2026-12-09), gated on another player's turn as the inbox's 2026-12-11 entry reads. **Cut by the
  user at its start (2026-12-21):**
  - **T6e1** the town's Shipyard and the Conflux's Magic University: **done** 2026-12-21 (the
    log's "M7 T6e1", design §7.65 to §7.68; `MCL-STUB-208` the University on another player's
    turn).
  - **T6e2** the town's Tavern with its Thieves' Guild button, taken whole by the user with
    `MCL-STUB-208`: **done** 2026-12-22 (the log's "M7 T6e2 and MCL-STUB-208", design §7.69 to
    §7.72; MCL-Q313 answered (c); `MCL-STUB-208` lifted: the University on another player's turn
    read-only from the view).
  - **T6e3** the market's screens over the town screen (the Marketplace, the Freelancer's Guild, the
    Artifact Merchants): **done** 2026-12-22 (the log's "M7 T6e3", design §7.73 to §7.77;
    MCL-Q314 (b), built).
  - **MCL-Q315 (a)** (the user, 2026-12-22): the Artifact Merchants' stock told with the town screen's
    facts, their window read-only on another player's turn: **done** 2026-12-22 (design §7.88,
    protocol v159, `MCL-STUB-209` lifted).
  - **T6e4** the Castle Gate (the user, 2026-12-22: included): **done** 2026-12-22 (the log's "M7
    T6e4", design §7.78 to §7.81; MCL-Q320 (b), MCL-Q321 (a), `MCL-STUB-212`).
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
  - **R6** (the Upgrade's offer asked of the engine) with the first day's facts and a first day's
    dwelling's base: **done** 2026-12-22 (the log's "M7 R6", design §7.85, §7.86).
  - **R8 (a)** (the Vortex's box to the town's owner), `MCL-STUB-206`, `-207` and the review of T6e1
    and T6e2 (eleven findings, ten fixed; T6E-3 is MCL-Q326 (a): the guild's button
    disabled on another's turn): **done**
    2026-12-22 (the log's "M7 leftovers", design §7.82 to §7.84; MCL-Q325 open).
  - **The last kit, `m7c`** (built 2026-12-22 with T6e's windows, `m7b`'s parts 2 and 7, the hall's
    bar's boxes and the bars' Upgrade): the user's hand test; its findings fixed; M7 closes when it
    passes (then: the epic's M7 section to the archive, the README's row, the sub-lane's end as
    `docs/08-work-process.md` says).

### E24 M7 T9 — the review list's known differences made the original's (the user, 2026-12-22)

From the audit of 2026-12-22 by the rule "Faithful to the original" (`docs/08-work-process.md`); its tables with the evidence: `docs/lanes/map-client/review-m6/AUDIT-M7-M8.md` on the branch `map-client/e24-m6-t8-review` (not for merging). M7's list was accepted as a
whole on 2026-12-16 without these being spelled out; the user, 2026-12-22 19:31: **build them like the
original**. M7 closes with them built (or stubbed with what they wait for). Per item settle the original's
first (code or a recording), then build it; each checked in the code before work starts.

1. **The press sample's volume:** `button.wav` at volume 64, about half; ours full in every map and town
   dialog (`Cue::Effect` carries no volume; §7.63; the ledger's 0x4568B8).
2. **Buttons held by the mouse** on the town screen go down under it, up as it leaves, with the sample again on
   coming back; ours draws none pressed (§7.20, §7.63; `Screen::down`).
3. **An OK box over the town screen** closes by its OK button or keys alone; ours at a press anywhere (§7.20,
   §7.35; `town_play::input_of`).
4. **The bars' hero portraits:** the hero's own, a map's repainted one too (§7.20; `town/played.rs`).
5. **A build's show** waits for `buildtwn` to end (at most 4 s) before the restore; the Tavern's hire and the
   ship's show the same (§7.25 step 5, §7.63, §7.69).
6. **The Transformer's sound** is cut when its window closes (§7.63).
7. **The terrain's music** is asked for after the last tile's visit at a walk's end, not before (0x408153, §7.63).
8. **The split mode after a switch:** a select draws the frame of its place alone (0x5D4C79, §7.62).
9. **An ally's hero's portrait** in the town opens his hero screen (his details are not on the wire; §7.30).
10. **The guild's spell book offered to an ally's hero** visiting your town, for your gold (engine and wire; R1
    was about an ally's town; §7.35, §7.62).
11. **A visit's boxes** go to the player they are for when he sits at this machine (R8 (a); engine; §7.21).
12. **A new game's town list** in the original's order (Hoard's Red: the Fortress before the Castle; **MCL-Q38**).
    *Small, after a reading* of how the list is built (`setup_towns` 0x4CAA70 or the turn's start).

12 and 13 are the user's answers of 2026-12-22, 20:46, to the open questions (`../QUESTIONS-ANSWERED.md`).

Never compared (record or read, then the same): the audit's table (d) for M7, nine items.

## The inbox's finished items (moved 2026-12-23, M7 T9: `hero_looks` read by the bars since item 4; the town screen opens no meeting: the exchange screen's one caller is `visit_hero`)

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

## The inbox's finished items (moved 2026-12-22, M7 T6e3 and T6e4: the market and the Castle Gate hosted on the town screen)

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **for your T6e3
  and the town's bars; nothing to change now**): (1) a creature dialog's morale and luck text held
  by the right button over it is ready for the town screen's bars (`MCL-STUB-126`):
  `h3_map_view::creature::Open`'s `describe` (the text and picture under a point), `hold` (the box
  laid out by `h3-map-client`'s `creature::popup`) and `right_release`; the step missing is
  `town_play::Over::step`'s (design-m6 §6.49, the pattern `army_play`). (2) SoD's combination
  question after a purchase from the Artifact Merchants comes with the market window you host
  (`crate::market_play`, `market::Answer::Asked`; design-m6 §6.48): its yes is `Manage::Assemble`
  once the market's decision is closed.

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
  rumour, Recruit disabled, its hint the offer's name and class (read again by T6e2: not written;
  ours an empty line, MCL-Q313 (c)); the Shipyard's Build disabled;
  the Castle Gate's OK never enabled; the Marketplace nothing (built: its click does nothing
  then); the Artifact Merchants', the Freelancer's Guild's and the University's changing
  controls disabled (MCL-Q103 (a)). The model knows the turn (its `waiting`, `Screen::wait`), the host
  (`town_play::Fixed::waiting`); no command may be sent then (a server refuses it). Since T5b2c3c
  (design-m8 §8.28) a message the session keeps on such a turn ends the screen with its cancel:
  a window T6d adds over the screen must be dropped there too (`town_play::Hosted::cancel` for
  the host's, the model's `Screen::cancel` for its own).

## The inbox's finished items (moved 2026-12-22, M7 T6e1 and T6e2: the Shipyard, the University, the Tavern hosted on the town screen; `MCL-STUB-208` lifted)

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

## The inbox's finished items (moved 2026-12-17, M7 T8b: `MCL-STUB-8` lifted, design §7.63; MCL-Q309's hand test in the kit `m7b`)

- 2026-12-15 (the town lane, E09 T92b, `town/e09-t92`, `cross-lane`; MCL-Q309 (b) narrowed,
  answered; **built for you, docs left**): protocol **v143** (no new bump). The guild's
  `GuildHero::hero` is the best hero's id where `hero_looks.heroes` gives it a look of its own,
  else none (any other id would tell a tavern's history, TWN-Q53). `thieves::hero_look` now takes
  `(hero, hero_type)` and shows that hero's own look over its type's (`HeroLooks::of`), else the
  type's look as before; play passes the guild's id, the stills (`thieves_window`) none. Its test
  `a_best_heros_look_by_its_id_else_its_type`. Left for you: design-m7 §7.41/§7.44 (the lines
  "by its type's look (MCL-Q309 (a))") and your HANDOFF's "Open: MCL-Q309"; a hand test with a
  renamed map hero as a column's best when convenient. **The docs done** (map-client-sub2, E24 M7 T7c2
  and T7c3's pull request, 2026-12-15: §7.41, §7.44 and the HANDOFF); the hand test left (T8's).

- 2026-12-15 (the town lane, E09 T92a, `town/e09-t92`, `cross-lane`; MCL-Q311 (a); **for you
  to build: `MCL-STUB-8` stands**): protocol **v143**. The game's start now tells day 1's start
  whole, in a new message `ServerMessage::GameStartEvents { n, events }`, once, right after the
  viewer's first `GameSnapshot` (and its `GameClock`), before the turns, to each viewer that may see
  any of it (`h3_game::GameState::start_events` projected as a later turn start's `GameEvents`:
  `ResourceGained`/`ResourceLost`, `TimedEventFired` and `TownEventFired` with their texts, each town
  event's `TownBuilt` with its views and visits, the creatures' `TownChanged`), in the order they
  fired, **without `TurnStarted`**. **Told, not folded:** the snapshot already shows what they
  made (folding would count the gains twice and list `events_today` twice); a restore and a
  re-taken seat never get it. The old opening `GameEvents` (each `TownEventFired` alone) is gone.
  The client only counts its number (`hot_seat.rs`' `number`, `tests/engine.rs`' `live_since`) and
  ignores it otherwise. Left for you: read it in play's record (`engine::played`: the opening's
  boxes, e.g. a `fired` entry for the first turn, which `TurnStarted` does not mark) and lay them
  out over the opening's cover (`Painter::play_seat`'s `None` arm, a single game's first day);
  `town::fired::of` needs the view before them, and the snapshot is after them (the creatures'
  counts before = the snapshot's less what the events added). Then lift `MCL-STUB-8`.

## The inbox's finished items (moved 2026-12-16, the inbox's E09 T92d read-in)

- 2026-12-15 (the town lane, E09 T92d, `town/e09-t92`; taken from the lane's inbox; **for you to
  act on when you choose**):
  `TWN-STUB-23` is lifted: a stack of a town's visitor or garrison hero whose specialty upgrades
  its creature (Gelu's Archers, Marksmen, Wood Elves, Grand Elves into Sharpshooters; Dracon's
  Monks, Zealots, Mages, Arch Mages into Enchanters; HER-ADV-010) may name the specialty's target in
  `TownCommand::Upgrade` (no wire change, protocol unchanged), whatever the town's faction and
  dwellings, and the legal listing names it after the town's. The original's town screen, which
  passes the row's hero, offers the specialty's target in place of the town's (survey
  `E09-hero-buildings.md` §8.2 point 4; batch TWN-7's TWN-7-9), its Kingdom Overview the town's.
  `h3-map-view`'s `creature::upgrade` (the town screen's offer) reads the town's alone and its doc
  still names the stub: pass the row's hero's details and take `h3_towns::upgrade_targets(...)[0]`
  (the specialty's) where it is `Some`, else the town's.
  **Done** 2026-12-16 (`map-client/e24-m7-twn-stub-23`; the log's "M7 E09 T92d read-in", design-m7
  §7.61): `creature::upgrade` offers `h3_towns::upgrade_targets`' first with the row's hero.

### E24 M7 T7 — a whole hot-seat game through the town screen (cut at its start 2026-12-15) — done 2026-12-15

- **Scope:** a whole two-human hot-seat game whose turns go through the town screen: both towns
  opened, built in every day, their dwellings' and the fort's hires, the spell book's and a war
  machine's purchases, the Transformer's work, an Upgrade, the bars' moves and a split, the
  heroes' moves, a switch, the town events' boxes, a Den of Thieves' guild, a battle's level-up
  and the new week's growth; every command the engine's (`h3_map_client::script` through the hot
  seat's session, M5 T7a's), then the same game in the window opening each window (M5 T7b's).
  The market, the Tavern, the Shipyard and the University keep their notice until M6's T6
  merges them (the user, 2026-12-09): their clicks show it (no command). The Castle Gate's
  arrival, once hosted (`MCL-STUB-7`), is a load of the town screen: it asks
  `GameQuery::TownScreen` as the opening and a switch do (design §7.56); not in T7.
- **The cut** (the user, 2026-12-15; the four offered recommendations taken):
  - **T7a** (**done** 2026-12-15: the log's "M7 T7a", design §7.57) the game headless by a
    script: the new two-human situation `map/town/situations/game-play.toml` (Red's Castle
    Ravensford and Thornwick, Blue's Necropolis Gloomhallow with its Transformer, a Den of
    Thieves, a town event each, a neutral stack), its script `clients/map/games/town-game.txt`
    to **day 8** (the user: a week of builds and the new week's growth and hires; 98 commands
    accepted, 0 refused, 1 battle); the replay verified, both records read, each seat's view the
    engine's after every line; `script::tests` pins its report and the final hash
    (0xdbe31e594afbc0f8 at T7a; 0x4cca9feb9f311c8d since E12 T28b's state hash v36).
  - **T7b** (kept whole by the user at its start, 2026-12-15; rejected: by days 1–4 and 5–8, by
    player's turns; **done** 2026-12-15: the log's "M7 T7b", design §7.58) the same game in the
    window by hand (`town-game.window.txt` under Xvfb by
    `h3play.py`): each window opened from play, every frame read back exact, the window's replay
    the script's byte for byte, both records the same; the script re-made where the window
    cannot play a line (M5 T7b's way).
  - **T7c, a build's visit** (`MCL-STUB-205`, design §7.55) its own task after T7b (the user): the
    game builds the Stables and the buildings visited once only with no hero in their town
    meanwhile; its line added to the game when the stub is lifted. **Cut by the user at its
    start** (2026-12-15 evening; the recommended of four): **T7c1** (**done** 2026-12-15: the
    log's "M7 T7c1", design §7.59; `Screen::build_visit`, the sequences' `build_visit`) the
    original's builds with a visit recorded (a Dungeon's Academy of
    Battle Scholars built with a garrison hero and a visitor: their boxes and level-ups; a
    Castle's Stables built with a visitor) and the model's build show running the visit's steps
    before its dissolve, the replay host's, drawn exact; **T7c2** play's host (the engine's events
    of `TownCommand::Build`, the level-ups answered over the screen, `MCL-STUB-205` lifted, a play
    game: the model takes the steps by `Screen::build_visit` in the answer to `Ask::Build`) and
    **T7c3** the town game's line (a build with a visit at its end, the script's report
    and hash and the window file re-run), together in a later session (**done together**
    2026-12-15: the log's "M7 T7c2 and T7c3", design §7.60; the user at its start: kept together,
    the line Red's day 9 appended, the Stables built with the Knight in Ravensford; the session's
    call: Red's day-3 town event's wood 5 to 15, the Stables' 10 wood).

## The inbox's finished items (moved 2026-12-15, the inbox's E09 T90 read-in, design §7.56)

- 2026-12-11 (the town lane, E09 T90a and T90b, `town/e09-t90`, one pull request, `cross-lane`
  with the user's consent; **yours to read in, MCL-Q300, MCL-Q303 and MCL-Q304 built**): protocol
  **v139**: `GameQuery::TownScreen { town }` answered
  `GameAnswer::TownScreen { town, screen: Option<TownScreen> }` (`wire::game::TownScreen { ship,
  growth, share_bp, legion, dwellings }`, the arrays as vectors; `h3_game::town_screen`,
  TWN-VEW-008), for the town's owner and an ally's visiting player, at any time. Ask it at each
  load of the town screen (the opening, a switch, the Castle Gate's arrival) and after each command
  sent from it; draw the ship from `ship`; lift `stub: MCL-Q303` in `town/played.rs` and
  `town/fort.rs` with `growth` (the cells) and the three parts (the growth box: the Statue's line
  (g + the castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
  `dwellings[index]`, the Grail's the rest). T90b: `TownCommand::Switch { town }` (TWN-GLD-005,
  -006; E09 decision 328): send it for the new town at each switch of the town screen (a list
  slot, Up, Down) in place of nothing; with a visitor there the visitor, then the garrison hero,
  learn the guild's spells (`HeroChanged`), no Vortex, Stables or building visited once; refused
  only as `Open` (`UnknownTown`, `NotOwner`), accepted when it changes nothing. The replay word
  `town switch <town>` (replay format v40). Then move MCL-Q300, MCL-Q303 and MCL-Q304 to your
  answered questions.

- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane`; taken from the lane's inbox;
  **MCL-Q308 built; nothing breaks**): the engine closes a town's hire after any purchase
  (`GameState::hire`, GAM-DEC-008 amended; a further answer `NoDecision`, the town's `Recruit`
  reopens it at the lowered count). Your `Close` after a town's purchase
  (`town_frames::windows::answered`, `recruit_play::Recruit::play`) is sent only while the hire
  stays open, so it is never sent now: drop that branch when you next touch them, and move
  MCL-Q308 to your answered questions.

- 2026-12-10 (the town lane, E09 T86, docs only; taken from the lane's inbox; **your questions
  decided, built at E09 T87 and T90**): at `TWN-Q52` (E09 decisions 321, 327, 328; design note
  `E09-design.md` §162, §168). MCL-Q300 and MCL-Q303 by a query, `GameQuery::TownScreen { town }`
  (the ship on the boat spot, the growth's map parts; asked at each load of the town screen and
  after each command sent from it; T90); MCL-Q304 (c), `TownCommand::Switch { town }` (T90);
  MCL-Q308 (b), the engine closes a town's hire after any purchase (T87). Your readers change in
  those pull requests (`cross-lane`); the stand-ins (`stub: MCL-Q303`, the client's `Close` after a
  town's purchase) retire then. MCL-Q302 stays yours.

## Done 2026-12-15 (M7 T6d4, the last of T6)

### E24 M7 T6 — the town-only windows, the Thieves' Guild, the town events, M6's dialogs (written in full 2026-12-09 at its start) — done 2026-12-15

T1 to T5 done. The town screen's remaining windows (epic M7, decisions: the static facts from the
engine's ruleset, the dynamic from the view, faithful first), cut by the user at its start into
four parts by window, each read, recorded, drawn and played in the M7 order (each part may be cut
again at its start). Branches `map-client/e24-m7-t6<part>`.

- **T6a** the town-only windows, **taken whole by the user for one session** (stopped at a seam if
  it grows): the Blacksmith's dialog (the Blacksmith 16, a Stronghold's Ballista Yard 22;
  `TownCommand::BuyWarMachine`), the Skeleton Transformer's (a Necropolis's 22;
  `TownCommand::Transform`), the description boxes of the buildings that open nothing (an OK box;
  **the Grail's building 26 added by the user**, E09 T83 having built it). In parts: **T6a1** the
  code read, **done** (design §7.37; the log's "M7 T6a1"); **T6a2** recorded, **done** (design
  §7.38; the log's "M7 T6a2": ten town sequences); **T6a3** drawn, **done** (design §7.39; the log's
  "M7 T6a3": `town::smith`, `town::transformer`, the left click's boxes, the ten sequences exact);
  **T6a4** in play, **done** (taken whole by the user; design §7.40; the log's "M7 T6a4": both
  windows through the session, the holding area as the engine's `Transform`, moves and splits,
  `MCL-STUB-7` narrowed): **T6a done**.
- **T6b** the Thieves' Guild's window (`GameQuery::ThievesGuild`, a Den of Thieves'
  `ThievesGuildSeen`), **written in full 2026-12-10 at its start**: the window (800 × 600: the
  places' flags per row, the players' columns with the best hero's portrait and skills, the
  tactic line, the best creature), its hover's status line, its right presses (a skill's
  description held; the own best hero's screen and the own best creature's dialog held), Exit;
  opened from the map's Den of Thieves (ADVEVENT 142, then the window at the level of 99) and,
  once M6 hosts the Tavern's dialog, from its button (the session's `GameQuery::ThievesGuild`; the
  Tavern's dialog is M6's, so its entry is told in `sub1/QUEUE.md`'s inbox at T6b4). In parts, M7's
  order: **T6b1** the code read, **done** (design §7.41; the log's "M7 T6b1": MCL-Q309, -Q310);
  **T6b2** recorded, **done** (design §7.42; the log's "M7 T6b2": the window's states are stills,
  `h3map.py thieves`: eleven from the Den, with ties, an absent colour, the hovers and the right
  presses, and from a Tavern at levels 1 to 4; level 0, a map Tavern's, waits for M6's);
  **T6b3** drawn, **done** (taken whole by the user; design §7.43; the log's "M7 T6b3": `town::thieves`,
  the flags by the original's sort, MCL-Q309 and -Q310 (a), the held hero screen and creature
  dialog, `h3-map-view thieves`; the eleven stills exact); **T6b4** in play, **done** (taken whole
  by the user; design §7.44; the log's "M7 T6b4": the Den's box and the window hosted over the map,
  `thieves_play`, the right presses held, `town-thieves.window.txt`; the Tavern's way told in
  `sub1/QUEUE.md`'s inbox; `MCL-STUB-7` narrowed): **T6b done**.
- **T6c** the town events' boxes at their owner's turn start, **written in full 2026-12-10 at its
  start**: each fired event's message box (its text and the resources' changes, the map's timed
  events' box), its buildings' boxes (GENRLTXT 587, the hall's pictures, eight a box; the visits'
  boxes of a building just built before them) and its creatures' box (GENRLTXT 588, the
  portraits with their counts), over a hot seat's cover after the map's timed events, at a single
  game's turn start and on the first day (`TownEventFired` with its text since v126, `TownBuilt`
  with its event, the creatures' views). In parts, M7's order: **T6c1** the code read, **done**
  (design §7.45; the log's "M7 T6c1"); **T6c2** recorded, **done** (T6c1 and T6c2 taken for one
  session by the user; design §7.46; the log's "M7 T6c2": `TownSpec::events`, four sequences,
  `drawn = false` until T6c3); **T6c3** drawn, cut at its start in two by its sequences
  (taken whole by the user with a stop at the seam if it grew; stopped there): **T6c3a** the hot
  seat's three, **done** (design §7.47; the log's "M7 T6c3a"); **T6c3b** `turn-town-visit`,
  **done** (taken whole by the user with a stop at its seam, not needed; design §7.48; the log's
  "M7 T6c3b": a single game's start's boxes before its redraw, the visit's boxes of a building
  just built, `MCL-STUB-204` lifted, exact): **T6c3 done**; **T6c4** in play, cut by the agent
  at its start by game (T6c4a a single game's start, T6c4b a hot seat's cover) and taken whole by
  the user, **done** (design §7.49; the log's "M7 T6c4": the boxes from the record's events,
  `town::fired`, `Painter::played_starts`; the lane's `MCL-STUB-8` narrowed to the first day with
  the user's consent, MCL-Q311 (a): the engine lanes asked): **T6c done**.
- **T6d** M6's dialogs hosted from the town screen, those merged: the hero screen from the
  portraits (`no_dismiss`), the hero quick view at (320, 370), the creature dialog's Upgrade
  (`MCL-STUB-202`), a visit's level-ups (`MCL-STUB-201`); the stacks' right presses (the creature
  dialog held with the town) with them. **The market, the Tavern, the Shipyard and the University
  keep their notice** (the user, 2026-12-09): hosted at T7 or a later T6e once M6's T6 merges
  them. **Written in full 2026-12-14 at its start and cut by the user by phase** (T6d1 and T6d2
  taken for one session): **T6d1** the code read, **done** (design §7.50; the log's "M7 T6d1");
  **T6d2** recorded, **done** (design §7.51; the log's "M7 T6d2": `hero-screen`, `hero-right`,
  `castle-upgrade`, `dungeon-levels`, `drawn = false`); **T6d3** drawn (offered cut, taken whole
  by the user), **done** (design §7.52, §7.53; the log's "M7 T6d3": the four sequences and
  `castle-morale` exact, MCL-Q312 settled by recording); **T6d4** in play (offered cut in two by the
  session, the bars' dialogs and the visit's level-ups; taken whole by the user), **done** (design
  §7.54, §7.55; the log's "M7 T6d4": `MCL-STUB-201`, `-202` lifted, a build's visit `MCL-STUB-205`;
  the inbox's gating on another player's turn and the cancel at a kept message for its windows):
  **T6d done**; **T6 done**. T6d3 left for it (§7.53's end): play's treasury for the Upgrade's offer and its
  command through the session; the creature's steps in play's creature dialog over the town
  screen; whether an Upgrade or Dismiss disabled on another's turn stays drawn after the close as
  in the replay; the visit's level-ups from the engine's decisions (the replay takes the
  recording's offers, §7.53, provisional).

## The inbox's finished items (moved 2026-12-15, M7 T6d4)

The town screen's hero screen, its quick view, its spell book and its artifacts hosted in play
(design-m7 §7.54).

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`; **for the town screen's
  hero screen, when you host it; nothing to change now**): the hero screen's Spell Book opens the
  spell book over it (design-m6 §6.21, the kind 2): `hero::Open::with_spell_book(memory)` (the
  book's memory the session's: `book_memory()` back at the close), its `Answer::Open(Opening::Book)`
  answered by `Open::open_book(facts, (layout.book, texts), player)` with the facts of
  `h3_map_view::book::facts` over the engine's `book_spells` (`GameQuery::Book` in play, T5c2,
  which lifts `MCL-STUB-104`); the book's boxes come back as the screen's `Opening::Told`, given
  with `Open::give`. The engine's book holds a garrison hero too (GAM-SPL-002).

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c2b2, `map-client/e24-m6-t3c2b2`; **for the town
  screen's hero screen, when you host it; nothing to change now**): play's hero screen takes the
  artifacts' moves (design-m6 §6.14): `crate::hero_play::HeroScreen` reads them through the
  session (`window::Session::artifact_moves`, `artifact_held`: `Host::artifact_held`, G,
  `MCL-STUB-106`) and keeps the player's combinations there (`Session::combinations`,
  `remember`); a host of it forwards `Dialog::artifact` (the held artifact as the cursor, type 4,
  `timeline::ARTIFACT_CURSOR`), as `army_play` does. Play takes `--drawn-cursor`
  (`h3play.py run --drawn-cursor`) for a run whose frames read back must hold the cursor.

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

## Done 2026-12-09 (M7 T5d2, the last of T5)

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

## The inbox's finished or informational items (moved 2026-12-09, M7 T5d2)

Acted on (the recruitment and the Portal: T5d2; the bars, the creature and split dialogs, the
message boxes: T2 and T3; the builds: T4) or informational (`master` merged before T5d2's push).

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
