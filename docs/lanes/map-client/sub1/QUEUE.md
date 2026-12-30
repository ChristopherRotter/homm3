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

Other lanes write to the lane's `QUEUE.md`; what belongs to the last task is moved here.

- 2026-12-30 (E24's soak, L7; **three small ones left open, none stops a game or costs the player anything**; how to repeat one: the soak's entry in
  `clients/capture/README.md`):
  - **A lost battle leaves the monsters' old size word** on the map (the mouse-over's "a pack of") until the viewer's next walk or turn (Last Chance
    Allies, `--humans 2 --duration 0`, seed 7024, day 5, the Pegasi at (7, 20, 0)). `MonsterChanged` comes with the battle's end, and `window.rs` reads
    the record's own-turn facts (`Painter::loose`) only after a walk or a town: after "the battle's result laid out" it should read them too
    (`town_revealed`), once it is looked at what the map's return dissolves.
  - **Space at an own mine** (its army dialog): the window lays the open decision a second time over the map while the first asks for its dialog
    (`opened::over`; `Replay::settled` is true there), and the second's answer is refused `NoDecision` unseen. A line in play's report, nothing on the
    screen (Judgement Day, `--humans 2 --duration 0`, seed 7005, day 4).
  - **The visitor chosen again at a town screen's close** (`Loop::dialog_gone`, `hero_select` in `town_screen_open`): found by the tile the map kept of him
    at his last choice, so one who walked in from elsewhere is not chosen again (his facing where he had set out from the town is mended). What the
    choice shows there in the original, against `game-town`'s recordings, is not looked at.
- 2026-12-29 (the last task's integrator; **small, for whoever takes the next step here**): (1) **every record on `e09-travel-36.h3m` is refused by the record
  viewer** (`travel-grail-lost`'s two; L12's review, R-l12-6), since 6 December: the map holds a Grail, which the import takes as the setup's and
  `h3_map_view::engine::kept` still counts as an object. The record player's on a map's file alone. (2) The status bar keeps the hint of the object under
  the pointer below the game's first box; the original's is empty (`opt-restart`'s `map`, the client lane's inbox, 2026-12-29).
- 2026-12-28 (the client lane, the inbox sweep, `client/inbox-2026-12-28-book`, `cross-lane`; **changed in your
  crates, for your review; nothing to do but the last point**): your `MCL-STUB-96` and `MCL-STUB-108` are lifted,
  `MCL-STUB-125` for the battles shown. `page_turn` moved to `h3-view` (`h3_map_view::page_turn` still names it); a
  book's hero is its **type** in `h3_map_view::book::facts`, as the battle's, so one memory serves both
  (`battles::Battles::book`); `gain_play::Spoils` asks what a beaten hero's artifacts complete over the battle, its
  yes played after the return (`Session::spoils`). E17 M6 T5e, the captured artifacts' message, is built too. **Yours:**
  a hidden battle (Quick Combat) shows neither that question (`MCL-STUB-125`) nor Eagle Eye's and the captured
  artifacts' boxes after its window (`CLT-STUB-22`): the timeline's `Hidden` takes one window alone.
- 2026-12-22 (E22's try of the two packages against each other, `e22-join`; **a gap a player meets, for you, after
  M8**; the release's `README.txt` explains both meanwhile): (1) done (E24 L11: every refusal said in a box).
  (2) **The menu has no way back into a game begun**: `network::rows` lists it closed whether or not `seats.toml` holds a seat of it, while the paused words say "join it again to go on". Only `shell --window --online`
  does. Proposed: such a row open to its seat's holder, Join taking the seat by the kept token.
- 2026-12-16 (`map-client-sub2`, E24 M7 T8's checkpoint and T8b, `map-client/e24-m7-t8b`; **informational**): the user's hand test of kit `m7a` (design-m7 §7.63).
  (1) done (E24 L11: the minimap's drag, design-last §9.117). (2) Nothing to do: the hero list's movement and mana bars are drawn; the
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
  boxes from `GameStartEvents`, design-m7 §7.63; M8's review list's hand-over item names it). (3) done: the ledger's three
  rows are built. All of it done, kept for its notes on the loop alone.
