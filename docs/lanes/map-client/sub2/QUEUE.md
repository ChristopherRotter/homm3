# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T5 done (the log's "M7 T1a1" to "M7 T5d2"; design §7.1 to §7.36; T5's entry in
`QUEUE-ARCHIVE.md`).

### E24 M7 T6 to T8 (outline; each written in full and cut with the user at its start)

- **T6** the town-only windows (the Blacksmith and the Ballista Yard, the Skeleton Transformer,
  the description boxes), the Thieves' Guild's window, the town events' boxes, M6's dialogs hosted.
- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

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

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).
