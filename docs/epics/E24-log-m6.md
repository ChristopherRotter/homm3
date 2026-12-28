# E24 log, M6: done tasks in full

The full record of E24 M6's tasks (the hero's screens; the sub-lane `map-client-sub1`, beside the lane's
[`E24-log.md`](E24-log.md): `docs/08-work-process.md`, "Sub-lanes"). **Not start-of-session
reading:** the epic file's M6 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M6 T0 — M6 refined with the user (2026-12-04)

On `map-client/e24-m6-t0`, stacked on the lane's `map-client/e24-sub-lanes` (#1398; the
sub-lanes' definition `shared/sub-lanes`, #1397), `master` at c655b07. Docs only; nothing built
or captured; the original's data not staged.

- **The plan before it** (the user, the same session): the lane keeps M5's rest, then M8; M6 runs
  on `map-client-sub1`, M7 on `map-client-sub2`. Its frictions told to the user and handled in
  the docs (the epic's "The parallel plan"): the dialogs both M6 and M7 show, the unrefined
  milestones, the one-agent rule, the files every agent appended to, M8's session underneath, the
  user's checks.
- **Read for the proposal:** `h3_map_view::notice` (the windows play closes with a notice: the
  hero screen, the spell book, a hire, a Shipyard, a market, an Altar, a Hill Fort, a meeting, an
  army dialog, and the unplaced University, map Tavern, garrison's exchange, kingdom overview,
  quest log, adventure options); `h3-protocol`'s `wire::game` (`Decision`'s windows, `Manage`:
  the army's moves, split and dismissal, formation, tactics, artifacts, combinations, Dismiss;
  `GameCommand::Cast`, E08 done with increment 15); `docs/exe/map.toml`'s readings of these
  screens (`hero_screen_proc` 0x4DD2D0, `split_dialog` 0x449E90, `creature_dialog` 0x4C6C50,
  `meeting_exchange_screen` 0x4AADF0, the Hill Fort's, `visit_shipyard`, `map_tavern_hire`);
  the client lane's `h3_view::book` (the battle's spell book; "the adventure map's book" not
  modelled) and `h3_view::stats` (the creature dialog's procedure 0x5F4850); MCL-Q61, Q65, Q66
  (the facts the hero screen lacks); the lane inbox's notes for M6.
- **The user's answers** (four questions, each the recommendation): the scope (the sketch plus a
  University, a map Tavern and a garrison's exchange; the kingdom overview, the quest log and the
  adventure options unplaced); the battle's book and creature dialog moved into `h3-ui` with the
  client lane (`cross-lane`, consented); the hero's facts added to the engine's view by this
  sub-lane (`cross-lane` into the adventure and server lanes' paths, consented: MCL-Q61, Q65,
  Q66 answered (a)); the dialogs the town shares first (T1 the army's parts, T2 the recruit
  dialog, T3 the hero screen, T4 the meeting and a garrison's exchange, T5 the book and the
  casts, T6 the other visit windows, T7 a whole game, T8 the closure), the parallel plan's owner
  of the shared dialogs confirmed.
- **Recorded and compared as M5** and the exit (the epic's M6 section): not asked, M5's way kept.
- **Handed on:** the lane inbox's eight entries for M6 (E09 T70's creature Upgrade, E10 T10b2's
  dismissal, E09 T59b1's University, E09 T58b's market, E08 T142a, T143a and T143b's casts, E08
  T134a's Altar) moved verbatim into this sub-lane's inbox; E08 T137b's (the Prison, the Market
  of Time, the cast) and T114b's (the garrison's popup) stay in the lane's, the map's.

### M6 T1a — the creature dialog and one message box in `h3-ui` (2026-12-04)

On `map-client/e24-m6-t1a`, `master` at 0a22a18; `cross-lane` into the client lane's `h3-view`
(the consent of T0) and the common `h3-ui`. No map window yet; both viewers' behaviour unchanged.

- **T1's cut** (the user, at its start): T1a the move (this task), T1b the creature dialog on the
  map with its Dismiss and Upgrade and the split dialog, T1c the army dialog and a mine's Leave
  Guards (the sub-lane's queue). The message box under the creature dialog: **made one** (the
  user's choice over growing the map's copy by what the dialog needs and leaving the battle's
  boxes on their own).
- **One message box** (`h3_ui::message`): the map's copy (E24 M4 T1a, grown with the choices at
  M4 T2b2) took back the battle's popup (style 4: 128 wide at least, no buttons nor their room),
  its one picture (`layout`'s `picture`, the ids `PICTURE`), its frame colours by the acting side
  (`framed`, CLT-Q28 (2)), its public `frame` (the battle's and the shell's own frames) and the
  layout's three fields (`spell_pictures`, `resources`, `cursor`: the map's `[message]` names them
  too); its buttons run on `h3_ui::input` (decision 20) as the battle's did, so two of the map's
  copy's ways changed, neither of which play used: a button the mouse holds is never let go by
  `let_go(None)` (its own loop drops the right press), and a click draws its button up first.
  `layout` takes the battle's signature (the map's two callers pass `None`); `h3_view::message` is
  its re-export; the battle's tests joined the map's (the picture, the popup, the colours).
- **The creature dialog** (`h3_ui::stats`): `h3_view::stats` with `describe` and its tests moved
  whole, its imports the crate's own; `h3_view::stats` its re-export, so the battle client's paths
  (`h3_view::stats::…`, `h3_view::message::…`) and the shell's compile unchanged.
- **Checked:** the client workspace's tests (2 407, all passing after the boxes' merge);
  `clients/scripts/check.sh` after the move (fmt, clippy, doc tests, deny, coverage 100 % with its
  exclusions, ci paths); the battle's `h3drive.py drawn` (270 sequences and situations, none not
  the same) and the map's `h3map.py drawn` (56 situations and every sequence and scripted game,
  none not the same: the choice boxes and End Turn's question among them), the engine's `h3` and
  `h3-server` of `master` for the scripted ones. Nothing captured under Wine (no frame changed).

### M6 T1b1, part one — the facts and the map's creature dialog (2026-12-04)

On `map-client/e24-m6-t1b1` (two workers: the engine's facts, the client's builder), `master`
merged at 734b691; `cross-lane` into the adventure, server, ai, battle and client lanes. No window
in play yet (no host until T1c and T3); the recordings are part two.

- **T1b's cut** (the user, at its start): T1b1 the creature dialog **with its facts** (one task
  over the agent's three-way cut), T1b2 the split dialog; both recorded over the original's hero
  screen, the host masked (over building T1c's army dialog first). Then (17:54) **`cross-lane`
  into the ai and battle lanes to avoid duplicated derivations**.
- **The reading** (design §6.1): `creature_dialog_create` 0x5F3B50 whole, `hero_bonuses_to_stack`
  0x4E6120 whole (the specialty's division whole, `idiv` 0x4E62B4: the engine's whole steps
  stand), the Dismiss button 0x5F6D50, the hero screen's call (119, 20; Dismiss for an army of
  more than one stack, not view-only).
- **The engine's facts** (GAM-HER-004, GAM-HER-005): `h3_game::hero_facts` (`facts.rs`) gives an
  own hero's morale and luck effects with their sources (`derive_battle_hero` with its battle
  bonuses on the map) and each stack's numbers with the hero (`h3_battle::stack_stats`, the
  battle's `Stack::new` statistics made public, unchanged) and its morale and luck on the map (no
  town, no ground; the computer's private port of `army_stack_morale`, `army_stack_luck` and
  `stack_base_morale` moved there unchanged, the computer calling it; its tests, the golden
  replays and the bot reports unchanged). `observe` fills `HeroInfo::facts` for the owner's own
  heroes; **protocol v108** (after #1408's v105, #1411's v106 and #1415's v107); a fold keeps them as they were
  (`MCL-STUB-100`; the fold gate's part "hero facts" under it). The battle lane's inbox: the
  Hourglass's cap before the Halflings' minimum on the map, after it in the battle (theirs to
  check).
- **The dialog** (`h3_ui::stats::Form::Map`): no health left line, Upgrade (74, 236) and Dismiss
  (19, 236) on `Box46x32.pcx`, disabled Upgrade by `shown.states`, the ability text only without
  either, the status line last; the map's `[stats]` layout. `h3_map_view::creature`: `of` builds
  `Stats` from the view's facts, the rules, the battle's asset tables and the catalogues
  (`KEYS`, the `creature-ability` family; `stats.dismiss` = GENRLTXT 13 added to the common
  catalogue); `open` drives the dialog and its Dismiss question, answering
  `Manage::Army { ArmyCommand::Dismiss }`; the descriptions' sources shared with the battle client
  in `h3_view::account` (`hero_list`, `with_grail`, the Alliance's join, the army's alignments,
  undead and minimums), the battle's captures unchanged. `h3-map-view` now depends on `h3-view`
  and `h3-content`. The hot seat's `facts` reads them from `observe` (the fold's are stale).
- **Provisional until part two's recordings:** the name by the stack's count, the picture's DEF
  (the battle's tables), the B DEFs' frames on the map (CLT-Q36); left to the hosts: the
  creature's animation, the buttons disabled for a player not human at this computer.
- **Checked:** root: check-arch, check-rules, check-stubs, check-docs, check-exe-map, check-lane
  `--cross-lane`, clippy, the changed crates' tests and coverage (100 %); clients: `check.sh` (all
  gates, coverage 100 %), the battle's `h3drive.py drawn` (270, none changed); after merging
  `master` the workspaces checked and the changed crates' tests run again. **Judgement Day's pinned
  hash moved** with `master`'s #1412 (E10 T15a, the setup's bonus and handicap; the game the same:
  128 commands, day 8): re-pinned to 0xcf678062f09a28e1, the window game run again with
  `h3play.py` (its replay the script's, every view's frames read back exact).

### M6 T1b1, part two — the creature dialog recorded (2026-12-04)

On `map-client/e24-m6-t1b1b` (the whole of part two in one, the user's choice at its start over a
cut in two), no engine change.

- **The situations** (`h3_map_view::situation`): a hero's worn artifacts (`worn`, [slot,
  artifact], beside the spell book) and primary skills (`map_primary`) written in the map, so the
  engine's start and the original's hold them alike.
- **Ours** (`h3-map-view creature`, `h3_map_client::creature`): the situation's map begun by the
  engine in-process (the repository's packs, Complete's, faithful), Red's facts observed, the
  dialog opened as the hero screen opens it (modal, Dismiss for more than one stack; or held), at
  most one input (the Dismiss clicked after its hover, or morale's or luck's description held),
  drawn alone at the creature's group and frame given; its boxes printed.
- **The harness** (`h3map.py creature`, the runbook's "The creature dialog"; `drawn` runs its
  `--drawn`): Red's one hero's hero screen, the frozen clock, the slot clicked twice or held right,
  the pointer parked off it, the frozen clock stepped after each input (TRAPS: the cursor), the
  boxes and the creature's frame read; the pixels inside the boxes compared.
- **Recorded:** eight recordings (`clients/map/creature/set.toml`), all 0 differing, each run
  twice (`army` again after its Beholder became one). Design §6.1, "Recorded".
- **Settled:** the name the record's plural for any count (0x5F3D44, MCL-Q200 asked: recommended
  the count's form in the client's profile), built as the original's; the picture's DEF and the B
  DEFs' frames as provisioned. `h3_map_view::creature`'s provisional mark lifted.
- **Checked:** clients `check.sh`; the map's `h3map.py drawn` (no change but the new recordings);
  `test_h3map` (the entries, the digests).


### M6 T1b2 — the split dialog (2026-12-05)

On `map-client/e24-m6-t1b2` (the whole of T1b2 in one, the user's choice at its start over a cut
in two: read and built, then recorded), no engine change.

- **Read** (design §6.2; `docs/exe/map.toml`): `split_dialog_create` 0x449790 whole (now read),
  its procedure `split_dialog_proc` 0x44A180 and the bar's callback `split_dialog_scrolled`
  0x4496C0 (both new), `split_dialog` 0x449E90 again; the edit's set text 0x5BB950 (the caret to
  the end) and `edit_key`'s tail (every key it takes becomes 0x200/0xC).
- **Ours:** `h3_ui::split` (common, additive: the dialog's items, its bar, its two edits, its OK
  and Cancel; `Split::keep` the bounds) and `h3_ui::edit::Edit::set_text`; `h3_map_view::split`
  (`of`, `open`, `Open::command`: the OK's counts as the engine's `Move` or `Split`); the layout's
  `[split]`; the keys `split.title` and `split.cancel` (GENRLTXT 257, 258); `h3-map-view split`
  (`h3_map_client::split`, the game begun by `creature::begin`, now shared with `creature`).
- **The harness** (`h3map.py split`, the runbook's "The split dialog"; `drawn` runs its
  `--drawn`): the slot selected, the split button, the target clicked; the inputs (hover, click,
  press, move, release, type, key) with the frozen clock stepped after each; a kept pointer's
  cursor masked; once closed the hero's army compared.
- **Recorded:** fifteen recordings (`clients/map/split/set.toml`), all exact at the first round,
  recorded again with `--record`. Design §6.2, "Recorded".
- **Checked:** clients `check.sh` with the originals; `h3map.py drawn`; `test_h3map`.

### M6 T1c1 — the army dialog drawn and recorded as it opens (2026-12-05)

On `map-client/e24-m6-t1c1`. T1c cut by the user at its start into **T1c1** (the dialog read,
drawn and recorded as it opens, with its hover, select and Split's mode) and **T1c2** (its moves
as the engine's commands, the OK's close, the dialog in play), after checking its overlap with
M7 T2b (the garrison bars, `map-client-sub2`'s, built at the same time: the user, "work around
it"). The bars are sub2's `h3_map_view::garrison` (their branch merged in, then `master` once
#1443 merged); the selection's frames are added to it (`garrison::frames`: their note, whoever
comes first; sub2's inbox told). The user's consent (`cross-lane`): one
word, TCOMMAND, in the client lane's `the_committed_catalogue_parses`. No engine change.

- **Read** (design §6.3; `docs/exe/map.toml`): `garrison_dialog_create` 0x5CE830 whole (its 60
  items: the place (125, 102), the fixed ids, no upper portrait), `army_full_dialog_create`
  0x5D0B40 (the title), `garrison_dialog_hover` 0x5D05F0 and `garrison_dialog_proc` 0x5D0910 whole,
  `town_garrison_hover` 0x5C7400 and `town_garrison_hover_other` 0x5C8080 for their texts,
  `town_garrison_click`'s select. Two oddities (MCL-Q201): the portrait writes no text; the OK's
  hover tests the town's Exit.
- **Ours:** `garrison::frames` (`Selection`, `Place`); `h3_map_view::army` (`layout`, `Open`, `of`, `open`; `[army]` in the layout; the keys
  `map.army.title.*` and `map.garrison.hint.*`, TCOMMAND's records); `h3-map-view army`
  (`h3_map_client::army`; `creature::begin` now reads the game's templates for a situation's
  objects).
- **The harness** (`h3map.py army`, the runbook's "The army dialog"; `drawn` runs its
  `--drawn`): the hero stepped by the arrow key, an event's box closed by Enter, the inputs with
  the frozen clock stepped after each; `--original` for the original's screens alone.
- **Recorded:** twenty-five recordings (`clients/map/army/set.toml`), all exact at the first
  round once ours was given the parked pointer's hover; recorded again with `--record`. Design
  §6.3, "Recorded".
- **Checked:** clients `check.sh` with the originals; `h3map.py drawn`; `test_h3map`.

### M6 T1c2 — the army dialog's moves and the dialog in play (2026-12-05)

On `map-client/e24-m6-t1c2`. The user's choice at its start: the whole of T1c2 at once (asked
between two and three pieces). No engine change: the engine's `Manage` (`Move`, `Split`,
`Dismiss` on `ArmyRef::Hero` and `Group`) and `Decision::ArmyDialog`'s `Close` were there.

- **Read** (design §6.3; `docs/exe/map.toml`): `town_garrison_click` 0x5D4C10's modes 1 to 5
  whole (view with its Dismiss's rule, merge, `army_swap_slots`, the hero screen, split with the
  bars' flags; every mode's common end), `garrison_dialog_proc`'s right press, `split_dialog`'s
  bounds (MCL-Q202: the target's last stack bounds the source too), `creature_dialog` with no hero
  and no town (no Alliance flag).
- **Ours:** `h3_map_view::army`'s clicks (`Answer::Command` the engine's `Move`, `Answer::Open`
  with `Opening::Creature`, `Split`, `Hero`; `Child` over the dialog, `army::child` with a `Kit`,
  `Open::give`, `Open::refresh` and `army::again`; the right press; the keys and typed text routed
  to the window over it); `h3_map_view::creature` takes the group's stacks (`At`, `Whose::Group`:
  the creature's own numbers, the engine's `base_morale` and `stack_morale`, `stack_luck` of none)
  and `h3_map_view::split` two slots of either army with the flags (`Shared`, `bounds`).
  `h3-map-view army` plays each command in-process, the OK the decision's `Close` (the armies
  listed), `step` walks the hero after it.
- **In play** (`crate::army_play`; `MCL-STUB-7` narrowed): the visit's question for the decision
  is the host's window (`timeline::Question::window`: no box, its OK's answer asked at once, the
  map still until the answer); the window hosts the dialog over the map (`dialogs::host`), its
  assets decoded before its first frame, each move the session's new `manage` (the engine's view
  after it, `Session::view`), then the notice's `Close`; the hero's army in the status window as
  the engine projects it after the close (`Gain::emptied`, and the record's `StackChanged` with no
  stack now an emptied slot). The hero screen's notice for the portrait. Not built:
  a right press over the creature dialog it opens (`MCL-STUB-101`), Split's hotkey.
- **The harness** (`h3map.py army`; the runbook's "The army dialog"): `press`, `move`, `release`,
  `rpress`, `rrelease`, `type`, `key`, `step`; the topmost box's items; a window over the dialog
  compared inside its box, the creature's picture at the original's frame (`drawn.txt`'s fifth
  field); `closed` entries compared by the armies after (the hero's, an own mine's guards).
- **Recorded:** twenty-two recordings more (`clients/map/army/set.toml`: moves in and across the
  bars, the split dialog opened, typed, OK'd, cancelled, a merge, the last stack's split, the
  creature dialog of each bar with and without its Dismiss, its question and its yes, held by
  the right button, two closes compared by their armies, the guards left and the mine walked off
  and on again), each **exact at the first round**; their digests written from the kept captures
  (ours drawn again, checked pixel for pixel inside its boxes, the creature's frame found among
  group 2's). Forty-seven recordings `same` under `--drawn`.
- **Tests:** the dialog's unit tests are integration tests now (`tests/army_open.rs`; the windows
  over it with the engine's sources in `tests/army.rs`): the coverage gate counts the library's
  two builds apart (TRAPS); the clicks keep their slots in the hover's `Click`, `creature::of` and
  `split::of` take `At` and `Shared` (no generic instantiations).
- **Play:** `h3play.py run` on `army-guards`' map (Red's turn's cover closed, the hero up onto
  its mine, the Archers left, OK, walked off and on again): two army dialogs hosted, the move
  taken by the engine, the headless check 85 of 85; the dialog's pixels inside its box exact
  against the original's `move-up` and `guards-again` captures; the status window without the
  Archers after the close.

### M6 T2a — the recruit dialog read, drawn and recorded (2026-12-05)

On `map-client/e24-m6-t2a`. T2 cut by the user at its start into **T2a** (the dialog read whole
but for the purchase, drawn and recorded as it opens with its controls) and **T2b** (the purchase
as the engine's answers, the dialog in play, the War Machine Factory: the user's choice to take it
in T2). No engine change: the engine's `Decision::Hire` (`HireSeen`, `HireCreature`) was there.
`master`'s Clients build was broken by #1456's test against #1450 (sub2's #1458 fixes it: merged
in).

- **Read** (design §6.4; `docs/exe/map.toml`): `recruit_dialog_show` 0x54FEA0,
  `recruit_window_create` 0x54E850 (its 29 items and the cards' x by their count; a reader's
  table), `recruit_card_create` 0x54FB90, `recruit_bar_scrolled` 0x54E800,
  `recruit_dialog_select` 0x5503A0 whole, `recruit_dialog_proc` 0x550940 but for the purchase (the
  idle tick, the edit, the cards, Max, the hover's hints), the hints' table 0x6A7558
  (`help_text_load`'s records 553 to 555); `creature_type_dialog_create` 0x5F4210 named from its
  callers (not read).
- **Ours:** `h3_ui::recruit` (common, additive; `message::outline_in`, `message::Open::key_on`);
  `h3_map_view::recruit` (`hire`, `of`, `open`); the layout's `[recruit]`; the keys
  `map.recruit.*` (GENRLTXT 17, 347, 466, 467, `Help.txt` 553 to 555, the title the executable's
  "%s %s"); `h3-map-view recruit` (`crate::recruit`; `army::step` and `stepped` shared);
  `creature::begin` takes the engine's difficulty from the situation's `resources`.
- **The harness** (`h3map.py recruit`, the runbook's "The recruit dialog"; `drawn` runs its
  `--drawn`): the hero stepped, the hire question accepted by Enter, the inputs with the frozen
  clock stepped after each, each card's creature's group and frame read and given to ours.
- **Recorded:** eighteen recordings (`clients/map/recruit/set.toml`), each exact; two after
  fixes: the hover takes the item that takes the mouse (the disabled Recruit shows no hint), a
  disabled bar is darkened. Design §6.4, "Recorded".
- **Checked:** clients `check.sh` with the originals; `h3map.py drawn`; `test_h3map`.

### M6 T2b — the purchase, the dialog in play and the other sources (2026-12-05)

On `map-client/e24-m6-t2b`. Taken whole (the user's choice at its start). No engine change: the
engine's `Decision::Hire`, `HireAnswer::Buy`/`Close`, the War Machine Factory's and the Refugee
Camp's sources were there.

- **Read** (design §6.4; `docs/exe/map.toml`): `recruit_dialog_proc`'s purchase whole (0x550AF2
  to 0x550E1B: the war machine's backpack test and artifact, `army_can_take`'s no-room box
  GENRLTXT 426 by the amount's singular or plural, 18 for a town's (+0x9C), the payment, the count
  lowered, the close of one creature or of a town's dialog (+0x48 98), the refresh of several);
  `creature_type_dialog_create` 0x5F4210 whole (no count, no morale and luck). MCL-Q203 (the
  backpack test the engine lacks; the adventure lane's inbox told).
- **Ours:** `h3_ui::recruit::Open::again`, `h3_ui::stats::Form::Type` (common, additive);
  `h3_map_view::recruit::Open` (the dialog with its children, `Answer::Command`, `Open::after`,
  `child`, `Kit`, `no_room_box`, `no_room`), `creature::of_type`, `open_type`, `TYPE_AT`; the hire
  questions asked in play (`engine::visits::opened`: a dwelling's `Ask::Hire`, `asks::Recruit`'s
  `Four`, `Camp`, `Factory`, ADVEVENT 36, 112, 157; `engine::Creatures::decision` numbers the
  hire's creatures; `Notice::of` no longer notices a hire question); the dialog hosted in play
  (`h3_map_client::recruit_play`, `dialogs::Dialog::report`, `window.rs`' `HostedWindow`, the
  hero's army and the treasury's change after it); `h3-map-view recruit` plays the answers
  in-process; the situation's `teams_in_map` (the engine's teams from the map); the keys
  `map.recruit.no-room`, `-garrison`, `map.ask.hire-four`, `-camp`, `-factory`.
- **The harness** (`h3map.py recruit`, the runbook's "The recruit dialog"): `rpress`, `rrelease`,
  `ok`; a window over the dialog compared inside its box, the creature dialog's picture read
  (`--type-shown`); `closed` entries compared by the hero's army and the treasury; `camp` entries
  write the engine's creature into the original's game (`h3mem.write_camp`); the cards' frames
  read from the dialog under a window (`h3mem.dialog_items(shown)`).
- **Recorded:** twenty-one recordings more (`clients/map/recruit/set.toml`), each exact at the
  first round but one (the ally's situation needed an enemy: TRAPS): purchases closed and open,
  Enter with no amount (nothing: the original's 0x550B04 close is reached by nothing), Cancel and Escape, the
  no-room box (plural, singular, its OK), the creature dialog modal and held, an Angel's gem paid,
  the War Machine Factory (open, bought, closed), a Refugee Camp (open, bought), an ally's
  read-only dialog. The eighteen of T2a unchanged.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (the dialog for a town's dwelling, the town's close after any
  purchase), the adventure lane's (MCL-Q203).
- **Play:** `h3play.py run` on the Golem Factory's, the War Machine Factory's and the Refugee
  Camp's maps (the harness's, gzipped): the cover closed, the hero up onto the source, its question
  (ADVEVENT 36, 157, 112) accepted, the dialog hosted, a purchase taken, Escape's close; the
  status window's army and the resource bar after it (the hire and the army read from the
  engine's projection: the seat's fold carries neither, TRAPS); the headless check exact.
- **Checked:** clients `check.sh` with the originals; `h3map.py drawn`; `test_h3map`.


### M6 T3a — the hero's facts in the engine's view (2026-12-06)

On `map-client/e24-m6-t3a`; `cross-lane` into the adventure, server, town, ai and client lanes'
paths (the user's consent at M6 T0). One worker for the client's play.

- **T3's cut** (the user, at its start): T3a the facts **whole** (over the agent's cut of the
  totals and the offers' levels first, the looks next), T3b the screen drawn, T3c its actions;
  then **the looks as a public table** in the observation (over a field of `HeroInfo` with a
  fold's gap, and over an index on the events): `GameEvent` and `AdventureEventKind` are `Copy`,
  so `HeroSighted` cannot bring a name.
- **The engine** (design-m6 §6.5): `h3_game::looks` (`HeroLook`, `HeroLooks`, GAM-HER-006),
  `HeroDetailsSetup::look`, `GameSetup::hero_looks`, kept in the progression (**game state hash
  v47**), `GameObservation::hero_looks` (shared); the import's bodies' names and portraits and
  SoD's disposed heroes' (**map import v33**); `HeroFacts::primary`, `morale`, `luck`, `mana_max`
  (GAM-HER-004); `h3_heroes::offered_level`, `LevelUpView::levels`, `LevelUpOpened`'s `levels`
  (HER-LVL-005); **protocol v114** (the wire's `HeroLooks`, its mapping and fold, their tests).
  The 169 adventure replays re-recorded from their own commands (only hash and version lines
  moved); the server's record tests' pinned hashes; the bot reports untouched (they record the
  adventure part's hash).
- **The client** (the worker; design-m6 §6.5's last bullet, *provisional*): play names a hero and
  draws its portrait by the view's looks (the engine's tables, a by-type map of the names for the
  painter), the status window from `HeroFacts` (read through the host after each reply), an
  offer's level from the event; `artifact_skills`, `[map.level_up]`'s morale and luck and
  `finds::max_mana` kept for the test tooling alone. Left: a hero's automatic level (one offer or
  none) after a battle shows its new Leadership's morale only from the next view.
- **Recorded:** `h3map.py engine`: `engine-start-town` and `engine-start-hover` exact (MCL-Q36's
  157 pixels gone; `engine-start-owners` 35 pixels, its gold alone), their expectations in
  `set.toml`; `drawn`: every situation, sequence and scripted game the same but `battle-won`,
  `battle-mine`, `battle-retreat`, `battle-mine-retreat` (Mephala's Basic Leadership under the
  battle's fades): captured again under Wine, their frames exact where MCL-Q36's 157, 151 and 124
  pixels stood, the rest as recorded; their counts recorded, `drawn --record`. MCL-Q36 answered.
  Judgement Day's pinned hash re-pinned to 0x8544bc6f2ae8484f (128 commands, day 8).
- **Checked:** root: check-arch, check-rules, check-stubs, check-docs, check-exe-map, check-lane
  `--cross-lane`, clippy, the changed crates' tests (`h3-heroes`, `h3-game`, `h3-map`,
  `h3-protocol`, `h3-server`, `h3-sim`, `h3-files`, `h3-cli` with the golden replays); clients:
  `check.sh` with the originals (all gates, coverage 100 %), `h3map.py drawn`.

### M6 T3b1 — the hero screen's still (2026-12-06)

On `map-client/e24-m6-t3b1`. T3b cut by the user at its start into **T3b1** (the screen drawn as
it opens, every item) and **T3b2** (the mouse: the status line and the boxes). No engine change:
the view held every fact but the Catapult (MCL-Q204).

- **Read** (design §6.6; `docs/exe/map.toml`): `hero_screen_create` 0x4DE710 whole (its 138 items
  in a reader sub-agent's table), `hero_screen_refresh` 0x4E1A50 whole with `hero_screen_list_slot`
  0x4E1600, `hero_screen_army` 0x4D97F0, `hero_screen_worn` 0x4DAF90 and `hero_screen_backpack`
  0x4DB1F0 (a second reader's), `hero_screen_redraw_stats` 0x4E16D0, `hero_screen_show` 0x4E1800
  to the refresh; the labels' path `dialog_static_texts_load` 0x5FF960 and `_set` 0x5FFA30 (the
  table 0x68C710 from `jktext.txt`).
- **Ours:** `h3_map_view::hero` (`of` from the view, `layout` with the refresh's states); the
  layout's `[hero]` (its 19 positions by the rules' slot and rank); the keys `map.hero.level`,
  `.number`, `.mana` and the family `hero-screen` (JKTEXT 1 to 9: a family, so the client lane's
  pinned table list is unchanged); the families `hero-specialty` and `hero-screen` listed by the
  map viewer; `h3-map-view hero` (`crate::hero`); the situation's `map_secondary`, `backpack` and
  `tight`.
- **The harness** (`h3map.py hero`, the runbook's "The hero screen"; `drawn` runs its `--drawn`):
  the hero opened from the map or the list, the clock frozen, the pointer parked; a `tight` hero
  written into the original's record (ADV-QUIRK-8).
- **Recorded:** nine recordings (`clients/map/hero/set.toml`), each exact. Before: seven differed
  by the Catapult alone (850 pixels: MCL-Q204, the situations now give it), and all by the
  experience (a new game draws it: the situations give it); `skills` by its formation (the
  original resets a map's tight hero, ADV-QUIRK-8: the harness's write). The combination's locks
  agree with the original's on a map-given Angelic Alliance.
- **Checked:** clients `check.sh --no-coverage` with the originals; `cargo llvm-cov` of
  `h3-map-view`; `h3map.py hero --drawn`; `test_h3map`; the scoped verify.

### M6 T3b2a — the hero screen's status line (2026-12-06)

On `map-client/e24-m6-t3b2a`. T3b2 cut by the user at its start into **T3b2a** (the status line)
and **T3b2b** (the presses' boxes); MCL-Q204 answered (a) by the user: the engine's Catapult a
task of its own, T3b3, before T3c. The HEROSCRN keys `cross-lane` by one word in the client
lane's pinned table list (the user's consent; the client lane's inbox told).

- **Read** (design §6.7; `docs/exe/map.toml`): `hero_screen_hover` 0x4DB660 whole, the top of
  `hero_screen_proc` 0x4DD2D0 that calls it, `heroscrn_load` 0x5B97C0 (HeroScrn.txt's 33 records
  at 0x6A8014), and how the window names a mouse move's item (`dialog_item_message` 0x5FE4F0 type
  4: the flag 2 alone, neither hidden nor 0x1000-disabled tested).
- **Ours:** `h3_map_view::hero::hint` and `hero::Open` (`moved`, `item_at` by `Dialog::item_at`,
  `status`); `Screen` gained `class`, `names` (the stacks' singular names), `artifacts` (none at a
  lock) and `knows_tactics` beside `tactics` (the flag); the keys `map.hero.hint.*` (contexts for
  morale, luck, the formation and Tactics) and `map.hero.creatures` (GENRLTXT 44); `h3-map-view
  hero --input hover:<x>,<y>` printing `status <text>`.
- **The harness:** `h3map.py hero`'s `inputs` (`hover:<x>,<y>` from the screen's corner) and
  `pointer` (`park`, `keep` with the cursor's square masked).
- **Recorded:** thirty-one `hover-*` recordings exact, then all forty again. One differed first:
  over the disabled Tactics of a hero without the skill the original says "Disable Tactics
  formation", a new hero's flag being on in both games and the hover reading it alone (the
  `Screen` kept it only with the skill: split into `knows_tactics` and `tactics`). The disabled
  Dismiss, Tactics and Split take the hover, as the army dialog's Split (the trap made precise).
- **Checked:** clients `check.sh` with the originals; `h3map.py drawn` for the hero screen; the
  scoped verify.

### M6 T3b2b1 — the hero screen's own boxes (2026-12-07)

On `map-client/e24-m6-t3b2b1`. T3b2b cut by the user at its start into **T3b2b1** (the hero's own
boxes: the primary skills', the specialty's, the experience's, the spell points', morale's and
luck's, the secondary skills') and **T3b2b2** (the things' boxes: the portrait's biography, an
artifact's description, the buttons' right-press texts, the army's creature dialog, the kingdom
list's hero popup).

- **Read** (design §6.8; `docs/exe/map.toml`): `hero_screen_proc` 0x4DD2D0's press branch (the
  left button's 0x200/12 and the right's 14, the style 4 by the message's flag 0x200) and its
  cases for the hero's own items, the portrait's and the buttons' and the kingdom list's (for
  T3b2b2), `hero_primary_skill_box` 0x4D9990, `hero_morale_box` 0x4F32A0 and `hero_luck_box`
  0x4F3540 whole (named), `primary_skill_descriptions` 0x6A7540 (ARRAYTXT 2 to 5), `message_box`'s
  place: a primary skill's, morale's and luck's box at y 28, centred across.
- **Ours:** `h3_map_view::hero::told` (`Told`: the text, the picture by type and subtype, the top)
  and `hero::Open::press` (the next move writes the status line again); `Screen` gained the level
  and the next level's experience (`h3_heroes::experience_for`: `h3-heroes` a new dependency of
  `h3-map-view`), morale's and luck's lists (`creature::hero_list`, shared with the creature
  dialog) and each skill's number and level; `h3_ui::stats::describe::hero_morale` and
  `hero_luck` (common, additive); the keys `map.hero.box.*` (ARRAYTXT 2 to 5, GENRLTXT 3 and 206)
  and the families `hero-specialty-text` (HeroSpec's third column) and `secondary-skill-text`
  (SSTRAITS' columns 1 to 3), raw; `h3-map-view hero --input click:<x>,<y>` and
  `rpress:<x>,<y>`, the box laid out over the screen (`message::told`, `finds::picture`,
  `place_at`).
- **The harness:** `h3map.py hero`'s presses last (`click`, its OK box, the pointer parked
  after it; `rpress`, held to the capture), the box waited for and compared beside the screen's.
- **Recorded:** twenty `box-*` recordings, every one exact at its first run: each primary skill
  left and held (a value above 99 and Power 0 shown by the caption as the stats show them), the
  specialty, the experience and the spell points by their pictures and texts, good and neutral
  morale and luck (no situation's hero has a bad one), a skill's picture, lower and upper line,
  and a place past the skills (no box). All sixty hero recordings drawn the same.
- **Checked:** clients `check.sh` with the originals; `creature --drawn` and `army --drawn` the
  same after the hero list's move; the scoped verify.

### M6 T3b2b2 — the hero screen's things' boxes (2026-12-07)

On `map-client/e24-m6-t3b2b2`. Taken whole at its start (the user's choice over a cut before the
hero quick view).

- **Read** (design §6.9; `docs/exe/map.toml`): `hero_screen_proc` 0x4DD2D0's press cases for the
  portrait, the worn positions, the backpack, the army slots, the kingdom list and the buttons;
  `artifact_box` 0x4D9A00 and `artifact_bits_any` 0x4E64C0 (named), `artifact_description_text`
  0x4DB3E0 and `combination_assemble_prompt` 0x4D9CC0 whole, `hero_displayed_army` 0x52EAD0
  whole (the hero quick view's layout); `def_button_message`'s right press (a disabled button
  tells its text); the town screen holds the same quick view at (320, 370).
- **Ours:** `h3_map_view::hero::pressed` (`Pressed`: a `Told` box, a yes/no question among them,
  the army's creature dialog, a listed hero's quick view) over `hero::told` (the portrait's
  biography added: the type's when the name is its type's, else the name) and
  `hero::Open::press` with the button; `hero::artifact_text` and `artifact_box` (a scroll's
  spell's name and picture); `Screen` gained the biography's type, the worn and carried scrolls'
  spells, SoD's questions (`Ask`: a combination's disassembly, a part's assembly with every part
  worn) and the listed heroes' quick views (`Quick`); `status::hero_quick_view` (the status
  window's hero with the army packed, in the owner's colours) on the layout's
  `[hero_quick_view]`; the families `hero-biography` and `artifact-text` (raw), the keys
  `map.hero.box.button` (Help.txt 295's second text, HeroScrn 28 to 32), `catapult` (GENRLTXT
  313), `disassemble` (734), `assemble` (733); `h3-map-view hero`'s presses draw a question's
  yes/no box, the held creature dialog and the quick view. MCL-STUB-102: a map's own biography is
  not in the view.
- **The harness:** `pointer = "keep"` masks the cursor after a right press too: a question's modal
  box shows it, as a press that shows nothing does; only a held popup hides it.
- **Recorded:** thirty `box-*` recordings, every one exact at its first run but one whose
  cursor had to be kept (two new situations, `hero-parts` and `hero-kingdom`): the biography left,
  held and renamed; worn artifacts' descriptions (a helm, a war machine, the fifth misc, the
  Catapult, the Spell Book), the Catapult's left box, an empty position; the backpack's first and
  fifth; the disassembly's and both parts' assembly questions, a part alone; two stacks' creature
  dialogs held, an empty slot; the list's first hero's, a renamed hero's quick view ("12k", the
  skills' bounds), the shown hero's own row (the frame over it takes the press: nothing), a row
  past the heroes; the six buttons' texts (disabled ones too) and Exit (nothing). A scroll is not
  recorded (a map gives a hero no scroll's spell). All ninety hero recordings drawn the same;
  `creature --drawn` and `army --drawn` the same.

### M6 T3b3 — every hero's Catapult in the engine (2026-12-07)

On `map-client/e24-m6-t3b3`, `cross-lane` (the adventure lane's `h3-game` and `h3-heroes`, the
battle lane's harvester and core pack, the server lane's test, the ai lane's reports; MCL-Q204 (a),
the user's). Taken whole at its start (the user's choice over a cut between the engine and the
recordings); the data **"the same way the other war machines are done"** (the user's answer over
an adventure parameter or a link found by the creature's flag alone).

- **Read** (`docs/exe/map.toml`): `hero_reset` 0x4D8720 writes artifact 3 at worn position 16
  (+0x1AD, 0x4D896D) of every record it resets (`game_reset`: all 156, so a tavern's hero too);
  `load_hero_body` 0x502612 sets a map body's own artifacts' position 16 to the Catapult whatever
  the map gives there, and `placed_hero_setup` 0x4D8B30 equips that list after clearing the
  record's worn positions. VCMI gives every hero one too (GAM-HER-001's source, read at E08).
- **Built:** the harvester's gap-fill links the Catapult's artifact to the Catapult
  (`[[artifacts.war_machines]]`, the `pending: E08-E10` entry gone), so the core's `catapult`
  places it as the Ballista's places its machine (core ruleset hash 0x1fd02fa65de7d89f);
  `h3_heroes::catapult` (a war machine with the catapult flag; `moves` and `lost_war_machine` use
  it); `war_machines` (HER-WAR-001) leaves it out, the siege's Catapult staying the battle's
  (BAT-SIE-009); `h3_game::setup::hero_details` wears each Catapult's artifact
  (`wear_machines` over `catapults`) before the starting army's machines, its artifacts the map's
  own or not, so every placed hero, prisoner, main town's hero, customised type's record and
  tavern record wears it (GAM-HER-001 amended). Game state hash **v48** (the content of the store
  of heroes; the encoding unchanged). Tests: `h3-heroes`' Catapult and its machine left out,
  `h3-map`'s `every_hero_record_wears_the_catapult` on the taverns map; four literals followed.
- **Re-recorded:** the 169 adventure replays from their own commands (hash lines only), the bot
  reports (the `engine` line only); the battle part's hash did not move (battle replays as they
  were); the server's record test's literals.
- **The harness:** a situation's `worn` given empty (`worn = []`) gives the map's own artifacts
  with none worn (the type's war machines off in both games); the hero situations' `[16, 3]`
  gone. All ninety hero recordings drawn the same, and recorded again exact under Wine.
- **The speed gate** (CI's first run: the day starts up to +22 %): every new record scanned the
  creatures for the Catapult, and every hero's derive walks put the effect-less Catapult into
  their dedupe sets, an allocation per call. Built: the Catapult's artifact is the first that
  places one (`catapult_artifact`: artifact 3 in the packs), worn with the default book in one
  `wearing`; an artifact without effects takes no entry in `worn_types`' and
  `sourced_artifact_effects`' sets; `first_free` skips the slots' count without locks (each
  artifact then holds a position of its own slot). Against `master` in the same sandbox: +0.5 to
  +3.6 % on the day starts (one more worn artifact in each hero's daily walks), random play
  −0.005 %; five workloads re-baselined with the reason (`benches/adventure/`).

### M6 T3c1a — the hero screen's moves and buttons (2026-12-08)

On `map-client/e24-m6-t3c1`. T3c cut by the user at its start into **T3c1** (the screen in play,
its buttons and the army's moves, with the inbox's `judgement-day.window.txt` fix) and **T3c2**
(the artifacts' moves), over three; T3c1 cut again by the user mid-task (the play's half being
code, not recordings) into **T3c1a** (this) and **T3c1b** (the screen in play and the inbox's
fix). No engine change: the engine's `Manage` was there.

- **Read** (design §6.10; `docs/exe/map.toml`): `hero_screen_proc` 0x4DD2D0's click switch and
  its army and kingdom presses, `hero_screen_hover`'s army case, `hero_screen_army` 0x4D97F0 and
  `hero_screen_show` 0x4E1800's close (the dismissal after it). The split mode survives a swap
  (a quirk kept); the refresh after a button keeps the selection and disables Split.
- **Ours:** `h3_map_view::hero::Open` (now `hero/open.rs`): the buttons' input, the selection and
  the split mode, `Answer`, `Opening`, `Child`, `hero::child` with a `Kit`, `Open::refresh` and
  `Open::show`; `hero::hint_selected`; four keys (HEROSCRN 12, 13, 19; GENRLTXT 23); `Screen`'s
  `plurals` and `heroes`. `h3-map-view hero` plays the engine's commands in-process and prints the
  hero's army and flags after; new inputs `sclick:` and `key:`, `--shown`.
- **The harness** (`h3map.py hero`): clicks anywhere, Shift-clicks, keys; the boxes as a stack;
  the modal creature dialog's frame (`drawn.txt`); the original's army and flags after the inputs
  compared with ours'.
- **Recorded:** twenty-one recordings (`hero-army`), each **exact** (0 pixels in every box, the
  army and flags the original's); `tactics-off` first differed in the status line: the hover
  runs again after a button's mouse click (*provisional*, observed). The ninety earlier ones
  `same` under `--drawn`. `MCL-STUB-103` (the Quest Log, unplaced).
- **Tests:** `tests/hero.rs` (integration: one build of the library) covers every region of
  `hero/open.rs` and the hint; `check.sh`'s gates.

### M6 T3c1b — the hero screen in play (2026-12-08)

On `map-client/e24-m6-t3c1b`. Taken whole by the user at its start (offered: a cut of the
dismissal and the army dialog's portrait into a task of their own). No engine change.

- **Read** (design §6.11; `docs/exe/map.toml`): `hero_screen_show`'s close (the dismissal's
  `hero_leave_game`, `hero_loss_effect` 0, `minimap_redraw`, `hero_list_update` with −1), its
  adventure map caller's `adventure_full_update(1, 0)` (`hero_move_loop`'s case 2), the army
  dialog's mode 4 (edx 1: no Dismiss) and `hero_leave_game`'s selection (−1, no next hero).
- **Ours:** the timeline's `Hosted::heroes`, `Loop::hero_asked` (`HeroAsked`: the hero's place in
  the kingdom's list) and `close_hero`; `TownAfter::dismissed` and `Then::Dismissed` (the hero off
  the map with its view dissolved at the close, then the close's whole update); `Loop::leave` and
  `Loop::relist` split out of `town_after`. The client's `crate::hero_play` (`HeroScreen`, the
  `Dialog` `Hosted`) on T3c1a's `hero::Open`, play's window asking it, the close's `after` from the
  engine's views; the army dialog's portrait opening it without Dismiss (`army::Open::hero`);
  `hero::listed`, `town::played::visiting`; `crate::hero::told_box` shared with `h3-map-view hero`;
  `h3_sdl::Key::B` (the client lane told; two literals of its `replay_play` tests that named B as
  an unnamed key name G, `cross-lane` with the user's consent). `MCL-STUB-7` narrowed.
- **Played:** `clients/map/games/hero-screen.window.txt` on `hero-army`'s map (`h3play.py run`):
  the list's slot, a kingdom row, a move, Tight, Tactics, Enter; the map's click, Dismiss's yes:
  four commands, 57 of 57 frames read back exact, 61 of 61 changes the headless loop's.
- **The inbox's window file:** `judgement-day.window.txt`'s seven dwellings' declines answer the
  hire question No (Escape) in place of the notice's Enter (its Yes opened the recruit dialog,
  whose Enter pressed the disabled Recruit). Its window run: 128 commands, day 8, final hash
  0x0c8cee928e60a094 (moved on `master` by E09 T80's Grail since T3b3's 0xf1d280a715f61048), the
  script's; every view's frames read back exact (sixteen views), every change the headless loop's;
  the hash pinned in `script::tests` and both files' headers.

### M6 T3c2a — the hero screen's artifact held on the cursor (2026-12-08)

On `map-client/e24-m6-t3c2a`. T3c2 cut by the user at its start: T3c2a the held artifact read,
drawn and recorded (the engine's moves in `h3-map-view hero`), T3c2b the combinations' questions
and every artifact move in play; the stats while one is held a read of the engine with no state
(over the engine's stats kept, and over a held place in the hero model). `cross-lane` into
`h3-game` (the adventure lane's: one additive function) under that choice.

- **Read** (design §6.12; `docs/exe/map.toml`): `hero_screen_proc`'s worn and backpack cases with
  an artifact held and without, its press switch's tests of `held_artifact`, the arrows,
  `hero_screen_worn` (the lit frame 144 over the layer under it), `hero_screen_worn_all` 0x4DB1D0
  (named), `hero_give_backpack_artifact` (a gap past the last entry: MCL-Q205),
  `hero_screen_destroy`'s give-back; `hero_screen_redraw_stats` draws no spell points (MCL-Q206).
- **The engine:** `GameState::artifact_off` (h3-game): a copy without the artifact at a place,
  the hero model's removal, for a screen's read (never played); a test of its facts.
- **Ours:** `h3_map_view::hero::Held`, `Open::with_artifact_moves`, `Open::held`, `Open::cursor`,
  `Answer::Refresh`; a worn or carried artifact picked up, dropped (one `Manage::Artifact` each,
  the position's artifact then held: the swap), refused (`Refusal::Full`, `Large`: GENRLTXT 153,
  154), the arrows one move each; the hover writing nothing while held, the other presses taking
  nothing, the hover again after a drop, the spell points' text kept across the moves;
  `Screen::positions`, `carried`, `lit`, `refusal`; the keys `map.hero.box.full`, `.large`.
  `h3-map-client`'s `crate::held` (the copy's view, the lit positions by `h3_heroes::check_move`,
  the backpack's refusal, the give-back by `h3_heroes::first_position`), `h3-map-view hero` playing
  them with the give-back at Exit and printing `artifacts`, `bag`, `cursor`. Play's screen takes
  none until T3c2b (`MCL-STUB-105`); the Spell Book's press `MCL-STUB-104`.
- **Recorded:** twenty-three recordings (`clients/map/hero/set.toml`, the situations
  `hero-full` and `hero-pack-worn` new): a pick-up from a worn position and the backpack, the lit
  positions (empty and over an artifact), the put-back, a refused position, the hover and a press
  while held, the swap through the cursor and its end, the Ballista's and a full backpack's
  refusals and the OK after one, the Angelic Alliance picked up with its locks, the moves between
  worn and the backpack both ways, the arrows with and without one held, a close with one held
  (given back to its first position); **twenty-two exact**, `worn-to-backpack-gap` 2 323 pixels
  (MCL-Q205: the original's gap), the hero's artifacts and the cursor after each the original's.
  The harness compares the artifacts and the cursor after the inputs, masks the held cursor's
  square centred on the pointer, and compares a close by its after-state alone.

### M6 T3c2b1 — the hero screen's combinations' questions (2026-12-08)

On `map-client/e24-m6-t3c2b1`. T3c2b cut by the user at its start: T3c2b1 the combinations'
questions (in `h3-map-view hero`), T3c2b2 the artifacts' moves in play; the original's
once-per-player memory of a combination's question (the player record's bits +0xE8) the
client's, per session (over the engine's player state, `cross-lane`, and over a question at every
completing drop): lost when a game is reloaded. No engine change.

- **Read** (design §6.13; `docs/exe/map.toml`): `combination_prompt_after_equip` 0x4DC100 whole
  (the owner's bits; a combination's own bit; the part's question centred, 733 alone with the
  combination's picture; asked after the equip and before the screen's redraws), its two calls in
  `hero_screen_proc`, the worn right press's yes paths (the disassembly's own copy, the build at
  the part's position), `hero_give_artifact` whole (its question for the viewer only with its
  flag; a computer's build every time; the bits), `hero_screen_destroy`'s give-back (both flags
  clear: no question, the bit set).
- **Ours:** `hero::Dropped`, `Screen::dropped`, `hero::dropped`, `hero::assembly`;
  `hero::Open::with_combinations`, `combinations`, `pending`; `Answer::Commands`; the right
  press's yes the engine's `Assemble`/`Disassemble`, a drop's question (the move at the answer,
  the assembly after it at a yes). `h3-map-view hero` reads `dropped` with the held artifact,
  plays `Commands`, takes `rclick:<x>,<y>` and prints the after-state of a drop's question with
  its move applied to a copy (the original's hero wears the artifact then); play's host plays
  `Commands` too (unreached until T3c2b2, `MCL-STUB-105`). The harness: `rclick`; three stale
  hero tests of `test_h3map.py` fixed (a set with one differing entry since T3c2a, the digests'
  creature frame since T3c1, clicks anywhere since T3c1).
- **Recorded:** twelve recordings (`clients/map/hero/set.toml`, the situation
  `hero-carried-part`), **every one exact** with the after-state (design §6.13, "Recorded");
  every other hero recording drawn as kept (`h3map.py hero --drawn`).
- **`judgement_day`:** the pinned hash was already the script's on `master` (E24 M8 T3a,
  0xf52eed3082ca9bf6); the window file run again (below in the HANDOFF's session entry).

### M6 T3c2b2 — the hero screen's artifact moves in play (2026-12-08)

On `map-client/e24-m6-t3c2b2`. Taken whole by the user at its start (offered: the reads and the
moves in play first, the cursor and the window's run after). No engine change.

- **Read** (design §6.14; `docs/exe/map.toml`): `mouse_set_cursor`'s type 4 (`artifact.DEF`)
  and its hot spots, (22, 22) for every frame; the pick-up's cursor (0x4DDF41); the close's
  give-back before the dismissal.
- **The seam:** `Host::artifact_held` (G, `MCL-STUB-106`) over `crate::held::read` (`Read`: the
  view without the held artifact, the positions that take it, the backpack's refusal, its place
  at the close), `HotSeat::artifact_held`, `window::Session::artifact_held` and `artifact_moves`;
  `crate::held` split (`takes`, `lit`, `back`, `give_back`), `h3-map-view hero` on the same
  functions. The memory: `hot_seat::Seat::combinations`, `HotSeat::remember`,
  `Session::combinations`, `remember`; `hero::given_back` (h3-map-view) for the close's give-back.
- **Play:** `crate::hero_play` with the artifacts' moves (the screen from the session's read
  while one is held; the give-back at Exit and before Dismiss's dismissal; the memory in and out);
  `MCL-STUB-105` lifted. The cursor: `timeline::ARTIFACT_CURSOR`, the layout's `artifact_def` and
  `artifact_hot`, the painter's (and hardware) cursor, `Dialog::artifact`; play's `--drawn-cursor`
  and `h3play.py run --drawn-cursor`.
- **Recorded:** `h3-map-view hero --pointer`; `h3map.py hero` compares the held cursor: the twelve
  recordings ending with one held and the pointer kept **exact** (0 pixels), their digests
  recorded again; the other 134 `same`.
- **Played:** `hero-artifacts.window.txt` (design §6.14, "Played"): two commands, 48 of 48 frames
  read back exact with the drawn cursor, 48 of 48 changes the headless loop's;
  `hero-screen.window.txt` again exact.
- **Tests:** `hot_seat`'s `a_held_artifact_s_reads_are_the_engine_s_for_its_owner_alone`,
  `tests/hero.rs`' give-back's memory, play's `--drawn-cursor`, `test_h3play`'s.

### M6 T4a — a map garrison's exchange (2026-12-09)

On `map-client/e24-m6-t4a`. T4 cut by the user at its start: T4a the map garrison's exchange on
T1c's army dialog, T4b the meeting (its screen; cut again at its start). No engine change.

- **Read** (design §6.15; `docs/exe/map.toml`): `garrison_exchange_create` 0x5D0E00 whole (the
  big title GENRLTXT 595, `AVCgar10.def` frame 0 at (190, 50), 128 × 64, after the base's items),
  the base's upper bar with the dialog's owner (the record's colour, −1 for one that keeps its
  troops: the crest hidden), the town manager's owner tests again (`town_garrison_hover` 0x5C74E3,
  0x5C7532, 0x5C7609, 0x5C7700) and the flag 0's selects (TCOMMAND 12, 32).
- **Built:** `h3_map_view::army::Garrison` and `Army::garrison`; `of` from `Decision::Exchange`
  (the bar's owner the view's garrison's when `removable`); the layout's `[army]`
  `exchange_title_font` and `exchange_picture`; `Hints::town` for it; the owner tests in the hover
  and the select's Split (`Army::own`); `creature::Whose::MapGarrison` (`ArmyRef::MapGarrison`,
  the group's facts); the key `map.army.title.garrison`; a situation's garrison's `removable`.
  `h3-map-view army` and `h3map.py army` take the exchange (vtable 0x643890; a closed one compared
  by the garrison's army after). Play: `crate::army_play` hosts it (`Notice::Garrison` asked as a
  window, `HostedWindow::Army`); `MCL-STUB-7` narrowed.
- **Recorded:** fifteen recordings (`clients/map/army/set.toml`; the situations `garrison-own`,
  `garrison-fixed`, `garrison-ally`), **every one exact at the first round** (design §6.15,
  "Recorded"); every other army recording drawn as kept (`h3map.py army --drawn`).
- **Played:** `clients/map/games/garrison-exchange.window.txt` on `garrison-own`'s map: the walk
  onto the entrance, the exchange hosted over the map, the Unicorns taken into the hero's fourth
  slot, the Archers swapped with the Dwarf, the OK (the decision's `Close`), the status window's
  army as the exchange left it; two commands, 48 of 48 frames read back exact, every change the
  headless loop's (design §6.15, "Played").
- **Tests:** `tests/army_open.rs`' exchange (the items, the title's font, the picture, the crest;
  an own garrison's moves; another owner's gifts into empty slots alone), `tests/army.rs`' exchange
  from an engine's view (the owner by the removable flag, a garrison not shown, the garrison's
  stacks by index), the situation's `removable`.

### M6 T4b1 — the meeting's exchange screen as it opens, and its status line (2026-12-09)

On `map-client/e24-m6-t4b1`. T4b cut by the user at its start in four: T4b1 the screen as it
opens with its status line, T4b2 its boxes and every move, T4b3 an ally's hero's facts in the
engine's view (the user's `cross-lane` consent given at the cut: the view gives the visitor's
owner the ally's details and army, not its facts), T4b4 the meeting in play. No engine change.

- **Read** (design §6.16; `docs/exe/map.toml`): `swap_screen_create` 0x5AAA80 whole (178 unrolled
  constructors, tabled by one reader sub-agent: the whole screen, `trade2.pcx`, the shared primary
  skills' pictures, each side's head, armies, worn positions at the hero screen's places moved by
  (−270, 158), backpacks and skills, the status line, OK; the chat's text and edit; a network
  trade's arrows and button; the ally's arrow), `swap_manager_open` 0x5AE750,
  `swap_selection_reset` 0x5AE5B0 (morale and luck, Split), `swap_screen_refresh` 0x5B0EF0,
  `swap_worn_refresh` 0x5AEF00, `swap_backpack_refresh` 0x5AF150, `hero_skill_at` 0x4E23A0, the
  mouse move of `swap_manager_proc` and `swap_screen_hover` 0x5B08B0 with `artifact_hint_text`
  0x4DB350. Found: the army's hover the plural with "View %s Info" (the hero screen's "Select"
  with the singular); the numbers, names and counts take no text; a skill place past the hero's
  skills formats nothing, so the line keeps the executable's message buffer (the last hover's
  text, at the opening the refresh's last `%d`: the visited hero's last count).
- **Built:** `h3_map_view::meeting` (`Meeting` from `Decision::Meeting` by `hero::of` for both
  heroes, `layout` with the layout's `[meeting]`, `hint`, `Open` with the buffer); the keys
  `map.meeting.title` (GENRLTXT 139) and `map.meeting.hint.army` (HEROSCRN 1); `h3-map-view
  meeting` (the visitor stepped by the engine, `--input hover:`); `h3map.py meeting` (the step by
  the arrow key from (790, 595), the parked cursor masked: it lies over the full screen).
- **Recorded:** twenty-six recordings (`clients/map/meeting/set.toml`; the situations
  `meeting-pair`, `meeting-full`, `meeting-locks`), **every one exact at the first round**: the
  three stills (both sides' heads and stats, seven stacks and eight skills, every position, the
  backpack's arrows, the Wizard's 0 0 1 1, the Angelic Alliance's and the Cloak's locks) and
  twenty-three hovers (each item kind's text, an empty slot's empty line, a hidden position's and
  a lock's "Empty", the disabled Split, the pictures' texts and the numbers' none, the buffer at
  the opening and after the portrait, the park's empty line).
- **Tests:** `tests/meeting.rs` (the engine's meeting shown, none without one or for a hero the
  hero screen does not show; the items in the executable's order and places, before SoD, the
  ally's arrow; the open's fill and "%dk"; every hover text; the buffer through the open).


### M6 T4b2a — the meeting's boxes and its portraits' hero screens (2026-12-09)

On `map-client/e24-m6-t4b2` (stacked on T4b1's #1569). T4b2 cut by the user at its start in two:
T4b2a the presses that change nothing (the boxes, the creature dialog held, the portraits' hero
screens), T4b2b every move and OK's close. No engine change.

- **Read** (design §6.17; `docs/exe/map.toml`): `swap_manager_proc` 0x5AFDF0's presses whole
  (one switch for both buttons), the right branches of `swap_army_click`, `swap_worn_click` and
  `swap_backpack_click`, `swap_manager_create`'s +0x5C/+0x5D, `experience_for_level` 0x4DA3A0
  and `swap_network_sync` 0x5AFBF0 whole (named), `swap_army_frames` 0x5AEDC0's start, and the
  message buffer's writers among the boxes. Found: **the shared primary skills' pictures show the
  visited hero's box**; **the Spell Book's right press says "This item can't be traded."**; a
  portrait opens its hero's screen (Dismiss disabled) **by either button**; the Quest Log's right
  press shows nothing; the backpack's right press passes an owner test the worn positions' do not;
  a left press ends with the screen's refresh (its last number in the buffer), a right press's
  box formatted in the buffer (the specialty's, experience's, spell points', a skill's, luck's)
  leaves its text there. Observed: after the hero screen closes the meeting takes a mouse move at
  the pointer's place (`portrait-exit`: "Empty" in the line and the buffer).
- **Built:** `h3_map_view::meeting::pressed` (`Pressed`), `Opening`, `Answer`, `child`,
  `Open::press`, `release`, `right_release`, `key`, `key_up`, `give`, `refresh` (the buffer's two
  rules); `hero::Child::draws` and `boxes` (moved out of `hero::Open`, shared); the key
  `map.meeting.box.untraded` (GENRLTXT 22); `h3-map-view meeting` with the hero screen's inputs,
  hosting a portrait's hero screen through `crate::hero::Run` (`new`, `show`), `step`, `parts`
  and `load` (out of `hero`'s `draw`); `h3map.py meeting` with the verbs `click`, `rpress`,
  `rclick`, `key`, the boxes as a stack and the cursor's mask by the press.
- **Recorded:** twenty-seven recordings (`clients/map/meeting/set.toml`, 53 in all), **every one
  exact**, 25 at the first round: each box by either button (both sides' primary skills, the
  shared pictures, the specialty, experience, spell points, morale, luck, skills), the creature
  dialog held by a slot and by a count, a worn artifact's, the Catapult's, the Spell Book's
  "can't be traded", a carried one's, Split's text, the Quest Log's none, the Angelic Alliance's
  question, both portraits' hero screens and the close by Exit, the buffer after a left and after
  two right presses. Fixed on the way: the harness masks the cursor where a right press that shows
  no box keeps it (`rpress-quests`); the host's move after the hero screen closes
  (`portrait-exit`).
- **Tests:** `tests/meeting.rs` (every press's box, none and the ally's; the boxes, the held
  ones, the question and the creature dialog over the screen until they close; the buffer after
  each kind of press and after the hero screen). Local: clippy clean, the meeting and hero tests,
  `meeting.rs` 100 % in the crate's coverage.

### M6 T4b2a's follow-up — the backpacks the meeting leaves after a portrait's hero screen (2026-12-09)

On `map-client/e24-m6-t4b2a-stale`, stacked on #1576. A second session took T4b2a in parallel
(its PR #1579, closed as a duplicate by the user's choice); its one finding #1576 lacked comes
here. No engine change.

- **Read** (design §6.17): after a portrait's hero screen the procedure never calls
  `swap_backpack_refresh`; after a right press not `swap_screen_refresh` either.
- **Built:** `meeting::Open::refresh` takes the button and keeps what the original does not draw
  again (`kept`, `keep`: the backpacks' places and arrows always, after a right press the primary
  skills, armies and worn positions too); play's host passes it.
- **Recorded:** `portrait-stale` and `portrait-stale-right` (a ring put into the backpack in the
  hero screen, the screen closed by Enter), both exact at the first round; the set's other 53
  drawn the same.
- **Asked:** MCL-Q207 (the stale backpack: recommended fixed outside the comparisons), MCL-Q208
  (the middle pictures' box the visited hero's, a portrait by either button: recommended kept).
- **Tests:** `tests/meeting.rs` (the return by either button keeps the original's items).


### M6 T4b2b — the meeting's every move and OK's close (2026-12-09)

On `map-client/e24-m6-t4b2b`. Taken whole by the user at its start (its directive: the hero
screen's parts reused, not duplicated). No engine change: the engine's `Manage` commands between
the meeting's heroes were there (ADV-ARM-001 to -003, the artifacts' moves).

- **Read** (design §6.18; `docs/exe/map.toml`): `swap_army_click`, `swap_army_move`,
  `swap_worn_click`, `swap_backpack_click`, `swap_army_frames` whole; the buttons' clicks
  `sub_5B10D0` (named `swap_button_click`), the rotations 0x4DBDB0 and 0x4DBE10 (named
  `hero_backpack_last_first`, `hero_backpack_first_last`), `swap_manager_close`; the procedure's
  mouse move and its press cases' tests of the held artifact. Both Splits enabled by a select,
  the split dialog with both flags, the Catapult's and the book's refusal by position, no owner
  test on a drop's target, no selection reset at a carried artifact's pick-up, OK's give-back to
  the visitor.
- **Built:** shared from the hero screen: `hero::Child`'s input methods with `hero::Done` (the
  hero screen's dispatch moved there), `hero::Held::worn`, `carried`, `swapped`, the questions'
  `Asked` with each command's hero, `rotation`, `framed`, `army_click`, `asked_after`,
  `refused`, `worn_shown`. `meeting::Open`: the selection, the split mode, the frames drawn over
  the window (`TradeSel.pcx`, the layout's `selection`), the artifact held off a side's hero, the
  drops on either, the arrows, the questions' yes, OK and Enter's close, the status line's cover;
  `Answer::Command`, `Commands`, `Refresh`, `Close`, `Opening::View`, `Split`, `Open::update`.
  `h3-map-client`: `crate::held`'s reads between two heroes; `h3-map-view meeting` plays the
  engine's commands, gives a held artifact to the visitor at OK, prints both heroes' after-state
  and the cursor, takes `sclick:`, `--pointer`, `--shown`.
- **The harness** (`h3map.py meeting`): Shift's click, both heroes' records and the cursor after
  the inputs compared with ours', the held cursor compared (ours draws it at the pointer), the
  modal creature dialog's frame, `closed` entries by their after-state alone.
- **Recorded:** fifty-five recordings (`clients/map/meeting/set.toml`, the situation
  `meeting-parts` new), **every one exact**, both heroes' armies and artifacts and the cursor
  after the inputs the original's; eleven first differed in the status line alone: the window's
  whole redraw after a press draws the chat's edit 300 over it until a hover (observed, built;
  MCL-Q210). The set's other 55 drawn the same.
- **Asked:** MCL-Q209 (the frame lost at an arrow's click, a selection kept at a carried pick-up),
  MCL-Q210 (the status line hidden after a press), MCL-Q211 (OK's give-back to the visitor,
  whoever the artifact was taken from): each built as the original's, recommended kept.
  `MCL-STUB-103` widened to the meeting's Quest Logs.
- **Tests:** `tests/meeting.rs` (`every_army_move_is_the_original_s`,
  `every_artifact_move_is_the_original_s`), `tests/hero.rs` unchanged and passing over the
  shared parts; `check.sh`'s gates.

### M6 T4b3a — an ally's hero's facts in the engine's view and on the wire (2026-12-09)

On `map-client/e24-m6-t4b3a`, `cross-lane` (the adventure lane's `h3-game`, the server lane's
`h3-protocol`; the user's consent given at T4b's cut). T4b3 cut by the user at its start in two:
T4b3a the engine's view and the wire, T4b3b the meeting with an ally's hero drawn, recorded and
compared (offered: whole, or three pieces with the recordings split in the opening and the moves).
Before it the view gave the visitor's owner the ally's hero's details and army while the meeting
was open (E10 T3b1), not its facts, so `h3_map_view::meeting::of` had no ally's side to draw.

- **The engine** (`h3-game`, GAM-TEM-003, GAM-HER-004): `hero_facts_of(state, rules, hero)`, a
  hero's facts as its owner has them (`own_facts`' derivation for it alone: its owner's towns'
  morale and luck, the Angelic Alliance's flag of all its owner's heroes), `derive` split into
  `derive_one`, `own_parts` and `alliance_of` (`own_facts` and `facts_from` unchanged).
  `observe`'s `hero_infos` gives the meeting's ally's hero (`meeting_ally_of`) its facts beside
  its details and army; the close ends them with the details.
- **The wire** (`h3-protocol`, protocol **v133**): `map::game::met_facts` (the viewer's open
  meeting's ally's hero with its facts); the session keeps them apart from its own heroes' cache
  (`Viewer::met`) and after every command tells them in the command's `GameFacts`, after its own
  heroes', when they are not what it last told (the opening, a gift); nothing at the close, whose
  `DecisionClosed` ends them in the fold (`forget_met` drops the facts with the details). A
  snapshot inside the meeting holds them and keeps them out of the own heroes' list
  (`own_facts(&observation, met)`), so the next command tells no end of them.
- **Bench:** no workload counts the changed code (`observe` and the game session lie outside
  every workload's `collect`: the random rollouts step without observing, the server workload's
  sessions are battles'); none run.
- **Tests:** `h3-game` `tests/allies.rs` (the ally's facts equal its owner's and `hero_facts_of`'s
  while the meeting is open, follow a gift, end at the close; none for a hero off the map);
  `h3-protocol` `game_fold.rs` (the fold over the golden replays takes the met facts as the
  session tells them; `teams-conquest-s1`'s meeting; the unit fold drops them at the close and
  the game's end), `game_session.rs` (the golden replays' check counts them: the opening and the
  gift; `a_meeting_s_ally_hero_s_facts_are_told_to_the_visitor_s_owner_until_its_close`: the
  opening, the gift, the close and a restore inside the meeting, the fold `observe`'s throughout).

### M6 T4b3b — the meeting with an ally's hero drawn, recorded and compared (2026-12-10)

On `map-client/e24-m6-t4b3b`, `cross-lane` (the adventure lane's `h3-adventure` and `h3-game`; the
user's consent at MCL-Q212). Offered a cut in two (the opening and its line, then the moves); the
user took it whole. Before it `hero::of` read only the viewer's own heroes, so the meeting had no
ally's side to draw.

- **Read** (design-m6 §6.19): the original's owner tests with a computer ally (the viewing player,
  in a hot seat its team): `swap_army_click` 0x5AF2B0 (the ally's stack never selected; the split
  mode and Shift onto it cleared without a dialog, 0x5AF4C4 to 0x5AF551), `swap_army_move`
  0x5B0DA0 (a merge onto a stack of the moved creature before the owner test; else onto the
  ally's an empty slot alone), `swap_worn_click` 0x5AF590 (the right press without an owner
  test, SoD's combination questions included; a pick-up and a swap on the ally's nothing; a drop
  into its empty position equipped, then `combination_prompt_after_equip`), `swap_backpack_click`
  0x5AF990 (the ally's box and pick-up nothing, a gift into its backpack). The background keeps
  `trade2.pcx`'s colours with an ally (the arrow takes the colour message first, MCL-Q215); the
  creature dialog takes its hero's owner's colours (`docs/exe/map.toml` corrected).
- **The user's calls:** MCL-Q212, the engine takes a `Move` onto an ally's hero's stack of the
  moved creature as a gift (`h3_adventure`'s `check_bar_owners`, `Held::Ally` alone, a map
  garrison's and an ally's town's bars unchanged; `h3_game`'s `check_gift`; GAM-TEM-003 and
  ADV-GAR-003 amended); MCL-Q213, no combination question for an ally's hero (the plain box at a
  right press, nothing after a gift). Open: MCL-Q214 (a hot seat's team-mate, the original's
  takes; ours gifts alone), MCL-Q215 (the background, copied). The split onto an ally (the
  engine's agent's call takes it, the original refuses it) told to the adventure lane's inbox.
- **Ours:** `h3_map_view::hero::met` (an ally's hero from the view's details, army and facts; one
  body with `hero::of`: no list, no quick views, no Dismiss); `meeting::of` with it, the owner
  tests' gifts alone, MCL-Q213 in `pressed`, `right_asked` and `drop_worn`, the background left
  uncoloured with an ally; `creature`'s `own_army` and `alliance_worn` for the ally's stack;
  `h3-map-client`'s `army::listed` and the meeting's after-close reads for the ally;
  `h3map.py`'s `meeting_visited` (the hero beside the visitor, Red's or an ally's).
- **Recorded:** `clients/map/meeting/meeting-ally.toml` (Blue on Red's team, Tan another team's
  far off), twenty-six recordings (`ally*`), every one exact (0 pixels; both heroes' records and
  the cursor the original's after the inputs); the set's 110 earlier drawn the same (136
  entries). MCL-Q213's two cases (a right press on the ally's Sea Captain's Hat with the necklace
  worn; the arrows given beside its bow and bowstring) run once in the original, its questions
  seen, not kept (the harness refuses a box ours draws otherwise).
- **Bench:** `bench-check` manage-army-12 +1.68 %, fork-meeting-xl-144 +1.36 %,
  random-play-garrisons-36 +0.15 %, each the same count with `master`'s two files (master's drift,
  not this change).
- **Tests:** `h3-adventure` `state/tests/teams.rs` (the merge, the swap refused, the last stack,
  the listing), `h3-game` `tests/allies.rs`
  (`a_move_onto_an_ally_s_stack_of_its_creature_merges_another_is_refused`), `h3-map-view`
  `tests/meeting.rs` (`an_ally_s_hero_shows_from_the_engine_s_view_and_takes_gifts_alone`).
- **Built** by one worker agent from the runner's readings and the user's calls.

### M6 T4b4 — the meeting in play (2026-12-10)

On `map-client/e24-m6-t4b4`. Taken whole by the user at its start (offered: the artifacts' moves
in play cut off). No engine change.

- **Built** (design §6.20): `Notice::Meeting` asked as a window (`paint::hosts_window`), the
  answer path's `HostedWindow::Meeting`; `crate::meeting_play::Hosted` (the moves the session's,
  the boxes and dialogs by `meeting::child`, the portraits' hero screens by
  `hero_play::HeroScreen` without Dismiss, OK the close and the decision's `Close`); the held
  read of the hero dropped on: `Host::artifact_held(player, (off, onto), held)` over
  `held::read`'s two heroes (the owner test by the view's owner, the hero dropped on by its facts
  in the view), `HotSeat` and `Session` likewise; `meeting::Open::with_artifact_moves` (on in
  `h3-map-view meeting`); `MCL-STUB-7` narrowed, `MCL-STUB-106`'s text the meeting's too.
- **Played:** `clients/map/games/meeting.window.txt` on `meeting-pair`'s map (design §6.20,
  "Played"): four commands, 47 of 47 frames read back exact with the drawn cursor, 47 of 47
  changes the headless loop's (46 of 46 after merging `master`, run to run).
- **Tests:** `hot_seat`'s `a_held_artifact_s_reads_dropped_on_another_hero_are_the_meeting_s`
  (an own hero dropped on, an ally's only while the meeting is open, never off an ally's, the
  gift played), `paint`'s window flag (`hosts_window`), `tests/meeting.rs`'
  `without_the_artifacts_moves_nothing_is_picked_up`.
- **Built** by one worker agent.

### M6 T5a — the spell book in `h3-ui` (2026-12-10)

On `map-client/e24-m6-t5a`, `master` at c08b95c; `cross-lane` into the client lane's `h3-view`
and `h3-battle-client` (the consent of T0) and the common `h3-ui`. No map window yet; the battle's
behaviour unchanged.

- **T5's cut** (the user, at its start; the six offered, taken): T5a the book moved into `h3-ui`
  (this task); T5b the book's facts in the engine's view (each spell in an own hero's book,
  scrolls and tomes counted, with its mastery and cost on its ground; `cross-lane`, a protocol
  version); T5c the book on the map drawn, recorded and compared (from the cast button,
  `adventure_cast_open` 0x41C2F0, and the hero screen's Spell Book, `MCL-STUB-104`; its boxes);
  T5d the casts without a target recorded (Fly, Water Walk, Summon Boat with its chance, Town
  Portal below Advanced; the ground's and an anti-magic garrison's refusals); T5e the casts with
  a target recorded (Scuttle Boat's and Dimension Door's target dialogs and cursors; Town
  Portal's town list from Advanced, `town_gate_dialog_create` 0x5C1AB0, the dialog a later
  Castle Gate shares); T5f the book and the casts in play through the session, a window game.
  Each may be cut again at its start.
- **The information spells** (the user, at the cut): Visions, Disguise, View Earth and View Air
  are left to E12's increment 3, which binds them in the engine (`ADV-STUB-19`): the book lists
  them, their click in play a notice under a stub (T5f), the world view built when E12 binds
  them (the queue's T5 scope changed so).
- **The move** (`h3_ui::book`): `h3_view::book` with its tests moved whole, its imports the
  crate's own. The layout type `BookLayout` moved in from `h3_view::layout` (re-exported there,
  so the battle's path stays) with `BookLayout::checked`: the schools' check (E17's R4-4) and the
  dialog's expansion that `parse_battle` did, for the map's layout to call too. The draws, the
  battle scene's until now, are each viewer's: `Open::dialog_draws` (the dialog's
  `h3_ui::ui::Draw`s) and `Open::cursor` (the frame and its hot spot); `h3_view::book` is the
  re-export with the battle's `draws` and `cursor_draw` as free functions over
  `h3_view::scene::Draw`, the battle client's three calls (`battle.rs`, `sequences.rs`) following.
- **Tests:** the book's own moved (`h3_ui::book::tests`, with `BookLayout::checked`'s schools and
  expansion from `battle.toml`'s `[book]` and the cursor past the layout's hot spots);
  `h3_view::book::tests` the battle scene's draws.
- **Checked:** `clients/scripts/check.sh` (fmt, clippy, doc tests, deny, coverage 100 % of lines
  and regions with its exclusions, ci paths: all gates passed); the battle's `h3drive.py drawn`
  (270 sequences and situations, none not the same); the root's scoped verify with the originals
  (its one failure `check-lane`, by design for a `cross-lane` branch: `check-lane --cross-lane`
  ok). Nothing captured under Wine (no frame changed).

### M6 T5b — a hero's spell book from the engine (2026-12-10)

On `map-client/e24-m6-t5b`, `master` at 36c2852 (T5a merged); `cross-lane` into the adventure
lane's `h3-game` and the server lane's `h3-protocol` (the consent of T0). No client change yet
(T5c asks it).

- **The shape** (the user, at its start; the agent's recommendation): **a query asked as the book
  opens** (`GameQuery::Book`, as the Thieves' Guild and the puzzle map are asked) over a field of
  `HeroFacts`: the costs follow the ground under the hero (Magic Plains, the school grounds), which
  the session's facts cache (`h3_game::FactsInputs`, E24 M8 T3c) does not hold, so a fact would
  have every command derive each own hero's ground to know when to resend.
- **The engine** (GAM-SPL-002): `h3_game::GameState::book_spells(rules, player, hero)`: the
  player's hero on the map or in a garrison of its towns (the town screen's hero screen opens the
  book too); its available spells (HER-SPL-002), combat and adventure alike, in spell order, each
  at its mastery on the ground under it (HER-SPL-003) and its map cost there (HER-SPL-008):
  `h3_heroes::map_spells` over every spell of the core with the ground's raise, as a cast takes
  them (GAM-SPL-001); none for a hero not the player's there. At any time, derived on asking.
  The original's book reads the same (`adventure_cast_open` 0x41C2F0 gives `spell_book_dialog`
  0x59BDF0 the hero's ground; the place's text shows `hero_spell_mastery` and `hero_spell_cost`
  with the field).
- **The wire** (**protocol v135**): `GameQuery::Book { hero }`, `GameAnswer::Book { hero, spells:
  Option<Vec<BookSpell>> }`, `BookSpell { spell, mastery, cost }`; `map::game::book_spell`. The
  security doc unchanged: the answer is the player's own hero's, what its view already implies.
- **Tests:** `h3-game`'s `tests/casts.rs` (ordinary ground and Magic Plains with a combat spell
  among them, another player's hero, a hero not in the game; a garrison hero through
  `town::tests`' fixtures); `h3-protocol`'s `game_query.rs` (the answer the engine's for every
  player and hero before each golden replay's first 30 commands; a spell by its handle),
  `wire.rs` (the round trip), `game_mutation.rs` (every hero's book among the queries).
- **Checked:** `h3-game` and `h3-protocol` tests (965 and 276, the golden fold and session tests
  among them), clippy, fmt; the client workspace builds against v135; the root's scoped verify
  (its `check-lane` failing by design: `check-lane --cross-lane` ok).

### M6 T5c1 — the spell book on the map drawn with its boxes (2026-12-10)

On `map-client/e24-m6-t5c1`, `master` at d4e200b, merged with b544cd8 (E09 T88 took protocol v137
first: the book's bump renumbered **v138**); `cross-lane` into the battle lane's `h3-battle`, the
adventure lane's `h3-game` and the server lane's `h3-protocol` (the user's choice at the cut), and
the common `h3-ui` (additive: the battle's book unchanged). Two sessions: the first cut, read,
built and recorded and stopped before the docs and the pull request; the second (its own cut
question asked again before it found the branch: the first cut stands) merged `master`, checked,
wrote the docs and opened the pull request.

- **T5c's cut** (the user, at its start; three offered): **T5c1** the book on the map drawn as it
  opens from the cast button and the hero screen's Spell Book, its turns, hover lines, keys, boxes
  and right button, recorded and compared (this task); **T5c2** the book in play through the
  `Host` seam's `GameQuery::Book` (the cast button and C, the hero screen's Spell Book:
  `MCL-STUB-104` lifted). The damage line of a damage spell's text the engine's (the user's choice
  over the client's own or a stub).
- **Read** (design §6.21; `docs/exe/map.toml`): `spell_book_dialog` 0x59BDF0's opening by kind
  (0 a battle, 1 the cast button, 2 the hero screen), `spell_book_proc` 0x59D040's presses and
  right button, `spell_book_text` 0x59BAA0's damage line, the hero screen's Spell Book
  (`hero_screen_proc` 0x4DDE59). Found: the cast button's book takes the adventure bookmark and
  keeps tab and page only after the adventure bookmark; the hero screen's opens where any book was
  left (the battle's too); a place's press casts only on the opener's own bookmark, otherwise (the
  hero screen's always) the spell's whole text with its picture in an OK box.
- **The engine** (GAM-SPL-002 amended): `h3_battle::caster_damage` (BAT-MAG-004's caster stage
  with no target stack: Sorcery and the best Orb among the spell's schools, over the new private
  `SpellBonuses::rates_of`; no battle path changed), `h3_game::BookSpell` (`book_spells`' entries
  with `damage`: the hero's power held to 1-99 × the power factor + the effect at the mastery,
  after `caster_damage`), protocol **v138** `wire::game::BookSpell::damage: Option<u32>`. No
  state, hash or event changed; the battle, adventure and server lanes' inboxes told.
- **Built** (design §6.21, "Ours"; *provisional*, the agent's): `h3_ui::book`'s `Opener` (kinds 0
  to 2) with `Book::opened`, `Book::click_by`, `Open::opened`, `Open::help` and `whole_text` (the
  battle's `open`, `click` and `new` kind 0's); `h3_map_view::book` (`facts` from the engine's
  `BookSpell`s, the school masteries the hero's magic skills as `hero_best_school` reads them;
  `Book` with its box over it, its inputs, `Answer`); the map key table's `Context::Book` (the
  battle's names; play's from T5c2); the hero screen's `with_spell_book` (its press
  `Opening::Book`, the book's boxes the screen's `Opening::Told`; play's screens without it,
  `MCL-STUB-104` narrowed to play); `h3-map-view book` and `h3-map-view hero`'s Spell Book; the
  layout's `[book]` copied from the battle's; the keys `book.help.*` (`Help.txt` 450 to 460's
  long texts) and `book.damage` (GENRLTXT 344). The town screen's lane told of the hero screen's
  book (`QUEUE-ARCHIVE.md`).
- **The harness:** `h3map.py book` (`map/book/set.toml`, C pressed on the map; the book known by
  its vtable as the topmost dialog or the one under a box; its places and a cast's answer read
  and compared), the hero set's `book-*` entries (the runbook's "The spell book on the map").
- **Recorded:** 23 recordings of the cast button's book (`map/book/set.toml`, the situations
  `book-caster` and `book-poor`: the opening, hints, a tab, the combat bookmark and its second
  page, the keys, a cast's close, GENRLTXT 207, a combat spell's text with and without its damage
  line, eight right presses, the memory after the combat bookmark and after a tab, the close) and
  9 of the hero screen's (`hero/set.toml` `book-*`, the situation `hero-book`: the opening, a hint,
  the combat bookmark, every press's text, the damage line, two right presses, the memory, the
  keys), **every one exact**.
- **Tests:** `h3-ui`'s `book::tests` (each opener's bookmark and the hero screen's remembered one,
  a place's press on the opener's own bookmark alone, the right button's spell or help);
  `h3-map-view`'s `tests/book.rs` (the engine's book as the layout orders its schools, the scan
  codes, the cast button's book casting, refusing, describing and holding its help, the hero
  screen's book over it), the key table's and the layout's tests; `h3-battle`'s `tests/magic.rs`
  (`caster_damage`: Sorcery and the best Orb alone), `h3-game`'s `tests/casts.rs` (the damage at
  the mastery and the hero's power), `h3-protocol`'s `game_query.rs` and `wire.rs`.
- **Checked:** `clients/scripts/check.sh` (fmt, clippy, doc tests, deny, coverage 100 % of lines
  and regions with its exclusions, ci paths: all gates passed); `h3map.py drawn` (the 56
  situations, the sequences and the dialogs' sets with the 32 new: 0 not the same); the battle's
  `h3drive.py drawn` (`h3-ui` changed: 270 sequences and situations, none not the same). A trap:
  the hero set reads Enter and Escape as the screen's close (`TRAPS.md`).

### M6 T5c2 — the spell book in play (2026-12-10)

On `map-client/e24-m6-t5c2`, `master` at b6f3b34, merged with 465df7a (E24 M8 T5b2c2's docs, E09
T89b1, the inbox's `FactsInputs` test: no client file). No engine, protocol or other lane's file
changed. **Taken whole by the user at the cut** (three questions; offered: two parts, the cast
button's book first): both openers in play, `MCL-STUB-104` lifted; a place's press that answers a
cast closes the book, play's report naming the spell, nothing cast (`MCL-STUB-107`, lifted by
T5f); one memory per play session shared by the map's two openers, its link with the battles'
book not built (`MCL-STUB-108`). Built by one worker agent (about 90 min).

- **Read again** (design §6.22): `adventure_cast_open` 0x41C2F0 ends at once with no hero selected
  (0x41C31D: nothing drawn, no book) and tests no spell book (a hero without one opens the book
  with the spells the engine gives).
- **Built** (design §6.22, "Ours"; *provisional*, the agent's): `Hosted::books` (play's window
  sets it with the hero screen's sources); `Loop::cast_open` in play with it does the opening's
  steps as a recording's (lift, centre, view drawn, cursor), then `Loop::book_asked`
  (`BookAsked`: the millisecond and the hero's place in the kingdom's list) and
  `Loop::close_book` (the hero screen's `Closing`); without it the notice as before.
  `Session::book(hero)` (`GameQuery::Book` asked without waiting, as the hall's offer),
  `Session::book_memory` and `keep_book` (play's `Kept::book`, one per play session).
  `crate::book_play::Hosted` (the cast button's book over the map through `dialogs::host`: its
  facts polled at the host's passes, "no book" closes it, its pictures decoded after every answer
  that can draw one, its keys by the window's table, `Context::Book` or under an OK box
  `Context::Message`, `h3_map_view::book::scan_of` back to the original's scan code; its boxes
  the hero screen's; the book's cursor by the new `Dialog::cursor_frame`); a cast's answer closes
  it with `closed on spell <n>, not cast`. `hero_play::HeroScreen` (so the army dialog's and the
  meeting's portraits' screens too) opens `with_spell_book(the session's memory)`, asks
  `Session::book` at the Spell Book's press (polled by `HeroScreen::tick`; a press or key before
  the answer drops it), gives the memory back at every close; `hero_play::Fixed` carries the
  window's key table.
- **Played:** `clients/map/games/book.window.txt` on `book-poor`'s map (10 points, so that
  Dimension Door shows GENRLTXT 207's box; `book-caster`'s 20 pay every adventure spell): the cast
  button's book, its tabs, bookmarks and page, a refusal's box, a cast closed and reported, the
  memory reopened by C and by the hero screen's Spell Book, a spell's text box: **61 of 61 frames
  read back exact, 61 of 61 changes the headless loop's** (73 of 73 made afresh the same).
- **Tests:** `timeline::tests::notices::the_cast_button_asks_the_hosted_spell_book_and_its_close_ends_it`,
  `scan_of`'s in `tests/book.rs`, `play::tests::the_spell_book_is_the_engine_s_and_its_memory_the_session_s`,
  `play::tests::play_s_spell_books_close_on_a_cast_and_share_their_memory` (the cast's close and
  report, the hero screen's book, the memory both ways: the fire tab kept for the hero screen;
  the combat bookmark left there reopens the cast button's on adventure, all schools, page 0), the
  server test's `book` polled.
- **Checks:** `check.sh` green (coverage 100 % of `h3-map-view`'s lines and regions);
  `h3map.py drawn` every situation, sequence and set the same (twenty scripted sequences drawn
  again with `--only` after `h3-cli` and `h3-server` were built); the scoped verify with the
  original data no failing step.
- **Left:** the cast itself (`MCL-STUB-107`, T5f); the memory's link with the battles' book
  (`MCL-STUB-108`); a book asked of a server played only by `play`'s test, no window game against
  `h3-server`. The lane's #1632 (M8 T5b2c3a, the hero screen on another player's turn) merged
  while this PR waited: merged in (three conflicts in `hero_play.rs`, `window.rs`,
  `hero/open.rs`: `hero_play::Fixed` takes both `waiting` and `keys`, the cast button's book
  `waiting: false`, as the cast is refused on another's turn). On another's turn the hero screen's
  Spell Book opens (design-m8 §8.25's table) and asks `Session::book`, which the engine answers
  on any turn.

### M6 T5d1 — the casts that show only a box, recorded (2026-12-11)

On `map-client/e24-m6-t5d1`, `master` at 6db9bff (unmoved while it was built). **T5d cut in two
by the user at its start** (three pieces offered: Town Portal apart from the boxes): T5d1 every
case that shows only the book's close and a box, T5d2 Town Portal below Advanced with
`hero_relocate`'s drawing. **`cross-lane`** (the user's choice, MCL-Q216): the engine's charge
of Summon Boat's "no boat" fixed inside the task. The reading by the session (design §6.23),
the build, the recordings and the checks by one worker agent (about 3.5 h, most of it the Wine
recordings and the clients' verify).

- **Read** (design §6.23): `adventure_cast_open` 0x41C2F0's tail (Cursed Ground's GENRLTXT 748
  for a spell above level 1, an anti-magic garrison's 685, both free, before the spell's own),
  `adventure_spell` 0x41C490's Fly and Water Walk (in a boat 193 for Fly, Water Walk cast and
  charged afloat; on already or Angel Wings / Boots of Levitation worn: nothing, free; else the
  spell's sound, the effect, the cost, the sound waited for), `summon_boat_cast` 0x41C8A0's exits
  (334 and 335 free; the draw first, 337 charged; a passed draw with no boat 336, **free**).
- **MCL-Q216** (asked at once, answered by the user): the survey (`E08-spells.md` §5), ADV-SPL-003
  and the engine charged 336; the code returns at 0x41CD24 with no `hero_spend_mana`, and
  `cast-boat-none` kept the mana in memory. The engine fixed: `GameState::cast` spends nothing
  after `CastFailure::NoBoat` (`SpellCast` and `CastFailed` still told, `SpellCast::cost` the
  cost the spell would have spent, no `HeroChanged`); a failed draw stays charged. Docs:
  `CastFailure`, `command.rs`, `h3-protocol`'s wire comments (no format change, no version),
  ADV-SPL-001's and ADV-SPL-003's summaries, the survey. Test
  `summon_boat_with_no_boat_to_bring_is_free_after_its_draw`; `h3-map`'s property that every
  legal cast spends its cost exempts `NoBoat`. Two golden replays moved (`spells-s415-d28`,
  `spells-s439-d28`: checkpoints and `final_hash` only, re-recorded from their own commands);
  the bot reports unchanged. The adventure and server lanes' inboxes told.
- **Recorded** (each twice under Wine, the two runs' timelines and `[[cast]]` tables the same,
  every frame exact against the viewer): `cast-fly`, `cast-fly-wings`, `cast-water`,
  `cast-water-boots` (24 lines, 7 screens each), `cast-boat-failed` (seed 7, 337),
  `cast-boat-none` (seed 1, 336, the mana 10 kept), `cast-boat-inland` (335), `cast-fly-cursed`
  (748), `cast-garrison` (the hero written on an anti-magic garrison's entrance, 685; 29, 9
  each), `cast-fly-afloat` (193), `cast-boat-afloat` (334; 53, 20 each), `cast-water-afloat`
  (cast and charged; 50, 19). **Seen:** Fly's own slot redraw leaves the mana bar as
  `hero_spend_mana`'s does (MCL-Q14 again); after a box the book's last cursor stays over the
  map (**MCL-Q217**, open: built as the original's; recommended a fix in play with the original's
  behind `--bugs original`).
- **Built** (design §6.23 "Built", *provisional*): the harness's `[[cast]]` table's `told` (the
  first box's GENRLTXT record, −1 none; older tables read as none), its `spell` from the clicked
  place when a box opens in the click's millisecond, its `mana` as the book opened;
  `h3_map_view::casts` (`CastBox`: the seven boxes, their keys `map.cast.*` and texts, the hero's
  name in 334 and 337; `refused` and `failed`, the engine's `CastReject` and `CastFailure` mapped
  to the same boxes or to nothing, for T5f's play); `Start::cast_boxes` (the adapter's
  `paint::cast_boxes`); the timeline's `Loop::cast` (a box, Summon Boat, or Fly and Water Walk:
  their sounds in `[map.cast]`), `Told::Cast`, `cast_closed` (337's cost spent at the close),
  `spend_mana`. One change outside the casts: a box that empties an action's millisecond now
  keeps the latest pointer of the actions it drops (`Loop::run`); a full `drawn` showed no other
  sequence moved. Play unchanged (`MCL-STUB-107`, T5f).
- **Checks:** `check-lane --cross-lane` (adventure 11, map-client 68, server 2, common 7 files);
  clippy `-D warnings` on `h3-game`, `h3-adventure`, `h3-protocol`, `h3-map`, `h3-map-view`,
  `h3-map-client`; the tests of those six crates; `verify-once.sh clients` verified (sandbox,
  code 81fcab92 on e0fa8a4); `h3map.py drawn` exact for the twelve, the three `cast-boat*` and the
  book's 23, every other situation and sequence the same.
- **Left:** the spell's sound's wait (`wait_for_sample`: the recordings are silent, the viewer's
  sound knows no lengths, as §5.8 left it); Fly on already not recorded (the path Angel Wings'
  recording takes); Town Portal (T5d2). Open pull requests touching the same files when this one
  opened: #1640 (sub2's T6c3a: a conflict in `h3-map-client`'s `texts.rs`), #1635 and #1637
  (inbox notes in the adventure and server lanes' `QUEUE.md`): whichever merges second takes
  `master` in, both sides kept. #1640, #1635 and #1639 merged first: `master` merged in (the
  two conflicts as expected, both sides kept); the adventure replays, `h3-protocol`'s and the
  clients' tests, clippy and `check-lane --cross-lane` passed again, and `drawn` gave the fifteen
  cast sequences and #1640's three hot-seat town sequences the same.

### M6 T5d2a — Town Portal's refusals below Advanced, recorded (2026-12-11)

On `map-client/e24-m6-t5d2a`, `master` at 0a067ce (unmoved while it was built). **T5d2 cut in
two by the user at its start** (two offered): T5d2a Town Portal's four refusals, T5d2b the cast
that lands with `hero_relocate` 0x41D930's drawing. The reading by the session (design §6.24,
written in a worktree while the clients' baseline ran), the build, the recordings and the checks
by one worker agent (about 1.5 h, 140 tool uses, most of it the Wine recordings, `drawn` and the
clients' verify). MCL-Q217 answered (b) by the user at the cut (built in T5f's play).

- **Read** (design §6.24): `hero_relocate_spell` 0x41D360's exits after the ground's tests: the
  movement points below 300 (200 at Expert) GENRLTXT 126, no town of the team 125, in a boat 136,
  then below Advanced the nearest town of the team (dx² + dy², the level dropped, the first on a
  tie) with a visitor 124; each an OK box with no picture and the record's text alone, to a human
  only, free. Also outlined for T5d2b: `hero_relocate`'s drawing (the whole view saved and
  dissolved with 33 ms steps, the view recentred, the minimap, the music).
- **Recorded** (each twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  exact; 29 lines, 9 screens each): `cast-portal-tired` (126), `cast-portal-no-town` (125; no box
  of the days left at day 1), `cast-portal-afloat` (136; boarded by the staging's walk, the
  points given back: a key's step boards with the day's points taken, so 126 would answer
  first), `cast-portal-occupied` (124: the nearest town visited by Red's second hero, a free town
  farther, no fallback). **Seen:** the cast button's key up redraws the lists with the points
  the memory holds (the sequence's `points`, written after the live part was read).
- **MCL-Q218** (found by a fifth recording, not kept; answered by the user the same day, (a)): a
  caster standing in its own town is **not** refused: `adventure_cast_open`'s lift
  (`mobilize_hero` 0, 0, 1; `hero_select`; `hero_hide` 0x4D76E0 sets the town's visitor to −1 at
  0x4D77A5) leaves its own town, the nearest, free, and the cast lands on it (300 points and 16
  spell points spent at 564, no move). The engine refuses it (`CastError::Occupied`,
  TWN-TPT-002); the user had it made the original's in every profile, inside T5d2b with the
  landing (`cross-lane`; from Advanced the town listed too, T5e).
- **Built** (design §6.24 "Built", *provisional*): `h3_map_view::casts` `TOWN_PORTAL` and the
  boxes `Tired` (126), `NoTown` (125), `OnLand` (136), `Occupied` (124), free, their keys
  `map.cast.tired`, `.no-town`, `.on-land`, `.occupied`; `refused` maps Town Portal's
  `NoPoints`, `NoTown`, `InBoat`, `Occupied` to them at every mastery (Dimension Door's
  `NoPoints`, the same box, left to T5e); the timeline plays them through `cast_told` as T5d1's
  boxes. One change outside the boxes: `Loop::cast_open` takes the points memory holds before the
  lift's redraw (`Loop::spend`); a full `drawn` showed no other sequence moved. Play unchanged
  (`MCL-STUB-107`, T5f).
- **Checks:** clippy `-D warnings` on `h3-map-view` and `h3-map-client`, their tests (885 and
  143); `check-lane` (map-client 26 files, common 2); `verify-once.sh clients` verified
  (sandbox, code 1625a67b on ec40088); `h3map.py drawn` in full: the four new sequences exact,
  every other situation and sequence the same; `verify --scope map-client --with-original-data`
  with no failing step.
- **Left:** the cast that lands (T5d2b) with MCL-Q218's engine fix; the door's 126 (T5e).

### M6 T5d2b1 — Town Portal's landing below Advanced, recorded (2026-12-14)

On `map-client/e24-m6-t5d2b1`, `master` at 1a3b0f1 (367edcb merged in before the pull request).
**T5d2b cut in two by the user at its start** (three offered: the landing then the fix, the fix
then the landing, whole): T5d2b1 the landing (the map client only), T5d2b2 the engine's fix
(MCL-Q218 (a)) and the in-town recording. The reading by the session (design §6.25, while the
setup's baseline ran); the build, the recordings and the checks by one worker agent (about 2 h,
210 tool uses, most of it `drawn` and the clients' verify). The VM restarted twice during the
setup (nothing lost).

- **Read** (design §6.25): `hero_relocate` 0x41D930 with Town Portal's (0, 1, 0) and a human:
  `hero_select` (hero, 0, 0, 1) (put back and lifted again, the view centred on the old tile, the
  screen shown), the spell's sound, the view drawn unseen, `path_cancel` (1, 1, 1), the corner the
  entrance less (9, 8) and the underground button, the tile written and `reveal_disk`, no
  `hero_show` (the hero stays lifted), `screen_save_rect` (8, 8, 592 × 544), `adventure_full_update`
  (0, 0) unseen and `screen_dissolve` with −1 over the view alone, the sound waited for (none
  under the harness), the music, `minimap_redraw` shown, `adventure_mouse_again`; then the spell's
  tail (`town_heroes_learn_spells` 0, the points, the mana and the slot, goal 10's test) and
  `status_window_choose` (1, 1, 1). `docs/exe/map.toml`'s `hero_relocate` updated.
- **MCL-Q219** (found by the reading, asked at once, answered (a) by the user conditionally; the
  evidence run confirmed it): the traveller lands lifted, so the town's visitor is −1 at
  `town_heroes_learn_spells` and it learns nothing at the landing (only at its next visit); the
  engine teaches it at the arrival (TWN-TPT-003). Recorded once, not kept
  (`seq-cast-portal-guild`: the destination with a Mage Guild level 1): the book after the landing
  listed Town Portal alone, after the town screen the guild's five too. Built in T5d2b2 with
  MCL-Q218 (`cross-lane`).
- **Recorded** (twice under Wine, the timelines and the `[[cast]]` tables the same, every frame
  exact, no masks): `cast-portal-lands` (36 lines, 14 screens): in the click's millisecond the
  view at the new corner's level, the hero on the entrance still lifted, the book's last cursor
  kept; the view's rectangle alone changing from 333 to 531; at 564 (the eight steps after the
  click) the minimap, the points 1760 to 1460, the mana 30 to 14 (the slot's mana bar unchanged,
  MCL-Q14), the adventure cursor, two objects' steps. The reveal: 21 tiles (radius 5). Not
  recorded: the landing on the other level (the harness puts nothing below; built from the reading).
- **Built** (design §6.25 "Built", *provisional*): the harness's `[[cast]]` tables' `to` and
  `revealed` (the explored tiles read when the book opens: the landing writes the tile and reveals
  in the click's millisecond); `live::Cast::to`, `revealed`; `[map.cast]` `relocate`,
  `town_portal` (`telptout.wav`); the timeline's `Loop::relocate` (a `Dissolving` over the view's
  rectangle, `Then::Relocated`) and `Loop::relocated` at the dissolve's end (the cost's
  millisecond, else `Unplayable::Cast`); no `to` or a boat moved: `Unplayable::Spell`. Play
  unchanged (`MCL-STUB-107`, T5f).
- **Checks:** clippy `-D warnings` on `h3-map-view` and `h3-map-client`, their tests (897 and
  145) and the harness's Python tests; `h3map.py drawn` in full (the new sequence exact, every
  other situation and sequence the same; 177 sequences); `verify-once.sh clients --base
  origin/master` verified (coverage 100 %, code e1184c60 on c41d674); `check-lane` (map-client
  17 files, common 5); `verify --scope map-client --with-original-data` with no failing step.
  After `master`'s merge (367edcb, the chat: other files) the two crates' tests and `check-lane`
  again; CI ran the full verify on the pull request.
- **Left:** T5d2b2 (MCL-Q218 (a) and MCL-Q219 (a), `cross-lane`; `cast-portal-in-town` and
  `cast-portal-guild` recorded and kept); the landing on the other level unrecorded.

### M6 T5d2b2 — Town Portal in the caster's own town; no learning at the arrival (2026-12-15)

On `map-client/e24-m6-t5d2b2`, `master` at dff60b7 (a069861 merged in by the worker, 1b4ca9e
before the pull request). **Taken whole by the user** at its start (three offered: whole, cut by
fix, engine first). One worker agent built it (48 minutes, then the session's server stopped
overnight and restarted the VM: the engine's commits were pushed, the recordings' files kept;
resumed from its transcript the next morning, about 2.6 h more, 100 tool uses). `cross-lane`
(adventure, town; the ai lane's stub): the user's consent with MCL-Q218 (a) and MCL-Q219 (a).

- **Engine** (design §6.26): the caster is no obstacle to its own town (`portal.rs`
  `heroed(pos, caster)`; below Advanced it lands on the same tile, from Advanced its own town is
  listed); Town Portal's arrival teaches the garrison hero alone (`guild::learn_garrison`), the
  traveller at its next trigger. TWN-TPT-002, -003, TWN-GLD-005 amended, the travel survey
  corrected; AI-STUB-43 amended (the ai lane's Town Portal walk, merged meanwhile). Tests in
  `h3-adventure` (`the_caster_is_no_obstacle_to_its_own_town`, the refusal by another hero),
  `h3-game` `travel.rs` (no learning at the arrival, `Open` and `Revisit` teach), `h3-map`'s
  travel map and the plans' oracle. No replay or bot report moved (180 adventure replays, the
  battle replays, both bot reports identical). Bench `legal-travel-36`: 51.0 M Ir on `master`,
  49.9 M on the branch (−2.2 %, −1.43 % on the stored baseline): inside the gate, no re-baseline.
- **Recorded:** `cast-portal-in-town` (28 lines, 7 screens, exact twice; no timeline change).
  **Not kept:** `cast-portal-guild` (design §6.26: the book's close with no cast unbuilt, no
  screen kept while the book shows); dropped, the agent's choice; the Escape close to T5f.
- **Inboxes:** adventure, town and ai (`QUEUE.md`), for review.
- **Checks:** clippy `-D warnings` and the tests of `h3-adventure` (793), `h3-game` (1027),
  `h3-map`, `h3-sim` (164), `h3-map-view` (898), `h3-map-client` (146), the harness's Python
  tests (85); `h3map.py drawn` in full (every other situation and sequence the same);
  `verify-once.sh clients --base origin/master` verified (code 6f62b2a1 on ff0d280);
  `check-lane --cross-lane`; `cargo check --workspace --all-targets`; the scoped verify with
  original data, every step passing but `check-lane` (by design on a `cross-lane` branch).
- **Left:** T5e, T5f (with the book's Escape close); the landing on the other level unrecorded.

### M6 T5e (part A) — Dimension Door's and Scuttle Boat's target dialogs, recorded (2026-12-15)

On `map-client/e24-m6-t5e`, `master` at 60c9b42. **T5e taken whole by the user** at its start
(offered cut at its seam), built in two parts at that seam: part A the target dialogs (this
entry), part B Town Portal's town list from Advanced. One worker agent read, built, recorded and
checked part A (the session's clients baseline verified on 60c9b42 first, code 8053f87a).

- **Read** (design-m6 §6.27): `adventure_spell_cast` 0x41D090 and `scuttle_boat_cast` 0x41CDF0
  again whole (the boxes' records and their human tests, the door's minimap before 732 and after
  71, the scuttle's none, the door's sound Town Portal's `TELPTOUT`, the scuttle's dissolve
  Summon Boat's box), `door_target_proc` 0x491900 and `scuttle_target_proc` 0x491D00 whole (the
  redraw strictly past the deadline, Escape, the cell's test and cursors 0x29 and 0x2A, the left
  and right presses on the area), `scuttle_target_create` 0x491AF0 (read: the door's with its own
  vtable), `door_target_destroy` 0x491890 (named). `docs/exe/map.toml` updated.
- **MCL-Q220** (found by the reading, confirmed by `cast-door-lands`' cursor at 600): the lifted
  caster's own tile takes Dimension Door in the original; the engine refuses it (`NotFree`).
  Asked, not changed (the engine is T5f's; no recording depends on it).
- **Recorded** (each twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  exact, no masks): `cast-door-lands` (51 lines, 22 screens), `cast-door-cancel` (33, 11: the
  right button), `cast-door-water` (32, 10: 71 charged), `cast-door-used` (29, 9: 339),
  `cast-door-tired` (29, 9: 126), `cast-scuttle` (40, 18: seed 1, the boat dissolved),
  `cast-scuttle-failed` (31, 10: seed 7, 338 charged), `cast-scuttle-cancel` (33, 11: Escape).
  The first runs found two harness faults under a target dialog (the `spell` 0, a box with no
  text): fixed, and the frame check of the first runs repeated with `frames --reuse`.
- **Built** (design-m6 §6.27 "Built", *provisional*): the harness's right button (`rpress`,
  `rrelease`), a hero's `doors`, the `[[cast]]` table's `scuttled`; `h3_map_view::casts`' four
  boxes and their keys, `refused` for the door's 126 and 339, `failed` by spell (338, 71); the
  timeline's target dialog (`Targeting`, `target_step`, `target_act`, `target_chosen`,
  `target_cancelled`, `scuttle`, `scuttled`), the door's landing through `Loop::relocate`. Play
  unchanged (`MCL-STUB-107`, T5f).
- **Checks:** clippy `-D warnings` on `h3-map-view` and `h3-map-client`, their tests (931 and
  156) and the harness's Python tests (88); `h3map.py drawn` in full on the merged tree (the eight
  new exact, every other situation and sequence the same; the 20 scripted `game-*` sequences not
  drawn: no engine binaries in the sandbox, and none casts either spell); `verify-once.sh clients
  --base origin/master` verified (coverage 100 %, code 824877cb on cee6355); `check-lane`
  (map-client 47 files, common 6); `verify --scope map-client --with-original-data` with no
  failing step. `master` merged in twice (#1679 to #1682; no conflict).
- **Left:** part B (Town Portal's town list from Advanced, `town_gate_dialog_create` 0x5C1AB0);
  MCL-Q220's answer (T5f's engine and play); a door from a boat, a click on the caster's own
  tile and the door's Escape unrecorded.

### M6 T5e (part B) — Town Portal's town list from Advanced, recorded (2026-12-15)

On `map-client/e24-m6-t5e` after part A (head 6d95f51, `master` a437253 merged in). One worker
agent read, built, recorded and checked part B.

- **Read** (design-m6 §6.28): `town_gate_dialog_create` 0x5C1AB0 whole (its drawing: the
  background in the viewing player's colours, the title and line, the caller's picture, nine rows,
  the selection's frame `TPGateS.pcx`, the bar `OvButn2.def` over `sliderV.pcx`, the OK and Cancel),
  `town_gate_dialog_row` 0x5C25B0 whole, `_run` 0x5C2770 and `_proc` 0x5C2840 again, the bar's
  callback 0x5C2980 (named `town_gate_dialog_scrolled`), `hero_relocate_spell`'s list and cancel
  again (the create's argument 1, the cancel nothing shown and free), `town_castle_gate`'s create
  (0) and texts (JKTEXT 40 and 41, kind 0x18); the text item's and the bar's messages.
  `docs/exe/map.toml`, `structs.toml` (`town_gate_dialog`'s +0x78) updated. No question: the list's
  members and order, the cancel's cost and the landing are the engine's (`portal_targets`,
  T5d2b2).
- **Recorded** (each twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  exact, no masks): `cast-portal-list` (43 lines, 18 screens), `cast-portal-list-cancel` (23, 8:
  Escape, free), `cast-portal-list-own` (34, 11: the caster's own town listed, row 0, Enter),
  `cast-portal-list-scrolled` (46, 20: ten towns, the bar's arrow, the tenth town). The reading's
  guess that the hidden selection's frame takes row 0's press was refuted by
  `cast-portal-list-own` (row 0 chosen at once) before the dialog was built.
- **Built** (design-m6 §6.28 "Built", *provisional*): `h3_ui::town_gate` (common, additive; the
  town screen's Castle Gate to share it, §6.28's last point for sub-lane `map-client-sub2`); the
  harness's `[[cast]]` `gate`; the viewer's `Cast::gate`, `[town_gate]`, `map.cast.portal-choose`,
  `Start::cast_gates`, `Draw::gate`, the timeline's `gate_open`, `gate_act`, `gate_chosen`,
  `gate_cancelled`; `casts::portal_list` for T5f's play. Play unchanged (`MCL-STUB-107`, T5f).
- **Checks:** clippy `-D warnings` on `h3-ui`, `h3-map-view`, `h3-map-client`, their tests (h3-ui
  244, h3-map-view 944) and the harness's Python tests (89); `h3map.py drawn` in full (the four
  new, every other situation and sequence the same; the 20 scripted `game-*` and `battle-*` not
  drawn: no engine binaries in the sandbox, none casts Town Portal), `drawn --record` for the
  four; `verify-once.sh clients --base origin/master` verified (coverage 100 %, code ec185fb on
  069433b; a first run found the timeline's and the dialog's untaken paths, a second a gate row's
  fields: their tests added); `check-lane` (map-client 68 files, common 10); `verify --scope
  map-client --with-original-data` with no failing step. `master` merged in (8f35677, no
  conflict). The session's server stopped once at 15:55 (the VM restarted at 18:34, nothing
  lost: the coverage fix resumed from the working tree).
- **Left:** T5f (play: the list from `legal_cast_targets` through `casts::portal_list`); the
  town screen's Castle Gate (sub-lane `map-client-sub2`) shares `h3_ui::town_gate` (design-m6
  §6.28's last point); an empty list and an ally's town unrecorded.

### M6 T5f1 — the casts without a target in play (2026-12-15)

On `map-client/e24-m6-t5f1`, `master` at 2620958 (the cut's docs commit on top), merged with
11faddd (E24 M8 T6b1 #1697, E31 T6e4b1 #1698) and f138751 (E24 M7 T7c1 #1699); no conflict. **T5f cut in two by the user** at its
start (four offered: by target, three, the engine's change first, whole): T5f1 the casts without a
target (this entry), T5f2 those with a target. One worker agent read, built, recorded, played and
checked it (about 3.5 h; the session's clients baseline verified on f33eb08 first).

- **Read** (design-m6 §6.29): `adventure_cast_open` 0x41C3B7 (0x7801: the book closed, nothing
  after), `adventure_spell` 0x41C490's cases 2 and 4: Visions its sound, GENRLTXT 66 to a human,
  the cost after the box; **Disguise its sound and the cost, no box** (the E12 T28b inbox note's
  "Disguise's likewise" refuted, by `cast-disguise` too). No question.
- **Recorded** (each twice under Wine, the timelines and `[[cast]]` tables the same, every frame
  exact, no masks): `cast-visions` (29 lines, 9 screens), `cast-disguise` (24, 7), `cast-escape`
  (24, 7: Escape's close, `spell = -1`; the adventure cursor at the close, which the first run's
  viewer missed by its 38 pixels: fixed, then `frames --reuse`).
- **Built** (design-m6 §6.29 "Built", *provisional*): `live::Cast`'s `spell = -1`
  (`casts::CLOSED`), `played`, `points`, `spends_at`, `closed`; `casts::CastBox::Visions` (66,
  `map.cast.visions`), `[map.cast]` `visions` and `disguise`, `casts::played` (`Answered`); the
  timeline's `book_close` (a recording's click or key, play's host's close after the loop's turn:
  `book_closing`), `book_closed`, Visions' sound, Disguise as Fly, `Loop::add_cast` and
  `Replay::add_cast`, play's points at a landing's end, MCL-Q217 (b) in `cast_closed` under
  `Bugs::Fixed` (the comparisons `Bugs::Original`: (a)); `notice::Notice::World`
  (`map.stub.world`, `MCL-STUB-109`). Play: `Session::cast` (the `Host` seam's `play`, the hot
  seat's and a server's alike; `window::Refusal`), `book_play::Hosted::chosen`,
  `crate::cast_play` (the routing, `hero_name`), the window's book close giving every close its
  cast (`start` and the replay; the box laid out; a landing's reveal grown into the painter,
  `paint::live_told`). `MCL-STUB-107` narrowed to the casts with a target (T5f2).
- **Played:** `clients/map/games/book-casts.window.txt` on `map/book/book-casts.toml` with
  `--drawn-cursor`: a failure's box (336), a refusal's (335), Escape, Visions (66), View Earth's
  notice, Fly, Summon Boat's boat made at Expert, Town Portal's landing below Advanced: **178 of
  178 frames read back exact, 178 of 178 changes the headless loop's** (218 of 218 made afresh the
  same).
- **Tests:** `casts::tests::played` (the engine's answers of a writer's game turned into casts;
  unit tests: one build measures the casts' functions, the coverage gate's trap),
  `timeline::tests::played` (play's Fly drawn as `cast-fly`'s, the replay's landing with the
  engine's points, MCL-Q217 (b), the close with no spell, Visions and Disguise), the three new
  sequences replayed (`CASTING`), `live::tests` (`spell = -1`), the sound counts,
  `play::tests::play_s_spell_books_close_on_a_cast_and_share_their_memory` (`cast_play::closed`
  through the hot seat: Dimension Door and Town Portal from Advanced not cast, View Earth's
  notice, Summon Boat's 335, Visions' 66 charged).
- **Checks:** clippy `-D warnings` on `h3-map-view` and `h3-map-client`, `h3-map-client`'s tests
  (164); `h3map.py drawn` in full on the branch before the merge: every situation, sequence and
  set the same, the three new recorded (`drawn --record`), the 20 scripted `game-*`, `battle-*`
  and `seat-*` drawn with the release engine binaries (`H3_ENGINE`), the same; after the merge the
  36 `cast-*` sequences drawn again (the same) and the window game played again (178 of 178).
  `verify-once.sh clients --base origin/master` verified (coverage 100 %, code 72d7a074 on
  f4003cf, after `master` f138751 merged in: E24 M7 T7c1 #1699, no conflict; a first run found
  the hosted close's refused cast untested: its test added);
  `check-lane` (map-client 41 files, common 4); `verify --scope map-client --with-original-data`
  with no failing step.
- **Left:** T5f2 (`MCL-STUB-107`); the view of the world (`MCL-STUB-109`, E12 T34); a server's
  window game with a cast; Summon Boat's failed draw (337) and Disguise in play by the tests alone.

### M6 T5f2 — the casts with a target in play (2026-12-15)

On `map-client/e24-m6-t5f2`, `master` at 5f78f3b (the task's docs commit a3e60e5 on top), merged with 0692fda (#1703, #1705: E09 T92 took protocol v143 and moved the faithful core hash, conflicts in `h3_game`'s `check_cast` and the version note resolved; #1706). The session's server stopped once (the VM restarted, nothing lost).
**Taken whole by the user** at its start (four offered: three, two by spell, the engine first,
whole); the targets by a new `GameQuery::CastTargets` (the user's choice of three). One worker
agent built, recorded, played and checked it (the session's clients baseline verified first).
`cross-lane` (the adventure and server lanes' crates; the battle lane's packs and `h3-harvest`
through the shared branch): the user's consent with the task.

- **Shared first:** `shared/e24-m6-t5f2-door-quirk` (42ae9f2, c501709, master merged in 71a172b,
  4b7bbc4; `h3-content` is a shared path): **ADV-QUIRK-86** `quirk.adventure.door_onto_own_tile` (`QuirkFlag(92)`, the registry's
  93) in both profiles of `packs/base/core.toml` and `h3-harvest`'s text, the ledger's entry;
  the faithful core hash 0xd5626d0974be8038 (master's after E09 T92) → 0xb2c741512b0dece8 (176 replay headers,
  `h3-server`'s record test, both bot reports' `engine` line); `docs/06-security.md`'s "A cast's
  targets". Merged into the task's branch; **its pull request must merge first.**
- **Engine** (design-m6 §6.30): `h3_adventure`'s `door_caster` (the caster no obstacle on its own
  tile under the flag: the check, the listing, the effect), `check_cast_ready`; `h3_game`'s
  `cast_target_refusal`, `check_cast_ready` (`check_cast` split); ADV-SPL-008, GAM-SPL-001
  amended. **Protocol v145** (E09 T92a and E12 T31 took v143 and v144): `GameQuery::CastTargets` / `GameAnswer::CastTargets` (the targets
  and, the agent's addition, the refusal before them: the boxes before the dialog). No golden
  replay moved (the 180 and the three shipped verified), no bot report (regenerated: only the
  shared branch's `engine` line), `h3-sim`'s 165 tests unchanged; the computer's door walk never
  targets its start.
- **Recorded:** `cast-door-own` (32 lines, 10 screens, exact twice: the landing in place, the
  points 1760 to 1460, the mana 30 to 5); the first run's viewer lacked the points' line (no
  recorded timeline yet), `frames --reuse` exact once it was copied in.
- **Built** (design-m6 §6.30 "Built", *provisional*): the book's close waiting for the targets
  (`book_play`), `cast_play`'s routing and `chosen`, `Session::cast_targets` and the cast's
  target; `casts::targeting`, `answered`, `tiles`, `Cast::targets` and `answered`, the timeline's
  target asks (`Loop::target_asked`, `add_target`, `Replay::add_target`, `TargetAsked`), the
  cursor on the engine's targets, the cancel's 732 asking nothing, the list from
  `engine::portal_towns` laid out by `Painter::cast_gate`; the window answering a target before
  a change at or after it is shown. `MCL-STUB-107` lifted.
- **Played:** `clients/map/games/book-targets.window.txt` on `map/book/book-targets.toml` with
  `--drawn-cursor`: the scuttle (sunk), the door's cancel (732), landing, own tile and refusal
  (339), Town Portal's list (the second town): **222 of 222 frames read back exact, 222 of 222
  changes the headless loop's, 257 of 257 made afresh the same** (the first two runs showed the
  click's frame before the answer: 3 changes; fixed).
- **Master merged** twice more: 0692fda's successors (#1710, and #1712 E12 T31, which took protocol
  v144: the query is **v145**; conflicts in `h3-protocol`'s query files and tests, `h3_game`'s
  exports, `testing.rs`' flags and the server inbox, resolved); the faithful core hash with the
  flag on master's 0xb2c741512b0dece8 (the shared branch re-patched after #1705).
- **Checks:** clippy `-D warnings` on `h3-adventure`, `h3-game`, `h3-protocol`, `h3-content`,
  `h3-harvest`, `h3-server` and the clients' workspace; tests of `h3-adventure` (833),
  `h3-game` (1054), `h3-protocol` (284), `h3-server` (206), `h3-sim` (166), `h3-map-view` (987);
  the 180 adventure replays and the three shipped verified (release `h3`); both bot reports
  regenerated, unchanged but the `engine` line; `h3map.py drawn` in full (`cast-door-own` new and
  recorded, every other situation and sequence the same, the scripted ones with the release
  engine binaries); `verify-once.sh clients --base origin/master` verified (code 7a024293 on
  9589f9e; earlier runs found rustfmt, a test session's `cast`, and six regions: fixed);
  `check-lane --cross-lane` ok; the scoped verify with original data, every step passing but
  `check-lane` (by design). Bench: CI's `bench-check` failed on `random-play-spells-36` (+2.87 %, `master` +0.70 %);
  measured by the lead against `master` 09eb603 in the sandbox: the same functions at the same cost
  per call (`search` 211.8 K Ir a call on both; its calls 13 777 → 14 166, `walking_step`'s
  +3.8 %, `cast_targets`' calls −2.9 %, the door's code +2 M Ir): the random agent draws the
  caster's own tile under `faithful`, so the games change course. Re-baselined at 5 484 705 463
  (+2.16 % on `master`), the reason in the workload's description.
- **Left:** design-m6 §6.30's "Left"; the shared pull request merges first.

### M6 T6a — a Shipyard's boat dialog, read, drawn, recorded and in play (2026-12-16)

On `map-client/e24-m6-t6ab` (T6a and T6b taken together by the user, one branch, the Shipyard
first), `master` at dddaeaf (883af02 merged in). One worker agent read, built, recorded, played
and checked T6a. No engine change: the engine's `OfferKind::Boat`, `ShipyardBlocked`,
`OfferRefused`, `BoatBuilt` and ADV-SHY-001 to -003 agree with every rule read; no question.

- **Read** (design-m6 §6.31; `docs/exe/map.toml`): `shipyard_dialog_create` 0x5D1EF0 whole (its
  items, the boat's group 7 on an adventure DEF, Build's two disabled states),
  `shipyard_dialog_proc` 0x5D25A0 (new: the status line's hover, the boat's 100 ms steps on the
  map's frame deadline, no right button), `visit_shipyard` 0x49E2E0 again (52's box at (208, 40),
  the 64 boats' test reached only with another class's entrance on the tile), `town_screen_proc`'s
  case 6 (the town's run, for M7), `dialog_def_draw`'s type switch.
- **Built** (design-m6 §6.31 "Built", *provisional*): `h3_ui::shipyard` (common, additive) and
  its layout `[shipyard]`; `h3_map_view::shipyard` (the keys `map.shipyard.*`, the visit's facts,
  the boxes, 52's place); `asks::Ask::Shipyard` (`Seen::boat`, `Seen::taken`, `Reply::boat`); the
  timeline's `Question::shipyard`, `Answer::boat`, `Draw::shipyard` and `Loop::shipyard_open`,
  `shipyard_step`, `shipyard_act`; the adapter's dialog and 52's box (`box_placed`); play:
  `visits::opened`'s and `live`'s Shipyard, `visits::shown`'s boxes, the window's Enter and Escape
  to the dialog; `Notice::Shipyard` and its own key `map.stub.shipyard` gone; the harness leaves
  the dialog out of `Mem.message_box` (`SHIPYARD_VTABLE`, its test `ShipyardDialog`).
- **Recorded** (each twice under Wine, every frame exact, no masks; `seq-shipyard` and four
  variants): `shipyard-build` (38 lines, 15 screens), `shipyard-cancel` (34, 14),
  `shipyard-hover` (53, 25), `shipyard-right` (38, 17), `shipyard-flag` (34, 14),
  `shipyard-poor` (30, 7), `shipyard-taken` (30, 7), `shipyard-blocked` (30, 7). Two earlier runs
  not kept (situations explored only from the start: the step's reveal differed; the pointer over
  grass at the close: MCL-Q92's cost). **Not recorded:** a disabled Build (the town's alone),
  ADVEVENT 189, the click on an own Shipyard (mode 8), 64 boats, a town's dialog (M7's T6e).
- **Played:** `clients/map/games/shipyard.window.txt` (`--drawn-cursor`): Escape declines, Build
  builds, the boat tile then taken shows 52: 157 of 157 frames read back exact, 178 of 178 made
  afresh the same, 157 of 157 changes the headless loop's (the first run quit at the dialog's
  Escape: the window took it for quit; fixed).
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's T6e: the module, the town's run). `MCL-STUB-7`
  narrowed in `docs/stubs.toml`.
- **Checks:** the tests of `h3-ui` (177), `h3-map-view` (999 and its integration tests) and
  `h3-map-client`; the harness's Python tests (`test_h3map`, 90); `h3map.py drawn` in full (the
  eight new recorded, every other situation and sequence the same, the scripted ones with the
  debug engine binaries) and again for the eight on the final build (the same);
  `verify-once.sh clients --base origin/master`: `verify-once: clients verified (sandbox) code
  2f294758070b15129b4078003365c62aa67c61c7 on bf9097ffa4e5a3fc5de6dec1ef54846159652273` (an earlier
  run found three regions: the dialog's step's unreachable branch and the answer's other events;
  fixed); `check-lane` (map-client 65 files, common 11, not cross-lane); `verify --scope
  map-client --with-original-data` with no failing step (exit 2 by design); `exe.py check` and
  `cited` (0 not covered).
- **Left:** design-m6 §6.31's "Left"; T6b (the University) next on this branch.

### M6 T6b — the University's dialog, read, drawn, recorded and in play (2026-12-16)

On `map-client/e24-m6-t6ab` after T6a (`master` merged in at 3cb54e8). One worker agent read,
built, recorded, played and checked T6b (its first run lost to a VM restart before any commit;
resumed from its reading). No engine change: the engine's `DecisionView::University`, its
`SlotState`s, `UniversityAnswer` and protocol v88's `UniversitySeen` give every fact the dialog
shows; one order of two refusals' texts differed (**MCL-Q221**, written with options; the
client shows the engine's state). **MCL-Q221 answered (a) by the user** (the lead, after the
worker): `h3_heroes::university_slot` tests the class's weight before the room, as the original
(`cross-lane`, `h3-heroes`; HER-CHG-004 amended; the unit test's eight-skill case now `Barred`
for a skill the class weighs 0); no rule's outcome changes (the engine tests only `Open`).

- **Read** (design-m6 §6.32; `docs/exe/map.toml`): `university_dialog` 0x5EF500 whole (two
  pages of items, the flag's picture, the town's place (135, 206) and the map's centring by
  `dialog_place` 0x5FF240), `university_dialog_run` 0x5F0A20, `university_slot_state`,
  `university_slot_click` and `university_learn` again, `university_cancel` 0x5F0E00,
  `university_ok` 0x5F0EF0, the icons' `university_skill_item_click` 0x5EF490 (their vtable
  0x643BA0), `university_dialog_hint` 0x5F0DC0, the vtable 0x643BD8 whole, the slots' tables
  0x643B60 and 0x643B80, Help.txt's records 631 to 634 (`university_hints` 0x6A7DD8); the
  DEF button's hover and press skipped while disabled (0x20) and passed on.
- **Built** (design-m6 §6.32 "Built", *provisional*): `h3_ui::university` (common, additive) and
  its layout `[university]`; `h3_map_view::university` (the keys `map.university.*`, the
  engine's University laid out, its boxes and answers, a press's and a release's move);
  `h3-map-view university`; play's `crate::university_play` (`HostedWindow::University`,
  `paint::hosts_window`); the harness's `h3map.py university` and `h3mem.write_university`.
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing;
  `clients/map/university/`, three situations): thirty recordings (design-m6 §6.32
  "Recorded"), among them two closing ones compared by the hero's skills and the treasury
  (`learn-closed`, `leave-escape`). The first run differed in ten: the status line after a
  click (the original's press and release are moves: ours now re-hovers) and the poor
  situation's engine at Normal's gold (Impossible's zeros since); both fixed before the two kept
  runs. **Not recorded:** the town's (M7's T6e), MCL-Q221's case, the turn's time.
- **Played:** `clients/map/games/university.window.txt` (`--drawn-cursor`, on
  `university-wizard`'s map; play's game draws its own four skills): Fire Magic's hint, its
  purchase page, Cancel, Buy (the engine's `Buy`), Necromancy's 606 box, Mysticism's
  description held, OK (the engine's `Leave`, 18 000 gold on the bar), the University again,
  Escape: **61 of 61 frames read back exact, 72 of 72 made afresh the same, 61 of 61 changes
  the headless loop's**. A first run ended at the purchase page (`univers2.pcx` not decoded:
  the hosted dialog now decodes both pages as it opens) and a second clicked by the wrong
  skills (the command's game and play's draw differently: the script follows play's).
- **The side check** (T6a's lesson 4): over Town Portal's town list and a cast's target dialog
  Escape was play's quit (the window took the box keys for a message box and the Shipyard's
  dialog alone). Fixed: `Loop::box_keys` and `Replay::box_keys` join the window's check (tests
  in `timeline::tests::gates`, `targets`, `played_targets`).
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's T6e: the module, the town's run). `MCL-STUB-7`
  narrowed in `docs/stubs.toml`. MCL-Q221 in `docs/OPEN-QUESTIONS.md`.
- **Checks:** the tests of `h3-ui` (261), `h3-map-view` (999 and `tests/university.rs`) and
  `h3-map-client`; the harness's Python tests (`test_h3map`, 92: the set's list and
  `write_university`); `h3map.py drawn` in full (56 situations and the sequences, the thirty new
  among them, 0 not the same) and `university --drawn`; `verify-once.sh clients --base
  origin/master`: `verify-once: clients verified (sandbox) code
  34e9b37549656140b91d9699acb90e540d6c6bc1 on 457f9197d96517e5b7c3f6a59de8b67d61270162` (two
  earlier runs found four regions, a dead early return and the module's draws and moves without
  a child, then a format); `check-lane` (map-client 81 files, common 16, not cross-lane); `verify
  --scope map-client --with-original-data` with no failing step (exit 2 by design); `exe.py
  check` and `cited` (0 not covered).
- **Left:** design-m6 §6.32's "Left"; T6c (the map Tavern) next.

### M6 T6c1a — the tavern's rumour in the engine (2026-12-17)

On `map-client/e24-m6-t6c1` (`master` merged in at 9a4fbab and 19fce5d: E12 T34a took the adventure
part v36, the rumours' v37), T6c1's first part (MCL-Q222: the rumour modelled in the engine before
the dialog). One worker agent read, asked, built and checked it, `cross-lane` into the adventure,
server and town lanes' paths (the user's consent).

- **Read** (design-m6 §6.33; `docs/exe/map.toml`, `structs.toml`): `rumour_pick_map` 0x4CCFB0
  and `rumour_pick_special` 0x4CD170 whole (both unnamed until now), the two draws' sites
  (`new_game_rumour_roll` 0x4C0451, `week_rumour_roll` 0x4C8D48), the map read's rumours
  (0x4C29B9), the reset (`game_state_setup` 0x4CDF20, inferred), `rumour_terrain_texts`
  0x6A5D24, the game's `rumour`, `rumour_texts_used` and `map_rumours` fields. Compared with
  VCMI (develop's `NewTurnProcessor`) and the wiki's Tavern page.
- **MCL-Q223** (asked, answered the same day by the user): the leader's texts rank the row after
  their statistic (the fourth an unwritten row) and the Grail's direction reads the column alone:
  both **fixed in both rulesets**, no quirk flag; the Grail's terrain told as the original (E09
  decision 284 amended). MCL-Q222's text pick fixed in both as ruled.
- **Built** (GAM-RUM-001 to -005): `h3_game::rumour` (`Rumour`, `LeaderStatistic`, `Region`,
  the draw at the build and each week's first day, `rumour` the query), `Rumours` in the hero
  pool's block, `h3_adventure::RumourParams` (`[params.rumours]`, the base pack's numbers),
  `GameSetup::rumours` (the import), `GameQuery::Rumour` and `GameAnswer::Rumour` on the wire;
  `StreamId::RUMOURS` (9) in `shared/e24-m6-t6c1` (merged into the branch so that it builds), with
  ADR-0017 points 2, 4, 9 and `docs/06-security.md`. `TWN-STUB-25` lifted; no stub added.
- **Versions:** protocol v149, game state hash v51, map import v41, adventure ruleset part v37
  (content hash `0x37cafd4eb7bf5ecf`); 183 adventure goldens re-recorded (only hash and version
  lines moved) and the two bot reports' engine line. **Bench:** `day-start-towns-36` +8.17 %
  and `month-start-builds-36` +3.98 % against master in the same sandbox, re-baselined (the
  week's rumour, a leader's guild values); `day-start-xl-144` +1.88 %, `random-play-economy-36`
  +0.02 %.
- **Told:** the adventure, server and town lanes' inboxes (2026-12-17).
- **Checks:** `cargo fmt`, workspace clippy (`-D warnings`); `verify --scope adventure --summary`
  with no failing step but `check-lane` (cross-lane by design) and coverage's four regions of
  `master`'s own `setup.rs` (the adventure TRAPS' known gap; a first run's `rumour.rs` return
  region fixed); `check-lane --cross-lane` ok; the bench gate over all 46 adventure workloads
  (four re-baselined, above; every other inside +2 %); the tests of `h3-protocol` (288),
  `h3-server` (206; `tests/record.rs`' army-dialog hashes moved) and `h3-sim` (168); `h3
  adventure verify` over the 183 goldens (the three shipped maps' with the original data);
  `exe.py check` and `cited`. No `clients/` code changed.

### M6 T6c1b — the tavern dialog, read, drawn and recorded (2026-12-17)

On `map-client/e24-m6-t6c1` after T6c1a (`master` merged in at c662baf: #1726's `StreamId::RUMOURS`
and sub2's M7 T8b, the press samples). One worker agent read, built, recorded and checked it (its
first run stopped by a VM restart after its first commit; resumed from the disk). Play is T6c2's.

- **Read** (design-m6 §6.34; `docs/exe/map.toml`, `structs.toml`): `tavern_dialog` 0x5D7EC0 whole,
  its constructor `tavern_dialog_create` 0x5D70B0, its procedure `tavern_dialog_proc` 0x5D7B30 whole
  (until now read at its guild's button), `tavern_dialog_hint` again (its redraw without the
  screen), the vtable's `tavern_dialog_delete` 0x5D7880, `tavern_dialog_show` 0x5D7E20 (the clip)
  and `tavern_dialog_hide` 0x5D7E70; the site 0x5D80D0 (the second portrait's slip); TvrnInfo's
  table 0x6A5E40; the dialog's fields +0x60, +0x64, +0x6C. Probed under Wine before the build: the
  clip's frames by the millisecond, its pause and resume around a held hero screen, the hover off
  the dialog, a missing offer.
- **MCL-Q224** (the hints written but never shown until a whole redraw) and **MCL-Q225** (the
  second offer's portrait not given after a missing first), asked with options, both built either
  way (`Bugs::Original` the recordings', `Bugs::Fixed`): play's to settle in T6c2.
- **Built** (design-m6 §6.34 "Built", *provisional*): `h3_ui::tavern` (common, additive: the
  layout, the selection, the hints and the screen's line, the presses, the hotkeys, the clip's
  clock, the press samples); `h3_map_view::tavern` (the keys `map.tavern.*` and the families
  `tavern-rumour`, `rumour-region`, `rumour-terrain`; the offers, the rumour's five kinds,
  Recruit's refusals with the town's visitor as a parameter, a tavern hero's facts) and
  `hero::tavern` (the view-only held screen, `Screen::view_only`); `h3-map-view tavern`; the
  layout's `[tavern]`; the harness's `h3map.py tavern`, its runbook section and Python tests
  (`TavernSet`); `TVRNINFO` in the battle client's tables test.
- **Recorded** (each twice under Wine, every shot exact; `clients/map/tavern/`, three situations):
  thirteen recordings, 51 shots (design-m6 §6.34 "Recorded"); text rumours alone (the original's
  own, given to ours). The first runs found the dialog read on top a millisecond after the
  clip began (the harness sets the opening by the clip's first change since), the original's
  cursor left drawn at earlier points (masked), and ours' right release redrawing with no held
  screen (fixed); then the two kept runs. **Not recorded:** the town's Tavern (sub2's, its inbox told), a rumour of another
  kind, the guild's button (play's), a computer's dialog.
- **Sounds:** none of the dialog's own; its buttons' press through `h3_ui::press`
  (`button_press`'s row names the tavern); `scripts/exe.py sounds --check` passes.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (the town's Tavern: the module, `visitor`, the rumour's
  query, the guild at the viewer's tavern count). MCL-Q224, MCL-Q225 in `docs/OPEN-QUESTIONS.md`.
- **Checks:** `cargo fmt`, the client workspace's clippy (`-D warnings`); the tests of `h3-ui` (the
  tavern's 10), `h3-map-view` (`tests/tavern.rs`, 4; the layout's and the hero screen's tests
  updated) and `h3-map-client` (the texts' keys; the two scripted games' hashes moved by T6c1a's
  game state hash v50, the same games, pinned from the replays); the harness's Python tests
  (`TavernSet`, 4); `h3map.py tavern` twice (13 of 13 `ok`, 51 shots exact) and `--drawn` (13
  `same`); `h3map.py drawn` in full (every situation, still, window and sequence the same but the
  20 scripted sequences, not drawn without the engine's binaries in the sandbox);
  `verify-once.sh clients --base origin/master`: `verify-once: clients verified (sandbox) code
  7e188cab5a5387cc8e55f3d781e8b07c58251a83 on c6bcbb5aa841a7b9c7cab25a0f62d55904fb49ef` (an
  earlier run found the hero test's screen without `view_only`, a test's clippy, the texts' and
  layout's tests and the scripted hashes, then six regions); `check-lane --cross-lane` ok (the
  client lane's one file: `TVRNINFO` in the battle client's tables test); `verify --scope
  map-client --with-original-data` with no failing step but `check-lane` (by design) after
  `check-exe-map`'s two cited addresses were mapped (`rumour_texts` 0x696D9C,
  `tavern_selected_hero` 0x6AA628); `exe.py check`, `cited` (0 not covered) and `sounds --check`.
- **M6 T6c1 merges (2026-12-17):** `master` fd9addd7 (E12 T34b took protocol v147) and then
  97987a4c (E24 M8 T6c took protocol v148 and game state hash v50): the rumour's query is
  **protocol v149**, its hero pool block **game state hash v51** (ADR-0017 point 9's line is the
  shared lane's); the inboxes kept on both sides. The 183 adventure goldens re-recorded from their
  commands (only hash and version lines moved; all 183 `h3 adventure verify` ok), `h3-server`'s
  `tests/record.rs` pins and `h3-map-client`'s two scripted games' hashes re-pinned (the same
  commands and days); the bot reports unchanged. Bench: `day-start-towns-36` re-baselined at
  3 639 407 (+8.58 % on `master` fd9addd7's 3 351 935 in the same sandbox: the week's rumour,
  `rumour::weekly` 7.62 % inclusive, every other counted function the same code); after the
  second merge 3 638 862 (+8.58 % on 97987a4c's 3 351 399); the other 49 workloads inside the
  gate (`fork-xl-144` +1.83 % equals `master`'s own count). Checks: `cargo fmt` and clippy
  (`-D warnings`, root and `clients/`), the tests of `h3-protocol` (299), `h3-server` (207),
  `h3-game` (1096), `h3-sim` (168); `sounds --check` (the tavern's press samples by
  `h3_ui::press::Samples`, M7 T8b's convention); `verify-once.sh clients --base origin/master`:
  `verify-once: clients verified (sandbox) code dca4ff7c7f72997c66a7a8d6710809918d69e6d6 on
  05b1f913a87f225c2c4824d219d8a42b5356b52c`; `check-lane --cross-lane` ok; `verify --scope
  map-client --with-original-data` with no failing step but `check-lane` (by design).
- **Left:** design-m6 §6.34's "Left"; T6c2 (play) next.

### M6 T6c2a — the map Tavern's dialog in play (2026-12-17)

On `map-client/e24-m6-t6c2a` (`master` d30eef7, the user's cut of T6c2 at the guild's button).
One worker agent built, played and checked it; the lead opens the pull request and writes the
closing docs. No engine change: the view's `tavern`, `GameQuery::Rumour` (protocol v149) and
`TavernAnswer` give every fact and command; no new recording of the original (the dialog's are
T6c1b's).

- **Built** (design-m6 §6.35, *provisional* where marked): play's `crate::tavern_play`
  (`Fixed`, `Tavern` without a session, `Hosted`: the rumour asked as it opens, the dialog opened
  once it came; `TAVERN.BIK` decoded whole and drawn frame by frame on §6.34's clock, the host
  woken at its next frame by `Dialog::due`; an offer's view-only hero screen held over it with the
  clip paused; Recruit the session's `TavernAnswer::Hire` of the selected offer, Cancel and Escape
  its `Close`; the guild's button and T nothing, **`MCL-STUB-110`**); `HostedWindow::Tavern` in
  `window.rs`'s answer path (hosted in a block of its own, so that the close reads the session
  after it) with the hire told to the map at the close as a town screen's heroes come out
  (`Closing::after` = `engine::town_after`, `come_out`, `note_come_out`); `paint::hosts_window`
  takes `Notice::Tavern`; `Session::rumour` (`GameQuery::Rumour`, asked without waiting; play's
  `Viewed`); `h3_ui::tavern::Open::next_change` (common, additive: the clip's next frame);
  `crate::tavern`'s clip helpers shared (`archives_of`, `clip_bytes`, `picture`). Play's profile
  (`Bugs::Fixed` by default) shows MCL-Q224's and MCL-Q225's fixed behaviour; the recordings keep
  `Bugs::Original`.
- **Played:** `clients/map/games/tavern.window.txt` (`--drawn-cursor`, on `tavern-red`'s map;
  play's offers Synca and Alkin, the text rumour 93): the dialog and its clip, Recruit's and the
  guild's hints at once, the guild's click and T nothing, Cancel; again: the second offer
  selected, the first's hero screen held and released, Enter: Synca hired onto the Tavern's
  entrance, two heroes listed, 17 500 gold. Two runs, the same game (final hash
  0x5c02d11e241b6b07): **55 of 55 frames read back exact, 64 of 64 made afresh the same, 55 of
  55 changes the headless loop's** (the second 54, 63, 54 of as many).
- **Sounds:** none of the dialog's own (§6.34's reading); Recruit's, the guild's and Cancel's
  press `button.wav` through `h3_ui::press` (`Open::sounds`, `Dialog::sounds`); the ledger's
  `button_press` row names the hosting; `buildtwn.82M` (a town's hire) M7's, its stub unchanged.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (the session-less `Tavern`, the town's case M7's).
  `MCL-STUB-7` narrowed and `MCL-STUB-110` registered in `docs/stubs.toml`.
- **Checks:** `cargo fmt`, the client workspace's clippy (`-D warnings`); the tests of `h3-ui`
  (the tavern's 11: `the_clips_next_change`), `h3-map-client` (`paint::`'s `hosts_window` cases,
  play's server seat asking the rumour, `tavern_play`); `h3map.py tavern --drawn` (13 `same`: the
  harness's clip helpers shared); `h3map.py drawn` in full not run (play's hosting is live only,
  no recording's drawing changed); `scripts/exe.py sounds --check` and `check`;
  `verify-once.sh clients --base origin/master`: `verify-once: clients verified (sandbox) code
  36798dd429fa78961e0bb60f3feedda85cefeb93 on bc38fe29a929b0e0a81b187d0f44f700d845508a`
  (coverage 100 %); `check-lane` ok (map-client 12 files, common 4, not cross-lane); `verify
  --scope map-client --with-original-data` with no failing step (exit 2 by design).
- **Left:** design-m6 §6.35's "Left"; T6c2b (the guild's button at level 0, `MCL-STUB-110`) next.

### M6 T6c2b — the Thieves' Guild from the map Tavern's dialog (2026-12-17)

On `map-client/e24-m6-t6c2b` (`master` eb31408, T6c2's second part). One worker agent built,
recorded, played and checked it; the lead opens the pull request and writes the closing docs. No
engine change: `GameQuery::ThievesGuild` (protocol v74, TWN-TAV-007) answers the level-0 guild
while the viewer's open decision is a map Tavern's and it owns no Tavern.

- **Built** (design-m6 §6.36, *provisional* where marked): `Session::thieves_guild`
  (`GameQuery::ThievesGuild`, asked without waiting as the rumour; play's `Viewed`); M7's
  `crate::thieves_play::Hosted` split into the session-less `Guild` and `Hosted` over the map (the
  Den's hosting unchanged); `crate::tavern_play`: the guild's button and T ask the session, the
  window opened over the dialog once it came (`Guild::open`, the mouse's point its first input,
  *provisional*), the clip paused until its Exit and resumed then, the dialog redrawn whole at its
  close (`h3_ui::tavern::Open::redrawn`, common, additive, *provisional*), its hover, Exit and right
  presses, samples, report lines and hidden cursor its own, `None` answered told; `Fixed::town`
  (the town's layout, from play's `town_tables`); **`MCL-STUB-110` lifted**. The harness:
  `h3map.py thieves`'s `opens = "map-tavern"` (`thieves_guild_button`), the situation
  `thieves-map-tavern` (`tavern-red`'s map with Red's town of chosen buildings: an owned town's
  standard set has a Tavern, which gives level 1); `h3-map-view thieves` draws a map Tavern's still
  from the engine's guild (`thieves_window::engine_facts`: the engine's level, columns and places
  checked against the kept part's).
- **Recorded:** the still `map-tavern` (`map/town/thieves.toml`, digest 61d41c0eef657614): one
  still, the window at level 0 (two rows, no part; four hovers), **exact twice** (`new`, then
  `ok`, the kept part the same); ours from the engine's guild `exact` (`drawn --only
  thieves-map-tavern`), its digest recorded (`same` after). Wine with the battle, shell and tavern
  video archives; a disk ballast (free bytes modulo 4 GiB to 1 GiB).
- **Played:** `clients/map/games/tavern.window.txt` (`--drawn-cursor`) moved to the still's
  situation and extended: the guild's button opens the level-0 window over the dialog (the clip
  paused), the flag's and Exit's hovers, Exit back to the dialog (its clip running), T and Enter
  the same; then T6c2a's Cancel, held hero screen and hire (Synca on the Tavern's entrance, two
  heroes, 17 500 gold). Two runs, the same game (final hash 0x3171e0722929f3ce): **53 of 53
  frames read back exact, 62 of 62 made afresh the same, 53 of 53 changes the headless loop's**
  (the second 54, 63, 54 of as many).
- **Sounds:** none of the window's own nor of the button's case (`scripts/exe.py sounds`); the
  guild's button's and the window's Exit's press `button.wav` through `h3_ui::press`; the ledger's
  `button_press` row names the hosting.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (the session-less `Guild`, the town's Tavern's guild with the
  dialog). `MCL-STUB-110` lifted and `MCL-STUB-7` narrowed in `docs/stubs.toml`.
- **Checks:** `cargo fmt`, the clippy of `h3-ui` and `h3-map-client` (`-D warnings`); the tests of
  `h3-ui` (277: `a_window_closed_over_it_redraws_it_whole`) and `h3-map-client` (200: play's
  server seat asking the guild); `test_h3map.py` (96: `ThievesStills` with the map Tavern's
  entries); `h3map.py drawn --only thieves-map-tavern` (`exact`, `same`); `h3map.py drawn` in full
  not run (no other still's drawing changed); `scripts/exe.py sounds --check`;
  `verify-once.sh clients --base origin/master`: `verify-once: clients verified (sandbox) code
  cb1268235dcf37795fbdd92b5d7d7d87b061c217 on 7c8c0be49746c1646325bcc2e0e4c5ae38256003`
  (coverage 100 %); `check-lane` ok (map-client 15 files, common 7, not cross-lane); `verify
  --scope map-client --with-original-data` with no failing step (exit 2 by design).
- **The inbox's reading (MCL-Q226, by the lead with a reading agent):** sub2's 2026-12-16 entry
  (1), the user's hand test of kit `m7a` ("a right click with an artifact held should probably
  abort"): `hero_screen_proc` read again at every right press with `held_artifact` set (design-m6
  §6.12, `map.toml`): the original does not abort; ours was the same. **Answered (a) by the user:
  the original's kept.** The test `with_an_artifact_held_the_other_presses_take_nothing` now
  asserts the artifact still held after a right press and release, a kingdom row's quick view and
  a press on no item. Both inbox entries taken moved to `QUEUE-ARCHIVE.md`.
- **After the reading's test** (the lead): `verify-once.sh clients --base origin/master` again,
  the full run: `verify-once: clients verified (sandbox) code
  f07b6572b02bc6df17f2a36ed37a748264f49db5 on 5f6ed5694c8e80907bf78847907c54d901e56bee`.
- **Left:** design-m6 §6.36's "Left" (the return to the dialog recorded against the original; the
  town's Tavern, M7).

### M6 T6d1 — the Trading Post's market window, read, drawn, recorded and in play (2026-12-17)

On `map-client/e24-m6-t6d1` (`master` ce3d6f8; T6d cut at its start with the user by map object:
the queue's T6 entry). One worker agent read, built, recorded, played and checked it; the lead
opens the pull request and writes the closing docs. No engine change: the view's
`MarketWindow` (its screens, the lots by pair, the recipients) gives every fact the window shows;
the slider's most is the treasury over a lot's given count, as `market_view` says the client
draws it, and the slider counts lots either way (the original's counts the wanted units for a lot
of several given and the given units for a lot of one given: each a lot). No question opened.

- **Read** (design-m6 §6.37; `docs/exe/map.toml`): `market_window_run` 0x5EA130 again (the place
  (100, 3), one dialog a screen), screen 0's `market_resources_create` 0x5DF5F0 and
  `market_resources_redraw` 0x5EA6E0 whole, `market_resources_proc` 0x5ECFE0 again, its bar's
  callback and hint (`market_resources_bar` 0x5E1600, `market_resources_hint` 0x5ED3A0, new);
  screen 1's `market_transfer_create` 0x5E16C0 and `market_transfer_redraw` 0x5EAF50 whole,
  `market_transfer_proc` 0x5ED550 again, `market_transfer_bar` 0x5E3670 and
  `market_transfer_hint` 0x5ED850 (new); the hints' Help.txt groups (`market_hints` 0x6A5868,
  `market_transfer_hints` 0x6A53A8), the counts' rows (`market_count_rows` 0x68C4A0), the rate's
  literal (`market_rate_format` 0x68C5DC), the scroll bar's vtable entries. **Observed:** Max's
  `TPMrkBu6.def` shows `TPMrkB.def`'s arrows in its own palette (a frame taken by its name from
  the DEF loaded first; Trade's created before it), and the colours' names with their first
  letter upper-cased (`player_colour_names` as loaded).
- **Built** (design-m6 §6.37 "Built", *provisional*): `h3_ui::market` (common, additive: the frame
  and screens 0 and 1, the kind and the screens' buttons the host's parameters, `Screen` for
  T6d2 and T6d3 to extend) and its layout `[market]`; `h3_map_view::market` (the keys
  `map.market.*`, the engine's window laid out, its answers, a press's and a release's move);
  `h3_map_view::batch::FRAMES_BY_NAME` (Max's frames lent by name); `Notice::Trade` (a market
  whose every screen play draws; `Notice::Market` stays for the others); `h3-map-view market`;
  play's `crate::market_play` (`HostedWindow::Market`, `paint::hosts_window`); the harness's
  `h3map.py market` (no `h3mem` writer needed: a Trading Post holds no state) and the runbook's
  "The market".
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing;
  `clients/map/market/`, two situations): forty-seven recordings (design-m6 §6.37 "Recorded"),
  among them five closing ones compared by Red's treasury and each colour's change
  (`trade-closed`, `transfer-closed`, `leave-enter`, `leave-escape`, `transfer-escape`). The
  first run differed only in Max's box (drawn first from `TPMrkBu6.def`'s own frames, then from
  `TPMrkB.def`'s in its palette: the batch's lent frames since) and, on screen 1, in the colours'
  first letter (the map's `finds::colour` since); both fixed before the two kept runs.
  **Not recorded:** the town's (M7), a kind-0 window's artifacts' and creatures' buttons, a drag
  of the thumb held, the turn's time.
- **Played:** `clients/map/games/market.window.txt` (`--drawn-cursor`, on `market-post`'s map):
  wood's hint, wood for gold, Max, Trade (the engine's `Trade` of 20 lots), the transfer's
  screen, sulfur to Green by the bar's arrow three times, Trade (the engine's `Transfer` of 3),
  back to screen 0, OK (the engine's `Leave`; the resource bar 0 wood, 7 sulfur, 21 500 gold),
  the window again, Escape: **61 of 61 frames read back exact, 74 of 74 made afresh the same, 61
  of 61 changes the headless loop's**.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's Marketplace: the module, kind 0's parameters, what
  T6d2 and T6d3 add). `MCL-STUB-7` narrowed in `docs/stubs.toml`; the sound ledger's
  `button_press` row names the market.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, Max, the
  screens' buttons, OK; none for a disabled one); the market's procedures, redraws and bar play
  none (`scripts/exe.py sounds`: no site there); `exe.py sounds --check` covers all 156 sites.
- **Checks:** the tests of `h3-ui` (286, `market::tests` 9), `h3-map-view` (1 026 and
  `tests/market.rs` 3; `batch`, `notice` and `layout` extended) and `h3-map-client` (the viewer's
  options); the harness's Python tests (`test_h3map`, 98: the set's list and the closing
  comparison); `h3map.py market --drawn` (47 of 47 the same) and `drawn` in full (56 situations
  and every sequence the same; the 20 scripted ones drawn once the engine's `h3` and `h3-server`
  were built); `verify-once.sh clients --base origin/master`, the full run: `verify-once: clients
  verified (sandbox) code 2c92f2207230b1369269a0d361963822a6bfee0c on
  e541179f114f5fd79e49cf72052e0f3aa356e074` (coverage 100 % on `h3_ui::market`,
  `h3_map_view::market`, `notice` and `batch` first measured alone); `check-lane` (map-client,
  not cross-lane); `verify --scope map-client --with-original-data` with no failing step (exit 2
  by design); `exe.py check` and `cited` (0 not covered), `exe.py sounds --check` (156 sites).
- **Left:** design-m6 §6.37's "Left": T6d2 (screen 4, the Freelancer's Guild), T6d3 (screens 2
  and 3, the Black Market; screen 3 recorded from a town for M7), the town's Marketplace (M7's
  T6e), the turn's time's close.


### M6 T6d2 — the Freelancer's Guild's market window, read, drawn, recorded and in play (2026-12-20)

On `map-client/e24-m6-t6d2` (`master` d2fa42c; T6d taken whole by the user: the queue's T6 entry).
One worker agent read, built, recorded, played and checked it; the lead opens the pull request
and writes the closing docs. No engine change: the view's `MarketWindow` (its `sales` by slot, the
hero's own army) gives every fact screen 4 shows; the engine's lots are `market_creature_rate`'s,
the slider counts lots either way (creatures for a lot of one creature, units for a lot of
several), the most the stack's count less one for the army's lone stack over the lot's creatures
(the engine's `check_sale`: `MarketError::LastCreature`). No question opened.

- **Read** (design-m6 §6.38; `docs/exe/map.toml`): `market_sell_creatures_create` 0x5E7C80 and
  `market_sell_creatures_redraw` 0x5EC550 whole, `market_sell_creatures_proc` 0x5EE890 again
  (its right press: `creature_dialog` 0x4C6C50 held at (119, 20) without Dismiss), its bar's
  callback and hint (`market_sell_creatures_bar` 0x5E9C60, `market_sell_creatures_hint` 0x5EEBD0,
  new), `market_creature_rate` 0x5ECE80 again; the hints' Help.txt group
  (`market_sell_creatures_hints` 0x6A7E98: 624 to 628), the counts' rows
  (`market_sell_count_rows` 0x68C4C0: 0x200/0x35 sets an item's y), the title's text
  (`bldgspec_names` 0x6A53D4, row 70 whatever the kind), the vtable 0x643AE8. **Observed:** every
  reading as read; every recording exact at its first run.
- **Built** (design-m6 §6.38 "Built", *provisional* where the agent chose): `h3_ui::market`
  (common, additive: `Screen::Sell`, the army and its lots the host's, `Answer::Sell`,
  `Open::right_press`, `Open::army`) and its layout `[market]` (`creatures_background`,
  `portraits`, `slot_frame`); `h3_map_view::market` (the keys `map.market.title.guild`, `.sale`,
  `.creatures`, `.sale-hint.*`; `Numbers`, `army`; `of` and `open` with the creatures' numbers;
  the held creature dialog: `right_press`, `hold`); `Notice::Trade` for a guild; play's
  `crate::market_play` (its `Fixed` with the battle's tables and the manifest, the right press's
  creature dialog through `crate::hero::parts` and `h3_map_view::creature::open`); the harness's
  `h3-map-view market` (`slot:<k>`, the held dialog, the `army` line) and `h3map.py market`
  (`slot:<k>`, the first screen whichever, the held dialog's box, the army compared:
  `market_army`); the runbook's "The market".
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing; `clients/map/market/`,
  two situations `market-guild` and `market-lone`): thirty-eight recordings (design-m6 §6.38
  "Recorded"), among them the right press's held creature dialog (`guild-rpress-slot`, its box
  (119, 20, 298, 311)) and six closing ones compared by Red's treasury, each colour's change and
  the hero's army after (`guild-leave-ok`, `-leave-enter`, `-leave-escape`, `guild-trade-closed`,
  `guild-sold-closed`, `lone-closed`). Both runs exact from the first (nothing fixed between).
  **Not recorded:** a town's guild (kind 0, M7), a press and a release apart over two items, a
  drag of the thumb held, the pointer moved under a held dialog, the turn's time.
- **Played:** `clients/map/games/guild.window.txt` (`--drawn-cursor`, on `market-guild`'s map):
  the Harpies' hint, the Troglodytes for wood, Max, Trade (the engine's `Sell` of 2 lots: 14
  Troglodytes for 2 wood), the Beholder for gold, Max, Trade (`Sell` of 1: the slot emptied), the
  Harpies' creature dialog held by the right button and released, OK (the engine's `Leave`; the
  resource bar 22 wood, 20 175 gold; the army 10 Harpies, an empty slot, 6 Troglodytes): **36 of
  36 frames read back exact, 43 of 43 made afresh the same, 36 of 36 changes the headless loop's**
  (four commands).
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's town guild: screen 4's kind-0 parameters, the
  buttons 16 and 17, the army and lots, `market_play`'s `Fixed`). `MCL-STUB-7` narrowed in
  `docs/stubs.toml`; the sound ledger's `button_press` row names screen 4.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, Max, 16, 17,
  OK; none for a disabled one); the screen's procedure, redraw, bar, hint and the held creature
  dialog play none (`scripts/exe.py sounds`: no site there); `exe.py sounds --check` covers all 156
  sites.
- **Checks:** the tests of `h3-ui` (290, `market::tests` 13), `h3-map-view` (`tests/market.rs` 6;
  `notice` and `layout` extended) and `h3-map-client` (the harness's options); coverage 100 % on
  `h3_ui::market` and `h3_map_view::market` first measured alone; the harness's Python tests (215,
  `test_h3map` 99: the set's list and the army's comparison); `h3map.py market --drawn` (85 of 85
  the same) and `drawn` in full (56 situations and every sequence the same, 0 not the same; the
  scripted ones drawn with the engine's `h3` and `h3-server` built); `verify-once.sh clients --base
  origin/master`, the full run: `verify-once: clients verified (sandbox) code
  caa62ea87a0fbb102cf2f0eee321ca524ef883ca on 5758f2cc4c03a872c95343b51bcd020ac2fcd566`;
  `check-lane` (map-client, not cross-lane); `verify --scope map-client --with-original-data` with
  no failing step (exit 2 by design); `exe.py check` and `cited` (0 not covered), `exe.py sounds
  --check` (156 sites).
- **Left:** design-m6 §6.38's "Left": T6d3 (screens 2 and 3, the Black Market; screen 3 recorded
  from a town for M7), the town's Marketplace and Freelancer's Guild (M7's T6e), the turn's time's
  close.

### M6 T6d3a — the Black Market's market window, read, drawn, recorded and in play (2026-12-21)

On `map-client/e24-m6-t6d3a` (`master` 13a850a; T6d3 cut by the user at its start by screen: the
queue's T6 entry). One worker agent read, built, recorded, played and checked it; the lead opens
the pull request and writes the closing docs. No engine change: the view's `MarketWindow::stock`
(each entry's artifact, none once bought, and its price per resource: the original's
round(f32(cost / f32(w × A))) at five Marketplaces) gives every fact screen 2 shows; a Trade buys
one (`MarketAnswer::Buy`), to the first worn position that takes it, else the backpack (the
original's `hero_give_artifact`). **One question, MCL-Q227** (answered (a) by the user the same day, as built): the
engine refuses before paying a purchase for a hero without room (A-46 fixed, `ADV-QUIRK-48`)
where the original pays and loses the artifact; the window then keeps its picks. **One stub,
`MCL-STUB-111`**: a purchase that completes a combination in SoD asks the original's question
(design-m6 §6.13), which play does not show (nor after a pickup's or a reward's gain).

- **Read** (design-m6 §6.39; `docs/exe/map.toml`): `market_buy_artifact_create` 0x5E3730 and
  `market_buy_artifact_redraw` 0x5EB6A0 whole, `market_buy_artifact_proc` 0x5ED9E0 again (its
  right press: `artifact_box` 0x4D9A00 held), its hint `market_buy_artifact_hint` 0x5EDDD0 (new;
  no bar), the hints' Help.txt group (`market_buy_artifact_hints` 0x6A7DA8: 610 to 614), the title
  by the kind (GENRLTXT 350; `bldgspec_names` row 22 at a town), `market_window_run`'s case 2 (0x64
  bytes: the hover's +0x60 the heap's). **Observed:** every reading as read; every recording exact
  at its first run.
- **Built** (design-m6 §6.39 "Built", *provisional* where the agent chose): `h3_ui::market`
  (common, additive: `Screen::Buy`, the stock and its prices the host's, `Answer::Buy`,
  `Open::stock`, `Open::right_press` on an entry) and its layout `[market]`
  (`artifacts_background`, `artifacts`, `to_sale`); `h3_map_view::market` (the keys
  `map.market.title.black`, `.title.merchants`, `.purchase`, `.buy-hint.*`; `stock`, `Held`,
  `Open::refused`); `Notice::Trade` for a Black Market, `Notice::Market` narrowed (no map market
  reaches it); play's `crate::market_play` (its `Fixed` with the map's art, the entry's box
  through `crate::hero::told_box`); the harness's `h3-map-view market` (the `stock` line, the
  entry's box, the `artifacts` line) and `h3map.py market` (ours' seven written into the
  original's record, `h3mem.write_black_market`; the artifacts compared, `market_artifacts`); the
  runbook's "The market".
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing; `clients/map/market/`,
  one situation `market-black`): twenty-eight recordings (design-m6 §6.39 "Recorded"), among them
  the entries' labels in gold and in wood, a pair with too little gold and too little wood, a
  purchase with its entry emptied and the bargain, a sold entry hovered, picked and labelled
  around, the right press's held box (`black-rpress-entry`, (240, 28, 320, 192)) and five closing
  ones compared by Red's treasury, each colour's change and the hero's artifacts after
  (`black-leave-ok`, `-leave-enter`, `-leave-escape`, `black-bought-closed`: the Greaves worn,
  `black-backpack-closed`: the Boots of Speed into the backpack). Both runs exact from the first
  (nothing fixed between). **Not recorded:** a town's Artifact Merchants (kind 0, M7), a purchase
  completing a combination (`MCL-STUB-111`), a purchase for a hero without room (MCL-Q227), a press
  and a release apart over two items, the turn's time.
- **Played:** `clients/map/games/black.window.txt` (`--drawn-cursor`, on `market-black`'s map;
  play's seed draws its own seven): an entry's hint, gold's labels, the Skull Helmet for 7 500 (the
  engine's `Buy`: worn on the head, the entry sold, the bargain), the Pendant of Courage against
  too little gold (Trade disabled, its click nothing), the Crown of the Supreme Magi for 12 500
  (the head taken: into the backpack, the gold to 0), the Ring of Life's box held by the right
  button and released, the sold entry's place named nothing, OK (the engine's `Leave`; the resource
  bar's gold 0): **35 of 35 frames read back exact, 43 of 43 made afresh the same, 35 of 35 changes
  the headless loop's** (four commands).
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's town Artifact Merchants: screen 2's kind-0
  parameters, the buttons 16, 17 and 19, the stock and prices, the title by the place,
  `market_play`'s `Fixed` with the map's art). `MCL-STUB-7` narrowed and `MCL-STUB-111` added in
  `docs/stubs.toml`; MCL-Q227 answered (a) by the user, in the lane's `QUESTIONS-ANSWERED.md`;
  the sound ledger's `button_press` row names screen 2.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, 16, 17, 19,
  OK; none for a disabled one), the ledger's row built; the screen's procedure, redraw, hint and
  the held artifact's box (`artifact_box`, `message_box` 0x4F6570) play none (`scripts/exe.py
  sounds`: no site there); `exe.py sounds --check` covers all 156 sites.
- **Checks:** the tests of `h3-ui` (293, `market::tests` 19), `h3-map-view` (lib 1 026,
  `tests/market.rs` 9; `notice` and `layout` extended) and `h3-map-client` (201); coverage 100 % on
  `h3_ui::market` and `h3_map_view::market` first measured alone, without `original-data` (two
  regions closed: a right press while Trade is held, a sold entry's prices); the harness's Python
  tests (216, `test_h3map` 100: the set's list, the stock read and the artifacts compared);
  `h3map.py market --drawn` (113 of 113 the same) and `drawn` in full (56 situations and every
  sequence the same, 0 not the same; the scripted ones drawn with the engine's `h3` and
  `h3-server` built); `verify-once.sh clients --base origin/master`, the full run: `verify-once:
  clients verified (sandbox) code f610469238169f9d84204a5fd416dd12c251e7d2 on
  ddec84c697618a6ce487c8103c62965580c25e16`; `check-lane` (map-client, not cross-lane); `verify
  --scope map-client --with-original-data` with no failing step (exit 2 by design); `exe.py check`
  and `cited` (0 not covered), `exe.py sounds --check` (156 sites); clippy and fmt.
- **Left:** design-m6 §6.39's "Left": T6d3b (screen 3, a town's artifacts sold, read and recorded
  for M7), the town's Marketplace, Artifact Merchants and Freelancer's Guild (M7's T6e), a
  purchase's combination question (`MCL-STUB-111`), the turn's time's close.

### M6 T6d3b — a town's artifact sale, the market window's screen 3, read, drawn and recorded (2026-12-21)

On `map-client/e24-m6-t6d3b` (`master` 4f98936; taken whole by the user: the queue's T6 entry,
MCL-Q228 answered (a) at the cut). One worker agent read, built, recorded and checked it; the lead
opens the pull request and writes the closing docs. **No engine change, no question, no stub:**
the view's `MarketWindow::artifact_sales` (each place that sells, the worn ones by the engine's
position, then the backpack's, its artifact and price per resource: TWN-MKT-005's max(1,
round(f32(f32(cost × A) / v)))) and the window's hero's details give every fact screen 3 shows; a
Trade sells one (`MarketAnswer::SellArtifact { place, take }`). Not in play on the map (no map
object reaches screen 3): M7's town screen hosts it (`QUEUE-ARCHIVE.md`'s inbox told).

- **Read** (design-m6 §6.40; `docs/exe/map.toml`): `market_sell_artifact_create` 0x5E5730 whole
  (its 85 items: the places' artifacts and frames, the arrows with their hotkeys Left and Right,
  the buttons 16 to 18 at (515, 471), (18, 521), (18, 471)), `market_sell_artifact_redraw`
  0x5EBE80 and `_slot` 0x5EA5D0 again (two passes; the arrows only disabled; the labels "%d"; the
  title BLDGSPEC 22 whatever the kind; 14 GENRLTXT 272), `market_sell_artifact_proc` 0x5EDF60
  again (its three tables: GENRLTXT 22's OK box at the press on 13 to 17, the arrows' clicks, every
  place's right press but the book's), its hint `market_sell_artifact_hint` 0x5EE6C0 (new), the
  hints' group (`market_sell_artifact_hints` 0x6A6C50: Help.txt 617 to 621, new). **Observed:**
  every reading as read; every recording exact at its first run, T-20 (`TWN-QUIRK-18`) and its tail
  below six among them.
- **Built** (design-m6 §6.40 "Built", *provisional* where the agent chose): `h3_ui::market`
  (common, additive: `Screen::SellArtifact`, `Place`, the hero's artifacts and their prices the
  host's, `Answer::SellArtifact`, `Answer::Untradable`, the scroll and its keys, T-20's original
  profile, `Open::place`, `artifacts`) and its layout `[market]` (`sale_background`, `sale_frame`,
  `backpack_left`, `backpack_right`); `h3_map_view::market` (the keys `map.market.sale-offer`,
  `.hero-artifacts`, `.untradable`, `.sell-hint.*`; `Sale`, `Answer::Told`, `Open::tell`,
  `Held::Artifact { artifact, spell }`), `h3_map_view::hero::engine_worn`; `Notice::Market`
  reaches no window the engine opens (`MCL-STUB-7` narrowed); `crate::market_play` hosts screen 3;
  the harness's `h3-map-view market --town` and `h3map.py market`'s town entries
  (`market_town_open`, `told`); the runbook's "The market".
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing; `clients/map/market/`,
  one situation `market-merchants`: a Dungeon's Marketplace with its Artifact Merchants and Red's
  visitor): forty-seven recordings (design-m6 §6.40 "Recorded"), among them the places drawn with
  SoD's fifth misc position never shown, the labels and offers in gold and in wood, GENRLTXT 22's
  box at the Ballista's and the book's press and its close by Enter, the arrows by the mouse and the
  keys, T-20 as read (the Badge shown, labelled and offered at Titan's Gladius's price, Trade
  removing the Badge) and its tail below six (the drawing the first five, the hint the offset's),
  the held boxes, screens 0 and 1 at the town, five closing ones compared by the treasury and the
  hero's artifacts after. Both runs exact from the first (nothing fixed between). **Not recorded:**
  a town's screen 2 (the original's own stock), a Conflux, a sale after a scroll closed (T-20: the
  engine's price), a scroll's right press, Escape on the box, the turn's time, an ally's town.
- **Told:** `QUEUE-ARCHIVE.md`'s inbox (for M7's T6e: screen 3's parameters, `Sale`, the OK box,
  the keys, every screen drawn). `MCL-STUB-7` narrowed in `docs/stubs.toml`; the sound ledger's
  `button_press` row names screen 3.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: Trade, 16, 17, 18,
  the arrows by the mouse and the keys, OK; none for a disabled one), the ledger's row built; the
  screen's procedure, redraw, slot and hint play none, nor the held artifact's box or GENRLTXT 22's
  `message_box` itself (`scripts/exe.py sounds`: no site there); `exe.py sounds --check` covers all
  156 sites.
- **Checks:** the tests of `h3-ui` (298, `market::tests` 21, `sale` 5 of them), `h3-map-view` (lib
  1 026, `tests/market.rs` 13; `notice` and `layout` updated) and `h3-map-client` (201); coverage
  100 % on `h3_ui::market` and `h3_map_view::market` (regions, lines, functions) first measured
  alone, without `original-data` (two regions closed: the paths no input reaches once every screen
  is built, `first_screen`'s and a button that is no screen's); the harness's Python tests (216,
  `test_h3map`'s set list: 160 recordings); `h3map.py market --drawn` (160 of 160 the same) and
  `drawn` in full (56 situations and every sequence the same, 0 not the same; the engine's `h3`
  and `h3-server` built); `verify-once.sh clients --base origin/master`, the full run (again after
  the disk filled at its coverage, `clients/target` cleaned, and after `master`'s merges, E12 T35's
  protocol v150 among them): `verify-once: clients verified (sandbox) code
  08f99c80ce2dd40988610645e998d8bde11ca4a1 on d807b7d42fa51fb75a16a1807bc7eda3c06c7148`; `verify --scope map-client --with-original-data`
  with no failing step (exit 2 by design); `check-lane` (map-client, not cross-lane); `exe.py
  check` and `cited` (0 not covered), `exe.py sounds --check` (156 sites); clippy and fmt.
- **Left:** design-m6 §6.40's "Left": M7's T6e (the town's Marketplace, Artifact Merchants and
  Freelancer's Guild on the town screen, `QUEUE-ARCHIVE.md`'s inbox), a purchase's combination
  question (`MCL-STUB-111`), the turn's time's close.

### M6 T6e — the Hill Fort's window, read, drawn, recorded and in play (2026-12-21)

On `map-client/e24-m6-t6e` (`master` 21a3231; one of several builders in parallel by the user's
instruction of the night). One worker agent read, built, recorded, played and checked it whole; the
lead opens the pull request and writes the closing docs. **No engine change:** the view's
`HillFortWindow` (each stack's row with its upgrade, price and state, the sum and the whole's state)
gives every fact the window shows; a slot's button and All are `HillFortAnswer::Upgrade` and `All`.
**Three questions** (MCL-Q229 to Q231, each first built as the original's; **answered (b)** by the
user 2026-12-22 and built before the pull request, "The answers" below), **no stub**.

- **Read** (design-m6 §6.41; `docs/exe/map.toml`, `structs.toml`): `hill_fort_dialog_create`
  0x4E75F0 whole (its items; it was `inferred`), `hill_fort_rows` 0x4E7EB0's messages to them,
  `hill_fort_dialog_proc` 0x4E8850's moves and presses, `hill_fort_item_press` 0x4E8690 (new),
  `hill_fort_dialog_destroy` 0x4E7E10 and `_delete` 0x4E7DE0 (new), the buttons' DEFs by state
  (`hill_fort_row_buttons` 0x63EB34, `hill_fort_all_buttons` 0x63EB40), `hill_fort_hovered`
  0x67F184, `hill_fort_dialog_pointer` 0x699194, `calligraphy_font` 0x698A14. **Observed:** every
  reading as read; every recording exact at its first run.
- **Built** (design-m6 §6.41 "Built", *provisional* where the agent chose): `h3_ui::hill_fort`
  (common, additive) and its layout `[hill_fort]`; `h3_map_view::hill_fort` (the keys
  `map.hill-fort.*`); `Notice::HillFort` a fallback; play's `crate::hill_fort_play`; `h3_sdl::Key`'s
  `Digit3` to `Digit7` (common, additive: the slots' keys); the harness's `h3-map-view hill-fort` and
  `h3map.py hill-fort` (`h3hillfort.py`, a file of its own); the runbook's "The Hill Fort".
- **Recorded** (each twice under Wine, every box and every row's state exact, 0 pixels differing;
  `clients/map/hill-fort/`, three situations): thirty-nine recordings (design-m6 §6.41
  "Recorded"), six of them closing, compared by the hero's army and Red's treasury after. **Not
  recorded:** the last window's item kept over two visits (MCL-Q230: read alone), another player's
  colours, a press and a release apart over two items, the turn's time.
- **Played:** `clients/map/games/hill-fort.window.txt` (`--drawn-cursor`, on `fort-mixed`'s map): the
  hints, the Rogues' refusal closed by Enter, the hero's popup held, the Angel's dialog modal and
  the Pegasi's held, the Angel upgraded by its button and the Archers by the key 2, All, then All
  again (nothing to upgrade), OK (the resource bar 17 782 gold and 8 gems, the status window's army
  upgraded): **36 of 36 frames read back exact, 44 of 44 made afresh the same, 36 of 36 changes the
  headless loop's** (five commands).
- **Told:** nobody (no town shares the window). `MCL-STUB-7` narrowed in `docs/stubs.toml`; MCL-Q229,
  Q230 and Q231 in `docs/OPEN-QUESTIONS.md`.
- **Sounds:** `button.wav` at each DEF button's down (`button_press` 0x4568B8: the slots', All's,
  OK's, a box's and the creature dialog's OK; none for an empty slot's), the ledger's row; the
  window's functions play none, an upgrade neither.
- **Checks** (on the merge with `master` b500055, 7a1a452): the new tests of `h3-ui`
  (`hill_fort::tests` 8), `h3-map-view` (`tests/hill_fort.rs` 4; `layout`'s names extended),
  `h3-map-client` (`hill_fort`'s options, `paint`'s hosted notices) and `h3-sdl` (the digits);
  coverage 100 % of lines and regions on `h3_ui::hill_fort` (390, 632) and
  `h3_map_view::hill_fort` (299, 527) first measured alone, without the installation (six regions
  closed: a popup's box, a modal dialog's status line, moves repeated on one spot, a creature the
  tables lack); the harness's Python tests (221, `test_h3map` 105: the set's list, the spots, the
  digests kept, the after-state, the rows' states); `h3map.py drawn` in full (56 situations and every sequence and recorded set, the thirty-nine of the Hill Fort among them: 0 not the same);
  `verify-once.sh clients --base origin/master`, the full run (fmt, clippy, tests, deny, coverage
  with nothing missed): `verify-once: clients verified (sandbox) code
  b7015b519f894a07f83b8ef2785fb3ab7d38b4a6 on 7a1a452f9a42ce36d5e66a432b8ef7138a246584`;
  `check-lane` (map-client, not cross-lane), `check-docs`, `check-stubs`, `check-exe-map`; `exe.py
  check`, `cited` (0 not covered) and `sounds --check` (156 sites). **Not run here:** the scoped
  verify with the original data (the lead's, once on the merged branches).
- **The answers** (2026-12-22, the integrator, on the merge with `master` 22eb535): play in the
  fixed profile (`hill_fort_play::ODDITIES`): an upgraded stack's second price cleared (MCL-Q229), no
  item kept from the last window (MCL-Q230: `Fixed::hovered` gone), the background in the viewing
  player's colours (MCL-Q231: `h3_ui::hill_fort::layout` takes the profile; the picture's palette
  checked against seven other windows'). The recordings' viewer stays in the original's. Each
  tested in both profiles (`h3_ui` `hill_fort::tests` 9, `h3-map-view` `tests/hill_fort.rs` 5);
  `h3map.py hill-fort --drawn` 39 of 39 the same; `hill-fort.window.txt` played again: 36 of 36
  frames read back exact, 44 of 44 made afresh the same, 36 of 36 changes the headless loop's, the
  same five commands and final hash. GitHub's Clients run on 8aa1766 (fmt, clippy, tests, deny,
  coverage 100 %): run 51038642848, success.
- **Left:** nothing of the Hill Fort; the turn's time's close (every hosted window's).

### M6 T6f — the Altar of Sacrifice's window with its level-ups over it, read, drawn, recorded and in play (2026-12-22)

On `map-client/e24-m6-t6f` (`master` 21a3231, stacked on T6e and T6g, `master` be586d2 with them; T6 taken whole
by the user: the queue's T6 entry). One worker agent read, built, recorded, played and checked it;
the lead opens the pull request and writes the closing docs. No engine change: the view's
`AltarWindow` and the hero model's `gained_experience` give every fact; what the player moves in
the window the client holds itself and sends as `Manage::Artifact` after the leave (MCL-Q238).
Five questions opened (MCL-Q235 to MCL-Q239), all answered by the user 2026-12-22 ("The answers"
below).

- **Read** (design-m6 §6.43 to §6.45; `docs/exe/map.toml`: 22 new entries, 13 told in full;
  `structs.toml`: `altar_dialog`'s six more fields): every function of the Altar, 0x55FC30 to
  0x5654C0, whole (E08 T127a2 had its rules): both screens' builders, shows and redraws, the
  presses (the items' +0x34), the eight buttons, the bar, the hint, the run; Help.txt's group
  568 to 587; the visit's case (the window centred). **Observed:** the bar's most kept through
  the button for every creature, so that Max then gives the last creature (MCL-Q235); the button
  for every artifact asking the backpack alone (MCL-Q236); no Escape (MCL-Q237); the held
  artifact's picture kept on the cursor over the switch of the screens (MCL-Q239).
- **Built** (design-m6 §6.43 to §6.45, *provisional* where the agent chose):
  `h3_map_view::altar` (the window, both screens, what shows over it, the level-ups) and
  `altar::stage` (the hero's artifacts as the window holds them, its moves); the layout's
  `[altar]`, the keys `map.altar.*`, the family `artifact-slot`; `h3-map-view altar` and
  `crate::altar::Laying`; play's `crate::altar_play` (`HostedWindow::Altar`,
  `paint::hosts_window`, `Notice::Altar` a fallback); the harness's `h3altar.py` (one game, many
  shots, the window's and the hero's facts compared), `test_h3altar.py`, the runbook's "The Altar
  of Sacrifice".
- **Recorded** (each twice under Wine, every box exact, 0 pixels differing, the facts and the
  cursor equal; `clients/map/altar/`, six situations): thirty-two recordings, 201 shots
  (design-m6 §6.45 "Recorded"). The first run differed in the disabled bar's hint, the right
  press on the texts and the bar, the cursor after the switch, the modal creature type's
  creature's step (now read and given to ours) and the harness's own reading of a closed window;
  fixed, then two whole runs of the original kept, whose captures differed from ours only in the
  right press on a text not drawn (`creatures-rights`: both alike); fixed too, each run's captures
  compared again whole: exact. **Not recorded:** design-m6 §6.45 "Not recorded".
- **Played:** `clients/map/games/altar.window.txt` (`--drawn-cursor`, on `altar-both`'s map; design-m6
  §6.45 "Played"): one level over the window from an artifact, one creature sacrifice without,
  Done with an artifact on the cursor and one worn elsewhere, the window again, Escape and Enter:
  **69 of 69 frames read back exact, 80 of 80 made afresh the same, 69 of 69 changes the
  headless loop's** (on the merge with T6g).
- **Told:** `MCL-STUB-7` narrowed, `MCL-STUB-115` (the Spell Book pressed at the Altar) in
  `docs/stubs.toml`; the sound ledger's `button_press` and `hero_level_up` rows name the Altar.
- **Sounds:** `button.wav` at each DEF button's down (none for a press on a picture, the bar or a
  disabled one), `nwherolv` as each level-up's dialog shows; the Altar's own functions play none
  (`exe.py sounds`: no site there); `exe.py sounds --check` covers all 156 sites.
- **Checks:** the tests of the crates touched (`h3-map-view`'s `tests/altar.rs` 10, `layout`,
  `notice`; `h3-map-client`'s viewer's options and spots); the harness's Python tests
  (`test_h3altar` 6 new, `test_h3map`, `test_h3play`, `test_h3drive`); `h3map.py altar --drawn` (32 of
  32 the same on the merge's build) and both kept runs of the original's captures compared again
  with it (32 exact, 32 exact); the Clients workflow by hand on GitHub (fmt, clippy, tests, deny,
  100 % coverage) green on the last code commit: `ci-clients: map-client/e24-m6-t6f 0a5df92d0 run
  51036570336`; `exe.py check`, `cited` (12 256 addresses, 0 not covered), `exe.py sounds --check`
  (156 sites). `drawn` in full, the scoped verify and check-lane run by the lead on the merged
  branches.
- **The answers** (2026-12-22, the integrator, on the merge with T6g and `master` e17d9bb):
  MCL-Q235 (a), MCL-Q238 (a) and MCL-Q239 (a) as built; **MCL-Q236 (b)** and **MCL-Q237 (b)** built
  behind the same profile: in play (`Bugs::Fixed`) everything's button is enabled with anything it
  lays, the worn artifacts too (`Stage::wears`), it and the backpack's tested after each move
  (`Open::layable`), and Escape is Done's; the recordings' viewer keeps the original's. Tested in
  both profiles (`tests/altar.rs` 12); `h3map.py altar --drawn` 32 of 32 the same;
  `altar.window.txt` extended by both (three visits) and played: 90 of 90 frames read back exact,
  113 of 113 made afresh the same, 90 of 90 changes the headless loop's (13 commands, final hash
  0xa26d410f5950048b). GitHub's Clients run 51061933442 on dab0f46b5: green, coverage 100 %.
- **Left:** the Spell Book over the window (`MCL-STUB-115`), the turn's time's close.

### M6 T6g — the view of the world: View Earth and View Air cast in play, read, drawn, recorded and played (2026-12-22)

On `map-client/e24-m6-t6g` (from the queue's inbox: E12 T35 and T34b's entries; taken whole). One
worker agent read, built, recorded, played and checked it; the lead opens the pull request and
writes the closing docs. **No engine change:** protocol v147's `AdventureEvent::WorldViewed` gives
every symbol and Expert View Earth's ground; one fact is missing, a mine's and a town's footprint on
the minimap (`MCL-STUB-120`). `MCL-STUB-109` lifted.

- **Read** (design-m6 §6.46; `docs/exe/map.toml`): `view_world_run` 0x5FBF90 whole, its dialog
  0x5FA600 (named `view_world_create`) and procedure 0x5FCB10 (`view_world_proc`, before
  `puzzle_opening_proc`), the part's laying out 0x5FC240, the zooms 0x5FC7A0, the minimap's point
  0x5FC8F0, the level's callbacks 0x5FBDF0 and 0x5FBEC0, the draw 0x5FC4C0 and its nine passes with
  their small copy 0x5F9D90, the symbol 0x5F73B0 whole, `minimap_draw`'s boxes 0x4132C5. **Corrected
  against E12-design §48:** nothing revealed is seen on the minimap after the close (the full
  update draws over it first); the shadows' and the fog's passes draw nothing.
- **Built** (design-m6 §6.46 "Ours", §6.47, *provisional* where the agent chose):
  `h3_map_view::world` (the layout `[world]`, the reveals with the spell a parameter, the part, the
  picture, the window's input, the canvas) and `world::told` (the engine's symbols and ground beside
  play's view, two symbols on a tile under `strict-fixed`), `compose::reduced` (the small tiles),
  `scene::cells` (a tile's pieces pass by pass from the view's own code), `ToldArt::world`,
  `Loop::world_closed`; `crate::world_play` (the window hosted over the map at the book's close),
  `cast_play::Closed` with the world's view (its cast always given now), `Painter::kept`;
  `Notice::Puzzle` in place of `Notice::World`; the harness's `h3-map-view world` and `h3map.py
  world` (`clients/capture/h3world.py`), the runbook's "The view of the world". The client's
  profile corrects three of the original's drawing slips (MCL-Q245 to MCL-Q247), `Bugs::Original`
  has them.
- **Recorded** (each twice under Wine, the whole screen compared; `clients/map/world/`, five
  situations): thirty-five recordings (design-m6 §6.46 "Recorded"), thirty-two with 0 pixels
  differing, the three on the one-level 108 × 108 map with the level's button's 1 024 (MCL-Q248: the
  original shows it by a field nothing wrote): both casts at Basic, Advanced and Expert from the
  book, the zooms, the levels, the minimap pressed and dragged past its edges, held buttons and
  keys, maps of 36, 72, 108 and 144, the closes by OK, Enter and Escape with the points and the
  explored tiles after. The first comparison found the symbols' cut read short (what the clip
  leaves is drawn from the unclipped corner), read again and drawn so.
- **Played:** `clients/map/games/world.window.txt` (four casts, both spells, all three masteries,
  the zooms, the minimap, the levels, the puzzle map's notice, each close) 102 of 102 frames exact,
  102 of 102 changes the headless loop's; `book-casts.window.txt` again with View Earth's window
  in place of its notice, 172 of 172.
- **Told:** `MCL-STUB-120` and `MCL-STUB-121` in `docs/stubs.toml`; MCL-Q245 to MCL-Q249 in
  `docs/OPEN-QUESTIONS.md`; what the wire lacks is for the server and adventure lanes' inboxes (the
  lead's).
- **Sounds:** `view.wav` as the window opens (`adventure_spell` 0x41C5D4 and 0x41C685, both rows
  built), `button.wav` at each button's down (`button_press` 0x4568B8); none at the minimap's press;
  the terrain's track after the puzzle map (0x5FCB55) with `MCL-STUB-121`. `exe.py sounds --check`
  covers all 156 sites.
- **Checks:** on the branch merged with T6e's (its pull request stacks on it) and `master` be586d2254:
  **GitHub's Clients workflow green** on the last code commit ab9a1651d (`ci-clients`, run 51046091946:
  fmt, clippy, the tests, deny, coverage 100 % of regions, lines and functions, no miss in 147 286
  regions); the tests that need the installation locally (`world_play`, the spell book's play test,
  `texts`), the view's (`world` with `tests/world.rs`, `layout`, `timeline::tests::played`,
  `minimap`, `record`, `art::told`); the harness's Python tests (224, `test_h3map.WorldSet` new);
  `h3map.py world --drawn` (35 of 35 the same) and `world.window.txt` again on the merged code;
  `exe.py check` and `cited` (0 not covered), `exe.py sounds --check` (156 sites). The lead runs
  `drawn` in full, the scoped verify and `check-lane` once on every branch merged. Coverage first
  measured alone on `world`, `scene::cells` and `compose::reduced` found eleven regions no input
  reached: restructured, two tested.
- **Left:** design-m6 §6.47's "Left": the footprints (`MCL-STUB-120`), the puzzle map
  (`MCL-STUB-121`), V and the adventure options' buttons in play (M6 T0), MCL-Q249 (answered (b)
  2026-12-22, queued; MCL-Q245 to MCL-Q247 (b) and MCL-Q248 (a): as built).

### M6 T6h — the combination question after a gain; the creature dialog's right presses (2026-12-22)

On `map-client/e24-m6-t6h` (`master` 21a3231, then T6e's and T6g's branches merged in: stacked on
them), one of five builders in parallel by the user's instruction. Two loose ends of M6:
`MCL-STUB-111` (SoD's combination question after a purchase, a pickup, a reward) and
`MCL-STUB-101` (the descriptions a right press holds over the creature dialog the army dialog
opens; by the reviews' R2-5 the hero screen's and the meeting's too), **both lifted**. No engine
change: the engine asks nothing at a gain by design (`E08-rewards.md` §8.3) and assembles by
`Manage::Assemble`.

- **Read** (design-m6 §6.48, §6.49; `docs/exe/map.toml`): `hero_give_artifact` 0x4E3070 whole
  again (its two flags, the viewing player's question, a computer's combination built at once),
  its 48 callers by the question's flag, and in each handler of a human's visit whether the gift
  comes before or after the box: after it everywhere but `grant_rewards` 0x49FA90 (Pandora's Box,
  the events), which gives each artifact as it lists it, **so its question comes before the box
  that shows the artifact** (MCL-Q255, answered (a) the same day: as built); the market's before
  its redraw.
- **Built** (*provisional* where the agent chose): `h3_map_view::gained` (what a gain completes
  from the engine's details before and after it and the player's memory; the question posed as the
  visit's next question; the assembly's position) and `engine::Gained` (a record's gains with the
  record's answers, `Played::gains`); play's `crate::gain_play` (`Gains` in the window's loop: a
  walk's visit, an answer's reward, a guards' battle's rest, Space's visit; `Assemblies`: a yes
  waits while the engine holds a decision open), `market_play` (the question over the window,
  `market::Answer::Asked`), `Painter::record_gains` (the record player's); the harness's
  `h3-map-view market` (the same question). For the right presses `h3_map_view::creature::Open`'s
  `describe`, `hold`, `right_release` and `boxes`; `Answer::Described` and `Open::describe` of the
  army dialog, the hero screen and the meeting (`hero::Child::hold`, `right_release`, `holds`);
  their hosts in play and in the harness (`crate::creature::popup`).
- **Recorded** (each twice under Wine, 0 pixels differing; design-m6 §6.48, §6.49 "Recorded"):
  five market recordings (`market-gain`: the question, its yes and no, both closed and compared by
  the hero's artifacts), three scripted sequences (`game-gain-yes`, `game-gain-no`,
  `game-gain-box`; the first's second run caught the walk's first frame a millisecond late under
  the machine's load, its third as the first), three army recordings, one of the hero screen, one
  of the meeting. **Not recorded:** a beaten hero's artifacts, two combinations in one gift, an
  event's reward, a new game's bonus.
- **Played:** `gain.window.txt` (new; 9 commands, final hash 0x05ebf5965ae238da): a pickup's question
  answered no and another's yes (assembled), the Black Market's yes assembled after the leave,
  Pandora's no; and a held description in the three games that open a creature dialog,
  `garrison-exchange`, `hero-screen` and `meeting` (4 commands each, hashes 0x1dfc1aa9abfe6066,
  0x72507a9d6e83459d, 0xadfad4d138d88c85); all four with `--drawn-cursor`, every frame read back
  exact (162, 48, 59, 49), every frame made afresh the same (187, 57, 70, 56), every change the
  headless loop's.
- **Told:** (in the task's report) the adventure and AI lanes: the original's computer heroes build
  a completed combination at every gift with the flag, the engine's never; the client lane:
  `MCL-STUB-125`; `sub2`: the town merchants have the question with the window they lend, and what
  the town bars' creature dialogs need (`MCL-STUB-126`).
- **Sounds:** `button.wav` at the question's OK and Cancel (`button_press` 0x4568B8, the ledger's
  row names the market's); `message_box` and `popup_run_held` play none; no new site.
- **Checks:** on the branch merged with T6g's (T6e's in it; the pull request stacks on them) and
  `master` be586d2254: **GitHub's Clients workflow green** on abb6b2e34 (`ci-clients`, run
  51045254410) and on its last head 81a69fa6f (run 51060891808), and after the merge of T6f's branch
  and `master` e17d9bb on f691a036f (run 51066055952: fmt, clippy, the tests, deny, coverage 100 % of regions, lines and functions; its
  first measure found four regions of `gained`, `engine::gains` and `market` no input reached: two
  restructured, two tested), only the sequences' digests and docs after it; locally `h3-map-view`
  and `h3-map-client`'s library with the installation (before the last merge); the harness's Python
  tests (224); `h3map.py` `--drawn` of the army dialog (65), the hero screen (156), the meeting
  (137) and the market (165), all the same, and `drawn --only` of the three sequences (0 gaps from
  the original's timelines, listed so in `timelines/<id>-gaps.txt`; 49 frames the same on a second
  run); the four games again on the merged code (the same hashes, every frame exact); `exe.py
  check` and `cited` (0 not covered), `exe.py sounds --check` (156 sites), `check-stubs` (34). The
  lead runs `drawn` in full, the scoped verify and `check-lane` once on every branch merged.
- **After T6f's merge** (the integrator, on f691a036f): `h3-map-client`'s 284 tests with the
  installation; `--drawn` of the army dialog, the hero screen, the meeting, the market, the Altar, the
  Hill Fort and the view of the world (629) and of the three sequences, all the same;
  `gain.window.txt` again: 161 of 161 frames read back exact, 185 of 185 made afresh the same, the
  same hash.
- **Left:** `MCL-STUB-125` (a battle's spoils ask nothing), `MCL-STUB-126` (the recruit dialog's,
  the Hill Fort's and the town bars' creature dialogs hold no description), design-m6 §6.48's "Not
  recorded, not built".

### M6 T7a — a whole hot-seat game that opens each of M6's windows, headless by a script (2026-12-22)

On `map-client/e24-m6-t7`, from T6f's head (bafda8a: T6e, T6g and T6f with `master` be586d2), T6h's
branch merged in once its CI was green. T7 in two parts as M7's: T7a headless (this), T7b in the
window.

- **Built** (design-m6 §6.55, its table names each window with its day and player): the situation
  `clients/map/games/windows-game.toml`, the script `windows-game.txt` (81 lines: 87 commands
  accepted, none refused, 2 battles; day 5; the replay 89 commands, 0x9cf370859270f2ae) with what
  each line did under it (`#=`, `#~`), and `script::tests::windows_game` (its own file), which makes
  those facts from the engine's view after each line and compares them whole. No library code.
- **Read against the rules** (the facts as first written, by hand): the Guardhouse's 14 free
  Pikemen, 2 Griffins at 200, level 2 at 1 000 experience, the University's 2 000, the Tavern's
  2 500, the boat's 1 000 gold and 10 wood, the Ballista's 2 500, the Hill Fort's prices (a level-4
  upgrade at 75 %, a level-2 and a level-3 one at 25 % and 50 %, a level-1 one free), the casts'
  costs at their masteries, a village's 500 a day, the Sawmill's 2 wood.
- **Found:** nothing of the engine's; three lines of the first draft refused for their ids (design
  §6.55's "Facts of the engine").
- **Sounds:** none (no window of its own).
- **Checks:** the new test (the installation's drawing check in it); `ci-clients` green on
  276d949 (run 51060567446) and on e0106a7 (run 51068381966); `rustfmt`. The full `drawn`, the
  scoped verify and `check-lane` the lead's, on the branches merged.

### M6 T7b — the same game by hand in the window (2026-12-22)

On the same branch. The VM restarted before the first live run (files kept).

- **Built** (design-m6 §6.55): `clients/map/games/windows-game.window.txt` (520 lines of input), each
  under the script's line it gives, its header naming every point. Two changes of T7a's from it: the
  two `assemble` lines name the part worn last, as the window does (the state the same), and the
  Skull Helmet lies where neither human sees it, for View Air to show (the Black Market's draw and
  the final hash moved: 0x9cf370859270f2ae).
- **Played** from a fresh start under Xvfb (`--drawn-cursor`, 9 min 24 s): 9 views, 1 402 of 1 402
  frames read back exact, 1 733 of 1 733 made afresh the same, 1 402 of 1 402 changes the headless
  loop's; the replay (89 commands, day 5) and both humans' records byte for byte the script's
  (`cmp`). The shots of every window looked at against the script's `#=` lines.
- **Found, known, fixed on E24 M6 T8's branch** (seen here before it): the status window keeps 20
  Pikemen after the Guardhouse's 14 join, until the next change (R1-2), and the met Knight's army
  before the meeting's swap while his next window is open (R7-3). Nothing new.
- **Played again** on every branch merged (M6 T8, 2026-12-22), with the Enter that closes the
  Guardhouse's new box and the file's 49 `expect` lines, each met, nothing amiss: 1 487 of 1 487 frames
  read back exact, 1 753 of 1 753 made afresh the same; the replay and both records byte for byte the
  script's, the hash as before; both faults above gone (34 Pikemen after the Guardhouse; the met
  Knight's Goblins under the garrison's exchange).
- **Sounds:** none.
- **Checks:** `test_h3play` (6); no code changed since T7a's green run.

### M6 T8 — the reviewers and the fixes, every branch merged (2026-12-21 to 12-22)

M6's closure but for its checkpoint, in parallel by the user's instruction of 2026-12-21 with T6e to T7:
seven fresh reviewers, five fixers on two branches (F5 joined them on `map-client/e24-m6-t8`), then one
builder's merge on `map-client/e24-m6-closure` (T6f, T6h, T7, `-t8` and `master`, each its own merge).

- **Reviewed** (reading only; `master` at 21a32310a, before T6e to T6h): R1 the army dialog, the hire
  dialog and the visits (10), R2 the hero screen (12), R3 the meeting (8), R4 the spell book and the
  casts (9), R5 the Tavern, the boats, the University and the Thieves' Guild (9), R6 the markets (7), R7
  play's host, the harness and the data (10): **65 findings**, 42 bugs, 7 tests lacking, 7 for the
  review list, 6 docs, 3 facts kept by the client. Ten of them name one another's fault.
- **Fixed**, each with a test or its reason (the design's section names each):
  - F1 (design-m6 §6.50), the session under a window: one shared pass (`dialogs::Attended`,
    `Session::passed`) closes every window at the turn's end, a kept message or a lost connection and
    keeps a server's seat alive; one closing answer; a refused town or target no longer ends play; a
    window that does not open shows its notice.
  - F2 (§6.51), the map after a cast or a window: the reach asked again, a landing's reveal with what the
    engine told, the boats under the mouse, Fly's step sound, whether a hero can still move.
  - F3 (§6.52), input, keys and cursor: every frame decodes what it draws, a held popup's end and cursor,
    a key let go under it, Shift, Ctrl and the mouse carried between windows, a held Escape, a refused
    artifact move, a bar over a huge treasury; `h3play.py`'s `expect`.
  - F4 (§6.53), the visits and the facts: a random dwelling is what it became (its hire could not be
    accepted), GENRLTXT 423, 424 and 426, a deserted Refugee Camp, prices from the rules, an artifact
    bought sells at once, the asset gate over every table of the layout.
  - F5 (§6.54), the hero screen and the meeting: a hero the decision does not hold, the Scholar's box,
    an ally's backpack, no combination question before SoD, the creature dialog's step and cursor,
    MCL-Q215 (b).
- **Stubbed:** `MCL-STUB-134` (a map's rumour without its file) and `-137` (a server's map kind), both
  asked of the server lane; `-135` (a click on an own Shipyard), `-136` (an ally's Scholar lessons).
  `MCL-STUB-128` was F1's for a seat re-taken with a window open; M8 T8a built that, so it is gone.
  Lifted with the branches merged: `-100`, `-101`, `-107`, `-109`, `-110`, `-111`.
- **Asked:** MCL-Q215 (b) and MCL-Q255 (a) answered by the user, then three of the review list's
  (2026-12-22 17:06), built before the last gates, in play alone: MCL-Q206 (b) (the spell points' text
  after each artifact's move), MCL-Q207 (b) (the meeting given again whole after a portrait's hero
  screen) and MCL-Q200 (a stack whose count its dialog shows named by it, the singular for one; the
  plural where only a size word or a type is told).
- **Found beside the findings:** a timed game of one human played day 2 on day 1's map and date after a
  run-out (since M5 T8; the first timed game of one human in a window, `turn-ends`; F3), and the next
  day's gold under the expiry's box (F5).
- **The merge** (design-m6 §6.56): the Hill Fort, the Altar and the view of the world, built beside the
  fixers, put through the shared pass and its thirteen windows' tests; their creature type's dialogs
  step; two models' tests that pinned the old popup rule corrected.
- **Found by the merge's own runs:** `hero-screen`, `hero-artifacts` and `world` lie on maps without a town
  of Red's, so that E24 M8 T8b's last town box took their scripts' next inputs: answered now.
- **Played** on the merged code: all twenty-one window games of M6, one run each, every frame of the map
  read back exact and every one made afresh the same, every `expect` met (design-m6 §6.56's table: 3 433
  frames, 1 487 of them T7's game, its replay and records the script's byte for byte). Seven more games
  end in `expect` lines. MCL-Q200, Q206 and Q207 came after them, tested in both profiles.
- **Checks:** `ci-clients` green (fmt, clippy, the tests, deny, coverage 100 %) on b07b865bc, 0c59ac290,
  4aef988dc, 8183dc51d and, with `master`'s last merge, 50e5682a4 (run 51137425237); the tests of `h3-ui`,
  `h3-map-view` and `h3-map-client` here with the original data on 4aef988dc's code (the first run, before
  the three answers: 2 039 passed, none ignored); **`h3map.py drawn` in full: 56 situations, the sequences,
  every window's recordings and the town screen's, 0 not the same** (F4's random dwellings, F2's boats under the
  mouse and the Altar's dialog could have moved some: none moved); the scoped verify with the original data, no failing step; `check-lane`; the harness's 234 Python tests;
  `exe.py check`, `cited` (0 not covered). The first verify failed on one line F5 had added to the
  adventure lane's survey: taken out, told in its inbox. **After the three answers** `hero-artifacts`,
  `hero-screen`, `meeting` and `meetings` were played again: 47, 60, 63 and 75 frames exact, the hashes as
  before. **After `master`'s #1793** (M7's market and Castle Gate over the town screen, eleven files in
  conflict) the three crates' tests here again (one of M7's counted the reach's question twice: mended).- **Sounds:** none new (`exe.py sounds --check`: 156 sites, no `missing` row of M6's).
- **Left:** the rest of the review list (the epic, "Review lists") read with the user, its known
  differences built or stubbed (the user's rule of the same day, `docs/08-work-process.md`, "Faithful to
  the original"), M6's archive and the README's row (a `shared/` pull request).

### M6 T8's hand test — the kit `m6a` (2026-12-22, 17:18 to 17:35)

The user played `m6a` on Windows, built from b07b865bc (before MCL-Q200's, Q206's and Q207's changes): two
games, `m6a.cmd` (parts 1 to 5, two humans) and `m6a-timer.cmd` (part 6, a turn of a minute). **All six
parts passed**, five of them "all good": an artifact on the pointer, the Altar with a level-up over it, a
meeting then Dismiss, the spell book and the walk after Town Portal, the University and the Tavern's film,
the time running out with a window open. His notes, the report and the records: the user's
`clients/out/win/m6a/`.

- **Dismiss** (part 3's question): as he knows it from the original; nothing of it is recorded.
- **"Slider buttons had no click sound, but that might be correct"** (part 2, the Altar's bar): it is. The
  original's slider plays no sample: none of the 156 sites that play one (`docs/exe/sounds.toml`) lies in
  its code (0x596050 to 0x597150), and its press and release (`scrollbar_press` 0x596980,
  `scrollbar_release` 0x596AF0) call no `button_press`. Nothing to change.

### M6 T9 (the windows) — the review list's windows made the original's, the user's answers built (2026-12-22)

One of T9's four builders, beside the casts, the originals and the network: the list's items 1, 2, 4, 6, 17,
18 (its second half), 23 and 26 and the answers MCL-Q201 to Q211. Design §6.57.

- **Read** (`scripts/exe.py`): `creature_dialog_run` 0x5F47F0 (the shared deadline set anew), the hire's
  cursor (0x550145) and its panel's draw (0x550CDE), Split's key (0x5CFF32), `swap_worn_click` 0x5AF7E3 to
  0x5AF951, the rumour's leader (0x4CD263), a tavern hero's owner and his morale and luck (0x4E3B6F),
  `hero_leave_game` 0x4D9EC0 whole, the army dialog's hover's OK case (0x5D07D6), each window's refusals.
- **Built:** a card's creature dialog steps (4); a purchase that leaves the hire open shows in the map's
  status window at once (26); D splits in the army dialog and at a garrison (6); a worn artifact goes onto
  the other hero's combination by two of the engine's moves (17); a rumour's leader by his typed name, the
  first letter upper-cased everywhere (23); an ally's Alliance read back for the morale's description (18). By
  the user's answers, in play alone: a held artifact stays where it was picked up at every close (Q211 (b); item 1
  as before T9: the original's, begun here, taken out again), the portrait's own text (Q201 (b)), the
  meeting's frame, selection and line kept (Q209 (b), Q210 (b)).
- **Was the original's already:** an offered hero's numbers on the Tavern's held screen (23), an ally's
  creatures' morale (18), what the windows refuse (2: the list's own example is out of reach; 43 states given
  1 000 random inputs each, no refusal).
- **Recorded:** six new entries, each **exact in three runs** on the merged build: the army set's `split-key` (D as
  Split's click) and `split-key-none` (disabled, no key), the meeting set's `lifted-lit`, `lifted-swap`,
  `lifted-bag` and `lifted-closed` (item 17 on the new situation `meeting-swap`: the original's lit hand, the
  Alliance on the cursor, dropped into the backpack, given at OK). Item 26 by one run not kept (design §6.57). The
  sets whose windows changed drawn again without Wine, every entry the same: army, meeting, hero, altar, recruit,
  tavern: the recordings' profile did not move.
- **Played** in the window (`h3play.py`), each file's `expect` lines met, every frame read back exact, the same
  made afresh and as the headless loop's: `factory` (new; 57 frames), `garrison-exchange` (Split by D; 47),
  `meeting` (the Ranger's helm held at the OK, then on her screen; 70), `altar` (92), `hero-artifacts` (47),
  `turn-ends` (175; the helmet still carried on day 4). All six again on the merged build: nothing amiss.
- **Told:** `MCL-STUB-142` (17 with both backpacks full), `-143` (with MCL-Q285), `-144` (an ally's
  alignments where no number tells the Alliance).
- **Asked:** MCL-Q285 (a dismissed hero's unspent morale and luck in the tavern), MCL-Q286 (a swapped
  artifact on the cursor at a close).
- **Sounds:** none new (`exe.py sounds --check`: 156 sites covered); D presses with the button's sample
  (`h3_ui::press`), as its click.
- **Checks:** `ci-clients` green (fmt, clippy, the tests, deny, coverage 100 %) on 06ddc1dc58 (run
  51147739494) and, with the closure's last merge, on 4691b1ef7e, the last commit of code (run 51164655039);
  `h3-map-view`'s tests and `h3-map-client`'s 128 of play here with the original data; the harness's 119
  Python tests; `exe.py check`, `cited` (0 not covered). Not run here: `drawn` in full, the scoped verify,
  `check-lane` (the lead's, on T9's four branches joined).
- **Left:** the two questions, the three stubs; held descriptions over a card's creature dialog
  (`MCL-STUB-126`, built right after: below); over a server no artifact was held at all (`MCL-STUB-106`,
  lifted by the network's part).

### M6 T9, `MCL-STUB-126` — the descriptions over a creature type's dialog (2026-12-22)

Added by the coordinator after the windows' items; branch `map-client/e24-m6-t9-126`. Design §6.49.

- **Built:** a right press over the creature dialog the recruit dialog, the Hill Fort and the Altar run holds
  the description of the item there. The popup's rules moved into the one dialog every host runs
  (`h3_ui::stats::Modal`), `creature::Open`'s own copy gone; a town's hire has it with the recruit dialog.
- **Found and mended:** the creature went on stepping under a description over the army dialog, the hero
  screen and the meeting (since T8 gave it its clock); it stands now, as in the original.
- **Recorded:** each twice and exact: `recruit` and `hill-fort` `creature-described`,
  `creature-described-released`; `altar` `creature-described` (three shots); `hill-fort` `creature-enter` and
  `university` `refused-enter` (below). Drawn again without Wine, every entry the same: recruit, hill-fort,
  altar, university.
- **Found by the recording and mended:** the Altar's last shot: closed by Enter, the original's status line
  stays as it was before the dialog, ours named the item under the mouse. The Hill Fort and the University
  did the same; a key's close writes no line now (§6.49).
- **Played** (`h3play.py`): `factory` (the right button held on the attack), `garrison-exchange`, `altar`:
  every `expect` met
- **Tests:** `h3_ui`'s `a_held_description_takes_every_input_of_the_dialog`, the three models', play's
  `a_description_is_held_over_every_window_s_creature_dialog` (six windows).
- **Sounds:** none (the popup plays none).
- **Checks:** `ci-clients` green on abbac06e86, the last commit of code (run 51191688452); the harness's 119
  Python tests; `play::tests::hosted` here with the original data. Not run: `drawn` in full, the scoped verify
  (the lead's).

### M6 T9 (the spell book, the casts, the view of the world) (2026-12-22)

The review list's entries 11 to 15 and 20, by the user's words of 17:51 and 18:40 (identical to the
original, or a stub, or a question for a slip of its own); beside two other parts, on
`map-client/e24-m6-t9-casts`. The design is design-m6 §6.58.

- **Read:** `wait_for_sample` at its seven casts, `spell_book_proc`'s clips and `video_play_fullscreen`,
  `hero_can_move` and `cheapest_step_from`, V in `adventure_key_down`, `tile_click_path`'s right branch,
  `monster_popup` with its dialog, `hero_popup`, `popup_run_held` (all in `docs/exe/map.toml`).
- **Built:** the casts' wait for their spell's sound, its end by the focus's loss (12); the page turns'
  clips over the map's and the hero screen's book by the host's setting (11); V (20); the monsters' and the
  heroes' popups of a right press on the map, with and without Visions (14), Disguise on an own hero's quick
  view everywhere it shows; Scuttle Boat's pointer in play (15, MCL-Q290 (b)). Entry 13: a table, no
  difference a player can meet.
- **Recorded:** five casts with the sound on, ten book screens of the page turns, two sequences of the
  popups, each twice and exact against ours in every frame. The sound runs showed three faults the
  silent ones hide (§6.58) and one of the comparisons' cursor; the popups that a hero's stacks out of Visions'
  reach take the short size words, not a monster's.
- **Played** in the window, headless: `popup.window.txt` (new: the popups before and after Visions and
  Disguise are cast, 12 of its report), `world.window.txt` with V (16), `book.window.txt` with the clips and
  one stopped by Escape (9), `book-casts.window.txt` silent and with `--sound`, `book-targets.window.txt`
  with `--sound` (the same final hash with the waits as without).
- **Told:** the client lane (the battle's book's page turns). **Asked:** MCL-Q289 (does the user's Windows
  wait for a spell's sound), MCL-Q291 (an own hero's Disguise shown to its owner).
- **Stubbed:** `MCL-STUB-145` (whether a hero can still move after a jump: the engine and the wire),
  `-146` (the other right presses), `-147` (Expert Disguise for its owner: the wire).
- **The harness:** `frames` takes a right press's popup (`[[popup]]`), a hero's `disguise` and `visions`; the
  look over the view one move at a time; `book` a running clip (`animated`, `wait:`); `h3play.py --sound`.
- **Sounds:** the casts' rows (`timeline/sounding.rs`), the ocean's loop at the lift compared; no `missing`
  row (`exe.py sounds --check`: 156 sites).
- **Checks:** `ci-clients` green on c776b770d (run 51171994603: tests, clippy, 100 % coverage); `exe.py check` and `cited`, `test_h3map.py`, `test_h3play.py`.
- **Left:** nothing of these entries but the three stubs and the two questions.

### M6 T9 (originals) — what was never compared with the original (2026-12-22)

The review list's items 3, 5, 8, 16, 22, 24, 27 and 28, each settled by a recording, by the code where none
can show it (design-m6 §6.59).

- **Read:** `mobilize_hero`'s call in `hero_leave_game`, `hero_loss_effect` and `hero_screen_show`'s end
  again, `spells_sort`'s test, `random_dwellings_resolve`, `modal_loop`'s fade argument, `map_kind`'s
  writers; `button_press` and `input_post_mouse_move`'s callers for the hint after a click (not found).
- **Built, made the original's:** the Scholar's lists highest level first; a spell by the original's
  number in every window (58 to 69 were one off in play: the book, scrolls, Shrines, visits, the Mage
  Guild); every map on Shadow of Death's hero screen, meeting and Altar (`MCL-STUB-137` gone, the server
  lane's request withdrawn); a dismissed hero lifted before it dissolves, the status bar empty meanwhile;
  a random dwelling's one entrance; a record's Scholar's box and Shipyard dialog; the old level's minimap
  while Town Portal's landing dissolves; the hero screen's hint after a press let go off its button; a
  town screen's held boxes ending at the left press.
- **Were the same:** no fade (ten kinds of window), a held box's end, the Tavern's film, a hire on the map,
  the four elementals, bad morale's and luck's boxes, a Spell Scroll's, an anti-magic garrison, a
  University visitor of eight skills, Town Portal with every town visited.
- **Recorded,** each exact twice: 27 set entries (hero 14, meeting 5, Altar 2, hire 2, army 1, University 2,
  Tavern 1) and six sequences (`game-scholar`, `game-scholar-many`, `cast-portal-below`,
  `cast-portal-list-none`; `dismiss` and `tavern-hire`, whose windows only play hosts).
- **Played:** `dismiss.window.txt` and `hire.window.txt` against their recordings: 0 pixels differing.
- **Told:** nothing asked; what the map shows with another hero than the selected dismissed (the view
  centres on the selected one) is the original's.
- **Sounds:** none new.
- **Checks:** `ci-clients` (the last commit's run in the report), `exe.py check`, `cited`, `sounds
  --check`, the harness's Python tests. `drawn` in full and the scoped verify are the join's.
- **Left:** Town Portal to an ally's town and Dimension Door from a boat not recorded; a random dwelling's
  entrance and a record's Shipyard seen by tests alone.

### M6 T9 — the network meeting (2026-12-22, `cross-lane`: adventure, server, client; branch `map-client/e24-m6-t9-network`)

The user's policy of 18:40 (faithful to the original but for its slips, security and exploits) on the
review list's items 10, 19 and 25 and MCL-Q214, with his consent to the engine's and the wire's part.

- **A third hero from the meeting** (item 10): any own hero is managed while a meeting, an army dialog or
  an exchange is open, as without one; between two heroes only those the decision holds (GAM-MAN-001,
  design-m6 §6.60). `hero::managed` gone.
- **A hot seat's team-mate** (MCL-Q214): (a) by the user, an exploit; nothing built.
- **Resources sent** (item 25): `ResourceSent` to the receiver alone (ADV-MKT-004), his box with the
  giver's name for 15 s in a network game (§6.60). `MCL-STUB-151`, `-152`.
- **The network meeting** (item 19; §6.61): read whole first; the engine's trade (GAM-TEM-005), protocol
  **v161**, replay format **45** (only the `format` line of the goldens moved, no hash), the held
  artifact's query (`MCL-STUB-106` lifted, so a server's client moves artifacts at all), the screen for
  both players and play's hosting of it. MCL-Q256 (b) and MCL-Q257 (b) answered by the user the same
  evening. `MCL-STUB-153`: the exchange screen's chat.
- **Found:** `GameState` had one spare byte left (`grail_finder`'s): a second `bool` grew it and the
  `fork-*` benches by 2.1 %, so the host's two switches share a byte (`switches`), their bits the hash's.
  A player's world lacked a decision it is the other side of (`state/world.rs`): the trade is kept there.
- **Not recorded:** no network game runs under Wine; everything of §6.60 and §6.61 rests on the code.
- **Sounds:** the button's press is the common one (`h3_ui::press`); no sample of its own is read in
  `swap_button_click`.
- **Tested over a server** (`play/tests/trade.rs`, on the installation's archives, two seats' windows on
  the loopback server): both windows, an artifact picked up and given, the action handed over with one
  held, a stack given back, both kinds of OK, the trade's end. It found two gates of the client that
  refused the visited hero's player out of his turn (`Viewed::command`, `Seats::play`).
- **Not run:** two real windows on a server. That the visited player's window opens after the visitor's
  walk (`window.rs`, the trade beside the host's dialog) is read and compiled, not played: for the hand
  test: that it opens, and that a town screen or a box the player has open closes for it.
- **Checks:** GitHub on e97fff800 (`master` with #1799 in it): the core run 51169727481 (gates, coverage
  100 % on twelve crates, replays, bench) and the clients' 51169757128 all green; here the map client's
  360 unit tests with the installation. The last commit's runs are in the pull request.

### M6 T9 (the chat) — the exchange screen's chat, a box over an open window (2026-12-23, branch `map-client/e24-m6-t9-chat`)

The two stubs the network meeting left, built because a milestone does not close over a known difference (the
user). The client alone, no word of the wire changed.

- **The chat** (`MCL-STUB-153` gone; design-m6 §6.61): every game's, the map's edit and keys, the lines between the
  armies; #1800's battle chat reused, one host's part (`Voices`) for the battle and this screen. Read on the way:
  the lines are drawn at a change alone, so older ones of the map wait for the next; Escape leaves the status line
  covered.
- **A box over what is open** (`MCL-STUB-151` gone; §6.60): a gift and another player's end open at once over
  every hosted window, the town screen and the system options, one at a time; the window waits under it, and what
  would close it too. The resource bars take a gift at its box's close: the map's had it only at the
  viewer's next turn.
- **Recorded:** six stills of the chat in a single game, each exact twice; the set's older ones unchanged
  (`--drawn`). **Not recorded:** a line of another player's, any box over a window (no network game under Wine).
- **The harness:** the meeting's inputs `key:tab`, `key:f1`, `key:f2`, `type:`, `wait:` (`clients/capture/README.md`).
- **Asked:** MCL-Q258 (a window's own box closed by a gift's deadline: a slip). **Told:** the ai lane
  (`MCL-STUB-152`, its inbox; "The last task" has the client's half).
- **Left:** `MCL-STUB-149` (an artifact on the acting player's cursor: the server's wire); the changes of a
  portrait's hero screen told one by one (the server's way).
- **Sounds:** the chat's four rows name the exchange screen; the box has none of its own but its button's press.
- **Tested** over the loopback server with the installation: a line typed in one window shown in both; two
  gifts over the town screen, the second after the first, the bar after them.
- **Not run:** two real windows on a server.
- **Checks:** on GitHub `ci-clients` 51216796105 (tests, clippy, 100 % coverage of `h3-ui` and `h3-map-view`) and
  `ci-core` 51214764292 (gates, coverage, replays, bench) green; `exe.py check`, `cited`, `sounds --check`; here, with
  the installation, the map client's window tests of the boxes, the trade, the game's end and every hosted window.

### M6 T9 (by hand) — nothing is left for the user to try in the original (2026-12-22, branch `map-client/e24-m6-t9-hand`)

The user (23:12) wanted one test map for the hand experiments, of what cannot be settled any other way. Every
lane's open questions, stubs, batches and review lists were searched for them: nothing is left for a map.

- **Settled** with the game's own `MSS32.DLL` 5.0e run alone, without the harness's hooks, on devices that play in
  real time (`clients/capture/mssprobe.c`; its README, "The sound library alone"): **MCL-Q289** (a), the original waits
  for a cast's sound on Windows too; **MCL-Q78**, its music goes on at its place, as ours: `MCL-STUB-11` lifted, §5.33
  and `music_stream_start` 0x59AB2F corrected. **MCL-Q89** (the hot seat's cover) is not
  touched here: that call waits too, and the user decided on a setting (23:42), another agent's to build.
- **An agent's, told in the inboxes:** batch 2i, BAT-Q58 and the unstaged candidates (battle); the kit `m8-net` under a
  newer Wine first (the lane, M8); the results files of E31's traces b and c (ai); three recordings and a reading (the
  epic's "The last task").
- **The rule** in `TRAPS.md`: what goes to the user as "check it in the original" has been tried in the code, under
  Wine and with the real DLL.
- **All the user's tests of the original ran with the HD mod** (he confirmed it, 23:42: Windows 10 has no 16-bit
  colour mode, so the bare game does not open in a window there): `TRAPS.md` says what follows.
- **Not shown:** the whole game with the hooks off; what the HD mod does itself (its DLL is not staged).
- **Sounds:** none new; no behaviour changed.

### M6 T9 (the join) — the five parts on one head (2026-12-22, 23:03 to 12-23, 03:45; branch `map-client/e24-m6-t9`, `cross-lane`: adventure, server)

The windows, the casts, the originals, the network's (#1802), `MCL-STUB-126` and the hand tests' docs merged, then
`master` to #1805.

- **Where they met:** the held artifact is the engine's read over the wire since the network's part, so the windows'
  two moves onto a combination come with it: `h3_game::HeldArtifact::lifts`, `wire::game::Held::lifts`, protocol
  **v162** (§6.57). A cast's wait asks the player's own levels, which the system options' bars change at once. #1800's
  rule that a box shows the mouse failed on the popup the right button holds: `popup_run_held` 0x602A40 hides it, and
  the frames of `popup-map` and `popup-visions` under a held popup are the original's: exempt.
- **Tested on purpose:** `play/tests/hosted.rs` (a listed hero's artifact held over the meeting; the held reads, the two
  moves and the turn's end over a loopback server; the popups and the plain view of the world there as in process),
  `timeline/tests/sounding.rs` and `popups.rs` (a player's line, the turn's time, a kept message).
- **Answered:** MCL-Q285, Q286, Q291 (a), MCL-Q185 (a); `ADV-QUIRK-94`; `MCL-STUB-143` withdrawn, `-148` and `-149`
  registered for differences that had been told without an id.
- **Checks:** `ci-clients` 51223712150 and the core run 51223737228 green on a0e1f4cc5. `h3map.py drawn` in full on
  08c2a2872, in two runs (the VM restarted during the first; its 202 sequences not drawn again): nothing changed; four
  sequences of the originals' part had no digests yet, recorded now (their frames exact against the original). The
  scoped verify with original data on a0e1f4cc5: every step passes but `check-lane`, which passes with `--cross-lane`.
  `h3-map-client`'s tests with the installation: 370 of 371; `two_seats_set_a_game_up_by_flags_…` waited 60 s for its
  server in vain on a loaded VM and passed three times alone.
- **Not played:** two real windows on a server, by hand or by a script.

### M6 T9, the waits for a sound (2026-12-23)

The user's decision of 2026-12-22 (23:42) on MCL-Q89 and MCL-Q289: both variants, waiting the default; his
runs of the original had the HD mod, which does not wait. Branch `map-client/e24-m6-t9-waits`. Design §6.62.

- **Built:** the player's setting `wait_for_sounds` (`settings.toml`'s `[sound]`, `--wait-for-sounds on|off`
  for the shell's window and `h3-map-view play`), on by default. New waits: a hot seat's cover (a turn's start,
  a computer's attack on a human) and the town's shows (a building, a ship, a hire). Behind the setting too:
  the casts' waits and a hosted battle's.
- **Read:** a timed turn's clock starts after the cover's wait (0x4C781E), a network game's turn has no cover
  (0x419CAE): no server's clock is held.
- **Left:** the battle's start sound waits either way (the client lane's `Setup` has no switch: its inbox).
- **Tests:** both ways in the models, the settings and both programs' options (§6.62's list).
- **Sounds:** none new; the rows of `NewWeek.wav` and `buildtwn.82M` name the wait.

### M6 T9, the rest: the focus, the held button, the Altar's book, the own Shipyard (2026-12-23)

Branch `map-client/e24-m6-t9-rest`, from the waits' head: the last known differences of M6's windows (the
coordinator, 2026-12-23), each its own commit.

- **The focus ends the town's wait too:** one rule for the map and the town (`h3_map_view::waits`, §6.62).
- **A button the left button holds clicks at the right one's release** in every window and box of the map
  (§6.63): one procedure in the original, one rule here.
- **The spell book at the Altar** (`MCL-STUB-115`, §6.64): hosted by the code of the cast button's book; recorded,
  exact three times. Left: a Tome laid on the altar still in the book (the stub narrowed: the engine's `Book` query
  must take what is off the hero).
- **An own or an ally's Shipyard clicked from afar** (`MCL-STUB-135` lifted, §6.65): the visit's boxes and boat
  dialog without a walk; the view told all it needed. Six sequences recorded, exact twice. **Asked:** MCL-Q287 (the
  resource bar after Build: the new numbers at once, against the original's old ones).
- **The combinations' questions** (`MCL-STUB-148`, §6.48; branch `map-client/e24-m6-t9-rest2`): several of one
  command each at its gift's place, a reward's eighth after its box (`game-gain-eight`, exact twice); a new
  game's artifact bonus asks over the loading screen (`h3map.py start`: four recordings, exact twice; played:
  `start-gain.window.txt`). Left: a network game's host (the stub narrowed, the server lane's inbox); the
  loading screen held through the question (the client lane's). **Sounds:** `button.wav` at the question's
  presses; none of its own.
- **`strict-fixed`: both symbols on an explored hero's tile** (MCL-Q249 (b), §6.47): the view of the world reads
  the quirk in the session's rules, so no wire change; tested in both profiles, on the engine's own sights too;
  `h3map.py world --drawn` the same.

### M6 T9 (facts) — what only the engine could tell the client (2026-12-23, branch `map-client/e24-m6-t9-facts`)

Three stubs of T9's parts that needed the engine and the wire, and a fourth that became a question (design-m6
§6.66; `cross-lane` adventure and server by the user's consent of 2026-12-22, 23:12).

- **Built:** whether a hero can still move (ADV-MOV-018, `MCL-STUB-145`), the player's own faction
  (TWN-SET-001, `MCL-STUB-147`) and the Alliance's flag of a hero's facts (GAM-HER-005, `MCL-STUB-144`):
  protocol **v166**, no new message; play reads each. No state, hash, replay or pack format changed.
- **Asked:** MCL-Q264, a drop onto a combination with both backpacks full: no engine move without a new kind
  of saved state, so `MCL-STUB-142` stays.
- **Read again whole:** `hero_can_move` 0x4E5F30; `adventure_map_item` 0x412BD0 new in the address map. What the
  original does with an artifact on the cursor nobody can take: it is lost (0x5AED20, 0x4E3070).
- **Found:** `can_move` first built every terrain's price for each hero, before and after each recorded command
  (+44 % of its `apply`); it reads its own tile's price now (+3 %). The hygiene property met the own faction at
  once: a Random choice is a draw of the seed, so it is left out as the tavern's heroes are.
- **Left:** the Admiral's Hat's share of the points after a boarding or a landing (§6.66, not new).
- **Sounds:** none.
- **Checks:** GitHub: the core run 51214500669 on cc62cf615 (gates, coverage 100 %, replays unchanged, bench) and
  the clients' 51216270763 on 49556b4a3 (one client test later). Here: the map client's 374 unit tests with the
  installation, `check-lane --cross-lane`, `check-docs`, `exe.py check` and `cited`.
- **Not run:** a window game (`h3play.py`), the recordings' `drawn`, two real windows on a server.

### M6 T9 (the second pull request) — the held artifact on both screens, the Admiral's Hat (2026-12-23, branch `map-client/e24-m6-t9-second`)

The facts and the chat joined, and M6's two known differences left built (the user: a milestone does not close with
one open). `cross-lane` adventure and server, in protocol v166.

- **Built:** in a network meeting the artifact on the acting player's cursor is gone from its place on the other's
  screen (`MCL-STUB-149`; design-m6 §6.61): `ClientMessage::TradeHeld`, checked by the session
  (`session::game::held`), and `ServerMessage::TradeHeld` to the trade's other player alone; no state, no hash, no
  record. After a boarding or a landing with the Admiral's Hat the view keeps the engine's points and the hero moves on
  (`Loop::moored`; §6.66).
- **Built later the same day** (the user's word for each engine and wire change; design-m6 §6.64, §6.67): the world
  view's minimap colours every tile an unexplored mine or town is recorded on (`MCL-STUB-120`, ADV-INF-010, -011:
  `WorldView::marks`, tiles and owners, no object's mask); a map's own rumour told with its text (`MCL-STUB-134`,
  GAM-RUM-005); the Scholar's box names what the ally's hero learned (`MCL-STUB-136`, HER-SPL-007: `MeetingTaught`); the
  book over the Altar lists what the hero wears in the window (`MCL-STUB-115`, GAM-SPL-002: `GameQuery::Book`'s
  `moved`, `h3_game::book_with`), its Tome case recorded.
- **Left for the next pull request, both the user's yes (14:29):** `MCL-STUB-142` (MCL-Q264: the way first answered, two
  of the engine's moves held back by the client, cannot make the exchange where a third artifact is in it, which is every
  position the original lights on the giver, and a turn's time can end between the two; so one command made whole or not
  at all) and the network host's start question (`MCL-STUB-148`, MCL-Q265). `map-client/e24-m6-t9-swap`.
- **The loading screen** stays up for a new game's combination question (MCL-Q265; `h3-client`'s shell; §6.48).
- **Joined with M7's T9** (#1811), which had built the town's wait for `buildtwn` too: one rule now (§6.62; design-m7
  §7.91, whose reading of a volume of 0 was wrong: 0x59A24B starts no sample). Protocol v166.
- **Found by its test:** a lost connection's held artifact was told as ended only at the host's next step (the seats
  read in one pass); the seats without a connection are cleared first.
- **Left:** a pick-up inside a portrait's hero screen over the meeting is not told, as the original's.
- **Sounds:** none of their own.
- **Tested** over the loopback server with the installation: both windows through a worn axe picked up and put back
  (its Attack too), a carried one picked up and given, one held as the action passes and as the visited player
  leaves; the word and what was told across a command and a lost connection; the Hat on one machine and over a server.
- **Checks on the joined branch:** `ci-core` 51350076322 on 4689c3fbd (nothing under `crates/` changed after it) and
  `ci-clients` 51353980831 on 09695a341, both green (the run before it found two merged rules without a test);
  `check-lane --cross-lane`; the shell's own window with the start's question, looked at. **The heavy gates** on
  09695a341: `h3map.py drawn` in full, nothing not the same (56 situations, 227 sequences, the town's; `dismiss` and
  `tavern-hire` have no drawn half, as before); the fourteen windows' sets `--drawn`, all the same; twelve window games
  (`h3play.py`: the Altar, the view of the world, both meetings, the gains, the start's question, the Shipyard from afar,
  the Tavern, the book, the hero screen's artifacts, the turn's ends, a build), every frame read back exact and every
  change the headless loop's; the scoped verify with the original data, its one failing step `check-lane` without the
  label.
- **Not run:** two real windows on a server with the held artifact (the loopback server's tests stand for it).

### M6 T9 (the third pull request) — a swap with both backpacks full, the network host's start question (2026-12-23, branch `map-client/e24-m6-t9-swap`)

M6's last two known differences that were its own (the user's yes of 2026-12-23, 14:29: MCL-Q264 (a), MCL-Q265 (1)).
`cross-lane` adventure and server, protocol v167, replay format 46.

- **Built:** `Manage::Held` (HER-ART-009; design-m6 §6.68): an artifact taken up and what was done with it in a row, all of
  it or none; the read with the same steps; the meeting holds on while an artifact has no other place
  (`MCL-STUB-142` lifted). `GameObservation::bonus_artifact` to the bonus's owner alone, a network game's host asked over
  its loading screen (`MCL-STUB-148` lifted; §6.69).
- **Unchanged:** every state and hash (the golden replays' format line alone moved), the listings, so the
  computer players and `h3-sim`'s encodings.
- **Found:** two artifacts one hero wears always change places, so the hand never holds one in a network game's trade
  or with an ally's hero; the message of what is held there needed nothing (built, then taken out again).
- **Recorded:** the hand's five cases with both backpacks full, exact twice (`meeting-hand.toml`; §6.68).
- **Measured:** a fact in each player's state cost a fork 2 to 3 % at first; it lies in the block the forks share now, and
  a fork costs what it did. `legal-trades-36` re-baselined (+0.92 % on `master`: a management command may hold a list).
- **Left:** the turn's time waits 15 s at most for the host's answer (§6.69, *provisional*).
- **Sounds:** none of their own.

### M6 T9's hand test — the kit `m6b` (2026-12-23, 22:32), the start's question asked in the game (branch `map-client/e24-m6-start-question`)

The user played `m6b` on Windows, built from 46ef3291b: two windows on the kit's own server (parts 1 to 3: the
network meeting, a window in the way, the chat and the third hero, gifts), the waits for a sound on (part 4) and off (part 5), a
combination completed at the start (part 6). **Parts 1 to 5: ok**; part 6 as described, and a decision:

- **The start's question** "seems to be a bug in the original; the question should only appear inside the game, at the start
  of the player's turn" (MCL-Q265 amended, `MCL-QUIRK-100`). Built the same evening (design-m6 §6.70): the first of the
  boxes of each human's own first turn, of every human whose own bonus completed a combination; the shell's special way, the
  ask's own window loop and the host's alone gone. `cross-lane` client (`h3-client`'s shell and lobby as they were before
  T9); nothing under `crates/`, no protocol.
- **Part 5's remark** ("town build apparently now waits for animation, which is almost as long as the sound"): no fault. Measured
  in play (a click on the hall 0.3 s after Build, taken at the show's end): with the waits off the hall opened 1 244 ms after
  Build, the show's own 8 × 66 ms and 7 × 100 ms (1 228) and a frame; with them on 2 411 ms, `buildtwn.82M`'s 2 409. The
  sample is loud up to about 1.8 s, so the two seem near. Nothing else holds the show.
- **Tested:** design-m6 §6.70's list; the clients' whole tests with the installation; `h3map.py start --drawn` the same (four
  recordings); the window games `start-gain`, `start-gain-seat`, `gain`, `town-events-seat` and two real windows on `h3-server`, every
  frame read back exact.
- **The lane's quirks ledger** moved to `docs/rules/quirks-map-client.md` (the queue's "E24 M7's rest").
- **Sounds:** none.

### M6 — the specialists' Upgrade away from a town (2026-12-24 to 28, branch `map-client/e24-m6-specialist-upgrade`)

Gelu's and Dracon's Upgrade in the hero screen, the meeting, the army dialog and a garrison's exchange (GAM-MAN-004; design §6.71).
Told in the lane's inbox by E12 T46 after the windows were built and on no list since; found as M6's leftovers were looked over,
and built before the closure (no milestone closes with a known difference open).

- **Built:** the town's path made the one path: the offer, the question, the command (`creature::Upgrade`, `open_away`,
  `Answer::Command`); the price on the resource bar at once.
- **Recorded:** 32 entries in three sets, exact twice; `differing = 0` in all at the first try.
- **A trap:** a situation with `resources` and one hero needs `select` a town and `reselect` the hero (the turn start's
  selection redraws nothing); a meeting's right-hand slots begin at x 503, not beside the left's.
- **With it:** a loaded game asks nothing of its start's combination again (`Game::loaded`; §6.70): saved in its first turn
  after a No, it had asked at the load.
- **Sounds:** none new.

### M6's closure (2026-12-28, branches `map-client/e24-m6-close` and `shared/e24-m6-close`, docs only)

The user, 2026-12-23, 22:40: "M6 closes upon the last merge"; 2026-12-28, 22:23: "Close M6, but this lane is the first to
finish out of the three client lanes working on this epic, so a fresh session for this lane will take on all of the open items." His checkpoint: the kits `m6a` (2026-12-22) and `m6b` (2026-12-23) passed in
all their parts, the start's question changed by his decision; that every human whose bonus completes a combination is asked
at his own turn he was told, and did not object.

- **Archived:** M6's section and its review list in `E24-archive.md`, with the closure's additions; the
  sub-lane's queue of M6, its inbox (each entry looked at, none asks for work) and its archive in the lane's
  `QUEUE-ARCHIVE.md`, seven finished M6 entries of the lane's inbox with them.
- **"The last task" made one list** (the epic, L1 to L12, a proposal) and given to `map-client-sub1`, which goes on: M6's seven stubs
  (`MCL-STUB-108` lifted by the client lane the same day, #1834), the stubs of M1 to M5 and M7 no milestone held, the
  sixteen answered questions still to build (four of the twenty are done), the older review lists' four points as the audit has them
  (`review-m6/AUDIT-M7-M8.md` on the review branch), two found while compiling it: Necromancy's box after a battle, on no stub,
  and that a local game's computers take no turn still (`MCL-STUB-5`), though E31 is done. The sub-lane's `HANDOFF.md` and
  `QUEUE.md` written anew for it.
- **Looked over for what M6 leaves behind:** no open question in its block; its stubs, each with its holder, "The last
  task" of the epic; nothing `missing` of M6's in the sound ledger. **Found:** Gelu's and Dracon's Upgrade away from a town, told in
  the lane's inbox (E12 T46, 2026-12-22) after the windows were built and on no list since: M6's own, so built before the
  closure (the entry above). With it a loaded game no longer asks again of its start's combination.
- **The hand kits' sources** (`m6a`, `m6b`: the sheets, the scripts that build and dry-run a kit, the user's results) are on the
  review branch `map-client/e24-m6-t9-review` (`docs/lanes/map-client/review-m6/`, not for merging). `m6b/dryrun.py` plays
  two windows side by side on one display: M8's next kit can start from it.
- **Next:** the lane's rest of M8; beside it "The last task", `map-client-sub1`'s, a new session's.
- **Sounds:** none.
