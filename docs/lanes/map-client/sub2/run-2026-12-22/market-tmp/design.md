
### 7.73 The market's windows over the town screen read (M7 T6e3, 2026-12-22)

T6e3 taken whole (the user's cut of T6e, 2026-12-21; this run's worker "market"): M6's market window
(design-m6 §6.37 to §6.40: `h3_ui::market`, `h3_map_view::market`, `market_play::Market`) over the
town screen. Read: `town_screen_proc`'s cases 14 (0x5D3869, named `town_marketplace_click`), 17
(0x5D3CDC, `town_artifact_merchants_click`) and 21's Stronghold (0x5D3B0A,
`town_freelancers_guild_click`) to their shared end, `town_marketplace_trade` 0x5E9FE0,
`town_artifact_merchants_trade` 0x5E9D20 and `town_freelancers_guild_trade` 0x5E9EA0 whole,
`market_window_run`'s opening and end again; the rules are E09's survey (`E09-trades.md` §2).

- **The Marketplace (14,** every faction's): a left press for a human current player who owns the town
  (0x5D387F, 0x5D3896; else nothing, no message), the window on screen 0 with the town's visitor, or
  without a hero.
- **The Artifact Merchants (17** of the Tower, the Dungeon and the Conflux) on screen 2 and **the
  Freelancer's Guild (21** of the Stronghold) on screen 4: no owner and no turn test. Without a
  visitor (the town's +0x10) **GENRLTXT 274 with BLDGSPEC's name of the building** by `message_box`
  style 1 at (−1, −1), no picture (0x5E9D2E, 0x5E9EAF: the Blacksmith's box, §7.37), no window. Every
  other faction's 17 and 21 as before (§7.37; the Conflux's University §7.65).
- **Which hero counts:** the visitor alone, in all three; neither the garrison hero nor the bar
  selected (+0x12C, a stack or a portrait) is read (unlike the University's and the Transformer's).
- **The end** all three share (0x5D38A1, 0x5D3B0F, 0x5D3D67 to 0x5D3DEB), whatever the entry showed, the
  refusal's box too: `resource_bar_redraw` (1, 1), then the click's end as `town_garrison_click`'s
  (both bars' selected places −2, **the split mode +0x1C4 off**, both bars drawn again from their
  heroes' armies, the selection and the target cleared, Split disabled), then the switch's end
  0x5D4217: **no `town_screen_refresh`** (no counters' step), no hover of its own.
- **The window** at (100, 3), kind 0, the arrow cursor set and shown once, as it opens
  (`market_window_run` 0x5EA185: drawn at the mouse at once), no clock (the town's frame deadline kept). Its buttons at a town
  (E09 survey §2.2): screens 0's and 1's to the merchants only for factions 2 and 5 (0x5EAAE1,
  0x5EB2D3: **a Conflux's never**, **MCL-Q314**), 0's to the guild for 6, 2's, 3's and 4's always.
- **Another player's turn** (design-m8 §8.25's rows): the Marketplace's click nothing; the guild and
  the merchants open in the original, their trades the current player's: ours the guild's window
  read-only (MCL-Q103 (a)), the merchants' click nothing (**MCL-STUB-209**, **MCL-Q315**: their stock
  is told only inside the engine's decision).
- **An ally's visitor at an own town** is served in the original and by the engine never (E10
  decision 24): ours shows the refusal's box, never a dead click (*provisional*); at an ally's town
  the viewer's visitor opens the merchants and the guild (`TownCommand::Market`: E10 T3c2).
- **Sounds:** the press sample (`button.wav`) of the window's Trade, Max, its screens' buttons, the
  backpack's arrows and OK, and of the boxes' OK (the ledger's `button_press` row, `h3_ui::press`
  through `h3_map_view::market::Open::sounds` and the town screen's own box); no other site
  (`exe.py sounds`: none in the three cases, the three entries nor the window's functions).

### 7.74 The market's windows over the town screen recorded (M7 T6e3, 2026-12-22)

Four situations (`dungeon-market`: a Dungeon with the Marketplace and the Artifact Merchants, Red's
Knight on its entrance with two stacks, wearing the Helm of the Alabaster Unicorn;
`dungeon-market-none`: the same with no hero and a garrison stack; `stronghold-market`: a
Stronghold with the Marketplace and the Freelancer's Guild, the visitor with three stacks;
`conflux-market`; Red's treasury Normal's start, every army the map's) and six sequences, each
recorded twice `ok`. The harness writes the engine's seven of the merchants into the original's
game at the staging (a sequence's `merchants = true`: `town_merchants_stock`, ours' `market --town`'s
`stock` line into game +0x1F664: the new game draws its own); the window's items are kept with the
services' labels, the shown ones alone (its hidden frames' states are M6's `market` recordings').

- **`market-trade`** (`dungeon-market`): the Marketplace's click at 400 (`top market`, box (100, 3),
  601 × 593; **the arrow cursor drawn at the mouse at once**; no item entered: the status line empty
  until the mouse moves), wood picked at 600, gold at 700, Max, Trade at 900 (20 wood for 500 gold: one
  Marketplace), the transfer's hint and page at 1 100 (**a new screen's status line empty until the
  mouse moves**, no cursor set), 20 ore to Blue, screen 0 again, OK's click at 1 700: `top town`, the
  resource bar's 20 500 gold at once, the hover where the click was (GENRLTXT 508), the overdue
  step at once (`due 1850`), **no counters' step more** (no refresh).
- **`guild-sale`** (`stronghold-market`): the guild's click at 400, a slot's right press at 600 (`top
  creature`, the map's creature dialog at (119, 20), the cursor hidden to the release), the first
  stack sold whole for gold, four of the third for wood, screen 0 and back by its button 20, Escape's
  release at 1 950: `top town`, the visitor's bar after the sales and the resource bar at once, no
  hover.
- **`merchants`** (`dungeon-market`): the visitor's stack selected, the merchants' click at 500
  (screen 2), an artifact bought for gold, an entry's box held (`top message`, the cursor hidden),
  screen 3, the Helm sold, the Catapult's GENRLTXT 22 (`top message`, the default cursor), OK's
  click at 1 900: the selection cleared, the bar.
- **`merchants-none`** (`dungeon-market-none`), **`guild-none`** (`stronghold-all`): GENRLTXT 274's box
  at (240, 204), 320 × 192; Enter's release: the selected garrison stack's frame gone, Split
  disabled, no hover (the status line the click's).
- **`conflux-merchants`** (`conflux-market`): screen 2, then screens 0 and 1 without the button to the
  merchants (MCL-Q314), OK.
- **Sounds:** as §7.73 (the captures keep the volume 0).

### 7.75 The market's windows over the town screen drawn and hosted (M7 T6e3, 2026-12-22)

All six exact, their digests in `timelines/drawn.txt`; the other drawn town sequences exact and the
same. `town_play::Hosted` hosts the window in place of `Notice::TownWindow` (`MCL-STUB-7` narrowed).

- **The model** (`town::sequence::market`, its own module): a left click on the three buildings asks
  `Ask::Market(screen)` (`market_at`), shows the refusal's box (`market_refusal`) or does nothing
  (`market_nothing`), as §7.73; the host's `Window::Market` (top `market`) with the town's procedure
  held and its deadline kept (`open_market`: `open_service` and the arrow cursor at the mouse);
  what shows over it the host's (`Screen::window_top`: `creature`, `message`). Its close
  (`market_closed`): the town again, the click's end, the facts after a trade, the hover after a
  click, the steps due; the refusal's box's close the click's end alone (`Screen::refusal`).
- **The window** (M6's, additive): `h3_map_view::market::open_at` opens the engine's decision on
  the screen the building opens with the original's buttons of the town's faction
  (`town_buttons`); `waiting` and `open_waiting` lay the guild's out from the view on another
  player's turn (the lots by the engine's own `MarketParams` at the viewer's count of
  Marketplaces; checked against the engine's decision field by field), read-only by
  `h3_ui::market::Open::wait` (Trade disabled on every screen); `Open::pointed` (the mouse at the
  opening, no hover); after a screen's button no hover until the mouse moves (the map's too now).
  `market_play::Market::open_on` with `Place` (`Map`, `Town`, `Waiting`), `top`, `hides_cursor` (a
  held box hides it, the map's window's too now), `sent`.
- **The hosts:** play's `town_play::market` (own module) sends `TownCommand::Market` through the
  session, lays the window out, gives it every input (the mouse kept for the press after the close),
  and at its close after a trade gives the facts after it from the view (both bars, the resource
  bar in the same pass); a late town screen's answer waits for the close (`poll_screen`). The replay
  (`town_frames::market`) the same on its engine game, lent to the window as a `Session` (`Lent`);
  after a sale of the visitor's army the next kept part's facts, with `--engine` play's.
- **On another player's turn:** §7.73's; a kept message drops the window (`Hosted::cancel`).
- **Sounds:** as §7.73, taken by `Hosted::hear` and at the close.

### 7.76 The market's windows in play (M7 T6e3, 2026-12-22)

- **The play games** (release build): PLAYGAMES
- **Tests:** play's `town::market` (installation-gated, each on a game of its own): the
  Marketplace's trade and transfer, the merchants' purchase and sale through its button, the mouse
  after the close; the guild's sale and its held dialog; the refusal's box and the Marketplace
  without a hero; on another player's turn the guild read-only with nothing sent, the
  Marketplace's and the merchants' clicks nothing. The model's `market::tests` (each building's
  screen, an ally's town and visitor, another's turn, the refusal with a stack or a portrait
  selected, the close with Split's mode on, by a click and by a key);
  `tests/market.rs`'s `on_another_players_turn_a_guild_s_window_is_the_engine_s_own_read_only` and
  `a_town_s_window_opens_on_the_screen_asked_with_its_faction_s_buttons`; `h3_ui::market`'s
  `a_waiting_window_s_trade_stays_disabled_on_every_screen`; the harness's
  `test_the_merchants_stock_written_is_the_engine_s`.
- **Not recorded:** an ally's town and an ally's visitor (no two humans on one team under Wine), another
  player's turn (TRAPS: Wine's DirectPlay), a town's window at two or more Marketplaces (the rates the
  engine's, E09 T54), a purchase that completes a combination (M6's T6h), the turn's time
  expiring with the window open.

### 7.77 What T6e3 leaves (M7 T6e3, 2026-12-22)

- **MCL-Q314** (a Conflux's Marketplace without its merchants' button: the original's built) and
  **MCL-Q315** with **MCL-STUB-209** (the merchants on another player's turn: the stock is in no view).
- *Provisional:* an ally's visitor at an own town shows the refusal's box (the engine serves none);
  with `quirk.town.visitor_only_trades` off (strict-fixed) the garrison hero trades by the engine's
  rule once the Marketplace's window is open, while the merchants' and the guild's clicks still show
  the original's box (as the Blacksmith's).
- The town screen's last notice is the Castle Gate's (T6e4).
