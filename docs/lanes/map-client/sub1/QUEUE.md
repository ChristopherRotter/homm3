# Map client sub-lane 1 — QUEUE (E24's last task)

Tasks of `map-client-sub1` in order, then its inbox. The format, the runner/worker model and the `in progress` mark:
`docs/08-work-process.md`, "Queues and long runs". The list with every item's id, size, needs and source is the epic's
(`docs/epics/E24-map-client.md`, "The last task"): it is not repeated here. M6's queue: `../QUEUE-ARCHIVE.md`.

## Tasks

**T0 is done** (2026-12-28; `docs/epics/E24-log-last.md`, "L0"): the list stands, all of it consented, the user merges.
The run of 2026-12-28 builds the increments in parallel, a branch each (`map-client/e24-last-l<n>`), joined on
`map-client/e24-last`; ids per increment there, in "The run's ids".

### Done: L1, L2, L3, L5, L7, L8, L9, L10 (2026-12-29)

One line each in the epic, their record in `docs/epics/E24-log-last.md`; their entries: `../QUEUE-ARCHIVE.md`.

### L2 to L12

The epic's list, each a branch of the run above. **Status:** in progress.

## Inbox

Other lanes write to the lane's `QUEUE.md`; what belongs to the last task is moved here. Left: 2026-12-28 (L4), the others L11's.

- 2026-12-28 (the client lane, the inbox sweep, `client/inbox-2026-12-28-book`, `cross-lane`; **changed in your
  crates, for your review; nothing to do but the last point**): your `MCL-STUB-96` and `MCL-STUB-108` are lifted,
  `MCL-STUB-125` for the battles shown. `page_turn` moved to `h3-view` (`h3_map_view::page_turn` still names it); a
  book's hero is its **type** in `h3_map_view::book::facts`, as the battle's, so one memory serves both
  (`battles::Battles::book`); `gain_play::Spoils` asks what a beaten hero's artifacts complete over the battle, its
  yes played after the return (`Session::spoils`). E17 M6 T5e, the captured artifacts' message, is built too. **Yours:**
  a hidden battle (Quick Combat) shows neither that question (`MCL-STUB-125`) nor Eagle Eye's and the captured
  artifacts' boxes after its window (`CLT-STUB-22`): the timeline's `Hidden` takes one window alone.
- 2026-12-22 (E22's try of the two packages against each other, `e22-join`; **two gaps a player meets, for you, after
  M8**; the release's `README.txt` explains both meanwhile): (1) **a Host the server refuses says nothing**:
  `Told::NotHosted` ends the dialog without a box (the original's), and only the console has the reason. Met at once
  with the server as it comes: two games left unfinished from one address and the third is `TooManyGames`, for up to
  three days; also `NotLoggedIn` and a server without `[[host_rules]]`. Proposed: a box in the client's words, as
  Join's refusal has. (2) **The menu has no way back into a game begun**: `network::rows` lists it closed whether or not
  `seats.toml` holds a seat of it, while the paused words say "join it again to go on". Only `shell --window --online`
  does. Proposed: such a row open to its seat's holder, Join taking the seat by the kept token.
- 2026-12-16 (`map-client-sub2`, E24 M7 T8's checkpoint and T8b, `map-client/e24-m7-t8b`; **two for
  you to look at, the rest informational**): the user's hand test of kit `m7a` (design-m7 §7.63).
  (1) **For you:** dragging the view's frame in the minimap feels sluggish to the user (the small
  `game-play` map; "needs investigation regardless"): measure play's drag against the original's
  minimap drag (M3's). (2) Nothing to do: the hero list's movement and mana bars are drawn; the
  original shows no numbers for them (their hover is the portrait's name and class, a right press
  the portrait's help; `docs/exe/map.toml`), so the user's numbers are the HD mod's. Informational,
  in the lane's code: the loop's own-turn clicks on the map follow `tile_click_path` 0x40A5D0
  (`timeline.rs`: an own town selected at the first click, opened at the second; a hero on a
  selected town's entrance selected; `screen_at` gone, shared with `wait_click`), and every human
  turn's start selects as `player_turn_start` does (`Kingdom::turn_selection`: the first awake hero
  that can move, else town 0); 52 drawn adventure sequences unchanged. The trait `Dialog` (play's
  hosted dialogs) has `sounds()` without a default (each dialog its model's samples; the press
  sample `h3_ui::press`, `docs/08-work-process.md` "Sounds") and a new `due()` the host's wait
  honours (a dialog with its own clock: else play wakes every 250 ms). Your M8 dialogs get both. Your `MCL-STUB-8` is lifted (play shows the game's first day's
  boxes from `GameStartEvents`, design-m7 §7.63; M8's review list's hand-over item names it). (3) **For you** (the sound ledger `docs/exe/sounds.toml`, shared
  #1719): three `missing` rows of the adventure map: `visit_and_update` 0x4AAB70 (the last track
  asked again after a visit, `music_resume`), `computer_turn_music` 0x4C6FB6 (an AITheme after a
  battle in a computer's turn) and `music_volume_tail` 0x599650 (the terrain's track started when
  the music's volume is raised from 0).
- 2026-11-27 (this lane, E24 M5 T5; **for the user to place**): MCL-Q11 (c) is settled by ear
  (the M4 hand test's part 5: each `HORSE2x` is its terrain's `HORSE0x` with more footsteps, as on a
  road). The option it asked for: a step on a road of terrain x plays `HORSE2x` (no 28: water), the
  original's set by default and for the comparisons. A small task (the sound's settings, the step's
  road read from the view's tile); not in M5's scope.
