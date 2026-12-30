# E24 log, the last task: done increments in full

The full record of E24's last task (L1 to L12; the sub-lane `map-client-sub1`). **Not start-of-session reading:** the
epic file keeps one line per done increment; read the matching section here when a task builds on an earlier one or a
decision is questioned.

## L0 — T0, the list with the user (2026-12-28)

The user, 23:00 and 23:26: finish the whole list, the work spread over sub-agents in parallel (the holidays' token allowance;
"one agent at a time" and "no large sub-agents in parallel" lifted for this run, packages kept sensible). His answers:

- **`cross-lane` consent for the whole list:** engine, wire and server (L5, L6, L7, L9), the client lane's crates (L2, L11),
  ADR-0016 point 6 amended for MCL-Q44 (a), **and the three items that waited for other lanes** are built here too: the town
  list's order (`MCL-STUB-216`, town), an ally's request for resources (`MCL-STUB-152`, ai), a map battle's obstacles
  (MCL-Q49 (a), battle). Those lanes are told in their inboxes.
- **He merges every pull request himself;** the branches are stacked so that work goes on meanwhile.
- **`HORSE2x` on a road** (L11, MCL-Q11 (c)): wanted, an option, **off by default**; the comparisons use the original's.
- The list itself stands as proposed, L1 to L12; the order is the run's: what shares code goes one after the other.

### The run's ids

| Increment | Questions | Stubs | Quirks |
|---|---|---|---|
| L1 | MCL-Q500 to Q507 | MCL-STUB-154 to -156 | MCL-QUIRK-101 to -105 |
| L2 | MCL-Q508 to Q515 | MCL-STUB-157 to -159 | MCL-QUIRK-106 to -110 |
| L3 | MCL-Q516 to Q523 | MCL-STUB-160 to -162 | MCL-QUIRK-111 to -115 |
| L4 | MCL-Q524 to Q531 | MCL-STUB-163 to -165 | MCL-QUIRK-116 to -120 |
| L5 | MCL-Q532 to Q539 | MCL-STUB-166 to -168 | MCL-QUIRK-121 to -125 |
| L6 | MCL-Q540 to Q547 | MCL-STUB-169 to -171 | MCL-QUIRK-126 to -130 |
| L7 | MCL-Q548 to Q555 | MCL-STUB-172 to -174 | MCL-QUIRK-131 to -135 |
| L8 | MCL-Q556 to Q563 | MCL-STUB-175 to -177 | MCL-QUIRK-136 to -140 |
| L9 | MCL-Q564 to Q571 | MCL-STUB-178 to -180 | MCL-QUIRK-141 to -145 |
| L10 | MCL-Q572 to Q579 | MCL-STUB-181 to -183 | MCL-QUIRK-146 to -150 |
| L11 | MCL-Q580 to Q587 | MCL-STUB-184 to -186 | MCL-QUIRK-151 to -155 |
| L12 | MCL-Q588 to Q595 | MCL-STUB-187 to -189 | MCL-QUIRK-156 to -160 |

## L1 — The visits that tell nothing

2026-12-29, builder `l1`, branch `map-client/e24-last-l1`. Design: `E24-design-last.md` §9.10 to §9.18.

- **Read** (`docs/exe/map.toml`, the ADVEVENT ids added to the summaries): the handlers of classes 12, 22, 29, 39, 49, 55, 62,
  81, 82, 86, 88 to 90, 93, 101, 103, 105, 109, 111, 113, the monoliths, `visit_and_update`, `hero_relocate`'s callers.
- **Found:** the viewer's own hero's jump through a monolith, a gate or a Whirlpool was shown nowhere in play: the hero stayed on
  the entrance and its next walk was refused (`NotNeighbour { step: 0 }`), checked with the base's client on a two-monolith map.
- **Built:** the bar follows the engine's treasury at every visit's end (`purse.rs`, `Loop::visit_redraws`); the finds of the
  classes 12, 22, 29, 39, 55, 81, 82, 86, 93, 101 (its artifact), 105, 109 (`finds/gifts.rs`), of 49, 88 to 90 and 113 (the
  refusals and the full ones too), of the Prison (62: the freed hero on the map, in the list and in the walks after it),
  ADVEVENT 2's full backpack, and of the monoliths, the gate and the Whirlpool with **the hero's jump** (`timeline/leaps.rs`,
  shared with Town Portal and Dimension Door); an object visited from beside ends its walk in play (a Corpse left the next
  walk refused); a monster's zone on a teleporter's entrance is fought on the monster.
- **Stubs:** `MCL-STUB-23` and `-25` lifted; `MCL-STUB-154` (a Seer's Hut's and a Quest Guard's boxes), `-155` (a Whirlpool's box
  before a battle on its exit) and `-156` (Space's visit in the record player, lifted below) new. No question.
- **Harness:** `h3map.py` tells `[[freed]]` and `[[leap]]` of a recording's live part; `h3mem.py`'s `write_fields` skips a hero's
  own object and a boat's (anchored one column right of their tile); the parking's hint before a sequence's 0 is awaited in
  either order (`look_over_view`: a busy machine showed it before or after the first read, and the run timed out).
- **Recorded under Wine, 23 sequences, each exact twice** (the viewer's timeline and every frame, 0 pixels differing; kept files
  and `drawn.txt`): `find-wheel`, `-mystical`, `-lean-to`, `-wagon`, `-wagon-artifact`, `-well`, `-well-full`, `-shrine-again`,
  `-shrine-no-book`, `-shrine-wisdom`, `-hut-again`, `-hut-full`, `-hut-empty`, `-pickups`, `-sea`, `-full`, `-full-sea`,
  `-prison`, `-prison-crowded`, `-nowhere`, `leap-monolith`, `-gate`, `-whirlpool`. They corrected the build four times (§9.11,
  "From the recordings"). Of the older recordings only `find-witch-hut` and `find-shrine` showed a box of these classes.
- **Played:** `gifts.window.txt` and `leaps.window.txt` (`clients/map/games/`) in a local game and, by `visits.online.window.sh`,
  over a local `h3-server`: every box, the resource bar the engine's treasury at rest after each of the seven new treasuries, the
  Prison's Knight walking, four jumps each with a walk from where the hero came out, no walk refused; every change the headless
  loop's. On day 2 the empty Wheel and Garden told; the empty Lean-to told nothing (L5's event).
- **Sounds:** the rows of these visits, `pickup%02d.82M` and `telptout.wav` in `docs/exe/sounds.toml` (§9.18).
- **Checks:** `ci-run clients` green, run 52456370242 (fa4564b83, with L9 merged in); before the merge 52450832621. `exe.py check`,
  `cited` (0 uncovered), `sounds --check` (156), `check-docs`, `check-stubs`, `check-arch` ok. The harness's Python tests pass
  but `test_h3altar`'s count (38 entries, 35 expected: stale before L1). Ours drawn against `drawn.txt`: the 23 new sequences and 125
  older ones of visits, walks, battles and landings the same. The teleporters' golden replays as records: 20 of 22 views to their
  end (`MCL-STUB-156`). Both games, local and over a server, played again on the merged build: exit 0.
- **Left** (as of its joining): `MCL-STUB-154` to `-156`; L5's "already visited" boxes and the events the empty Corpse,
  Lean-to and Wagon and the Shrine's and Hut's refusals stand on in play; a monster's zone on any other entrance (a mine's)
  still cuts to the battle with nothing after it on the map (L4). Not recorded: a monolith's exit another hero stands on, a
  guarded monolith, a treasure chest's artifact with a full backpack.

**The review's fixes** (`reviews/l1.md`; 2026-12-29, branch `map-client/e24-last-l1fix`; each with its test; without the fix
R-l1-1's and -7's were seen red, run 52478191690, which ended before the engine's, of -3 and -8):

- **R-l1-1:** what is given while a guard or a beaten hero dissolves before a jump waits for the jump's end (`Loop::resume`).
- **R-l1-3:** an own hero met on a gate's other end, from the entrance: the walk ends there (`visits::lay`); played, `meets.window.txt`.
- **R-l1-4:** the exit's land is shown in the jump after a battle and at Space (`Leap::revealed`, `Leap::sighted`).
- **R-l1-6, R-l1-7 (R-l9-6):** the quest log's button and the bar at a visit from beside and at Space's visit that tell nothing.
- **R-l1-8, `MCL-STUB-156` lifted:** the record player fights a hero on an exit from the entrance and shows Space's visits. Found on the
  way: it answered two level-ups in a row in the first one's dialog and never ended (`director`). The 32 golden replays with a
  Space visit or a teleporter: all 68 views to their end.
- **R-l1-5 (b):** with L5's events every empty box and refusal tells in play: `gifts.window.txt`'s day 2 has the Wheel, the Garden,
  the Lean-to, the Wagon and the Corpse empty, the Shrine's spell and the Hut's skill known and a Shrine without a Spell Book, each
  held by a point of its own text (`await`; a wrong colour fails the run, tried once), as is the full Well.
- **Checks:** `ci-run clients` green, run 52511749919 (9072ea331; after it games and documents alone). On the joined branch's build
  (5eba1bb48) `gifts` and `meets` played locally and all three games over a server (`visits.online.window.sh`, whose server now
  allows a third game of one address), exit 0; `check-docs`, `check-stubs` ok.

## L2 — The computers play in a local game

**2026-12-29, L2** (one builder, `map-client/e24-last-l2`; design §9.20 to §9.25). `MCL-STUB-5` and `MCL-STUB-13`
lifted; `cross-lane`: `h3-sim` (`Host::reseed`, `Host::remember`), `h3-protocol` (`GameSession::unwatched`), `h3-client`
(`save.rs`, `begin.rs`, `shell.rs`). No version changed: no protocol, state hash, replay or map-import version.

- **Read:** nothing new of the original; §5.34 (a computer's attack), §5.48 and design-m8 §8.53 (the music), §5.31 (a cover's
  date), design-m8 §8.20, §8.36 and §8.64 (the waiting view) hold. A siege's GENRLTXT 48 is the hot seat's cover's box, as a
  hero's: none in a game of one human (0x4CA843).
- **Built:** the computers hosted (`host/table.rs`), off the loop (`host/away.rs`), nobody at their colours for the kept
  scripted games (`--computers idle`, `h3play.py`'s default); the variant from `settings.toml`'s `[game] computer`, fixed in the
  game and its save (`computers.rs`); the memories in the save, the streams begun anew by the commands accepted; a local
  game's view waiting through the computers' turns as a server's, left at another human's (`Ended::Passed`); a computer's
  attack on the viewer, and on a hot seat's other human in the view shown (`hot_seat::Attack`), with the original's box
  (`Painter::attack_box`). *Found with it:* the cover of a hot seat's view that missed walks dated the day it was left, not
  the day that began (the resource bar and the date's window): mended (`Painter::play_seat`). *Found by
  measuring* (§9.21): the window's look ahead stood its loop still on a map with nothing moving (`window/ahead.rs`); Save ran the whole game again twice (`Dialogs::save_standing`).
- **Recorded:** nothing. What a computer's turn and a hot seat's defended battle show is recorded already (`game-ai`, `seat-new-day-ai`,
  `seat-defend-hero`, `-town`, `-garrison`, `-level`) and played by the same timeline; what the computers decide is the ai
  lane's, compared in E31.
- **Played** (`clients/map/games/`; the first three by `h3play.py run`, every frame read back exact and every change the
  headless loop's):
  - `computers.window.txt` (Red alone, attacked on day 1: its side by hand, then Auto Combat; no box; day 3) and
    `computers-days.window.txt` (six days, Blue's hero walking in sight, 97 commands: the same replay in each of three runs).
  - `computers-seat.window.txt` (Red and Blue; Tan attacks Red in Blue's view: "Red's Hero is under attack!" framed in Blue's
    colours, Red's side by Auto Combat, Blue's map back, Red's cover on day 2).
  - `computers-saved.window.sh` (the shell on `Free for All.h3m`, seven computers): saved on day 3, played on to day 5, the
    save loaded and played on as far: 804 commands each, all but Red's four the computers' and the neutrals', the same
    hash and the same seven memories.
  - *Measured* (this machine, two processors shared by ten builders): `War of the Mighty.h3m`, 144 × 144, seven computers: a day
    of theirs 0.6 s without a window, 1.5 s in it; the loop's longest stretch meanwhile 106 ms, 1 102 ms before the look ahead
    was shortened. `Elbow Room.h3m`: 0.2 s a day, 147 ms with every frame read back. A month on the largest map is 5 547
    commands.
- **Sounds:** none new; `next_player_turn` 0x4C7542 and `computer_turn_music` 0x4C6FB6 are now heard in play. The ledger's rows were
  built and stand.
- **Checks:** on the branch with L1's safety net and L9 joined (cf4f522ff): `ci-run clients` green on df07cec1d (run 52466138764),
  `ci-run engine` on 2c3b58c22 (run 52464644625; `crates/` unchanged since); two cases no window game showed have tests there:
  another human's level-up after a computer's attack in a hot seat, an attack under Quick Combat. The three window games
  again on the joined build: exact, the same hashes; `War of the Mighty.h3m` the same 912 commands, twice the same hash, another
  than before the join (L9's quest words in the state), the loop's longest stretch 58 ms. `computers-saved.window.sh` not run again.
  *Red once:* the last `ci-run engine`, docs alone changed since the green one (run 52472594382), met a random case of `h3-map`'s
  `views_move_as_the_events_say` (`tests/view.rs`, a monster "added untold"; `cc b96f2575…`): the property's expectation, a
  creature month's monster on a tile a Necropolis' Cover hides on the same new day; mended by 753424d72. `h3map.py drawn --only` of
  `seat-defend-hero`, `-town`, `-garrison`, `-level` and `seat-new-day-ai` before the join: every frame the same; `h3play.py`'s
  tests; `exe.py check`, `cited`, `sounds --check`; `check-docs`, `check-stubs`.
- **The review** (2026-12-29, R-l2-1 to R-l2-8), each mended with its test but the first: a hot seat's hidden attack on the human
  whose view does not show, which hung (R-l2-2); a defender's level-up taken as answered before, which hung (R-l2-3); the
  defended battle's colours (R-l2-4); a panic on the computers' thread, which ended the program (R-l2-5); a combination agreed to in
  a computer's turn (R-l2-6, `MCL-STUB-157`); no view to what is attacked (R-l2-7); the computers asked at every pass
  while a human decides (R-l2-8). **R-l2-1** (the original plays every human before the computers): the user keeps the engine's one
  colour order as a known difference (2026-12-29: "Retain strict color order; known difference"; GAM-TRN-001, `MCL-QUIRK-126`,
  ADV-Q83's question). Beside it, mended: where a computer plays first, play's Quick Combat at the start came between two of its
  commands the clock chose and began the streams anew there, so the same seed gave different games; it is given before any
  computer moves now (`HotSeat::start_on`).
- **Left:** L6's (the view on a computer's hero that stands still, the glass's level, a hero out of the fog); `CLT-S2` (a colour
  that changes hands at a load).

## L3 — The right mouse button on the adventure screen

2026-12-28/29, builder `l3`. Design: §9.30 to §9.34.

**Read.** `panel_right_click` 0x402E70 and `object_popup_text` 0x4137C0 whole (with its two quest texts 0x5743E0,
0x572E40), the start of `tile_click_path` 0x40A5D0, `garrison_quick_view_create` 0x5307D0's box and colours,
`quick_view_place` 0x530CA0, `terrname_load` 0x5B92A0, `level_up_dialog_proc` 0x4F9780's right press again,
`choice_frame_popup` 0x4F0B20 whole. Two readings the recordings corrected or settled: a press past the map's edge shows
nothing (the text's own case for it is never reached), and an empty list slot, its bars and the status bar show nothing.

**Built.**
- `h3-map-view`: `popup::text`, `popup::towns`, `popup::pictures`, `engine::popups`; `timeline::popups` (what lies under
  the mouse; a text held over a box). `h3-map-client`: `popup_play`, the painter's `popups`. `h3-ui`:
  `MessageBox::picture_at`.
- A level-up's descriptions over the map, the town screen and the Altar.
- Engine and wire (`cross-lane`): `h3_adventure`'s `AdventureState::tile_glance`, `h3_game::tile_glance`,
  `GameQuery::Tile` and `GameAnswer::Tile`, protocol v171, rule ADV-INF-009, `docs/06-security.md`'s projections.
- Harness: a held text, a town's and a garrison's quick view, a box's pictures' frames in the `[[popup]]` tables.
- With L9 joined: a visited hut's and guard's seer and quest in the hint and the popup, from the viewer's quest log
  (`engine::hover::quest_row`); a done hut's seer in the popup (`TileGlance::seer`).
- The window shows a popup at once: over a map on which nothing moves it ran the loop 600 s ahead for its next change,
  about a second, so the box came late or not before the release (M6's popups too; found in the hot-seat game's shots).
- `MCL-STUB-146` lifted. New: `MCL-STUB-160` (the hint of a hut whose quest is done names no seer), `MCL-STUB-161` (a box's
  pictures over the other windows). Questions MCL-Q516, MCL-Q517, MCL-Q518.

**Recorded** (each twice, every frame exact both times, its timeline as ours; kept with their digests): `popup-ground` (each
terrain, special grounds, an event, a Hole, the dark, past the edge), `popup-visits-a`, `popup-visited-a`, `popup-visited-b`,
`popup-owners`, `popup-banks`, `popup-teach`, `popup-quests` (every class of the hints), `popup-panels` (every panel item, both
lists' rows, the empty slots and places that show nothing), `popup-towns-0` to `-3` (the levels 0 to 3 of own, ally's,
enemy's and neutral towns and garrisons), `popup-garrison-colours`, `level-up-help`, `popup-box-chest`, `-event`, `-hut`,
`-shrine`, `-artifact`, `-school`, `-temple`, `-fortune`; over the town screen `dungeon-level-help`. The recordings corrected
four readings: nothing past the map's edge, the help boxes' place (their right edge at 592), the default cursor under a
held text, a garrison's box in the last town's colours.

**Played.** `map/games/right-press.window.txt`, a hot seat of two: every press of the package on Red's turn and Blue's own
rows on Blue's, each popup awaited on the screen while the button is held; every frame read back exact, each box 10 to
26 ms after its press. `map/games/right-press.online.window.sh`, two windows at a local server's game: Red's presses on its
turn, Blue's five while it waits, a level-up's offer; the reports and each seat's record whole. The first runs told every
popup and drew only some: the window's look ahead (Built).

**Sounds:** none: no popup plays a sample, nor does the press; no row of the ledger changes.

**Checks.** On GitHub: the clients' and the engine's workflows (the branch's last code commit; the final report names it).
Local: the play tests on the installation (`play::tests::popups`), the harness's tests, `exe.py check`, `cited` and
`sounds --check`, `check-docs`, `check-stubs`, `check-exe-map`; `h3map.py drawn --only` of the popup's and the level-up's
earlier recordings the same. `h3map.py drawn` in full and the scoped verify are the integrator's.

**After the review** (R-l3-1 to -6, all mended, each with a test): the town row's popup by the slot's entrance; a
look let go before its answer forgotten; the turn's expiry after the held text; a long still box played again from half a
second before the input; a popup told as the screen shows the map, not as the seat's view already knows it
(`Loop::behind`, `Seats::view_before`; new: `MCL-STUB-188`, the engine's own answers); `map.toml`'s 0x4F0B20.

**Left.** `MCL-STUB-160`, `MCL-STUB-188` (`MCL-STUB-161` is lifted by L12).

## L4 — After a battle

**2026-12-29, L4** (one builder, `map-client/e24-last-l4`; design §9.40 to §9.45). `MCL-STUB-12`, `-14`, `-20`, `-22`, `-26`,
`-155` and `CLT-STUB-22` lifted, `-125` narrowed to a record's battle, `-163` new. `cross-lane`: `h3-game`
(`GameEvent::VisitResumed`), `h3-protocol` (v173), `h3-adventure` (a treasure's artifact with no room told). No state hash, replay or
map-import version changed.

- **Read:** `battle_end` 0x477470 and `adventure_battle` 0x4AE2F8 to 0x4AE940 whole for their order (§9.40); `battle_aftermath`,
  `hero_loss_effect` (corrected: kind -1 has neither sound nor dissolve), `monster_treasure`, `event_fire`, the guarded artifact's and
  scroll's prize; for what the draw's recording showed `hero_leave_game`'s `mobilize_hero` (0x4D9FD9), `next_town_find` and
  `visit_and_update`'s buttons (0x4AAB3F).
- **Built:** `timeline/aftermath.rs`, the one order for every battle (M7's review's garrison in it); the engine's word where a visit goes on, a visit of its own after a
  guard's (`engine/resume.rs`); the boxes (`finds/spoils.rs`); a hidden battle's question and boxes (`hidden.rs`, `gain_play.rs`);
  play's next question after a battle and another human's levels (`window/after.rs`, `play.rs`). R-l1-2, R-l1-5 (a) and R-l1-9
  are this split, a test each (`tests/engine/resumed.rs`). *Found by the recordings:* the winner is chosen again only after its
  level-ups and the raised creatures' box (move hero lit, the level's skill unshown until then); a draw's second hero leaves in the
  view already moved to the next choice; sleep's button lit with a town chosen (MCL-Q524).
- **Recorded** (Wine, `h3map.py frames`, each exact twice, timeline, sounds and every kept frame): `after-order`, `-raised`, `-pile`,
  `-scroll`, `-artifact`, `-event`, `-event-bare`, `-mine`, `-monolith`, `-join`, `-lost`, `-hidden`, `-hidden-whole`, `-draw`. (`after-hidden`'s
  first two passes each split one draw over two milliseconds, `after-draw`'s first kept a half-drawn frame: three passes, two alike.)
  *Ours against them* from each script's record: no gap in ten (`-order` to `-mine`, `-lost`, `-hidden`), the battle's three fades alone in the frames, as
  `battle-won`'s; `-draw` the palettes 10 ms late (MCL-Q81), the town's drawn name and the lost hero's spell points; `-monolith` the
  jump's last draw, which waits for its sound; `-hidden` every frame exact. `-join` and `-hidden-whole` a record cannot show (`MCL-STUB-15`, `-125`).
- **Played** (`h3play.py`, Xvfb, the drawn cursor): `after-seats` (two humans, the defender that wins: level 2 with one offer, level 3
  with none, in his colours; 72 of 72 frames read back exact), `after` (event, monster, pile, mine beside a monster, garrison, Blue's hero
  with the Elixir's last part; 394 of 394), `after-quick` (the same with every battle hidden; 715 of 715), `after` over a server (394 of
  394, the seat's record the server's), every frame as the headless loop's; `after-join` against its recording: the boxes exact, then the
  hero's flag's phase alone. *Found by them and mended, tested:* a decision open after a hidden battle was taken for
  the walk's question; a reward's level-up was asked twice; a joined monster's gold counted twice on the bar, its group shown at the first
  box; a hidden battle's army, spell points and captured skills not shown.
- **Sounds:** 0x4AE56B built (the pickup's sound before the raised creatures' box, ended with it); the others' rows stand.
- **Checks:** on the joined branch with every mend of L4's: clients run 52671993836 green (026d47b45), engine run 52667273275 green
  (b61ac6022, no engine code changed since); `exe.py check`, `cited`, `sounds --check`, `check-docs`, `check-stubs` pass on 026d47b45. Before
  the review's mends the digests of the seats' sequences on the joined binary (a3053a116): the same.
- **The review** (`reviews/l4.md`, 2026-12-29: one must-fix, seven should-fix, five notes; mended, each with a test but -9, a line of the
  window's, and the two stubs):
  R-l4-1 a monster pursued after its join was declined leaves its raised creatures and its treasure; -2 the next choice made twice only after
  the battles that do so; -3 a yes in another's turn kept for the winner's own, another human of a hot seat asked too; -4 the army dialog
  before a joined treasure's boxes; -5 the bar and the quest log's button after a loss; -6 the visit that goes on after a level-up open as
  the view opened (what its guards left: `MCL-STUB-165`); -7 the turn's time running out under the raised creatures' box (a
  hidden battle's boxes never end so: the original's turn timer stands through the battle, 0x4AD4AC to 0x4AE942, ours waits for them); -8 a prize in the backpack
  taken off no status; -9, -10, -13 as the original's; -11 the version's label; -12 `MCL-STUB-164`. MCL-Q524 answered (b), MCL-Q525 (a).
- **Played and compared again with the review's mends** (2026-12-30; the joined binaries of 1586da26a, b61ac6022 and 026d47b45): `after`
  389 of 389 frames, `after-quick` 624 of 624, `after` over a server 396 of 396 with the seat's record the server's, and
  `after-pursued` 87 of 87 (new: `after-join`'s monster declined, then pursued: fought, its axe and its gold told), each as the headless
  loop's. Against the recordings `after-hidden` 25 frames without a difference, `after-draw` as listed, `after-lost` as listed but its last
  frame: 246 pixels of the chosen town's name (the engine's own draw, by chance the original's before game format 47). The 14 digests
  are the same on 026d47b45.
- **Left:** `MCL-STUB-125` (a record's battle asks no combination), `MCL-STUB-163` (a map's own text on a monster, an unguarded
  artifact, scroll or pile: the engine tells none). Not recorded, with the reason (a garrison's battle and its
  exchange are M7's review's, `battle-garrison*`): a creature raised after a hidden battle, Eagle Eye's box over the map (the
  spell learnt is the battle's draw); a defending human's level with one offer or none (the box is `level-up-one`'s and `-none`'s);
  a reward's army dialog after guards (`gain-*`'s and the army dialog's own recordings; played).

## L5 — What the engine must tell: texts and lists

**2026-12-29, sub-lane map-client-sub1, `cross-lane` (engine, wire, map import and writer, the client's use).** Design:
[`E24-design-last.md`](E24-design-last.md) §9.50 to §9.58. Protocol **v171** (the branch's one number since its joins), game state hash **v52**,
map import **v45** (as built v44; `master` took that one). Lifted: `MCL-STUB-1`, `MCL-STUB-102`, `SRV-STUB-4`, `SRV-STUB-10`. New rules GAM-CAL-005,
GAM-HER-008, TWN-VEW-010; amended ADV-TCH-001, ADV-VIS-006, ADV-OWN-003, ADV-MON-008, ADV-PIK-007, ADV-QST-011,
TWN-VEW-009.

- **Read:** the four visits' first tests (0x49E7D0, 0x4A33E0, 0x4A7A40, 0x4A6710; the Library's 0x4A3280), the names' draws
  (0x4C87A6, 0x4C8FCC) and their one reader 0x4CC7D0, the gold offer 0x4A7250, the cursor's swords (0x40EA1F on,
  `town_defended` 0x5BDFE0), the portrait's box 0x4DD660, the random artifact's picture 0x4C9990, the towns' lists (0x4C61E0,
  0x5BE2D0). Each compared with VCMI where it has the thing; the names are the original's alone.
- **Built, engine and wire:** a gift's refusal told (`NothingWhy::Refused` new); what a visit teaches its own player and marks on
  its hero told after the command by the written bits (`OwnHeroes::tell_taught`, `BitGrid::added_since`); `ObjectOwned` after a
  flag; the names from a generator of their own, no stream moved, kept in one byte (`Names`; the RoE flag moved to the cold
  `Progression`, so a fork costs what it did); `JoinForGold::asking`; `h3_game::defended` in `Moves`; `Object::artifact`;
  `GameQuery::Biography`; `h3_towns::Town::taken` and `h3_game::town_list`. An ally's quests at the visit
  (`AllySeen::Held::quests`), whose use is L9's. The fold keeps all of it: over every golden replay it equals the view.
- **Built, client:** `Find::Asked` and the Library's refusal; the drawn names on the weeks' and months' boxes; the exact number
  asking gold; a freed mine's resource (`visits::mined`); `Reach::defended`; a visited bank's guards; `engine::became` for
  artifacts; the map's biography on the hero screen; the lists by `town_list`. The situations write a biography
  (`HeroSpec::biography`, the map writer's `Extras::biographies`).
- **The goldens** (189) rehashed from their own commands: only the hash lines and the two versions moved. `h3-server`'s and the
  scripts' pinned hashes with them.
- **Recorded** (each twice, exact): `find-arena-visited`, `find-school-visited`, `find-war-visited`, `find-tree-visited` (every
  frame 0 differing); the hero screen's `box-biography-map` and `box-biography-empty` (0 differing). **Again, with the original's
  draw forced to ours:** `game-week` (`rolls.week_name = 12`, the engine's drawn name under seed 1): its nine frames of the week's
  box, 361 pixels each until now, 0 differing; `battle-mine` (`resource = 6`, a new key of a situation's `visits`: the resource the
  engine drew, written on the original's mine): its two frames of the freed mine's box, 16 007 pixels each until now, 0
  differing (the battle's three stay, `battle-mine-frames.txt`), with `battle-mine-retreat` of the same map (exact once; three
  more runs under a loaded machine began the battle 1 ms late, the pictures the same). Not recorded: the gold
  offer (`ask-join-gold` has it), the swords and a visited bank's hint (`hover-owners`, `hover-banks` have them).
- **Played:** `clients/map/games/facts.window.txt` on `facts.toml`'s map in play's window (a single game, seed 7,
  day 8): the biography's box over the hero screen; the Library's refusal; the Arena's choice, then its visited box by Space;
  the freed mine's Ore, the drawn resource, in its box; the random artifact in its own picture; the town taken last in the
  list; the swords with the day over the farther town's entrance; the second week "of the Raven", the engine's name. 678 of 678
  frames read back exact, 801 of 801 as composed afresh, 678 of 678 as the headless loop's, 0 lines amiss.
- **Sounds:** none new: a visit's sound is its class's (`visit_sound` 0x4AB410, `Sounds::visit_sound`), the same at a visited object;
  the boxes' OK the standard button's.
- **Speed:** `month-start-xl-144` rose 5.9 % at first: `event_at` went out of line in the month's walk when the crate's units moved;
  `#[inline]` on it, now -1.12 % against its baseline. The forks as before (+0 instructions).
- **Checks:** on 7877cdd3c, L9 and L1 merged in: `ci-run engine` green, run 52479932344 (gates with `check-docs`, `check-stubs` and
  `check-arch`, coverage 100 %, bench, replays); `ci-run clients` green, run 52479851118. `facts.window.txt` and L1's `gifts.window.txt` played on
  that merge, exit 0: on day 2 the empty Lean-to tells its box now (the event L1 waited for). `exe.py check`, `cited` (0 uncovered),
  `sounds --check` (156) ok; the harness's `test_h3map` (116) and `test_h3adv` (54) pass. `start-jared` and `start-good-witch`
  as expected, 126 and 90 pixels as before (the level-ups' skills and the bonus; no random artifact of either is in sight, so
  neither shows the engine's draw: `facts.window.txt` does).
- **Left:** `MCL-STUB-166` (a price too dear without a box), lifted by L5b below.

### L5b — what L5 left, its review, two items of other lanes

**2026-12-29, builder `l5`, branch `map-client/e24-last-l5b`, `cross-lane`.** Design §9.116 on.

- **The review's findings** (R-l5-1 to -6): a placed artifact is told as a random one's draw is; the fair computer's world holds both,
  `POLICY_VERSION` 46; a find or the Pyramid is known emptied as the team's own last visit left it, nobody told of another team's
  (`Visits::saw_emptied`, hashed only where it differs: no version, no golden moved); the defended entrances tested under the fog; the ADRs'
  amendments apart, for `master`.
- **A price too dear** (§9.116): the Cartographer's, the Schools' and the Tree's boxes and a bought Cartographer's. Recorded under Wine
  in six sequences (`find-maps-bought`, `find-maps-dear`, `find-school-dear`, `find-war-dear`, `find-tree-dear`,
  `find-tree-dear-gems`), each twice the same to the pixel and ours exact against both, 7 of 7 frames.
- **A computer ally's request** (§9.117, `MCL-STUB-152` lifted, the ai lane's inbox item): `MarketAnswer::Ask`,
  `GameEvent::ResourceAsked` (ADV-MKT-009; protocol, memory encoding v27, replay format 47: every golden's header), the
  box after the gift's; the gift's box itself shows up to eight resources, not three. Not recorded (no
  computer ally with a surplus is staged under Wine). When the boxes come: `MCL-STUB-167`.
- **Played:** `ally.window.txt` on `ally.toml`, a single game with a computer ally, once with the fair and once with the
  faithful player: the four boxes of what is too dear, Blue's 202 mercury and 202 gems in one box, its request for wood and gold
  in the next, the maps bought, then "bought already" by Space: 294 and 295 frames read back exact, every one the headless
  loop's, both expected lines met.
- **Checks:** on 610198560: `ci-run clients` green, run 52606197860; `ci-run engine` green, run 52606197740 (coverage, replays, bench;
  the gates at the second try: `h3-server`'s `a_side_that_never_begins_its_battle_…` compares a running timer to the millisecond,
  mended on `map-client/e24-last`). No golden's hash moved, only the header's format line. `exe.py check`, `cited`, `sounds --check`
  ok; `test_h3map` and `test_h3adv` pass (176).
- **L5b's review** (no must fix): the contract's texts of what is known emptied (R-l5b-1), a defeated ally and a human's request refused
  in tests (R-l5b-2), the inbox entries that still said a placed artifact is untold (R-l5b-3).
- **On the joined build** (a3053a116, 2026-12-30): the six sequences exact against both recordings, their digests as kept;
  `ally.window.txt` again, 306 frames exact; and the request **over a server**, `visits.online.window.sh ally`
  (`ally.online.window.txt`): Red's seat gets Blue's mercury, its gems, its request for wood and for gold each in a box of its own,
  65 frames exact, the seat's record the server's.
- **Left:** `MCL-STUB-167` (when the boxes show).

## L6 — A computer's turn as the original shows it

2026-12-29, builder `l2`, branch `map-client/e24-last-l6`, `cross-lane` (engine, wire, their tests). Design:
[`E24-design-last.md`](E24-design-last.md) §9.60 to §9.62. MCL-Q43 (a), MCL-Q44 (a), MCL-Q45 (a) and MCL-Q46 (a) built,
`MCL-STUB-88` lifted. Protocol **v173**'s entry (one for the second pull request); no state hash, no replay, no map import moved.
Rules: CPU-TRN-008 new, ADV-FOG-004 amended; ADR-0016 point 6 amended (#1857), `docs/06-security.md` follows.

- **Read:** `ai_hero_turn` 0x5261F0 for its calls that draw, `hero_move_step` 0x4805E0's sight test (0x4806EA, 0x48070D), its lift
  and its turn (0x480946), the five planning sites that step the hourglass, `monster_fight` 0x4A6C60 whole, `sim_apply_losses`
  0x424880 to `battle_aftermath` 0x4AC930, `adventure_battle` 0x4AD470 without a human.
- **Built, engine and wire:** a step is told whole to every viewer that sees the hero on either of its tiles, `HeroStepped`'s
  `unseen` (`wire::game::StepEnd`) naming the end it does not see; the view folded holds the hero only where it sees him; a jump and
  a garrison exit as before. The hourglass's level by the policy's points (`h3_game::computer::Hourglass`), the heroes a
  computer selects kept for a host that asks (`Memory::show`, `h3_sim`'s `Host::take_selected`): neither changes a choice.
- **Built, client:** the host of a game on this machine shows its computers' turns beside the record (`Told::Turn`,
  `engine::HostTurn`): the level and each hero whose turn comes, a hero by his id only where the player's view holds him, a
  level's tile only where the player's own message tells it; no server tells either (the original's other machines show neither).
  The view on every such hero in sight, one that stands still too (one frame of the window, *provisional*); the glass risen while
  the computer thinks; what a computer's hero takes from beside, a monster he beats and a hero who loses in sight dissolve one
  after another, each with its sound; an attack leaves the view on the attacker. A hero stepping out of the fog or into it walks as
  any other; one gone into it is off the map once the tile he was last on is explored.
- **A hot seat whose computer plays first** (`MCL-QUIRK-126`): the first human's view opened on the computer's turn without his
  cover wherever that turn outlasted the loading, so whoever sat there saw his map; covered first now, his name asked once.
- **Not built:** `MCL-STUB-157` (an assembly at once in another's turn): weighed with the lead, its line says why.
- **Compared** (`h3map.py drawn --only`): `game-ai`, `ai-walk`, `-fog`, `-fast`, `-slow`, `-blackout`, `seat-defend-town`,
  `seat-new-day-ai` the same; `game-ai-boat`'s record had no day 3 (a pile taken from beside): its gaps 74 before, 29 now, that turn
  the original's (one step of the objects' animation at its end was left, built with the review's R-l6-8).
  Against the original's frames, recorded three times more: day 3 differs in 635 pixels a frame until its end (the glass, whose level no
  record tells), 321 000 before, and in none from there on (4980 to 5520, since the review; 250 to 308 before it).
- **Played** (`h3play.py run`, every frame read back exact, every change the headless loop's): the attack, the six days (twice the same 97
  commands and hash), the hot seat attacked, the replay of an opponent's turn, new `computers-first.window.txt` (twice the same
  31 commands and hash); `computers-saved.window.sh` (saved, loaded: 874 commands each, the same hash and memories; the window's title
  in it was the program's old name); `War of the Mighty.h3m` four days twice the same hash, its computers' CPU time as before L6 (1.2 s).
- **Sounds:** none new; `killfade.82M` and the pickup's now sound for a computer's hero too (their rows stand).
- **The tests that read the original's files** (GitHub skips them; `paint::running`, `play::tests::computers`, `::graft`, `::start`):
  21 of 24 at first. A hero who came out of the fog in a boat was drawn on the water without it (mended, a test without the files
  beside it: `a_hero_comes_out_of_the_fog_in_the_boat_he_is_told_in`); two tests were wrong themselves (a battle nobody fought; a
  filter for a walk of no hero). These three green since.
- **The first day's boxes** (found by the integrator, `opt-blue`): where computers play before the game's first human they opened over
  the last computer's window; now over his own start redrawn, as the original's game begins (`engine::Played::first_day`).
- **The review** (2026-12-29, `reviews/l6.md`: 2 must-fix, 6 should-fix, a note; all built, each with a test):
  - *Must.* R-l6-1: a hero who goes into his town's garrison dissolved with the sound of a death: hidden at once now, by the host's word
    (`HostTurn::garrison`), as are those of a player out of the game. R-l6-2: a hero of the view's start who went into the fog and was
    found there stood on as a second one, the first invisible: each hero come into sight since carries his look
    (`OtherWalk::came`), and his next walk is the one's who stands.
  - *Should.* R-l6-3: the glass empty until points are used. R-l6-4: a first cover closed while the computers play shows their turn as any
    other (Save could open in it); a hero chosen at once takes the steps told later. R-l6-5: Replay Opponent Turn enabled by what was
    told of the map alone. R-l6-6: `MCL-STUB-224` built (one panel, its crest and glass changed by its step). R-l6-7: the host's
    facts of a message found by halves: the search alone, timed apart at the 25 days' 5 293 messages, 0.5 ms a graft for 28; at 19 000
    messages 2 for 400. In the game it does not show (below). R-l6-8: a turn without a step seen ends without the objects' step, as recorded.
  - *Note.* R-l6-9: a recipe's replay gives its computers to nobody, so its times never hung on a thread; said so now.
- **After the review, with the joined clients:** `opt-blue` 7 of 7 the original's. `h3shell.py drawn` 120 of 123 recipes (the disk was
  full for the last three, start videos without play): 19 not as recorded, of which 16 were drawn with the client from before the
  review too and came out the same (`opt-rows`, `-bars` and `-questions` were not); L8's builder has the options'. `computers-first` twice
  the same 31 commands and hash, `computers-seat`, every frame read back exact. The installation's tests: 31 of 33, then the two others.
- **Twenty-five days on `War of the Mighty.h3m`** (seven computers, Quick Combat), with the client before the review and after it: the same
  5 293 commands and hash; the loop's longest pass without asking for input 185 and 205 ms, on a machine with ten other jobs. Four
  days had 49 ms at most (L2). So the pause grows with the game, and R-l6-7's search was not what it is made of.
- **After the join's review** (L2's hot seat): R-join-1, a computer's attack on the human whose view does not show was never handed over
  once a human had walked by a path: the attack was found in the other's record by counting messages, and L7 tells nothing of an
  unseen step. The session numbers its commands for the host (`GameOutbound::command`; no wire change); L11's `lent` had the same
  count. R-join-3, a hidden battle of two humans: the defender's question was answered as the attacker's and play ended with an error; it is his now. Played in a hot seat:
  `play::tests::computers`, `a_computer_s_attack_on_another_human_is_handed_over_whoever_walked_before_it` (either human's walk, and with
  Quick Combat), `a_hidden_battle_of_two_humans_asks_the_one_whose_side_is_to_act`.
- **Left:** that growing pause (each graft reads the whole record anew; to be measured by its parts on a quiet machine); a hero that
  stands still is shown one frame (20 ms: the original shows him as long as its machine thinks, no number to reach).

## L7 — A click or a key stops a walk

**2026-12-29, L7** (one builder, `map-client/e24-last-l7`, from L2's branch; design §9.70 to §9.76). `MCL-STUB-24` lifted (MCL-Q87
(b), MCL-Q39 (a)); `cross-lane`: `h3-adventure`, `h3-game` (a visit from beside a step of its own), `h3-protocol` (the session steps a
walk; **protocol v171**), `h3-server` (a test alone). No state hash, replay format or map-import version changed; no golden replay
moved.

- **Read:** `hero_move_loop` 0x407B80 whole from 0x407E60 to 0x4081CE (§9.70's table: what leaves the input ring unread, which kinds
  end the walk, that the message is taken, the path made again or cleared, no clock read, a visit from beside behind a reading of
  its own).
- **Built:** the session's `Walks` (`session/game/walking.rs`): `Walk` names its pace, the server steps it on the session's clock, each
  seat told what it sees as it happens and nothing of a step it sees nothing of; the timeline's `Move::stream`
  (`timeline/streamed.rs`), its reading (`engine/steps.rs`) and the window's `strides`; the local host's steps asked one at a time
  (`Table::step_walk`), its clock standing in a walk; a stop sent in the click's pass, never waited for; a view that opens in a
  walk waits for its end (`play::view_opens`); a waiting view's readings of a long record bounded (`window/grafts.rs`).
- **Recorded:** nothing new: the original's stop is `walk-queue`, `walk-stop-key`, `-press` and `-space` (exact twice since M3). Drawn
  again since the loop changed (`h3map.py drawn --only`), every frame the same: those four, `walk-1` to `-4`, `walk-follow`,
  `-points`, `-sail`, `ai-walk`, `seat-walk-in-sight`, `seat-clock-walk`, `find-pile`, `find-event`, `board-walk`, `land-walk`,
  `cast-fly`, `cast-water`, `game-walk`, `-day`, `-finds`, `-boats`, `-flags`, `battle-won` (26).
- **Played** (`h3play.py run`, every frame read back exact, every change the headless loop's): `walk-stop.window.txt` (hot seat, 157
  and 69 frames), `walk-stop.online.window.sh` at 0 ms (184 and 505) and at 60 ms each way (182 and 508), both seats' records the
  server's; `judgement-day.window.txt` whole (8 days, 16 views; one game with its script by the new `h3play.py same`, 128 commands,
  final hash 0x128a19a185a1a65c in both), `judgement-day.online.window.sh` (499). A long walk takes what it took over a local
  server (19 tiles, 2 850 ms; §9.75).
- **Sounds:** none new: a stop has none, the steps' and their end's are the walk's own (`step_end`); taken in order up to the step
  under way.
- **Checks:** `ci-run clients` green on bf7118239 (run 52489460369: clippy, every client test, `h3-map-view`, `h3-ui` and `h3-view` at
  100 % of regions), `ci-run engine` green on 83bbcfb56 (run 52474589112; nothing outside `clients/` and the docs changed since); the
  installation's test of another player's view of a stepped walk by hand (`play::tests::walks`, 4 of 4); `test_h3play` (13);
  `exe.py check`, `cited`, `sounds --check` clean. *Found with it, older than L7* (M8's `Loop::way_asked`): a late pass showed the
  arrow for a frame where the mouse lies on a tile more than a day off as a walk ends (three runs of four on a loaded machine); the way is
  now answered before that change is shown, where the host answers at once (eight runs of eight exact since, and the four walk-stop
  games again on that build; a clicked walk onto a monolith of L1's `leaps.toml` too, on the build before).
- **Mended after its merge** (2026-12-30, found by a game that plays itself, E24's soak): with Quick Combat on, in a single game or a
  hot seat, a walk of two tiles and more that ended in a fight stopped the map for ever. The host took itself for idle since the walk's
  first command (L2's flag), so no side of the hidden battle a step began was played (`Table::step_walk`); its test
  `play::tests::walks`, `a_walk_s_last_step_into_a_hidden_battle_has_it_fought`.
- **Mended after the join** (2026-12-30): **R-join-2**, a turn's time out in a walk that ends in a fight: the session read the walk's whole
  time between the battle's start and its hand-over and ended the turn there (a shown battle fought with Defend alone before its first
  frame, a hidden one's result never seen); on this machine no clock is read while a battle of a human's is held (`Seats::elapse`; its
  test `a_turn_s_time_out_in_a_walk_ends_after_the_battle_the_walk_began`). **R-last-2**: a level-up the battle ends in lies in the same pause; play's clock
  stands until it is answered, so that the walk's time is counted then (`Reader::levels`). **An event on the tile before a walk's last** (the soak: The
  Newcomers, seed 3029, day 1): the map took the engine's end there for a visit from beside, walked the hero on, and its guards' battle
  never showed, so that the turn could not end; in `master` since #1881 too (`Move::ends_short`).
- **Escape in play and the soak** (§9.77, §9.78): built after the package. The join's review of Escape: R-join-5 (its question gone at the
  turn's end waited for its close for ever), -6 (it held back the viewer's turn and an attack on him), -7 (asked right after a walk too), -9
  (play's report told of a box closed that stays: the defended battle's and those after a hidden one). R-join-8: as the user answered
  MCL-Q149, the seat kept; `MCL-Q548`. **Found by the soak and mended:** the hang above and #1888's; a host's box told in the millisecond of
  an input (`window.rs`, `after`); the hero list's spell points a day behind for a hero that had cast (told after the turn's start).
- **Left:** nothing of the package. A `Walk`'s pace is not in the journal: a restored game's walk goes on at Walk Speed 2's. ADR-0017
  point 13 and `docs/06-security.md`'s walk row want the server's half written in (shared paths, told to the lead).

## L8 — The adventure options, the dig, the puzzle map

2026-12-28 to -29, `map-client/e24-last-l8`, `cross-lane` (the user's consent of L0): the engine's and the wire's parts the
town lane's. Design: `E24-design-last.md` §9.80 to §9.84.

**Read** (`docs/exe/map.toml`): the Adventure Options dialog whole (0x4051D0, 0x405690, 0x4056C0, 0x405730) and what runs it
(0x41AB00); the puzzle map (0x41A7F0, its dialog 0x52C1E0, 0x52C5A0, 0x52C640, the pieces 0x52C6C0); the dig from the map's
side (`hero_dig` 0x40EC90); Replay Opponent Turn (0x49D7A0, 0x49DA70); the scenario information (0x513740, 0x567290). What
was there: the engine's dig, Obelisks and puzzle projection (E09 T77 to T82), the shell's scenario panel (E27 M3) but no
in-play mode of it, M8 T11's walks shown again.

**Built:**
- **The window** (`h3_map_view::adventure_options`, play's `options_play`): the five buttons and OK, their keys, hints, help
  and cursor, each enabled as the original's; A and the button open it, its choice then runs. P, I and D run three of them
  on the map without the window (new commands of the key table).
- **The dig:** asked of the host (`DigAsked`), its texts, its hole, the Grail taken or not, its sounds (`[dig]`); a refusal
  tells what the original tells.
- **The puzzle map** (`h3_map_view::puzzle`, `scene::puzzled`, `puzzle_play`): from the options, P, the view of the world's
  button (`MCL-STUB-121` lifted) and an Obelisk's first visit by the team; the dissolve, the grey, the pieces of every
  faction. Never the view's place, never the Grail's mark (decision 284).
- **Replay Opponent Turn** on M8 T11's `timeline/missed.rs`: the map as the others' turns found it kept for the whole turn,
  in a single game's view too.
- **The session** (protocol v171): the puzzle's pictures of every tile an uncovered
  piece touches (`touches`, harvested), a frame of the map's edge for one off the map (MCL-Q557); the scenery told by the
  cells its picture draws (`h3_map::pictures`' table, `clients/capture/h3cells.py`; `TWN-STUB-26` lifted, for the regular
  view too).

**Recorded** (`h3map.py screens`, `clients/map/screens/set.toml`): 24 screens under Wine, each twice, all as recorded
(kept parts and `drawn.txt` committed): the options opened, hinted, held, helped and closed; the puzzle covered, with one,
six and all Obelisks, two steps of its dissolve, OK held, closed, in the map's two corners, and the pieces of all nine
factions. 16 of them without a differing pixel; the other eight with the 2 to 7 pixels no piece of their faction covers
(Castle, Tower, Dungeon, Fortress), where the original shows the map before a piece is gone and ours is told nothing
(MCL-Q557). `world --drawn` unchanged. Not recorded: the dig and its boxes (the message box and its pictures are recorded
elsewhere; played), Replay Opponent Turn (its walks are M8 T11's; the original's needs a second player's turn before each
capture; read and played).

What the recordings corrected in the reading: the view's columns lie from the screen's left edge, not from the rectangle's;
the window's items are drawn again after the dissolve; the default cursor's frame 1 shows over an item of the options.

**Played:** `clients/map/games/options.window.txt` (hot seat: the options by button and key, the dig refused and done, the
puzzle, Obelisks' visits), `world.window.txt` (the puzzle over the view of the world), `options.online.window.sh` (two
clients of a server; on the other's turn Dig and Replay disabled, the puzzle opens): every change of each window drawn again
headless without a difference, before the merge and after it (then with the server's debug build of the same protocol, which the script
runs: an older one is refused as `Protocol`).

**Sounds:** six call sites' rows built (0x40EF1E, 0x40F000, 0x40F0C7 the dig's, 0x41A874 the puzzle's, 0x41AA69 and 0x5FCB55
the terrain's track after it); `sounds --check` covers all 156.

**Checks** (the last code commit `76966ee1c`, the merge of `map-client/e24-last` with L1's net, L5's first and L9): GitHub's
`clients.yml` run 52472905306 and `ci.yml` run 52472904567 green (fmt, clippy, every test, 100 % coverage, `check-docs`,
`check-stubs`, `check-exe-map`). Locally: `exe.py check` and `cited` (12,902 addresses, none uncovered), `sounds --check`,
`h3cells.py` as the archives have them, the harness's tests but one that failed before L8 too (`test_h3altar`: it expects
35 recordings of a set of 38).

**Left:** the scenario information in play (L8b below), and an object that reaches into the view with cells that draw nothing,
which is not told and so cannot shape the order of the others there as in the original (MCL-Q558). Questions MCL-Q556 (when Replay is enabled) and MCL-Q557, both answered (a) by the user, 2026-12-29.

### L8b — The review's findings, and the scenario information in play

2026-12-29, `map-client/e24-last-l8b`, `cross-lane` (the engine's and the wire's parts the town and server lanes', the
screen the client lane's: consented). Design: `E24-design-last.md` §9.84 to §9.87.

**The review** (R-l8-1 to -8, no must-fix):
- **R-l8-1, Replay after a load:** the original's save keeps the others' turn records (0x49DC60, 0x49DAC0). A loaded game's
  re-run now tells its players from the last round on as it told them then (`GameSession::restored_told`; a server's restarted
  or loaded game `reopened_told`), and the view shows those turns from a loop of their own (`others_play`,
  `Screen::Replay`); a loaded hot seat's next human begins with all it missed.
- **R-l8-2, -3:** `docs/06-security.md` and MCL-Q557 say all the puzzle tells: whole objects beside the opened tiles too. The
  same sentence of ADR-0016 goes to `master` by the lead.
- **R-l8-4:** `DrawLists::without` and the gate's count of what an unseen object orders (MCL-Q558, §9.85).
- **R-l8-5 to -8:** the fog counts for Replay; a world view closed by the turn's end under its puzzle map tells the map's loop,
  so its music comes back; a key file that binds P to another command goes on working, the client's own binding giving way
  with a line in the report (`Keys::yielded`); an object told far past the puzzle's view is refused before its map is made.

**The scenario information** (`MCL-STUB-175` lifted; `MCL-STUB-176` the campaign's own screen, which nothing reaches before
E18):
- **Read whole:** 0x567290, its rows 0x5693A0, its flags 0x5698C0, its procedure 0x5699C0, the victory's and the loss's
  words 0x5139E0, 0x513800.
- **The engine** (GAM-SCN-001, `h3_game::scenario`): each player's faction and first hero as begun (kept from the build, not
  hashed), the towns, the heroes and the monster the conditions name. **The wire:** protocol v173, `GameQuery::Scenario` with the map's header.
- **The client:** `h3_view::shell::scenario`'s in-play mode (`informing`), its facts and words
  (`h3_map_view::scenario_information`), lent by the shell as Save's screen (`Dialogs::information`).
- **Recorded** (`clients/capture/shell/information.toml`, group `information`): the hot seat's window with its popups, its presses
  and its second opening (`info-pair`, 15 pictures) and one shipped map for each special victory and loss, the pixels the same in
  both runs. The first round of the single maps was worthless and looked good: eleven of thirteen showed the map's message of the
  first day, which took the key I, twice the same. Since then a recipe closes the messages (`adventure_frame`) and checks the open
  window before its picture (`scenario_information`); two entries of `screens.toml`.
- **What the comparison corrected:** the popups' frame in the viewing player's colours, not the file's blue (Red's recorded; Blue's
  helps were red in ours); a hero a condition names by the map's own name, met or not (Gulcheria, where ours said Rosic). Exact
  before those two repairs: `info-pair` 11 of 15 (the other four the popups' frames), and of the single maps artifact, resources, grail,
  monster, below, dwellings, mines, transport, hero-lost and standard.
- **R-l8-4's count:** 587 places on the 159 shipped maps, 570 where both objects draw a pixel (`h3-map-view gate`): MCL-Q558.
- **Coverage:** a `matches!` over a nested or-pattern counts as never run where a test takes one side of it alone (`last_round`): the
  gap was a missing case, a turn the system ended.
- **Checks:** `ci-run clients` 52603113944 green on 081cd3b22; `ci-run engine` 52603186262 green on it too (coverage, replays, gates, bench). `exe.py check`, `cited`
  (13,111 addresses, 0 uncovered), `sounds --check` (156); the harness's 264 tests.
- **Played, a first time** (2026-12-29, with binaries of 9c18d5553, before the two repairs above): `information.window.sh`'s first part
  whole (the information on both players' turns, from the options too, the save); its second found **Replay Opponent Turn dark in a
  loaded hot seat**: the window asked the host for the earlier turns only where a view began with no turn, and a hot seat's begins
  with its own cover. Mended (`others_play::untold`); no test saw it, since the installation test went past the window.
  `information.online.window.sh` as far as Blue's turn: Red's part whole; its line then closed a window that had closed by itself as the
  turn came, and so left the game (the line is gone). Replay's first frame measured: §9.84.
- **The installation tests:** `others_play` (2, a hot seat's cover in it) and `h3-client`'s `in_play::tests::the_scenario_information_shows_over_the_map_until_back` pass on 1f5954f42;
  `ci-run clients` 52616931120 green on it.
- **Its own review** (no must-fix, six should-fix; -7, the epic's line, the integrator's):
  - **R-l8b-1, -8:** the conditions' pictures by the game's settled conditions as their words; a map without a name shows none.
  - **R-l8b-2, -5:** Replay Opponent Turn shows the whole round wherever a view was told a part of it: a server's save loaded in the
    setup (its client now fetches the record), a seat taken again in another's turn, a hot seat's human with a computer's turn
    before the next human's (`Seats::others`, `ScreensHost::replays`). The tests' stand-in server went on from a save without the
    round told, which hid the first: it now does as `h3-server` (`saves::continued`).
  - **R-l8b-3:** a client with its token alone sees by the events told in its own turn that it began, after a server's restart too.
  - **R-l8b-4, -6:** the host's loop and the map's hand the sounds over to each other; it starts from today's panels and view.
- **The user's answers** (2026-12-29, 23:11, "as recommended"): MCL-Q558 (a) (`MCL-QUIRK-136`), MCL-Q559 (a), MCL-Q560 (a)
  (`MCL-QUIRK-137`), all as built.
- **On the joined build** (a3053a116, before its own review's mends): `drawn --group information` **30 of 30 pictures the original's**
  (three of the single maps 10 ms before the recording's time, whose two runs agreed there), kept in `drawn.txt`. The other shell groups
  against the program from before the last task (`master` d36454c53, its tree and binary drawn beside): `scenario`, `advanced` and
  `options` 629 frames the same byte for byte, 39 changed in two places of the map alone, both meant: scenery at the fog's edge that now
  shows as the original's (0 pixels beside the recording, 19 before: L8's cells) and the hero lifted as the view opens (L11). **Older than
  the last task, the client lane's:** `drawn.txt`'s lines of 15 recipes are stale where the map shows, since the engine's Random
  starting bonus for these games became wood and ore (the masks leave out the sulfur of the time), and `opt-blue` waits for a map that
  opens on Red's computer turn.
- **Played on the joined build:** `information.window.sh` whole, every expected line met, and yet **the loaded game's replay showed
  nothing**: one frame, where Blue's two steps are four. The host waits for a window's next change (`Dialog::due`), which the replay
  told only after its first pass, and so slept its longest wait, 250 ms, through the whole of it (`Kept::show` now looks for it as it
  opens). The test had stepped every 10 ms and saw all; the game's line asked for "hosted, closed" alone. Both now go by the host's own
  waits and count the frames.
- **After M8's third look** (design-m8 §8.69): the host's loop of the others alone shows a server's and a hot seat's turns as that look's
  replay does, battles and fades too, a single game's as the original's records (`reach::Hosted::humans`, read by `Loop::plainly`).
- **On the final binaries** (2026-12-30; `drawn` on 1586da26a, the games on b61ac6022): `drawn --group information` 16 of 16 recipes as
  recorded, all 30 pictures the original's. `information.window.sh` whole: the loaded game's replay shows Blue's two steps, then the
  map as it stood, the still before it and after it the same. `information.online.window.sh` whole: Red's replay after the server's
  restart, and Blue's of Red's whole turn, whose first step lay before his window came back; each view's frames read back exact, each
  record the server's. `load.online.window.sh` whole: a save loaded twice in the setup, each record the server's from its message 1.
- **Known, small:** the first frame of the host's replay is made with cold pictures, so of two steps' four frames in 200 ms one may be
  passed over on a busy machine, as the map's own frames are; the games ask for three.
- **Left:** nothing.

## L9 — The quest log

(2026-12-28 and -29, builder `l9`; design-last §9.90 to §9.94; protocol v171, `cross-lane`.)

- **Read:** `quest_log_open` 0x52E430 and all it calls, its three callers, the nine quest types' lists and
  the texts' records, `quest_init` and `seer_hut_load`'s draws (13 new entries and 4 amended in
  `docs/exe/map.toml`). The window is the picture, sixteen centred rows, the bar and the OK: no quest's
  picture, no title item, no hint, no right press, no deadline, no reward.
- **Built, the engine** (`cross-lane`): **ADV-QST-014**, the quest's text variant and the seer's name drawn
  as the game is built (`AdventureState::draw_quest_words`, the setup stream's last draws; ADV-QUIRK-79:
  the original divides by zero at the 49th hut), told with the log's entries beside the hero a mission
  names where the map gives it a look of its own (`QuestLogEntry`'s `variant`, `seer`, `hero`); a player's
  world keeps them for its own log's quests alone. Three quest goldens' final hashes moved
  (`quests-guard-s1`, `quests-hut-s1`, `quests-monster-s1`: commands and checkpoints unchanged); no other
  draw or hash.
- **Built, the client:** `h3_ui::quest_log` (the window), `h3_map_view::quest_log` (the rows' texts, the
  button's state), `crate::quest_play` (hosted over the map, on another player's turn too), the hero
  screen's and the meeting's child (`hero::Child::Quests`), an ally's garrison hero's its owner's quests
  (L5's `AllySeen::Held::quests`); the button lit or put out by every visit's end as the engine's log
  stands (`Hosted::log_lit`, over L1's feed `crate::purse`). `MCL-STUB-103` and `MCL-STUB-220` lifted.
- **Recorded:** 32 recordings of six situations (`clients/map/quest-log/`, `h3quests.py`), every one exact in
  two runs under Wine: twelve quests of the types 1 to 8, seventeen, forty, long rows, none, two in the
  meeting; the bar, the OK, the keys, the right button, an expired deadline; opened by the button, by Q,
  from the hero screen and from the meeting. The visits lie where the engine lets a hero step: a Seer's
  Hut is not entered from above, so none of the situations' visited huts lies below its hero.
- **Played:** `quest-log.window.txt` (hot seat, `quests-pair`): dark before the first visit, lit at its
  end, the log by the button and by Q, from the hero screen, from both heroes of the meeting: 121 of 121
  frames exact, every expected line met. `quest-log.online.window.sh` (Red's seat in its window against a
  local server, the same map): the log on day 1 by the button and from the hero screen, on day 2 by Q,
  121 of 121 frames exact, nothing of the log sent (Red's four commands in the journal: two steps, two End
  Turns), each seat's record the server's.
- **Sounds:** the OK's `button.wav` as it goes down (`button_press` 0x4568B8, its ledger row set); the
  opening, the rows and the bar have none in the original. The button that opens it presses through the
  panel's and the screens' own.
- **Checks:** `ci-run clients` 52444112233 green on fe98521ed (the last commit of code; coverage of the pure
  crates 100 %), `ci-run engine` 52437686679 green on 9c34dfcb6 (coverage, replays, gates, bench; no
  engine code after it). Locally, since GitHub skips what needs the installation: play's tests of the
  hosted windows, the quest log, the ally's town, the hero screen and the meeting; the three quest goldens and the three shipped maps' verified; `exe.py check`, `cited`
  and `sounds --check`; the harness's `test_h3quests`; ours drawn again and the same: `quest-log` 32,
  `hero` 185, `meeting` 165, the sequence `hover-quests` (44 frames), whose hint shares its lists.
- **Questions:** MCL-Q564 (who draws a seer's name and a quest's text: the engine, as built), MCL-Q565
  (the meeting's Quest Log in a network trade: his own quests, as built).
- **Left:** nothing.

### L9b — The visits of the quest objects and the borders

(2026-12-29, builder `l9`; design-last §9.96 to §9.98; protocol v173, `cross-lane`.)

- **Read:** `seer_hut_visit` 0x573670 and `quest_guard_visit` 0x572B60 with all they call: the nine quest types' five
  methods, their texts and pictures, the rewards' pictures and gifts, `message_box_pictures` 0x4F7690, the borders' branches of
  `visit_object` (23 new entries of `docs/exe/map.toml`).
- **Built, the engine** (`cross-lane`): what the client cannot know is told: the map's own quest texts at the moment they are
  shown (`QuestShown`'s `text`, the offer's), which entries of its list the hero lacks (`QuestText::Progress`), the reward's
  experience with Learning (`DecisionView::Offer`'s `experience`), an expired guard's variant, a visited hut's seer
  (`Known::Seer`, ADV-VIS-006). The map writer writes a quest's deadline and texts (`Extras::quest_texts`), for the
  recordings' and the games' maps.
- **Built, the client:** `h3_map_view::quest_visit` (the texts, the pictures, the days left, the reward's picture),
  `engine::errands` (a visit's errand from the events, the view and the quest log), `Told::Errand` and `Ask::Quest` in the visits,
  the borders' boxes; the Quest Log's button without a host; `[[quest_log]]`, `quest_checks`, `deadline`, `texts` and `reward` of a
  situation, in the harness too. Lifted: `MCL-STUB-154` (these visits told nothing) and `MCL-STUB-160` (the hint of a hut whose
  quest is done names its seer).
- **Recorded:** 35 sequences (`clients/map/sequences.toml`, `quest-*` and `border-*`; §9.97 lists them), each exact in two runs
  under Wine and ours 0 pixels from them, their digests in `drawn.txt`: the nine types at the first visit and at a later one, the deadline's days, the map's own
  texts, nine artifacts in two boxes, every reward's picture, yes and no, a hut without a quest and past the deadline, the
  guard asked, passed and past the deadline, the tent twice, a closed guard and a closed gate. Not recorded, with the
  reasons in §9.97: a quest for creatures accepted, the two dialogs after a reward, the empty message's other two texts.
  A map with a monster or a tent draws the turn start's bonus otherwise at each run, a date asks for a hero chosen after it: those
  situations write the treasury and give Red a second hero that stands first in his list.
- **Played:** `clients/map/games/errands.window.txt` on `errands.toml`: a quest refused, asked again by Space, given its Axe for two
  levels; a guard with the map's own words, passed at level 3; 1 000 gold for ten gems; Archangels without room; a hut without a
  quest; a tent twice, its guard; a closed gate; a hero whose whole army is asked for, refused, asked again by Space; a quest for
  skills without a deadline; the mouse over the first hut with its quest and after it. In a hot seat's window 406 of 406 frames
  exact, its eight expected lines met (binaries of 1586da26a); over a server (`visits.online.window.sh errands`) 401 of 401, the
  seat's record the server's (messages 1 to 142; the final binaries, b61ac6022). The record player shows both records whole (R-l9-2: the button as the
  log was told, Space's visits among the walks').
- **Found on the way:** a cast's own number in the status window stayed after a later visit's spell points
  (`Loop::window_mana`); mended for every gain.
- **Sounds:** none of their own: the step's and the boxes' `button.wav` as recorded (`quest-level`, `quest-done-resource`); a Quest Guard
  passed goes with a pickup's sound and its dissolve (`artifact_pickup_remove` 0x49E170, recorded in `quest-guard-done`); no row of
  `docs/exe/sounds.toml` changes.
- **The review** (R-l9b-1 to -6): a quest's question that no walk's visit lays out was a yes/no without a word, whose yes gave the goods
  away: worded by `errands::worded` or not asked (tests: the pure one, `play::tests::opened` with a guarded hut and a refused answer).
  A guarded hut's, guard's and tent's words after the monster beside it, on L4's visit that goes on (merged here; a hosted
  game's test each for a beaten and a joined monster, the question, the tent). The fair player's world keeps a visited hut
  visited, so one it finished is worth 0 to it in later weeks too, as to the original's: right, and named in `POLICY_VERSION` 46's entry and
  the ai lane's inbox. A log told in another player's turn is the next walk's in a record. A border's box rests on the visit having
  taken place: streamed walks have none for an unpaid last step (`border`'s words).
- **Checks:** `ci-run clients` 52620131396 green on 783db2728 (coverage of the pure crates 100 %; the user's answers after it: the final
  report names the run), `ci-run engine` 52626949116 green on 0ad9b1667 (coverage, replays, gates, bench). Locally, since GitHub
  skips what needs the installation: play's tests of the quest log, the popups, an ally's town and the opened questions; the
  harness's `test_h3map` and `test_h3quests`; `exe.py check`, `cited` and `sounds --check`.
- **Questions:** MCL-Q566 and MCL-Q567, both answered (b) by the user the same day, 23:11, "as recommended", and built: the days of a quest
  for skills with a deadline alone in play (`MCL-QUIRK-141`), the engine's own refusals named in our words (`QuestText::Refused`).
  MCL-Q331's second case stays as built.
- **Left:** nothing, no stub. After the user's answers `quest-skills` was drawn again with the binaries of 1586da26a: its 11 frames
  the same, its digest as recorded.

## L10 — The Kingdom Overview

(2026-12-28 and -29, builder `l10`; design-last §9.100 to §9.107; protocol v171, `cross-lane`.)

- **Read:** the window whole: its opener, page, constructor, drawing, presses, hover, procedure, bar and flags (14
  functions, 3 strings and the globals in `docs/exe/map.toml`). No artifact or creature moves between heroes in it.
  Its only opener is the map's button 3 or K; its only way on is a town's picture.
- **Built, the client:** `h3_map_view::overview` (`facts`, `laid`, `open`), `crate::overview_play` (hosted in play, on
  another player's turn too), `crate::overview` (the recordings' viewer, `h3-map-view overview`), the loop's ask
  (`timeline::kingdom`, `reach::Hosted::kingdoms`); the heroes' page offers the specialists' Upgrade
  (`creature::open_away`). `MCL-STUB-7` narrowed: its notice for this window only where a host takes none.
- **Built, the engine and the wire** (`cross-lane`: server, town, adventure): `GameQuery::Income` (GAM-RES-003's day,
  the asker's alone); `AllySeen::Visitor`'s `AllyScreen` (TWN-VEW-009: the overview opens an ally's visitor's hero
  screen, its owner's quest log and its book with it); `Manage::Dismiss` of a garrison hero (GAM-MAN-003: the overview
  offers it).
- **Recorded:** 16 runs of three situations, 150 shots (`clients/map/overview/`, `h3overview.py`), every one the whole
  screen exact in two passes under Wine. They corrected the first reading in nine places (§9.106). Not recorded: End
  and Page Down with fewer than four rows (MCL-Q576), the fades, the ally's visitor's hero screen whole (§9.106).
- **Played:** `overview.window.txt` (a hot seat of one, `overview-full`): 68 of 68 frames read back exact, every
  expected line met. `overview.online.window.sh` (Red's seat in its window against a local server, `overview-few`):
  every frame exact in two runs (98 and 95), Red's six commands in the server's journal and no other, each seat's
  record the server's. `play/tests/overview.rs`: a hot seat's and a server's pictures the same, Blue's seat on Red's
  turn changes nothing; the shared window tests (`play/tests/hosted.rs`): the turn's end, a dropped connection, late
  answers, the held popups and buttons.
- **Sounds:** none of its own (no call site in 0x51BD50 to 0x5225D0); its buttons `button.wav` through `h3-ui`'s
  standard button, as the dialogs' over it.
- **Checks:** `ci-run clients` 52477693782 (coverage of the pure crates 100 %) and `ci-run engine` 52477743348 green on
  54b7d881f, the merge of L1 (the last commit of code). What follows ran on the merge of L5 and L9 before it.
  Locally, since GitHub skips what needs the installation: play's tests of the overview, the hosted windows, the
  ally's town and the quest log (48 passed); `exe.py check`, `cited` (0 uncovered) and `sounds --check` (156 call
  sites); the overview's 150 shots drawn again after the merge and the same. The harness's Python tests: all but
  `test_h3altar`'s count of its set (35 written, 38 there: the shared branch's own, not of this package).
- **Questions:** MCL-Q572 to MCL-Q579, answered by the user on 2026-12-29 (12:08), each as recommended: Q573 to Q575,
  Q578 and Q579 (b), fixed in play, the original's behind `Bugs::Original` for the recordings; Q572, Q576 and Q577 (a).
- **Left:** nothing of the window.

**The review's fixes** (2026-12-29, branch `map-client/e24-last-l10fix`; ten findings, R-l10-8 with L9's):

- **R-l10-1** (`cross-lane`: game): a garrison hero's dismissal tells the town's emptied bar (`TownChanged`) to each of its
  viewers; `a_garrison_hero_s_dismissal_folds_as_observe_shows_it` holds the fold equal to the view, an ally's too.
- **R-l10-2:** `docs/06-security.md` says what v171 tells of an ally's visitor, its owner's quest log the second case of
  MCL-Q331's, the day's income asked, a garrison hero's dismissal; GAM-SPL-002 and GAM-MAN-003 likewise.
- **R-l10-3:** the window closed for a town asks that town by its entrance (`reach::OverviewTown`), a town or hero lost on
  another's turn leaves the rows at the next pass, and where no town's screen opens the map fades in.
- **R-l10-4:** over a garrison hero's screen a hero of its list on a town's entrance has no Dismiss (`hero_play::visitors`).
- **R-l10-5:** the Daily Income is the opening's in every host (0x51ECA2).
- **R-l10-6, -7:** an artifacts' button sets the bar's value; the flags' buttons show their column alone. Recorded: the run
  `stale`, five shots, exact twice at the first try: 17 runs, 155 shots now.
- **R-l10-9, -10:** the hire's gold falls in its test, a garrison hero dismissed from the window in a hot seat and over a
  server; the stale texts.
- **Found by R-l10-4's test:** over a garrison hero's screen the hidden frame of the list took the click of the list's first
  row; the original's takes no mouse there (0x4E1BC5 removes its states 2 and 4). Mended in `hero::layout`, the town
  screen's garrison hero's with it.
- **The user's answers built** (MCL-Q573 to Q575, Q578, Q579: (b)): the window goes by its host's one profile, play's the
  fixed one; `play_shows_the_kingdom_without_the_original_s_slips` and the model's tests of both.
- **Checks:** on b5f69d756, the merge of 5eba1bb48 (the last commit of code): `ci-run clients` 52566861299 green (coverage of
  the pure crates 100 %), `ci-run engine` 52566886622 every job but `bench`,
  whose one finding is a drop, not a rise (`month-start-xl-144` -2.41 %: a baseline, the integrator's); play's tests of the overview (7, on the installation);
  `exe.py check`, `cited` and `sounds --check`. On the merge of b58113fef before it (fc090e499): drawn again and the same, the
  overview's 155 shots and the hero screen's 187; `overview.window.txt`, 68 of 68 frames exact, every expected line met. Not
  under a test: the map's fade in where no town's screen opens after the overview (the window's loop).

## L11 — Sounds and small ones

(2026-12-29, builder `l10` as L11; design-last §9.110 to §9.119; client alone, no version. Without `MCL-STUB-152` and
MCL-Q49, another builder's.)

- **Read:** `battle_start`'s two draws, `adventure_key_down` whole (Enter, T and the keys ours lacks), the end of
  `visit_and_update` with the sound manager's +0x8C, `music_thread`'s opening, every setter of the walker's pose
  (+0x1EC, +0x1FC), `hero_relocate`'s choice.
- **Built:** each battle's own start sound and track (MCL-Q96 (a)); Enter's screens and the hero chosen again, T's next
  town, play's view opened with its hero lifted (MCL-Q108 (a)); the music begun at the pass that asks it, decoded as it
  plays (`h3_battle_client::tracks`; the map's, the battle's and the shell's); the music asked again at a visit's end
  (0x4AAB70); a road's step sound as an option, `road_step_sounds` in `settings.toml`, off by default (MCL-Q11 (c)); a
  game the server does not host said in a box (MCL-Q127 (b)); a Castle Gate's arrows (`MCL-STUB-212` lifted); an ally's
  visitor's boxes at a town event's building in a hot seat (`MCL-STUB-219` lifted), and its level-up, which stood the
  game still; another human's turn named in the bottom right panel (`MCL-STUB-223` lifted); the minimap's drag, which
  looked ten minutes ahead at every move. The walker's pose (MCL-Q82): read, no frame shows it, nothing to build.
- **Recorded** (each twice under Wine, `clients/map/timelines/`): `key-enter` (9 screens, the passes alike but for the
  start's random resource in the panels), `key-enter-hero` (9, alike), `gate-arrows` (50, alike but for the cursor's one
  draw at 500 ms); the minimap's drag in real time (§9.117). They confirm Enter's two parts.
- **Played** (before the last joins): `gate-arrows.window.txt` (the arrows stay, their end walks at once: 93 frames read
  back exact), `refused.online.window.sh` (both refusals said in the window, the dialog as it was), `computers.window.txt`
  with sound (a computer's turn's `AITheme0` heard at the end of the fade before it, the map's first track in the pass that
  asks it; 98 frames exact), the computers' and battle's tracks with it.
- **Sounds:** the ledger's 0x4AAB70 `built`; all 156 call sites covered. No sound of its own in the rest.
- **Checks:** `ci-run clients` 52585864254 green on 8a64efc1e, the last commit of code (coverage of the pure crates 100 %);
  `exe.py check`, `cited` (0 uncovered), `sounds --check`, `check-docs`, `check-stubs` and the harness's 263 Python tests.
  With the installation, which GitHub lacks (`h3-map-client`'s `play`, `audio`, `sounds`, `battles` and `window` tests): 272
  passed, 4 failed, none in code of this package: three held-popup tests on L8's windows (`play::tests::hosted`; they fail
  on the joined branch too), and `world_play::tests::the_window_over_a_map`, whose count was wrong, mended: it pressed the
  puzzle map's key twice and counted the two presses' samples as one. The original plays one a press (`button_press`
  0x4568B8), none in the window's procedure (`view_world_proc`), and `Obelisk.wav` at the puzzle map's opening
  (0x41A874), which is the map's cue here.
- **The review** (R-l11-1 to -7, no must-fix), mended: a click on the arrows a gate left walks only the hero whose
  destination it is, and Move Hero walks once a server told the way; an Academy's level-up opens right after its box,
  before the building's and the rest of the start, an own hero's too (`timeline/learnt.rs`); `ally-events.window.txt`
  one Enter for each box, with what the report must say; `--wait-for-sounds` leaves the file's roads' steps as they are.
- **On the joined build** (`base4`, a3053a116): `enter.window.txt` (76 frames exact), `gate-arrows.window.txt` (97) and
  `ally-events.window.txt` (101 over its four views) as they expect: the ally's level-up right after the Academy's box, over the cover's
  screen, in its colours, the building's box after it, five commands (the third team's computer ends its turn too), day 2.
  `key-enter` against the viewer 0 pixels in 9 frames (its scroll speed is 0, now named in the sequence: the
  recording had it, the viewer took 1); `key-enter-hero` and `gate-arrows` against play (§9.111, §9.118); the drag
  (§9.117); a walk on a road with `road_step_sounds` starts `horse22.wav`, without it `horse02.wav`.
- **After it:** the map's keys N and L (`MCL-STUB-184` lifted, §9.111), read in the code, no recording.
- **On the final binaries** (1586da26a and b61ac6022): `leave.window.txt` (N's question closed by Escape, L's taken: play
  ends in Load), the same with N taken (`NewGame`), both keys nothing in a hot seat; `ally-events.window.txt` with its five
  commands; `refused.online.window.sh`, both refusals in M8's two boxes, the dialog as it was. Mended for them: `h3play.py`
  takes `expect` lines after `over`, the refused Host's script the window's new title.
- **For the epic:** a kept window game that presses Enter where no box is
  open now opens the hero's or the town's screen, as the original.

## L12 — Records, and what was never recorded

2026-12-29, builder `l3`. Design: §9.120 to §9.124. (L3's review findings, R-l3-1 to -6, are under L3.)

**Read.** Nothing new in the executable: `choice_frame_popup` 0x4F0B20 was read whole at L3, `apply_timed_event` 0x4CD710 at M7
(design-m7 §7.45), which settles MCL-Q86.

**Built.**
- `MCL-STUB-161` lifted: a box's pictures' texts over the hero screen, the meeting, the creature dialog, the spell book, the
  Kingdom Overview, the town screen and the box a gift opens over any dialog (`h3_ui::message::Open::with_helps`, `help`,
  `hold`; the hosts' `describe`).
- MCL-Q86 (b): a timed event's loss at a hot seat's cover is at most what there is (`paint::timed_events`).
- MCL-Q41 (a), `MCL-STUB-15` lifted: a record's open decision read at its visit; no wire change (v123 tells it).
- MCL-Q83 (a): `h3 adventure run --humans`, and the harness's scripted games name their humans.
- `MCL-STUB-4`, `-16`, `-70` lifted (design §9.124).

**Recorded** under Wine, each at least twice, ours against the original's screens:
- Town Portal to an ally's town, by the nearest and by the list (`cast-portal-ally` 14 frames, `cast-portal-list-ally` 18),
  Dimension Door from a boat to water and to land (`cast-door-afloat` 20, `cast-door-afloat-land` 10), a timed event's loss at
  a hot seat's cover (`seat-event-loss` 16): every frame exact, nothing to mend.
- The pictures' held texts: three over the hero screen (`box-skill-`, `box-morale-`, `box-assemble-picture-held`), one over the
  meeting (`skill-picture`), the book (`combat-text-picture`) and the overview (`box-pictures`): exact.
- The town screen's (`dungeon-box-help`) corrected ours twice: the Academy's one picture had another id than the boxes of
  several, so its text never showed, and a right press beside it reached the town under the box. Then the
  cursor's place under the held text; 25 of 25 screens exact since.
- `game-asks`: the chest's box with both amounts, 43 frames exact (three differed before by 136 pixels).
- `seat-defend-town`: Auto Combat enabled as the original's (479 pixels at 12 610 to 12 860 before) and the fade in exact (1 476 to
  1 658 before), twice; its last two frames differ by some 30 087 pixels as they did (30 083 and 30 085: the water's phase, MCL-Q81).
- `seat-defend-level`: all 40 frames exact, for the first time (55 901 pixels in the fade in before); `-garrison`: 38 of 40, its last two
  the water's again; each once, the original's side having been recorded twice in November. `-hero`, on its new script twice: exact but
  for 13 130, where the original put the hand-over's cover on the screen in two parts, the second a millisecond later (listed as a gap).

**Mended by the way.**
- A computer's first command began in the battle's fade in already: its shooter without its count box, 1 586 to 1 818 pixels of
  `seat-defend-town`'s frames at 11 910 to 12 010. Every stack stands until the fade's end (`Moment::before_first_turn`).
- The installation's tests of the hosted windows failed for L8's two (GitHub skips them): a left button did not end the
  adventure options' held help, as every held box's (`popup_run_held` 0x602A40); the puzzle map has no popup, which the tests did
  not know.

**The review's findings** (2026-12-29, no must-fix), each with a test but where told:
- R-l12-1: a key held as a box's text opens and let go under it draws its button up without its click (CLT-Q39), on the map,
  over the town's boxes and in the town's level-up; the OK stayed stuck before.
- R-l12-2: a turret's first shot and a computer hero's first spell do not show in the battle's fade in either.
- R-l12-3: a map's timed event without a text has the empty text in its box, not a Pandora's Box' (`event_told` by
  `town_events::message`); a gain and a loss stand in one box. Older than L12.
- R-l12-4: a told box's own 15 s wait under a held text on the map too. R-l12-5: the right button's release clicks the OK of a gift's
  box that the left one holds.
- R-l12-6: the record player's new parts (`played_defends`, `played_lost`, `grow`) have no test of their own. The review ran
  `h3-map-view record` over 40 records of 20 golden games, 38 to their end with every battle handed over, the last town lost and the
  days left among them. The two of `travel-grail-lost` are refused, as every record on `e09-travel-36.h3m`: the map holds a Grail, which
  the import takes as the setup's (since 6 December) and `engine::kept` still counts as an object. Older than this run, the
  record player's on a map's file alone.
- R-l12-7: measured with the development build, one fold of the longest record (`banks-s161-d28`, 2 269 messages, 2.5 MB) takes 37 ms;
  not measured with a release build. The last view asked is kept, so a held popup folds once.
- R-join-4 (the review of the joined packages): the text held over a hidden battle's box or a defender's level-up shows once the
  host laid it out; before, only the loop's own turn drew it, so the mouse went and nothing came.

**Played:** `box-pictures.window.txt`, a hot seat in its window: over the hero screen, the meeting, the book, the overview and the
town each text shows while the button is held and goes at its release, the box as before; 97 of 97 frames read back exact,
its awaits and nine expected lines met. The same lines at a server's seat (`box-pictures.online.window.sh`): each text awaited over
its window, 214 of 214 frames exact, both records the server's.

**Sounds:** none: no box here plays a sample of its own; no row of the ledger changes.

**Checks:** `ci-run clients` 52623199318 green on 7f73a801c, the review's findings in it (coverage of the pure crates 100 %), `ci-run engine` 52594694344 green
on f8f497fec (no code of the engine since). Locally: play's tests of the popups 4 of 4, of the hosted windows, the town, the quest log,
the overview, the screens and the grafts 83 of 86, the other three, mended above, passed after it (8 of 8 with the popups'); `check-docs`,
`check-stubs`, `check-exe-map`, `exe.py check`, `cited`, `sounds --check`, the harness's Python tests.

**Left.** Nothing of L12's list. `MCL-STUB-188` is L3's.

## The first pull request (2026-12-29)

L1, L2, L3, L5, L7, L8, L9 and L10, each reviewed by a second agent, joined on `map-client/e24-last`; an integrator's record.

- **Versions:** protocol **v171**, one for the eight (each had taken its own; `master` took v169 and v170 meanwhile); game state hash v52, map
  import v45; the computer's policy v45 (R-l5-2); adventure v37 and towns v6 are `master`'s. The 189 adventure goldens played again from
  their own commands: every command accepted, the same last days, only hash and version lines moved.
- **Built twice:** the town list; the town lane's stays (TWN-LST-001, #1846), L5's went (§9.57).
- **A map battle's own obstacles** (BAT-GEO-004, GAM-BAT-001, `master`'s #1846) **against the original:** nine recorded sequences changed, each in
  exactly the three frames of the dissolve into the battle. Six recorded again under Wine, twice each: the same counts in those frames both
  times; one round of each with the timeline exactly as recorded (`battle-won` both), the other with a screen split by a millisecond, the machine
  overloaded. Pixels that differ from the original's:

  | Sequence | Before | Now |
  |---|---|---|
  | `battle-won`, `battle-retreat` | 46 223, 47 409, 43 588 | 3 882, 4 116, **0** |
  | `battle-mine`, `battle-mine-retreat` | 31 033, 32 749, 29 010 | 3 891, 4 125, **0** |
  | `battle-garrison` | 43 817, 44 878, 51 453 | 1 476, 1 585, 7 865 |
  | `seat-human-hero` | 41 935, 43 083, 43 393 | **0, 0, 0** |

  What is left is no obstacle: when the first stack becomes active in the fade in (`MCL-STUB-187`). Not recorded again: `seat-defend-hero`, `-garrison`
  and `-level` (14 s each, past the harness's time under that load); ours changed in the same three frames alone, and their `-frames.txt` still count
  against our old obstacles.
- **`seat-defend-hero`'s script** walked a row an obstacle closes now: 73, 78, then the attack from 82; every other frame as recorded.
- **Two bench baselines** at CI's counts (run 52560621274): `month-start-xl-144` -2.41 %, `random-play-teleporters-36` -2.03 %, both less work, most of
  it `master`'s drift below the gate. The sandbox built without link-time optimisation, so its own counts (+9 %) are another program's.
- **Played after the joins:** `gifts` (637 frames), `facts` (677), `options` and the new `computers-replay` (192: Replay Opponent Turn after a computer's turn of
  this machine), each frame read back exact, every expectation met, on 7ae62fcc3, before L7 and L10's fixes were joined.
- **Left for the second:** R-l1-2 (with L4), R-l3-1, R-l5-1, R-l9-1, the reviews' "should fix" ones, L4, L6, L9b, L11, L12. About two seconds pass between the click on
  Replay Opponent Turn and its first frame (told to L8's builder; in L8's own runs too).
- **The shell's screens** (`h3shell.py drawn`, 107 recipes): 87 as recorded, 20 not. 19 by `master` since that record (2026-12-04), none by the eight; nine recorded once more under
  Wine: 34 pixels differ, the starting bonus's digits outside the masks, and the hint below the first day's box (the client lane's inbox has the list). The 20th is
  ours: **`opt-blue`**, a single human who is not first in turn: his first day's box shows at once, in the view that opens waiting (L2), over the computer's flag and hourglass; the
  original shows it as his own turn begins, over his hero's panel. L6's builder has it, for the second.
- **Checks on the last code** (17ccd530b; after it one test of the server, documents and records): `ci-run clients` 52593848240 and `ci-run engine` 52593849583 green (coverage
  100 %, replays, bench, gates). `cargo xtask verify --scope map-client --summary --with-original-data`: every step but `check-lane`, which `--cross-lane` passes. Drawn again and the
  same: every still and every sequence but the nine above (249 of 283 on 5eba1bb48, the rest and six samples on the last code), the town's families, the overview's stills.
  The server's test of a silent side across a restart compared a running timer exactly and failed at random; it allows the milliseconds now.
- **Tests that need the installation** (GitHub skips them), run here: `script::tests` pass, Judgement Day's pinned hash with them; three of `play::tests::hosted`
  fail (`a_button_the_left_button_holds…`, `a_held_popup_hides_the_cursor…`, `a_key_let_go_under_a_held_popup…`), on L8's options and puzzle windows, and
  `world_play::tests::the_window_over_a_map` (two sounds at the puzzle map's opening, one expected; L11's run on his branch). The three are mended on L12's branch; the fourth is open, for the second.

## The second pull request (2026-12-30)

L4, L6, L11, L12, the second halves of L5, L8 and L9, the reviews' findings and those of the join's own review (R-join-1 to -9), Escape and the soak, joined on
`map-client/e24-last-b`; an integrator's record.

- **Versions:** protocol **v173**, one entry (L4, L5b, L6, L8b, L9b; M8's third look took v172 meanwhile); the computer's policy v46 (L5b's requests and placed artifacts, L9b's
  visited huts in one step), its memory v27; replay format 47 (the header line of the 189 adventure goldens, no hash moved); game state hash v52 and map import v45 unchanged.
- **Decided at the join:**
  - *What a computer's move takes and beats* (L6) *with the others' walks live* (M8, design-m8 §8.69): where the viewer waits through a turn or is shown it again (`Loop::missed`)
    all of it comes at once and fades where it lies (`Loop::ai_told`); in a single game one after another, each with its dissolve (`Loop::ai_leaves`).
  - The first human whose computers still play on this machine (L6, R-l6-4) is no viewer who waited: M8's replay leaves him out (`Loop::runs_on`).
  - The pickup's sound a recording drew (L9b, `sequence::Drew`) holds for the raised creatures' box too (L4, `Loop::pickup_pick`); a visit that goes on (L4) carries
    L9b's errand and L12's decision; each end of a computer's walk names its message (L12) beside its dissolves (L6).
  - M8's ways of a hero asked once a stand (§8.70) serve Move Hero with a Castle Gate's old arrows as well (L11, `Loop::move_strayed`).
- **`battle-garrison` nearer to the original:** a scripted game's other players are computers now (L12's `--humans`, MCL-Q83 (a)), so Auto Combat is enabled in the battle that
  fades in, as the original's. Recorded three times more under Wine: 0, 0 and 6 207 pixels differ in the dissolve's three frames (1 476, 1 585 and 7 865 before), the same each time, one screen
  a millisecond off the recorded timeline; what is left is `MCL-STUB-187`. Its digests are recorded anew.
- **Built twice:** a game the server does not host said in a box (L11, §9.115; M8's close, #1887, §8.71): M8's stays.
- **Found by the join and its tests:** two pairs of tests shared a map file's name and one deleted the other's; `remote::tests::a_quiet_seat_keeps_its_connection_alive` failed at
  random (its second drain could take the Pong the third waited 60 s for); `opt-blue` (the shell's recipe): a single human's first day's boxes wait for his own turn now, 7 of 7 exact.
- **Checks on the final build** (026d47b45; after it documents, scripts and lists alone): `ci-run clients` 52671993836 green (coverage of the pure crates 100 %), `ci-run engine` 52667273275 green on
  b61ac6022 (replays, bench, coverage, gates; nothing under `crates/` since). Drawn again and the same: the map's 346 sequences but `battle-garrison` (above), its 56 stills and every other
  family (the town, the hero, the meeting, the book, the market, the armies, the overview, the quest log). The battle screen's 270 sequences and situations: the same.
  The shell's recipes by groups: menus, information, scores, start, multiplayer and network as recorded; scenario 4 of 19, advanced 2 of 16, options 8 of 9 and end 5 of 30 not, the 19 in-play
  recipes named above. HD's group (its record from #1884, 30 December): three of seven recipes were not. Drawn with a build of `master` d2f132a87 too, which draws the record: L11's two
  changes, both meant (§9, "Play's view opens with its hero lifted"): the chosen hero, lifted, is drawn over the one beside him from the game's first day on (`hd-map` start and path, `hd-meeting`
  path), and the hint is shown again after a closed screen (`hd-windows` system, MCL-Q22 (b)). None of the three shots was the original's pixels before or is now (other causes, the client lane's
  T1); recorded anew, 7 of 7 as recorded.
  `cargo xtask verify --scope map-client --summary --with-original-data`: every step passes (the original data too) but `check-lane`, which a
  cross-lane change fails without its label; `check-lane --cross-lane` passes. The installation's tests of h3-map-client, which GitHub skips: 546 of 547 at the join
  with `master`'s third look; the one was out of date and is mended (L8b: 16 of 16 of its two files); those touched since were run by their builders.
  The window games of L4, L8b, L9b and L11 were played whole on the final binaries; those of L5b, L6 and L12 not again on them; R-join-1 and -3 have tests of the session alone.
- **Open after it, for the third pull request** (`map-client/e24-soak`): the soak on the final build found five faults that stop or falsify a game, older than this branch or in `master` too: a landing
  from a boat beside a guarding monster (the battle never shown), a turn's timer after its box (being read), the last human of a hot seat whose time runs out, a relic combined from parts with a
  picture of its own, the hero list's rows after a lost hero.
