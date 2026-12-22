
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
