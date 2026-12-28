# Map client lane — QUEUE

Pre-refined tasks of the map client lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**Next of M8:** T11, the others' turns shown at the start of one's own (below).

Epic: E24, the adventure map client. **M1** (stills of the map view, closed 2026-10-24), **M2**
(the map moving, closed 2026-10-28), **M3** (the adventure screen, closed 2026-10-31) and **M4**
(the engine's games shown, closed 2026-11-23 at T6, its review list accepted at M5 T0) are
archived with their review lists in `docs/epics/E24-archive.md`; their queue history in
`QUEUE-ARCHIVE.md`. **M5** (hot seat on the adventure map) was refined with the user at T0
(2026-11-24): its scope, decisions and exit in the epic's M5 section; M6 to M8 sketched in its
"Later". Every task's cut is confirmed with the user at its start. `MCL-STUB-5` (a computer
colour's turn ended at once) since T3a, `MCL-STUB-7` (a screen of M6 or M7 or a decision the view does not ask: its notice)
since T4c, `MCL-STUB-9` to `-11` (a battle no find tells, an answer's battle's boxes, the track's
kept place at a battle's return) since T6a. T1 was cut in three at its start
(T1a to T1c done 2026-11-24 and 25), T2 too (T2a to T2c done 2026-11-25), T3 in two (T3a done
2026-11-25, T3b 2026-11-26), T4 in three (T4a done 2026-11-26, T4b 2026-11-26 in two sessions, T4c 2026-11-27 kept whole,
in four parts), T5 kept whole (done 2026-11-28 in five parts), T6 in four by the user at its start
(2026-11-28: T6a, then T6b to T6d; the battle client's parts of T6c and T6d this lane's, in
`cross-lane` pull requests; T6e cut out of T6a at its end). T6a done 2026-11-28 in three parts,
T6b 2026-11-28 kept whole, T6c 2026-12-01 kept whole (six workers in turn; `MCL-STUB-12`, `-13`
since T6c), T6d 2026-12-01 kept whole (`CLT-STUB-4` lifted; PR #1277, merged), T6e (the guards'
fights) 2026-12-01 in three parts cut by the user at its start (`MCL-STUB-15` since T6e3). T7
cut in two by the user at its start (2026-12-01; the day limit day 8; the shell's move into its
own crate the client lane's, first: its inbox): T7a (the game headless by a script) done
2026-12-01 (`MCL-STUB-16` since T7a), T7b (the same game by hand in the window, kept whole by the
user; the game re-made with every dwelling's offer declined) done 2026-12-01 (`MCL-STUB-17`, `-18`
since T7b). T8 kept whole by the user (2026-12-01): its reviewers and fixes done 2026-12-02
(`MCL-STUB-19` to `-23` since T8); its checkpoint 2026-12-02 cut T9 into T9a to T9c; T9a (kept
whole by the user, a monster's word folded in) done 2026-12-02; T9b (kept whole in one pull request
by the user, done by six workers in turn) done 2026-12-03 (`MCL-STUB-25`, `-26` since T9b); T9c
cut in three by the user at its start (2026-12-03), the kit after all three; T9c1 to T9c3 done
2026-12-03 (`MCL-STUB-17` lifted at T9c3; the entry in `QUEUE-ARCHIVE.md`). The second hand test
(2026-12-03) cut by the user into T10a to T10d, M5 archived after them and a short third hand
test; T10b and T10d done 2026-12-03 in one pull request (`MCL-STUB-23` narrowed). The third hand
test (2026-12-04) cut by the user into T11a to T11d, a fourth hand test after them; the fourth
(2026-12-04) into T12, the fifth (2026-12-05) into T13. **M5 closed** 2026-12-05 at T8 (the epic's M5
and its review list in `E24-archive.md`; T8's entry in `QUEUE-ARCHIVE.md`). **M6 and M7 run beside
this lane** since 2026-12-04 (the user), on two sub-lanes (the epic's "The parallel plan"): M6 on
`map-client-sub1`, its tasks in `sub1/QUEUE.md`; **M7 closed** 2026-12-23 (its rest below); this queue keeps
M8 (M5's follow-ups done 2026-12-05; MCL-Q97 (b), the user's addition, done 2026-12-05). **M8** refined with the user
at T0 (2026-12-05): its scope, decisions, exit and task cut in the epic's M8 section. T1 cut in two by
the user at its start (2026-12-05): T1a (the inventory, design §8.2) done with T2a (the ADR draft,
accepted the same day) in one docs pull request; T1b (kept whole by the user) done 2026-12-06; T2b done 2026-12-07 (T2b1, T2b2, T2b3a, T2b3b1 2026-12-06, T2b3b2 and T2b3c 2026-12-07; its entry in `QUEUE-ARCHIVE.md`); T2c cut in three by the user at its start (2026-12-07): T2c1 done 2026-12-07 (its entry in `QUEUE-ARCHIVE.md`); T2c2 cut in two by the user at its start (2026-12-08): T2c2a done 2026-12-08, T2c2b (kept whole by the user) done 2026-12-08 (their entries in `QUEUE-ARCHIVE.md`); T2c3 cut in two by the user at its start (2026-12-08): T2c3a done 2026-12-08 (its entry in `QUEUE-ARCHIVE.md`), T2c3b (kept whole by the user) done 2026-12-08: **T2c done** (T2c's entry in `QUEUE-ARCHIVE.md`). T3 (the wire's gaps) cut in five by the user at its start (2026-12-08; design-m8 §8.11): T3a (the decision views, the session's `GameDecision`) done 2026-12-08; T3b (the map's texts and a guards' question's first stack, kept whole by the user) done 2026-12-08; T3c (a hero's facts, kept whole by the user, the session's `GameFacts`) done 2026-12-08; T3d (an own hero's army, kept whole by the user, the session's `GameArmies`) done 2026-12-09; T3e cut by the user at its start (2026-12-09): T3e1 (an own hero's details, the session's `GameDetails`; `Told::Ended` retired) done 2026-12-09, `SRV-STUB-10` deferred until a view needs it: **T3 done**; T4 (a headless client of a whole game) cut in three by the user at its start (2026-12-09; below): T4a done 2026-12-09, T4b and T4c (each kept whole by the user) done 2026-12-09: **T4 done** (its entry in `QUEUE-ARCHIVE.md`); T5 (the window's live play) cut in three by the user at its start (2026-12-09; below): T5a done 2026-12-09 (its entry in `QUEUE-ARCHIVE.md`), T5b cut in two by the user at its start (2026-12-10; below): T5b1 done 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`), the user's addition T5b3 (kept whole by the user at its start) done 2026-12-10 (its entry in `QUEUE-ARCHIVE.md`), T5b2 cut in three by the user at its start (2026-12-10; below): T5b2b and T5b2a done 2026-12-10 (their entries in `QUEUE-ARCHIVE.md`), T5b2c cut in four by the user at its start (2026-12-10; below): T5b2c1 and T5b2c2 (kept whole by the user) done 2026-12-10, T5b2c3 cut in three by the user at its start (2026-12-10; below): T5b2c3a done 2026-12-10, T5b2c3b and T5b2c3c (each kept whole by the user) done 2026-12-11: T5b2c3 done; T5b2c4 cut in two by the user at its start (2026-12-14): T5b2c4a done 2026-12-14, T5b2c4b (kept whole by the user) done 2026-12-14: T5b done (its entry in `QUEUE-ARCHIVE.md`); T5c cut in three by the user at its start (2026-12-14; below): T5c1 done 2026-12-14, T5c2 (kept whole by the user) done 2026-12-15, the agent's addition T5c's check done 2026-12-15, T5c3 (kept whole by the user) done 2026-12-15: **T5 done** (its entry in `QUEUE-ARCHIVE.md`); T6 (battles over the wire) cut in three by the user at its start (2026-12-15; below): T6a done 2026-12-15, T6b cut in three by the user at its start (2026-12-15; below): T6b1 done 2026-12-15, T6b2 done 2026-12-15, T6b3 done 2026-12-16: **T6b done**; T6c (kept whole by the user) done 2026-12-17: **T6 done** (its entry in `QUEUE-ARCHIVE.md`). Its inbox stays the lane's one inbox: an entry for M6's screens
is that sub-lane's to take.

### E24 M8 T10 — the review list's known differences made the original's (**done** 2026-12-23)

Its 19 items built the night of 2026-12-22 (the entry in `QUEUE-ARCHIVE.md`; design-m8 §8.55 to §8.60, the log's
"M8 T10" entries), and the user's answers of 2026-12-23 after it (the task bar's flash, no shield in a server's game, an
ally's town screen from afar). Left of it, each a stub: a town's own window open as a view opens (`MCL-STUB-93`), the
attacker's time under the 417 box and the result window (`-90`), a battle's spell book's page turns (`-96`, the client
lane), what an ally's town serves (`-85`, MCL-Q180) and its garrison hero (`-86`, after M7's T9). Never compared: the audit's
table (d) for M8; the kit `m8-net` settles most.

### E24 M8 T11 — the others' turns shown at the start of one's own (**done** 2026-12-24)

The user's design (MCL-Q336), built the night of 2026-12-23 (its entry in `QUEUE-ARCHIVE.md`; design-m8 §8.64). Questions:
MCL-Q179, MCL-Q193.

### E24 M8 T9 — the closure (left: the user's part)

T7 and T8 are done (2026-12-22; their entries in `QUEUE-ARCHIVE.md`), and of T9 the review by seven
reviewers and its fixes (design-m8 §8.51). Left, in this order:

- **The user reads M8's review list** (the epic's "Review lists": 44 items, ten marked) and answers the
  questions it names; what changes is cut with the user.
- **The hand tests** on the user's PC: the kit `m8a` (two windows on a local server from the main
  menu, the milestone's exit) **played to its end 2026-12-22** (the log), a second look at its fixes left; and `m8-net` (two originals: 31 shots, against which T7c's to T7e's
  screens are then compared).
- **R4-4** (what is open as the viewer's own time runs out) with the sub-lane sub1's `f8b1e8bba` (the
  inbox); its look in the hand test after that merge.
- **M8 archived** (`E24-archive.md`) with its review list, the README's E24 row (a `shared/` pull request).

### E24 M7's rest (M7 closed 2026-12-23; no session's yet)

What the town screen's milestone left, each small; the stubs go with the epic's "The last task" unless one is
wanted before.

- **`MCL-STUB-212`:** the arrows of a hero a Castle Gate sent stay on the map in the original, in one case
  (design-m7 §7.98). The map's loop: arrows that are no path of the hero's.
- **`MCL-STUB-216`:** a town taken later stands last in the original's town list (§7.92). Waits for the town
  lane's fact (its inbox, 2026-12-23).
- **`MCL-STUB-219`:** a hot seat's ally's hero in a town an event builds in: his box at the turn's start (§7.95).
- **`MCL-STUB-220`:** an ally's quests from its garrison hero's screen (MCL-Q331 (b)): with the quest log, the
  first inbox entry below.
- **For the user, when he has a minute:** six entries of M7's review list were never read with him singly; they
  stand as built until he says so (`docs/epics/E24-archive.md`, "M7's closure additions").

## Inbox

- 2026-12-28 (the client lane's inbox sweep, `cross-lane`; **a change in behaviour in the common `h3-ui`, for your
  review; nothing to do**): the scroll bars take their profile (`Scrollbar::new(look, bugs)`, and with it the split,
  hire and town list dialogs' `new` and your `split::open`, `town_play::gate::Gate::lay`): in the client's a drag
  back to the value the bar had before Max, a typed count or a key is told to its dialog; the original tells no one
  (CLT-Q198 (c), the user). The replays keep the original's.
- 2026-12-28 (the client lane's inbox sweep, `client/inbox-2026-12-28-battle`; **changed in your paths, for your
  review; nothing to do**): (1) `dialogs.rs`' `Sounds` and its two readers (`switch`, `from_file`) are the battle
  client's now (`h3_battle_client::switches`, `dialogs::Sounds` a re-export), so that `h3-view window` reads
  `[sound] wait_for_sounds` too. (2) `battles.rs` hands `waits` to the battle by `Setup::wait_for_sounds` (the empty
  lengths given to the ground there are gone): with it off the start sound no longer holds the battle's clock and
  music. (3) For your planning: a human's side in a game's battle is not asked the retreat question at its automatic
  Ballista's turn (`CLT-STUB-19`); a battle fought in the client is.
- 2026-12-28 (the client lane, the inbox sweep, `client/inbox-2026-12-28-book`, `cross-lane`; **changed in your
  crates, for your review; nothing to do but the last point**): your `MCL-STUB-96` and `MCL-STUB-108` are lifted,
  `MCL-STUB-125` for the battles shown. `page_turn` moved to `h3-view` (`h3_map_view::page_turn` still names it); a
  book's hero is its **type** in `h3_map_view::book::facts`, as the battle's, so one memory serves both
  (`battles::Battles::book`); `gain_play::Spoils` asks what a beaten hero's artifacts complete over the battle, its
  yes played after the return (`Session::spoils`). E17 M6 T5e, the captured artifacts' message, is built too. **Yours:**
  a hidden battle (Quick Combat) shows neither that question (`MCL-STUB-125`) nor Eagle Eye's and the captured
  artifacts' boxes after its window (`CLT-STUB-22`): the timeline's `Hidden` takes one window alone.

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
- 2026-12-23 (`map-client-sub1`, E24 M6's hand kit `m6b`, `map-client/e24-waiting-view-fix`; **M8's code, mended here;
  one open question of yours**): another player's walker stayed lifted after its walk in a server's view, so it was drawn
  over the viewer's own hero chosen in the list and vanished at a click on the minimap. It goes back on its tile at its
  walk's end and at each move of the view (`Loop::rested`, `Loop::put_back`; design-m8 §8.24). Mended here because the kit
  shows it. **The two meet in `timeline.rs`** with `map-client/e24-m8-look2-walk` (a walk's points and fog step by step):
  few lines, each at a place that branch leaves alone (tried with `git merge-tree`: no conflict more by them); the one to
  look at by hand is `Loop::ai_on`'s two calls of `rested`. **MCL-Q336** is new and answered the same day: the task "E24
  M8 T11" above.
- 2026-12-23 (`map-client-sub2`, E24 M7, `map-client/e24-m7-answers`; **for the task that builds the quest log**
  (`MCL-STUB-103`, no milestone's yet)): the user's answer MCL-Q331 (b): the Quest Log of an ally's garrison
  hero's screen opens the **ally's** quests (`quest_log_open` 0x52E430 with the hero's owner, 0x4DD5BB), told by a
  query while a hero of the player's visits that town, as TWN-VEW-009 tells the hero (`cross-lane`;
  `docs/06-security.md`'s "Not shared" amended with it). It lifts `MCL-STUB-220` with `MCL-STUB-103`.

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9`; **for M8, nothing to do**): **MCL-Q185** is
  answered (a) by the user: the menus' music plays on in the network lobby, as built. Do not ask it again; take it
  off the HANDOFF's open questions when you next edit them.
- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`; **for M8's T10: a known difference to build, and
  texts of yours to correct**; read, not recorded): **a network game's transfer has two windows, and design-m8 §8.40,
  §8.48 and §8.52 and `MCL-STUB-54` have them swapped.** The caller chooses (`network_game_send` 0x4CAFD0's third argument,
  tested at 0x4CB398; `network_game_receive` 0x4CBD40's fourth, at 0x4CBEA6):
  - *kind 0, at a game's start* (`new_game_start` 0x58C81A to 0x58C825), a load (`scenario_load_begin` 0x58C540) and a
    guest's join (`network_game_join` 0x589B64): **a dialog in the middle of the loading screen**, at (320, 220), its
    frame 192 x 192 (`network_text_dialog_build` 0x490820 with 160 x 160 from 0x557790, rounded up to 64 by
    `dialog_frame_build` 0x48FF00), the `ProgressBar` clip (63, 160 x 160) in it at (335, 235), its frame the share x 20,
    and over the clip GENRLTXT 99 (sending) or 100 (receiving) and the percentage on a second line (`medium_font`,
    colour 1, centred; `progress_step` 0x5574B0). **Ours shows none: missing.**
  - *kind 1, at the turns' changes* (`next_player_turn` 0x4C7654, `next_player_turn_network` 0x4F4E32, `network_message`
    0x405EA6): the clip in a window of its size in the corner at (622, 403), over the adventure screen.
  So the user's call stands and is the original's: the corner window belongs to the adventure screen, none of it over
  the loading screen. The drawing taken out (7331645297) has the clip and the texts; its place and frame are wrong. The
  kit `m8-net`'s shots `net-17` to `net-19` would show the dialog. `map.toml` is corrected.

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`, docs only; **for M8, before the user is asked to
  run the kit `m8-net`**): try its 31 shots with an agent first. Wine 9.0 opens no DirectPlay session (design-m8 §8.40),
  but Ubuntu's own archive, which the sandbox reaches, holds `wine32` 10.0, 11.0 and 12.0~rc2
  (`https://archive.ubuntu.com/ubuntu/pool/universe/w/wine/`), and since 9.21 Wine's `dplayx` and `dpwsockx` create
  players, send and receive (its release notes). Not tried: its packages may want a newer C library than 24.04's, so
  unpack it into a folder of its own (a small root of that release if it must be), with a prefix of its own, never over
  the installed Wine 9.0, on which every recording rests. Two copies of the game, 127.0.0.1, as the kit does. What it
  cannot show stays the kit's.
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
- 2026-12-22 (the ai lane, E31 T7d6's fix; **nothing changed in your paths; one question, yours to
  decide with the server and client lanes**): a *fought* battle at a jump's exit its player had not
  in sight: `BattleStarted` names the defending hero before any view or event has shown it, until
  the command ends and the view shows it (on `master` too; found by reading, not met in a test). The
  quick battle tells `HeroSighted` first in the same case (E31 T7d6's fix: `BattleStart::newly`,
  `AdventureState::tell_seen`; ADV-FOG-004). The same line before a fought battle's start would
  change the events of human games, so nothing was changed. A client that names or draws the enemy
  hero at the battle's start from its own view would not find it until then. If you want it, the
  adventure lane builds it (the event's owner).

- 2026-12-22 (`map-client-sub1`, E24 M6 T8, the user's answer to MCL-Q200; **for the adventure screen's
  monster popup with Visions**, `GameQuery::Monster`, protocol v144): once Visions tells the number, one
  creature is named in the singular; without it the size word and the plural, for one too. The names:
  `h3_map_view::creature` (`singular`, `plural`); the hint's and the questions' size words stay as they
  are (pinned: `hover/tests.rs`, `asks/tests.rs`).
- 2026-12-22 (E22's session, from `master`'s red client check at 89ef0a8b8; **a rare stall of a test, for you**):
  `two_seats_set_a_game_up_by_flags_and_play_it_a_drop_re_joined` ends with "nothing from the server in 60s" in 6 of
  136 runs, twelve at once on four cores (2.5 s alone). Read from the report of one: `headless.rs`' `hosts` sends
  `give_colours` from a view without the guest, who has joined on the server meanwhile; `h3_protocol::setup`'s
  `colours` takes the outdated list whole, the guest's slot has no colour, and the host waits for `begin_when` coloured
  slots for ever. Not of #1788. Proposed: `hosts` gives a held slot without a colour a free one. The window's flags
  send the same request (`network/setup.rs`), so a host who presses one as a guest comes may take their colour too, but
  sees it and can give it back (by reading, not tried). The red check itself was another race, a test's that counted on
  a slow answer, fixed by 6cad3bea8.
- 2026-12-22 (E22's try of the two packages against each other, `e22-join`; **two gaps a player meets, for you, after
  M8**; the release's `README.txt` explains both meanwhile): (1) **a Host the server refuses says nothing**:
  `Told::NotHosted` ends the dialog without a box (the original's), and only the console has the reason. Met at once
  with the server as it comes: two games left unfinished from one address and the third is `TooManyGames`, for up to
  three days; also `NotLoggedIn` and a server without `[[host_rules]]`. Proposed: a box in the client's words, as
  Join's refusal has. (2) **The menu has no way back into a game begun**: `network::rows` lists it closed whether or not
  `seats.toml` holds a seat of it, while the paused words say "join it again to go on". Only `shell --window --online`
  does. Proposed: such a row open to its seat's holder, Join taking the seat by the kept token.

- 2026-12-22 (`map-client-sub1`, E24 M6 T8, `map-client/e24-m6-closure`; **for this lane, M8 T9**): the
  review's **R4-4 is closed** by M6's closure (what is open as the viewer's own time runs out:
  `dialogs::Attended`, design-m6 §6.50, §6.56; played, `turn-ends.window.txt`): your HANDOFF can drop it.
- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **yours to draw, when you want it**; for `map-client-sub2`, whose
  creature dialog it is): Gelu's and Dracon's Upgrade button away from a town. The engine's command is
  `Manage::Upgrade { hero, slot, target }` (protocol v156, GAM-MAN-004), refused `NoUpgrade` or
  `CannotPay`; the offer is `h3_heroes::upgrade_specialty(details, core)` with its
  `upgrade_target(core, creature)`, the price `h3_towns::upgrade_price`, the button disabled when
  the treasury is short, the question and its pictures the town's (`creature::Upgrade`). The
  original offers it over a stack of the screen's hero in the hero screen (0x4DDA3F, a garrison
  hero's too), of each own hero in the meeting (0x5AF459), of the row's hero on the Kingdom
  Overview's heroes page (0x51F02A) and of the hero's row in the army dialog and the garrison's
  exchange (0x5D4D21); never over the group's, the garrison's or an ally's (the engine refuses
  `AllyHero`), nor on a right click (survey `E09-hero-buildings.md` §8.5). `creature::upgrade`
  returns `None` there today, so nothing drawn changes until then.

- 2026-12-22 (the adventure lane, E12 T44, `adventure/e12-t44`, `cross-lane` with the user's
  consent, E12 decisions 88 and 89; **changed in your paths, for your review; nothing to do**):
  a map garrison's exchange without the garrison's object index (protocol v155):
  `creature::Whose::MapGarrison` a unit, `army::Garrison` its bar's owner alone, `At::slot` gives
  `ArmyRef::MapGarrison {}`, `army_of` the open `Decision::Exchange`'s army. Nothing drawn changes.

- 2026-12-22 (the adventure lane, E12 T39, `cross-lane` with the user's consent (E12 decision 89);
  **changed in your crate, for your review; nothing to draw**): protocol v153's
  `AdventureCommand::FlyTo` (ADV-MOV-016), which the computer's flyers use where they fly on:
  `h3-map-view`'s `engine::played` reads an echoed one as a walk up to its stop (two match arms). The
  route's click stays `MoveHero` or `Walk`: `FlyTo` gives a player nothing they do not.

- 2026-12-21 (the client lane, E28 and E32 refined, CLT-Q188, CLT-Q189; **the first point built
  2026-12-22 with E22 M4, `cross-lane`, in your crates: for your review**, the rest informational
  until their tasks run): (1) E28 M1 T1: `settings.toml`, `keys.toml`, the saves, `accounts.txt` and
  `pins.txt` are in a folder of the player's (a file in the working directory still wins; how:
  `clients/README.md`, "The player's program, its folders and its package"). Your `files.rs`, `play.rs`,
  `window.rs`, `connect.rs`, `battles.rs`, `tavern.rs` and `h3-map-view`'s usage text ask
  `h3_battle_client`'s `folder`, `install` and `assets` for places, `files::check_data` is new, archives are
  found whatever their names' case: what you add does the same, and whatever starts a client in a test
  sets `H3_PLAYER_DIR`. **Since its review every write goes through `h3_battle_client::writes`** (21 files of
  `h3-map-client`, a line or two each: `fs::write` to `writes::write`), which refuses one into an installation;
  clippy bans any other (`clients/clippy.toml`). Your T7c to T8b gave the packaged client its server (SRV-Q47); the
  release's texts say so since 2026-12-22. E28 M1 T5 hooks Online into `h3-view`'s `multiplayer.rs`, after your T7c. Later, E28
  M4: a whole game's seat re-taken by account. (2) E32 M1 T1 moves `Graphics` from
  `h3-map-client/src/dialogs.rs` to `h3-ui` (`cross-lane`, no change in behaviour). Yours once E24
  closes: E32 M2 (the map's shadows, the unexplored edge); M3 (the 24-bit frame) is both lanes'.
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
- 2026-12-16 (the adventure lane, E12 T33, `adventure/e12-t33`; **for you to use when you
  choose; no protocol change**): Disguise on the hero quick view (ADV-INF-008). Another player's
  disguised hero's `HeroInfo::quick` now carries its stacks disguised (every stack the army's most
  valuable type, at Expert the owner's faction's best; from Advanced each count 0, at level 1 the
  first word), to every other team and, under `ADV-QUIRK-83` (on in `faithful`), to the owner's
  allies, whose army by slot is then withheld (`slots: false`) except while their open meeting
  holds the hero (the view true then). Told by `HeroGlanced` as before (the cast, a recast, the
  new day's clear). **A-72, `ADV-QUIRK-85`** (harmless, not reproduced): the original shows the
  owner its own disguised hero's popup disguised too; the engine builds no quick view for the
  owner. A faithful client may draw it with `h3_game::shown_stacks((core, part), (army,
  disguise, faction), level)` from the own hero's army, its `DaySpells::disguise` (v142) and the
  owner's faction (TWN-SET-001's resolved choice; read only at Expert, none for a player without
  one), at the level the original's popup uses for the owner (2).

- 2026-12-16 (the adventure lane, E12 T32, `adventure/e12-t32`, `cross-lane` with the user's
  consent; **changed in your crates (four reads), and for you to use when you choose**): the hero
  quick view, **protocol v146** (ADV-INF-007): another player's hero's right-click popup has its
  view in `HeroInfo::quick` (`wire::game::HeroQuickView`: `level` 0 nothing (the fringe:
  `tile_click_path` 0x40A6A8 sends an unexplored tile to `object_popup_text`), 1 the stacks packed
  with their words, 2 the counts too and `QuickFacts` (primary skills, spell points, morale and luck
  unclamped: the display's clamp yours); `army` the team's by slot), kept by `HeroGlanced` and its
  `HeroStackGlanced` stacks. `HeroInfo::army` is gone: an ally's army is `quick.army`; your four
  reads moved (`h3-map-client`'s `army.rs`, `h3-map-view`'s `hero.rs`, `creature.rs`,
  `town/played.rs`, and `tests/town_played.rs`). Disguise's stacks come with E12 T33.

- 2026-12-16 (the adventure lane, E12 T31, `adventure/e12-t31`; **for you to use when you choose**):
  Visions' monster popup has its engine and wire: **protocol v144**'s `GameQuery::Monster { hero,
  at }` → `GameAnswer::Monster { glance: Option<MonsterGlance> }` (`count`, `answer`: `Fight`,
  `Flee`, `Join`, `JoinForGold { price }`; `h3_game::monster_glance`, ADV-INF-006; E12 design
  §44). The original's `monster_popup` 0x417150 asks it for the screen player's **selected** hero
  only (the state keeps none: the client names it); `None` means the ordinary popup (the creature
  and its count's word, ADV-FOG-006). Batch MOB-1's row 5 recorded the window's lines (GENRLTXT
  245 whole with the fee, then the count and name: `experiments/results/E12-batch-MOB-1e.md`).
  On Easy in `faithful` the answer leaves out the visit's Diplomacy raise (`ADV-QUIRK-82`).

- 2026-12-15 (the adventure lane, E12 T30; **a flaky test, for you to look at**): `master`'s
  Clients run on 96bbdbe (#1700's merge, no client change) failed in `clients/scripts/check.sh` at
  `h3-map-client`'s `play::tests::a_server_s_turn_run_out_in_its_battle_has_the_server_play_it_out`
  (`play.rs:3002`, `assertion failed: !viewed.returned(62_000).unwrap()`); the next run, on 2dc8704,
  passed. A timing race in the test, it seems (job 152954174531's log).

- 2026-12-15 (the adventure lane, E12 T28b, `adventure/e12-t28b`, `cross-lane` server; **for
  you to act on when you show it**): Visions and Disguise are cast on the map since this change
  (`GameEvent::SpellCast` as every cast; ADV-INF-004): the original shows **GENRLTXT 66** to a
  human at either cast (`adventure_spell` 0x41C490, Visions' case 0x41C551, Disguise's likewise;
  E12's increment 3 design note §42). Protocol v142: the own hero view's `DaySpells` holds the two
  levels (`visions`, `disguise`, the mastery 0 to 3, none when off), told after the command as
  `DaySpellsChanged`. View Earth and View Air stay refused until E12 T34 (`ADV-STUB-19`). **For
  the sub-lane map-client-sub2 (E24 M7 T7b) and this lane:** the adventure state hash v36 moved
  both pinned games' final hashes (`script/tests.rs`, re-pinned from the scripts' replays, counts
  unchanged): the town game's `0x4cca_9feb_9f31_1c8d` (was `0xdbe3_1e59_4afb_c0f8`; 100 commands,
  day 8; T7b's window replay must equal it) and Judgement Day's `0xc41d_50f5_3810_521c` (was
  `0x8a9a_1108_015e_e5e0`; 128 commands, day 8; runs only with the installation, so CI never saw
  it). The window files are to be run again; `town-game.txt`'s and `judgement-day.window.txt`'s
  header comments and sub2's HANDOFF and QUEUE still name the old values. **The town game's part
  done** (map-client-sub2, E24 M7 T7b, 2026-12-15: the window file run again on v36, its replay
  the script's byte for byte; its headers, sub2's HANDOFF and QUEUE name the new hash).
  **The casts' part done** (map-client-sub1, E24 M6 T5f1, 2026-12-15: taken into sub1's
  inbox; Visions' 66 shown in play, **Disguise shows no box** (the reading and `cast-disguise`
  agree; the adventure lane told), View Earth and View Air a notice under `MCL-STUB-109`;
  design-m6 §6.29).
- 2026-12-14 (the adventure lane, E12 T25, `adventure/e12-t25`; **for information, nothing on the
  wire**): the Cover of Darkness's visit is built (ADV-INF-003): every visit tells its visitor's
  owner `MessageRead` with the Cover's type (the original's ADVEVENT 31), and the move then hides
  the disk (the base pack's radius 20) from every other team, so `TilesHidden` comes inside a move
  now, to each team that lost tiles (never the visitor's), and the lost sight arrives with the
  server's reveal as after a Necropolis's new day (`GameReveal::lost`). No map holds a Cover before
  E12 T27 (map import v40).

- 2026-12-14 (`map-client-sub2`, E24 M7 T6c4, `map-client/e24-m7-t6c4`; **for information**): your
  `MCL-STUB-8` is narrowed to the game's first day (the user's consent at T6c4's start): play lays
  a later day's start's timed and town events' boxes out from the record's events
  (`Painter::played_starts`, `engine::Played::fired`; design-m7 §7.49), over a hot seat's cover
  too; the first day waits on the engine lanes (MCL-Q311 (a)). `judgement-day.window.txt` closes
  the map's timed events' boxes (Blue's day 1 by the Enter that was spare there, Red's and Blue's
  day 8 by an Enter each; its replay the script's); `h3play.py run` takes `--humans`.

- 2026-12-14 (the adventure lane, E12 T24b, `adventure/e12-t24b`; **for information, to act on
  once E12 T27 types the classes**): the Eye of the Magi's and the Hut of the Magi's visits
  (ADV-INF-001, -002; E12's increment 3 design note §37, §38). An Eye's visit tells its visitor's
  owner `MessageRead` with the Eye's type (the original shows ADVEVENT 48); a Hut's tells one
  `TilesRevealed` of the Hut's type with the count of new tiles (ADVEVENT 61, even at 0). **The
  Hut's tour** (E12 decision 60, no event per Eye): after the reveal every Eye is explored for the
  visitor's team (each Eye's tile lies in its own disk), so the client finds the Eyes of its view
  and tours them in the original's loop order, level, then column, then row (`visit_object`
  0x4A84F0's case 29, 0x4A923A): each centred, the minimap, a 2 000 ms wait; the view restored
  after. No map holds either before E12 T27 (map import v40); the Cover of Darkness (ADVEVENT 31)
  comes with E12 T25.

- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`; **for information**): map import
  **v39** types the Seer's Hut (class 83, subclasses 0 to 2) and the Quest Guard (215) on every
  map: their visits, questions, log and views (E12 T15 to T17's, protocol v134 to v136) now meet
  the shipped maps' 265 huts and 114 guards. `fixtures/maps/e12-quests-36.h3m` and its three
  goldens show each (`quests-hut-s1`, `-monster-s1`, `-guard-s1`). **Changed in your crate, for
  your review** (`cross-lane`, the user's consent): `h3-map-view`'s `tests/engine.rs`
  (`the_hover_s_facts_of_what_the_player_learnt`) now asserts the Seer's Hut is in the view (it
  pinned it absent); no other of your tests moved here (the SDL crates' tests ran on CI only).

- 2026-12-10 (`map-client-sub2`, E24 M7 T6c1 and T6c2, `map-client/e24-m7-t6c1`; **for your
  `MCL-Q86` and `paint::event_told`; nothing changed in your paths**): `apply_timed_event`
  0x4CD710, the map's timed events' and the town events' one box, read whole (design-m7 §7.45):
  the player's amount set to 0 when below (MCL-Q86's floor is there), the picture the change made
  (a loss at most what was held, none when nothing was held), and a box **always**, an event with
  neither text nor resources an empty one (no text, no picture, (272, 236, 256, 128)). Recorded by
  T6c2 for a town event (`seat-town-event`: wood −30 shown −26; `seat-town-many`: the empty
  boxes): MCL-Q86 (b) is the original's, and `event_told`'s *provisional* "none" is not.

- 2026-12-10 (the town lane, E09 T86, docs only; **your questions decided, the sub-lane
  `map-client-sub2`'s too; built at T87, T88 and T90**): at `TWN-Q52` (E09 decisions 321, 327, 328;
  design note `E09-design.md` §162, §168). **MCL-Q67** (a): the engine draws an unnamed town's name
  at the game's start from the packs' harvested lists; `Town.name` becomes a `String`, `Town.listed`
  the list's place (your catalogue's `town-name` row), protocol +1 at T88; `picks::town_name` and
  the picks' town seed retire; MCL-Q302 stays yours. **For sub2:** MCL-Q300 and MCL-Q303 by a query,
  `GameQuery::TownScreen { town }` (the ship on the boat spot, the growth's map parts; asked at each
  load of the town screen and after each command sent from it; T90); MCL-Q304 (c),
  `TownCommand::Switch { town }` (T90); MCL-Q308 (b), the engine closes a town's hire after any
  purchase (T87). Your readers change in those pull requests (`cross-lane`); the stand-ins
  (`stub: MCL-Q303`, the client's `Close` after a town's purchase) retire then. E18's tree (T91e)
  moves the view's town lists to lines and steps, SoD's bytes equal.
- 2026-12-10 (the town lane, E09 T85, docs only; **for your planning, nothing to do**): E09's
  increment 9 (its last; decisions 315 to 317) takes MCL-Q67 (the town's name at the new game),
  MCL-Q300 (the boat spot's ship), MCL-Q303 (the growth's map parts) and MCL-Q304 (a switch's
  learning without a visit). T86 (one survey and design, one checkpoint) comes first; each build
  tells this inbox when your stand-in can go.

- 2026-12-09 (the adventure lane, E12 T15a, `adventure/e12-t15a`; **for you, E12 decision 28, your
  note of 2026-12-08**): a quest's texts now have their events (protocol v134):
  `AdventureEvent::QuestShown { hero, object_type, anchor, shown }` (`QuestText`: `Empty`, the hut's
  empty message, one of three by the client's draw; `Proposal`, the map's first text; `Progress`,
  its next text; `Expired`, a Quest Guard's, from E12 T15b) and `QuestCompleted { hero,
  object_type, anchor }` (the completion text), each by type and anchor as `MessageRead`, to the
  visitor's owner alone; no `text` field yet: the session's texts (`h3_protocol::session::game::
  texts`, a `TextKind` of their own; `E24-design-m8.md` §8.12) are yours. The question is
  `OfferKind::Quest { reward, price }` (the Seer's reward record, a resources mission's amounts the
  price); a default text composed from the mission and the reward (`sub_573F10`, not read) needs the
  quest's facts, which reach a client by the quest log (E12 T17, `GameObservation`) in the
  observation after the visit that tells the proposal. RoE's text variant and the Seer's name
  (one of 48) are the client's draws (E12's increment 2 design note §25).

- 2026-12-09 (the adventure lane, E12 T12, `adventure/e12-t12`, docs only; **for your planning, the
  answer to your E24 M8 T3b note**): E12 increment 2 names the quests' texts and facts
  (`docs/epics/E12-design.md` §25, §29; built by T15 and T17, `cross-lane` in `h3-protocol`, E12
  decision 50). Events to the visitor's owner alone: `QuestShown { hero, object_type, anchor, shown,
  quest }` (`shown`: `Empty`, `Proposal`, `Progress`, `Expired`; `quest`: the mission, the deadline, a
  hut's reward, so a client without the map's file can compose the original's default text) and
  `QuestCompleted`; the question `OfferKind::Quest { reward }`; the quest log in each player's
  observation (the held quests its player visited, with their facts). Yours (decision 28): the
  session's `TextKind`s for a quest's proposal, progress and completion texts and a guard's expired
  text with these events and the question; the hut's empty message (one of three) and RoE's text
  variant are client draws; the Seer's name (one of 48) the client's; the default texts
  (`sub_573F10`), the log's items and the right-click hints are not read yet. Nothing to build
  before T15 merges.

- 2026-12-08 (the town lane, E09 T82a, `town/e09-t82`, `cross-lane` with the user's consent, E09
  decision 307; **for your planning: the dig to issue and draw**): protocol v127 (the next at merge)
  carries `AdventureCommand::Dig { hero }` (the original's dig key and the Adventure Options'
  button for the selected hero) with its refusals `NotFullDay` (GENRLTXT 57), `BackpackFull` (248),
  `Water` (61), `NotDiggable` (98), and `AdventureEvent::Dug { hero, hole, at, found }`: a Hole of
  the type `hole` lies on `at` from then on (the fold adds it, drawn on its one tile, and the tile's
  `hole`); the original draws it with the template by the tile's terrain (`AVLholg0` on grass,
  survey `E09-travel-grail.md` §7, §13.1). `found` (to the hero's team alone) picks the message:
  59 with the Grail's name and description, else 60; the Grail itself comes as the hero's
  `HeroChanged` (`AddArtifact`) after it.

- 2026-12-08 (the town lane, E09 T81b2, `town/e09-t81`, `cross-lane` with the user's consent,
  E09 decision 306; **two items: the puzzle map to draw, and a fidelity gap of your session's
  pictures the user wants closed**): (1) `GameQuery::Puzzle` answers the puzzle map whole for a
  client to draw (protocol v125): `Puzzle` (the count v of n, the faction's handle for its pieces'
  pictures, the uncovered pieces as bits, the view's tiles by place as codes) and
  `Puzzle::pictures` (`PuzzlePictures`: the tiles in sight's terrain pictures, the decoration the
  original draws there, classes 114 to 161 but 124 and 139 to 146, not flat, each `[column, row,
  template]` by its anchor's place in the view, past the view's edge for one reaching in). Never the
  view's place on the map nor the Grail's tile (decision 284): draw the pieces over the view as
  the original does (`puzzle_map_show` 0x41A7F0). (2) **The user (2026-12-08): the tiles an object
  counts as seen on must be made exact as the original**, here and in the regular map's view: the
  session tells scenery once a tile of its masks or its anchor is `Seen` (`Painter::scenery`,
  E24 M8 T2b2), but the original places an object on every tile of its picture's width × height
  (the `.msk`'s, placement 0x505B20, `E24-design.md` §2.1) and draws a body only in the colour
  mask's cells, a shadow only in the shadow mask's (§2.2). The map's file holds no `.msk`: the
  host would give the session each template's size and two masks. Yours to plan (a stub of yours
  for the regular view; `TWN-STUB-26` marks the puzzle's, to lift with it).

- 2026-12-08 (the adventure lane, E12 T9b, `adventure/e12-t9b`, `cross-lane`; **for your
  planning, nothing blocks**): protocol **v124**: `wire::game::SystemCommand::TakeOver { player }`
  (GAM-END-009: the host makes a computer's colour human, the hand-over's reverse, for a loaded
  game's seat taken by a person; E24 M5's play of a load with its saved flags can use it once the
  server lane wires it), `GameReject::Human` and `GameEvent::PlayerTakenOver` (public, folded into
  `Player::human`; the original has no chat line for it). Adventure replay format **v38**
  (`system for <player> take-over`).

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

- 2026-12-08 (the adventure lane, E12 T8c, `adventure/e12-t8c`; **for your planning, nothing
  blocks**): the Sanctuary is typed (map import v36; ADV-OBJ-010, -011): class 80 imports as
  `base:sanctuary` (the kind `Sanctuary`), entered, not from above; every visit and revisit tells
  its visitor's owner `MessageRead { hero, object_type, anchor }` (the text ADVEVENT 114, yours by
  the type). Another owner's hero standing on its entrance is never met: the cursor over it is a
  walker's blocked tile (`Blocked`) and a flyer's pass, never a stop (`NoStop`). A hero on a
  Sanctuary lists `Revisit`. A writer-made map with one: `fixtures/maps/e12-sanctuaries-36.h3m`
  and its replays `sanctuaries-visit-s1`, `sanctuaries-flight-s1`.

- 2026-12-07 (the adventure lane, E12 T7, `adventure/e12-t7`; **for your planning, nothing
  blocks**): the Sign is typed (map import v35; ADV-OBJ-009): class 91 imports as `base:sign`
  (the kind `Message` with `leaves` false), entered, not from above; every visit and revisit tells
  its visitor's owner `MessageRead { hero, object_type, anchor }`, as the Ocean Bottle's but the
  Sign stays. The text is yours by type and anchor (the map's `Body::Sign`; a Sign without one the
  original's default `sign_default_texts[x mod 25]`, 0x696C74, x the entrance's column). A hero on
  a Sign now lists `Revisit`. The Sanctuary follows with T8.

- 2026-12-07 (the adventure lane, E12 T5, `adventure/e12-t5`; **for your planning, nothing
  blocks**): (1) E24 M5's load with names (the client lane's CLT-Q160 (a), CLT-Q170 (a)) gets
  `SystemCommand::TakeOver { player }` beside `HandOver` (E12 decision 37, T9b; GAM-END-009, the
  next protocol version). (2) E12 increment 1 (`docs/epics/E12-design.md`): the Sign (91, T7) and
  the Sanctuary (80, T8) become typed, entered objects whose visits tell the visitor's owner
  `MessageRead` (the Sign's text the map's, a Sign without one the original's default by its
  column, `sign_default_texts[x mod 25]` 0x696C74; the Sanctuary's ADVEVENT 114). Another owner's
  hero on a Sanctuary's entrance is no destination: the route query gives no route, and the
  original shows the plain arrow there (`adventure_mouse_move` 0x40E360), no message. You are told
  as each merges.

- 2026-12-06 (the town lane, E09 T77b, `town/e09-t77b`, `cross-lane`; **for your review,
  nothing to do**): your E24 M8 T2b1 note acted on: `import::in_static_layer` names class 36 (the
  Grail object goes into `MapSetup::grail`, `GrailSetup`, not into the static objects; one
  without the Grail's body is refused), class 57 is typed `base:obelisk`; map import v34.

- 2026-12-06 (the adventure lane, E12 T2, `adventure/e12-t2`, docs only; **an answer, and the
  engine facts yours to build**): (1) **MCL-Q203 answered (a)** (E12 decision 26): the engine
  keeps selling a War Machine Factory's machine to a hero with 64 artifacts in its backpack, a
  ledger row in E12 T4; please move the question to your answered file (moved by
  `map-client-sub1` at E24 M6 T3b2a). (2) **The engine facts
  you asked of the adventure lane** (E12 decision 28, the user): your lane builds each
  `cross-lane` in the adventure crates when its milestone needs it, after its question's answer
  (as M5 T11b built MCL-Q53 and M6 T3a Q61, Q65, Q66), each pull request for the adventure lane's
  review. The notes, verbatim, are in `docs/lanes/adventure/QUEUE-ARCHIVE.md`, "Inbox notes placed
  by E12 T2"; the ids (most answered since, 2026-12-22: `QUESTIONS-ANSWERED.md`): then open MCL-Q36 ("can move"), -Q37, -Q40 to -Q44, -Q46, -Q48, -Q58, -Q59,
  -Q63, -Q69, -Q84, -Q85 and MCL-Q62 beyond E12's objects; answered (a) but unbuilt MCL-Q54
  (Pandora's record) and -Q55 (a mine's production); the server's fold `SRV-STUB-4` to `-11`. E12
  builds its own objects' facts: the Sanctuary's refusal and the Sign's text (increment 1), the
  Seer's texts, the quests' views and log (increment 2), the information objects' and the four
  spells' views and the hero quick view's level 1 (increment 3). (3) Your E24 M8 T2b1 note: E12
  T9's class rule keeps `import::in_static_layer` in step with `h3_map::pictures`.

- 2026-12-06 (the adventure lane, F5, `adventure/f5`, `cross-lane` with the user's consent (ADV-Q69); **for your planning, MCL-Q87 (b) and MCL-Q39 (a)**): protocol v112: `AdventureCommand::Walk { hero, path }` beside `MoveHero` (its first step at once, the rest stepped by the server, `SystemCommand::Step`), a walk in progress the owner's decision (`Decision::Walk { hero }`, `GameEvent::WalkOpened`; `DecisionClosed` after its last step or its stop), stopped by `Answer::Stop {}` (on a pass node, a flyer over water or an object or a water walker on water, the walk goes on to the next tile the hero may stand on: ADV-MOV-013); `AdventureEvent::HeroStepped` carries `points` (the hero's points left after the step, `Some` for its owner alone; MCL-Q39 (a)). `MCL-STUB-24` can be lifted once the server streams walks (the server lane's inbox); the client keeps the destination and builds the route again after a stop (ADR-0017 point 12). Changed in your crate (`cross-lane`, the build only, no behaviour): `notice.rs` (`Notice::of` none for a walk; `closing` its `Stop`), `engine/played.rs` (`HeroStepped`'s pattern with `..`), `tests/engine.rs` (`points: None` in six literals).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning, nothing blocks**): E09 increment 8 (design note `docs/epics/E09-design.md` §147, §153) gives the map client the puzzle map as a projection (T81): the count, the uncovered pieces and, for each view tile under no covered piece, its terrain and the non-flat objects' pictures, **by its place in the view; never its map coordinates and never the Grail's mark** (decision 284, the user: the place can only be inferred), so the window draws from the projection alone; the pieces' order and rectangles per faction are the town part's (T77a). Also: a dug Hole is an added object (T82); Town Portal's destinations at Advanced and Expert come from `legal_cast_targets` (T78); the Castle Gate's targets from the listing (T79); `ObeliskVisited` and `Dug` are new events.
- 2026-12-05 (the adventure lane, F4, `adventure/f4`, `cross-lane` with the user's consent; **MCL-Q88 built, yours to use**): `GameQuery::Route { hero, to }` (protocol v111) answers `GameAnswer::Route { hero, to, route }`, `wire::game::Route { origin, steps, days }` read by `Route::tiles`: the original's mouse search to `to` (`h3_game::legal_route`, ADV-MOV-012), each step's day the original's cursor count (0 = green arrow, the rest red; the cursor's frame shows the last step's day plus 1, capped at 4). None outside the player's turn, for another's hero, or when `to` is not reached as a place to stop. For a tile of today's reach the route can differ from `Moves`' path (MCL-Q19, `ADV-QUIRK-71` on in `faithful`): draw the route's. **The user (F4): the destination is play's to keep** (ask the route again each day) **and it must survive a save/load** in single-player and hot-seat games (the client lane's `[save]` table, its inbox). Also (the user, F4): a flight up off the visitable tile of an object not visited from above now lands where the tile allows (ADV-OBJ-004), so `Moves` lists such tiles for flyers.
- 2026-12-04 (`shared/ci-time`, the user's request; **for your sessions, nothing to build**):
  (1) CI's Clients job (about 6 minutes) now records the status `clients verified
  (ubuntu-24.04)` with `code <fingerprint>` on the commit it checked, and `scripts/verify-once.sh
  clients` accepts it: the sandbox's baseline no longer runs the 35-minute `check.sh` on code CI
  checked, so it need not be killed by hand before Wine runs. (2) Before a pull request,
  `clients/scripts/check.sh --no-coverage` with the originals staged (the tests CI cannot run) is
  enough locally: CI's job runs the coverage gate in about 4 minutes; run `cargo llvm-cov -p
  <crate> --all-targets --summary-only` only for a pure crate whose coverage is in question. Your
  `TRAPS.md` and the project pointer's notes may say otherwise: update them at your next session.

- 2026-12-05 (the adventure lane, E10 T15c, `adventure/e10-t15c`, `cross-lane` with the user's
  consent (E10 decisions 59, 61); **for your planning**): `h3_game::PlayerView` and the wire's
  `Player` (protocol v110) carry each player's `handicap` and drawn `bonus` (Artifact, Gold or
  Resource; none without a choice), public as the original's in-play scenario information shows
  every colour's (survey `docs/rules/surveys/E10-bonus.md` §1.5): yours to show there (E24). The
  amounts are not told (the player sees its treasury and heroes).

- 2026-12-04 (the server lane, E16 M7 T4, `cross-lane` with the user's consent; **for your
  planning, nothing breaks today**): protocol **v106** names a game's options off their defaults
  in `GameManifest` and `Manifest` (`options: Vec<GameOption>`, as the replay header records
  them), and their `packs` are the load order the offer's ranking chose. Your compile from a
  manifest (`h3-map-client`'s `render.rs` 483, `load_rules` with the profile alone) would not
  match a game on a non-default option or another ranking: compile through
  `h3_files::adventure::load_rules_setup` with `RulesetSetup::new(profile).with_ranking(the
  packs' ids).with_options(the options)` (`docs/06-security.md`, "One ruleset, the server's").
  No pack in `packs/` declares options yet. Done in the same pull request: h3-view's
  `game_record::manifest` copies the game's options into its battle's manifest.

- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`, `cross-lane`; **for your
  next merge of `master`: an API change in `h3_ui::message`**): the battle's and the map's message
  boxes are one (`h3_ui::message`; `h3_view::message` its re-export) and the battle's stats dialog
  is `h3_ui::stats`. `message::layout` takes the battle's signature, `(layout, (medium, small),
  text, style, picture, (player, bugs))`: the map's callers pass `(font, font)` and `None`; the
  map's `[message]` names `spell_pictures`, `resources` and `cursor` too; `Open` runs on
  `h3_ui::input` (a click draws its button up first; `let_go(None)` never lets a button the mouse
  holds go). The map's frames as kept (`h3map.py drawn`).

- 2026-12-04 (the server lane, E16 M7 T2, `claude/clever-clarke-w7v5w9`; **for your hosted
  game's end screen, when you draw it; nothing of yours changed**): protocol v103. A hosted whole
  game that ends (`GameOver` among the ending command's events) is listed `Phase::Over`, refuses
  every command and a `Pause` (`GameOver`), stops its clocks (a running one told stopped) and
  keeps its seats and spectators bound until they `Leave`, as a battle's. A seat's `FetchReplay`
  is answered `Replay` (the adventure replay as the CLI's file, verified by the server; it
  carries the players' choices and names its map by its file's name), `GameRejected`
  `NotOver` before the end and `Unverified` for a game that did not verify (two new
  `GameReject` variants, numbered and recorded as any rejection); the archived copy is in
  `ListReplays` and `FetchArchived` as a battle's. Whether the end screen offers the download
  is yours.
- 2026-12-04 (the client lane, E27 M5 T7, `client/e27-m5-t7`, label `cross-lane`, the user's
  consent: E27 decision 116, CLT-Q184; **for your review: built in your crates; three findings
  for your boxes**). (1) **Built:** the original's dialogs over the map (the system options,
  Save's screen, their boxes) run the tick alone, so under a hosted dialog the timeline now does
  too (`Loop::under_dialog`: no objects' step, idle redraw, edge scroll or expiry until the
  close; a run again from before the ask kept still: `Hosted::closes` pairs the ask with its
  `reach::Closing { at, point, told }`); the first graphics option, `[graphics]
  animated_map_under_dialogs = false` in `settings.toml` (`play::Graphics`, `Folders.graphics`;
  `h3-map-view play` reads the working directory's), with which the objects step under a dialog
  (never the edge scroll); `dialogs::host` gives the dialog the host's mouse first; Save's
  GENRLTXT 351 is play's own box after the close's whole redraw (`Closed::Saved(text)`,
  `Painter::plain`, `Told::Hosted`; after its OK the mouse looked at again, *provisional*:
  recorded, `scn-save`'s `map-2`). The ADR-0020 amendment draft:
  `docs/lanes/client/adr-drafts/0020-amendment-graphics-options.md`; your TRAPS or design may
  want the close record and the settings table. (2) **The end's boxes:** when play shows a
  scenario's end boxes (E27 decision 80), the map stands still under them as under your other
  boxes; the replay passes them over today, so the end recipes' fades mask play's map run on
  (`end-score-press`: the "Day 1" panel 23 500 pixels off under its widened mask), which can
  shrink then. (3) **`MCL-STUB-8`:** the original's first box holds the day's window still too
  (`adv-hotseat-begin`'s `map`: the panel differs whole). (4) **CLT-Q183:** the original's "last
  hovered button" static already shows within one game (`opt-questions`' `restart-cancelled` and
  `restart-key`, exact): your fix or copy can reuse it rather than add a second memory.

- 2026-12-03 (the client lane, E27 M5 T5b, `client/e27-m5-t5b`, label `cross-lane`; **for your
  review: built in your play's fade**, E27 decision 108, the user's consent; **and `MCL-STUB-8`'s
  reach**, decision 107): (1) `window::fade_in` now draws its two frames with Move Hero enabled
  (the original draws the fade's picture before the start's selection, as under a hot seat's
  first cover: your T9b `Loop::hand_over` covers the cover only, not the fade as the T2a note
  below expected); the loop's first frame shows the start's choice as before (`scn-load`'s load
  clip now exact). (2) The original's begun single games and hot seats show the map's first box
  (its day-1 timed event) at the map's first frame: `adv-begin`'s and `scn-begin-filter`'s `load`
  and `map`, `adv-hotseat-begin`'s `map` now wait on `MCL-STUB-8` too (besides `opt-restart`'s
  `map` and the end recipes); when you lift it, tell this lane's inbox (the pass-over goes, these
  lines are measured again).

- 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
  E09 decision 266; **yours: the fog taking tiles back**): protocol v99. A team's explored tiles
  can now be lost at a new day (the Cover of Darkness, TWN-COV-001): `AdventureEvent::TilesHidden
  { count }` (to the team's players; the fold does nothing with it), then the `GameReveal` brings
  the lost tiles' views (hidden) and `GameReveal::lost` (`LostView`: the heroes, objects, empty
  boats, towns and map garrisons the viewer no longer sees), which `GameObservation::reveal`
  drops. `h3-map-view`'s tests' four `GameReveal` literals took `lost: LostView::default()` in this
  pull request; a view that keeps its own copy of the fog or the objects drops them too.
- 2026-12-03 (the client lane, E27 M5 T4b, `client/e27-m5-t4b`; **play's status bar after Save, two
  differences found, masked in `scn-save` meanwhile**, decision 90's way): (1) after Save's screen
  closes the original redraws the adventure screen whole (`game_save_dialog` 0x418243:
  `adventure_full_update(1, 0)`, Back too) and its status bar shows **empty** under GENRLTXT 351's
  box (`scn-save` saved, saved-new); play keeps the last hint (the system options' "Adventure
  Options", or the tile's). (2) After a box closes with no pointer move since it opened, the
  original shows the hint at the pointer on its next tick (`scn-save` map-2: Pine Trees at the
  box's OK); play shows it only at a move. `h3shell.py drawn --only scn-save` and the frames of
  `run --only scn-save` show both; unmask the status bar (`mask:10,555,598,574`) in `scn-save`'s
  four map shots when built, and record again (`run --only scn-save --record`).

- 2026-12-03 (the town lane, E09 T68c, `town/e09-t68c`, PR #1345, `cross-lane`; **yours when it
  merges, with the original data**): the adventure state hash v32 (each player's towns' sea
  points) moves every game's state hash, so `h3-map-client`'s
  `judgement_day_s_game_plays_to_day_8_and_is_the_engine_s_replay` (skipped on CI without the
  installation) will see another final hash than its pinned `0x5e3f_b5c9_6835_0b0d` (and the two
  `clients/map/games/judgement-day*.txt` comments); the play moves only where a town's Lighthouse
  stands (on the shipped maps one at the start, The Mandate of Heaven's; survey
  `E09-hero-buildings.md` §1.6). Re-pin it and run the window file again
  (your TRAPS' "A game by hand"), as after T68b's game state hash v45.

- 2026-12-03 (the client lane, E27 M5 T3b, `client/e27-m5-t3b`, label `cross-lane`; **for your
  review: built in your play's window loop**, E27 decision 99, the user's consent; **and one
  difference of play's for you**, decision 100): (1) when a hosted dialog's close ends play
  (Load, Main Menu, Quit, Restart), play now shows the close's whole redraw once before it
  returns (`window.rs`: `replay.at` the close's millisecond after `close_dialog`, the hardware
  cursor set to it, uploaded whole with `texture.held = None` since the dialog's frames went past
  your texture): the original fades out exactly that screen (the hint hidden), and the shell
  fades the window's last frame (`h3_sdl::Window::shown`, new, additive). Play's report names a
  restart's end (`Restart`) instead of printing its whole setup. (2) **CLT-Q183 (a), yours:** the
  original keeps the adventure screen's last hovered button across a restart (likely any new
  game): the restarted game shows no status-bar hint when the mouse comes back to it, another
  button's as usual (recorded under Wine: `opt-restart`'s `closed`, and a check run hovering
  System Options first; E27 design §4.11). Play shows the hint. Fix it (the original's for the
  comparisons only) or copy it as you decide; `opt-restart`'s `closed` masks the status bar
  meanwhile. (3) For your cover fixes (decision 90's (2), (3)) and `MCL-STUB-8`: the new
  `opt-restart-hot` records a hot seat's restart (Ann's cover again, the day's event box, the
  map); the shell's replay stops at its day's box, as `end-score-press`'s.

- 2026-12-03 (the client lane, E27 M5 T3a, `client/e27-m5-t3a`, label `cross-lane`; **for your
  review: built in your play's dialog host**, E27 decision 96, the user's consent): the hardware
  cursor follows the drawn arrow over a hosted dialog: `dialogs::host` sets it every pass
  (`window::hardware`, now `pub(crate)`, unchanged when it is set already) to the default cursor's
  arrow under a box (`Dialog::boxed`: the system options' questions and no-sound box) and hidden
  under a help popup (`Dialog::hides_cursor`); `Map::hardware` is now the window loop's `hw` (the
  cursor as set; none: drawn), and the arrow's set before the host left `window.rs` (the host's
  first pass sets it). Nothing else of play changed; its `Closed::Load`, `MainMenu` and `Quit` now
  end play from the questions' OK (your `End::Load`, `MainMenu`, `Quit`, as built at T1b).

- 2026-12-03 (the adventure lane, E10 T10b1a, `adventure/e10-t10b1a`, `cross-lane` with the
  user's consent; **for your end of a hot seat**): **protocol v96**: `wire::game::EndReason` gains
  `Goal { goal: GoalKind, player }` (the special goal met by `player`, its team `winner`),
  `Lost { loss: LossKind, player }` and `TimeOut` (no winner); `play.rs` re-exports `EndReason`, so
  a `match` on it meets the three. Six goal maps (`fixtures/maps/e10-goal-*-36.h3m`,
  `e10-loss-time-36.h3m`) end at their first or second command, if a hand test wants them.

- 2026-12-03 (the client lane, E27 M5 T2b2, `client/e27-m5-t2b2`, label `cross-lane`; **for your
  review: built in your play's dialog host**, E27 decision 95, the user's consent): (1) the drawn
  arrow over a hosted dialog at an even x in the original's profile (`dialogs::drawn_at`, as your
  `Rules::drawn_at`; `Map::bugs`, `window.rs` passes `options.bugs`); (2) no drawn arrow while the
  dialog hides it (the new provided `Dialog::hides_cursor`: the system options' help popup,
  `popup_run_held` 0x602A40; the hardware cursor stays, *provisional*, with T3's box); (3) the
  dialog's press samples (the new provided `Dialog::sounds`, drained after each pass's inputs)
  played by your `Player` as your own buttons' press, `Cue::Effect` (the host's `sound` callback,
  now `dialogs::Serve`, takes the cues to play first). Measured: `opt-first` 75 of 75 exact,
  nothing else of `drawn` over the four groups that reach play moved. **Yours, a finding:** an
  observation run with sound (E27 design §4.9) heard the map's two ambient loops start again at
  the system options' close, so the open's unread call (E27 design §4.1) likely stops them; play
  keeps them playing under the dialog.

- 2026-12-02 (the adventure lane, E10 T10a2b, `adventure/e10-t10a2b`; **for your planning;
  nothing to do now**): protocol v95: `GameObservation::conditions` (`wire::game::Conditions`):
  the scenario's settled victory and loss, public, never changed by an event (the fold keeps the
  snapshot's); a hero by its type, a goal's monster by nothing. The end messages' values (E27
  §5.2) from it once T10b1 tells the end's reasons.

- 2026-12-02 (the client lane, E27 M5 T2b1, `client/e27-m5-t2b1`, label `cross-lane`; **for your
  review: built in your play's dialog host and timeline**, CLT-Q182 (b), E27 decision 93): (1)
  over a hosted dialog `dialogs::arrow` draws the adventure cursor's arrow (`CURSOR_TYPE` frame 0:
  `system_options_open`'s `mouse_set_cursor(0, 1)` 0x41AC38; E27 design §4.1 had read (0, 0)),
  the default cursor's while a message box shows over the dialog (the new provided
  `Dialog::boxed`; the hardware cursor stays the dialog's, *provisional*); (2) at a hosted
  dialog's close `window.rs` tells the timeline the close's millisecond and the mouse's point
  (`Hosted::closes`, `Loop::close_dialog(t, closing)`, `Replay::close_dialog` running again from
  it), and the loop's run at that millisecond draws the lists (the status bar's hint hidden in
  the original's profile, your MCL-Q22's fix in the client's) with the adventure arrow at the
  point, no mouse-over (`Loop::dialog_gone`); the mouse is still given again at the next pass
  (`mouse_again`, as before). Measured against `opt-rows` and `opt-bars` (`docs/epics/E27-log.md`,
  "M5 T2b1"): 58 of 58 exact; nothing else of `drawn` over the four groups that reach play moved.
  **Also seen (not ours):** with the installation staged, `script::tests::judgement_day_s_game_
  plays_to_day_8_and_is_the_engine_s_replay` fails on `master` since #1330 (game state hash v44):
  the final hash is now `0x0aea_129a_99ff_5b5d` for the pinned `0x4848_a783_8135_40f6` (128
  commands, day 8 unchanged); CI skips it (no installation). Your TRAPS' "A game by hand": the
  window file run again. *Again since the adventure lane's F5 (#1473, game state hash v46; seen
  by sub2's M7 T3a1, 2026-12-06, on `master` too):* `0x3e1b_80f0_ef3b_d110` for the pinned
  `0xcf67_8062_f09a_28e1` (128 commands, day 8), and `judgement-day.window.txt` stops at its line
  251 (the Griffins' battle never starts): the window file adapted to the streamed walk, the hash
  pinned again.

- 2026-12-02 (the client lane, E27 M5 T2a, `client/e27-m5-t2a`, label `cross-lane`; **for your
  review: built in your play's start, (1) and (4) of the T1c2 entry below**): `window.rs` gives
  each play view's start the lent window's pointer (`h3_sdl::Window::pointer`, new in `h3-sdl`:
  the last point a wait gave; a headless script's start) in place of `paint::PARK`, and its
  `mouse` (none known: the park, as before); `window::fade_in`, set by `play::play` for the first
  view of a one-human game (`Options::fade_in`; not `h3-map-view play`, which has no host's black),
  shows the timeline's first draw through your map fade (`timeline::Switch`, shift 2, then 1, 50
  ms apart, no cursor) and starts the map's clock at its end, 100 ms after the black; the
  window's events meanwhile go to the loop's first turn. Measured (`docs/epics/E27-log.md`, "M5
  T2a"): `opt-first`'s `map` now exact at t700; (4)'s grid was the first box's close, not Begin's
  (your `MCL-STUB-8` passes it over, so play's objects' redraws run from the fade's end; masked).
  For (2): the original's fade picture shows Move Hero's horseman too (the first draw before the
  start's selection), so your fix of (2) covers the fade's two frames as well.

- 2026-12-02 (the client lane, E27 M5 T1c1, `client/e27-m5-t1c1`; **for your review; nothing
  changes in your crates**): the shell's `h3shell.py drawn` now plays a begun game on into your
  play (`docs/epics/E27-log.md`, "M5 T1c1"). (1) `h3-sdl` (common, additive):
  `Window::headless(width, height, now, script)`, a window with no display whose clock moves only
  in its waits and whose waits an `h3_sdl::Script` answers (no hardware cursor: your window draws
  its cursor in the frame, "SDL could not make it; drawn instead" in play's report). (2) The
  shell (`h3_client::replay_play`) runs `h3_map_client::play::play` unchanged in it, a recipe's
  steps as the waits on the harness's clock: a change in your window's loop, its frames or its
  cursor now moves the shell's recorded in-play shots (`clients/capture/shell/drawn.txt`: 3 so
  far); run `h3shell.py drawn --group options,scenario,advanced,end` after such a change. (3)
  `MCL-STUB-8` (no timed event's box in play) now matters for E27 M5: Arrogance's day-1 event
  opens every single-game recipe's first box; the replay passes over its OK until the stub is
  lifted (E27 decision 88, CLT-Q179 (a)): when you lift it, tell the client lane's inbox, which
  drops the pass-over (`replay_play`, the `pass` line). Also seen: `end-v4-won` and `-lost` (a v4
  map) refused by play: "colour 0's view: no hero selected".

- 2026-12-02 (this lane, E24 M5 T8's checkpoint; **for the task after M5**): the client lane's
  E27 M5 T1a and T1b in this lane's crates reviewed (nothing to change; their notes and "Begin
  calls play"'s in `QUEUE-ARCHIVE.md`; T1b's *provisional* choices on M5's review list). What
  stays ours from them: play ends with `End::Over(GameResult)` where no human's turn runs, and the
  boxes before it are play's to show (E10 T4's facts: GENRLTXT 96, 6, 7, 8, 9, 660,
  `MCL-STUB-4`; E10 T6a's hand-over chat line, GENRLTXT 470 with the player's name); the host's
  `Settings` reach play (`window::Session::settings`, read at play's start and after each dialog)
  and their effects are ours (the E27 M5 T0 note's (3) below).

- 2026-12-01 (the client lane, E27 M5 T0, `client/e27-m5-t0`; **E27 M5 refined with the user:
  three things for you**; `docs/epics/E27-game-shell.md`, M5, decisions 79 to 82). (1) **Play's
  API changes, built by the client lane `cross-lane` in `h3-map-client` at E27 M5 T1** (the user's
  consent, CLT-Q174 (a), CLT-Q177 (a)): a trait through which the shell hands play its in-play
  dialogs (the system options; Save's scenario screen) as elements play hosts over its running map,
  as it hosts a battle (the map's animations go on under them); the settings handed in and their
  changes back; an `End` for a scenario's end carrying its result; the Random towns as drawn (for
  the shell's restart, CLT-Q97); an entry for a loaded game (`save::Loaded`, its humans as saved);
  and the shell's recipes replayed on into play's headless loop for the comparisons. For your
  review; the cut is offered to the user at T1's start. (2) **A scenario's end in play is yours**
  (CLT-Q175 (a), the original's split, `E27-design.md` §5.1 to §5.3): every box in play (GENRLTXT
  96, 6, 7, 8, 9 with `MCL-STUB-4`, the conquest's 660, §5.2's conditions' texts once E10
  increment 2 tells them; `ADV-QUIRK-62` from E10 T5), then play ends with the result and the
  shell shows the screens after it. The shell's recipe group `end` (30 recipes,
  `clients/capture/shell/end.toml`) holds the original's boxes for your comparisons. (3) **The
  system options' effects in play are yours** (the client lane's note of 2026-11-12): Walk Speed,
  Computer Walk Speed and Blackout, Window Scroll Speed, Show Route, Move Reminder, Quick Combat,
  the volumes; from M5 T2 the shell hands play the settings through (1).

- 2026-12-01 (the adventure lane, E10 T5; **a box and a screen of the original's, for your
  clients**): batch GAM-1 (survey `E10-teams.md` §10.1). (1) `ADV-QUIRK-62` (E10 decision 30): a
  human defeated in its own turn (GENRLTXT 96, `PlayerDefeated` told while it acts) keeps its map
  with End Turn alone until it presses it; the engine has already passed the turn (decision 19),
  so the client keeps the map before showing the next turn (row GAM-1-7). (2) Before a computer's
  siege of a human's town the original shows GENRLTXT 48 (a town under attack) to the town's owner
  (row GAM-1-8); no engine event names it: the battle's start does.
- 2026-12-01 (the adventure lane, E10 T4, `adventure/e10-t4`; **for `MCL-STUB-4`**): the seven
  days' facts are on the wire (protocol v92): `LastTownLost { player }` (to it, at the check that
  finds heroes and no town; GENRLTXT 7 only when it is the one acting, A-55, `ADV-QUIRK-59`),
  `DaysLeft { player, days }` (to it at each turn start with days counting, after its events;
  ArrayTxt 128, 129 at 1), `PlayerDefeated { player, why }` (public; GENRLTXT 9 for a days' defeat in
  practice, A-56, `ADV-QUIRK-60`), `GameOver { result }`, `ObjectFreed` (a defeated player's
  ownable made neutral), the observation's `days_without_town` (the viewer's). The fold keeps them
  (`h3-protocol`'s `GameFold`). `MCL-STUB-4` is yours to lift. **In your paths (`cross-lane`):**
  `h3-map-view`'s `tests/engine.rs` `session_records` hosts its game by `GameSession::start_endless`
  (the fixtures' switch, E10 decision 26: the map's players hold no town, so the game would end
  after seven of their turns), one line; `h3-map-client`'s hot seat test
  `two_humans_battle_is_played_by_both_through_one_seat` (your E24 M5 T6c, merged from `master`)
  now expects no turn to run on after the battle: on the duel map the loser holds no town and loses
  its only hero, so it is out at the battle's check and the game is over (a hosted game ends by the
  rules; `HotSeat::returned` is `None`). Your end screens and boxes come with that.

- 2026-11-27 (this lane, E24 M5 T5; **for the user to place**): MCL-Q11 (c) is settled by ear
  (the M4 hand test's part 5: each `HORSE2x` is its terrain's `HORSE0x` with more footsteps, as on a
  road). The option it asked for: a step on a road of terrain x plays `HORSE2x` (no 28: water), the
  original's set by default and for the comparisons. A small task (the sound's settings, the step's
  road read from the view's tile); not in M5's scope.

- 2026-11-27 (the adventure lane, E10 T1b, `adventure/e10-t1b`; **for `MCL-STUB-4`, nothing to
  do now**): E10 increment 1 designs the seven days (`docs/epics/E10-design.md` §10, §15): the
  engine will tell `LastTownLost { player }` (to the player, at the check that sets the days),
  `DaysLeft { player, days }` (at its turn start) and `PlayerDefeated { player, why }` (every
  player), with the original's boxes the clients' rule (E10 decision 12: GENRLTXT 7 only when the
  player is in turn; a banished human told GENRLTXT 9 in the third person). Your record's
  `game-week` (Blue banished on day 8) is the rule's timeline. Built at E10 T4 (protocol v86).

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

- 2026-11-25 (this lane, E24 M5 T2a; **for T7's whole game**): of the 236 player records the 118
  golden adventure replays now give, 205 play to their end in `h3-map-view record`, the same
  on `master`'s binary (every timeline identical): 24 are the duel's and the army's maps (no
  original template), and 7 of the replays added since M4 T6 stop in the record player: the
  `teleporters-s1711-d28`, `-s2002-d28` and `-s2647-d28` walks (a path through a teleporter:
  "no path"), `taverns-hires-s1` player 0 (a hired hero's walk: "no path") and `builds-rows-s1`
  player 0 ("a record's walk … of a hero not listed"). The record player's (M4 T4c), not play's.

- 2026-11-24 (the adventure lane, E08 T142b; **for your planning, nothing blocks; no version
  moved**): a flying hero's paths now cross tiles its player has not explored, by
  `ADV-QUIRK-15` (increment 15's design note `E08-design.md` §11.1): under `faithful` as the
  original (rock refused, priced as what lies there), under `strict-fixed` every hidden tile an
  assumed pass. A hidden tile is never a path's end in either. Under `strict-fixed` an accepted
  flight can **end short**: on the last stop node before a step whose revealed tile forbids it
  (or on its start), its `HeroStepped` events only up to there, with more tiles explored than
  those steps reveal (the undone passes'), as an event's stop leaves the rest of the path
  unwalked. The client's path drawing and its arrival need nothing but the engine's reach and
  events; the original's cursor over hidden tiles is the faithful side's.

- 2026-11-23 (the adventure lane, E08 T141a, `adventure/e08-t141a`; **for your planning**): the
  Prison and the Market of Time are typed (map import v29); a visit's events (protocol v81): the
  Prison's `ObjectRemoved`, then `PrisonerFreed` (the hero on its tile, as a hire's
  `HeroHired`), `PrisonFull` (ADVEVENT 103), `PrisonEmptied` (104). Each player's list of heroes
  in the original's order is new (GAM-HER-003): the observation's `hero_list` (the start list by
  hero type, then each hero that joins the map at the end; a hero that leaves closes it up), the
  order of the original's hero list panel.

- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`; **for your planning**):
  increment 15 types the Prison (62, visited from a neighbour; the prisoner never shown) and the
  Market of Time (50, kind `empty`: entered, nothing happens), and adds the cast on the map
  (`GameCommand::Cast`; the door's and Scuttle Boat's cursors by the legal targets: under
  `strict-fixed` every hidden tile in the 9 × 8 window is offered, under `faithful` the original's;
  the events of design note `docs/epics/E08-design.md` §16).

- 2026-11-21 (the client lane, E27 M4 T6, `client/e27-m4-t6`; **for E24 M5**): a load's
  hand-over. Load Game's Load keeps the loaded game (`save::Loaded`) and the names by colour
  (`Scenario::seated`) for E24 M5, which makes exactly those colours human (CLT-Q160 (a): fewer
  names leave saved humans to the computer, more take a computer's colour); a hot-seat save loaded
  from Load Game single names the loaded game's current player's colour alone (CLT-Q170 (a)). The
  engine step that changes a loaded game's human flags is asked of the adventure lane (its inbox).
  E27 M5 (the system menu in play, Options, Save from play, Restart, the end of a scenario) is
  refined once E24 M5 hosts play.

- 2026-11-19 (the client lane, E27 M3 T6, `client/e27-m3-t6`; **for E24 M5, nothing to do now**):
  the scenario screen's Begin now builds the game's setup and the engine validates it
  (`h3-battle-client`'s `begin`: the map imported again, the advanced options' records into each
  player's `human`, `start.choice` and `start.pick`, the difficulty; `GameSetup::validate`), and
  keeps it as `begin::Game` (the file, the `GameSetup`, and beside it what the setup has no field
  for: the players' names by colour, the bonuses and handicaps, E10's, and the turn's duration,
  the hot seat's clock). The shell then shows the loading screen and its fade
  (`h3_view::shell::play`) and a notice (`CLT-STUB-13`) where the original's play starts:
  `Screen::Play { restart: false }`, the shell's window's `game` (`h3-battle-client`'s
  `shell::in_window`). E24 M5 takes the game from there (no seed is drawn yet: the build's).

- 2026-11-18 (the adventure lane, E08 T127b, `adventure/e08-t127b`, docs only; **the trades and
  services, for your planning; nothing to do now**): E08's increment 14 (design note
  `docs/epics/E08-design.md`) types the seven classes (2, 7, 35, 99 and 221, 106, 213), all
  **entered** (the hero stands on the entrance; T132b), the Altar's and the Hill Fort's kind marks
  (the original's k 28, k 14) for your hints (T134), and three windows as decisions
  (`DecisionView::Market`, `Altar`, `HillFort`; T133b, T134). **The user's note for the Altar**
  (E08 decision 371): when a sacrifice opens a level-up, the engine closes the Altar
  (`DecisionClosed`) and opens it again (`AltarOpened`, the same hero and object) once the
  level-ups are answered. A client anticipates this and keeps the Altar's dialog drawn beneath the
  level-up dialogs, unless the level-up covers the Altar entirely, as the original draws them
  (`altar_sacrifice` 0x5646A0 calls `hero_gain_experience` 0x4E33B0 with the dialog open):
  confirm the drawing against the original when you build the window (design note §14).
  *(2026-11-19, E08 T130: recorded by batch E14's E14-17 under Wine: the level-up dialog is drawn
  over the Altar's dialog without covering it; the Altar's places are already empty and its
  total's texts still the old ones until the level-up's OK, then it is redrawn. So both are drawn,
  the Altar beneath; survey `E08-trades.md` §21.)*

- 2026-11-17 (the adventure lane, E08 T125a, `adventure/e08-t125a`; **a creature bank's hint and
  the Shipwreck from the coast, for your hint and your moves**; E08 design note §9, §10, §16,
  ADV-BNK-006): a bank's `ObjectView` now carries its team's mark (`visited`: "(Not visited)" when
  false) and, with it, the guards' hint as a mine's without the army (`guards`: the word and the
  creature, none for several; none when looted or none stand, "(Visited)"), as
  `creature_bank_hint` 0x40D3F0. Its events: `ObjectMarked` then `GuardsChanged` at a mark set
  anew (an attack kind's visit, a search kind's yes), `GuardsChanged` after a battle's end to the
  teams that visited (no new variant; the protocol unchanged). The Shipwreck's water entrance is
  visited from the coast by a walker, a water walker and a flyer (the hero stays on land: a
  `MoveHero` path ending on that water tile, as onto an empty boat) and crossed by a flight; the
  reachable tiles give it as a destination.

- 2026-11-16 (the client lane, E27 M2 T8, `client/e27-m2-t8`; **for your E24 M5 and E27 M4, no
  action now**): (1) **The game's begin** (CLT-Q135, E27 decision 44): from E27 M3 T6 the shell's
  Begin builds and validates the engine's `GameSetup` (all 160 shipped maps listed, CLT-Q134),
  shows the loading bar, then a notice and back to the menu, keeping the setup, the hot seat's
  names (`h3_view::shell::multiplayer::Multiplayer::names`) and the map's file for your hot seat:
  what the hand-over carries is agreed at your E24 M5's T0. (2) **Options** (CLT-Q136): the system
  options dialog moves to E27 M4 with the menu in play, one dialog over your adventure screen
  (its shots are all taken over the map): its comparisons and the hand-back are agreed with you
  at E27 M4's T0.

- 2026-11-16 (the adventure lane, E08 T123a, `adventure/e08-t123a`, `cross-lane`; **increment
  13's types, for the drawing and the hint**; E08 design note §1, §2, §10): adventure ruleset
  part v21 adds the eleven creature banks in `base` (`cyclops_stockpile`, `dwarven_treasury`,
  `griffin_conservatory`, `imp_cache`, `medusa_stores`, `naga_bank`, `dragon_fly_hive` for class
  16 subclasses 0 to 6, then `shipwreck` 85, `derelict_ship` 24, `crypt` 84, `dragon_utopia` 25;
  names `CrBanks.txt`'s; kind `Bank(Bank)`, no kind mark). The map import types them from T123b
  (map import v24; until then they import as blockers); the hint's view (not visited, visited,
  the word and the creature by the team's mark) comes with T125a (ADV-BNK-006).

- 2026-11-16 (the town lane, E09 T34, `town/e09-t34`; **the capture harness, rebuild `xdd.dll`**): `clients/capture/xdd.c` logs three more sites (`tavern_class`, `tavern_type`, `leave_slot`, with their ranges; `h3drive.LOGGED` grew by three), so a sequence or batch run with an `xdd.dll` built before it fails the count of redirected calls: rebuild it with `clients/capture/setup.sh`. Also new and common: the reads and actions of README "Taverns and the Thieves' Guild" (the tavern dialog, the guild window, a town opened from the town list, a step's `resources`, `mana`, `narrow_pool`, a field `<encounter>|<field>`), and `auto_combat` returns when the battle ended before a human stack's turn (a loss to faster monsters kept pressing `a` until the limit).

- 2026-11-14 (the adventure lane, E08 T115b, `adventure/e08-t115b`; **for the bonus visitables'
  hint, nothing to do before it**; design note §10): protocol **v61**: the observation's `kinds`
  (the object types whose kind mark the viewer's team holds, in type order: the hint's bonus line,
  the original's `kinds_visited`) kept current by `KindKnown`; a Fountain of Fortune's and a Magic
  Spring's team knowledge as `Known::Visited` in `known` (never the fountain's value nor the
  Spring's entrances' state); the hero's own once-marks and timed marks in its own view (T115a's
  `bonuses`, `timed`: "visited" or "not visited" for the selected hero). The visits' messages:
  `NothingGained` (`Visited`, `Full`, `Emptied`), `SirensLoss`, `CreaturesUpgraded`.

- 2026-11-13 (the adventure lane, E08 T114b, `adventure/e08-t114b`; **for the garrison's
  right-click popup, nothing to do before it**): protocol **v54**: `GameObservation::garrisons`
  (`wire::game::MapGarrison`: by type and anchor, its owner, its army at the viewer's level as a
  town's garrison, TWN-VEW-002/-003, and the removable flag to the owner's team), kept current by
  `GarrisonChanged` and `GarrisonStackSeen` and the reveal's `garrisons` (ADV-GAR-006): what the
  original's popup (`garrison_popup` 0x416F80, the adventure survey `E08-garrisons-bonuses.md` §8)
  draws over `townqvbk.pcx`.

- 2026-11-12 (the client lane, E27 M1 T1b3a, `client/e27-m1-t1b3a`; for the adventure screen's
  options, when E24 builds them): the system options (E27's, opened by the adventure screen's
  item 10) set settings that play reads: Walk Speed, Computer Walk Speed and Blackout Computer
  (5, the enemy's moves not shown), Window Scroll Speed, Show Route, Move Reminder (End Turn's
  question with a hero able to move), Quick Combat (battles not shown), Town Outlines (the town
  screen), the volumes; Autosave has no item (`E27-design.md` §4.5: each one's readers). The
  shell keeps them in the user's `settings.toml` beside the combat options' (*provisional*,
  M4); Load, Main Menu, Quit and Restart end play through the shell's request (§4.3).

- 2026-11-12 (the adventure lane, E08 T113b, `adventure/e08-t113b`; **the nineteen types are
  imported**, for the drawing and the hint): map import v22 types T113a's nineteen (the four
  garrisons by class 33 and 219 and subclass, the fifteen bonus visitables at subclass 0), so
  shipped maps' `ObjectView`s now name them, an owned garrison with its `owner` (ADV-OWN-003);
  a garrison's army and removable flag are in its setup (`Holds::Garrison`), their view comes
  with T114b (ADV-GAR-006). A shipped map may hold two grounds (or Favorable Winds) of one type
  on one anchor with different pictures (nine on five maps; their `drawn` tiles differ).

- 2026-11-12 (the adventure lane, E08 T113a, `adventure/e08-t113a`, `cross-lane`; **increment
  12's types, for the drawing and the hint**; E08 design note §1 to §3): adventure ruleset part
  v20 adds the garrisons (`base:garrison` 33.0, `base:anti_magic_garrison` 33.1,
  `ab:garrison_vertical` 219.0, `ab:anti_magic_garrison_vertical` 219.1; kind `Garrison {
  anti_magic }`, ownable) and the fifteen bonus visitables (`base:buoy`, `swan_pond`,
  `faerie_ring`, `fountain_of_fortune`, `fountain_of_youth`, `idol_of_fortune`, `magic_spring`,
  `magic_well`, `mermaids`, `oasis`, `rally_flag`, `sirens`, `stables`, `temple`,
  `watering_hole`), and every type's `kind_mark` (`ObjectType::kind_mark`: whether its visit sets
  the team's kind mark, the original's `kinds_visited` the map hint reads; 26 types). The map
  import types them from T113b (map import v22: until then they import as blockers); the kind
  marks a team holds reach the observation with T115b, a garrison's owner and army with T114b.

- 2026-11-12 (the client lane, E27 M1 T1b2, branch `client/e27-m1-t1b2`; **for your M5**,
  informational until then): the scenario screen's advanced options read (`docs/epics/E27-design.md`
  §3.12 to §3.17). Besides `GameSetup` the hot seat's hand-over will carry the players' names and
  which slot holds which colour (the shell's own), and the **turn's duration** (1 to 30 minutes or
  unlimited, `turndur.txt`): the engine has no timer, so the shell stubs it (a `CLT-STUB` at E27
  M3); where the hot seat's clock (the original ends a human's turn when it runs out) lives is
  yours to place at M5, agreed with E27 M3's T0. A colour's flag in the hot seat passes it to the
  next player, the two swapping (CLT-Q94).

- 2026-11-12 (the client lane, E27 M0, branch `client/e27-m0`; **for your M5**, informational
  until then): E27 (the game shell) is refined (`docs/epics/E27-game-shell.md`). Its scenario
  screen hands a hot-seat game over as the engine's own `h3_game::GameSetup`, filled (CLT-Q79:
  no new crate, no new type for it); what else the hand-over carries (the hot seat's names, the
  map's file) is agreed with you at E27 M3's T0 within the existing crates. The system menu in
  play (save, load, restart, main menu, quit) draws over your adventure screen at E27 M4, agreed
  with you then. The campaign screens moved to E20 (CLT-Q82).

- 2026-11-12 (the client lane, E17 M7 T4, branch `client/e17-m7-t4`; **for your M4 T5 and M5**;
  E17 closes with it): **the hosted battle after M7's review**, design §13.2 to §13.6.
  (1) **The element borrows** its `Ground` and your game (`Prepared<'g>`, `Hosted<'g>`; the
  user kept it, R2-4): run each battle in a scope that owns them; tell the client lane if your
  host needs an owning element. (2) `Prepared::start` returns `Result<Hosted, Box<NotStarted>>`:
  a failed start hands your lent sound back (`NotStarted::sound`; `From` into `String` keeps
  `?`), every fallible step before the sound is taken. (3) **One `GameSeat` per battle:** it
  follows the battle opened last until `Ground::load_game` loads it, then stays on it and reads
  nothing past the message after its end; make a new seat for the next battle. (4)
  `Ground::load_battle(source, battle)` plays a `GameBattle` you hold in memory (no temporary
  file); a battle open when the messages begin (a game restored mid-battle) opens at the
  `GameSnapshot`. (5) **The sound:** a battle that cannot read its sound archive silences yours
  (a request for the missing track `""`, so `has_track("")` is true afterwards), services it and
  passes the focus on: keep calling `Hosted::sound` and `Hosted::focus` every pass; the tracks
  your sound already has are not decoded again, the battle's stay on it and are reused; a Restart
  after the end brings the combat music back in both profiles. Additive in the common crates:
  `h3_ui::music::Music::request_again` and `Queue::request_again` (the pending name replaced
  whatever the profile's filter), `h3_sdl::Audio::open_driver` (a named SDL driver: the tests'
  `dummy`). (6) A mouse's hold over a panel button stands the battle only at its timeline's end
  (a record plays on), and a box opening over it ends the hold. (7) **E17's threads placed with
  you** (the user, at T4): M6 T5e, the captured artifacts' message after Eagle Eye's
  (`captured_artifacts_message` 0x4772B0, design §12.21), the client lane builds once your M4 T5
  tells the winner's owner the adventure's capture list (HER-ART-004); CLT-Q4, the battlefield
  picture's variants 0 and 1, read from the wire since T3b1, recorded once one of your battles
  has trees, mountains or dead vegetation around it; `CLT-STUB-4` (no Auto Combat switch in a
  live game's battle: the computer's choices for the human's side need your state) and
  `CLT-STUB-5` (a hot-seat battle between two of your humans is not played: the seat's side
  alone is human; with your M5). Each is a line in the client queue's inbox: tell the client
  lane when your task reaches it. HD's content is E29 (refined 2026-11-30, `docs/epics/E29-hd-mod.md`:
  split with the client lane by screen, after E24), the modern graphics options E32 (a sketch).

- 2026-11-10 (the adventure lane, E08 T105b2, branch `adventure/e08-t105b2`; **one new command,
  for the space key**): `h3_adventure::AdventureCommand::Revisit { hero }` visits the entered
  object under the hero again (the original's space key, ADV-TEL-008; no points, no step): offer
  the key where `h3_game::legal_commands` lists the hero's `Revisit` (after the `BuildBoat`s);
  its events are the object's visit's, `NothingToRevisit` its rejection. No new event or view.

- 2026-11-09 (the adventure lane, E08 T105a2, branch `adventure/e08-t105a2`; **one new event,
  for the views**): `h3_adventure::AdventureEventKind` gains `WhirlpoolLoss { hero, slot,
  creature, count }`, told before a Whirlpool's jump to the hero's owner alone: the weakest
  stack's slot and creature and how many it lost (0 for a lone creature kept, when the original's
  ADVEVENT 168 shows too; the whole count for a slot emptied); none for a hero the Sea Captain's
  Hat spares. The jump itself is `HeroTeleported`, the hero in its boat. A boat's step onto a
  Whirlpool's tile is now a visit (it was refused). Nothing to act on before E24 shows a turn's
  moves.

- 2026-11-09 (the adventure lane, E08 T105a1, branch `adventure/e08-t105a1`; **two new events,
  for the views**): `h3_adventure::AdventureEventKind` gains `HeroTeleported { hero, from, to,
  seen_from, seen_to }` (a monolith's or a gate's jump: `HeroStepped`'s fields and projection, a
  viewer told an end only where it sees the hero, so `from` or `to` may be `None`; the two tiles are
  not neighbours: draw it as a jump, not a step) and `LeadsNowhere { hero, object_type, anchor }`
  (a one-way exit or a gate without a pair, the hero's owner's alone: the original's ADVEVENT 70
  for a monolith, 153 for a gate, chosen by the object's kind). The Whirlpool's loss event comes
  with T105a2, the battle at an exit with T105b. Nothing to act on before E24 shows a turn's moves.

- 2026-11-09 (the adventure lane, E08 T104, branch `adventure/e08-t104`; **a refusal, for the
  viewer's map list**): the game's build now refuses a teleporter with a visitable tile off its
  surface (`h3_adventure::SetupError::TeleporterSurface(object index)`, A-42, `ADV-QUIRK-44`): a
  monolith's or a Subterranean Gate's on water or rock, a Whirlpool's on land or rock. None of
  the 160 shipped maps is refused; a crafted map the original may load is. The channels and the
  gates' pairs are the static map's (`StaticMap::channels`), the server's alone: never a view's
  (ADR-0016 point 6). Nothing to act on before the jump's events (T105a).

- 2026-11-07 (the adventure lane, E08 T103a, branch `adventure/e08-t103a`; **the teleporters'
  types, for when E24 draws them**): `h3_adventure::ObjectKind` has three new variants,
  `Monolith { channel: u8, way: MonolithWay }` (`Entrance`, `Exit`, `TwoWay`; the original's classes
  43 to 45, the channel its subclass), `SubterraneanGate` (103) and `Whirlpool { divisor: u32 }`
  (111); the packs' types `base:monolith_{entrance,exit,two_way}_0` to `_2`, `sod:…_3` to `_7`,
  `base:subterranean_gate`, `base:whirlpool` (adventure ruleset part v18). The import maps the
  classes to them in T103b (map import v21); until then they import as blockers. No view changes:
  a viewer sees the type as for any object (ADV-FOG-004); a jump's events come with T105a.

- 2026-11-06 (the town lane, E09 T8c1 and T8c2, `town/e09-t8c1` (#750, merged) and
  `town/e09-t8c2`; **for the map's towns, when E24 draws them**): the observation carries them.
  `h3_adventure::ObjectView::town: Option<TownId>` links a seen object to its town;
  `h3_game::GameObservation::towns: Vec<TownView>` (in `TownId` order: the towns a tile of which
  the viewer has explored; one only on the fringe keeps its object's `town` but has no view)
  holds the hint's and the right-click popup's facts: `owner`, `faction`, `name` (none: the
  client's default, `h3_towns::TownStatic::name`), `fort`, `capitol`, `garrison: GarrisonView
  { level, stacks, army }` (the popup's level 0 to 3; the stacks packed in slot order, the word
  from level 2, the count at 3, as `quick_view_army` 0x530990 places them; `army` by slot to the
  owner's team only) and `owner_facts: Option<TownOwnerView { hall, income }>` at level 3 (the
  owner's team, or a hero of the viewer's with a Rogue whose Visions reach the town's entrance,
  T8c2). What each viewer sees: `docs/06-security.md`, "Towns"; the popup: survey
  `E09-towns.md` §12.3; design note `E09-design.md` §12, §17.

- 2026-11-04 (the adventure lane, E08 T94a, `adventure/e08-t94a`; **your M4 T0 request (2), for the random dwellings**): a random dwelling not tied to a town (216 to 218) resolves when the game is built (the setup stream, before every other draw of the static map): its `ObjectView::object_type` is the drawn dwelling type, its `anchor` the original's moved one (the type's shift: only the Angel Portal's, 1; it may lie one column past the map's right edge, x == width, where only its free cell is) and `blocked`/`visitable` the type's footprint, its `owner` the map's; nothing tells a viewer it was random. One tied to a town stays an untyped blocker until E09 (ADV-STUB-13).

- 2026-11-02 (the battle lane, E26 T5; for a computer side in your battles, when you add one):
  call the fair system actor `h3_battle_ai::choose_fair` by default (ADR-0027 point 4 as
  amended; the user, AI-Q10), the all-seeing `choose` only as a game's option.

- 2026-10-23 (the client lane, E17 M3 T9c, at the split): moved here from the client lane's
  inbox, the adventure lane's entry of 2026-10-21 (E08 T30, decision 65, ADR-0017 point 6 amended
  in #353; for the hot-seat client, E24 M5): **a level-up holds the game.**
  While a hero's level-up with two offers is open, the engine accepts no command but its owner's
  answer (`h3_game::GameState::waiting_for` names the owner; `level_up(owner)`, or the owner's
  `GameObservation.decision` as `DecisionView::LevelUp`, gives the hero, level, primary skill and
  the two offers; `Answer::First`/`Second` answer it). A battle's defender that won answers it
  outside its turn. The user's requirement for hot seat: when the player who must act changes,
  show a handover screen that hides everything (map, hero list, the dialog) until that player
  confirms it is in control, then the level-up dialog alone, and hand back to the player whose
  turn runs the same way, so no one sees another player's view.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
