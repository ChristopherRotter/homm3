# Map client sub-lane 1 — QUEUE (E24's last task)

Tasks of `map-client-sub1` in order, then its inbox. The format, the runner/worker model and the `in progress` mark:
`docs/08-work-process.md`, "Queues and long runs". The list with every item's id, size, needs and source is the epic's
(`docs/epics/E24-map-client.md`, "The last task"): it is not repeated here. M6's queue: `../QUEUE-ARCHIVE.md`.

## Tasks

### T0 — The list refined with the user

- **Scope:** the epic's list read with the user: what he wants first (the proposal: L1 the visits, L2 the computers' turns, L3 the right
  presses), which increments are cut or joined, the `cross-lane` consents (L5, L6, L7, L9's ally; the client lane's crates in L2 and L11), and one question:
  is a road's `HORSE2x` still wanted (L11)? The first two increments cut into tasks here. Before it: each stub of L1 to L3 looked at in the code.
- **Acceptance:** the epic's list as the user has it, L1 and L2 as tasks with acceptance and sounds.
- **Depends on:** the user. **Status:** ready.

### L1 — The visits that tell nothing

- **Scope:** each class of the table below tells its find: its box with its picture and text, its gain on the resource bar and the hero's
  panel at once, its sound; the empty ones' boxes too. The two stubs beside it (`MCL-STUB-23`, `-25`). Probably two or three tasks:
  the way of telling with the safety net, then the classes in groups.
- **Question to settle first:** which milestone's recordings show each box (of the `find-…` sequences in
  `clients/map/sequences.toml`, `find-garden`, `find-shrine` and `find-witch-hut` by their names; none for the others), so that each is compared with the original and only the rest recorded anew, each with its sound.
- **Acceptance:** each class's box recorded and compared, exact twice; the bar equal to the engine's treasury after every visit, in play and over a
  server; no hidden information (another player's visit tells what it told before); the ledger's rows; a window game that visits them.
- **Depends on:** T0. **Status:** waiting.

The entry as it came (moved from the lane's inbox, 2026-12-28):

- 2026-12-28 (E22's session, the server lane, from the user's hand test of the Windows client package built from
  89ef0a8b8, a single game; **a bug of the map's play, for you; nothing changed in your paths**): in the user's words,
  "The resource bar does not update when visiting a water wheel (probably applies to other visitables too)." It applies to them too.
  **The engine's treasury is right, the map's bar stays too low**, by all that was missed and through later told gains
  (they add to what is shown), until the next turn's start or a town screen's close. Purchases read the session's view
  (`town_play::kingdom_bar`, `recruit_play`), so none is refused (read, not run).
  **Why** (class numbers the original's): `engine/visits.rs`'s `shown` has no branch for these classes. Then
  - (a) *entered* (109, 55, 39, 105): `laid_live`'s net (M5 T8, F3, R3-5) lays `Told::Levels { gain }`, and
    `timeline.rs`'s `Loop::tell_found` drops it: its branch with no box calls `self.gain(found.gain)` only inside
    `if !found.levels.is_empty()`. So `E24-design.md`'s "gives the panels what its events give at once" is not so.
  - (b) *taken from beside* (12, 29, 82, 86, 81, 93, 101's artifact): `told` gives `Told::Taken`, which holds no gain
    (the hero's skills still come, by `Gain::shown`).
  - (c) *an artifact alone* (22, 105), a skill or a spell alone, a Magic Well: `gain()` counts none, so no find at all;
    the hero's panel keeps its old skills or spell points.

  | Class | Gives | In play | The original's (`map.toml`) |
  |---|---|---|---|
  | 109 Water Wheel; 55 Mystical Garden | 500 or 1 000 gold; 5 gems or 500 gold | (a) | `visit_water_wheel`; `visit_garden` |
  | 39 Lean-to; 105 Wagon | a resource; a resource, an artifact or nothing | (a); (a) or (c) | `visit_lean_to`; `visit_wagon` |
  | 12 Campfire; 29 Flotsam | a resource and gold; wood and gold or nothing | (b) | `visit_campfire`; `visit_flotsam` |
  | 82 Sea Chest | 1 500 gold, 1 000 and an artifact, or nothing | (b) | `visit_sea_chest` |
  | 86 Survivor; 93 Spell Scroll; 101 with an artifact | an artifact | (b), only the box missing | `visit_shipwreck_survivor`; `visit_spell_scroll`; `visit_treasure_chest` |
  | 81 Scholar | a primary skill, a skill or a spell | (b), only the box missing | `visit_scholar` |
  | 22 Corpse | an artifact (backpack full: 1 000 gold) or nothing | (c); the gold (a), from beside: never told (read) | `visit_corpse` |
  | 49 Magic Well; 88 to 90 Shrines; 113 Witch Hut | spell points; a spell; a skill | (c) | `visit_magic_well`; `visit_shrine`; `visit_witch_hut` |

  **Each one's ADVEVENT box is missing too**, the empty ones' with them (`finds.rs` has `Well`, `Shrine`, `WitchHut`,
  which `visits.rs` never makes). The Windmill (112) and the piles (79) are told. Not checked: 62, 83's reward, 111.
  **Reproduced** headless without the original's files (throwaway tests, not committed; a play-level one needs them): each
  class visited in a `GameSession`, its record given to `visits::lay` (109: `ResourceGained` 500, `Levels` with 500; 12:
  400 gold and 4 wood, a bare `Taken`); `Loop` with a boxless find of 500 on 10 000: bar 10 000, after a told 100 more
  10 100; with a level-up or a box 10 500. `tests/engine.rs` pins the Wagon's `Levels` only at `visits::lay`.
  **No stub covers it** (`MCL-STUB-17`, the nearest, is lifted since M5 T9c3; `E24-archive.md` names only the Scholar's and
  the Scroll's boxes as passed over): build it or register one. **Proposed:** each class's find with its box and gain as
  the original's. As a safety net, `tell_found` gives `found.gain` without levels too, `Told::Taken` holds its gain, and
  after a visit that told nothing the bar is set from the engine's treasury. **Sounds:** none seen missing by reading:
  the visit's (`[map.sound]` `visits`) and the pickup's are played before and apart from the telling.

### L2 to L12

The epic's list. Each becomes tasks here as its turn comes, cut with the user. **Status:** waiting (T0).

## Inbox

Other lanes write to the lane's `QUEUE.md`; what belongs to the last task is moved here. Moved verbatim 2026-12-28, each with its increment:
L4: the first; L9: 2026-12-23; L2: 2026-12-22 (E31 T7e), 12-08, 12-01 and 11-25; L11: 2026-12-22 (E22: its second gap is built, MCL-Q196 (b)),
12-16 (its point (1); of (3) only 0x4AAB70 is left) and 11-27; L3: 2026-12-21; L7: 2026-12-06; L8: 2026-12-05.

- 2026-12-29 (the client lane, E29 M2 T2, `client/e29-m2-t2`; **four differences from the original, found, not read in its code; nothing
  changed in your crates**). The HD recipes (`clients/capture/shell/hd.toml`, its map `shell/maps/hd.toml`) were played on the
  original (GOG, 800 × 600) and by the shell's replay into play, `master` 23832334c and your `map-client/e24-last` 17ccd530b alike. **The same to
  the pixel:** the map, the visit's box, the hero screen, the system options, the town, the Thieves' Guild; on your branch the Kingdom Overview and
  the puzzle map too. **Not:**
  1. **Two heroes side by side:** the selected Knight on (20, 24) and Red's Ranger east of him on (21, 24), both facing right: the original
     draws the Knight's horse over the Ranger's, ours the Ranger over the Knight (777 pixels in 285, 238 to 328, 296; from the start of the game,
     with and without the path shown). Perhaps the lifted hero's order among the others (`scene.rs`, pass 5 and the slots).
  2. **The way into a battle against a monster:** at 50 ms a look the original goes dark, then fades the battle in (6 400 and 6 450 ms of the
     recipe), whole at 6 500. Ours is black at 6 350 and 6 400 and whole at 6 450: no fade in, and every animation of the battle
     100 to 150 ms early. Your recorded sequences have the fade (MCL-Q49), so it is play's, or the replay's window. Not `MCL-STUB-187`.
  3. **The cursor in a window opened by a key or a walk** (the spell book by C, the exchange screen by the second click), the mouse still: another
     arrow than the original's (38 pixels at 701, 561).
  4. **The view of the world by V** after a visit: ours leaves the last hint ("Redwood Observatory") in the hint line, the original's is empty.
  To see them: `run` on a copy of `hd-map`, `hd-meeting` and `hd-battle` without `exe`, at 800 × 600 (the runbook, "HD"), then `drawn`.
- 2026-12-28 (the client lane, the inbox sweep, `client/inbox-2026-12-28-book`, `cross-lane`; **changed in your
  crates, for your review; nothing to do but the last point**): your `MCL-STUB-96` and `MCL-STUB-108` are lifted,
  `MCL-STUB-125` for the battles shown. `page_turn` moved to `h3-view` (`h3_map_view::page_turn` still names it); a
  book's hero is its **type** in `h3_map_view::book::facts`, as the battle's, so one memory serves both
  (`battles::Battles::book`); `gain_play::Spoils` asks what a beaten hero's artifacts complete over the battle, its
  yes played after the return (`Session::spoils`). E17 M6 T5e, the captured artifacts' message, is built too. **Yours:**
  a hidden battle (Quick Combat) shows neither that question (`MCL-STUB-125`) nor Eagle Eye's and the captured
  artifacts' boxes after its window (`CLT-STUB-22`): the timeline's `Hidden` takes one window alone.
- 2026-12-23 (`map-client-sub2`, E24 M7, `map-client/e24-m7-answers`; **for the task that builds the quest log**
  (`MCL-STUB-103`, no milestone's yet)): the user's answer MCL-Q331 (b): the Quest Log of an ally's garrison
  hero's screen opens the **ally's** quests (`quest_log_open` 0x52E430 with the hero's owner, 0x4DD5BB), told by a
  query while a hero of the player's visits that town, as TWN-VEW-009 tells the hero (`cross-lane`;
  `docs/06-security.md`'s "Not shared" amended with it). It lifts `MCL-STUB-220` with `MCL-STUB-103`.
- 2026-12-22 (the ai lane, E31 T7e, AI-Q100; **for `MCL-STUB-5`, for your planning; nothing
  blocks**): the fair variant is the game's default computer player and the faithful original a
  game's option (AI-Q22, decision 3). Your stub's text and our entries of 2026-11-25 and
  2026-12-08 name `h3_game::computer::choose` and `h3_battle_ai::choose`, which are the faithful
  one's. When you lift `MCL-STUB-5`: host the computer colours with
  `h3_sim::computer::Host::new(seed, players, &seats, variant)`, `variant` the game's option or
  `Variant::default()` (fair), one for the game's life, kept in the save with each computer's
  `Memory`; `Seat::Neutral` in the same variant, so that the unowned sides (`host.rs`, `sides`)
  are played by it too (`h3_sim::computer::fight(variant, …)`: `choose_fair` or `choose`). A
  computer attacking a human (`MCL-STUB-13`) is a battle side of the same host. Auto Combat's
  sight for a human's side is your own decision and stays. A turn's cost: at most 50, 160, 200 and
  300 ms on average on S, M, L and XL, no turn past 1 s (ADR-0030 point 13).
- 2026-12-22 (E22's try of the two packages against each other, `e22-join`; **two gaps a player meets, for you, after
  M8**; the release's `README.txt` explains both meanwhile): (1) **a Host the server refuses says nothing**:
  `Told::NotHosted` ends the dialog without a box (the original's), and only the console has the reason. Met at once
  with the server as it comes: two games left unfinished from one address and the third is `TooManyGames`, for up to
  three days; also `NotLoggedIn` and a server without `[[host_rules]]`. Proposed: a box in the client's words, as
  Join's refusal has. (2) **The menu has no way back into a game begun**: `network::rows` lists it closed whether or not
  `seats.toml` holds a seat of it, while the paused words say "join it again to go on". Only `shell --window --online`
  does. Proposed: such a row open to its seat's holder, Join taking the seat by the kept token.
- 2026-12-21 (`map-client-sub2`, E24 M7 T8c, `map-client/e24-m7-t8c`; **for you, when you plan
  the adventure screen's next work**): the user's hand test of kit `m7b`, part 8 (the shell, a
  hot seat on a shipped map): a right press on the hero list's and the town list's rows shows no
  quick view, nor one on the adventure map's objects ("probably a known gap"). Not M7's; no task
  of E24 holds them today. The facts are there for heroes (`HeroInfo::quick`, protocol v146, your
  inbox's 2026-12-16 entry of E12 T32); the original's `tile_click_path` 0x40A6A8 sends a right
  press to `object_popup_text`.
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
- 2026-12-08 (the ai lane, E31 T5c, `ai/e31-t5c`; **the host for `MCL-STUB-5`, for your
  planning; nothing blocks**): the original's computer seats of a game have one host type,
  `h3_sim::computer::Host` (your crate depends on `h3-sim` already): `Host::new(seed, players,
  &[Seat::Player(colour), …])` hosts each named colour with its memory and its seat stream under
  `seed` (`Seat::Neutral` too would play the unowned battle sides by the original's battle AI, as
  the system actor), `next(&state, &rules)` gives the next `(Actor, GameCommand)` of a hosted seat
  (a battle side it owns first, then each hosted colour's `h3_game::computer::choose`: its turn,
  its open decisions in any player's turn), `None` while none has one (a human is to move); apply
  it and ask again; `restarted(seed)` for a new game, `memory(colour)` for a save (ADR-0030 point
  5: a loaded game starts it empty). `AdventureEnv::with_computers` is its user in `h3-sim`
  (`settle`: a handed Ballista turn of a human's side answered first, then `next` until a human is
  to move). The faithful player: its turns take about 10 ms on a 36 × 36 map and about 300 ms on
  an XL map with eight computers in release (debug ten times more).
- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your planning, MCL-Q87 (b) and MCL-Q39 (a)**): protocol v112: `AdventureCommand::Walk { hero, path }` beside `MoveHero` (its first step at once, the rest stepped by the server, `SystemCommand::Step`), a walk in progress the owner's decision (`Decision::Walk { hero }`, `GameEvent::WalkOpened`; `DecisionClosed` after its last step or its stop), stopped by `Answer::Stop {}` (on a pass node, a flyer over water or an object or a water walker on water, the walk goes on to the next tile the hero may stand on: ADV-MOV-013); `AdventureEvent::HeroStepped` carries `points` (the hero's points left after the step, `Some` for its owner alone; MCL-Q39 (a)). `MCL-STUB-24` can be lifted once the server streams walks (the server lane's inbox); the client keeps the destination and builds the route again after a stop (ADR-0017 point 12). Changed in your crate (`cross-lane`, the build only, no behaviour): `notice.rs` (`Notice::of` none for a walk; `closing` its `Stop`), `engine/played.rs` (`HeroStepped`'s pattern with `..`), `tests/engine.rs` (`points: None` in six literals).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning, nothing blocks**): E09 increment 8 (design note `docs/epics/E09-design.md` §147, §153) gives the map client the puzzle map as a projection (T81): the count, the uncovered pieces and, for each view tile under no covered piece, its terrain and the non-flat objects' pictures, **by its place in the view; never its map coordinates and never the Grail's mark** (decision 284, the user: the place can only be inferred), so the window draws from the projection alone; the pieces' order and rectangles per faction are the town part's (T77a). Also: a dug Hole is an added object (T82); Town Portal's destinations at Advanced and Expert come from `legal_cast_targets` (T78); the Castle Gate's targets from the listing (T79); `ObeliskVisited` and `Dug` are new events.
- 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
  clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
  human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
  with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
  so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
  siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
  (row GAM-1-8); no engine event names it: the battle's start does.
- 2026-11-27 (this lane, E24 M5 T5; **for the user to place**): MCL-Q11 (c) is settled by ear
  (the M4 hand test's part 5: each `HORSE2x` is its terrain's `HORSE0x` with more footsteps, as on a
  road). The option it asked for: a step on a road of terrain x plays `HORSE2x` (no 28: water), the
  original's set by default and for the comparisons. A small task (the sound's settings, the step's
  road read from the view's tile); not in M5's scope.
- 2026-11-25 (the ai lane, E31 T2a, `ai/e31-t2a`; **the entry point for `MCL-STUB-5`, for your
  planning**): the original's computer player is `h3_game::computer::choose(&GameState,
  &GameRuleset, PlayerId, &mut Memory, &mut Rng) -> Option<GameCommand>` (ADR-0030 point 2):
  one command a call, which the host applies as `Actor::Player(player)` and then calls again,
  for every computer colour each time the game changes (it answers that colour's open decisions
  in any player's turn; `None` outside its turn, while another player's level-up holds the game,
  and for a battle). A battle's computer side is the host's: `h3_battle_ai::choose(battle,
  rules.battle(), side, rng)` as the colour's `GameCommand::Battle`, for the side it owns while
  that side is to act (`OpenBattle::owners`, `side_to_act`). The host keeps one
  `h3_game::computer::Memory` per computer colour (a plain value: `Memory::encode` / `decode` for
  a saved game, ADR-0030 point 5) and a stream of its own per colour (never the game's; e.g.
  `Rng::for_stream(seed, StreamId::seat(index))`). A turn ends with the policy's `EndTurn`.
  `h3_sim::computer::play` is a host of every colour to read (`crates/h3-sim/src/computer.rs`).
  As of T2a a computer hero does nothing but its town's garrison moves (each hero done at once,
  `AI-STUB-2` until E31 T2i and T2j), and its decisions take `default_answer`; the commands are
  legal on every shipped map. For M4's review item 6 (how the original shows a computer's turn):
  `ai_hero_turn` 0x5261F0 selects and centres the hero when the viewer sees its tile or a
  neighbour and neither Blackout Computer nor a network game hides it (survey
  `E31-computer-player.md` §1.3 step 3).
