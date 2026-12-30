# E24 log, M8: done tasks in full

The full record of E24 M8's tasks (live play against the server; the lane's own, beside
[`E24-log.md`](E24-log.md), which keeps M1 to M5 and M5's follow-ups). **Not start-of-session
reading:** the epic file's M8 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M8 T0 — M8 refined with the user (2026-12-05)

Read first (the queue's entry): the server lane's state (E16 M0 to M7 closed; the whole-game
wire: `Games` with its map offers and games, `CreateMapGame`, `GameJoin`, the clock, spectators,
leaving seats; no computer players on the map), the client lane's (E27 done, E28 not refined:
`CLT-STUB-6` waits for it), `h3-battle-client`'s live play (`net`, `connect`, `online`: E17 M5's
pattern, a headless client first, then the window's), and `h3_map_client::hot_seat`'s reads of
the engine's whole state in-process (the decision views under `SRV-STUB-5`, a hero's facts under
`MCL-STUB-100`, `waiting_for`, the host's duties).

**The user's answers**, in the order asked:

1. **The session's plan:** T0 first, then MCL-Q97 (b) built as M5's follow-up in its own pull
   request (the user's directive at the session's start: another human's moves shown at a hot
   seat's hand-over, always; the original's slip not kept).
2. **MCL-Q97's design** (as proposed): after the viewer's cover, its box and the wait (never
   before, so the next player's map does not show early), the view starts where this player left
   it, the other humans' walks in its sight play in order as a computer's turn (Enemy speed, the
   other-turn panel with the mover's crest), then the turn's own start (timed events, the week's
   box, the hero centred) and only then the turn's clock; in play for every profile, the recorded
   sequence `seat-walk-in-sight` (the viewer of recordings) keeps the original's.
3. **The entry** (asked: a command line now and the shell's entry E28's; a plain lobby of M8's;
   E28 refined first): the user asked for a quick survey of the original's TCP/IP option and
   dialogs as a stopgap. The survey (design §8.1): stage 2, Search and Join fit the server's
   lobby; Host's network scenario screen fits badly while the server offers fixed maps. **The
   user:** the scenario screen re-applied from the single and hot-seat one; the scenarios' source
   the game's host, its map (a file or a random map by its local configuration, E14's or E30's
   generator) transferred to the server at the start, saved there and distributed: the only way
   custom scenarios play through a server.
4. **The map's pictures:** from the server first (asked against the player's own file found by
   the offer's identity): T2's ADR before play over the wire.
5. **The wire's gaps:** this lane, in `cross-lane` pull requests (asked against the server lane's
   inbox and a deferral).
6. **The exit:** as proposed (Judgement Day by two clients on one local server to day 8,
   headless and by hand; accounts and ranked play E28's).
7. **The task cut:** as proposed (T1 the seam, T2 the map and its pictures, T3 the gaps, T4 the
   headless client, T5 the window's live play, T6 the battles, T7 the entry, T8 drops, leaving and
   the end, T9 the closure), each task's cut confirmed at its start.

**Written:** the epic's M8 section; the design's §8.1 (`E24-design-m8.md`); the queue's T1 and
T2 in full; notes in the server, adventure and client lanes' inboxes; MCL-Q97's answer changed to
(b) in `QUESTIONS-ANSWERED.md`; the README's E24 row (a `shared/` pull request).

### M8 T1a and T2a — the session's reads listed, the ADR draft accepted (2026-12-05)

The user's cut at the start (asked: T1a and T2 now, both docs; T1 whole; T2 alone): **T1 in
two**, T1a (the inventory) with T2's draft in one docs pull request, T1b (the seam in code) next.

- **T1a** (design §8.2): every read of the engine's whole state or of the session's own in
  `hot_seat.rs` and play's callers, by method, sorted into a host's duty (H), a seat's read the
  wire has (W), one it lacks (G) and a hot seat's own (S). The G reads: `SRV-STUB-5` (the
  decision views), `MCL-STUB-100` (a hero's facts), `SRV-STUB-9` (a battle's end view) and Auto
  Combat (**MCL-Q98**, new: (b) the server plays it all-seeing, recommended; blocks T6). Found on
  the way: the views' picks are seeded from the game's seed, which no client of a server may know
  (ADR-0018 point 8): a seed of the client's own in T4 (*provisional*); the server's unowned
  sides take its offer's `computer` (fair by default) where play's host takes the original's
  all-seeing AI. The seam's shape for T1b (*provisional*): `Local` behind a trait, `HotSeat`'s
  methods kept.
- **T2a** (the draft `adr-drafts/0020-amendment-map-from-host.md`): six points (the host's map or
  the server's offer, never ranked; the upload untrusted and refused whole; the map stored by
  hash with its game; the pictures over the wire as discovered, kept by the protocol's session
  beside the game, never in the engine's state; the view built from the messages, the hot seat's
  too, the captures keeping their files; who knows what of the map). **The user accepted it**,
  its three questions answered: (1) the stored map's reach in the user's own words, "a custom map
  is saved server-side and served on request, a shipped map is resolved by the client from its
  local install" (the timing, after the game's end with its replay, the agent's reading,
  *provisional*; a committed table of the shipped maps' hashes tells them apart); (2) the
  rulesets for hosts' maps named by the server's configuration; (3) a random map uploaded as the
  file its host's generator wrote.

**Written:** design §8.2; MCL-Q98; the draft; the queue's T1b, T2b and T2c; notes in the server
and adventure lanes' inboxes.

### M8 T1b — the session's seam in code, no behaviour changed (2026-12-06)

The user kept T1b whole at its start (asked: T1b1 with the ADR's `shared/` pull request, T1b
whole, T1b1 alone, the ADR and T2b's first part). One pull request in this lane's crate.

- **The host** (`h3_map_client::host`, design §8.2's "The seam as built"): the trait `Host` (W
  `play` numbered by the seat or the host, `query`, `targets`, `manifest`; H `settle`, `elapse`,
  `deadline`; G `decision`, `facts`, `auto`) whose output is `Told` (a decoded frame by player,
  or a human's view after its battle's end, `SRV-STUB-9`); `Local`, the in-process host: the
  session, its numbers, the battle AI's stream, the map's reference, each player's colour, human
  and legal commands as its frames told them; `duels`, `sides`, `computers`, Auto Combat's
  choices and `tried` moved there unchanged; its S methods `answer_default`, `drawn`,
  `restarted`, `saved`, `replay`. `clock`, `TURN_MINUTES`, `UNLIMITED` moved there, re-exported
  by `hot_seat`.
- **The seats' side** (`HotSeat`, its methods as before): the host called through `Host` alone
  (the S reads through `Local`'s own); `turn`, `held` and `held_over` read from the seats' views
  (a seat's own `acting`, a level-up its open `decision`); the battle held from the battle's
  frames (`Opening`: a `BattleStarted`'s messages held until the battle's `Snapshot` for the
  seat's side follows; a second human's side joining by the battle's heroes and tile; `open`
  until a `BattleEnded` for one of its humans); Auto Combat's question state kept with the
  battle; a seat's record written from its header and its frames.
- **Checked:** while built, a cross-check after every call compared the frame-read turn,
  level-up, each seat's `acting` and the battle held (its humans by side, open) with the
  engine's (`waiting_for`, `is_acting`, `battle`, `owners`): none differed over the crate's
  tests (Judgement Day's scripted game to day 8 among them, its hash as pinned) and the window
  game (`judgement-day.window.txt` under Xvfb, its replay's hash as kept); removed before the
  commit. The tests now also compare each seat's record with the session's to the byte. `drawn`
  the same; `check.sh` with the originals and the scoped verify as before.
- **Sub-lanes:** a note in each one's inbox (the host's new module; a new engine read of a screen
  goes into `Host` with its stub; merge `master` before a push).

### M8 T2b1 — the picture layer out of `h3_map` (2026-12-06)

The user cut T2b at its start: the ADR's `shared/` pull request, T2b1 (the layer) and T2b2 (the
wire) this session, T2b3 (the view) next; both builds `cross-lane` with the user's consent
(asked: the ADR alone, the ADR and the layer, the ADR, the layer and the wire). The ADR's
pull request: `shared/e24-m8-map-from-host` (#1474), ADR-0020 point 8 and ADR-0018 points 8, 11,
12 amended as the draft says, the draft's status line pointing to it.

- **`h3_map::pictures`** (the adventure lane's crate, *provisional* in shape): `pictures(&RawMap)
  -> Result<Pictures, PicturesError>`, what a map file fixes that a client draws or names and
  the import keeps none of. `Pictures`: `size`, `levels`, `tiles` (the file's 7-byte records as
  `model::Tile`, in tile order), `templates` (`TemplatePicture`: the DEF's name as printable
  ASCII, both masks as stored, class, subclass, priority: what `h3_map_view::art::TemplateArt`
  holds), `objects` (`ObjectPicture`: anchor and template, **the static layer's objects in the
  import's order**, so `MapSetup::objects[i]` is `objects[i]`: the heroes, placeholders and boats
  left out, as the import places them apart), `hero_names` (the names the map gives hero types,
  as `MapArt::hero_names` takes them: a hero object's first, else a disposed hero's; kept as
  bytes). Refusals: `Tiles` (a hand-built map only: the reader's always fill the levels),
  `Name` (a DEF name empty or not printable ASCII: `MapArt::from_raw`'s), `Template`.
- **Kept in step with the import:** `import::in_static_layer(class)` is the one predicate the
  static layer's loop and the layer use (the loop's two skips folded into it, its behaviour
  unchanged). A class a later import moves out of the static objects (the town lane's T77b: the
  Grail, class 36) goes there, or the layer's objects stop pairing: the tests catch it.
- **Not in the layer:** a hero's picture (its class's, the clients' tables), a boat's (its kind,
  already the engine's), the objects added in play (their types), a random object's drawn
  picture (the type it became is the wire's; the client's tables draw it, as today), the towns'
  names (already the wire's `Town::name`). Which parts a viewer is told, and when (the fog, the
  events' and other invisible objects' templates never), is T2b2's.
- **Tests** (`h3-map`'s `tests/pictures.rs`): the layer of a map with every left-out class; the
  hero types' names (first object, a disposed hero's, the empty ones skipped); each refusal and
  its text; every committed fixture map's layer paired with its static layer (count, order,
  anchors); the same on the play tests' laid-out maps (property, 64 cases) and no panic on
  arbitrary raw maps (property). The original data: `original_data`'s check pairs every shipped
  map's layer with its static layer and notes the most templates on one map.

### M8 T2b2 — the pictures over the wire (2026-12-06)

Stacked on T2b1 (`map-client/e24-m8-t2b2`), `cross-lane` with the user's consent (the server
lane's `h3-protocol` and `h3-server`, one test literal of the client lane's `h3-view`, the
adventure lane's `h3_map::pictures`): the accepted draft's point 4, ADR-0018 point 8 as amended.

- **The wire** (protocol **v113**, *provisional*): `wire::game::Pictures` in `Adventure::pictures`
  (all the viewer was told) and `AdventureReveal::pictures` (what it is told now): `palette` and
  `tiles` (the shown tiles' pictures, `TilePicture` the file's 7-byte record, in tile order, each
  its place in the palette from 1, the trailing untold left out; in a reveal those of the tiles
  newly shown, in the areas' order), `templates` (`TemplatePicture`, numbered by the viewer's
  count, a reveal's on after its earlier ones), `objects` (`ObjectPicture`, on the wire the array
  `[x, y, level, object_type, template]`: a typed object's picture with its type, drawn while the
  view holds that object; scenery's without, drawn once told), in place order.
- **The fold** (`wire::game::fold`): a tile newly shown takes the reveal's next picture, one hidden
  again (a Cover of Darkness's hide) loses its own; the templates appended, the objects put in
  their places; the pictures packed again as a snapshot packs them (`pack_pictures`), so a view
  folded from its snapshot equals every fresh snapshot after.
- **The session** (`session::game::pictures`): the host gives `MapPictures` (the tiles, the
  templates, each static object's template, none for an event's or the Grail's) by
  `GameSession::pictured` before it tells anything (`new`, then `reopened` for a restart;
  in-process `prepare`, `pictured`, `launch`, or `restored`: these became public). Per viewer it
  keeps what it told (`Told`: the shown tiles, its template numbers, the static objects told).
  A typed static object is told when its view shows it (found by type, anchor and masks), scenery
  when a tile it covers is `Seen` (the engine's rule for objects, ADV-FOG-004, from the views it
  sends: no sight rule of its own) or its anchor is (a third of the shipped maps' scenery has no
  masks: kelp, deltas, craters; the anchor a provisional choice). Told objects and templates stay
  told: a fresh snapshot lists all, a spectator's copy of a player's view shows the player's
  (`show`). The objects sorted through `h3_kernel::order` (each one's index the tie-breaker). An object added in play and a random object's drawn picture stay the clients' tables'.
- **The server:** an offer reads its map's pictures at load (`whole::map_pictures`, an event's and
  the Grail's untold: `h3_map::pictures::TemplatePicture::shown`, added to T2b1's layer); its
  games get them at creation and at a restart's reopen (`GameRestoreError::Pictures` if they do
  not fit); `h3-server record`'s games too.
- **Not yet:** the map's names of hero types (`MCL-STUB-27`); the view built from the frames
  (T2b3); `docs/06-security.md`'s line on pictures (a shared doc: T2c's `shared/` pull request).
- **Sizes** (E16 M5 T7a1's measurement, `tests/game_bounds.rs`, the eight XL fixtures 28 days at
  random with their pictures): the largest snapshot **569 KB** (was 431 KB): 134 KB of pictures
  (the shown tiles' 89 KB, 2 322 objects' 38 KB, 52 templates' 6 KB); its bound raised from
  512 KiB to **640 KiB** (*provisional*, the server lane's to size with part 2); a reveal at most
  the snapshot it brings (526 KB at most), records within 2 MiB (2.10 MB at most), other frames
  10 KB. As named fields the objects took 158 KB there (68 bytes each), hence the array. A whole
  shipped two-level XL map's pictures (scratch, not kept): Myth and Legend 379 KB (tiles 153 KB,
  1 615 pictures; 6 879 objects 131 KB; 548 templates 68 KB), The Mandate of Heaven 388 KB (tiles
  172 KB; 4 466 objects 85 KB; 841 templates 104 KB), War of the Mighty 344 KB.
- **For the review list:** the tiles' indices as JSON numbers (a fixed-width base-64 string would
  halve their 138 to 172 KB on a shipped XL map); the objects as arrays; scenery told from its
  anchor's tile too; the spectator shown the player's pictures without telling new ones; the
  snapshot bound 640 KiB.
- **Tests:** `tests/game_pictures.rs`: six golden replays (the duel's scenery, the sea's, the
  towns', the Grail's, a Cover of Darkness's, a `strict-fixed` game's fringe without objects)
  through a pictured session with 24 KiB records: about 300 fresh snapshots each equal to its player's folded view's pictures; every picture the map's own
  (a shown tile's record, a template at its anchor, never an event's or the Grail's, each map
  template told at most once, every told one used, the objects in place); the refusals and their
  texts; a view without pictures; a late spectator shown each player's pictures as told. The wire
  form pinned (`tests/wire.rs`). `tests/game_bounds.rs` with pictures, its reveal measured against
  the view folded to. `h3-server`'s rejoin test strips the pictures before comparing with
  `observe` and checks they are there.

### M8 T2b3a — the hot seat pictured, a view's art from its pictures (2026-12-06)

The user cut T2b3 at its start (design §8.3): T2b3a now, T2b3b (the view built on the told art,
cut again at its start), T2b3c (the texts and names still read from the file). MCL-Q99 asked and
answered (a) in the same cut: the wire's objects in the map's order among those told, T2b3b's.
`cross-lane` with the user's consent (the server lane's `h3-protocol` and `h3-server`).

- **The protocol** (no wire change, no version bump): `GameSession::pictured` takes
  `Arc<MapPictures>` (was `&'r MapPictures`); the server's offers hold theirs in an `Arc`, each
  game a share; `Adventure::tile_pictures` reads a view's packed tile pictures, tile by tile
  (none for a hidden tile), checked in `tests/game_pictures.rs` against the map's on six golden
  replays.
- **The conversion** from a map's file to `MapPictures` copied into `h3_map_client::host`
  (`map_pictures`), the server's and the protocol tests' kept; each copy marked a refactoring
  target (the user: not in E24; `h3-protocol` is pure and reads no `h3-map`, so moving it there
  needs an `arch.toml` change).
- **The hot seat** (`Local::start`): its session pictured as a server's is (`prepare`,
  `pictured`, `launch`; `restored` for a load); a seat's view after its battle's end keeps its
  told pictures (`Told::Ended`).
- **`h3_map_view::art::told::ToldArt`** (*provisional*, design §8.3): a view's art from its
  pictures; nothing draws from it yet (T2b3b).
- **Tests:** `ToldArt`'s reading and refusals (`art/told/tests.rs`); `told_as_the_file` checks
  each seat's told art against its map file's (the told tiles the file's, the hidden ones
  untold, each told object one of the file's at its anchor with that template, never an event's
  or the Grail's, every told template used) in five hot seat tests (two humans, a loaded game, a
  walk, a battle won, two humans' battle) and on Judgement Day's scripted game (day 8, with the
  installation); `views_are_the_engine_s` compares the views without their pictures.

### M8 T2b3b1 — the wire's objects in the map's order (2026-12-06)

T2b3b cut by the user at its start (2026-12-06): **T2b3b1** the wire's order (MCL-Q99 (a)),
**T2b3b2** the live part on the told objects (cut again at its start). `cross-lane` with the
user's consent (the server lane's `h3-protocol`; its inbox told).

- **The wire** (protocol **v115**, *provisional*): `Pictures::objects` in the map's order among
  those told (was their anchors' order, `ObjectPicture::place`, gone); a reveal's new
  `Pictures::places`, each new object's place among all the viewer was told once it was told
  these (from 0, ascending); empty in a view. Relative only: never an object's index in the map
  (`docs/06-security.md`; the server lane's trap).
- **The session** (`session::game::pictures`): a snapshot (and a spectator's copy, `show`) lists
  the told objects by index; a reveal numbers its new templates in the map's order of their
  objects (was their anchors'), and `ranks` counts the told objects below each new one in one
  sweep over the told bits.
- **The fold** (`Pictures::add`): each new object inserted at its place; one without a place or
  with one past those held goes after them (a server's frame is trusted; no refusal).
- **`ToldArt`**: its objects in the map's order now (no code change: it reads the folded view's
  order).
- **Tests:** `tests/game_pictures.rs` checks every snapshot's and folded view's objects as a
  subsequence of the file's objects in order (each at its anchor with its template), a view's
  `places` empty, each reveal's as many as its objects and ascending; over the six golden replays
  154 objects went before one already held (321 fresh snapshots equal to their folded views).
  `tests/wire.rs` pins `places`. The hot seat's `told_as_the_file` (five hot seat tests and
  Judgement Day's scripted game, day 8) checks the seats' told objects in the file's order.
- **For the review list:** a reveal's places as final positions (a client inserts in order); the
  template numbers in the objects' map order.

### M8 T2b3b2 — play's view on its told objects (2026-12-07)

Kept whole by the user at its start (2026-12-07; the cut offered: the rule, the re-index, the
file out). On `map-client/e24-m8-t2b3b2`, this lane's paths only (no `cross-lane`). The design:
`E24-design-m8.md` §8.4.

- **`h3_map_view`:** `MapArt::order` and `in_order` (the draw lists and `objects::flag_owner`'s
  last object walk it); `ToldArt::reveal`, `view`, `find` and the typed objects' index
  (`ArtError::Told`); `engine::Loaded::file` (`MapFile`; none in play), `engine::live` without
  the file (the manifest checked against the rules with the record's map), `live_on_file` for the
  test tooling, `engine::Art` (`File`, `Told`) taken by `start` and `played`; `start` split into
  `file_shown` and `told_shown` over one tail (`drawn_as`); `sighted_told` and `told_covers`;
  `Played::told` (the art by the record's end); `engine::teams` (the view's players' teams, in
  the panels' kingdom window and the mouse-over's facts, a record on its file too);
  `Live::at_start(None, …)`; `Facts::tell`, `Hover::graft`, `Sound::retile` and `tiles`,
  `timeline::Grown`, `Start::tell`, `Loop::tell`, `Replay::tell`.
- **`h3_map_client`:** `paint::for_live`, `live_turns`, `live_walks`, `live_reply` take no map
  path (`told_record`: the record and the art its first snapshot told); `played_of` takes an
  `engine::Art`; `Drawing` and `Bodies` (`Indexed` a record's file, `Placed` the hot seat's
  host's file by a told object's anchor and template, `MCL-STUB-28`); `Painter::of_told`, `on`,
  `tell`, `grown`, `hover_of`, `sound_of`, `lists`, `at_0`; the finds' monster attack from the
  art; `render::apply_live`'s town check on a file's start only; the host keeps its map file
  (`Local::raw`, `HotSeat::bodies`, `window::Session::bodies`); the window grafts what was told
  before each `replay.add_*`, and its army dialog's manifest is the record's.
- **Tests:** `told_as_drawn` (Judgement Day's scripted game, both humans' whole records): every
  told object is the file's (the map's order, anchor and template), its start's picture, class,
  owner, mouse-over facts and contents its file object's, the start's `gone` and shown objects
  and the rest of its table the file's, objects told after the start; every walk's and answer's
  reveal shows the file's gone, pictures and words, its owners the file's or the map's own; the
  turns' tables the same. `ToldArt`'s growth (`a_reveal_s_objects_go_after_those_told_each_at_its_place`,
  `a_later_view_s_new_objects_go_after_those_told`, `a_view_s_object_is_the_told_one_of_its_type_on_its_anchor`,
  `a_reveal_of_another_map_or_a_bad_template_is_refused`); in the view crate's own engine tests a
  pictured session (`hosted_records`, the map's pictures by `art::told::map_pictures`, moved there
  from `h3_map_client::host`): `play_s_view_drawn_from_its_frames_is_the_file_s` (a walk north
  telling a pile, a random monster and Blue's sawmill), `play_s_view_refuses_what_its_frames_do_not_tell`,
  `a_later_snapshot_and_a_reveal_tell_more_objects`, `bad_pictures_and_owners_in_play_s_frames_are_refused`;
  `objects_told_later_are_grafted_on_the_tiles_not_explored`, `facts_told_more_objects_know_nothing_of_them`,
  `what_play_is_told_later_is_grafted_on_the_start_and_each_loop`. `h3-map-view` 100 % covered.
- **Checks:** `h3map.py drawn`: the 56 situations and every sequence (the scripted games among
  them) the same. The window games on the release build: `town-bars`, `town-list-three` and
  `town-visit` every frame read back exact (42, 63 and 75); `judgement-day.window.txt` out of step
  at its line 251 on `master` too since M6 T2b (the recruit dialog where the file expects the
  dwelling's notice: `master`'s and this build's frame the same at Blue's Ogre Fort; the inbox's
  note for `map-client-sub1`), its frames checked exact up to there.
- **For the review list:** the told objects' order of indexes (told order, the map's apart);
  scenery drawn once told (the session's rule decides what a view sees at the shroud's edge); the
  teams' values (a team's lowest colour, not the map's codes); the replay's loops grafted with the
  start's grown records on the tiles they have not explored.

### M8 T2b3c — the map's names and texts: names lifted, texts to T3 (2026-12-07)

- **The cut** (the user at T2b3c's start, 2026-12-07; offered: names now and the texts to T3,
  the texts built now too (MCL-Q62 (a) and Q84 (a) through the engine, the wire and play, cut
  again), or the texts in the picture layer told with the object at first sight (a box's message
  often names its contents: told before the visit; not recommended)): **names now, texts to T3**,
  and the session ends with T2b3c (T2c cut at its own start).
- **The names (`MCL-STUB-27` lifted):** play's hero names have been the view's looks' since M6 T3a
  (protocol v114, `GameObservation::hero_looks`, GAM-HER-006: each hero body's own name and the
  disposed heroes' by type, a placed hero's, a random hero's and a prisoner's alike: every name
  `h3_map::pictures` gave by type), so the picture layer's `hero_names` was read by no one:
  dropped (`h3_map::Pictures`, the adventure lane's crate, `cross-lane`), with its test and the
  protocol painter's stub marker (no wire change: the protocol never carried them). The view's
  `MapArt::hero_names` stays the test tooling's (a record drawn on its file).
- **The texts (`MCL-STUB-28` kept):** Pandora's Box's own text and a guarded pile's, scroll's or
  artifact's message stay the hot seat's host's file's (`paint::Bodies::Placed`), the defaults
  for a client without the file, and so does a guarded artifact's first guard stack
  (`paint::guards_ask`). The user answered **MCL-Q62 (a)** (a map text told to its viewer with
  its event or offer, never before it fires) and **MCL-Q84 (a)** (every guards' question names
  its first stack, as `Guarded` does): **T3** builds both (`cross-lane`: the import, the offers'
  and events' views, the wire; E12's Sign, `MessageRead`, takes the same shape then: its text the
  map's by type and anchor in E12's design, the client's file until T3; the adventure lane's
  inbox told).
- **Code:** `h3_map::pictures` (the field, its doc, `a_hero_type_takes_the_first_object_s_name_else_a_disposed_hero_s`
  removed), `h3_protocol::session::game::pictures::Painter` (the marker), the client's comments
  (`art::told`'s module doc, `paint::Bodies`, `window::Session::bodies`).
- **Checks:** `h3-map`'s picture tests, `h3-protocol` and `h3-server` built; the scoped verify and
  the clients' check (the PR's verify line). Not drawn again: no drawing changed.

### M8 T2c1 — the server accepts a host's map, in-process (2026-12-07)

- **The cut** (the user at T2c's start, 2026-12-07; offered: three parts with T2c1 now, two
  (the server and the wire together, then the table and the fetch), or whole): **three parts**,
  T2c1 this session. The table's copies (asked with the cut): a map shipped in byte-different
  copies is listed once per copy; the check found Faeries' two (SoD's and the Complete edition's)
  and the user's Complete and WoG copies of All for One and Ascension saved again by accident
  (only the unused bytes of colours nobody plays differ; HotA's and SoD's are the 1999 bytes):
  `original-data` set back to the shipped bytes on the user's PC (the user's answer), the
  installations the user's to restore. The queue's T2c3 holds it.
- **Built** (design §8.6; `cross-lane`: `h3-server`, `h3-protocol`'s lobby): `[[host_rules]]` and
  `[limits] host_map_file_bytes`, `host_map_bytes`; `whole::MapOffer::build` (the offer's load
  split: the file's pin, then the build from bytes) and `whole::host` (`HostRules`, compiled at
  start; `accept` and its `Refused`; `store`, `stored`, the file's name); the whole journal's
  format 2 (`GameStart::map`, format 1 still read); `Prepared::of_host` storing the map before the
  journal; `registry::accept_host_map`, `create_host_map`, `found_source` (the restore's offer: a
  `[[map]]` or a stored map, read outside the lock); the end's check of the stored file;
  `Lobby::create_hosted`; `journal::replace_bytes`. Stubs `MCL-STUB-29` (no wire: T2c2) and
  `MCL-STUB-30` (no retention: T2c3).
- **Agent decisions** (change freely): the table's name `host_rules`; the offer's id the rules'
  id; the store's layout; format 1 kept readable rather than voided by the bump (a running
  offer's game survives the upgrade); a stored map read within `h3_map::Limits` at a restore, not
  the upload's bounds (a lower bound set later does not void an accepted game); a refusal's kinds
  (`NoSuchRules`, `TooLarge`, `Unreadable`, `Unimportable`, `CannotStart`), which T2c2 maps to the
  wire's refusals.
- **Tests** (`h3-server`'s `tests/host_map.rs`): the refusals with nothing written (no rules,
  other rules, each bound, four hostile files, RoE's rules on an AB map, a difficulty the game
  lacks); a game created by the registry from an accepted map (stored, then journaled by hash;
  the replay's map the stored file; a second game sharing the file), started by two clients,
  restored after a restart on a server that offers no map, a seat re-taken; a missing stored map,
  another's bytes and rules gone each void it; the configuration's checks and bounds.
  `h3-protocol`'s lobby test of `create_hosted` (its seat, limits, drain).
- **Checks:** `h3-server` and `h3-protocol` tested and linted; the scoped verify (server); the
  pull request's CI.

### M8 T2c2a — a host's map uploaded over the wire (2026-12-08)

- **The cut** (the user at T2c2's start, 2026-12-08; offered: two parts, whole, three): **two
  parts**, T2c2a the upload end to end now, T2c2b the lobby naming the rules for hosts' maps next.
  The upload's time (asked: an own deadline under the message rates, or the pieces outside them):
  **the pieces outside the message rates, paced by a byte allowance**; the creation (asked: at the
  last piece, or a separate message): **at the last piece**.
- **Built** (design §8.7; protocol v118; `cross-lane`: `h3-protocol`, `h3-server`):
  `ClientMessage::UploadMap`, `MapPiece`, `ServerMessage::UploadReady`, ten refusals;
  `h3_protocol::upload` (base64, `piece_bytes`); the gate's login for an upload; `h3-server`'s
  `upload` (`Upload`, `piece`, `paced`, `Refused::refusal`), the connection's task (the opening
  before the lobby's route, a piece before the rates, the read paused by the pace, the upload's
  time, the lobby's deadline waiting), `net::UploadPlace` (places in total and per address),
  `Link::create_uploaded` (the acceptance off the task, then the creation); `[limits]
  host_map_uploads`, `host_map_uploads_per_address`, `host_map_upload_rate`,
  `host_map_upload_ms` and their check; `Registry::takes_host_maps`; the test client's
  `upload_map`. `MCL-STUB-29` lifted.
- **Agent decisions** (change freely): base64 over hex; `UploadReady` naming the piece's size (the
  operator's `max_frame` is not otherwise told); the opening's checks before its place; a place
  per address of 1 (a host uploads one map at a time); the pace on the file's bytes (not the
  frame's), with nothing saved up; a refusal's reason not told (its kind only); a dropped
  upload's later pieces `NoUpload`, counted as messages (a client streaming past a refusal is
  closed by the rates).
- **Tests**: `h3-protocol`'s `tests/upload.rs` (RFC 4648's vectors, strict decoding, a full piece
  at the largest index fills a frame, the round trip as a property) and the wire's samples (the
  mutation tests take them); `h3-server`'s `tests/upload.rs`: the goal map uploaded and its game
  played to its end, its archived replay verifying against the stored map; every refusal over the
  wire with nothing stored; eleven pieces past a rate of three messages a second, read no faster
  than the pace, and an upload's time running out; `net`'s places, `upload`'s pace and mapping.
- **Checks:** `h3-protocol` and `h3-server` tested and linted; the scoped verify (server); the
  pull request's CI.

### M8 T2c2b — the lobby names the rules for hosts' maps (2026-12-08)

- **The cut** (the user at T2c2b's start, 2026-12-08): where the rules are listed (offered: the
  lobby's `Games`, the server's card, both): **the lobby's `Games`**; the server's upload bound
  listed too (offered: no, one field): **no**, `MapTooLarge` at the opening tells it; **kept
  whole**, one `cross-lane` pull request. The SoD copies of Faeries, All for One and Ascension
  staged for T2c3 at the session's start (`original-data/sod-maps/`, gitignored).
- **Built** (design §8.8; protocol v119; `cross-lane`: `h3-protocol`, `h3-server`):
  `wire::game::HostRules`; `ServerMessage::Games`' `host_rules`; `map::game::host_rules` and the
  rules' `identity` shared with `manifest` and `map_offer`; `Lobby::new` taking the three lists;
  `whole::host::HostRules::info` built at start; `whole::computer`; the test client's
  `host_rules`.
- **Agent decisions** (change freely): the entry's name and field order (an offer's, the map
  left out); the list after `maps`; no description of a ruleset for a person yet (T7's).
- **Tests**: `h3-protocol`: the entry against the manifest (`game_manifest.rs`), the lobby's list
  (`lobby.rs`), a `Games` sample with an entry (`wire.rs`; the mutation tests take it);
  `h3-server`'s `tests/upload.rs`: two rules listed in order with their difficulty, computer,
  clock and packs, their hashes distinct, an upload under the listed id whose `GameJoined`
  manifest names the rules as listed, and none listed by a server without any.
- **Checks:** `h3-protocol` (the mutation tests) and `h3-server` tested; the scoped verify
  (server, with the original data) and `check-lane --cross-lane`; `cargo check --workspace
  --all-targets`; the clients' full check (`verify-once.sh clients`); the pull request's CI.

### M8 T2c3a — the shipped maps' table and what keeps a stored map (2026-12-08)

- **The cut** (the user at T2c3's start, 2026-12-08; offered: two parts, three, whole): **two
  parts**, T2c3a in-process (the table, the retention), T2c3b the fetch over the wire and
  `docs/06-security.md`'s rules (a `shared/` pull request). The table's rows (offered: the base
  game's 161, or with HotA's own 70): **the base game's 161**; HotA's to the hota lane's inbox.
  The original data and the four installations' `Maps` (tars and SHA-256 lists in the PC's
  `original-data/maps-installs/`) staged at the session's start, before the user's PC left.
- **Built** (design §8.9; `cross-lane`: `h3-server`; no protocol or journal change):
  `shipped-maps.toml` and `h3_server::shipped` (`table`, `render`, `Shipped`);
  `examples/original_data.rs` (the check, `--print`); `whole::host::Store` (`keep`, `beside`,
  `release`, `sweep`) in `game::Stores`, `host::parse_hash`; `journal::whole::named_map`; the
  creation's store and journal as one step; the release at an archive, an abandon, a stop or a
  restore of a game that never started, a failed creation; the sweep after the restore;
  `whole::end`'s map beside the replay; the archive's trim and load of the maps beside;
  `config::Server::test_shipped` (tests only). `MCL-STUB-30` lifted.
- **Agent decisions** (change freely): the table in the server's crate, TOML, by file name (the
  map's own name may repeat); a void journal keeping its map; the scan of the journals' first lines
  at each release (live and void games are few) over a count in memory; a hard link beside the
  replay; the copy beside named by the replay's id, not the map's hash (dropped with its replay,
  no count).
- **Tests**: `shipped`'s (the committed table: 161 rows, Faeries twice, the generator's text; a
  table out of order, twice or with a bad hash refused); `tests/host_map_kept.rs`: a custom map's
  replay with the map beside (its bytes; the replay verifying against it under `<hash>.h3m`), the
  stored file kept for a waiting game of the same map and gone at its abandon, the trim dropping
  a replay's map, the load removing a map without its replay; a shipped map (a test's
  `test_shipped`) with none beside; the stop removing a never-started game's map, the start
  removing a stored map no journal names and keeping a running game's and a void journal's (and
  a file of another name); `tests/upload.rs`' end-to-end game now verifying against the map
  beside its replay. The check against the original data: 160 copies in `original-data`, 161 with
  the SoD installation's `Maps`; the user's Complete installation fails it (its All for One and
  Ascension saved again).
- **Checks:** `h3-server` tested and linted; the scoped verify (server, with the original data);
  `check-lane --cross-lane`; `cargo check --workspace --all-targets`; the pull request's CI.

### M8 T2c3b — a custom map's fetch after its game (2026-12-08)

- **The cut** (the user at T2c3b's start, 2026-12-08; offered: two parts, three, whole): **whole**,
  the fetch (`cross-lane`) and `06-security.md`'s rules (`shared/`); the map's bytes (offered: one
  message with the upload's default bound lowered to 1 MiB, client-pulled pieces, server-pushed
  pieces): **one message**. The original data and the four installations' `Maps` staged at the
  session's start, before the user's PC left; CI's green run on `master` (8a99a1a) stood for the
  baseline.
- **Built** (design §8.10; protocol v121; `cross-lane`: `h3-protocol`, `h3-server`):
  `ClientMessage::FetchMap`, `FetchArchivedMap`; `ServerMessage::MapFile`; `GameReject::NoMapFile`,
  `Refusal::NoMapFile`; `upload::map_file_frame` and `MAP_FILE_FRAME`; `GameSession::publish_replay`
  taking the map, `fetch_map`; `whole::end::verify` keeping the stored file's bytes,
  `finish` publishing a served one; `host::Store::serves`, `within` (the store knows the bound);
  `registry::replay_map`, `net::archived_map`; `[limits] host_map_file_bytes` 1 MiB by default and
  its frame checked against `outbound_bytes`; the test client's `fetch_map`.
- **Agent decisions** (change freely): the names; one refusal per path for every map not served
  (none beside, shipped, past the bound) over one each; the seat's copy held in the session as
  base64 text (encoded once) rather than read again per fetch; the shipped check by the content
  hash on the archive's path too (a table that grew since the replay was archived).
- **Tests**: `h3-protocol`: `game_end.rs` (`NotOver` before and after the end until the host's
  verdict, `Unverified`, `NoMapFile` without a map, `MapFile` numbered as `Replay`, `NotSeated`),
  `session.rs` (a battle's `NotSeated`), `upload.rs` (the frame's bound at the largest numbers, 1
  MiB fitting 2 MiB), `wire.rs` and `game_command.rs` (the new messages and codes; the mutation
  tests take them); `h3-server`: `tests/map_fetch.rs` (a custom map fetched by both seats after the
  end, `NotOver` before, `NotSeated` from the lobby, by its listed replay's id, an unknown and an
  unlisted id refused, the replay verifying against the fetched map under `<hash>.h3m`, a lower
  bound after a restart; a shipped map uploaded by a host never served, a file put beside its
  replay neither), `tests/whole_end.rs` (an offer's game `NotOver`, `NoMapFile` from the seat and
  the archive, a void game's `Unverified`), `tests/host_map.rs` (the default bound, 4 MiB refused
  with the default queue and taken with a larger one).
- **Checks:** `h3-protocol` and `h3-server` tested and linted; the scoped verify (server, with the
  original data) and `check-lane --cross-lane`; `cargo check --workspace --all-targets`; the pull
  requests' CI.

### M8 T3a — the decision views over the wire (2026-12-08)

- **The cut** (the user at T3's start, 2026-12-08; design §8.11): T3 in five `cross-lane` pull
  requests, T3a (the decision views, `SRV-STUB-5`) first; the shape (offered: a session frame, the
  engine's part events as SRV-Q27 (2)): **the session frame**, after the user asked for the
  architectural and speed trade-offs; MCL-Q98 answered (Auto Combat, T6's). The original data
  staged at the session's start before the user's PC left; the clients' baseline verified in the
  sandbox (`verify-once.sh clients`), CI's green run on `master` for the engine.
- **Built** (design §8.11; protocol v123): `h3_game::decision` (moved out of `observe`);
  `ServerMessage::GameDecision`, `map::game::decision`, the session's viewer's last told decision
  and its frame in `tell`; `GameObservation::decision_told`; the hot seat's `Seat::fold` and
  `HotSeat::decision` from the seat's view, `Host::decision` dropped; `recruit_play::hire_view`;
  the record player's fold. `SRV-STUB-5` lifted (`docs/stubs.toml`, the fold's comment).
- **Agent decisions** (change freely): the names (`GameDecision`, `decision_told`); a closed
  decision told too (`None`) rather than left to the events' close (one rule: the frame follows the
  projection); the frame's place before a battle's opening snapshot; MCL-Q84 (a) moved to T3b (its
  question's existence and text are the map message's, T3b's).
- **Tests:** `h3-protocol`: `game_fold.rs` (the decision part exact over the golden replays, its
  stub gone; the harness tells the decision as the session does), `game_session.rs` (every
  `GameDecision` where the projection changed and nowhere else, in its place in the sequence),
  `game_bounds.rs` and `game_mutation.rs` (the frame bounded and folded), `wire.rs` (its round
  trips); `h3-server`: `tests/record.rs` (a whole game's record holds it). The map client's
  tests as before (play's decisions now from the seats' frames; an ad-hoc check, not kept, found
  every `HotSeat::decision` of the crate's tests equal to the engine's projection).
- **Judgement Day's pin:** the script's game moved on `master` since #1532 (its hash the same with
  T3a's code undone, the commands as before): `0xf52eed3082ca9bf6` pinned in `script::tests` and
  both files' headers from the script's replay; the window file's run not repeated (the window
  header names the hash its last run checked).
- **Checks:** `h3-protocol`, `h3-game`, `h3-server` tested; the clients' crates tested; the
  scoped verify (map-client, with the original data), `check-lane --cross-lane` and
  `cargo check --workspace --all-targets`; the pull requests' CI.

### M8 T3b — the map's texts and a guards' question's first stack over the wire (2026-12-08)

- **The cut** (the user at T3b's start, 2026-12-08; design §8.12): offered T3b1 (the offers' texts
  and the first stack) and T3b2 (the events' texts), or three parts: **kept whole**. The texts'
  source (offered: a session layer beside the pictures, or the engine's import keeping them in the
  adventure state): **the session layer**. The original data (the four LODs, the executables, the
  DLLs, the sound archives, the videos the gate needs, the maps, the four installations' `Maps`
  and the MP3s) staged at the session's start before the user's PC left; the clients' baseline
  verified in the sandbox (`verify-once.sh clients`: CI's fingerprint, the light gates).
- **Built** (design §8.12; protocol v126): `h3_map::texts` (`Texts`, `ObjectText`, `TextKind`;
  `import::windows_1252` `pub(crate)`); `AdventureState::question_guards`;
  `h3_game::DecisionView::Offer { offer, guards }` and `GuardsSeen`; the wire's
  `OfferKind::OpenBox { text }`, `Fight { text, guards }`, `GuardsSeen`, the four events' `text`
  (`AdventureEvent` no longer `Copy`), `map::game`'s `guards`; the session's
  `MapPictures::texts` (`MapTexts`), the painter's `Teller` in the six places a frame carries an
  offer or an event, `PicturesError::Text`, the bounds `TEXT_BYTES` and `MESSAGE_TEXT_BYTES`;
  `h3-server`'s `whole::map_texts`; the map client's `art::told::map_texts`,
  `engine::visits::opened` (the told text, `Ask::Artifact` from the guards, `Ask::OpenBox::text`),
  `Creatures::decision` numbering `Fight`'s guards, `paint::Bodies` gone (a record's file kept for
  the record player's questions), `window::Session::sod`. `MCL-STUB-28` lifted.
- **Agent decisions** (change freely): the names (`texts`, `Teller`, `GuardsSeen`,
  `question_guards`); the first stack only where the original's question names it (a guarded
  artifact's without a text: the guards of a pile, a mine, a bank stay hidden; for the review
  list); the guards projected when the view is made (the survivors of another player's battle
  while the question is open), not stored in the offer (the state hash unchanged); the texts
  told in the snapshots' decisions too (a join mid-question sees the text); the bounds (4 KiB a
  text, 64 KiB a message, the shipped maps' longest string 1 314 bytes); alike objects on one
  anchor the last in the map's order; a record's questions keep their file's texts (a record
  holds no offer).
- **Tests:** `h3-map`: `tests/texts.rs` (each kind and its index, the empty ones, the refusal,
  every fixture map paired with its import, arbitrary maps); `h3-adventure`: a guarded artifact's
  first stack and its survivors, a pile's none; `h3-game`: the decision's `guards` as the visitor
  sees them; `h3-protocol`: `session::game::texts`' own (the lookups, the last of alike objects,
  the bounds, the refusals), `tests/game_texts.rs` (seven golden replays through a pictured
  session, every text told the map's, Pandora's, the events' and the towns' given where the maps
  have none; a session's refusal), `wire.rs` (the round trips), the decision's round trip with
  guards; the map client's `tests/engine.rs` (the asks from the told offer) and the hot seat's
  guards' question (its pile's text now the session's).
- **Checks:** `h3-adventure`, `h3-game`, `h3-protocol`, `h3-server` tested, `h3-map`'s texts and
  pictures tests (its play proptests left to CI); clippy on the changed engine crates; the
  clients' `check.sh` (its coverage found `art::told::map_texts`' kinds untested: a test added);
  `h3map.py drawn` (56 situations and every sequence the same); the scoped verify (map-client,
  with the original data; `check-lane` by design), `check-lane --cross-lane` and `cargo check
  --workspace --all-targets`; the pull requests' CI.

### M8 T3c — a hero's facts over the wire (2026-12-08)

- **The cut** (the user at T3c's start, 2026-12-08; design §8.13): kept whole, one `cross-lane`
  pull request and its `shared/` line in `06-security.md`; the shape (offered: a session frame as
  T3a's, a fold that derives them, the events carrying them): **the session frame**. The original
  data staged at the session's start before the user's PC left; the clients' baseline verified in
  the sandbox (`verify-once.sh clients`), CI's green run on `master` for the engine.
- **Built** (design §8.13; protocol v127): `h3_game::own_facts` (moved out of `observe`),
  `FactsInputs` (`of`, `is_of`) and `facts_from`; `ServerMessage::GameFacts`,
  `wire::game::FactsTold`, `facts_changed`, `map::game::facts` and `facts_from`, the session's
  viewer's last told facts with their inputs and its frame in `tell`; `GameObservation::facts_told`;
  the hot seat's `Seat::fold` and `HotSeat::facts` from the seat's view, `Host::facts` dropped; the
  record player's fold. `MCL-STUB-100` lifted (`docs/stubs.toml`, the fold's comment).
- **Measured first** (the user's rule: measure before polish): the facts derived anew for every
  viewer after every command cost 5.2 times `apply` over the golden replays; the inputs compared in
  place bring them to 22 % (design §8.13's table of numbers).
- **Agent decisions** (change freely): the names (`GameFacts`, `FactsTold`, `facts_told`,
  `FactsInputs`); a delta by hero (a hero gone told with none) rather than the whole list; the
  frame's place right after the decision's; the inputs kept per viewer rather than one cache per
  player (a viewer's snapshot sets both, as the decision's); the derivation of all the player's
  heroes when any input changed (the Alliance's flag joins them; per hero not built).
- **Tests:** `h3-protocol`: `game_fold.rs` (the facts part exact over the golden replays, its stub
  gone; the harness tells the facts as the session does; a hire's facts told, the kludge gone),
  `game_session.rs` (every `GameFacts` where the projection changed and nowhere else, in its place
  in the sequence: 270 frames, 275 heroes), `game_bounds.rs` and `game_mutation.rs` (the frame
  bounded and folded; the record's samples hold one), `wire.rs` (its round trip); `h3-server`:
  `tests/record.rs` (a whole game's record holds it). The map client's hot seat: every seat's
  view now `observe`'s with its facts, a hero's facts after an army move the fold's.
- **Checks:** `h3-protocol`, `h3-game`, `h3-server` tested, clippy on them; the clients' `check.sh`
  (`verify-once.sh clients`); `h3map.py drawn` (56 situations and every sequence the same); the
  scoped verify (map-client, with the original data; `check-lane` by design), `check-lane
  --cross-lane` and `cargo check --workspace --all-targets`; no bench workload runs `observe`, the
  whole game's session or `own_facts` (`alliance_worn` refactored, the same test); the pull
  requests' CI.

### M8 T3d — an own hero's army over the wire (2026-12-09)

- **The cut** (the user at T3d's start, 2026-12-09; design §8.14): the shape (offered: a session
  frame as T3a's and T3c's, or the engine's events naming the slot and the survivors): **the
  session frame**; the cut (offered: T3d1 the wire and the hot seat, T3d2 the record player; whole;
  the record player to T5): **kept whole**, one `cross-lane` pull request and its `shared/` line in
  `06-security.md`. The original data staged at the session's start before the user's PC left
  (the PC's repo was a day behind GitHub: T3c merged); the clients' baseline verified in the
  sandbox (`verify-once.sh clients`).
- **Built** (design §8.14; protocol v129, E09 T82a took v128): `h3_game::FactsInputs::armies`;
  `ServerMessage::GameArmies`, `wire::game::ArmyTold`, `map::game::armies_changed`, the session's
  frame from T3c's kept inputs; `GameObservation::armies_told`; the hot seat's `Seat::fold` and
  `HotSeat::army` from the seat's view, `Host::army` dropped, `Told::Ended`'s reason now
  `SRV-STUB-7` and `-8`; the record player's `Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`, `paint`'s fights. `SRV-STUB-9` lifted (`docs/stubs.toml`, the fold's
  comments, the fold test's part).
- **Agent decisions** (change freely): the names (`GameArmies`, `ArmyTold`, `armies_told`,
  `armies_changed`); every change of an own army told (one told by `ArmySlot` events again, whole);
  the frame right after the facts'; the hero's whole army rather than its changed slots;
  `Told::Ended` kept for the spoils and the level-ups (measured: the fold test's artifacts and
  offered levels parts still differ after battles); a plain cut's return and a defended battle's
  fight left as they were in a record.
- **Tests:** `h3-protocol`: `game_fold.rs` (the armies part exact over the golden replays, its stub
  gone; the harness tells the armies as the session does), `game_session.rs` (every `GameArmies`
  where an own army changed and nowhere else, in its place: 141 frames, 145 heroes),
  `game_bounds.rs` and `game_mutation.rs` (the frame bounded and folded), `wire.rs` (its round
  trip); `h3-server`: `tests/record.rs`. The map client: the hot seat's losses test (the frame
  told, the record player's visit's battle holding the survivors by slot); `tests/engine.rs`'s
  visit's battle in a record (the army told after it, none in a record told none).
- **Checks:** `h3-protocol` and `h3-server` tested, clippy on `h3-game`, `h3-protocol`,
  `h3-server`; the clients' `check.sh` (`verify-once.sh clients`); `h3map.py drawn` (56 situations
  and every sequence the same); the scoped verify (map-client, with the original data; `check-lane`
  by design), `check-lane --cross-lane` and `cargo check --workspace --all-targets`; no bench
  workload runs the whole game's session; the pull requests' CI.

### M8 T3e1 — an own hero's details over the wire (2026-12-09)

- **The cut** (the user at T3e's start, 2026-12-09; design §8.15): offered T3e1 (the details:
  `SRV-STUB-6`'s own heroes, `-7`, `-8`) with `-10` deferred until a view needs it, or T3e1 then
  T3e2, or all four in one: **T3e1 now, `-10` deferred**; the shape (offered: the session frame as
  T3c's and T3d's, or the adventure lane's events carrying them): **the session frame**; the tavern
  pool's spell points (offered: left under a narrowed `-6`, or told too): **left**. One
  `cross-lane` pull request and its `shared/` line in `06-security.md`. The original data staged at
  the session's start before the user's PC left (the PC's repo a day behind GitHub: T3d merged);
  the clients' baseline was CI's (`verify-once.sh clients`: only the light gates). The sandbox's VM
  restarted once during the setup (re-run).
- **Built** (design §8.15; protocol v130): `h3_game::FactsInputs::details`;
  `ServerMessage::GameDetails`, `wire::game::DetailsTold`, `map::game::details_changed`, the
  session's frame from T3c's kept inputs right after the `GameArmies`' place;
  `GameObservation::details_told`; the hot seat's `Seat::fold`, `Told::Ended` and the host's
  projection after a battle retired (`Told` keeps `Frame` alone); the record player's
  `engine::played` folds it. `SRV-STUB-7`, `-8` lifted, `-6` narrowed to a tavern's heroes
  (`docs/stubs.toml`, the fold's comments, the fold test's parts).
- **Agent decisions** (change freely): the names (`GameDetails`, `DetailsTold`, `details_told`,
  `details_changed`); every change of an own hero's details told whole (as T3d's armies); the frame
  right after the armies'; details told to a hero the view holds without them set (a hero not held
  ignored); the tavern part compared whole (no golden replay meets `-6`'s case, so the gate allows
  no stub on it; the fold's `DayStarted` names the stub); the hot seat's view check leaving out the
  fold's open stubs (`SRV-STUB-4`, `-10`, `-11`); a record's pickup's skills left the tables', as
  worn (the `GameDetails` after it not read there).
- **Tests:** `h3-protocol`: `game_fold.rs` (the spell points, artifacts and offered levels parts
  exact over the golden replays, their stubs gone; the harness tells the details as the session
  does; `the_fold_takes_an_own_hero_s_details_whole`), `game_session.rs` (every `GameDetails` where
  an own hero's details changed and nowhere else, in its place: 769 frames, 1 225 heroes),
  `game_bounds.rs` and `game_mutation.rs` (the frame bounded and folded), `wire.rs` (its round
  trip); `h3-server`: `tests/record.rs`. The map client: the hot seat's guards' rest test (each of
  its six kinds' views after the battle, its rest and its level-ups the engine's but for the open
  stubs; the axe taken told in a `GameDetails`); `views_are_the_engine_s` without `Told::Ended`
  (the guards' question test's mine had shown `-10`'s production).
- **Checks:** `h3-protocol`, `h3-server` and `h3-game` tested, clippy on them; the clients'
  `check.sh` (`verify-once.sh clients`: every gate, coverage 100 %); Judgement Day's pinned game
  with the installation (its hash unchanged); `h3map.py drawn` (56 situations and 156 sequences
  the same); the scoped verify (map-client, with the original data; `check-lane` by design),
  `check-lane --cross-lane` and `cargo check --workspace --all-targets`; no bench workload runs the
  whole game's session; the pull requests' CI.

### M8 T4a — the seat over a connection (2026-12-09)

- **The cut** (the user at T4's start, 2026-12-09; design §8.16): offered three (T4a the seat over
  a connection, T4b Judgement Day by script, T4c a re-join and the record), four (T4a split again)
  or T4 whole: **three, T4a now**. Judgement Day's third colour (every player of a map a seat on
  the server, the game started when all are held; offered: the creator names the computer's
  colours, a third client resigns at once, another map): **the creator names them**, T4b's,
  `cross-lane`. The original data staged at the session's start (the PC leaving soon); the VM
  restarted during the setup (the clients' baseline CI's).
- **Built** (design §8.16; no engine or protocol change): `h3_map_client::remote` (`Remote`, the
  `Host` over a connection; `Ask`, `Dial`, `Online`, `content`), `hot_seat::Seats<H>` with
  `HotSeat<'r>` its in-process alias, `h3_map_client::connect` (`h3-map-view connect`, the plain
  player); `MCL-STUB-31` (a battle seat's numbers and Auto Combat over the wire refused: T4b, T6).
  Tests over a loopback host of whole games in the crate (six, all green at the first run);
  `hot_seat::`, `script::` and `host::` tests unchanged and green, Judgement Day's pinned game
  among them.
- **Found:** the battle client's `h3_view::remote::Client` speaks a battle's lobby only (a whole
  game's `GameCreated` is out of place there): the seat feeds it nothing after the welcome. A
  command over the wire answers with `GameAccepted` before its `GameEvents`: a seat that reads its
  turn between the two sees the turn it ended (the call returns after the events). A `GameAnswer`
  takes the seat's last number and must not be folded.
- **Checked by hand** against a local `h3-server` (debug, protocol 130, a `[[host_rules]]` of
  `base`, `ab`, `sod`, faithful): two `h3-map-view connect` processes, Red uploading the duel map
  (one piece of the server's 3 039 bytes) and Blue joining, both `content: Same`, three End Turns
  each, both stopping at day 4's start. Not a fixture: T4b's runner script makes it one.

### M8 T4b — Judgement Day by script over the wire (2026-12-09)

- **The cut and the user's choices** (design §8.17): T4b kept whole (offered two or three parts);
  a colour named the computer's built as the original's scenario screen builds it (offered: handed
  over at the start, the human row of resources); the server's seeds pinned by its operator
  (offered: the battles by a plain policy, each run different; the runner in-process only); the
  online script written now by iteration (offered: days 1 to 3, the rest a follow-up). The
  original data staged at the session's start (the PC leaving); the VM restarted during the
  server's tests (nothing lost).
- **Built, the server** (`cross-lane`): protocol v132, `computers` in `CreateMapGame` and
  `UploadMap`, `Refusal::BadComputers`, `lobby::seats`; `whole::Prepared::computers`, the setup's
  flags, the journal's first line and the archived replay's players; `GameSession::join` and
  `open_seats` count the humans' seats only, the start drives the system's steps; `seeds` an
  operator's key (`whole::pinned_seeds` warns at start). Tests: `tests/whole_computers.rs` (an
  offer's game through a restart, an upload's archived replay verifying, the refusals),
  `game_players`' two (no seat, the computer player from day 1; a computer acting first),
  `lobby`'s one, `host_map`'s config; h3-protocol 273 and h3-server 206 green.
- **Built, the client**: `Host::seat_number`, `whole`, `wait`; `Remote`'s battle numbers;
  `Seats` keeping a piecemeal host's openings, a seat's own command folding its own frames;
  `crate::script` generic over the host (the waits), `Run::fight` (the plain player's battle);
  `h3-map-view connect --computer --script`, the plain player fighting its battles, a walk out of
  reach naming its nearest tile; `MCL-STUB-31` narrowed to Auto Combat; the runner
  `clients/map/games/judgement-day.online.sh` and its script `judgement-day.online.txt`. Loopback
  tests: three new (a computer's colour, two humans' battle by their scripts, a battle without
  lines), one changed (a battle seat's number); h3-map-client 130 green.
- **Found:** over the wire a battle's opening and its `Snapshot` came in two reads, and the seats
  took the battle for one only seen (both clients then waited a minute); a battle seat's turn shows
  only once its turn's targets are answered, which a loop that waited first never served; the plain
  player's first aim (the other side's edge, then the nearest stack by the empty field's distance)
  walked the stacks past each other or into the obstacles: the aim is the steps around them. Over
  the wire the hot seat's Judgement Day stops fitting from day 4: the server's computer plays
  Purple (two heroes in the map's middle from day 2, their own battles there).
- **The runner** (`judgement-day.online.sh`, a local debug `h3-server` seeded `[0, 0]`): two
  clients play `judgement-day.online.txt` to day 8, every run alike (about 8 s with the builds
  done): Red's `50 lines: 49 commands accepted, 1 refused, 2 battles; day 8`, Blue's `44 lines: 44
  commands accepted, 0 refused, 2 battles; day 8`, both `day 9: past the day limit 8`. The script
  (written by a side task from a first run's plain battles and the journal's commands) keeps the
  hot seat's lines but three: Blue's day-4 walk stops beside the chest Purple's hero 2 took on day
  3, Blue waits on day 7 at 28,22 (Purple's hero 9 attacked it at the hot seat's 23,23), Red
  attacks it there on day 8; the hot seat's last walk then meets Purple's hero 9 on Blue's gold
  mine (the defender wins). Battles: Blue's Griffins (12 lines), the two humans' (7, Red winning),
  Red against Purple's hero (3). A battle's end line over the wire names no turn now (its suffix
  depended on the network's pace). PR #1584 after its `shared/` #1582; protocol v132 since the
  merge of `master` (E09 T83 took v131).

### M8 T4c — a re-join and the seat's record (2026-12-09)

- **The cut** (design §8.18): T4c kept whole by the user (offered: two, the record first and the
  re-join after it, or the re-join first). The original data staged at the session's start (the
  PC leaving); the user's local repo was two merges behind GitHub (T4b merged), nothing unpushed.
- **Built** (the map client only): `Host::game`; `Seats::record`'s header with the host's game and
  the first kept message's number, `Seats::record_span`; `Seat::fold` taking a `GameSnapshot`
  after a gap, `Seats::deliver` dropping the seat's earlier lines there; `Remote`: queries and
  `FetchRecord` take no number (a query's rejection takes it), the join's `FetchRecord` (the
  seat told its record's messages after the last it has, then what came after the record's last),
  `Remote::rejoin` and `Online::rejoin` (the connection dropped first, the token, the numbers from
  the later of the seat's and `GameJoined`'s `last`), `Remote::fetch_record`; `h3-map-view connect
  --drop <day> --record <file>`, the record checked against the server's at every session's end.
  `MCL-STUB-32` (a re-join inside a battle, T8).
- **Tests** (loopback, `remote/tests.rs`): the test host keeps each game's entries and re-runs it
  in-process as `h3-server record` runs a replay (`recorded`): the upload's two seats, the two
  humans' battle by their scripts (walks' moves asked, battle seats' targets) and a battle without
  lines record exactly its records and the server's; a seat dropped on day 2 re-joins (both
  records the server's whole; the dropped one's one snapshot more than the re-run's); a fresh
  client re-takes a seat whose record the host's 4 KiB bound cut (its record begins at the
  snapshot). h3-map-client 132 green with the installation staged, after the re-pin (below).
- **Found:** before the change each walk's `GameQuery::Moves` and each battle seat's targets took a
  number, so the seat's `GameAccepted` lines were not `h3-server record`'s (its counter numbers a
  player's commands from 1); the protocol checks no query's number (`GameAnswer` takes none).
  `script::tests::judgement_day_s_game…` (run only with the installation staged) failed on `master`
  already: E12 T14a's state hash v34 (#1575, the quests' block) moved the game's final hash from
  `0xf52eed3082ca9bf6` to `0x278e848b4b4d332a` (128 commands, day 8, as before): re-pinned in the
  test and both game files' headers after the window file's run (`h3play.py run`, xdotool and
  x11-utils installed: the same hash, every frame read back exact).
- **The runner** (`judgement-day.online.sh`, `DROP` 5): Blue drops on day 5 in its turn and
  re-joins at once (`re-joined after message 349: 4 since`); both reports end with their records
  the server's from message 1 (Red 633 messages, Blue 612, about 260 KB each, under the server's
  512 KiB bound) and the counts lines of T4b unchanged; the server's journal holds Blue's `Back`.
  PR #1587.

### M8 T5a — the window on a connection (2026-12-09)

- **The cut** (design §8.19): T5 cut in three by the user at its start (T5a the window on a
  connection, T5b the others' moves live, T5c the server's clock, a re-join and the record, the
  window's run against a server); **the queries asynchronous now** (offered: a blocking round
  trip; the user: latency hiding perhaps later); battles in the window over the wire T6's, a stub
  meanwhile. The original data staged at the session's start (the PC leaving); the user's local
  repo level with GitHub (T4c merged), nothing unpushed.
- **Built** (the map client only): `Host::send` and `Host::answers` (the in-process host answers
  at once); `Remote`'s outstanding queries in order, their answers taken off every read (`came`),
  a rejection numbered as the first answering it, sent again after a re-join; `Seats::ask` (sent
  once, the host's frames folded at each later ask, an answer dropped once its player commanded
  since); the window's `Session::moves` and `offer` answered later (`None` outside), `waited` and
  `Ended::Waits`, the run loop's End Turn split in two (asked, then answered) and its wait capped
  at 10 ms while a question is open; the town screen's hall click held for its offer
  (`Dialog::waits`); play's `Viewed` generic over the host with `Hosting` (the hot seat's own
  reads; a server's: SoD, no Save, no Restart, the first legal answer as the default);
  `play::online_viewed` and `online_in_window`; `remote::ruleset`; `h3-map-view connect --window`
  with play's window flags. `MCL-STUB-33` (the window's battles over the wire, T6).
- **Tests:** loopback (`remote/tests.rs`): two queries sent, a third waited for between them takes
  its own answer and theirs come in order; an ask after the seat's End Turn drops the earlier
  answer and is sent again (no moves out of its turn); the options. Play's: a server's view asks
  its reach and the hall's offer without waiting, waits through Blue's turn after its End Turn and
  takes its next day in place (day 2); the in-process host answers at once. h3-map-client's
  loopback tests and the new ones green.
- **The window's run** (by hand under Xvfb, xdotool installed; not kept: T5c makes it a runner):
  a local `h3-server` (the runner's `[[host_rules]]`, seeds pinned), Red's `connect --window
  --upload … --computer 2 --measure 150`, Blue's plain player to day 1. Red's report: the reach
  given (42 tiles), a walk of 8 tiles, Darkhold's town screen and its hall (the offer over the
  wire), End Turn waiting through Blue's and Purple's turns, Red's day 2 in place; Red's record
  the server's (messages 1 to 58). The hot seat's window game run again (`h3play.py run`): 128
  commands, day 8, the pinned hash, all 16 views' frames read back exact. PR #1593.

### M8 T5b1 — the others' turns grafted live (2026-12-10)

- **The cut** (design §8.20): T5b cut in two by the user at its start (T5b1 the others' turns
  grafted live, T5b2 a seat joined in another's turn and the waiting view's input, each its own
  pull request, the map client only); the user's addition at T5b1's end (asked: a hero out of
  sight at the view's start has its walks left out, MCL-Q53 (c)): **T5b3**, the heroes sighted
  while the view waits added to it, its own task next (`MCL-STUB-34`). The original data staged
  at the session's start (the PC leaving); the user's local repo level with GitHub.
- **Built** (the map client only): `timeline::grows`, `Loop::grow_turns` and
  `Replay::grow_turns` (an open turn grown: its walks and close; the turns after it), the grafts
  kept by turn (`Mark`) and checked by a computer's turn before each part (`AiTurn::grafts`,
  `begun`, `taken`; `steps_from` shared with a walk's start), a step the last while the next ones
  are held; the window's End Turn split in three (asked; waited at each pass; what came grafted:
  `grafted`, its vanished turns, a report line per graft), `Ended::Grew`, play's `Viewed::told`
  (the seat's last message's number at the last read).
- **Tests:** the timeline's (`timeline/tests/computers.rs`, on `ai-walk`): a turn grown at 2000
  walks on from there, nothing before, and ends as the whole turn does; known from 0 it shows
  alike; a replay grown as it runs and again after a restart shows the same changes (found the
  last step's look-ahead); grown under an earlier walk and from none; closed alone at its graft;
  a turn not open appended; what grows a turn (another hero's walk, fewer walks, another player's
  turn: none). Play's loopback test: Blue's walk makes Red's waiting view say `Grew`, then
  `Waits`. The client workspace's `check.sh` green (coverage 100 % of the pure crates).
- **Found by the run** (design §8.20, by hand under Xvfb against a local server, the screen
  recorded at 25 fps): another's turn that closes with no walk the viewer saw leaves the record's
  turn list, so the viewer's own day was taken for the open turn grown (the computer's screen
  stayed, the date's window on it): `grows` checks the player, the window closes such a turn once
  a turn after it came (`vanished`). Then Blue's walk in sight plays live on the computer's screen
  (its crest, the hourglass), Red's day 2 in place after it; a hero out of sight at the start
  walks unseen (T5b3). PR #1603.

### M8 T5b3 — the heroes sighted while the view waits (2026-12-10)

- **The cut** (design §8.21): the user's addition at T5b1's end, kept whole by the user at its
  start (offered: the record and the timeline first, then the window's graft; or the window's
  graft alone). The original data staged at the session's start (the PC leaving); the user's
  local repo behind GitHub by T5b1's merge, nothing unpushed.
- **Built** (the map client only): `engine::played` folds another player's `HeroSighted` into a
  look (`seen_heroes`, the viewer's reveals' too, kept by record id), keeps a step of a hero the
  start does not show when it has one (`OtherWalk::came`), its loss by its type
  (`OtherEnd::gone`); `turn::record_walks` carries the look (`Steps::came`, the walking heroes'
  facings by record id) and `End::gone`, paint `NextTurn::gone`; the timeline's `Loop::came`
  (the standing hero of its type, else the look added by `Loop::see`, which now gives the index
  standing there), `computer_playable` and `changed` (`gone` by the types standing).
  `MCL-STUB-34` lifted; MCL-Q53 (c) left only for a hero whose type the record does not tell.
- **Tests:** the record's (`tests/engine.rs`): a hero sighted in Blue's turn walks with its look
  over two commands and is lost by its type at its move's end, one lost without a step by its type
  before Red's next table, one whose type is not told left out; the walks' (`turn/tests.rs`): two
  such heroes' looks, facings and losses; the timeline's (`timeline/tests/computers.rs`, on
  `ai-walk`): the walk adds its hero as it begins (the mouse-over's facts too), the next walk
  finds it standing, the map's heroes stay, a loss by type leaves it. The client workspace's
  `check.sh` green (coverage 100 % of the pure crates).
- **Run by hand** (under Xvfb, xdotool; not kept): a local `h3-server` (the runner's
  `[[host_rules]]`), the map written from `seq-seat-sight.toml` as it is (Blue's hero on 13,12,
  out of Red's sight), Red's `connect --upload … --window --measure 60` with its End Turn by keys,
  Blue's headless `--script` (to 8,12 and back, End Turn). Red's report: End Turn at 7928 ms,
  Blue's open turn grafted at 7960 (no walk yet), `colour 1: 1 walks, open` at 8103, Red's day at
  8232 (before T5b3: 0 walks, the turn closed unseen). The screen recorded at 25 fps: the
  computer's screen with Blue's hero coming out of the fog at the edge of Red's sight, walking
  west to Red's hero and back, Red's day 2 in place; Blue's hero then stands at the last tile Red
  saw it on, under the fog's fringe (MCL-Q44 (b), as for any hero walking out of sight).
  `h3map.py drawn`: 56 situations and the sequences, 0 different. PR #1609.

### M8 T5b2b — the original's waiting turn read (2026-12-10)

- **The cut** (design §8.22): T5b2 cut in three by the user at its start (the agent's offer:
  T5b2a the join's view at once, T5b2b the reading, T5b2c the input built; a and b this session,
  each its own pull request). The original data staged at the session's start (the PC leaving);
  the user's local repo level with GitHub (d4e200b).
- **Read** (`Heroes3.exe`, docs only): the adventure manager's gate before its input
  (`adventure_input_gate` 0x408860; `no_human_above` 0x4CEC50, the last human's machine plays the
  computers); the network messages' handler at vtable +0x18 (`network_message` 0x405E30, renamed
  from `network_map_redraw`: its dispatch, the turn's start 1016 and its chat line); the not-here
  flags of `adventure_click`, `tile_click_path`, `adventure_command`, `adventure_key_down` and
  `hero_select`'s b; `panel_right_click` 0x402E70 by its calls; the controls disabled on such a
  turn (`covered_view_redraw`, read before); `remote_turn` 0x691209 is the computer's autoplay of
  the viewer's turns (the cheat), not a network flag. `structs.toml`'s +0xE1.
- **Questions:** MCL-Q101 (Next Hero puts the other player's next hero into the viewer's
  selection), MCL-Q102 (the chat over the server). The screens' own gates (the hero screen, the
  town screen's controls) left to T5b2c's start. `scripts/exe.py check` agrees.

### M8 T5b2a — a seat joined in another player's turn (2026-12-10)

- **The cut**: T5b2's first part (design §8.22's cut, taken by the user).
- **Built** (the map client only; design §8.23): `play::view_due` and `view_opens` (a server's
  seat's view opens once the game runs, at once in another player's turn, in its own once its
  `GameTurn` came, never before the game started); `Viewed::waits` and `told` set from the start;
  `window::Session::waits` (the window waits from 0, a report line). Found by the run by hand:
  `Seats::play` waits for its seat's `GameTurn` after a command's events (`owes_turn`,
  `TURN_FRAMES`); before, a window's walk over the wire could end its view ("the turn's time ran
  out").
- **Tests:** play's loopback test `a_seat_joined_in_another_s_turn_opens_its_view_at_once`: Blue's
  view due in Red's turn, `view_opens`' four cases, Blue's record starting in Red's open turn
  (`Played::waits`, one turn), its first turn coming as `Again`, its walk leaving its turn known
  (`legal` told), its End Turn waiting. The client workspace's `check.sh` green.
- **Run by hand** (design §8.23): two windows against a local server, Red and Blue by keys. Blue's
  view opened in Red's turn, and Red's walk into its sight played live. Blue's first turn came in
  place, Red's day 2 after Blue's End Turn. Both records the server's.

### M8 T5b2c1 — the waiting view's map input (2026-12-10)

- **The cut** (the user at T5b2c's start): four parts, the agent's offer taken; MCL-Q101 (b) (Next
  Hero the viewer's own), MCL-Q102 (a) (the chat over the wire, its own part T5b2c4 after T5b2c3,
  the agent's offer for its place taken). The original data staged before the PC left.
- **Read** (design §8.24): `view_mouse_tile` 0x40DEB0 whole (the cursor on another's turn: a town
  of a human here the town's, its action 3 or 5 by the screen player's selected town; a hero only
  of the current player's here, never on another's turn; the level test of the screen player's
  selected hero).
- **Built** (the map client only; design §8.24's table): `Hosted::others` (set for a server's
  session: `window::Session::online`); `Draw::waiting` and `Live::waiting` (no shield, no busy
  cursor); `Loop::wait_act`, `wait_idle`, `over_map_waiting`, `wait_click`, `wait_hero_slot`,
  `wait_town_slot`, `wait_next_hero`, `wait_choose_hero`, `wait_choose_town`; `WAITING_OFF` (the
  four buttons, their clicks and keys); `Hover::waiting_cursor`, `Hover::town_door`; a box or a
  hosted dialog holds the turn; the walker's seen steps keep the cursor. `MCL-STUB-35` (the screens
  a click would open on such a turn, T5b2c3's).
- **The inbox, two items:** `GameQuests` (protocol v136) numbered by `hot_seat::number` and folded
  by the seat and the record player's reader (before, the connection's reader dropped it and the
  next frame's number broke the sequence; test `a_seat_takes_its_quest_log_whole`); Judgement Day's
  window file run again with the installation (E09 T88's game state hash v49).
- **Tests:** `timeline/tests/waiting.rs`, seven tests (design §8.24). The client workspace's
  `check.sh`.

### M8 T5b2c2 — the screens' own gates read (2026-12-10)

- **The cut**: T5b2c's second part, kept whole by the user at its start (one docs pull request).
  The original data staged at the session's start (the PC leaving).
- **Read** (`Heroes3.exe`, docs only; design §8.25): `player_is_human_both`'s callers in the hero
  screen (`hero_screen_show`, `hero_screen_refresh`, `hero_screen_proc`'s pick-ups), the creature,
  level-up and exchange dialogs, and the town screen (the Marketplace, `town_garrison_click`'s
  modes, the hall, Mage Guild, Blacksmith, Shipyard, Tavern, hire and Castle Gate dialogs); the
  network's messages while a screen runs: the network listener (`network_listener` 0x5537A0,
  `network_listener_set`, `_hold`, `_held`, `_init`; the adventure manager's, the town screen's and
  the exchange screen's own), every dialog's hold (`dialog_construct`, `dialog_destruct` 0x41B120),
  the dialogs' procedures reading the network on, a kept message closing the dialog, the view and
  the minimap not drawn while held, the adventure manager answering a held message
  (0x408850). §8.22's list of the kept messages corrected in `network_message`'s entry (1016 is
  answered; 1019, 1020, 1064, 1076, 1078 kept; 1064 the meeting, 1071 a chat line).
- **Questions:** MCL-Q103 (the trades and changes the original leaves open on another's turn: the
  Artifact Merchants, the Freelancer's Guild, the University, the Skeleton Transformer, a
  combination's assembly, the backpack's arrows), MCL-Q104 (a kept message closes the screen,
  against T5b2c1's hold); both answered by the user the same day, the recommendations: (a) the
  windows open, their changing controls disabled; (b) the kept ones close the screen, the walks
  wait and play after. `scripts/exe.py check` agrees; `cited` finds every address covered.

### M8 T5b2c3a — the hero screen on another player's turn (2026-12-10)

- **The cut** (the user at T5b2c3's start): three parts, the agent's offer taken (design §8.26):
  c3a the hero screen, c3b the town screen, c3c a kept message closing a screen (MCL-Q104 (b)).
  The original data staged at the session's start.
- **Built** (the map client only; design §8.26): `Loop::wait_click` and `wait_hero_slot` ask the
  hero screen on another's turn (`HeroAsked::waiting`); `hero_play::Fixed::waiting` and
  `hero::Screen::waiting` (the refresh's disabled items, `Open::moves_artifacts`, the army's
  presses nothing, a worn combination's right press its description); the close on such a turn
  passes no `after`. `MCL-STUB-35` narrowed to the town screen. Read for it: the buttons' enable
  (`dialog_item_enable` 0x5FE940, the state 0x20) and `ItemAtPosition` 0x5FF3E0 (skips 8 and
  0x1000, not 0x20).
- **Tests:** one in `timeline/tests/waiting.rs`, one in `tests/hero.rs`; two `HeroAsked` literals
  in `timeline/tests/notices.rs`. The client workspace's `check.sh`.

### M8 T5b2c3b — the town screen on another player's turn (2026-12-11)

- **The cut:** kept whole by the user at its start (the agent offered two parts: the screen and
  its garrison, then the buildings' windows). The original data staged at the session's start.
- **Read for it:** `town_garrison_click`'s six tests of the turn (0x5D4DBA, 0x5D4E69, 0x5D4F43,
  0x5D4FC5, 0x5D4FF1, 0x5D5032) all jump to 0x5D5112: no click's end; `hall_dialog_fill`'s paid
  set by `current_player` (0x46175D): MCL-Q105.
- **Built** (the map client only; design §8.27): `Loop::wait_click` and `wait_town_slot` ask the
  town screen (`TownAsked::waiting`); the window sends no `Open` then and closes with no `after`,
  `select` or level-ups; `Screen::wait` (the garrison's moves, Space, the Marketplace, Build, the
  book's offer, Buy, the Transformer's controls), `creature::Open::wait`, `played::hire` and
  `recruit::open_waiting` (a hire read-only from the view), `Recruit::open_waiting` (its close its
  own). `MCL-STUB-35` lifted.
- **Tests:** eight new and one extended (design §8.27); a `TownAsked` literal in `timeline/tests/notices.rs`. The
  client workspace's `check.sh`.

### M8 T5b2c3c — a kept message closes the screens and boxes (2026-12-11)

- **The cut:** kept whole by the user at its start (the agent offered two parts: the hosted
  screens, then the map's boxes with the run by hand). The original data staged at the session's
  start; the VM restarted during the setup's baseline (CI's green run on `master` stood for it).
- **Built** (the map client only; design §8.28): `window::KeptMessage` and `Session::kept`
  (play's `Viewed`: the game's end, a battle of the viewer's, its next turn, the player in turn
  handed over since the view last waited, `kept_of`; `Viewed::humans`); the hero screen's and
  the town screen's passes read it on another's turn and close with their cancel
  (`HeroScreen::tick` through `failed`; `town_play::Hosted::cancel`, `compose_shown` for the fade
  of the town without its windows; the model's `Screen::cancel`); play's `Watched` and `Reader`
  wrap the host's system options and Save's screen; the map's notice boxes close at a kept
  message (`Hosted::kept`, `Replay::keep`, `Loop::keep`; the window asks while a box shows).
- **Tests:** five (design §8.28). The client workspace's `check.sh`; `h3map.py drawn` (the town
  screen's drawing moved into `compose_shown`).
- **Run by hand** (design §8.28): two windows against a local server; the town screen with the
  creature dialog over it, the hero screen with its book and the kingdom overview's notice, each
  opened on Blue's turn, each closed at Red's next turn; both records the server's.

### M8 T5b2c4a — the original's chat read, and its wire (2026-12-14)

- **The cut:** T5b2c4 cut in two by the user at its start (the agent offered three: the reading,
  the wire and the window apart): T5b2c4a the reading and the wire (this, one `cross-lane` pull
  request), T5b2c4b the window. The original data staged from the user's PC at the session's
  start.
- **Read** (design §8.29; `docs/exe/map.toml`, 19 entries new or amended): the adventure chat
  edit (Tab, Esc, Enter, F1 to F8; the map's keys off while it has the focus), `typed_text_command`'s
  source, `chat_send` (the lines shown and sent, the whisper's and the ping's), `chat_received`,
  `chat_message` (a system line), the network manager's ping and its answer; `network_message`'s
  1004 (the chat line) and 1071 (a system line, not chat) corrected; `edit_character_allowed`'s
  value is the key's scan code.
- **Built** (protocol v140; `cross-lane`, the server lane's crates): `ClientMessage::Say`,
  `ServerMessage::Said`, `Refusal::BadLine`, `wire::LINE_CHARS` and `is_line`;
  `session::game::chat` (`GameSession::say`); the battle session's and `h3-server`'s unbound
  connection's `NotSeated`; the map client's `Remote::say`, `Remote::heard` (`Heard`).
- **Questions:** MCL-Q106 (the ping), MCL-Q107 (the names a line shows).
- **Tests:** design §8.29. The server's scoped verify, the map client's.

### M8 T5b2c4b — the chat in the window (2026-12-14)

- **The cut:** kept whole by the user at its start (the agent offered two: the local chat, then
  the wire); MCL-Q106 answered (b), MCL-Q107 (c). The original data staged from the user's PC at
  the session's start.
- **Recorded** (design §8.30): `chat-typing` (the edit's keys, a line, a cancel, an empty Enter, a
  whisper, the ping) and `chat-expiry` (a line's 20 s, three drawn together leaving 10 s apart), a
  hot seat's sound runs; the harness's keys widened (Tab, BackSpace, Delete, F1 to F8, the letters
  and digits). Both exact (every frame, the timelines, the samples). A first recording's Enter on
  the map moved the view: MCL-Q108.
- **Built** (design §8.30's table): the chat's lines (`clock::Said`, `Line`, the 10 s more), the
  chat edit in the timeline (`Action::Tab`, `Text`, `Caret`, `Whisper`; `Loop::chat_act`, the
  hints off), the lines typed kept for the window (`Loop::typed`), the lines from outside
  (`Loop::hear`, `Replay::hear`), the idle redraws on another's turn in a server's view, the key
  table's chat context (`h3_ui::keys::Command::shadows`, additive), the layout's `[chat_edit]`,
  the window's text input and the session's `say`, `heard`, `humans`, `chat_samples`, play's
  `Hosting::say`, `ping`, `heard` and the turn's line, `Remote::ping`, `pinged`. `MCL-STUB-36`.
- **Tests:** design §8.30. The client workspace's `check.sh`; `h3map.py drawn`.
- **Run by hand** (design §8.30): two windows against a local server, the chat both ways, the
  whisper, the ping and the turn's line.

### M8 T5c1 — the server's clock in the window (2026-12-14)

- **The cut:** T5c cut in three by the user at its start (T5c1 the clock, T5c2 a drop and re-join
  in the window, T5c3 the runner); a level-up's own time with T6's battles (`MCL-STUB-37`). The
  original data staged from the user's PC at the session's start.
- **Built** (design §8.31): the game's clock from the lobby's list (`ListGames` before the ask;
  `Remote::clock`, `turn_ms`); the view's limit; a waiting first view's timer started at its turn;
  the timer placed by the server's time left at its start (`Seat::clocked`, `Kept::clocked`,
  `Session::turn_left`, `Loop::timer_left`, `Replay::timer_left`, `TurnClock::lefts`); an expiry
  each turn (`TurnClock::expiries`, the loop's `expired_now`, the window's expiry looked for again
  once the turn runs); the heard lines kept for the window's check (`ChatStart::heard`, T5b2c4b's
  gap); `cross-lane` (the user's consent): `h3-protocol`'s session tells no clock to a viewer before
  its snapshot (a timed game's records began with a `GameClock`, which the window refused).
  `MCL-STUB-37`.
- **Tests:** design §8.31. The client workspace's `check.sh`; `h3map.py drawn`; `h3-protocol`'s
  and `h3-server`'s tests.
- **Run by hand** (design §8.31): Red's window idle against a local server in 1-minute turns,
  three expiries, the next turns' timers at the server's time left, every frame exact, the
  headless check all the same, the record the server's.

### M8 T5c2 — a drop and re-join in the window (2026-12-15)

- **The cut:** kept whole by the user at its start (offered: by where the drop lands, or the
  mechanics first). The original data staged from the user's PC at the session's start.
- **Built** (design §8.32): the drop the seat's own (`Remote::plan_drop`, the dial kept as
  `Redial`, `Online::dropped`; the headless session's `dropped` retired); the window's drop at its
  main loop's pass (`Session::dropped`, `Hosting::dropped`, `Viewed::dropped`), what was missed
  folded at once, the time left after the re-join reported (the running timer not placed again:
  both clocks run through a drop); `connect --window --drop`; a record the server cut while away
  refused at the window's re-join (`Seats::first`, `MCL-STUB-38`).
- **Tests:** design §8.32. The loopback module, play's two drop tests.
- **Run by hand** (design §8.32): Red and Blue in windows, 1-minute turns, both `--drop 2`: Red's
  drop in its own turn (time left 59 832 ms after it), Blue's while waiting; both lived on to day
  3, every frame made afresh the same (the records' check not reached: the headless check failed
  first; the loopback tests check them). **Found:** two older defects of
  the window's headless check on a server's view with a long human turn (a view opening waiting:
  the scenario's message at 20 ms; the turns told after a waiting End Turn grafted at its
  millisecond) and one of the window's start (no ping answered while it loads: `IdleTimeout`
  with two windows loading on two CPUs); in the lane's queue.

### M8 T5c's check — the window's check over a long human turn (2026-12-15)

- **The cut:** the agent's addition (T5c2's "Found"), taken before T5c3 by the user, the three
  defects in one pull request. The original data staged from the user's PC at the session's start.
- **Found** (design §8.33): the two defects of the check one (the replay's grafts not in the
  window's start, so the headless check closed another human's turn at once); the third the
  server's idle timeout against an idle window (no message for 300 s), not the load (an error
  drops the window's report: the "before its view opened" of §8.32 was its end).
- **Built** (design §8.33): `timeline::Grafts` in `Hosted::grafts` (`Loop::start` takes them,
  `Loop::grafts`, `Replay::grafts`; the window keeps them after each `grow_turns`); the seat's
  keep-alive (`Remote::put`, `keep_alive`, `KEEP_ALIVE` 60 s, *provisional*).
- **Tests:** design §8.33. The client workspace's `check.sh`.
- **Run** (design §8.33): two idle windows for 330 s, every frame exact, the headless check all the
  same, both records the server's, neither seat closed; with T5c2's drops too.

### M8 T5c3 — the runner (2026-12-15)

- **The cut:** kept whole by the user (offered: (a) the runner with Red's window idle, (b) Red
  played by keys). The original data staged from the user's PC at the session's start; `master`
  54ebd1b (#1680 and #1681 merged before the session).
- **Built** (design §8.34): `clients/map/games/judgement-day.online.window.sh` and Red's command
  file `judgement-day.online.window.txt` (a refused key's step, a walk by two clicks, a key's step,
  a chat line, End Turn by keys on day 1; the drop and the expiry on day 2; quit on day 3);
  `h3play.py run --connect` and the verb `type`; the headless seat's `heard from player …` lines
  (`connect::tell_heard`). **T5c done, and with it T5.**
- **Found:** the connected window opens black while the server waits for the other humans: the
  command file awaits the view's frame; a date pixel white on day 3 is white on day 1 too: each day
  awaited by a pixel of its own (TRAPS, "Driving the window under Xvfb").
- **Tests:** design §8.34. The client workspace's `check.sh`.
- **Run** (design §8.34): every expectation met (every frame exact, the headless check the same,
  both records the server's, the drop, the expiry, the chat heard, the journal's commands).

### M8 T6a — the seat's own battle in the window (2026-12-15)

- **The cut:** T6 in three by the user (T6a this; T6b two humans' battle, a computer's attack on a
  waiting seat, the clocks of battles and level-ups; T6c Auto Combat, `cross-lane`). The PC away at
  the session's start (the bridge not connected): no original data staged; the build and the
  loopback tests first, the window's run once the data could be staged (the user). `master`
  a437253 (#1683 merged before the session).
- **Built** (design §8.35): a server's battle holds no clock, the turn's time it took given to the
  view at the return (`Session::battle_ran`, `Replay::timer_ran`, `TurnClock::ran`); a turn run out
  in the battle lives on in the view (the expiry's box next); the return waits for the seat's
  `GameTurn` (`Seats::await_turn`); the battle's targets asked without waiting (`Fight::queries`),
  `Remote::wait` ending at an answer; the loopback host's battle computer and clock
  (`uploaded_pair`, `Loopback::elapse`). `MCL-STUB-33` narrowed to T6b's battles.
- **Found:** the three of design §8.35 ("Found by the loopback tests"); T4b's two loopback
  battles hung once the targets went without waiting (an answer was waited past); the window's
  first run hung at the battle's first turn: an unattended `connect --window` plays its battles by
  hand (`connect --pressed` added). The PC came back mid-session: the original data staged then
  (read-only access to the repo's `original-data` asked, the session's folders not connected).
- **The runner** `clients/map/games/battle.online.window.sh` (design §8.35): Red's two battles in
  its window against a server, the second's minute run out in it. Passed: every frame exact, the
  headless check the same, both records the server's.
- **Tests:** design §8.35. The client workspace's `check.sh`; `h3map.py drawn`.

### M8 T6b1 — the computer's attack on a waiting seat (2026-12-15)

- **The cut:** T6b in three by the user (T6b1 this; T6b2 two humans' battle in both windows with
  the chess clocks; T6b3 a level-up's own time and the wait for another's, `MCL-STUB-37`). The
  original data staged before the PC left; `master` c3ec123 (#1691, T6a, merged before the
  session).
- **Read:** `sub_4AEB50` (the network branch for a defender elsewhere): it sends the battle as
  message 1005 and draws nothing; the defender's handler of 1005 not read, its view built as a
  one-human game's (no box, no cover), *provisional* (design §8.36). Nothing odd: no question.
- **Built** (design §8.36): the box-less defended battle (`Defend::told` none, `Defend::moves`:
  the battle mid-walk, its hero walking on; `Mark::defended`); its end the host's after the battle
  (`add_defended`, `Hosted::defends`); the beaten hero off the view's list (`Loop::leave_list`);
  the record's `Defended::walk`, `moves`, `turn`; `paint::live_turns` laying a server's view's
  defended battles, `paint::live_defended` their ends; the window's graft loading the battle's
  first frame, its return laying the end out and asking the defender's level-ups untimed; the
  session waiting for the battle's `Snapshot` (`await_opening`), its ending events
  (`await_end`) and a levelling seat's `GameTurn`; the loopback host's `uploaded_alone`.
  `MCL-STUB-33` narrowed to T6b2's battle; `MCL-STUB-39` (an attack with no walk of its hero's
  last).
- **Found:** design §8.36: the server's computer attacks from beside with a command of no step
  and walks on after its win; the walk's battle and its rest in different grafts (the check's
  mark); the battle seat's end before the map's ending events (a level-up laid out from a record
  that did not hold it yet: a loopback test failing once in two); the runner's first try, a battle
  over before the view hosted it (Red's 50 Pikemen dead before they acted: the view hosted it all
  the same; two stacks of 60 since, so that the server waits for Red's side).
- **The runner** `clients/map/games/defend.online.window.sh` (design §8.36): Red's waiting window
  against a server, Blue the server's computer attacking Red's hero on its first turn. Passed
  (twice; the final code's run): 94 frames, every one exact, 103 made afresh the same, the headless
  check the same (96 changes); the battle told with its walk at 7 652 ms, hosted at 8 102 ms (247
  frames, closed: the attacker's victory), its end laid out (won by 0, no level-up, one hero off),
  the view waiting on, Red's next turn at 8 108 ms; the record the server's (messages 1 to 62); the
  journal: Red's End Turn once, Blue's three moves (the third the attack), four battle commands of
  Red's pressed and three of the computer's for Blue, Blue's level-up, its walk on after the battle
  and its End Turn. Each run's report has a no-op `a battle of the viewer's: the box closes` at the
  graft (§8.28's kept message, the battle held while the frame shown is a box's; inferred: one
  composed before the graft; the loop held no box there, nothing closed). T6a's runner `battle.online.window.sh` passed again (347 frames exact,
  both records the server's).
- **Tests:** design §8.36. Clippy and fmt; h3-map-view's and h3-map-client's tests; h3-map-view's
  coverage; `h3map.py drawn`.

### M8 T6b2 — two humans' battle in both windows, the battle's clocks (2026-12-15)

- **The cut:** kept whole by the user, one pull request (`cross-lane`, the user's consent: the
  battle client's host line); the clocks' shape the user's: warnings only (offered: warnings only,
  a visible clock, nothing). `master` d37c818 (#1697, T6b1, merged before the session).
- **Read:** nothing anew (survey §3, §6; design §5.32): the original has no battle clock, its
  warnings go into the screen chat (frozen in a battle), and no text of its says a battle's time
  ran out. No question raised.
- **Built** (design §8.37): `clock::points`, `DuelWarnings`, `DuelSaid`, `duel_text`, `OWN_KEYS`
  (h3-map-view); `Hosted::say`, `Battle::host_line`, `Player::sample` (h3-battle-client) and
  `Logged::Line` (h3-view), the client lane's inbox told; `Session::side_clock` and `SideClock`,
  `battles::Served` and the host pass at the host's time, `audio::Library::sample` (the window);
  `Viewed::side_clock`, `stamp`, `Kept::duel`, `Hosting::battle_base` (play); the own text
  `map.clock.battle-expired` (`clients/text/map/`). `MCL-STUB-33` lifted.
- **Found:** a clock told in a battle was never stamped (no `tick` while a battle is hosted: the
  resumed turn would have lost the battle's whole time); a run-out the server never tells (its
  computer's first command for the side ended the battle: the loopback test); the server resumes
  the turn's timer at the battle's end, the result window's time counted (the runner's first try:
  26 s of it; the server lane's shape, in M8's review list); T6a's runner's day-2 line bound to
  timing (the return read day 3's clock): a turn passed on in its battle takes its whole rest.
  The runner's run-out text first wrapped in the log's two entries: shortened.
- **The runner** `clients/map/games/duel.online.window.sh` (design §8.37): both seats in windows
  under Xvfb (Red's by keys, its battle by hand; Blue's pressed on a second display), a battle
  clock of 30 s + 10 s. Passed (the final code's run): Red 428 frames read back exact, 440 made
  afresh the same, the headless check the same (430 changes); the battle hosted at 7 828 ms (434
  frames, closed: the attacker's victory); in its log "14 seconds" 14 909 ms into the battle, "9"
  to "1 second" from 19 909 to 27 907 ms, the run-out's line at 29 679 ms; the turn's timer 47 836
  ms left at the return (4 213 ms of it run since the battle's end: the result window), End Turn at
  13 176 ms; record messages 1 to 26. Blue 778 frames exact, 789 afresh, 780 changes; the battle
  told on Red's walk at 7 544 ms, hosted at 7 794 ms (404 frames), its end laid out (won by 0, no
  level-up, one hero off), the view waiting on; its turn run out at 74 611 ms (the expiry's box);
  no line in its battle's log; record 1 to 21. The journal: Red's two steps, one battle command of
  the server's for Red, one of Blue's own, Red's End Turn, Blue's ended by the server. Run again:
  T6a's `battle.online.window.sh` (344 frames exact; day 2's battle 14 592 ms, the turn passed on)
  and T6b1's `defend.online.window.sh` (95 frames exact, the record 1 to 62).
- **Tests:** design §8.37. Clippy (the four crates, all targets) and fmt; h3-view's,
  h3-battle-client's, h3-map-view's and h3-map-client's tests; `h3drive.py drawn`.

### M8 T6b3 — a level-up's own time and the wait for another's (2026-12-16)

- **The cut:** kept whole by the user, one pull request (offered: two, whole); the shapes the
  user's: the own level-up's warnings in the adventure screen's chat (offered: chat warnings,
  nothing shown, a visible countdown), the wait as the original's (offered: as the original's, a
  chat line, the wait cursor). `master` 2dc8704 at the start, 0692fda (#1706) merged in.
- **Read** (design §8.38; `docs/exe/map.toml`, ten new entries): `adventure_battle` 0x4AE3DA, the
  attacker's machine's wait for a network defender's level-up: `network_wait_dialog` 0x556AB0,
  `network_wait_run` 0x556BA0 (GENRLTXT 472 over a creature drawn from the clock-seeded game
  generator, `random_between(0, 111)` but 54 and 55), its layout (0x490A90, 0x554C30, 0x554B30),
  draw (0x490820, 0x554E90, 0x554CF0), step (0x554E10: every 200 ms) and procedure (0x556C20:
  message 1011 closes it). `MCL-Q109` (the generator reseeded from the clock), built as the
  original's meanwhile.
- **Built** (design §8.38): the loop's turn's timer held and placed (`TurnClock::holds`,
  `Loop::timer_hold`, `timer_resume`), a heard warning's sound, the wait's box (`WaitBox`,
  `Fight::defender_wait`, `Told::Wait`, `WAIT_STEP`), the host's closes (`timeline/hold.rs`:
  `level_out`, `wait_end`, `level_open`, `wait_open`), `Hosted::outs`, `waited` (h3-map-view);
  `ui::Draw::Placed` (h3-ui); `Session::level_clock`, `turn_held`, `level_wait`, `level_open`, the
  window's `level_pass`, `laid_after`, `wait_creature`, `Painter::wait_box`, `Seats::owes`,
  `owes_turn` without a waiting seat, play's wait refusal (h3-map-client); the catalogue's
  `map.wait.level-up` (GENRLTXT 472). `MCL-STUB-37` lifted.
- **Found:** the attacker's view broke at the return (no `GameTurn` while the game waits:
  `await_turn` failed after a silence, the turn taken for passed); the hot seat's seats tell
  `waits` too; a defended battle needs its attacker's walk in sight (`MCL-STUB-39`: the runner's
  first try); the run-out's events and its `GameTurn` in two reads took the turn for passed (the
  runner's second try: the expiry's box, then an End Turn of the view's); the dialog's creature
  drawer cut and misplaced the wait's creature (the runner's third try).
- **The runner** `clients/map/games/levelup.online.window.sh` (design §8.38): 1-minute turns, a
  level-up's time of 20 s (`level_up_ms = 20000`, the server's default 60 s), both seats in
  windows, pressed. Passed (the final code's run): Red 604 frames read back exact, 623 made afresh
  the same, the headless check the same (606 changes); the Peasants' battle hosted at 3 927 ms
  (128 frames), the turn's timer held then; the level-up's nine warnings from 11 347 ms ("9
  seconds") to 19 411 ms ("1 second"); its run-out at 21 548 ms closing the dialog with the
  server's offer 1, the timer running again with 47 692 ms left; the duel hosted at 33 478 ms (65
  frames, the defender's victory), 35 784 ms left at the return, the wait's box shown then
  (`cpliza.def`), the timer held; the wait ended at 49 544 ms, the timer running again with its
  35 784 ms; End Turn at 60 593 ms; record messages 1 to 46. Blue 879 frames exact, 889 afresh,
  881 changes; the battle told on Red's walk at 42 503 ms, hosted at 42 753 ms (67 frames), its
  end laid out (won by 1, one level-up, one hero off), the level-up asked; its nine warnings from
  48 628 ms to 56 624 ms, its run-out at 58 632 ms (offer 0); its turn run out at 130 000 ms;
  record 1 to 30. The journal: Red's three steps, its battle and the system's for the Peasants,
  the system's two default answers, Blue's one battle command between Red's attack and the
  system's answer of Blue's level-up, Red's End Turn, Blue's ended by the server.
- **Tests:** design §8.38. Clippy (the map client's crates and h3-ui, all targets) and fmt;
  h3-ui's, h3-map-view's and h3-map-client's tests; h3-map-view's lines and regions 100 %.

### M8 T6c — Auto Combat over the wire; Quick Combat as the original's mark (2026-12-16)

- **The cut:** kept whole by the user, one `cross-lane` pull request (offered: two, three,
  whole); the shape the user's (the queue). `master` 4f9cbdf at the start. Built in four stages
  (*provisional*): the reading and design, the engine, the wire and the server, the client.
- **Stage 1, the reading and the design** (design-m8 §8.39; `docs/exe/map.toml`: six entries
  amended, two new). Read: a hidden battle's every stack plays itself (`stack_automatic`
  0x474BF0, `active_stack_automatic` 0x474BA0, the computer's action 0x477EE0); a human's hero is
  cast for whatever Combat Auto Spells (`ai_hero_cast_turn` 0x422E5E); the question and the offer
  are asked of a human's side by its player alone (0x477F1F), each answer tested one way
  (0x477FBF, 0x4781F5: a deadline's 9999 retreats); the tactics flag clears a human's phase only
  in a shown battle (`battle_start` 0x462C76 to 0x462D0D); no sound, fade or music
  (0x462A78, 0x462F63), the result window over the map (`battle_end` 0x47780F), the aftermath
  unchanged; `battle_is_hidden`'s 158 sites classed (rules: the above and `battle_winner`
  0x4762F0); the setting's message 1009 (`system_options_run`, `network_send` 0x5545F0, the
  receiver 0x406283: the sender's record's +0xE4, nothing else). Decided: the player's setting
  and its command in `h3-game` (any time, not in `legal_commands`), the hidden rule GAM-BAT-017,
  GAM-BAT-009 and -015 amended (the human sides' retreat facts); protocol v146's `GameAuto`,
  `GameAutoAnswer`, `GameAsked`, `Bot::human`, the session's hidden step and its clocks; the
  client's `Remote::auto`, the setting sent where it differs, the hot seat's hidden battle, the
  window's question boxes and result window over the map; the runner `quick.online.window.sh`.
  New: `MCL-Q110` (a deadline's question retreats; building (a): a run-out answers Cancel),
  `MCL-Q111` (the human sides' retreat facts; building (a')), `MCL-Q112` (a quick combat's frames
  over the wire; building (a)).
  The user answered all three the same day as recommended: MCL-Q110 (a), MCL-Q111 (a'), MCL-Q112
  (a) (moved to `QUESTIONS-ANSWERED.md`).
- **Stage 2, the engine** (`cross-lane`: adventure, ai, town's tests, server's `h3-protocol` and
  `h3-server`, the clients' matches; design-m8 §8.39, "As built (stage 2)"). `h3-game`:
  `PlayerState::quick_combat` (off; `GameState::quick_combat`, `set_quick_combat`),
  `GameCommand::QuickCombat { on }` (the actor's own at any time while the game runs: `apply`
  passes the level-up's hold and checks no end for it; `UnknownPlayer`, `NotForSystem`,
  `GameOver`; never in `legal_commands`), `GameEvent::QuickCombatSet` (its player's alone),
  `GameObservation::quick_combat` (the viewer's own; a world keeps the viewer's alone),
  `GameEvent::BattleStarted::hidden`. `start_battle`: hidden when every human side's player has
  it on (GAM-BAT-017 new; GAM-BAT-016 amended as its no-human case), decided before the tactics,
  which a hidden battle keeps (GAM-BAT-009 amended); every side with a hero gets its retreat facts
  (GAM-BAT-015 amended, MCL-Q111 (a'); CPU-ANS-011's summary noted). Game state hash v50; replay
  format v41 (`<player> quick-combat on|off`); protocol v146 begun (the wire's mirrors: the
  command, the event, the observation's field, `hidden` with serde's default, the fold); the
  session's bounds count the command against nothing (its bound is stage 3's). Tests:
  `tests/quick_combat.rs` (out of turn, unchanged, the projection and the observation, the hash,
  the world; refused for an unknown player and the system, never listed), the level-up's hold
  (`level_ups.rs`), the game's end (`end.rs`), the hidden rule's table and its kept mark, a hidden
  battle of two humans ended by the simulation past round 30 beside the same battle shown going
  on (`battles.rs`), the phase kept in a hidden battle (`manage.rs`), the human sides' facts and a
  take-over's (`computer/battle/tests.rs`), the wire's mapping and fold (`h3-protocol`), the
  replay text (`h3-files`). The 183 golden adventure replays re-recorded from their commands (hash
  lines and versions alone), `h3-server`'s `tests/record.rs` pin. Bench (master `dddaeaf22`
  measured in the sandbox): `siege-towns-36` re-baselined, +274 % on master (3 154 983 → 11 792
  549 Ir: `computer::retreat_facts` 73 % of the siege's step, about 540 000 Ir a battle with a
  human hero, `start::valued`'s record of the player), the `random-play-*` workloads under +0.9 %;
  `fork-xl-144` re-baselined, −5.1 % on master (glibc's `_int_free` and `_int_malloc` −21.6 M after
  `PlayerState`'s field, its clone out of `AdventureEnv::fork` +1.8 M net; `fork-sea-xl-144` and
  `fork-meeting-xl-144` +0.46 % on master). Left: stage 3 (the session's hidden step, `GameAuto`,
  the run-out by `Decision::human`, the command's bound), stage 4 (the client; the pinned client
  hashes moved by v50 alone, the commands and days the same: `h3-map-client`'s `script::tests`
  `judgement_day_s_game_…` now `0x7bc8_3803_7422_29d9` and `the_town_game_plays_to_day_9_…`
  `0xc68e_e8ae_3f9c_aef2`, their window files to run again; every other client test passes).
- **Stage 2b, the facts at the host's decision** (the user, 2026-12-16, refining MCL-Q111;
  `cross-lane`: adventure, battle, ai's docs). Stage 2's facts at every battle's start cost about
  540 000 Ir a battle with a human hero, and every RL battle (the batches mark both sides human)
  paid for facts nothing there reads. `start_battle` back to `master`'s rule (a computer side's
  facts and question, `wanted` every side's); `GameState::battle_retreat_facts(&self, rules,
  player) -> Option<RetreatFacts>` (the side `player` owns in its battle: its hero's facts as the
  start computes a computer side's, a siege's town found by the battle's tile as `end_battle`
  finds it, `wanted` the battle's own; no state added); `h3_battle_ai::Decision::facts(self,
  RetreatFacts) -> Self` (the retreat test, the stack's and the hero's cast's, reads them in place
  of the battle's; `retreat::Asker` carries the `human` flag and the facts). Tests: the query (a
  computer side's facts the battle's own, a human side's battle default and its hero's by the
  query, a siege's town left out, a take-over's side neither), the decision (`tests/retreat.rs`:
  with the battle's default no question; with the facts the question and the offer, the same
  answers and draws as a battle keeping them, the hero's cast's too). GAM-BAT-015's and
  CPU-ANS-011's amendments rewritten, BAT-AI-024 names the builder; design-m8 §8.39 (as built 2b;
  `Bot::human` and `Local::auto_choice` pass the facts), MCL-Q111's refinement, the inbox notes
  (the town lane's dropped: its test is `master`'s again). `master` 883af0277 merged: T6c's wire
  is protocol v146 (E12 T31 and E24 M6 T5f2 took v144 and v145), three inboxes kept both entries.
  Bench (`master` 883af0277 in the sandbox): `siege-towns-36` back to `master`'s baseline, 3 155
  141 Ir against `master`'s 3 154 983 (+0.005 %); the twelve `random-play-*` within 0.005 % of
  `master`; `fork-xl-144` back to `master`'s baseline too (390 100 025 Ir against `master`'s 388
  300 025, +0.46 %; +1.83 % on the file, stage 2's −5.1 % not measured again). The 58 golden
  adventure replays with a human hero's battle re-recorded from their commands (hash lines alone;
  the other 125 unchanged).
- **Stage 3, the wire and the server** (`cross-lane`: server's `h3-protocol` and `h3-server`;
  the map client's `h3-map-client` `hot_seat::number`, one arm; design-m8 §8.39, "As built
  (stage 3)"). `master` 3cb54e8 merged first: #1717 took protocol v146, T6c's wire is **v147**
  (master's paragraph kept, T6c's after it; the ai lane's inbox kept both entries; game state
  hash v50 unchanged, master's 49 left as it was; `h3-game` 1 077, `h3-protocol` 287, `h3-server`
  206 tests passed on the merge, no replay moved). The wire: `ClientMessage::GameAuto { seq,
  cast }`, `GameAutoAnswer { seq, ok }`, `ServerMessage::GameAsked { n, seq: Option<u32>,
  question }` (`wire::game::GameQuestion::{Retreat {}, Offer { price }}`), `GameReject::
  QuestionOpen {}`, `NoQuestion {}` (`NotHost {}` existed, SetSpectators': reused, its doc
  amended). `session::Bot::human(state, ruleset, (side, facts), legal, asking) ->
  Result<Command, GameQuestion>` (`session::Asking::{Turn { cast, may_ask }, Answer { asked, ok
  }}`), by default `Ok(self.command(..))`; `h3-server`'s `ComputerBot::human`:
  `Decision::new(.., Sight::AllSeeing, ..).human().facts(facts)` whatever the offer's sight, the
  in-process host's `auto_choice` and `answered`. `session/game/auto.rs` (new): `Kept` by player
  (the battle, its facts from `battle_retreat_facts` at the host's first decision there, the
  default without a hero; `may_ask`; the open question with its message's number), dropped after
  every accepted command whose battle is no longer the player's or whose player is no human (the
  hand-over drops a question); `GameAuto` and `GameAutoAnswer` (`seat_auto`: unseated, resend,
  `NotStarted`, `NotHost`, `NoBattle` or `NoQuestion`, the question's gate, `NotYourSide`, then
  the choice tried as `tried` orders it: Defend, the side's legal commands but a retreat and a
  surrender, each by `apply_engine`, the bounds checked; the first accepted is the seat's
  numbered command); `GameSession::hidden` (`drive`'s step 4, after the run-outs: a hidden
  battle's human side to act without an open question, in a game with a computer, decided `Turn {
  cast: true, may_ask }` and played as `Actor::Player`, journaled `GameEntry::Command`; a question
  told `GameAsked { seq: None }`, no command, the drive goes on); `auto::run_out` (step 3 for a
  human's side with a computer: an open question's `Answer { asked, ok: false }`, `may_ask`
  cleared, else `Turn { cast: true, may_ask: false }`; Defend first should a computer ask);
  `GameAsked` told again after a join's snapshot; `GameTurn` withheld from a side the host plays
  or whose question is open; a seat's battle command then `QuestionOpen`. The settings' bound
  (`bounds.rs`, `Counted::Setting`): a seat's `QuickCombat` commands in one day of the game
  against `per_turn` (`[limits] commands_per_turn`), `TurnLimit` beyond (the server's docs and
  `server.example.toml`). Tests: `h3-protocol`'s `tests/game_auto.rs` (8: a request played as the
  seat's numbered command to the battle's end with the facts given, a refused choice replaced by Defend, a resend, a restore with a
  computer that must not be asked; the refusals; the question alone, `QuestionOpen` for a request
  and a battle command, another seat's `NoQuestion`, told again at a join without a battle turn,
  the Cancel's action numbered and `may_ask` false after it, `Stale`; the OK's Retreat, the offer
  asked in reply to the answer and its OK's Surrender; a hidden battle of two humans played to its
  end as their commands, `BattleStarted::hidden`, the battle's snapshots, no battle turn, both
  settings out of turn journaled, a restore; its question holding the battle across a clock
  reading, another seat's `NoQuestion`, each human asked once; a question's chess-clock run-out
  answered `Answer { Retreat, false }` then only `Turn { cast: true, may_ask: false }`, every
  command the system's, never a retreat or a surrender; the settings' bound by day, an unknown
  player the engine's), the wire's lists (`tests/wire.rs`: the round trips and the JSON form;
  `tests/game_command.rs`: the session's two new codes; `tests/session.rs`: a battle's seat
  refused both, `NotSeated`); `h3-server`'s `tests/whole_auto.rs`
  (`ComputerBot::human` as `Decision::human`: on `taverns-surrenders-s1`'s second battle with a
  keeper's facts the question, the action without it with the same draws, the default facts
  asking none, the Cancel's action, the OK's Retreat, the offer's two answers).
  Checks: `verify --scope server --with-original-data` passes every step but `check-lane` (a
  `cross-lane` branch; `check-lane --cross-lane` ok), `h3-protocol`'s coverage 100 %, the
  `session-random-play-full` bench within its gate; clippy, the workspace's and the clients'
  `cargo check --all-targets` clean.
  *Agent's calls* (§8.39 amended): `GameAsked` numbered and recorded (the record player's box;
  the design named no `n`); an open offer's run-out answers its Cancel too, the Retreat (the
  human said OK to leaving; MCL-Q110 (a) read literally, *provisional*); a request all of whose
  tries are refused tells the last refusal (none expected: Defend is legal for a side to act).
  Left for stage 4: `Remote::auto` sends `GameAuto { seq, cast }` and `GameAutoAnswer { seq, ok
  }`, reads `GameAccepted` and `GameAsked { n, seq, question }` (mapped to `h3_battle_client::
  live::Question`), a hidden battle's `GameAsked { seq: None }` (its answer the seat's next
  number), the question told again after a join; the rejections `QuestionOpen`, `NoQuestion`,
  `NotHost`; the client's Quick Combat setting sent as `GameCommand::QuickCombat`.
  **For the shared/ pull request** (`docs/06-security.md`, "Hosted games", after "The leaving
  seat"): "- **Auto Combat and the hidden battle** (E24 M8 T6c, protocol v148; `session::game`'s
  `auto`, `h3-server`'s `ComputerBot::human`): a seat's `GameAuto` names no side and no player:
  the server's computer decides the seat's own side, to act, as the original's computer as of a
  human's side (all-seeing, from the game's secret stream, never journaled), and plays it as the
  seat's numbered command, validated as any (the bounds, the engine); its question (`GameAsked`)
  is the session's to keep, answered only by that seat's `GameAutoAnswer` (another seat's, or none
  open: `NoQuestion`), never by a payload's question or price; a refused choice is replaced by
  Defend or another legal command, never by a retreat or a surrender the human did not answer
  for. A hidden battle's human sides (Quick Combat) are played by the server as their players'
  commands (journaled, re-run by a restore without the computer), its question holding the
  battle until the seat answers or its time runs out (answered as its Cancel); a human side whose
  time ran out is played without the question. Tests: `h3-protocol`'s `tests/game_auto.rs`,
  `h3-server`'s `tests/whole_auto.rs`." And in "The whole game's time and bounds", after "a
  Hill Fort's upgrades, a hire dialog's and a University's purchases; leaving the window, as every
  other answer, never)": "; since E24 M8 T6c (protocol v148) a seat's Quick Combat settings in one
  day of the game too (sent out of its turn as well)".
- **Stage 4a, the client's build and its tests** (`h3-map-client`, `h3-map-view`; design-m8
  §8.39, "As built (stage 4a)"). `Remote::auto` (`MCL-STUB-31` lifted, its stub entry gone):
  `GameAuto`/`GameAutoAnswer` numbered as the seat's next, taken by the acceptance or the
  rejection, a `GameAsked` in reply taking none (the battle seat's own number kept for the reused
  one: `seat_number` the latest); `NoBattle` gives `AutoPlayed::Nothing`, any other refusal the
  new `AutoPlayed::Refused` (told the seat as its turn's). `Host::auto`'s number optional (none:
  the host's, a hidden battle's answer). `Local`: `Kept` per human in its open battle (the facts
  from `battle_retreat_facts` at the first decision, `may_ask`, the open question; dropped by the
  settle), `auto_choice`/`answered` with `.facts(..)`, the settle's hidden step after `sides`
  (`Local::hidden`: Auto Combat's turn with the cast, a question stopping it as `Told::Asked`).
  `Seats`: `quick_combat(on)` (each human seat whose view differs, its turn awaited after),
  `hidden_question`, `answer_hidden`, `fight_over`; a server's `GameAsked { seq: None }` kept as
  the fight's question; a battle over counts as none for `owes_turn`. Play: the setting sent at
  play's start (a hot seat's every human, a server's seat after its first observation) and at
  the system options' close (`Session::dialog_closed` now fallible). `h3-map-view`: `Fight::hidden`
  and `Defend::hidden` (`Hidden`: its questions and its result window with their milliseconds),
  `Phase::Hidden` (`Loop::hidden_out`: no fade, the battle asked of the host at once,
  `BattleAsked::hidden`, nothing in `battles`), its boxes over the map one after another
  (`Told::Hidden`, `Told::HiddenResult`; the result's tune `Sound::tune`), `Loop::hidden_ask`,
  `hidden_asked`, `add_hidden_answer`, `hidden_key` (the record player's key, `director`). The
  window (`crate::hidden`): a pass per frame while a hidden battle is asked (the answer played, a
  question laid out from the battle's first snapshot's hero, `boxes::question`'s text, the gold
  `message_box_picture` 6), its end through the shown battle's return with nothing hosted (no
  sound lent, no `BattleClosed`, the mouse kept), the result window laid out by
  `h3_battle_client::results::window` from the battle's first and last snapshot
  (`layouts/battle.toml` read at play's start); a record's boxes laid from the record before
  the director runs (`hidden::record`). Tests: `h3-map-view` (a record's boxes and keys with the
  tune, the host's live question and result as the headless loop's, the defended one's result
  over the waiting view), `hot_seat` (a hidden battle played to its win, the question's Cancel
  and OK), `remote::tests::auto` (Auto Combat won, the question's Cancel and the offer, the
  setting, a hidden battle won with no seat, its question and offer answered; the loopback's
  `Asker`), play's dialogs test (the setting at the close). `script::tests`' two pinned hashes
  re-pinned: only the hash moved (`0x7bc8_3803_7422_29d9`, `0xc68e_e8ae_3f9c_aef2`, the commands
  and days the same). Left for 4b: the runners and the reference; `crate::hidden`'s window code
  and a record's boxes run in no test (no window, no installation in the unit tests);
  `h3-map-view play` and `connect --window` lend no dialogs, so a runner sets Quick Combat only
  through the shell's (or a flag 4b adds).
- **Stage 4b, the window runs, the reference, the checks** (design-m8 §8.39, "As built (stage
  4b)"). `master` 033b30f merged first (E12 T33's Disguise on the quick view: no protocol or hash
  change; the ai lane's inbox kept both entries; `h3-game` 1 082 tests passed, `h3-map`'s
  Disguise tests), and after the window runs `master` fd9addd (#1723 and others): E12 T34b took
  protocol v147, so **T6c's wire is v148** (master's paragraph kept, T6c's after it, v148 wherever
  T6c names its version, the `shared/` lines below included); the game state hash v50 and the
  client's two pinned hashes unchanged (`script::tests`); the inboxes kept both entries (the ai
  lane's without E12 T32's and T33's, which `master` archived), `QUESTIONS-ANSWERED.md` both;
  `judgement-day.window.txt` took `master`'s M7 T8b Enter (Red's day-1 box) and T6c's pin;
  `h3-protocol` 297, `h3-server` 207 tests, the adventure replays and `script::tests` passed. **The switches** (*provisional*; a seat's window and `play` lend no system
  options): `connect --quick-combat <day>` (`Remote::plan_quick_combat`,
  `Online::quick_combat_due`: at the drop's moment, the view's first pass at the day outside its
  battle, `Seats::quick_combat(true)` as the system options' close sends a change; the line
  `day <d>: Quick Combat on (<n> sent)`) and `play --quick-combat` (every human from the start);
  `h3play.py run --quick-combat`. **A fix the runner found:** the hidden battle's result window
  and question box showed the battle client's keys (`result.title`, `hero.base:mephala`): the
  map's catalogue holds none of the battle's keys; `hidden::catalogue` builds the battle client's
  (`h3_battle_client::log::catalogue` over its tables, the installation's archives and
  executable), read at the window's start with the battle tables (`hidden_texts`) and by a
  record's boxes (`paint::Record::install`). **The runner** `clients/map/games/quick.online.window.sh`
  (`quick.online.toml`, `.window.txt`; untimed; Blue headless to day 3) **passed**, again after
  `master` fd9addd's merge: Red's window 170 of 170 frames read back exact, 195 of 195 afresh, 172
  of 172 changes the headless loop's; both records the server's (Red messages 1 to 55, Blue 1 to
  31). Day 1: the battle hosted, A at
  Red's first turn (the Auto Combat button's pixel awaited), the server's computer playing Red's
  side to the victory as its numbered commands (`0 battle shoot 1 49`, `0 battle shoot 2 148`,
  seq 2 and 3); day 2: `0 quick-combat on` numbered (seq 5), the step onto 15 Peasants hidden:
  nothing hosted, Red's battle commands unnumbered (the host's), the result window over the map;
  day 3: the step onto 50 Royal Griffins hidden, **the question reached**: the hero given 2000
  experience (the retreat test's floor, BAT-AI-024; its Tavern town the standard set's), the
  server asked Red at its first stack's action (GENRLTXT 414 over the map: "Mephala feels that
  the odds are overwhelming"), the OK the Retreat as Red's numbered command (seq 9), the result
  window (the retreat's text, 3 Archers lost). **The offer** is not reached in a real game
  cheaply: against monsters the OK retreats at once (no surrender to a side without a hero); it
  needs an enemy hero, a battle of Red against Blue's hero with Red's Quick Combat on (both
  humans' settings for a hidden one), left to the session tests (`tests/game_auto.rs`,
  `remote::tests::auto`). **The hot seat** under Xvfb (`quick.window.txt` on `seq-battle-won`'s
  map, `--humans 0 --quick-combat`): the hidden battle won, its result window over the map; 57 of
  57 frames exact, 63 afresh, 59 of 59 headless; the replay `0 quick-combat on` first.
  `MCL-STUB-40` (a hot seat's hidden question is no frame, so its record holds none) registered.
  **The reference** (the harness's new sequence option `quick_combat`, `h3mem.QUICK_COMBAT`
  0x69877C; the sequence `battle-won-quick`: `seq-battle-won`, `hero_speed` 4, seed 7, Up at 100,
  Enter at 900, 1 600 ms, run by `h3map.py frames --only battle-won-quick --sequences <file>
  --no-check`, not in `sequences.toml`): the original shows no battle, its result window over the
  map from 300 ms, not darkened. Against the hot seat's shot (5-6-5): every pixel the same but
  the clip's slot (30 717 pixels: the original plays the victory clip there, a change every 66
  ms from 300 to 833 ms) and the original's cursor at (700, 300) (88). `MCL-STUB-41` (the clip
  over the map) registered.
  **The window files** (the hash moved by v50 alone): `judgement-day.window.txt` run again before
  and after `master` fd9addd's merge (its M7 T8b Enter taken): 128 commands, day 8,
  0x7bc83803742229d9 (`script::tests`' pin), each of the 16 views read back exact, afresh and
  the headless loop's; `town-game.window.txt` run again: 103 commands, day 9, 0xc68ee8ae3f9caef2,
  17 views of 17; their headers and their scripts' re-pinned. The first judgement-day run after a
  VM restart fell out of step from its start (the window's first view 35 s late, the LODs read
  from a cold disk cache); with the cache warm it passed (`TRAPS.md`). **The checks:**
  `scripts/verify-once.sh clients --base origin/master` all gates passed (`clients verified
  (sandbox) code a54505d7833746be43d46e1f5969b04901e1aea2 on d79a481afa98505fef6db8904123ddb059588dc0`;
  after a `cargo fmt` of `remote/tests.rs`); coverage 100 % of lines, regions and functions over
  the covered crates (`engine/played.rs` 1044 and 1046 covered: no gap); `h3map.py drawn`: 56
  situations and the sequences, 0 not the same; `cargo xtask check-lane --cross-lane` ok; the
  scoped verify with the original data passed every step but `check-lane` (a `cross-lane` branch,
  by design).

### M8 T7a — the network entry read, its setup phase proposed, recorded as far as Wine goes (2026-12-21)

- **The cut:** T7 cut in five by the user at its start (offered: T7a to T7e, the reading and the
  server's phase together, or the reading folded into each build), **kept as M8's T7** (offered: a
  milestone of its own), recordings Wine cannot make **by a hand kit on the user's PC** (offered:
  the reading alone, *provisional*). `master` 13a850a at the start. Docs, the address map and the
  harness's recipes only; run by two workers in turn (the reading; the probe and the kit), the
  mapping and the cut by the runner.
- **The reading** (design-m8 §8.40; `docs/exe/map.toml`: 19 entries read whole, 92 new):
  `multiplayer_tcp_start` 0x5113F0 (the list asked every 1000 ms, item 126's address by a UDP
  probe on port 2000), the list 0x50F0F0 (`muGstat` frame 0 closed or full, 1 open, 2 password),
  Search 0x511660 (joins the first session at the address, its password never sent), Join
  0x510F40 (the password only for a session that has one), Host 0x50FDA0 and its dialog 0x510060
  (232 × 212, eight players), the scenario screen's 32 network messages
  (`scenario_network_message` 0x5887A0: who sends each, what it carries, what a guest may change:
  its own town 1044, bonus 1037 and hero 1035 alone; the host relays its presses as 1043), the
  guest's wait (GENRLTXT 510), the transfers that block the columns, the chat items, leaving and
  the host's migration (1014, 1015, 1038), Begin (1082, 1045, 1028, 1039, 1000; the corner
  window with `ProgressBar` at (622, 403)); DirectPlay's calls by path. Not read: the save's block
  protocol (1001 to 1003), the header's packing, the version table, Modem and Direct Connect.
- **The probe** (§8.40, "Recordings"): Wine 9.0's `dpwsockx` stubs EnumSessions, Open and
  Receive (`H3_WINEDEBUG=+dplay,+dpwsockx`, a new switch of `h3drive.py`), so no session is ever
  listed, created or joined: recorded `net-host` (33 shots: stage 2 with a name, the Host dialog,
  its OK's failure closing the dialog) and `net-search` (25 shots: Search's dialog, 127.0.0.1
  searched, GENRLTXT 463's box), both runs identical (`clients/capture/shell/network.toml`,
  `kept/network.txt`). Found: `mp-tcp`'s greyed Host and Join come from its empty name, not from
  Wine (the client lane's inbox: E27 §6.2 and §2.6 corrected there). WineHQ's apt host is refused
  by the proxy; wine-10.0's sources implement the missing calls (a build of its two DLLs not
  pursued). Microsoft's native DLLs never.
- **The hand kit** `clients/out/win/m8-net/` (`m8-net.cmd`, `m8-net-notes.txt`; delivered to the
  user's repo folder): two copies of `original-data\install` in the kit's folder (never the
  installation), two instances on one PC over 127.0.0.1, 31 screens by Win+PrtScn in order
  (part 1 `net-01` to `net-21`: the host's and the guest's scenario screens, a change relayed, the
  chat, Begin's windows, both maps; part 2 optional: a password, Search, leaving), collected into
  `shots\`. Untried on Windows: whether two instances start on one PC (else two PCs).
- **The mapping** (§8.41, *provisional*): the server holds the setup's state and judges (the
  original trusts 1044 and 1037 from anyone: checked here), the host's client keeps the host's
  choices; a new `Phase::Setup`, joined by id into a slot, the state told whole at each change,
  Begin checked and the selected map uploaded then; `CreateMapGame` and `UploadMap` with fixed
  seats stay; the headless client first. **MCL-Q113** (what the guests see of the host's maps),
  **Q114** (the host leaving), **Q115** (a lost session ends the program), **Q116** (passwords,
  the selection by id), **Q117** (the waits drop others' lines). The server lane's inbox told
  (§8.41 for its review before T7b), the client lane's (T7c to T7e in its crates).
- **Checks:** `exe.py check`, `cited`, `cargo xtask check-exe-map`; the harness's Python tests
  (32); the scoped verify with the original data (below, at the PR).

### M8 T7b1 — the setup phase's wire and server, Begin aside (2026-12-21)

- **The start:** `master` f2ae18e (#1738, T7a, merged). The user answered MCL-Q113 (a) and Q114
  (a), cut T7b in three (T7b1 this; T7b2 Begin; T7b3 the headless client) and gave the
  `cross-lane` server consent with the server lane reviewing the pull request (it had not reviewed
  §8.41). Design-m8 §8.42 by the runner; built by one worker (about an hour, 154 tool uses); the
  docs and the `shared/` pull request (`docs/06-security.md`'s "The setup phase") by the runner.
- **Built** (protocol **v150**): the wire (`wire::setup`: `SetupInfo`, `MapSummary`,
  `SummarySeat`, `MainHero`, `MapFormat`, `SetupHeroes`, `CustomHero`, `SetupRecord`,
  `SetupBonus`, `SetupSlot`, `SetupView`, `SetupCause`, `SetupChoice`; `ClientMessage`'s
  `OpenSetup`, `JoinSetup`, `SetupMaps`, `SetupSelect`, `SetupHeroes`, `SetupColour`, `SetupSet`,
  `SetupOptions`, `SetupPanel`; `ServerMessage`'s `SetupOpened`, `SetupState`, `SetupList`,
  `Games`' `setups`; `Refusal`'s `NotSetupHost`, `BadChoice`, `SetupFull`, `NotYourRecord`); the
  pure core `h3_protocol::setup::Setup` (`handle`, `disconnected`, `holds`, `ended`, `info`;
  `Bounds`, `is_name`); the lobby's `create_setup`, `update_setup`, `in_setup` (setups count in
  `in_play`, `to_end` and the games' limits); the gate (`OpenSetup` and `JoinSetup` need a login
  where play does; the sessions refuse setup requests `NoSuchGame`); the server's thread
  (`h3_server::setup`: `Prepared`, `Bound`, `abandon`, `deliver`), `registry::open_setup`,
  `bind_setup`, `Registry::report_setup`, the routing in `net.rs`, `[limits] setup_list_entries`
  (512), `setup_durations` (11), `setup_ms` (4 h), ten test-client methods. The map client's test
  lobby gets `setups: Vec::new()` (its one change). Deviations from §8.42 (the list and the
  heroes in pieces by the frame bound, `AlreadyJoined`, a drain) and the worker's provisional
  calls: §8.42's "As built".
- **Tests:** `h3-protocol`'s `tests::setup` (15: the opening and joins to full, each refusal with
  nothing changed and nobody told, the pieces within their bounds, the resets, the host's colours,
  a record by its colour's slot or the host, the options and panel, a guest's and the host's
  leaving, the last slot's, the chat), `lobby::games_in_setup_are_opened_within_the_limits_and_listed_until_they_go`,
  `wire::a_game_in_setups_json_is_serdes_default_enum_form`, four extended; `h3-server`'s
  `tests::setup` (`a_game_in_setup_is_opened_listed_joined_and_judged_over_the_wire`,
  `a_game_in_setup_counts_in_the_limits_and_ends_at_its_time_or_a_drain`),
  `configurations_are_checked` extended.
- **Checks:** `verify --scope server` (fmt, clippy, check-arch, check-rules, check-stubs,
  check-docs, check-exe-map, clients-lock, test, coverage 100 %, bench-check, doc-drift passed;
  check-lane failed by design), `verify --scope map-client` (all run passed but check-lane),
  `check-lane --cross-lane` (map-client, server, common), `cargo check --workspace --all-targets`,
  the clients workspace's check. Not run here: the map client's tests for its one-field change
  (CI's Clients job). The runner read the core's request handlers against §8.42 (the sender's
  slot alone judges, a refusal changes nothing).
- **Traps** (`docs/lanes/server/TRAPS.md`): a client's frame bound makes a growing request come
  in pieces; a game in setup is `Hosted::Live` too, so only `registry::bind_setup` checks the
  lobby's kind.
- **Next:** T7b2 (Begin on the server), then T7b3.

### M8 T7b2a — a game begun from its setup, off the wire (2026-12-21)

- **The start:** `master` d83fbbc (#1743 and #1742, T7b1, merged). T7b2 cut in two by the user,
  by layer (offered too: by Begin's flow, or whole), with the `cross-lane` server consent as for
  T7b1. Built by the session itself.
- **Built** (no wire change, protocol v150; design-m8 §8.43): `h3_server::whole::begin`
  (`Choices`, `read`), `host::begin`, `registry::begin_host_map` (its caller T7b2b's: `expect
  (dead_code)` outside the tests), `MapOffer::seated`, `Refused::OtherMap`;
  `whole::Prepared::setup` in place of its difficulty and computers, the journal's first line with
  every game's players' choices, a restore's setup from them.
- **Found:** a restore took only the human flags of the journal's players: a begun game's towns,
  heroes, bonuses and handicaps would have been lost at a restart, its journal then re-run on
  another game.
- **Tests:** `h3-server`'s `tests::begin` (the summary's fields each refused, the conditions'
  codes, the engine's refusals, a restart with the same snapshot, the archived replay
  verified) and `whole::begin`'s texts. By hand: the client's summaries of the 159 shipped maps
  all accepted.
- **Checks:** `verify --scope server --with-original-data` (every step run passed, coverage 100 %, but
  check-lane, by design); after merging `master` a01932e: h3-server's tests, `check-lane
  --cross-lane`, check-docs, `cargo check --workspace --all-targets`. The clients' workspace is untouched.
- **Next:** T7b2b (Begin on the wire), then T7b3.

### M8 T7b2b — Begin on the wire (2026-12-21)

- **The start:** `master` 26e30ee (#1747, T7b2a, merged). Kept whole by the session (about T7b2a's
  size; a half would have left a request that starts nothing). Built by the session itself; the
  `cross-lane` server consent as for T7b.
- **Built** (**protocol v151**; design-m8 §8.44): `h3-protocol`: `ClientMessage::SetupBegin`,
  `SetupCause::Beginning`, `SetupView::beginning`, the refusals `SetupBeginning`, `NoSelection`,
  `NoColour`, `TooFewPlayers`, `OtherMap`, `GoodbyeReason::NoColour`; `Setup::begin`, `begins`,
  `begun`, `resume`; `Lobby::begin_setup`, `origin`. `h3-server`: `upload::Purpose`, `Link::begin_setup`,
  `ToGame::Begin` and `File`, the setup's thread judging the file, `registry::begin_setup`,
  `whole::Prepared::run` from a `Bound` with its seats; the test client's `begin_setup`.
- **Read again:** `scenario_begin_tail` 0x58BFC0 for which text is which: 530 no map, 531 the
  local record without a colour, 83 fewer than two placed (its map entry had it so).
- **Tests:** `h3-protocol`'s `tests::setup` (the conditions, the setup held, the host's leaving) and
  `tests::lobby`; `h3-server`'s `tests::setup_begin` (over the wire: every refusal, another map's
  file, the game seated, journaled and played on the setup's connections, a seat re-taken by its
  token and by its account; the upload's time, a guest's and the host's leaving).
- **Checks:** `verify --scope server --with-original-data` (every step run passed, coverage 100 %, the
  bench inside its gate); `check-lane --cross-lane`; after merging `master` 21a3231 (a conflict in
  the server lane's inbox: both kept): h3-server's and h3-protocol's setup tests, check-docs, `cargo
  check --workspace --all-targets` here and in `clients/`. Not run locally: the clients' tests
  (no client file changed; CI's Clients).
- **Next:** T7b3 (the headless client).

### M8 T7b3 — the client's setup link and the headless client (2026-12-22)

- **The start:** `master` b86ddf6 (#1758, T7b2b, merged). Built by one of several builders in
  parallel (the user's instruction of the day); the link's API first, for T7c to T7e, then taken to
  protocol v152 (the review's fixes of the setup phase, branch `map-client/e24-m8-t9-setup`, merged
  in), then the headless ways, the tests and the runner.
- **Built** (design-m8 §8.45): `h3_map_client::setup` (`Link`, `Event`, `Request`, `Lobby`, `Stage`;
  `setup::ask`, the pace and the answers; `setup::convert`, the rows' conversions and the pieces;
  `setup::headless`, `connect --host` and `--join`); `remote::Greeting` and `Remote::begun`, taken out
  of the dial and `Remote::join`; `net::Connection::sent`; `scenario::Entry::levels`; `connect`'s
  `Game::Setup`, a script's lines filtered by the seat's player once it is known. `cross-lane` server,
  no behaviour changed: `h3_server::shipped::summary_hash` and `SUMMARIES`, `original_data`'s check of
  them and `--print-summaries`, `crates/h3-server/shipped-summaries.txt`.
- **Found:** an upload the server ends leaves pieces under way, each answered `NoUpload`: the link
  took the first for the next Begin's refusal and dropped its file (now ignored). A timed game's
  records hold `GameClock` frames, so they are never `h3-server record`'s.
- **Tests:** the loopback host has games in setup now (`remote::tests::setups`: the server's own core
  `h3_protocol::setup::Setup`, its lobby and Begin written as `h3-server`'s, a message rate when
  asked): the whole way to two seats, every request's refusal told with its request, the leavings
  and the host passed on, a state and a line before `UploadReady` (the review's R7-2), a long list
  at the server's rate, a list and a selection refused in their middle, the lobby's time over, the
  keep-alive, a silent server; two headless seats by flags to day 3 with a drop and re-join; the
  flags; the conversions and pieces; the 159 shipped maps' summaries (with the original data).
- **The runner** `clients/map/games/setup.online.sh` (§8.45): run four times on the real server, each
  time both records `h3-server record`'s; with a town the map does not give (`TOWN=castle`) it
  fails as it should.
- **Checks:** local, before the last merge: fmt, clippy `-D warnings --all-targets` and the tests of
  h3-map-client (221), h3-battle-client, h3-client and h3-view; with the original data: the 159
  summaries on both sides, the runner. After merging the review's server lines: the workspace's
  clippy, tests, cargo-deny and coverage gate by GitHub's Clients job on the branch.
- **Left:** §8.45's "Left". No question and no stub.
- **Next:** T7c, T7d and T7e on the link.

### M8 T7c — the shell's stage 2 against the server (2026-12-22)

- **The start:** `master` b86ddf6 (T7b2b, merged), one of several builders in parallel; T7b3's link
  merged in twice (its first commit, then protocol v152). `cross-lane` client.
- **Built** (design-m8 §8.46; no server or protocol change): `h3_view::shell::multiplayer` with
  stage 2 (`multiplayer/sessions.rs` the list, `multiplayer/form.rs` the dialogs with edits, the hot
  seat's names among them), `Ask` and `Told`, the shell's `Ended::Network` and `Kind::Network`,
  `Context::HostDialog` and `Context::Ring`, `Replay::network`; `h3_ui`'s `Scrollbar::set_ticks`;
  `h3_client::network` (`Network`, `Entered`, `configured`, `address_of`), `--server`,
  `settings.toml`'s `[network]` table.
- **Recorded:** `net-host`, `net-search`, `mp-tcp` and `mp-modem` again under an instance of its own
  (every digest as kept), and `net-stages` (19 shots), new. It corrects E27 §6.2: the types disabled
  after a stage 2 come from the empty name (`multiplayer_session_list_draw`), not from Wine.
- **Read again:** the list's draw, the dialog's procedure and click, the Host dialog, Join and
  TCP/IP's start; the bar's ticks one short (MCL-Q125).
- **Questions:** MCL-Q122 to Q128. **Stubs:** MCL-STUB-45 (T7d lifts it); `CLT-STUB-6` narrowed.
- **By hand:** the window under Xvfb (24 bits) against a local `h3-server` (v152) with headless hosts
  (`h3-map-view connect --host`): two games listed, a row selected, a third game arriving with the
  selection kept, Search at a closed port (463, the list again), Join and Back (the slot freed),
  Host and Back (the server's setup ended with its last slot), a game begun by two others shown
  closed with its texts, the server stopped (459, stage 2 without a network, Search open). The
  shots looked at one by one.
- **Checks:** GitHub's Clients run on 2731c2e60 (fmt, clippy, every test, deny, coverage 100 %);
  `h3shell.py drawn --group network,multiplayer`: 217 shots drawn, 217 exact, on that
  head; with the user's data here: h3-battle-client's 200 tests and h3-client's 79; check-docs,
  check-stubs, check-exe-map. Left to the lead's run on the merged branch: `verify`, `drawn` in full.
- **Left:** a list with rows compared with the original (the user's hand kit's shots); the player's
  name of 20 characters, which the server takes at 19.

### M8 T7d — the network scenario screen, as host and as guest (2026-12-22)

- **The start:** T7a's to T7b2b's `master`; the server's v152 (the setup's review fixes, §8.51), T7b3's link
  and T7c's hand-over merged as each stood. Built by a builder of the session beside T7c and T7e.
- **Read for it** (§8.47): the chat's switch and its key Tab, the chat shown at the opening, the
  lines' and the bar's counts, the system's mark, the wait's and the re-read's places, what a leaving
  host does, how colours are given at an arrival and at a selection. Two of these changed the
  server's rules in v152 (it seats the colours itself; the options shown decide who moves).
- **Built** (design-m8 §8.47): `h3_view::shell::scenario::network` (the setup as plain values, the asks,
  host and guest, the chat, the waits, the ends) and `advanced::network` (whose rows may change);
  `h3_ui::message::wait` (the waits' box, the level-up's until then the map client's own);
  `h3_client::network::setup` (`Room`: the link's events to the screen, its asks to the link) and
  the window's pass; `[scenario.chat]` in `layouts/shell.toml`, the texts' keys;
  `Ended::Disconnected`. `Link::settled` is public now.
- **Sounds:** `chat.wav`, `playcome.wav`, `playexit.wav`, `sysmsg.wav` (§8.47); the ledger's 0x553C02 and
  0x553CD2 built.
- **Lifted:** `MCL-STUB-45`. **New:** `MCL-STUB-49` (the seat to play: T7e), `MCL-STUB-50` (Random Map in
  a network game). **Asked:** MCL-Q130, MCL-Q131.
- **By hand** (two windows under Xvfb on a local `h3-server`, the shots looked at): hosted, listed, joined; the
  chat both ways, the arrival's line; the host's options and difficulty followed by the guest; the guest's
  town and bonus shown to the host; a flag; the ping; the host gone and the guest made host with its own
  list; Begin with too few players; the server killed: the box, then the main menu. *Found:* the edit's
  strip drawn 70 wide (the picture's own width), now whole.
- **Checks:** GitHub's Clients job on the branch (fmt, clippy, every test, cargo-deny, coverage 100 %);
  check-docs, check-stubs, check-rules, check-exe-map and the sound ledger's check here.
  `clients/scripts/check.sh` names the regions a failed coverage gate misses, new here (common).
- **Traps:** a replay of the shell held two scenario screens by value and its tests' frames overflowed
  the 2 MiB of a test's thread once the screen grew (`Replay::menus` is boxed now); a guest's sort
  ties need the order the host sent, so its rows carry made-up file names.

### M8 T7e — Begin into the map client's play (2026-12-22)

- **The start:** T7d's branch at 55a49d76e (T7b3's link, T7c's hand-over in it). `cross-lane` client
  by the epic's M8 section; no server or protocol change.
- **Read** (design-m8 §8.48; `docs/exe/map.toml`: `scenario_dialog_close` new, seven entries more):
  the transfer's three music sites ask for track −1, nothing; the setup's chat emptied as the
  scenario screen closes; the map faded in in a network game; the progress clip's 20 frames counted
  from 1.
- **Built:** `h3_map_client::connect::{Taken, Shown, Waits, dialed, play_seat}`
  (`connect/seat.rs`), `connect --window` over them; the players' names in the map's chat
  (`MapArt::player_names`, `Session::names`) and the wait's lines at its start (`Kept::of_setup`);
  `h3_view::shell::transfer` and the layout's `[transfer]`; `h3_client::network::begin` (`Launch`,
  `Hosting`), the room's `sending` and `seat`, the shell's `Handed`, `--online` and `--check`.
  `MCL-STUB-49` lifted.
- **Tests:** the transfer's share and words; a seat's parts, its loss, its dial beside the window
  (`network/begin/tests.rs`); the wait's lines; over the loopback host a begun game's two seats taken to
  the point where play opens, with names, lines, map and difficulty, each record the server's, and a
  seat dialed by `connect`'s arguments (`remote/tests/setups/link/seat.rs`); the chat's names drawn.
- **Merged** with T8b's branch (T8a, fm1, fm2 and b7 in it): a seat begun from the shell keeps its
  token in `leaving::Seats` and ends by `leaving::closing`.
- **By hand** (`begin.online.window.sh`, and with `--search --slow`, on the merged branch; every still
  looked at): menu, Host, the map, Join by the list and by an address, the colours exchanged and
  back, Bob's Rampart, a refused Begin with its box and the guest's wait over, the wait's box (534),
  the loading screens with their corner windows, both maps, "Ann: Go" and "It's Bob's turn." in the
  chat, both End Turns, day 2, the main menu, Quit. Every frame read back exact, made afresh the same
  and the headless loop's; both seats' records the server's.
- **Found by the runs:** a press on the last name's flag leaves it without a colour (CLT-Q94's rule), so
  Begin is refused with too few players; the host's share is 100 % at once for a small map (design).
- **Checks:** GitHub's `clients.yml` on the merged branch, 6cb30ea45 (run 51003789043: fmt, clippy,
  every test, coverage 100 %).
- **Question:** MCL-Q140 (the wait's lines on the map). **Stub:** MCL-STUB-54 (a guest's share).
- **Since T8b** (2026-12-22): the runner's second round takes `ws://<address>`; its slow Search variant,
  once stopped at Blue's second event's box, passes twice after T8b's fix (its log entry).

### M8 T8 — drops, leaving seats, the game's end: the reading and the design (2026-12-22)

- **Docs only** (branch `map-client/e24-m8-t8`): design-m8 **§8.49** (the original in a network game
  in play: a seat's drop on the map, in and out of a battle, the repair from the last game sent, the
  host gone, the session lost, the options' entries, an elimination, the end on each machine) and
  **§8.50** (the cases, server and client today against the original; the build cut in **T8a**, the
  session under play, and **T8b**, leaving and the end, two builders in parallel).
- **Found while reading our code** (no build): the session holds one battle at a time, so a second
  attack on the waiting viewer before the first returned loses the first's end and then the second
  (T8a's step 1); a connection really lost, or a server's restart, ends play with an error (step 2);
  a game that ends in the viewer's own timed turn shows the expiry's box; the engine's elimination
  events (E10) reach no box in any play, a hot seat's either (`MCL-STUB-4`'s reason is out of date);
  the host's role stays with a seat that resigned; an ended game is gone for a seat that was away.
- **The exe map:** 20 entries new, 7 corrected (`network_message`'s cases whole); `exe.py check` and
  `cited` pass. The reading settles §8.36's open point: the defender's view goes to its attacked hero
  before the battle.
- **Questions:** MCL-Q146 to Q152, each built as recommended meanwhile. Next ids MCL-Q153,
  MCL-STUB-43 (T8a takes -42).
- **Server:** T8a and T8b's b1 to b6 need none; b7 (`SeatAway`, `SeatBack`, `GameHost`, an ended game
  kept) is a `cross-lane` pull request of its own.
- **Not run:** cargo, Wine (the two CPUs were the builders').

### M8 T8a, part 1 — the battles in a row, the connection lost and dialed again (2026-12-22)

- **Built** (branch `map-client/e24-m8-t8a`; design-m8 §8.50 steps 1 and 2, "as built" at its end):
  `h3-map-client`: `Seats::fights` (a queue; `battle_at`, `battle_ahead`, `began`), `remote/link.rs`
  (`Gone`, `Anew`, `News`, the dial on a thread, a command under way), the pace, the keep-alive in a
  wait, `play/link.rs` (the view while away), `connect --lose`. `h3-map-view`: `Said::Link`.
  `h3-protocol` (`cross-lane`): the last `Snapshot` of a battle that starts and ends in one command.
- **The reviewers' findings:** R1-1 to R1-9, R5-1, R5-4, R5-6, R6-1, R6-6 (its test), R6-7: fixed, a
  test each (`remote/tests/lost.rs`, `play/tests/fights.rs`, `hot_seat/tests/fights.rs`, `remote/tests/
  auto.rs`).
- **Found on the way:** a restarted server numbers a seat's messages from 1 again, so a re-join that
  asked for "what came after the last" would have been told nothing; the record is compared now.
- **Runner:** `judgement-day.online.sh` runs under the server's default message limits (2000 a second
  before). The base's client is thrown off there on day 4 (`goodbye: RateLimited`, Blue in its battle).
  It seemed to hang on day 8: **the script was stale**, on the base alike (301 journal lines, the same
  last command): the computer player had changed since it was written, the battle ended one attack
  earlier, and the next battle line waited for a battle that could not come. Before, the server's idle
  timeout ended that after five minutes; a waiting seat keeps its connection now. A script's battle
  line now fails at once in the player's own turn (`a_battle_line_without_its_battle_is_an_error_not_a_
  wait`); the lines of days 4 and 8 are written anew from the journal, the expectations with them. Run
  with the drop on days 3, 5 and 7: every line played, both records the server's, 18 s each.
- **Checks:** CI by hand: `clients.yml` on 9a7c4b3c5 (fmt, clippy, every test, the coverage gate) and
  `ci.yml` on c7b0d8e4c (the engine workspace's gates, coverage, replays, bench; nothing under
  `crates/` changed since), both green. `judgement-day.online.sh` as above. Not run in this part: the
  window runners (`battle`, `defend`, `duel`), a real loss, silence or server restart in a window; the
  second builder's branch runs them once for both. The spectators' copy of the new last `Snapshot`
  was read, not tested.
- **Left:** steps 3 to 6 (a second builder): a re-join inside a battle whole, the view opened again
  (`MCL-STUB-38`), an attack without a walk, the runner. `MCL-Q171` waits for the user.

### M8 T8a, part 2 — a re-join inside a battle, the view opened again, an attack without a walk (2026-12-22)

- **Built** (branch `map-client/e24-m8-t8a2`; design-m8 §8.50 steps 3 to 6, "part 2 as built" at its
  end): `h3-map-client`: `Seats::renew`, `past`, `battle_dropped`, a battle held from the game's
  snapshot, Auto Combat's question told again; `window/before.rs` (a battle and a decision open as a
  view opens), `online_viewed`'s loop over the views, `connect --drop-battle`. `h3-map-view`: an attack
  on a walk of no hero, `Defend::at`. `h3-battle-client` (`cross-lane`): `GameSeat::ask_again`.
- **Lifted:** `MCL-STUB-32`, `-38`, `-39`; **new:** `MCL-STUB-58`, `MCL-Q172`.
- **Tests:** `play/tests/rejoin.rs` (the kept client on either side, a side away from two humans'
  battle, a fresh client, a cut record, the question kept, asked again and lost, a restart in the
  window's session and the headless one's, a decision open), `play/tests/fights.rs`, `hot_seat/tests/
  fights.rs`, the engine's and the timeline's for the attack without a walk.
- **Runner:** `clients/map/games/rejoin.online.window.sh`. Under Xvfb,
  on 63b55fe7e (a test and docs alone changed since), each window's frames read back exact and
  the same as the headless loop's: `rejoin` (Blue's drop inside the battle, the server stopped and
  started again in it, both views opened again, the battle fought on; 45, 376, 45 and 994 changes),
  `battle` (346), `defend` (72), `duel` (424 and 772), `levelup` (607 and 869), `quick` (167),
  `judgement-day` in windows (488) and headless with a drop on day 5 (both records the server's). By hand: `defend` with two
  attacks in one computer's turn (84; the second battle told as the first returned, its load then
  waited for 79 ms), a Lookout Tower built in play (its 977 tiles shown once the town screen closed),
  `book-casts` (Town Portal's tiles shown with the landing, 175), `town-build`, `town-ship`,
  `town-portal` (no tile opens in these three).
- **Checks:** `clients.yml` green on bf4af2c42 (fmt, clippy, every test, the coverage gate), `ci.yml` on
  d6e5e33ab (nothing under `crates/` changed since). With the original data: `h3-map-client`'s 276
  tests on bf4af2c42; `h3map.py drawn` in full, every situation and sequence the same (its 20 recorded
  from the engine's play need `target/debug/h3` built, else they count as not the same). `verify-once`
  not run (the lead's).
- **Left:** `MCL-STUB-58` and `MCL-Q172` (a decision open as a view opens). The reveal at a town
  screen's close has no test of its own: only the run by hand showed it.

### M8 T8b — leaving seats, the eliminations and the game's end (2026-12-22)

- **Built** (branch `map-client/e24-m8-t8b`, on T8a's c7b0d8e4c; design-m8 §8.50 steps b1 to b5,
  "T8b as built" at its end; no protocol change): `h3-map-client`: `Remote::resign`, `pause`, `part`
  (`remote/leave.rs`), `leaving::{Seats, keep, closing, lost}` (the tokens' file), `leaving/view.rs`
  (a window's pass: the facts' boxes, the view's end, Save's question), `leaving/gone.rs` (a seat
  gone told over play's last frame), `play/leave.rs`, `play::Over::won`, `End::Eliminated`,
  `connect --resign <day>`, `--leave <day>`, `--seats <file>`. `h3-map-view`: `ending` (pure: the
  facts, their boxes, the end's), the host's boxes over the map (`timeline/notices.rs`), the days
  left at a turn's start. `h3-view`, `h3-client`: the options in a server's game, the lost screen of
  an eliminated seat.
- **After b7 and T7e** (merged: protocol v157, the shell's `--online`): the client's half of b7
  (`Remote::presence`: a seat away with its minutes, back, the new host's 471), and **b8, the
  runners** on `seats.sh`: `end.online.sh`, `end.online.window.sh`, `leave.online.window.sh`,
  `exit.online.window.sh`; two hot-seat scripts of the boxes.
- **A hot seat gains** the eliminations' boxes, the end's box over the map, a human out in its own
  turn keeping its map until its End Turn.
- **Found on the way:** the original joins three winners' names "A, & B, & C" (an off-by-one of its
  loop: MCL-Q174); an ask to pause read a held older ask as its answer (fixed, a test). The kit's two
  finds: a seat taken again by another run of the program knew no difficulty and its won screen said
  "Easy" (now read from the score's own factor, `shell::scored_at`); a monster another player beat in
  a waiting viewer's sight stays drawn (gone since fm1's `Sighted`: a test alone, `play/tests/graft.rs`).
- **Merged here:** b7 (v157), T7e's branch (T7c, T7d), pull request B (T8a whole, fm1, fm2, T7b3), `master`
  daf142cdc. By hand: `play.rs`' `online_viewed` (T8a's loop of views, each view's failure of a gone
  seat told by `gone_told`), a message kept closes no box the host told, T8a's `start_again` for a
  reach asked as the view opens.
- **Tests:** `h3-map-view/tests/ending.rs`, `timeline/tests/ends.rs`; `h3-map-client`'s
  `remote/tests/leave.rs`, `play/tests/end.rs`, `leaving/tests.rs` (loopback: a conquest in both
  views, one of three seats out while the others play on, the asks, the dialogs' ends, a hot seat's
  three cases, the days); `h3-view`'s and `h3-client`'s options over a server.
- **Checks:** GitHub's Clients workflow on the branch (fmt, clippy, every test, the pure crates'
  coverage 100 %); locally with the original's files: `h3-client`'s tests, `h3-map-client`'s of the
  texts, the leavings and the ends; `exe.py sounds --check`, `exe.py cited`; WINDOWS. Not run here
  (the lead's, on the merged branch): the scoped verify, `h3map.py drawn` whole, the online runners.
- **The last two runners** (`60a6a898d`; CI's Clients green on it): `exit.online.window.sh` passes
  (492 s), `begin.online.window.sh --search --slow` twice (159 s each). Both had stopped on one fault
  of the program: a map's event's box at a waiting seat's turn closed by itself (design-m8 §8.51,
  R4-5; a test in `timeline/tests/waiting.rs`); the exit's lines also awaited another map's boxes.
- **The final runs on the merged tree** (`a7d6dfd09`: the closing docs' branch, `master` with E22; CI's
  Clients green): `end.online.sh` (3 s), `leave` (64 s), `end` (59 s), `begin` (list 145 s, slow Search
  166 s), `exit` (488 s) and `judgement-day.online.window.sh` (108 s) end 0.
  **`rejoin.online.window.sh` ends 1, twice alike:** Red's planned drop (`--drop-battle 1`) is never made
  in its window; the rest of its expectations hold (the server's restart inside the battle, both views
  opened again, the records). The same flag drops headless (`end.online.sh`'s game) and in
  `play/tests/rejoin.rs`. **The cause, fixed (2e71ba808):** a window's seat (`connect/seat.rs`, T7e) took
  its options' plans one by one and lacked the battle's drop; both paths take them from `Options::plan`
  now. Then `rejoin` (263 s), `end` (59 s), `leave` (62 s) and `begin`'s list (147 s) end 0, CI's full
  verify and Clients green on that head (`master` with M6's T6e).
- **Protocol v157** at the pull request (E12's increment 4 took v153 to v156 meanwhile).
- **Left:** `MCL-STUB-4` narrowed to the days' count in a record. MCL-Q148 to Q151 answered by the user
  the same day as built ((b), (a), (a), (a)); Q174 waits.

### M8 T9 fm1 — the running map and its seat's told facts (2026-12-22)

- **The start:** `master` b86ddf6; the review's R3 (`map-client/e24-m8-t9-map`), one of the
  closure's fixers beside fm2 (the others' turns, the screens), fs1 and fs2 (the server).
- **Built** (design-m8 §8.51, "fm1"): the missing comparison first (`paint::running`, R3-9), which
  failed as the review said; then `Sighted` as the packet of every told fact, `engine::changes`,
  an end of its own for another player's stepless command, `Played::loose` and `Replay::learn` for
  the viewer's own turn, `ToldArt::add` for a monster or a hole added in play, `Sea::Seen`; the
  texts of a Sign, an Ocean Bottle and an unguarded event (`Told::Event`).
- **Stubs:** `MCL-STUB-14` narrowed (a guarded event's text and rewards), `MCL-STUB-70`,
  `MCL-STUB-71` new. Map: `grant_rewards` 0x49FA90's last test (0x4A09FD).
- **Merged:** fm2's branch (`map-client/e24-m8-t9-turns`), whose pass over the viewer's own removals
  and flags (R5-2) the packet of told facts replaced.
- **Checks:** the clients workflow by hand on the merged head (fmt, clippy, every test, cargo-deny,
  coverage 100 %); by hand with the installation `paint::running` and the grafts, and the twenty
  recordings played from an engine record (`h3map.py drawn`: `game-*`, `battle-*`, `seat-*`), every
  frame the same.
- **Left:** an ally's hero coming out of a garrison is not told to its allies' views (§8.51): the
  adventure lane's or the server lane's.

### M8 T9 fm2 — the others' turns, the grafts, the screens as the turn passes, the view's clock (2026-12-22)

- **The start:** `master` b86ddf6; the reviewers' R4-1 to R4-8, R5-2, R5-3, R5-7, R6-2, R6-4, R6-5
  and the review list's item 14. `master` b500055 merged in (M7 T6e2 among it; no conflict).
- **Built** (the map client only; design-m8 §8.51, fm2): the live record laid at 0; a walk's battles
  a list; each day's town choices, a day never dropped; the hero and town screens asked by who; a
  town screen ended by a lost town; none opened once the viewer's turn came; the hotkeys let up at
  the turn's end; the viewer's own removals and flags with the next turn told; a run-out told at the
  turn's start; a hidden battle on the map's clock, its offer in a record; the window's runner
  checking the time left and the other's line (`connect --script`: `say`).
- **Not built here:** R4-4 (what is open as the viewer's own time runs out) is M6's closure's
  (`dialogs::Attended`, design-m6 §6.50), the town screen's part too.
- **Asked:** MCL-Q167, MCL-Q168 (item 14).
- **Checks:** GitHub's clients workflow on `a8f0b23a5` (run 50951852241) whole, coverage 100 %; with
  the original data `h3-map-client`'s 208 tests and 13 recordings (`h3map.py drawn --only`), every
  frame the same; `quick.online.window.sh` and `defend.online.window.sh` pass.
  `judgement-day.online.window.sh` failed at `a8f0b23a5`: the time left (59348, 59125, 45468 ms) and
  Blue's line came as expected, but Red's day-1 walks and chat line did not. Its command file dates
  from before M7 T8b (`b5f67e4b4`), since when the map's day-1 event's box opens Red's turn and takes
  the inputs. The file now closes it with an Enter; **not run since**.

### M8 T9, fs1 — a host's map on the server: the review's fixes (2026-12-22)

- **The start:** `master` b86ddf6; the findings R2-1 to R2-9 of the closure's review, each confirmed
  by reading its path; `cross-lane` server by the user's consent.
- **Built** (no wire change, protocol v151; **the whole journal's format 3**; design-m8 §8.51):
  `whole::host::Key` (the store by SHA-256; `sha2` a direct dependency of `h3-server`), a restore's
  check of the start's state hash, `MapOffer::starts` and `host::judged` (the game's own seeds and
  seats), `host::crowded`, `cut_text` and the `Teller` on the host's copy, `upload::paced` by whole
  frames, `Upload::awaits` and `due`, `Address::idle`, `host::named` with its errors, the store's
  leftovers, the archive's bytes; `[limits] host_map_piece_ms`, `replay_maps_bytes`,
  `host_map_bytes`' default.
- **Found:** a second file of a given content hash takes half a second to compute
  (`tests::host_map_store`'s `COLLIDING`); two older tests re-seeded a journal without its start's
  hash, which a restore now refuses.
- **Tests:** `h3-server`'s `tests::host_map_store` (the colliding upload; a journal and a store of
  format 2 restored; a start that is another's; an unreadable journal; crowded maps; texts; the
  seeds), `tests::upload` (one-byte pieces, an idle upload, the lobby's deadline), `net`'s places,
  `archive`'s bytes, `journal`'s failed replacement; `h3-protocol`'s `texts`.
- **Checks:** after merging `master` b500055: `verify --scope server --with-original-data` (every step
  run passed, coverage 100 %, the bench inside its gate) but `check-lane`, by design; `check-lane
  --cross-lane`; `cargo check --workspace --all-targets`. `deny` is CI's (`sha2` was in the lockfile
  already). The clients' workspace is untouched.
- **Left:** docs/06-security.md's and ADR-0018's lines (the lead's, in the report); `void/`
  unbounded and the archive's count a client can fill (the review list).

### M8 T9 fs2 — the setup phase and the session, server side (2026-12-22)

- **The start:** `master` b86ddf6 (#1758, T7b2b). The review's R7 whole, R6-3, R6-6 (the server's
  part), R6-8, R5-5 (the server's bound) and R3-4 (the server's half), with what T7d's screen asked
  of the wire; `cross-lane` server and protocol by the user's consent of this day.
- **Built** (**protocol v152**; design-m8 §8.51, "fs2"): `h3-protocol`: `SetupSlot::record`,
  `SetupView::computers`, `record` and `look`, `SetupLook`, `BegunSetup`, `ADVANCED`;
  `ClientMessage::SetupColours` (for `SetupColour`) and `SetupLook`, `SetupSelect` of none,
  `SetupMaps::last`; `ServerMessage::SetupHeroes`, `SetupList::last`; `MapGameInfo::setup`;
  `Refusal::TooManyLines`; `Setup::seat`; `Timers::sync` and `GameSession::legal`; the pictures'
  masks. `h3-server`: `[limits] lobby_listing_ms` and `lines_per_second`, `config::turn_record`,
  `ToGame::Begin::file`, the journal's `setup`.
- **Found while fixing:** a selection of the original keeps the bonuses and handicaps (0x585774
  clears towns and heroes alone); the server's reset had cleared them.
- **Tests:** `h3-protocol`'s `tests::setup` (the record with its player, the colours at a selection
  and a join, the list's end and look, the frames' size with the largest heroes, the upload's refusal
  last), `game_clock` (a setting under a level-up; no turn after a run-out battle), `game_auto` (the
  chess clocks of a hidden battle), `game_world` (two grounds on one anchor); each of the last four
  seen to fail without its fix. `h3-server`'s `tests::setup_begin` (what waits behind the file,
  answered in the inbox's order whatever the time; Begin past other messages; a stop and restart
  after Begin with both seats re-taken; the upload's expiry in a server of its own, the 1.5 s clock
  gone from the other cases), `tests::setup` (the chat's bound, the rules' duration),
  `a_connection_without_a_hello_or_a_game_is_cut_off` (the list's hour, at 1.5 s).
- **Merged in:** `master` b500055 and fs1's branch (82bb140), whose journal format 3 this one's
  `setup` field joins without a further one.
- **Checks:** CI's full verify by hand on 09740bd (run 50955299683: gates, coverage 100 %, replays,
  bench, all passed); here `verify --scope server --with-original-data --only original-data` and
  `check-lane --cross-lane`. CI's first run refused a field named `sort` (`check-arch` keeps the word
  for sorts): `SetupLook::key`. Not run: the clients' workspace, whose two fixtures were changed for
  `MapGameInfo::setup` and never compiled here (T7b3's branch adapts and checks it).
- **Left:** docs/06-security.md's lines (the lead's shared pull request, in the fixer's report); the
  client's half of R3-4 (`sighted_told`).

### M8 T8b7 — what the server tells and keeps when seats drop, leave and the game ends (2026-12-22)

- **The start:** `map-client/e24-m8-t9-setup` (v152) with T8's design merged; `cross-lane` server and
  protocol by the user's consent of this day (MCL-Q150 (a)).
- **Built** (**protocol v157**; design-m8 §8.50, step b7, "As built"): `h3-protocol`:
  `ServerMessage::SeatAway`, `SeatBack` and `GameHost`, `session/game/presence.rs`
  (`GameSession::tell_presence`, `pass_host`, `awaited`), `Lobby::may_stay`. `h3-server`: `whole`'s
  loop tells after each step and keeps an ended game for a seat that was away at its end, `[limits]
  ended_game_ms`.
- **Found while building:** an ended game kept needs a bound of its own (it counts for no creation):
  `may_stay`; a defeated player that saw its defeat must not keep the game.
- **Tests:** `h3-protocol`'s `tests::game_presence` (three seats: away and back, several away, the
  grace left, a battle, a restore, the role through a restore and past the last player, fifty drops,
  a spectator, a pause, the end) and `tests::lobby`; `h3-server`'s `tests::whole_leave` (through a
  restart, the new host's pause, the late join after the end, the bound, the time over) and
  `tests::setup_begin` (a drop after Begin).
- **Checks** (GitHub's runners, by hand on 94f30b6): `ci.yml` whole (gates, coverage 100 %, replays,
  bench) and `clients.yml` whole. The clients' first run on that head missed one line of
  `h3-smacker`'s `build.rs` (712: an empty video, only when a property test draws one); its second,
  nothing changed, passed.
- **Next:** the client's half (T8b's chat lines `map.seat.away`, `map.seat.back` and GENRLTXT 471);
  `docs/06-security.md`'s lines, a `shared/` change.

### M8 T9 — the first hand test (kit `m8a`): each message waited for the server on Windows (2026-12-22)

- **The user's run** (kit from 8ea39a587, Windows 10): the lobby took seconds a press, over ten at
  times, and Begin was refused, `UploadExpired`; on Linux the same steps take milliseconds.
- **The cause:** `h3-battle-client`'s `net::dial` set the I/O thread's 5 ms read timeout (and the
  handshake's) on a copy of the socket's handle (`TcpStream::try_clone`). Linux shares the option
  between the copies; Windows keeps it to the handle it was set on. So each read waited until the
  server sent something, its ping (`ping_every_ms`, 15 s) at the latest, and what was queued waited
  with it; an upload idle for `host_map_piece_ms` (10 s) ended. A dial to a silent server never
  ended either.
- **The fix:** the thread waits on its queue (5 ms at most) and reads without blocking; a message
  leaves when it is queued. The handshake's timeout is set on the stream that reads, and Windows'
  own kind of a timeout fails the dial by the same words.
- **Proven on Windows** (GitHub's `windows-2025`, a scratch branch, run 51106266326):
  `a_message_leaves_at_once_while_the_server_is_silent` and `a_silent_server_fails_the_dial_within_
  its_wait` fail with the old `net.rs` and pass with the new one. Wine does not show it: its sockets
  are Linux'.
- **Left:** nothing in CI runs the clients' tests on Windows (the client lane's inbox). The user's
  other notes on the lobby: `map-client/e24-m8-lobby`, design-m8 §8.52.

### M8, the first hand test's lobby (kit m8a) (2026-12-22)

- **The start:** the kit's fix of the seconds of delay on Windows (`map-client/e24-m8-kit-fixes`,
  1888e65); `cross-lane` client (`h3-view`, `h3-client`, `h3-sdl`), no server or protocol change.
- **Built** (design-m8 §8.52): the network scenario screen's presses shown at once, the asks open by
  the link's word done to the server's last setup by its rules (`scenario/network/judge.rs`,
  `Link::unanswered`); the host's loading screen from Begin's press on; the hourglass while the
  Multiplayer dialog's network lets wait (`Multiplayer::busy`); the mouse wheel over the setup's chat
  (`h3_sdl::Event::Wheel`, `Scenario::wheel`); no transfer window over the loading screen, its bar
  growing with the host's file (`MCL-STUB-54` rewritten); the player's name in `settings.toml`'s
  `[network]` (`h3_client::network::name`).
- **Found while building:** Begin by a double press on a row went out before the row's selection;
  a host's press on a guest's handicap asked for its bonus too; an ask was taken as answered by
  another player's state that happened to show it.
- **Tests:** `h3-view`'s `network/tests/late.rs` (quick presses against late answers, a refusal in the
  middle, another's change in between, the host leaving with asks open, what the rules refuse),
  `network/tests/chat.rs` (the wheel), `multiplayer/tests.rs` (the late answer, the name kept);
  `h3-client`'s `network/setup/tests/late.rs` (the screens over `h3_protocol::setup`'s core, random
  presses), `network/name.rs`; `h3-map-client`'s `setup/tests.rs` (what is open, the pace's joining).
- **Checks:** CI's `clients.yml` by hand on 75af957 (run 51119636033: fmt, clippy, every test, the
  coverage 100 %): passed. `h3shell.py drawn --group network,multiplayer`: 13 recipes, 217 shots drawn,
  all exact, none not as recorded. `begin.online.window.sh` (the list, release) whole: both seats'
  records the server's, the refused Begin's box, no window over the loading screen on its stills, "Ann"
  and "Bob" in the two players' `settings.toml`.
- **Left:** the hand kit's shots `net-17` to `net-19` for the transfer's window; a guest's share of its
  first view (`MCL-STUB-54`: the server's word); the hourglass and the wheel by the user's hand.

### M8, the second hand test's sound (kit m8a) (2026-12-22)

- **The start:** the user's notes on parts 1 and 2 and his later run ("After saving and closing the
  dialog, no music played in either's main menu"); `cross-lane` client (`h3-client`,
  `h3-battle-client`'s shared sound), no server or protocol change. Design-m8 §8.53.
- **Found:** the map played at 127 whatever the settings, in every mode; the own turn's start asked for
  no track, so `AITheme` went on until the terrain changed (single player and network); the shell never
  looked at the focus, and the last change play had told stood for good after it; a guest's map began
  as if in front; no sound device with both settings at 0; `MainMenu` still decoding held play's music.
- **Read:** the sound manager's +0x84 (whose turn is heard) in all its places, the own turn's start
  (`turn_start_screen`, `player_turn_start`), the music's 36 call sites for the menus and the lobby.
- **Built:** `Sound::others_turn`, `own_turn`, `defended`, `always`; `Cue::Volumes`,
  `audio::Levels`, `Session::volumes`, `Dialog::volumes`, `Dialogs::read_again`;
  `HostSound::window_focus`, `forget_track`; the music in every report; `connect --window --cues`.
- **Tests:** `h3-map-view`'s `sound/tests.rs`, `timeline/tests/computers.rs` (a map of one terrain in a
  server's view: the tone, then the terrain's track), `timeline/tests/defends.rs`; `h3-map-client`'s
  `audio.rs`, `dialogs/tests.rs`, `play.rs`; `h3-client`'s `in_play/tests.rs`; `h3-battle-client`'s
  `audio.rs` (the focus after a game, a track still decoding).
- **Checks:** three runs of two windows under Xvfb with SDL's dummy sound (design-m8 §8.53, "Checked in
  two windows"); CI's `clients.yml` by hand on the branch's head: see the pull request.
- **Left:** `MCL-STUB-81` to `-83`, MCL-Q185 to Q187; the user's ears on Windows.

### M8, a battle's time and its chat (the second hand test) (2026-12-22)

- **The start:** the user's word on part 3 of kit `m8a` (`blue.txt`: 2.2 minutes at 44 s in, then a line a
  second from 9 to 1 in the battle's log); `map-client/e24-m8-hand-time` on the lobby's branch;
  `cross-lane` server (`h3-protocol`, `h3-server`, protocol v160) and client (`h3-view`, `h3-ui`,
  `h3-battle-client`).
- **Read:** the battle's chat (`combat_dialog_create`'s text and edit, 0x472600 to 0x472850, 0x473290),
  against §8.30 and §8.37, which had the chat frozen through a battle; the turn's warnings' schedule again
  (`turn_timer_poll`): theirs.
- **Built** (design-m8 §8.55): no limit in a battle between two players' sides unless `battle_ms` sets one;
  the map's own chat over the battlefield, in and out of the battle, with a line typed in it; the battle
  clock's warnings and run-out in it, no longer in the log.
- **Tests:** `h3-protocol`'s `a_battle_between_players_without_a_limit_runs_no_clock_and_holds_the_turns` (a
  day idle, nothing played; the attacker's turn on with what it had), `h3-server`'s `a_map_offer_is_
  configured` (absent, 0, set) and `a_game_s_clock_keeps_its_battles_limit_or_none`; `h3-map-view`'s
  `battle_chat/tests.rs`, `the_chat_a_battle_leaves_takes_the_map_s_place_at_its_hand_over`; `h3-ui`'s
  `chat/tests.rs`; `h3-view`'s `battle_chat/tests.rs` and `a_line_typed_takes_the_keys_before_the_battles_and_
  the_windows`; `h3-map-client`'s loopback `a_battle_without_a_limit_holds_the_turn_and_both_talk_in_its_chat`;
  `h3-battle-client`'s `the_chat_s_lines_lie_over_the_field_under_the_army_windows` (on the installation).
- **Checks:** on e8c2ee5e2, by hand on GitHub: `clients.yml` (run 51144350532: fmt, clippy, every test, the
  coverage 100 %) and `ci.yml` (run 51144304357: the gates, coverage, replays, bench): passed. Locally on the
  installation: `h3-battle-client`'s tests, `h3-map-client`'s `play::tests` and `exe.py check`, `cited`,
  `sounds --check`. `duel.online.window.sh` whole (its limit of 30 s set by the server; Red now says a line in
  the battle): the line in both windows' chats, ten warnings and the run-out in Red's, the last six of them
  on the map after the battle, Red's turn on with the time it had, both records the server's; every frame exact and the
  headless loop's the same.
- **The number:** built as protocol v159; `master` took that for M7's Artifact Merchants (#1797), so it is v160
  since the merge.
- **Left:** the host's control (MCL-Q190); Escape's kept line (MCL-Q191); the chat behind a dialog over the
  battle and Auto Combat while a line is typed (`MCL-STUB-87`).

### M8, the first game's end by hand (kit m8a) (2026-12-22)

- **The start:** the user's second hand test, part 3 on (`map-client/e24-m8-hand-end` from the lobby
  branch, `master` d7d4551 merged in); `cross-lane` client (`h3-view`, `h3-client`, `h3-sdl`), no
  server or protocol change.
- **Built** (design-m8 §8.54): the mouse shown under every box and through another player's turn
  (`Loop::open_box`, `Loop::defended_left`, `Dissolving::shown`, `leaving::gone`); the server left
  without waiting for its goodbye after play in the shell (`Remote::part_at_once`), the lost screen
  without the original's 1.5 s of sleep in the client's profile (`lost::slept`, MCL-Q188), the map
  without the last box shown before play ends (`window::last_frame`), the end's times told in the log
  (`h3_client::black`, `h3_sdl::Window::shown_at`); the clip in Quick Combat's result window
  (`timeline::clip`, `paint::clips`, `h3_view::clip::Reel`; `MCL-STUB-41` lifted).
- **Read:** `network_map_message` 0x482010 whole, `mouse_show`'s argument (`docs/exe/map.toml`).
- **Found while building:** the mouse was hidden under Quick Combat's own boxes too, in every mode, and
  under a vanquished player's box on this machine's computers' turns.
- **Sounds:** none new; the clips have no sound track, the ledger unchanged.
- **Tests:** `h3-map-view`'s `timeline/tests/cursors.rs` (the hand test's case, a box over a computer's
  turn, a pickup in sight; `Loop::mouse_held` after every millisecond of every timeline test: six
  tests failed by it before the fix), `clips.rs`; `h3-view`'s `clip/tests.rs`, `shell/lost/tests.rs`;
  `h3-map-client`'s `remote/tests/leave.rs`; `h3-client`'s `black.rs`.
- **Checks:** CI's `clients.yml` by hand (run 51160579720 on 94eedcb: fmt, clippy, every test, the
  coverage 100 %): passed. `end.online.window.sh` and `quick.online.window.sh` (release) whole: every
  frame read back, afresh and headless the same, the records the server's. The original's
  `battle-won-quick` recorded for 5.2 s: the clip's 71 changes at our times, two stills exact but the
  cursor. `h3map.py drawn` over 12 sequences with boxes, battles and computers' turns: all the same.
  `h3shell.py drawn --group end`: the clips exact as before; the `fade` lines of its five recipes with
  an end are not as recorded, and were not before this change (the same pixels by an earlier build).
- **Left:** MCL-Q188's answer; another player's pickup dissolves on the waiting machine, where the
  original takes the object off at once; the mouse and the clips on the user's Windows by his hand.

### M8 T9 — the hand test of the kit `m8a`, the user's results (2026-12-22)

On the user's Windows 10 PC, a server and two windows; his notes and the programs' logs in his
`clients/out/win/m8a-run1` to `-run3`.

- **First run** (the kit before, protocol v153): Begin refused (`UploadExpired`), every press ten
  seconds late: the socket's read timeout on Windows (above, "each message waited for the server").
- **Second run** (989c2e0, v158): the lobby, Begin, both days, the other's walks, the chat, a battle of two
  humans in both windows: well. Found: the menus' music through the lobby and the map, the volumes without effect
  outside battles, the map unheard on Blue's turn (§8.53); the mouse unseen under the elimination's box, the black
  before the defeat's film, no film in Quick Combat's result window (§8.54); three minutes a side in a battle too
  little, unlimited wanted unless the host or a (ranked) server sets it, the warnings in the chat (§8.55). Part 4
  could not be played: Blue's hero stood in its town as it was beaten, so the town fell too (the sheet's fault).
- **Third run** (the same kit, `n`): a closed window back in its seat, the server killed for ten seconds and both
  windows back by themselves, Save for another day and back, Main Menu, the town taken, the end: well. Found: no
  music in the main menu after Save (§8.53). Each window tells the other's short absence after a server's restart
  ("no harm", the user: left).
- **His answers:** Save as it is, since the server keeps every move anyway (MCL-Q148 (b) stands); Main Menu gives
  the seat up, a closed window keeps it for five minutes (MCL-Q149 (a) stands).
- **Left:** the second look with the fixes (the kit's new sheet, 15 minutes), the optional week on Judgement Day.

### M8 T10, the lobby's and the battle's client items (2026-12-22)

- **The start:** the queue's "E24 M8 T10", items 8, 9, 11, 18, `MCL-STUB-87` and the second gap of E22's try;
  `map-client/e24-m8-t10-lobby` on the second hand test's branch (ef48a7f87); `cross-lane` client (`h3-view`,
  `h3-ui`, `h3-battle-client`, `h3-client`), no server or protocol change.
- **Read again:** `battle_controls_state` 0x4782D0 and `battle_loop_turn` 0x4740D0 (the stop is read only while
  the side to act is played here, 0x474195; the network's messages in the battle's loop alone, 0x4743F7),
  `edit_key` 0x5BAC50's end (the line count of the text before the character), `dplay_error_text` 0x497C50.
- **Built** (design-m8 §8.58): the options and Auto Combat's switch on a turn a human plays elsewhere
  (`Auto::against`, `Autoplay::away`, `Battle::away_turn`, `takes_button`), the opponent's actions waiting behind
  the options; the chat behind a dialog as it was drawn last, a key typed under Auto Combat its stop
  (`MCL-STUB-87` lifted); the second box after a join refused on a server Search found (`multiplayer::Reason`);
  the Host's and Search's edits by the original's line count (`Form::wrapped`); the setup's ping under "Server";
  a begun game open in the list to the holder of a kept seat, Join taking it again (`Network::take_again`).
- **Found while building:** in a network battle of two humans Auto Combat is offered at all, where the original
  disables it in every battle of two humans (MCL-Q197).
- **Tests:** `h3-view`'s `auto`, `panel`, `scene`, `shell/multiplayer` and `form` tests (the coverage's);
  `h3-battle-client`'s `the_options_and_auto_combat_are_the_player_s_while_a_human_elsewhere_acts` and
  `a_key_typed_in_the_chat_stops_auto_combat_and_is_no_letter` (on the installation); `h3-map-client`'s
  `a_battle_without_a_limit_holds_the_turn_and_both_talk_in_its_chat` (Blue's chat behind a dialog); `h3-client`'s
  `a_join_refused_on_a_server_search_found_says_why_in_a_second_box` and
  `a_game_begun_is_open_to_its_seat_s_holder_and_join_takes_the_seat_again`.
- **Checks:** CI's `clients.yml` by hand on the branch's head (run 51191940717: fmt, clippy, every test, the coverage
  100 %): passed. Locally on the installation: the tests above; `h3shell.py drawn` of `net-host`, `net-search`,
  `net-stages`, `mp-tcp`, `mp-new` and `hotseat-names`: 171 of 171 shots exact, as recorded.
  `begin.online.window.sh` whole, its second round now with Blue's seat taken again from the main menu (the begun
  game's row open, Join, the map on day 2, his turn): both records the server's, every frame exact.
  `duel.online.window.sh` whole: the chat's lines, warnings and run-out as before, both records the server's.
- **Left:** MCL-Q196, MCL-Q197; a refused Host says nothing (MCL-Q127).

### M8 T10, the server's items: a turn's time, a turn's targets, a leaving defender, computer-only colours (items 12 to 15) (2026-12-22)

- **The start:** the user's answers of 2026-12-22 (MCL-Q168 (b) with Q167 (a), Q171 (b), Q152, Q100);
  branch `map-client/e24-m8-t10-server` on the second hand test's fixes; `cross-lane` server
  (`h3-protocol`, `h3-server`, protocol **v163**), engine (`h3-game`, `h3-battle`) and client
  (`h3-battle-client`).
- **Read:** `network_player_left` 0x47A500 whole again, `battle_experience` 0x46A350 (the 500 off after any
  retreat), `adventure_battle`'s end of a computer's attack whose defender dropped (0x4AE156: no retreat
  flag, the hero gone: MCL-Q192); the rest as §8.49 and E27's design have it.
- **Built** (design-m8 §8.56): `TurnBegun`, `GameClock::begins`, `Clock::begin_ms` and the journal's
  `Begun`; `GameQuery::BattleTargets`, one question a turn from the battle's seat; GAM-END-010
  (`h3_battle::forfeit`, `GameState::side_command`, `GameSession::due`), the box GENRLTXT 417 before the
  attacker's result window, the chat's line after the battle; `whole::kinds`, `MapOffer::kinds`; the
  headless host's stall of the inbox (`headless::coloured`).
- **Old journals:** open as they were timed and played (no wait, a handed-over defender's side the
  computer's); no replay format, state hash or golden replay changed.
- **Tests:** `h3-protocol`'s `game_word.rs` (the word, the bound, a command and a setting, a restore, no
  seat), `game_leave.rs` (a resigning and an absent defender, an attacker fought on for, a journal cut
  between the two commands and one from before), `game_query.rs` (the whole turn's targets against the
  single queries over the golden battles, their bound with every spell in the book), `lobby.rs`;
  `h3-game`'s `battles.rs` and `aftermath.rs`; `h3-server`'s `clock.rs` (the word over the wire and in the
  journal), `host_map_store.rs` (the colours' kinds), `journal/whole.rs`; `h3-map-client`'s
  `play/tests/word.rs` and `duel.rs` (`a_defender_who_leaves_the_game_has_retreated_and_is_told_in_the_
  battle_first`), `setup/tests.rs`; `h3-battle-client`'s `a_leaver_s_box_closes_by_its_ok_or_by_itself_
  the_battle_going_on`.
- **Checks:** on 5f8555a8b, by hand on GitHub: `ci.yml` (run 51181786463: the gates, coverage 100 %, replays,
  bench) passed; `clients.yml` on 6c579116e (run 51175953330: fmt, clippy, every test, coverage 100 %) passed.
  Locally on the installation: the leaving defender's run (design-m8 §8.56, "Run by hand"); `exe.py check` and
  `cited`. The last head's runs: the task's report.
- **Left:** MCL-Q192 (a human who leaves under a computer's attack); `MCL-STUB-90` (the attacker's time
  under his result window); the runners that lost their `--computer 2` run by the lead with the merge.

### M8 T10 item 19 — the system options on the map (2026-12-22)

- **The start:** `map-client/e24-m8-t10-options` from the second hand test's branch (600374e05). Client only:
  no server, engine or protocol change.
- **Read:** every reader of the settings' globals; `tile_click_path`'s path branch, `hero_move_loop`'s start and
  end, `network_hero_step` 0x481ED0 whole (`docs/exe/map.toml`).
- **Built** (design-m8 §8.60): Walk Speed, Computer Walk Speed, Blackout Computer, Window Scroll Speed, Show
  Route and Move Reminder from the host's settings at a view's start and from a dialog's close on
  (`timeline/options.rs`, `Hosted::options`, `Replay::set_options`; `h3-map-client`'s `window/options.rs`), in
  a single game, a hot seat and a network game. Ctrl and a click show a path without walking it
  (`Action::PathPress`). The map covered through a computer's turn under Blackout.
- **Found by reading:** in a network game another human's walks go at the viewer's Enemy Speed and Blackout
  hides them; with Show Route off a red path still shows for a hero out of points.
- **Found while building:** a record's walk judged seen by the engine moved the view under Blackout.
- **Already so, checked:** Town Outlines (read as the town opens), Quick Combat (§8.39); Video Subtitles has no
  reader on the map. **Stub:** `MCL-STUB-96`, Animate SpellBook.
- **Sounds:** none new, the ledger unchanged.
- **Tests:** `h3-map-view`'s `timeline/tests/options.rs` (each setting's every value against the read table, a
  change in the middle of play and of another's step, the others' walks in a server's view at each speed);
  `h3-map-client`'s `window/options.rs`.
- **Checks:** on 79feb16fc (`master` 54e5d3738 merged in), by hand on GitHub: `clients.yml` (run 51193927596: fmt,
  clippy, every test, the coverage 100 %): passed; `check-lane`, `check-stubs`, `check-exe-map`, `check-docs` and
  `exe.py check`, `cited`. On the installation: `h3-map-client`'s `play`, `window` and `dialogs` tests (160),
  `h3-client`'s `in_play` and `replay_play`; `h3map.py drawn` of the walks, the computers' turns, the attacks
  and the `game-*` records: every frame and line as recorded. The shell played headless on Arrogance: the options set in the
  real dialog (Hero Speed 4, the scroll 3, Show Route and the reminder off), then one click a walk with no
  path left after it and End Turn without a question; a `settings.toml` with Walk Speed 1 and Show Route off held
  from the next start (a new frame every 50 ms, four tiles in 800 ms).
- **Left:** `MCL-STUB-96`; the cover's time with E31's computers (`MCL-STUB-5`); two windows on a server at each
  Enemy Speed, and Blackout, by hand (tested in the timeline alone).

### M8 T10, the view's items 2, 3, 5, 10 and 17 (2026-12-22)

- **The start:** T10's list; `map-client/e24-m8-t10-view` on the second hand test's fixes; the client alone.
- **Read:** `town_select`, `town_list_update`, `tile_click_path` from 0x40AA25, `hero_move_loop`'s modes 3 and
  5, `town_visit`'s redraws, `network_battle` and `hero_select`'s list lookup, `minimap_draw`'s gate,
  `ai_shield_draw`, `covered_view_redraw`'s callers, message 1016, `adventure_key_down`'s Enter.
- **Built** (design-m8 §8.57): a town just taken in the list with its choice; an ally's town selected; the
  attacked hero or town selected and the window raised; the shield as read, and the minimap drawn on the
  others' turns (it never was); a decision open as a view opens asked by its box.
- **Tests:** `h3-map-view`'s `timeline/tests/towns.rs`, `shield.rs`, `opened.rs`, `defends.rs` (what an attack
  selects), `battles.rs`; `tests/engine/changes.rs` (a town taken, a decision open at a record's start),
  `notice/tests.rs`; `h3-map-client`'s loopback `play/tests/opened.rs` (a School's choice and a level-up open
  for a client that kept nothing: on the installation; since the merge with M6 every window a hero's visit
  opens and a Shipyard's dialog, over a hot seat), `rejoin.rs`. The runner `rejoin.online.window.sh` answers its
  three level-ups by their boxes; it found the levels after the first given twice to the headless check.
- **Lifted:** `MCL-STUB-58`; **new:** `MCL-STUB-92`, `-93`, MCL-Q194, `-195`.
- **Left:** the town list's order on later days (MCL-Q38); an ally's town screen from afar (MCL-Q195).

### M8 T10, the engine's and the wire's items 16, 4, 6 and 7 (2026-12-23)

- **The start:** T10's list; `map-client/e24-m8-t10-wire` on `map-client/e24-m8-t10` (6df7fe814), its later merges
  taken in. Its first commit mends the merge (`WireU64` imported twice in `h3-protocol`'s `query.rs`), a later one
  `Visit::scholar` in `open_visit`.
- **Read:** every write of the hero's +0x47 (`exe.py grep`), `scenario_loss_test`'s team test.
- **Built** (design-m8 §8.59, protocol v163): `state/facings.rs`, `HeroView::facing`, `HeroTurned`,
  `HeroSighted::facing` (ADV-MOV-017, new in the catalog); `HeroSighted` to an ally at a garrison exit;
  `GameState::end_town`, `GameOver::town`; `PLAYER_CHARS`; the client's own facings removed.
- **Tried and dropped:** the facing as a byte on `HeroOnMap` (+0.65 % on the fork workloads, which stand at +1.8 % of
  their 2 %: five red) and a block of its own (+0.55 %: three red); in the visit marks' block a fork pays nothing.
- **A recording nearer to the original's:** `game-ai-boat`'s day 3, where Blue's hero takes the gold above him
  without a step: he turns up to it now, as the original's timeline has him from 4460 (its seven frames'
  digests in `drawn.txt`); the pile's dissolve and the view on him stay MCL-Q46's. The other 36 records played
  from the engine's games (`game-*`, `seat-*`) as recorded.
- **Checks:** GitHub on the branch: `clients.yml` (51223593855) and `ci.yml` (51219783914: gates, coverage 100 %,
  bench, replays: no golden moved). On the installation: `h3-map-client`'s hot seat, script, running map, re-join, end,
  opened and town tests (119); the records above; over a local server `end.online.sh` and `duel.online.window.sh`
  (both windows' frames exact, the headless loop's the same).
- **Found by CI, not of these items:** the plans' hygiene (`h3-map`'s `a_viewer_learns_nothing_it_cannot_see`) met
  another player's battle decided at its start (GAM-BAT-018, E31) that left a monster of another word in one game
  alone: `outcome` compares the words now, the seed pinned.
- **Tests:** `h3-adventure`'s `state/tests/facing.rs` and the visits' (each turn told); `h3-game`'s
  `goals.rs` (whom the end's town is named to); `h3-protocol`'s `game_fold.rs` (the goldens' fold equals the view
  with the facing after every command; an ally's view of a garrison exit), `setup.rs`; `h3-server`'s `setup.rs`;
  `h3-map-view`'s `engine.rs`, `engine/changes.rs`, `ending.rs`, `turn/tests.rs`, `told.rs`; `h3-client`'s
  `network/tests.rs`.

### M8, the "your turn" notice and the waiting player's minimap (MCL-Q186 (b), MCL-Q194 (b)) (2026-12-23)

- **The start:** the user's answers of 2026-12-23, 09:58, both exceptions to the original; the client alone, on
  T10's merge.
- **Built:** the window's button in the task bar flashing from the viewer's turn's start until the focus or the
  turn's end (`h3_sdl::Window::flash`, `Loop::turned`, `window/front.rs`'s `Flash`), beside the tone, no box, no
  window raised (design-m8 §8.53); in a server's game no shield on the minimap (`Minimap::shield`,
  `Loop::passed` gone; `timeline/shield.rs` now `minimap.rs`: the minimap drawn on the others' turns, the
  hot seat's and single game's shield as before) and no cover, as there was none (§8.57, §8.60).
- **Found:** a turn that opens with an event's boxes had no tone; tone and flash come before the boxes now, as the
  original's window (0x419F48 before 0x419FCD).
- **Tests:** `h3-map-view`'s `timeline/tests/turned.rs`, `minimap.rs`; `h3-map-client`'s `window/front.rs`.
- **Checks:** two windows over a local server under Xvfb (the map of `end.online.toml`): Blue's without the focus
  as its turn began behind its box: X11's urgency mark set, gone at the focus; both windows' frames exact, the
  headless loop's the same. `h3-map-client`'s play tests on the installation (142). CI: the pull request.
- **Lifted:** `MCL-STUB-81` (the box is not wanted).
- **Left:** the button itself on the user's Windows.

### M8, the last items: an ally's town screen from afar (MCL-Q195, 2026-12-23)

- **The start:** the user's answer (a) of 2026-12-23; `map-client/e24-m8-last-ally` on `map-client/e24-m8-last`;
  `cross-lane` town and server.
- **Read:** the town screen's owner tests, every window's (`exe.py`; TWN-VEW-004's source, design-m8 §8.57).
- **Built:** a town's buildings told to its owner's team at any time but the Vortex's flag (`h3-game`'s
  `town/view.rs`, `h3-towns`' `world.rs`); the screen's facts, the rumour and the Thieves' Guild with them; the
  client's screen from the map, read alone (`hover::Facts::afar`, `Screen::reads`), a dwelling's hire read-only in
  any ally's town, the screen's end with the town lost. No protocol version, state, hash or replay moved.
- **Tests:** `h3-game`'s `town/tests/view/team.rs`, `market/ally.rs`, `screen.rs`; `h3-towns`' `world/tests.rs`;
  `h3-map`'s `an_ally_s_town_shows_its_buildings_to_the_team_and_tells_their_changes` (random play in teams of
  two); `h3-protocol`'s `an_ally_s_town_folds_as_observe_shows_it`; `h3-map-view`'s `services/tests.rs` and
  `town_played.rs`; `h3-map-client`'s `play/tests/afar.rs` (a hot seat's and the loopback's: on the installation);
  `map/games/town-afar.window.txt` in the window (50 of 50 frames exact, the headless loop's the same).
- **Lifted:** `MCL-STUB-92`; **new:** `MCL-STUB-85`, `-86`, MCL-Q180. **Sounds:** none new.
- **Left:** MCL-Q180 (what an ally's town serves); the ally's garrison hero (`MCL-STUB-86`, after M7's T9).

### M8 T9 — the second look at the kit `m8a`, the user's results (2026-12-23)

Kit 4 (3c15fc09a: T10's state, protocol v163) on the user's Windows PC, the whole sheet played; his notes in the chat of
2026-12-23, 17:04.

- **Well:** the presses at once in both windows, the wheel over the chat, no flask window, the focus and the menus' music
  (MCL-Q185 (a) stands), both volume bars at once, the own turn's tone and music, Quick Combat's and the battle's films,
  the chat in a battle, Auto Combat and the options on the opponent's turn, the music after Save, both players back
  through the menu, the mouse over the elimination's box, the defeat's film at once.
- **Found:** (1) lines of the lobby's chat lost when said quickly (`lines_per_second = 3`: the fourth in a second goes
  nowhere); (2) the music's bar changes the map's surroundings' sounds; (3) the battle's opening tune over the other
  players' song; (4) a hero who surrendered gone from the winner's map without the dissolve; (5) a walk's points taken at
  its end (MCL-Q39 (a), "The last task"); (6) no path for later days (MCL-Q88 (a), the same); (7) a stopped game goes on
  from New Game's list as soon as one player is back, the other's seat the computer's after five minutes, which one can
  use; wanted as the original's: Load Game, Multiplayer, TCP/IP, a save hosted, a lobby for all, one start.
- **Then:** (1) to (4) and (5), (6) (taken out of "The last task" ahead of time) the same evening, below; (7) read and
  designed (§8.63), answered by the user at 18:52 (MCL-Q198 (a), Q199 (a): both the original's), its own pull request.

### M8, the walker of the other's turn back on its tile (the hand kit `m6b`, 2026-12-23)

- **The start:** the play-through of `m6b` before it went out; the coordinator's word to mend it here;
  `map-client/e24-waiting-view-fix` from 85181924e. The map client alone.
- **Found:** in a server's view, after another player's hero walked in sight, the waiting viewer's own hero chosen in
  his list was not drawn and the other's stood in its place; by the minimap the other's was gone from its tile. Since
  T5b2c1, in every walk that had ended; a boat boarded at a walk's end stood empty until the next walk.
- **Read:** `hero_move_step`'s remote branch, `network_hero_step`, `hero_select`, `adventure_hero_stop` and its callers
  (design-m8 §8.24; `docs/exe/map.toml`: `network_steps_animated` 0x682A38 new, three entries corrected).
- **Built:** `Loop::rested`, `Loop::put_back`; a step after a rest centres the view before it lifts the hero.
- **Tests:** `timeline/tests/walkers.rs` (four; three fail without the mend, the fourth holds the one machine's turn as
  it was), `play/tests/graft.rs`' own case over the loopback.
- **Asked and answered:** MCL-Q336 (the original's remote hero jumps and moves no view): the user's own design, the walks
  replayed at the own turn's start: "E24 M8 T11" in the queue. Ours kept until then. **Sounds:** none new.

### M8, the second look: the chat's lines, the Music bar, a battle's opening, the loser's leave (2026-12-23)

- **The start:** four findings of the user's hand test; `map-client/e24-m8-look2-client` on master (7d8785255),
  merged with #1820 (protocol v166). `cross-lane` server (`[limits] lines_burst`) and client. No protocol change.
- **Read** (`exe.py`): the system options' Music bar (0x5B33ED), `music_volume_apply`, `music_volume_tail`,
  `ambient_sounds_at`, `play_music`'s and `play_sample`'s tests for 0; every user of `music_stream` 0x69FE78 and
  every caller of `music_fade_out`; `battle_start`, `network_battle`, `covered_view_new_week`; `adventure_battle`'s
  two ends, `network_map_message` 0x4821B7, `sim_apply_losses`.
- **Built:**
  - *The chat* (design-m8 §8.29): `h3-server`'s `net::Lines`, a burst of 10 before 3 a second; the client's queue
    `h3_map_client::lines::Lines`, 8 at once and then two a second, through Begin and a lost connection; a
    refused line told to its sender. In play a refusal had ended the seat's game.
  - *The volumes* (§8.53): the Music bar moved no loop; what the user heard is in the terrains' songs.
    `MCL-STUB-82` lifted (0 and back, as the original's).
  - *A battle's opening* (§8.53): as the original's already, the map's track under the start tune (MCL-Q181);
    found beside it: a hot seat's human whom a computer attacked fought without music, mended (`Player::lend`).
  - *The loser's leave* (§8.54): the timeline had it for every loser and every machine, a late window left it
    out: `Replay::dissolving`, the clock's stands, the report's `a dissolve shown in … steps`.
- **Tests:** `h3-server`'s `tests/setup.rs`, `net.rs`; `h3-map-client`'s `lines.rs`, `remote/tests`, `setup` tests,
  `audio.rs` (SDL's dummy device), `play/tests/loser.rs`; `h3-map-view`'s `sound/tests.rs`,
  `timeline/tests/options.rs`, `finds.rs`; `h3-view`'s and `h3-map-view`'s chat tests; `h3-battle-client`'s
  `audio.rs`.
- **Checks:** GitHub on the branch: `clients.yml` (51427621240) and `ci.yml` (51421712408: gates, coverage,
  replays, bench), again on the last merge (the pull request names them). On the installation: `h3-map-client`'s
  own tests whole (419). Over a local server `duel.online.window.sh`: the dissolve's 8 steps in both windows, 425
  and 778 frames exact, the headless loop's the same. A surrender filmed in the debug build before and after.
- **New:** `MCL-STUB-88`, MCL-Q181. **Sounds:** none new; 0x599650's row built.
- **Left:** MCL-Q181's answer; `MCL-STUB-88`; what the user's own computer shows of the loser's leave.

### M8, the second look: a walk's points step by step, a path past today's reach (2026-12-23)

- **The start:** the user's notes of the second look (kit 4): the points still went at a walk's end, no path for
  further days. The epic's "The last task", MCL-Q39 (a), MCL-Q92 (a), MCL-Q88 (a), MCL-Q37 (a)'s days;
  `map-client/e24-m8-look2-walk`; `cross-lane` client for the save's table.
- **Read:** every writer of a hero's destination, the click's branch, the choice of a hero, the unpaid step
  (`exe.py`; design-m8 §8.62, `structs.toml`).
- **Built:** each step's points and fog in the timeline (`engine/played.rs`), a visit's change after its box; the
  heroes' destinations and the host's ways (`timeline/goals.rs`, `reach/ways.rs`, `window/ways.rs`), the
  cursor's days (`hover::Hover::cursor_in`), kept from view to view and in the save (`[[save.goals]]`). No
  server, engine or protocol change.
- **Recorded in the original:** `game-path`, a path over two days; `game-walk`, `game-day`, `seat-human-hero`,
  `find-swan-pond` again: their MCL-Q39 and MCL-Q92 gaps gone, every frame exact but MCL-Q81's three.
- **Tests:** `h3-map-view`'s `timeline/tests/goals.rs`, `reach/ways/tests.rs`, `engine.rs`
  (`a_record_s_walk_takes_its_points_and_lifts_the_fog_step_by_step`); `h3-map-client`'s `window/ways.rs`,
  `play/tests/ways.rs`; `h3-client`'s `save/tests.rs`; `map/games/route-days.window.txt` in the window.
- **Lifted:** `MCL-STUB-55`; **new:** `MCL-STUB-89`, MCL-Q189. **Sounds:** none new.
- **Left:** MCL-Q189's answer.

### M8, the second look: a network game saved and loaded, read and designed (2026-12-23, docs only)

- **The start:** the user's note on Save and New Game's list (the kit's second look), with Save's "ideally, save and
  continue"; `map-client/e24-m8-look2-load`.
- **Read:** the save (`game_save`, its header, the autosave), the load's slots, seats, start and first turn
  (`scenario_slots_load`, `scenario_players_init`, `scenario_load_begin`, `game_load`), the guest's mode by the host's
  1024; `docs/exe/map.toml`: 2 entries new, 10 corrected. No recording (Wine opens no session).
- **Designed:** design-m8 §8.63: the server keeps the save as a mark in the game's journal, the saver's client its
  key; play goes on; Load Game's TCP/IP with the lobby in its load mode; a game nobody is in stops; the exploit's ways
  and what closes each; six parts, 13 hours; a first step of 2.
- **New:** MCL-Q198, MCL-Q199; `MCL-STUB-97` named for its builder (no code yet). MCL-Q196's (b) follows from the
  user's words. **Sounds:** none.
- **Left:** everything to build; the original's load lobby by hand in the kit `m8-net`.

### M8, the second look: the server's part of a network game's saves and loading (2026-12-23, protocol v168)

- **The start:** design-m8 §8.63 (P1 to P3), the user's MCL-Q198 (a) and Q199 (a); `map-client/e24-m8-look2-load`,
  `cross-lane` server.
- **Built:** *Save* as a mark in the running game's journal, told its seat alone with its key; an automatic one a seat
  at the start and at each of its turns' ends; `saves = false`; the bounds, the age, `backup`, `restore`, `check`.
  *The lobby in load mode*: the host's own saves by their keys, the server's word of the one selected, colours by
  arrival and the host's flags, Load seating all in one step in a game of its own; a colour nobody took the
  computer's, a computer's taken over. *A game nobody is in* counts no time, stops after two minutes or a longer
  absence of the server, and is its players' automatic saves then; the pause gone from whole games.
- **Read:** nothing new. The differences from the design: §8.63, "As built".
- **Tests:** `h3-protocol`: `game_saving`, `game_loaded` (a golden game loaded wherever it was saved), `setup_load`
  (hostile messages); `h3-server`: `saves`, `loads`, `whole_empty`, the backup's every moment with a game kept meanwhile.
- **New:** none (no stub, no question). **Sounds:** none.
- **Left:** the client's parts P4 and P5 (`map-client/e24-m8-look2-load-client`), P6 together; whether a save's list
  should show a Random town and hero as drawn, as the original's does (it stays Random: an opponent's would be told
  in the middle of a game).

### M8, the second look: a network game saved and loaded, the client's parts (P4, P5, P6's core; 2026-12-23)

- **The start:** design-m8 §8.63 with the user's answers MCL-Q198 (a) and MCL-Q199 (a);
  `map-client/e24-m8-look2-load-client` on the server's `map-client/e24-m8-look2-load` (protocol v168).
- **Built, saving:** System Options' Save and the key S (new in every mode) open the save screen in a server's game on
  anybody's turn; the server is asked, play goes on, GENRLTXT 351 or a refusal's words come with its answer; the small
  `.GM<n>` file (the save's place, its key, what a list shows; its owner's alone) and `AUTOSAVE.GM<n>` at each own turn's
  end; the players' names after a return. Gone: Save's stop for the day, its question and its words.
- **Built, loading:** Load Game, Multiplayer, TCP/IP: Host with one's own saves of the open server, the lobby in its load
  mode (names on colours, the flags, the chat, nothing else), Load for all at once; a guest by either menu; a running
  game that holds a seat of this machine under Load Game alone. Headless: `connect --saves`, `--save`, `--load`.
- **Tests:** `h3-view`'s `network/tests/load.rs`, `multiplayer/tests.rs`; `h3-client`'s `save/kept/tests.rs`,
  `network/tests.rs`, `network/setup/tests/late.rs` (random presses in a load against the server's own rules);
  `h3-map-client`'s `remote/tests/saves.rs`, `setups/link/load.rs`, `setups/connect.rs`, `play/tests/saves.rs`;
  `h3-map-view`'s `timeline/tests/dialogs.rs`.
- **Runs against the server:** `load.online.sh`, `load.online.window.sh`; the older `begin.online.window.sh` (Blue's
  return now by Load Game) and `leave.online.window.sh` (both save and play on).
- **Fixed on the way:** `Loop::under_dialog` in the ask's own millisecond (§8.63, "As built").
- **Stubs:** `MCL-STUB-97` new (local saves are not hosted); `CLT-STUB-6` narrowed. **Sounds:** none new.
- **Left:** P6's rest (a third seat missing, the kit); P7, a local save hosted; the original's load lobby by hand.

### M8 T11: the others' turns shown at the start of one's own (2026-12-24)

- **The start:** MCL-Q336, the user's design of 2026-12-23; `map-client/e24-m8-t11` on the second look's branch (#1827,
  protocol v167). The map client alone; no server, engine or protocol change.
- **Read** (`exe.py`; design-m8 §8.64): every "again" and "undone" method of the twelve turn records, `step_seen`,
  `hero_walk_animation`, `hero_select` under 0x696A04, `remove_map_object`'s third argument. 0x49B800 and 0x49B960
  are records' methods, no network handlers, as the address map had them.
- **Built:** `timeline/missed.rs` (the turns taken at once, the map before and after kept, the walks shown again, a hot
  seat's rest of the wait), `Draw::replaying`, `Action::Down`; the window's keys while they show, two lines in its
  report. `Loop::rested` gone.
- **Found with it:** another player's hero told elsewhere by a teleport went back to his old tile at the next choice of
  a hero (since T9). And a hang of the second look's paths (design-m8 §8.62; every mode): a view that opened with the
  mouse over a tile past the day's reach asked the way there for ever and showed no frame. `judgement-day.window.txt`
  met it on Red's day 2; mended in a commit of its own (`window.rs`, no way asked before the first frame).
- **Tests:** `timeline/tests/missed.rs`, `play/tests/missed.rs`, `graft.rs`; `paint/running` compares a server's
  waiting view too; the waiting tests of `defends`, `walkers`, `waiting`, `options`, `ends`, `clips`, `cursors`,
  `turned` told anew.
- **Checks:** GitHub's `clients.yml` on the branch (51463536846, coverage with it). On the installation, in windows:
  `judgement-day.window.txt` whole, the hot seat's eight days (16 views, 2 438 frames read back exact, 2 470 changes as
  the headless loop's, its replay the script's byte for byte, the walks shown again at four hand-overs); over a local
  server `defend`, `duel`, `judgement-day`, `levelup`, `quick`, `rejoin`, `end`, `exit` (`*.online.window.sh`), stills of
  `defend`'s walk looked at.
- **New:** MCL-Q179, MCL-Q193. `MCL-STUB-84` not needed. **Sounds:** none new.
- **Left:** the two answers; the Adventure Options' button (`MCL-STUB-7`).

### M8, MCL-Q193: attacked while waiting, the walks before the battle (2026-12-28)

- **The user's answers of 2026-12-28:** MCL-Q193, a third way of his (the walks missed so far before the battle, the
  attacker's last; only the later ones at his own turn), built here; MCL-Q179 (a), MCL-Q181 (a) and MCL-Q180 (a), each as
  built. `map-client/e24-m8-attack-walks`, the map client alone; no server, engine or protocol change.
- **Built** (design-m8 §8.64, "Attacked while waiting"): `timeline/before.rs` (the battle that waits for the walks, their
  share of a limited battle's time), `timeline/parts.rs` (a place in a turn, a turn's walks from one place to another),
  `timeline/missed.rs` (what is missed begins anew after each battle; the walks end at the turn or the battle),
  `timeline/defend.rs` (the battle at once or after them, after a hot seat's box too); `Hosted::battle_ms` from the listed
  clock (`Session::battle_limit`); the window's report says which walks show. `Loop::defended_again` gone.
- **Read:** nothing of the original; the server's clocks (`session/game/clock.rs`): a limited battle's side to act pays from
  the battle's start, no wait for its player's screen.
- **Tests:** `timeline/tests/before.rs`, `play/tests/before.rs`; `defends` and `clips` told anew.
- **Found with it:** with Quick Combat, the viewer's next turn come under the result window of a battle it defended had
  the window try to close it at every frame (it stays until its OK): a box of the host's now (`Loop::box_told`).
- **Runs on the installation, in windows over a local server:** `defend` (it expects the walks before its battle now),
  `duel`, `quick`, `levelup` (`*.online.window.sh`), every frame exact and the headless loop's the same; `defend` again with
  the attacker eight tiles off, its battle shown and with Quick Combat, stills looked at: the walk, the map on the attacked hero,
  the battle or the result window, his dissolve, the attacker's walk on, the own turn.
- **Stubs:** `MCL-STUB-85` lifted (MCL-Q180's answer is what it did). **Sounds:** none new.

### M8: a path's next step that is not paid takes the points left, MCL-Q189 (a) (2026-12-28)

- **The start:** the user's answer of 2026-12-28, 20:20; `map-client/e24-m8-unpaid-step`, `cross-lane` adventure.
- **Read** (`exe.py`; design-m8 §8.62's table): `hero_move_step`'s price test and what comes after it, `hero_move_loop` whole, the
  path's bound for a flyer and a water walker (0x407D53, 0x56A288), the direction key's step, the click's and Move Hero's tests,
  the network's step.
- **Built:** the rule in `h3-adventure` (ADV-MOV-006, `PlanEnd::Unpaid`); the client's `timeline/unpaid.rs`, `Move::halt`,
  `Reach::cut`, `WalkAsked::tried`; the record's reader tells such a step from a visit from beside and from an event's stop. No
  message changed: protocol v168.
- **Recorded in the original:** `game-road`, `game-road-first`, `game-road-key`: 220 frames of ours exact; in the window
  `map/games/road.window.txt`.
- **Tests:** `h3-adventure`'s `state/tests/unpaid.rs` and `events.rs`, the reach's property; `h3-game`'s `tests/walks.rs`;
  `h3-map`'s play property; `h3-map-view`'s `timeline/tests/unpaid.rs`, `goals.rs` and `engine.rs`; `h3-map-client`'s
  `play/tests/ways.rs`, in a hot seat and over a server.
- **Checks:** GitHub on the branch with that day's master merged (c53854dd3): `clients.yml` (52396491644, coverage with it) and
  `ci.yml` (52396510593: gates, coverage, replays, bench; no golden replay recorded again). On the installation:
  `h3-map-client`'s own tests (445, before the merge); `h3map.py drawn` whole on the merge, 0 not the same; the window's run
  of `road.window.txt`, its 192 frames read back exact and its changes the headless loop's.
- **Sounds:** none new.
- **Left:** a message between two steps does not stop our walk (`MCL-STUB-24`), so it does not save the points either.

### M8: a level-up is its player's to answer, whoever's colour changes hands (2026-12-29)

- **The start:** the user's answer of 2026-12-29, 09:09, on his rule of 2026-12-23 ("Players should always get their rightful
  choice"); `map-client/e24-loaded-level`, `cross-lane` server and adventure.
- **What took a choice:** only the load (`GameSession::loaded`: the default given before a colour changed hands, as the engine
  refused every other command). In a running game none was taken: a third player's leaving for good was *refused* until the
  level-up was answered, his grace's end *waited* for it, and nobody's turn runs out under one.
- **Built:** the engine takes the host's hand-over and take-over of any colour under another player's level-up
  (`command::passes_hold`; GAM-END-008, -009, GAM-DEC-002, GAM-SYS-002), which stays open with its offers; everything else still
  waits. So the load gives no answer; a player who leaves, or whose grace ends, goes at once; the level-up's time runs on
  (it began anew with each command the hold admits). A colour's change of hands kept back by the session was the other way:
  a second kind of player to journal, seat and tell of; not built. A game nobody is in still ends its level-up with the
  default. The client's line "Leave when the game goes on" (`map.gone.held`, `Linked::Held`) went with the refusal.
- **Old journals:** one that holds the default's answer re-runs to it. No wire change: protocol v169, state hash v51.
- **Tests:** `h3-game`'s `tests/level_ups.rs`; `h3-map`'s `tests/end.rs` (a hand-over leaves a level-up as it was); `h3-protocol`'s
  `game_loaded.rs`, `game_leave.rs`, `game_clock.rs` (the second skill chosen in each); `h3-server`'s `tests/loads.rs` over the wire: one
  player leaves under a level-up, the save loads without him, the server restarts, its owner chooses.

### M8: every timer waits for its player's screen (2026-12-29)

- **The start:** the user's word of 2026-12-29, 09:19 ("Never leave any steps out. Timers give a grace period before they
  start."), to MCL-Q193's build; `map-client/e24-m8-grace`, `cross-lane` server.
- **Built** (design-m8 §8.68), protocol **v170**: `ScreenBegun` (`BegunScreen`), `Duel::begins`, `Clock::screen_ms`, the
  journal's words by `Began`; `session/game/clock.rs`'s waits of a side in a battle, a level-up, the turn after a battle and an
  asked ally's meeting. The client says each (`GameSeat::begin`, `Session::begun`, `Host::begin`), again at a re-join;
  `before::SHARE`, `Hosted::battle_ms`, `Session::battle_limit` and the leaving out of steps gone.
- **Tests:** `h3-protocol`'s `tests/game_screens.rs` (8), `h3-server`'s `tests/clock.rs` (a silent side across a restart),
  `h3-map-client`'s `play/tests/grace.rs` (3) and `before.rs` (the siege, its walks shorter and longer than the wait),
  `h3-map-view`'s `timeline/tests/before.rs` (40 s of walks, each step shown).
- **Stubs:** `MCL-STUB-90` lifted. **Sounds:** none new.
- **Found with it:** a defended battle's level-up over a server closed its dialog at once and was asked again over the map
  (since M7's choices: its key names the other's walker, whose level-up it was not); mended, `levelup` looks for it.
- **Runs on the installation, in windows over a local server:** `duel` (a limit of 30 s; the journal's words of both
  windows and of Red's map after the battle) and `levelup`, every frame exact and the headless loop's the same.
- **Checks:** the tests of `h3-protocol`, `h3-battle-client`, `h3-map-view`, `h3-map-client`, `h3-server`'s of the clock, the
  whole games, the journal and the configuration; clippy; the new modules' coverage.
- **Left:** a client that takes its seat up inside a battle cannot name it: the 15 s begin its time.

### M8: an ally's meeting while waiting, the walks before the exchange (2026-12-29)

- **The start:** the user's answer of 2026-12-29, 09:19; `map-client/e24-m8-meeting-walks`, with
  `map-client/e24-m8-grace` (every timer waits for its screen, §8.68) merged in.
- **Built** (design-m8 §8.64, "An ally's hero meets his while he waits" and what follows it): `timeline/before.rs`
  takes any opening, a battle or the host's (`HostWalks`, `Hosted::walks`, `Replay::show_walks`); `window/met.rs`, the
  meeting's steps; `hot_seat::Seat::traded`, the seat's view as the meeting opened and as it closed; the walks before the
  boxes of the viewer's own end (`leaving/view.rs`). `Session::trade_due` gives its number and whether it is open.
- **Found with it:** the map ran on under an ally's exchange screen (its objects stepped), which the window's check, never run
  on one before, held against the headless loop: `Loop::open_dialog` holds it as any hosted dialog. A box or the walks the
  host asked for just before more of the same hero's walk came were late in a loop started afresh (`AiTurn::held`).
- **Tests:** `timeline/tests/before.rs`, `play/tests/met.rs`; a runner, `meet.online.window.sh`, two windows.
- **Runs on the installation, in windows over a local server:** `meet` (its walk before the exchange, the stack given, both
  closed, the later step before the own turn), `defend`, `duel`: every frame exact and the headless loop's the same; stills
  of the meeting looked at.
- **Checks** (71f3c090c, master of that noon merged): `clients.yml` 52498571612, coverage with it; `h3-map-client`'s own 465
  tests on the installation; `ci.yml` 52498603500 all but one property test of the ai lane's (`h3-sim`'s
  `two_games_alike_to_a_player_are_seen_alike`, a random game; nothing of this branch is in its crates).
- **Sounds:** none new.

### M8, the third look: the others' walks as they happen, and all of them at one's own turn (2026-12-29)

- **The start:** the user's third look by hand (kit 6, parts 3 and 4, 17:44; `QUESTIONS-ANSWERED.md`, MCL-Q336 and MCL-Q193
  again); `map-client/e24-m8-live`. The client alone: no server, protocol, engine or hash change.
- **Built** (design-m8 §8.69): `timeline/aside.rs`, a walk drawn aside in the view that stands (`Walking::aside`,
  `Draw::aside`), what fades where it lies (`Fading`, `Draw::faded`), what is laid at once (under a box or a screen of the
  host's, `Hosted::overtaken`; more than 3 s behind; the own turn told); `timeline/missed.rs`, one replay of every turn since
  the viewer's own, a battle against it by its outcome (`Loop::fought_again`); `timeline/before.rs`, the host's word an order
  alone; `window/met.rs`, the meeting told at once. `timeline/parts.rs`, `Delayed` and `misses_anew` gone.
- **Order:** what the host tells is taken where it was told, a walk showing or not: a graft waits for the word or box
  told before it (`Loop::host_first`), a word is no earlier than the graft told before it (`Loop::grafted_at`).
- **Tests:** `timeline/tests/aside.rs` (20; it takes `before.rs`' place), `missed.rs`, `defends.rs`; the scene's (the picture at
  the view's middle, moved); `play/tests/attacks.rs` (4; `before.rs` until now), `met.rs` (3), `missed.rs` over the loopback.
- **Found with it:** a replay run on by `Replay::at` alone keeps each change with its whole loop (`Replay::after` forgets
  them, which the window calls at each pass). The running map's comparison waited so for maps that stand at an open box
  or a battle asked of the host, never settled, and was killed at 4.2 GB. It waits for the walks alone now, ten minutes
  of the map's at most.
- **Runs on the installation, in windows over a local server:** `defend` (the computer's walk, its battle, Red's own hero fading
  at its place in the replay), `meet`, `duel`, `judgement-day.online`: every frame read back exact, made afresh the same and the
  headless loop's; a walk, an attack and the replay after it looked at frame by frame.
- **The hot seat's window script, `judgement-day.window.txt`:** in step through every hand-over and replay to day 8, then out of
  step in the battle of its two humans (its result window never comes: a click meant for a strike opens the Troglodytes'
  box). A build without this change (the third look's other branch) stops at the same command, so the script is out of date
  there, not the walks; the same game by its commands (`script::tests`) passes. *Left to the lane.*
- **The waiting view's cost:** a map of 144 x 144 with seven computers' heroes about the viewer's, three turns, each of them walking
  in the view (`--check` on, its own second composing and reading back counted in): 30 to 37 % of a CPU while waiting, 41 to 43 % in
  the replay, 12 % standing idle; a frame made in 1.6 ms (median; p95 6.5, max 31.5); 436 MB at its highest in play, 0.3 MB more
  after three turns. *Myth and Legend* (144 x 144, two levels, eight players), three turns, none of their heroes in sight: 435 MB,
  flat.
- **Checks:** `h3-map-view`'s and `h3-map-client`'s tests whole (1300 and 465 of their own; the recordings' among them, none
  moved), clippy, fmt, the changed modules' coverage in `h3-map-view` whole, `check-arch`, `-docs`, `-stubs`, `-exe-map`, `-lane`.
- **Sounds:** none new: a walk aside, what fades in it and the replay are silent, as the walks were.
- **With E24's last task** (#1881, merged into it): a player's walk told step by step kept its hero standing for a moment
  after each step: he keeps his stride now (`aside::STRIDE_MS`, `Loop::next_known`: what is told by now, in a loop started
  afresh too). Its Replay Opponent Turn runs on the same replay (`missed::Kept`, `Back`; `Loop::plainly` a single game's). A
  right press or a hint over another player's walker named the viewer's own hero chosen last (`Loop::selection`).

### M8: the third look, the net part (2026-12-29)

- **The start:** the user's notes of kit 6 (17:44, parts 2 and 5); `map-client/e24-m8-look3-net`, `cross-lane` server and
  adventure.
- **Built** (design-m8 §8.70), protocol **v172**: `GameQuery::Ways` (`h3-adventure`'s `search/ways.rs` over the mouse's run, a
  `Watch` on it; `h3_game::legal_ways`; `wire/game/ways.rs`, `map/game/ways.rs`; `reach/ways.rs`, `timeline/goals.rs`,
  `window/ways.rs`); `GameSavedBy` (`session/game/saving.rs`, told by `tell_presence`; `Presence::Saved`, `Linked::Saved`);
  `Lobby::loading`, `Registry::list`, `Saves::listed` and the row's words (`Row::running`).
- **Tests:** `h3-adventure`'s `search/tests/ways.rs` (each tile's way its own route), `h3-protocol`'s `game_query.rs`,
  `game_saving.rs`, `setup_load.rs`, `lobby.rs`, `h3-server`'s `saves.rs` and `loads.rs` (the list with both, a made-up
  list), `h3-map-view`'s `goals.rs` and `clock/tests.rs`, `h3-view`'s and `h3-client`'s rows.
- **Found with it:** a player named `<SYSTEM>` could write the system's lines; mended. The running loop, set back to before a
  server's answer, asks again until it has run to it: each stand's ways were asked two or three times, the last answer's trace
  empty, so a run again of those milliseconds showed other cursors (the window's own check saw it, 10 of 139 changes); asked
  and kept once a stand now (`Replay::ways_asked`, `Ways::give`).
- **Runs:** `look3.online.window.sh`, two windows from the main menu over a local server (every frame exact and the headless
  loop's; stills looked at: both chats, Bob's list of one, the row "My Game (running)"); `route-days.window.txt` in a hot seat's
  window against the original's recording `game-path`, the cursor drawn: exact but for the hero's waving flag and three of a
  walk's first 50 ms steps the window did not show in time, as before.
- **Sounds:** none new.

### M8's close: the last answers, the closure (2026-12-30)

- **The start:** the user's word on M8's nine open questions (00:19, "All as recommended") and on the fourth look (kit 7: "no more issues");
  `map-client/e24-m8-close` on `map-client/e24-m8-look3` (#1885), `cross-lane` client and server.
- **Built** (design-m8 §8.71): the server's line in the client's words and at every TCP/IP (`Texts::address`, `Multiplayer::address_line`), the
  list's last game (`sessions::unreached`), a refused Host's boxes (`Told::NotHosted` with its `Reason`), a newcomer alone seated
  (`Setup::join`, `Setup::by_arrival`), the winners' names (`Words::team`). The recorded ways stay the original's profile's. No version moves.
- **Tests:** `h3-protocol`'s `setup.rs` (each panel, an arrival into a freed colour, none left) and `setup_load.rs` (a save's order by
  arrival with the options closed and open); `h3-view`'s `multiplayer/tests.rs` and `sessions/tests.rs` in both profiles; `h3-client`'s
  `network/tests.rs`; `h3-map-view`'s `tests/ending.rs`.
- **Found with it:** the transfer's two windows read swapped since T7a (told in the inbox 2026-12-22): §8.71, `MCL-STUB-54`. The last task's
  L11 had built a refused Host too, on its own branch (one box, the reason alone): the names and words here are its (`Reason::Games`, `Hosts`),
  so that the two merge; what differs is GENRLTXT 456's box first, the user's answer.
- **Closed:** the epic's M8 section and review list to the archive, the queue's entries to theirs, M8's stubs to "The last task", L13.
- **Not run:** the kit `m8-net` (two originals, 31 shots): the user agreed to do without it.
- **Checks:** both workflows by hand on the code's head cacf64abc (clients 52639511659: clippy, every test, the coverage gate, Windows' net
  tests; ci 52639530792: gates, coverage, replays, bench), green; `h3shell.py drawn` of `mp-*` and `net-*`: 149 of 149 drawn shots exact, none
  moved; `begin.online.window.sh` whole (two windows from the main menu to day 2 and back on their seats, both records the server's; the
  stage 2 still looked at); `check-docs`, `-arch`, `-stubs`, `-exe-map`, `-rules`, `-lane --cross-lane`.
- **Sounds:** none new.
