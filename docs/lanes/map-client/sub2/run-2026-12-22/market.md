# Worker "market": E24 M7 T6e3, the market's screens over the town screen

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-t6e3` (made, at `master` b500055c5).
Design §7.73 to §7.77, log "M7 T6e3", ids MCL-Q314 to Q319, MCL-STUB-209 to -211.

Taken whole: the town's Marketplace (screens 0 and 1), Freelancer's Guild (screen 4, Stronghold),
Artifact Merchants (screens 2 and 3; Tower, Dungeon, Conflux) hosted over the town screen in place
of `Notice::TownWindow`, as T6e1 and T6e2 did for the Shipyard, the University and the Tavern.

Build on:
- sub2/QUEUE.md's inbox entries of 2026-12-17, -20 and the two of 2026-12-21 (the market window's
  parameters of kind 0, which are the host's), the 2026-12-11 one (another player's turn), and
  design-m8 §8.25's table; design-m6 §6.37 to §6.40 (`h3_ui::market`, `h3_map_view::market`,
  `market_play::Market`); design-m7 §7.65 to §7.72 for how a service window is modelled
  (`town::sequence`: `Ask`, `Window`, `open_service`, `window_closed`, `Screen::window_top`), hosted
  (`town_play::Hosted`), replayed (`town_frames`) and recorded (situations, `clients/map/sequences.toml`,
  the runbook's "The town screen's sequences"); §7.50 (T6d1) for what was read of the cases already;
  `docs/epics` E09's trades survey for the engine's rules (grep `E09-trades`), `TownCommand`'s market
  opening and `Decision::Market`.
- Read in the executable: `town_screen_proc`'s cases for the Marketplace and for the faction
  buildings that are merchants or the guild, `town_marketplace_trade` 0x5E9FE0,
  `town_artifact_merchants_trade` 0x5E9D20, `town_freelancers_guild_trade` 0x5E9EA0, what each
  shows without a visiting hero (its message, its box's place and style), what the town screen
  redraws at the close (the resource bar, the visitor's bar after creatures sold, a refresh, the
  hover, the steps due), which hero counts (visitor or garrison), and another player's turn.
- Record: at least the Marketplace with a trade and a transfer page seen, the guild with a stack
  sold, the merchants bought from (the stock: write the engine's stock into the original at the
  staging as `tavern = true` does for the offers, or leave the stock's draw out with the reason) and
  sold to, and the box without a hero. Each twice with the same timeline.
- Then ours exact against them, then play: `h3play.py` games (`town-market`, `town-guild`,
  `town-merchants` or as fits), installation-gated play tests, another player's turn (its answers
  need the current player's turn: MCL-Q103 (a), controls disabled or the click nothing as the table
  reads), the window dropped by `Hosted::cancel`.

Another worker builds the Castle Gate on `map-client/e24-m7-t6e4` beside you in the same files
(`town_play.rs`, `town/sequence*.rs`, `town_frames*`): keep your additions in own modules where the
code's shape allows (for example `town_play/market.rs`, as `town_play/levels.rs`), so that only the
`match` arms meet. The M6 lane has an unmerged branch `origin/map-client/e24-m6-t6h` (a purchase's
combination question in the market): look at its diff of `h3_ui::market`/`market_play` once, do not
merge it, and avoid needless clashes with it.
