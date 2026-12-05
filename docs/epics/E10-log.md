# E10 — the log of done tasks

The record of each E10 task, newest last (`docs/08-work-process.md`, "Keeping the start-of-session
reading small": grep the task's id, never read whole). The epic file keeps one line per task.

## Increment 1

### Increment 1, round 1: T1a, the teams and the game's end survey (2026-11-27, `adventure/e10-t1a`)

**The cut** (decision 8, the user at T1a's start after the reading was measured: the end about 4
to 5 KB still unread, the teams about 2 KB new, the gathering of about 60 team tests read by E08
and E09, the census): **whole**; not chosen: two parts with the end first (recommended), two parts
with the teams first. **Baseline:** `master` 003fca0 (#1210 merged; T145's #1207, #1209 merged);
the setup's light gates passed (`verify-once`: the sandbox's fingerprint). Staged the originals
from the PC at the start (17 files, SHA-256 against the PC's `staged-sums-2026-11-25.txt`: all
equal). Survey `docs/rules/surveys/E10-teams.md` §0 to §13:

- **The census** (§1, a throwaway program over `h3_map::read`, not committed): 51 maps with teams
  (43 "(Allies)" twins; 2v2 17, 2v2v2 9, …), 97 teams of two or more human colours, 23 teams of
  computers only; three maps start Red with a hero and no town; no colour starts with neither.
- **Elimination** (§2): the check's colour loop re-read; the count-down read at
  `next_player_turn` 0x4C7133 (the outgoing player's, at every turn's end, after that turn's
  check) and the days' box at `player_turn_start` 0x4CC8DA (ArrayTxt 128, 129); seven of the
  colour's own turns either way; GENRLTXT 7 and 8 need the colour current (A-55, A-56).
- **A defeated player** (§3, `player_defeated` 0x4F11A0 read whole): the flag, the Shipyards,
  mines, Lighthouses, dwellings and garrisons neutral, the heroes into the pool from the last, the
  tavern offers freed.
- **The end** (§4): the 37 calls by caller; the turn points (every turn's end; a human's turn
  start only; `new_day`'s check only with the resources victory met; not at the first turn's
  start, A-57); the verdict re-read (the viewing human's team; no human left: lost); the 36
  readers of `scenario_ended`.
- **A removal** (§5): none in the original; the network's drop (`network_player_drop` 0x556430
  read whole): the colour stays, the computer plays it.
- **Teams** (§6): the 85 readers of the team bytes sorted by what a team shares: the fog, the
  marks (the obelisks' too), the ownables, the meeting's give-only gifts (E08 T44a), the towns,
  Town Portal's team list (`hero_relocate_spell`'s three team tests, `town_gate_dialog_create`),
  the teleporters' exits, the views (`hero_popup`'s level 2 for the team); the engine's 22
  `allied` sites and 72 E10 marks (§7).
- **VCMI 1.7.5 and the wiki** (§8), the disputes D-80 to D-84 and the candidates A-55 to A-57
  (§9), batch GAM-1's six rows (§10; named GAM, E08's batch 10 owns the rows `E10-n`), the
  interfaces' sketch (§11), the ids `GAM-TEM` and `GAM-END` (§12), T1b's nine questions (§13).

`docs/exe/map.toml`: twelve entries new (`dialog_team_flags_a`, `step_team_town_gate`,
`days_without_town_countdown`, `days_left_box`, `network_player_drop`, `network_drop_recover`
inferred, `network_loss_message` inferred, `dialog_team_flags_b` inferred, `town_gate_dialog_create`
inferred, `victory_mines_test`, `victory_days_test`, `loss_days_test`), `scenario_condition_test_2`
read and renamed `victory_resources_test`, seven amended (`player_defeated` read whole,
`next_player_turn`, `player_turn_start`, `hero_relocate_spell`, `hero_popup`, `new_day`,
`scenario_condition_met`); `structs.toml`: the player's +0x3D. The epic file: decisions 1 and 6
point to E31 (the AI lane's inbox note of 2026-11-21). **Versions:** none (docs only). Next: T1b.

### Increment 1, round 1: T1b, the design note, the drafts, the cut and the checkpoint (2026-11-27, `adventure/e10-t1b`)

**The cut** (decision 9, the user at T1b's start): **whole**; not chosen: the checkpoint and the
note first, the drafts and the cut in a next session. **Baseline:** `master` 5994188 (#1214, T1a,
merged); docs only. Staged at the start while the PC was up: `Heroes3.exe` (SHA-256 `aac39e8c…`
checked), `maps.tar`, `extracted.tar`; the repo cloned from GitHub. One narrow reading with
`scripts/exe.py`: the readers of the defeated bytes (`grep '0x1f636\]'`, 60 sites), so the note's
§11 names the loops a defeated player leaves (the turn order, the income, the week's tavern
heroes, the Thieves' Guild, the market's recipients); and the check's colour loop around
`player_defeated` (no turn ended there: §11's own-turn defeat is an agent's call, batch row
GAM-1-7).

**The checkpoint** (ADV-Q65, three rounds before the note, one after; decisions 9 to 19): the
survey §13's nine questions. The build teams first (10); the original's moments (11, D-80); A-55,
A-56 accepted as the clients' boxes (12); A-57 accepted (13); no human left ends the game with the
team left named as the winner (14, D-84); a removed player's colour to the computer player, the
user against the recommendation, and the engine's half (`SystemCommand::HandOver`) now (15, D-83;
D-81 moot); give-only gifts (16, D-82); an ally's town built by this lane, `cross-lane`, the user
against the recommendation (17); batch GAM-1 before the last round (18). After the note: the cut,
the drafts and the agent's calls as written (19).

**The design note** `E10-design.md` (§1 to §21): **A** the teams (§1 `PlayerSetup::team`, map
import v30; §2 `AdventureState::allied` at the 22 sites and the 72 E10 marks swept; §3 one
explored layer per team, adventure state hash v31; §4 the shared ownables and marks; §5 the
allies' meeting with give-only gifts; §6 the team's views; §7 an ally's town: the entering, the
trades, `TWN-STUB-21` lifted, the siege of an ally's visitor read at T3c); **B** the end (§8 the
defeat, the days and the result, game state hash v41; §9 the check's three moments; §10 the
eliminations and the seven days; §11 a defeated player's steps and the loops it leaves; §12 the
verdict; §13 after the end; §14 the hand-over); **C** (§15 the events and the clients' boxes;
§16 the wire v86, the env, the server, the clients; §17 replays v28, maps, properties,
benchmarks; §18 versions, ids `GAM-TEM-001` to `-004` and `GAM-END-001` to `-008`, quirks
`ADV-QUIRK-59` to `-61`, stubs); **D** (§19 batch GAM-1 with rows 7 and 8 added; §20 the shared and
`cross-lane` work, the cut T2 to T7 and ten exit criteria; §21 risks).

**The drafts** `docs/lanes/adventure/adr-drafts/0016-e10-increment-1.md` (points 1, 4, 5, 6),
`0017-e10-increment-1.md` (points 1, 2, 3, 6, 8, 9) and `0028-e10-increment-1.md` (point 6, an
ally's town), accepted at the checkpoint for T2. ADR-0015 needs none.

**Docs:** decisions 9 to 19 and the next tasks in the epic; ADV-Q65 in `QUESTIONS-ANSWERED.md`;
T1b's entry to `QUEUE-ARCHIVE.md`, T2 and T3 queued; the inboxes of the town lane (decision 17),
the server lane (the end, the hand-over, v86), the AI lane (the terminal, the seats' `human`
marks), the client lane (E27 M5's facts, the boxes) and the map client lane (`MCL-STUB-4`).
**Verify:** docs only: `check-docs`, `check-lane`. No code, version or replay moved. **Next:** T2.

### Increment 1, round 2: T2, the `shared/` task (2026-11-27, `shared/e10-t2`, `cross-lane`)

**Baseline:** `master` be38c3e (#1216, E09 T58b, merged after T1b). Nothing staged (no folder of
the user's PC shared with the session; not needed). **The ADRs** (the three drafts accepted at
ADV-Q65, decision 19, applied and deleted with their folder): **ADR-0016** points 1 (the teams in
the static part), 4 (what allies share, the meeting, a defeated player's objects), 5 (one
explored layer a team), 6 (the team's views), an alternative, the history; **ADR-0017** points 1
(the setup's team, the defeat, the days, the result, the check's moments, `GameOver`), 2
(`HandOver`, the views), 3 (a defeated player out of the schedule, the count-down), 6 (the gifts,
an ally's dwelling read-only), 8 (the env's terminal), 9 (the versions), a consequence, an
alternative, the history; **ADR-0028** point 6 (an ally's town), the history. One change from the
drafts: E09 T58b took encoding v23, replay format v28 and protocol v86 after them, so point 8's
encoding stays v23 and point 9's next numbers are map import v30, adventure state hash v31, game
state hash v41, replay format v29, protocol v87. The index's status and Read-when cells.
**`docs/03-domain.md`:** team, ally, defeated, the seven days, the game's result, hand-over.
**`docs/06-security.md`:** increment 1's section (the teams fixed; an ally's things validated
against the trusted actor; the hand-over the host's alone; a player's days its own; a defeated
player never acts again; every command refused after the end; the events' audiences).
**Verify:** docs only: `check-docs` ok. Pull request #1218. **Next:** T3a.

### Increment 1, round 3: T3a, the teams' setup, `allied` by state and the fog per team (2026-11-27, `adventure/e10-t3a`, `cross-lane`)

**The cut** (the user at its start: as far as the session gets without the original data, with
sub-agents). **Baseline:** `master` be38c3e (the setup's light gates passing); T2's #1218 open.
Nothing staged (no folder of the user's PC shared; the shipped maps' import is covered by T1a's
census, not re-run).

- **The setup** (GAM-TEM-001, design note §1): `PlayerSetup::team` (h3-game), set by the import
  from `Teams::of_player[colour]`, else the player's index (map import v30; the experiment
  example's too); the adventure's `Seat::team`; the teams checked dense by the adventure's build
  (`SetupError::Team`, through `GameSetupError::Adventure`: *agent's call*, the check where the
  layers are made; the note's §1 amended "as built").
- **The state** (§2): `StaticMap::teams` by player (the entries past the players `NO_TEAM |
  index`, allied with nobody), set by the state's build, out of the content hash, written by the
  state hash after the player count (adventure state hash v31); `StaticMap::allied`, `team`;
  `AdventureState::allied` replaces the free `allied` at its 22 sites (the town lane's
  `town.rs` and `town/view.rs`, `cross-lane`, decision 17; `h3-game`'s garrisons, the computer's
  start and objects); the teleporters' exits leave a hero of the team out (ADV-TEL-003); the
  game's players hold their team (`GameState::team`; game state hash v41, so T4a takes v42).
- **The fog** (GAM-TEM-002, §3): one explored layer a team (`explored` by team; every reveal
  writes its player's team's, the viewers' tests walk `layers()`).
- **Measured at its first build** (a sub-agent, `homm3-bench-regression`, against `master` in a
  worktree): +2.3 to +6.7 % on all 19 reach and random-play workloads (the team table read at
  every tile test, not hoisted). Fixed by `passage::Side` (the mover's player and its team's
  layer, one 16-bit word in the mover tuple: no new argument, TRAPS line 38), set once a search
  (`Search::side`) or move (`check_steps`), read by `explored_by`; the passage's `visit` closure,
  out of line on the branch, became the always-inline `visit_entry`. Final: every workload within
  ±0.5 % of `master` but `reach-sea-xl-144` −2.97 % (the same calls, the sail path cheaper),
  re-baselined with its reason; `fork-boxes`/`fork-stones` +1.98 % against the committed
  baselines (`master` itself +1.75 %).
- **§4's rules re-tested with allies** (a sub-agent): ADV-VIS-006, ADV-BON-009, ADV-OWN-001,
  ADV-DWL-004, ADV-GAR-003, -004, ADV-SHY-003, ADV-MIN-002, ADV-BNK-003, ADV-TEL-003 in the
  adventure's unit tests, and Red playing Blue's dwelling as an ally's on batch E10's map through
  the game; the plans' oracles of ADV-SHY-003 and ADV-TEL-003 test the team. **Found:**
  ADV-VIS-006's knowledge (`Visits::known`: a Shrine's spell, a hut's skill, a find emptied, the
  Pyramid, a Fountain's and a Spring's visit) is still the visitor's alone, while the original's
  tile bits are the team's (survey §6; the Corpse and Lean To the player's own): telling an ally
  the content needs an event of its own, so it moves to **T3b** with the team's views
  (ADV-VIS-006's summary says so).
- **The sweep:** 32 marks naming E10 as the teams' place rewritten as built (17 in code, 15 in the
  catalog, the town lane's three `cross-lane`); the end's left for T4a, the meeting's and an
  ally's dwelling's for T3b, an ally's town's for T3c. `ADV-STUB-20`'s reason gains Town
  Portal's team list. GAM-TEM-001, -002 written; ADV-FOG-002, -003 amended.
- **Not yet (T3b):** a step toward an ally's hero is still a battle (GAM-BAT-004), an ally's
  dwelling's dialog still buys; T3b builds the meeting and the read-only dialog.
- **The goldens** (a sub-agent, `homm3-rerecord-replays`): the 130 adventure replays re-recorded
  from their commands, only `final_hash`, the checkpoints and the three version lines moved (no
  golden plays a map with teams); `h3-server`'s `tests/record.rs` literals (`cross-lane`; the
  import case from `MAP_IMPORT_VERSION`). `h3-sim`, `h3-files`, `h3-cli`, `h3-protocol`,
  `h3-server` tests and clippy pass; the bots tables stay (the part's hash unmoved). The inboxes
  of the town, server and AI lanes told.
- **Verify:** `cargo xtask verify --scope adventure --summary`: every step passes (coverage,
  determinism, bench-check) but `check-lane`, which fails by design for the `cross-lane` paths
  (the town lane's 5, the AI lane's 4, the server lane's 1). **Next:** T3b.

### Increment 1, round 3: T3b1, the allies' meeting with gifts only and an ally's dwelling read-only (2026-11-28, `adventure/e10-t3b1`, `cross-lane`)

Baseline: `master` 58142f1 (#1221; T3a's #1220 merged); CI green on 3f7a585 (T3a's merge). The
setup's baseline was stopped (a shallow clone runs it in full, `TRAPS.md`); CI's verify of
`master` stands for it. Staged 17 originals from the PC at the start (SHA-256 against the PC's
sums of 2026-11-25). **The user's cut** (decision 20, at T3b's start): T3b1 the commands toward
an ally's things (§5, §4's dwelling), T3b2 the projections (§6, the team's knowledge); the ally's
hero's details and army shown to the visitor while the meeting is open.

- **The meeting** (GAM-TEM-003 written; GAM-MET-001, GAM-DEC-003 amended): a step toward a hero
  of the team, an ally's, is met as an own one (`state.rs`' step: `allied` for `==`; a gate's
  pair, `jumps.rs`; on a town's entrance as its visitor, never besieged: `besieges` already
  tested the team); the game's `meet` tells the Scholar's lessons to each hero's owner and, after
  `MeetingOpened`, the ally's hero part by part to the visitor's owner (`MeetingPartSeen`,
  `MeetingPart::of`: the head, the stacks, the skills, the worn artifacts, the backpack's, the
  spells; the events are `Copy`, as the hire's parts). While it is open the visitor's observation
  holds the ally's hero's details and its army (`HeroInfo::details`, the new `HeroInfo::army`;
  `GameState::meeting_ally_of`); the close ends that view.
- **The gifts:** the adventure holds an ally's hero on the map as a bar not the player's, named
  only as a command's target (`Held::Ally`, `held_target`, the cold `ally_held`), so the one owner
  rule (ADV-GAR-003) makes a move or a split onto it a gift into an empty slot (`OnlyEmpty` else;
  the visitor's last stack stays, ADV-ARM-002); a source on it stays `NotYourHero`. The game's
  `check_gift` (cold) refuses first, with `GameCommandError::AllyHero(hero)`, a stack or an
  artifact taken from it, one onto an occupied slot or worn position, its formation, flag,
  assembly, disassembly; an artifact goes into an empty worn position or its backpack (the ally's
  details as the receiver, `change_ally`: told to its owner, then to the visitor's owner). A
  gift's slot is told to the ally's owner too (`tell_ally_stack`). The listing (`legal_management`)
  holds the gifts alone (the army's by the one owner rule, the artifacts filtered to empty
  positions and the backpack), none of the ally's hero's own. *Agent's call:* a split into an
  empty slot is a gift (D-61's rule; the original's split dialog's target test not read).
- **An ally's dwelling** (ADV-DWL-004, ADV-HIR-002, GAM-DEC-008 amended): read at 0x4ABAB4 to
  0x4ABAC4 (`dwelling_offer_hire`: the record's owner +0x57 against `current_player`, another
  player's jumping to the dialog at 0x4ABD06, past the free creatures and their return; the map's
  entry amended): its accepted hire question opens the dialog whatever its levels, nothing free;
  read-only by the dialog's source's owner (`AdventureState::hire_read_only`; no flag stored, so
  no hash moved), every purchase `HireError::ReadOnly` before the creature's test, the game's
  legal answers `Close` alone.
- **The wire** (`h3-protocol`, the server lane's, `cross-lane` by decision 19's §16): protocol
  v89 (E09 T59b1 took v88, merged before this branch): `MeetingPartSeen` with `MeetingPart`, `HeroInfo::army`, `GameReject::AllyHero`,
  `HireReject::ReadOnly`; the fold's `see_met`, `set_stack` onto the ally's army,
  `close_decision` dropping it. **Not on the wire:** the read-only flag (the wire's `Hire`,
  `Decision::Meeting` and `GameObservation` are built by the clients' tests, so no field was added
  to them; a client reads it from the dwelling's owner; the server lane's inbox asked). The
  clients' `h3-map-view` and `h3-view` build against v89.
- **Tests:** the adventure's (`teams.rs`: the ally's bar's gifts and refusals, the split's range,
  the listing; `hiring.rs`: the read-only dialog of a level-5 and a level-1 dwelling; `towns.rs`,
  `teleporters.rs`: an ally's hero met off and on a town's entrance and on a gate's pair), the
  game's (`tests/allies.rs`: the meeting and its parts, the view while open, the gifts and every
  refusal, the listing, Scholar between allies; `hiring.rs`: the read-only dialog), the
  protocol's (the round trip with an ally's hero's army, the fold of the parts, 56 event kinds);
  `h3-map`'s view property knows the new event (its plans have no allies).
- **Measured** (`homm3-bench-regression`; `master` 8f023a7 in `target/wt-master`): the gate's
  workloads all pass; `manage-army-12` (the listing in a meeting) is the one the change reaches.
  `master` 412 489 552 Ir (+1.03 % on the baseline, another change's), the first build +0.96 % on
  it (a `filter` on the receiver's places, re-run for every source place), then +0.58 % (the test
  in the pairs' filter), final 414 174 232 (+0.41 %, +1.44 % on the baseline: the ally's gifts
  kept by a cold `retain` after the listing, `gifts_only`; the rest inlining). No baseline moved.
- **The sweep:** the catalog's GAM-MET-001 ("allied heroes (teams, E10)" not modelled) and
  ADV-DWL-004's T3b mark rewritten; the design note's §4, §5 "as built", §16 to §18 and §20's
  versions (E09 T59a took protocol v87 and replay format v29: T4b takes v89, T6 v30).
  `docs/06-security.md`'s line on the meeting's view waits for T7's `shared/` amendments.
- **Verify:** `cargo xtask verify --scope adventure --summary --with-original-data` and
  `--scope server`: every step passes but `check-lane`, which fails by design for the
  `cross-lane` paths (the server lane's 12). **Next:** T3b2.

### Increment 1, round 3: T3b2, the team's views and the team's knowledge (2026-11-28, `adventure/e10-t3b2`, `cross-lane`)

Baseline: `master` 4f9d1ce (#1229; T3b1's #1227 merged); CI green on 056f4a3 (T3b1's merge, the
same engine code). The setup's baseline died in a VM restart; CI's verify of `master` stands for
it. Staged the originals from the PC at the start (SHA-256 against the PC's sums, all equal).
**The user's cut** (decision 21, against the recommendation of the views now and the knowledge
next): T3b2 whole, a worker sub-agent for each part in turn, one pull request.

- **The team's views** (GAM-TEM-004 written; ADV-FOG-006 amended; GAM-TEM-003's close amended):
  each `PlayerView` gives its player's `team` (a `u8`; a map without teams gives each player its
  own index, `u8::MAX` an absent player's, as `colour`); a viewer sees each hero of an ally (a
  player of its team not itself) that it sees on the map with its army exact by slot
  (`HeroInfo::army`, the popup's level 2, 0x4166BB), in `observe` and in `reveal`'s heroes; the
  details stay the owner's and the open meeting's ally's. Towns, garrisons and a mine's resource
  were at the team's level since T3a (checked, unchanged). **Each army change told to the team:**
  `apply` takes the allied heroes' armies before a command for a recording sink when some player
  has an ally (`h3_game::team`, `AdventureState::has_allies`: the teams' count against the
  players'), and after it tells each ally of a hero's owner each changed slot, a hero new to the
  map all of them (`GameEvent::HeroStackSeen { player, hero, slot, stack }`, one ally an event, as
  `TownStackSeen`; in hero, slot, player order, after the command's other events and before the
  owners' command-end diff, so `MovementChanged` stays last). *Agent's calls:* one event an ally;
  the diff taken only with allies; a gift's slot told twice to the visitor's owner (T3b1's
  `StackChanged`, then this; idempotent, kept); a meeting's close keeps the ally's hero's army
  and drops its details.
- **The team's knowledge** (ADV-VIS-006 amended): read (the 12 callers of
  `tile_mark_visited_by_team` 0x4FBF90 by xrefs; `docs/exe/map.toml` amended): the tile's team
  bits are set by the Fountain of Fortune (0x4A2493), the Pyramid (0x4A42BD, the hero's owner,
  after the question's yes, before the looted test), the Shrines (0x4A56EF), the Tree of Knowledge
  (0x4A6776), the Wagon (0x4A69C6), the Warrior's Tomb (0x4A7D9D), the Witch Hut (0x4A8099), and
  the banks', the Windmill's and the Water Wheel's (already the team's); **the player's own** are
  the Corpse's (record +0xC0), the Lean To's (+0xC4), the Magic Spring's (+0xBC; the catalog's
  "known to the team" corrected: only its kind mark is the team's) and the University's (its visit
  0x4AA4DE sets the kind mark alone, 0x4AA5BC; its hint, `map_hint`'s case 49 at 0x40CB5B, reads
  only that, never the skills). VCMI agrees (an ally's visit counts as visited); no conflict, no
  quirk. Such a visit teaches every player of the visitor's team (`learn` as `mark_bank`), each
  ally learning it anew told the content part by part (`AdventureEventKind::ObjectKnown {
  object_type, anchor, part: KnownPart }`: `Spell`, `Skill`, `Price` entry by entry, `None` for
  free, `Emptied`, `Visited`; the kind stays 24 bytes); a find told after its search, as the visit
  left it. *Agent's calls:* the visitor is not told (it would not make the fold exact, SRV-STUB-4,
  and would move the plans' oracles); the Wagon and the Tomb are told from the Corpse and the Lean
  To by data, `Find::team` (the pack's `team = true` on the base Wagon and Tomb): **adventure
  ruleset hash v27**, the 130 goldens' `adventure_ruleset_hash` lines rehashed (`h3 adventure
  verify` passes on all), not by the object's kind in code. SRV-STUB-4 kept, its reason refined
  (the fold cannot match the map's order of `known`, a known find emptied later is told to nobody).
- **The wire** (`h3-protocol`, the server lane's, `cross-lane`): **protocol v91** (E09 T59b2 took
  v90, merged into this branch): `Player::team`, `HeroInfo::army` for every ally's hero,
  `HeroStackSeen`, `ObjectKnown` with `KnownPart`; the fold makes an ally's hero's army at its
  first slot told and sets the viewer's `known` entry by a part (a price's entry added). 57 event
  kinds. The clients' `h3-map-view` and `h3-view` build against it (the SDL clients do not build
  in the sandbox; neither builds a wire `Player` nor matches the events exhaustively).
- **Tests:** the game's (`tests/allies.rs`: the team in the views with teams and without, an
  ally's hero's army shown and an enemy's not, in a reveal from nothing explored, a split and a
  merge back told to the ally alone with a slot emptied, a hero new to the map told whole, none
  without teams, the gift's exact events; the Tomb's knowledge, its projection and the ally's
  `adventure.known`), the adventure's (`teams.rs`' knowledge: each team object and the own ones,
  an enemy learning nothing, nothing at a second visit or when the ally knew first;
  `visitables.rs`: the Fountain told, the Spring not), the protocol's (the round trips, the two
  folds), `h3-map`'s view property (both events).
- **Measured (the gate failed first):** the workers had judged no workload reached; the scoped
  verify's bench-check failed 16 adventure workloads (+2.07 % to +9.56 %) while `master` on the same
  machine stayed inside (reach-towns-36 +1.23 %). Bisected to one hunk of part 2: `known_by`'s match
  moved into a method `AdventureState::known_of` shrank `observe`'s codegen unit, the units merged
  otherwise and `movement` joined the reach's unit, where `walking_step` (made unit-private) took
  its target tile by its road field alone and the search's tile copy broke into eleven loads
  (`Reach::search` +9.8 %, `walking_step` +9.6 %). Fixed (a tuning sub-agent, seven rounds):
  `known_of` a free function of `observe` (the units as `master`'s) and `Pricing::road` testing the
  target's road first (the same result; `walking_step` then costs the same in either layout): all
  42 workloads inside, none re-baselined (reach-towns-36 +1.23 %, as `master`). The trap in
  `TRAPS.md` (the codegen unit's).
- **Left:** a battle's losses on an ally's hero are told by the same diff, with no test of their
  own; a hero coming into sight is not added by the fold for other viewers (SRV-STUB-3), so an
  ally's hero leaving a town's garrison gets its army once its entry is sent again.

### Increment 1, round 3: T3c1, the siege of an ally's visitor (2026-11-30, `adventure/e10-t3c1`, `cross-lane`)

Baseline: `master` 0bb6cad (#1233); CI green on cb10b51 (the same engine code; `master`'s
weekly advisories job red on RUSTSEC-2026-0620, the `shared/` #1234's). The setup's baseline died
in a VM restart; CI's verify stands for it. Staged the originals from the PC at the start (57
of 57 equal to the PC's SHA-256 sums of 2026-11-25). **The user's cut** (decision 22, as
recommended): T3c1 now, T3c2 next; the town lane's inbox told at the start (with the reading's
side note on an own town's placed enemy visitor, TWN-VIS-002, theirs).

- **The reading** (survey `E10-teams.md` §6.1; `docs/exe/map.toml`: `battle_side_setup`'s
  arguments, the site `town_visit_siege_owner` 0x4AB319): `visit_hero` 0x4A2800 sends the step
  onto an enemy's ally on a town's gate to `town_visit`, whose siege merges the garrison into the
  visitor's army whoever owns it (0x4AB2CD) and passes the **town's owner** as
  `adventure_battle`'s defending owner (0x4AB319); `battle_side_setup` 0x4639F0 stores it as side
  1's player (+0x54AC; side 0's the attacking hero's +0x22), `adventure_battle` tests it for a
  human (0x4AD500). The hero's level-up (`hero_level_up` 0x4DA720, its +0x22) and its loss
  (`hero_leave_game`) stay its owner's. VCMI merges too but keeps the hero's owner's side (batch
  GAM-1's row 8 decides; its prediction written, design note §19).
- **Built** (TWN-SIE-001, -002 amended; design note §7 "as read and built"): `h3_game`'s
  `town::defending_side` gives a siege a hero of the town owner's team defends the town owner as
  its side's player (`start_battle`: the seat, funds, human flag, colour), and `end_battle` sends
  the heroes' part and the levels to each hero's own owner (`GameState::hero_owner`, taken before
  the losers leave), the seats keeping the battle and the surrender's payment. *Agent's call:* a
  visitor of another team than the town owner's (a map's placement, TWN-SET-010) defends on its
  own side (the original's town owner would play against itself when it attacks). No hash, no
  wire change (the battle's owners were already the sides').
- **Tests** (`town/tests/siege/ally.rs`, the town lane's, and `learn.rs`): the merge's slots to
  the hero's owner and the garrison's to the town's; the battle's setup with the town owner's
  funds, computer flag and colour; its start seen by the town's owner, not the hero's, who
  commands none of it; a defender's win: the hero keeps the merged creatures, its experience told
  to its owner, its levels its owner's, its losses told to its owner's ally (`HeroStackSeen`, T3b2's
  open point); an attacker's win: the hero removed, told to its owner, the town captured; a
  placed visitor of another team on its own side; an ally entering a town learns its guild's
  spells at the visit's end, no capture.

## T3c2 — an ally's town at a visit: the screen and the trades (2026-11-30)

Branch `adventure/e10-t3c2` (`cross-lane`: the town lane's modules, decision 17; its inbox told).
Baseline: `master` c9a3786 (CI green on c3b3fae, T3c1's merge, the same engine code); the setup's
full baseline stopped to free the CPUs, CI's verify the baseline. Staged the originals from the PC
at the start (58 of 58 equal to the sums of 2026-11-25). **The user** (decisions 23, 24): T3c2 whole,
a worker sub-agent per part in turn, the town's boat read and built in the last part; an ally's
visitor at an own town serves nothing. No new code reading: survey `E09-trades.md` §2.1, §2.2, §4.2,
§5.4, §6.5, §7.7 had read every path (the Marketplace's click tests the owner, 0x5D388A; the
merchants', the guild's, the Blacksmith's, the University's, the Transformer's and the Shipyard's
none).

- **The access** (`h3_game`'s `town::access`, `Access::{Own, Visit(hero)}`, `ally_visitor`):
  another player's town is an ally's visit when its owner is the actor's ally and its visitor the
  actor's hero; else `NotOwner`. Building, hiring, recruiting, the rows, the garrison, the guild's
  spell book and the tavern stay the owner's.
- **The window** (TWN-MKT-001, -002 amended): at an ally's visit only where the Artifact Merchants
  or the Freelancer's Guild stand (a Marketplace alone `NoMarket`), its hero the visitor, at the
  actor's count (at least 1) and treasury; the adventure's window tests no owner (unchanged).
- **The services** (TWN-UNI-001, TWN-TRF-001, TWN-SMT-001, TWN-SHY-001 amended): the visitor the
  student and the buyer, its army alone transformed (the ally's garrison `NotOwner`, the ally's
  garrison hero `NotTownHero`: *agent's call*, the original's upper-bar selection not read, §12);
  the boat on the ally's spot, the actor's, paid by it. Decision 24 was already the code's at an
  own town (`NotTownHero`, `NoVisitor`), now tested.
- **The screen** (TWN-VEW-004 amended; `TWN-STUB-11` had no registry entry): `Seer::view` gives
  the town's buildings whole to an ally's visiting player; `town::Visits` around `apply` (only with
  a recording sink and allies) tells a visit's start and end after the command; the changes during
  it by `Told` as before. *Agent's call:* a view the command already told may be told again
  unchanged at the visit's start or end.
- **The listing:** an ally's visit's commands after the actor's own towns', in the own town's order.
- **`TWN-STUB-21` lifted** (registry entry deleted). No hash, wire, replay or version moved.
- **Tests:** `town/tests/{market,smith,university,transform,boat}/ally.rs` (each service at an
  ally's visit and charged to the actor, refused and unlisted without its visitor or at an enemy's
  town, an own town's ally visitor never served, the ally's garrison and garrison hero refused);
  the view's start, end and a build during the visit.
- **Left for T7's `shared/` amendments:** `docs/06-security.md` lines 139, 189, 339 to 340 still
  say an ally's town waits for E10.


### Increment 1, round 4: T4, the end (2026-12-01, `adventure/e10-t4`, `cross-lane`)

Decision 25 (the user, at T4's start, against the recommendation of three parts): T4 whole, built
by sub-agents in parallel. A foundation first (`end.rs`'s `Defeat`, `DefeatReason`, `EndReason`,
`GameResult`; `PlayerState::defeated`, `days_without_town`, `GameState::result`; game state hash
v43; the events `LastTownLost`, `DaysLeft`, `PlayerDefeated`, `GameOver`, the adventure event
`ObjectFreed`; the errors `Defeated`, `GameOver`; `PlayerView::{human, defeated}`,
`GameObservation::{days_without_town, result}`), then three workers in worktrees (A: the check,
elimination, the turns, the verdict and the end; B: a defeated player's steps and loops; C: the
wire), then two more after the user's decisions 26 and 27 (D: the switch through the replay format,
the CLI, the env and the session, the replays re-recorded; E: `h3-map`'s tests). No new code
reading: survey `E10-teams.md` §2 to §4 had read every path.

- **The check** (GAM-END-006; `state/end.rs`'s `check_end`): survey §2's table in id order (a town
  clears the days; no hero and no town defeats, `NoHeroNoTown`; heroes without a town set 7 and
  `LastTownLost`; 0 defeats, `DaysOut`; 1 to 7 nothing), then the verdict. After every accepted
  command and system command but the `EndTurn`s, whatever the sink, after the rests and the
  command-end tells (`GameOver` the command's last event); at each turn's end after `TurnEnded`,
  before the count-down; at a human's turn start after `TurnStarted`, before the timed events, never
  at the game's first turn (A-57, `ADV-QUIRK-61`). `DaysLeft` at each turn start with days
  counting, after the events. *Agent's calls:* no check while a battle is open (the engine's battle
  spans commands where the original's is one action); the 7 a constant (`DAYS_WITHOUT_TOWN`);
  `events_today` empty for a defeated player and after the end.
- **A defeat** (GAM-END-003): the defeat set, `PlayerDefeated` told, its own open decisions and
  held rests dropped (*agent's call*: a level-up it won in an enemy's turn would hold the game), its
  steps (`defeat::steps`: `AdventureState::free_owned` frees its Shipyards, mines and Lighthouses,
  dwellings and garrisons in that order, each told as `ObjectFreed` to those that see it and the old
  owner, a freed garrison's view told as after a capture; its heroes from the last of its list by
  `remove_hero` and E09's `leave(.., Leave::Gone)`; its tavern offers freed, `TavernOffered` with
  none per emptied slot), its turn ended at once when running; when nobody of the group acts the
  turn passes on in the same command (`pass_turn`, its movement changes told as an `EndTurn`'s). It
  leaves the turn order, the day's income, the week's tavern fill, the Thieves' Guild's rows
  (`ThievesGuildView::of`, the players shown) and the market's recipients (`MarketError::Recipient`);
  a system command for it is `Defeated`.
- **The verdict and the end** (GAM-END-004, -005, -007): one team left with a human, a conquest;
  no human left, the end, the winner the one team if one; nobody left, no winner. A game built with
  no human (`human_at_build`, hashed; the hand-over's cleared flags do not count) plays to one team.
  Decision 27 (the user, against worker A's call): a game built with one team ends at its first
  check. The end sets the result, stops every turn without `TurnEnded`, drops every decision and
  rest, tells `GameOver`; then `apply` refuses everything first (`GameOver`), `legal_commands` is
  empty, `waiting_for` none, no turn, day or count-down advances.
- **The fixtures' switch** (decision 26, the user at the integration): 44 of the 130 golden replays
  ended early on the E08 fixture maps (players without a town, some with nothing), and the 28-day
  benchmarks and 11 `h3-map` tests with them. `GameState::endless` (hashed): every check runs and
  keeps the days, nobody is defeated, no verdict. The adventure replay format v32 records it
  (`Replay::endless`, `new_game`; the `[replay]` key `endless = true`); `h3 adventure run` and
  `bench --endless`; the env builds its games endless until T6 gives it the terminal (the AI lane's
  `env.rs`); `GameSession::start_endless`, `reopen_endless` for the tests that host the fixtures'
  games (never the server). `h3-map`'s plans make a game endless when a player holds no town
  (`endless_without_towns`); their oracles skip a command whose check defeated a player or ended the
  game.
- **The wire** (protocol v92; `h3-protocol`, the server lane's): the events, the rejections
  `GameReject::{Defeated, GameOver}`, the types, the fields, `ThievesGuild::of`; the fold keeps the
  days (7 at `LastTownLost`, 6 when it comes after the viewer's own `TurnEnded` in its group's turn,
  lowered at the viewer's `TurnEnded`, cleared by its capture), the defeats, the result. A gap: in a
  simultaneous group, a town lost after the viewer ended its turn shows 6 where the engine has 7
  until the next `DaysLeft` (a count-down event would close it).
- **Replays and reports:** the 130 re-recorded from their commands, 44 with `--endless` (every
  random-play replay on the E08 maps and `bonuses-spring-s1`, `bonuses-stables-s1`,
  `dwellings-camp-s1`, `economy-windmill-s1`), only the format, version, checkpoint and final hash
  lines moved; the bot reports unchanged; `h3-server`'s two record hashes updated.
- **Benchmarks:** the env's games endless, so no workload's arguments changed;
  `random-play-duel-36` measured +0.04 % on `master` in the same sandbox (1 295 873 250 against
  1 295 323 452 Ir): the check after every command costs next to nothing. Five workloads
  re-baselined, each measured against `master` 0b3d01d in the same sandbox (`master` itself +1.31 %
  to +1.98 % over their old baselines, the allocator): `day-start-guild-36` +1.06 % and
  `day-start-towns-36` +0.80 % (the check at the turns' ends and human starts: `holds_town`,
  `check_end`), `fork-boxes-xl-144` +0.72 %, `fork-rewards-36` +0.67 %, `fork-stones-xl-144`
  +0.72 % (`AdventureEnv::fork` alone, 19 Ir a fork: the new fields). Tried and dropped: the
  holders in one pass over the towns and heroes (bit sets) cost more than the per-player scans,
  which stop at the first town or hero (+20 700 against +12 000 Ir on `day-start-towns-36`).
- **The original data's census** (`h3-map`'s `original_data`): its games played to day 29 (the
  stock, growth, taverns, town events) are endless: four shipped maps' games ended before day 29
  and the stock's draws fell from 320 to 316.
- **ADV-OWN-004 written** (the id E08's survey and ADR-0016 reserved for a defeated player's
  ownables; the catalog never held it).
- **Found, not T4's:** the hygiene property met a seed (`cc 698a15ef…`) where a seen town's Mage
  Guild differs between the two compared games; `master` fails it the same way (the town lane's
  inbox).
- **Other lanes' files (`cross-lane`):** the town lane's `tavern.rs`, `pool.rs`, `thieves.rs` and its
  ally tests' builder (`learn::game`, one-team games endless); the AI lane's `env.rs`, `h3-sim` tests
  and `computer/plan/tests.rs` (one test's game endless); the server lane's `h3-protocol` and
  `h3-server`; the client lane's `h3-battle-client` `save.rs` (`Replay::new_game`, one line) and
  `h3-view`'s record test; the map-client lane's `h3-map-view` engine test (`start_endless`). Each
  lane's inbox told.
- **Tests:** `h3-game` `tests/end.rs` (11: the table, the seven turns, the moments, the turn order,
  the verdicts, after the end, the switch), `tests/defeat.rs` (7), `h3-adventure`
  `state/tests/freed.rs` (4), the protocol's mappings and fold, the CLI's flag and key.
- **Left:** the hand-over, the env's terminal and the end's replays on the shipped maps (T6); batch
  GAM-1 (T5); `docs/06-security.md`'s lines (T7).

### Increment 1, round 5: T5, batch GAM-1 (2026-12-01, `adventure/e10-t5`, `cross-lane`)

Decisions 28 (the user, at T5's start: T5 and T6 in two streams by sub-agents), 29 (`h3-experiment`
may change, `cross-lane`; in the event no field was needed) and 30 (at the scoring: row 7, below).
The originals staged from the PC at the start (58 files, equal to the sums of 2026-11-25); the PC
was not needed after that: the harness runs under Wine in the cloud sandbox.

- **T5a** (a worker): the eight rows of design note §19 and survey §10 in five maps written by
  `h3-experiment` as it stands (36×36 grass, hot seat, Easy, Red and Blue human, Tan the computer):
  1a GAM-1-1 (a rock wall keeps Tan's town apart; End Turn alone to Blue's day 8); 1b GAM-1-2 and
  GAM-1-3 (Red's 10 Archangels against Tan's only hero; Tan's sawmill, Lighthouse, Guardhouse,
  garrison and Shipyard; the hero then offered in Blue's tavern, the pool narrowed as in TWN-4b);
  1c GAM-1-4 and GAM-1-5 (Red and Blue allied, Red without a town); 1d GAM-1-7 then GAM-1-6 (no
  teams, neither human with a town, each losing its only hero to Tan's 20 Archangels); 1e GAM-1-8
  (Blue's hero on Red's garrisoned town, Tan's a day away: the computer besieged it on its day-1
  turn in both runs, so Tan stayed the computer). Specs, recipes, results templates.
- **The harness** (`clients/capture/`, the common path): `player:<colour>` (heroes, towns, the
  days without a town, out of the game, human), `current`, `game:ended`, an offer's pool state; an
  End Turn step records the boxes before the next human's turn and plays a battle the computer
  opens against a human side, and stops at a date change (one human left); `only_if = { current }`;
  a walk that ends the game stops on the won or lost screen; ArrayTxt 128, 129 by name; Town
  Portal's town list read; `popup_dump`. The game's disk check (free bytes modulo 4 GiB) beside a
  parallel build: a second instance on a 1.5 GiB tmpfs instead of a ballast (the README's trap).
  Setup about 14.5 minutes; a part's run 49 to 95 s.
- **T5b** (the runner): run 2 of every part; `h3adv.py compare` against run 1: every reading the
  same, the differences the draws (the week's name, the tavern's offers, the guild's spells, the
  computer's walk, a random artifact of Tan's hero); the ally's popup's count read from the dump
  (3, a number) in both. The outcome: survey `E10-teams.md` §10.1.
- **Verdicts:** rows 1 to 6 and 8 as read. Row 3's detail: a defeated player's offer slots are not
  cleared by the original (the heroes freed in the pool); the engine empties them, told to the
  defeated player alone: no difference in play, no change. Row 8's incidentals: GENRLTXT 48 (a town
  under attack) before the siege; Blue, without a town, eliminated by its hero's loss. **Row 7
  against the engine (A-58):** the defeated human's map stays until its End Turn; decision 30 (the
  user, as recommended): the engine as built (decision 19), the clients' rule `ADV-QUIRK-62`.
- **For T6:** the rows' rules marked `verified` with the results as sources (GAM-TEM-001 to -004,
  GAM-END-001 to -006, ADV-OWN-004); the town lane's TWN-SIE-001, -002 and TWN-VEW-004 by its
  inbox. The engine's replay of the shipped maps checks GAM-1-1's timeline (Red's days 6 to 1, its
  defeat at its seventh End Turn).
- **Other lanes' inboxes:** town (the hygiene seed `cc ce1cd3b1…` of `master`'s red coverage; the
  rows' sources for its rules; Town Portal listing an ally's town), map-client and client
  (`ADV-QUIRK-62`; GENRLTXT 48 before a computer's siege).
- **Index row:** `docs/experiments/README.md`'s batch table (the battle lane's file, `cross-lane`).

### Increment 1, round 6: T6, the hand-over, the env's terminal and the end's replays (2026-12-01, `adventure/e10-t6`, `cross-lane`)

Decision 28 (the user, at T5's start): built in parallel with T5 by sub-agents, T6a then T6b in
the main clone; batch GAM-1's outcome (T5, survey `E10-teams.md` §10.1) folded in by T6b.

- **T6a, the hand-over** (GAM-END-008; design note §14): `SystemCommand::HandOver { player }`, the
  host's alone: the player's `human` cleared, `PlayerHandedOver` told to every player, then the
  check (the last human handed over ends the game, `NoHumanLeft`). Refused, changing nothing:
  `GameOver`, `Defeated`, `UnknownPlayer`, `NotHuman` (new). A battle started after it reads the
  cleared flag (GAM-BAT-010's human side; tested). No hashed state added. The wire (`h3-protocol`):
  the system command, the event (folded into `Player::human`), the rejection; **protocol v94**
  (written as v93; the battle lane's BAT-Q65 (b) took v93 on `master` first, renumbered at the
  merge). The replay word `system for <p> hand-over`, **adventure replay format v33**; the 138
  goldens' format lines alone moved, and `towns-handover-s1` (e09-towns-36: Red handed over in
  Blue's turn, its next turn ended by the host, then Blue, the last human: the end, no winner).
  The worker's session ended in its verify (the server's restart); its commits were whole, and
  its verify had passed every step but the cross-lane check-lane before the original-data step.
- **T6b, the env's terminal** (§16; the AI lane's `h3-sim`): `AdventureEnv::new` plays by the
  rules; `StepResult::result` (the terminal step) and `defeated` (the step's new defeats);
  `truncated` the day limit alone; a defeated or ended seat never `to_move`; `endless()` keeps the
  fixture maps' long games (decision 26), resets and forks keep it through the state's flag;
  `RecordOptions::endless`, the bench's `--endless` (41 workloads). Action encoding v26 and the
  observation unchanged. First measured `fork-dwellings-xl-144` +2.06 % (two new env fields);
  without them it and `fork-bonuses-xl-144` equal `master`'s counts, `random-play-duel-36`
  +0.015 %, `legal-towns-36` +0.14 %; no re-baseline.
- **The end's replays** (§17): the three shipped maps that start Red without a town
  (`fixtures/replays/adventure/original/`: Adventures of Jared Haret, Knee Deep in the Dead,
  Pirates!; End Turns alone at Easy, the maps' own players) name the maps by path and content hash
  and run only with the original data staged (never in CI). Each plays batch GAM-1's row 1:
  `LastTownLost` at Red's first End Turn and none at the first turn's start, `DaysLeft` 6 to 1 on
  days 2 to 7, days 0 after Red's seventh End Turn. Two differences from the hot seat, both the
  survey's §2 reading: Red is defeated at the next colour's End Turn (a computer's turn start runs
  no check, where GAM-1-1's Blue was human), and Red being the only human the game then ends
  `NoHumanLeft` (the winner Knee Deep's Blue; none on the other two). A new fixture map
  `fixtures/maps/e10-teams-36.h3m` (written by `h3_map::writer`) and `teams-conquest-s1`: the
  allies' meeting with a gift, the shared fog, Tan out after seven turns, the team's conquest on
  day 8.
- **Properties:** the check's idempotence (a property in `h3-game`); hand-overs in `h3-map`'s
  random play with their refusals (`PlayerHandedOver` in the oracles); every command listed before
  the end refused after it; a defeated player owning nothing and in no loop, and the allies'
  tiles, in the random play. The rest already held (T3a, T4's tests).
- **Benchmark:** `random-play-end-duel-36` (ten duel games played to their end) baselined at
  545 669 949 Ir.
- **Batch GAM-1's rules `verified`** (observation sources with each part's stamp): GAM-TEM-001
  to -004, GAM-END-001 to -006, ADV-OWN-004 (survey §10.1's last column).
- **Found, for T7:** after an End Turn whose turn start's check ends the game, the movement
  changes still follow `GameOver` (`apply` promises it last only for the other commands;
  `TRAPS.md`).
- **Verify** `--scope adventure`: every step passes but the cross-lane check-lane
  (`--cross-lane` ok); coverage 2 825 s, determinism 651 s, bench-check 914 s after the fix.
  Original data: `h3-map`'s and `h3-pack-adventure`'s `original_data` examples (160 of 160 maps),
  `h3-cli`'s `adventure_replays` with the shipped maps.
- **`master` merged twice** (E18's closure, BAT-Q65 (b), the battle lane's D-5 re-recordings,
  E27's `h3-client`, E24 M5 T7a, E31 T3): the inboxes and `adventure_replays.rs`'s notes joined;
  the re-recorded replays keep their checkpoints with format 33.
- **Other lanes' files (`cross-lane`):** `h3-sim` (the AI lane's), `h3-protocol` and `h3-server`
  (the server lane's: golden counts 140, the error count, their random play and measure endless),
  the client lane's tests. Inboxes: AI (the terminal and its API), server (the hand-over's policy
  is theirs; v94), client.

### Increment 1, round 7: T7, the audit; increment 1 closed (2026-12-01, `adventure/e10-t7`, `shared/e10-t7`, `cross-lane`)

One session, the user present at the start. Starting point: `master` 5e33c75 (T6's #1296
merged). The user's computer was connected: 57 originals staged (the LODs, the executables, the
five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar`, `extracted.tar`, the 40
non-campaign MP3s; SHA-256 checked against the PC's), then the PC went away. **At its start**
(the user): T7 whole, the audit and the `shared/` task in one session (decision 32); `GameOver`
moved last (decision 31). The rules' tests were listed by a script over the `covers:` markers.

**Decision 31 built** (`h3-game`): `end` sets the result and stops the turns but tells nothing;
`apply` tells `GameOver { result }` once, after its tells, when the command ended the game (the
state was not over before it), so it is the last event of every such command, an `EndTurn` whose
turn start's check ended the game too (until now the new turn's `MovementChanged`… followed it).
No state or hash moved, no replay changed (they hash the state); the wire's order moved only in
that case (no protocol version: no type changed). `h3-map`'s random play to the end checks
`GameOver` last for every command (its exception and `tell` gone); `h3-game`'s tests' `check`
tells the end as `apply` does. GAM-END-007's summary, the TRAPS line.

**The audit of increment 1's exit criteria** (design note §20), on the branch's code:

1. **The teams from the map.** `h3-map`'s `original_data` now checks the census (E10 T7): all 160
   shipped maps import whole, **51 with teams and 109 each colour its own** (survey §1), each
   player of the import's setup on the map's team for its colour (else its index), the built
   game's teams those and two players allied exactly within a team (`built_teams`); `h3-map`'s
   `a_maps_teams_carry_over_else_each_colour_is_its_own`, `h3-adventure`'s
   `the_seats_teams_must_be_dense`, `players_of_one_team_are_allies`, `h3-game`'s
   `the_players_teams_come_from_the_setup`; no command changes a team (no diplomacy: GAM-TEM-001's
   scope; the protocol has no such command). `allied` at the 22 sites (T3a) and §4's rules re-tested
   with allies (T3a's list), Red playing Blue's dwelling on batch E10's map. **Holds.**
2. **The fog per team.** `a_team_shares_one_explored_layer`; the random plays' oracles (`h3-game`'s
   `random_turns_and_hand_overs_keep_the_ends_invariants`, `h3-map`'s
   `random_play_to_the_end_keeps_the_ends_invariants`: the members of a team see the same tiles);
   `teams-conquest-s1`'s shared fog; GAM-1-4 (Blue's explored tiles grown by Red's walk). **Holds.**
3. **An ally's things.** The meeting with gifts only (`allies.rs`: `a_step_toward_an_ally_s_hero_
   opens_the_visitor_s_meeting_with_that_hero_shown`, `onto_an_ally_s_hero_in_a_meeting_only_gifts_
   pass_each_told_to_its_owner`, `a_meeting_with_an_ally_s_hero_lists_the_gifts_alone`; `h3-
   adventure`'s `a_command_s_target_may_be_an_ally_s_hero_onto_its_empty_slots_alone`), the
   ownables unflagged and the garrison passed (`an_ally_s_mine_or_lighthouse_is_not_flagged_…`,
   `an_ally_s_garrison_is_crossed_exchanged_unflagged_and_only_takes_stacks`, `an_ally_s_shipyard_
   offers_its_boat_unflagged_…`), the dwelling read-only (`an_ally_s_dwelling_opens_its_dialog_read_
   only_whatever_its_levels`), the views (`a_player_sees_the_teams_and_each_ally_s_hero_s_army_exact_
   never_an_enemy_s`, `each_slot_a_command_changes_in_a_hero_s_army_is_told_to_its_owner_s_ally_
   alone`, `what_a_visit_teaches_its_team_is_told_to_the_visitor_s_ally_and_shown_to_it`), an
   ally's town entered (`a_town_of_the_heros_team_is_entered_and_ends_the_walk`), taught
   (`an_ally_entering_a_town_learns_…`), traded at (`market/`, `university/`, `smith/`,
   `transform/`, `boat/ally.rs`), its visitor besieged on the owner's side (`siege/ally.rs`);
   GAM-1-4, GAM-1-8. **Gap closed:** no test said an ally's visitor neither builds nor recruits
   there (TD-11's "the owner's alone" was tested against an enemy's town only): `market/ally.rs`'s
   `an_ally_s_visitor_neither_builds_nor_recruits_at_the_ally_s_town` (`NotOwner`, nothing
   changed; the town lane's file, `cross-lane` under decision 17). **Holds.**
4. **The defeat by the standard loss and the seven days.** `tests/end.rs`' `the_check_sets_counts_
   and_clears_the_days_and_defeats_a_player_with_nothing`, `a_player_without_a_town_is_defeated_
   after_seven_of_its_own_turns`, `a_town_lost_sets_the_days_at_the_captures_check_and_one_taken_
   clears_them`; the three shipped maps without a starting town replayed (`the_shipped_maps_
   replays_end_with_reds_seven_days`: `DaysLeft` 6 to 1 on days 2 to 7, Red out at the next
   colour's End Turn); GAM-1-1, GAM-1-2. **Holds.**
5. **A defeated player.** `tests/defeat.rs`' seven (the ownables neutral with their guards and
   armies, the heroes into the pool from the last, the tavern offers, the income, the tavern fill,
   the Thieves' Guild, the market's recipients), `h3-adventure`'s `freed.rs` (four;
   ADV-OWN-004), `the_turn_order_passes_over_a_defeated_player`, the random plays' "owns nothing,
   in no loop"; the env's `a_defeated_seat_is_never_to_move`; GAM-1-3. **Holds.**
6. **The verdict at the original's moments.** `the_verdict_ends_by_conquest_or_for_want_of_a_
   human`, `a_computers_turn_start_checks_nothing_and_its_end_turn_ends_the_last_humans_game`,
   `the_games_first_turn_start_runs_no_check` (A-57), `a_turn_start_check_that_ends_the_game_
   starts_nobody_after_it`, `an_acting_player_defeated_by_its_commands_check_loses_its_decision_
   and_its_turn`; `teams-conquest-s1`; GAM-1-5, GAM-1-6. The design note's §21 risk (a days'
   defeat at the next player's first command): on the shipped maps' replays the defeat lands at
   the next colour's End Turn, the same turn and days as the original's (GAM-1-1's at Blue's
   human turn start); only the events' order could differ, and no replay shows it. **Holds.**
7. **After the end.** `after_the_end_every_command_is_refused_and_nothing_is_legal`; both random
   plays (every command listed before the end, every player's End Turn and a hand-over refused
   `GameOver`, the state unchanged); `towns-handover-s1`'s last command. **Holds.**
8. **The hand-over.** `handover.rs`' three (`the_host_hands_a_human_over_and_the_last_ends_the_
   game`, `the_hand_over_keeps_the_turn_the_decisions_and_the_pieces`, `a_defeated_player_is_not_
   handed_over`; a player's hand-over `SystemOnly`), `battles.rs`' `a_battle_after_a_hand_over_
   takes_the_colour_for_a_computers`; `towns-handover-s1`. **Holds.**
9. **The views, the wire, the env, the replays.** The projections (`observe.rs`: the days its
   owner's, the defeats, the hand-overs and the end public) checked by `h3-protocol`'s
   `the_fold_against_observe_over_the_golden_replays` (the end's replays among them) and
   `the_fold_keeps_the_days_the_defeats_and_the_result`, the events' and rejections' mappings
   (`game_event.rs`, `game_command.rs`); `freed.rs`' `a_freed_object_is_told_to_the_players_that_
   see_it_and_its_old_owner`; the env's `the_episode_ends_with_the_game_and_reports_the_defeat`,
   `the_day_limit_truncates_before_the_end`, `an_endless_env_plays_on`; protocol v94, replay
   format v33 (§16, §17 as built). **Holds.**
10. **Ids, sources, tests; the gates; batch GAM-1.** GAM-TEM-001 to -004, GAM-END-001 to -008 and
    ADV-OWN-004 each with sources (the reading, batch GAM-1's observations, the design) and tests
    (3 to 23 `covers:` each); ADV-QUIRK-59 to -62 in the ledger; `check-rules` passes. Batch
    GAM-1 run twice and scored (T5): every row as read but GAM-1-7 (A-58, decision 30); its rows'
    rules `verified` (T6); GAM-END-007 and -008 `implemented` (no row reads them). The gates:
    T6's scoped verify passed every step (coverage, determinism with the new and rehashed
    replays, bench-check); this task's below. **Holds.**

**Increment 1 closed:** its scope (the sketch's item 1), decisions 8 to 32 and the task list moved
to `E10-archive.md`; the design note stays in `E10-design.md` (§15 to §18 as built).

**The `shared/` task** (`shared/e10-t7`, `cross-lane`): ADR-0016 points 1, 4 and 6, ADR-0017
points 1, 2, 6, 8 and 9, ADR-0028 point 6 as built; `docs/06-security.md`'s town view, an ally's
visit, the trades' owner and the increment's section as built; the README's E10 row (1 of 3) and
`docs/BACKLOG.md`'s status.

**The queue:** T7 left it; **T8a** (increment 2's survey: the special victory and loss conditions
and the score, its cut at its start) and **T8b** (the design note, the drafts, the cut; the
checkpoint) queued.

**Verify** `--scope adventure --with-original-data` on the branch (`master` c18884f merged, docs
only): every step passes but the cross-lane check-lane (`--cross-lane` ok: the town lane's
`market/ally.rs`): coverage 2 220 s, determinism 610 s (the replays unchanged), bench-check
915 s, original-data 59 s (`h3-map`'s census: 160 of 160 maps imported, 51 with teams and 109
without). `shared/e10-t7` (#1301): `check-docs` and `check-lane --cross-lane` ok, CI green.
**`master`'s CI red since #1296** (T6; its PR merged before its CI's coverage finished):
`h3-protocol`'s fold never met a `PlayerHandedOver` for a player out of the view
(`wire/game/fold.rs:529`, the scoped verify does not cover the server lane's crates). Fixed here:
`game_fold.rs`' `the_fold_keeps_a_hand_over`. **CI's first run on the PR** met a case of T6's
random play to the end (`cc 9c0fe9a8…`): a hand-over of a stranger while another player's
level-up held the game is refused `WaitingForLevelUp` first, as GAM-END-008 orders it, where the
oracle expected `UnknownPlayer`; the oracle now follows the rule's order, the seed kept in
`proptest-regressions/tests/end.txt`. **Other lanes' files:** the town lane's test file,
the server lane's test (their inboxes told).


## Increment 2

### Increment 2, round 1: T8a, the conditions and the score survey (2026-12-02, `adventure/e10-t8a`)

**The cut** (decision 33, the user at T8a's start after the reading was measured: about 5.4 KB of
unread code in ten functions, the census, VCMI and the wiki): **whole**; not chosen: two parts,
the original first and our side next (recommended), two parts with the score first.
**Baseline:** `master` 4286094 (E27 M5 T1a's #1303; T7's #1301 and #1306 merged); the setup's
full verify ran in the background (no run had verified that code). The user's computer was
connected at the start: staged `Heroes3.exe`, both bitmap LODs, `maps.tar`, `extracted.tar` and
`Objects.txt` (SHA-256 equal to the PC's). Survey `docs/rules/surveys/E10-conditions.md` §0 to
§11:

- **The reading** (§1): `map_conditions_read` 0x4C3200 (the record, its fields from game
  +0x1F89C), the rest of `victory_standard_set` 0x4BF780 (the start's drops: goal 5's hero with
  its team-for-colour mix-up A-59, goal 7's monster, goal 6's town owned by a human's team, the
  two losses dropped with two or more human teams), the tests of goals 0, 1, 3, 5 (a new function,
  `victory_hero_defeat_test` 0x5F2100), 6, 7, 8, 10, 11 and of the town's and hero's losses: who
  meets each and which test the computers-too flag (0, 1, 2, 6, 8, 9, 10 only); two sites in
  `map_header_read` (the campaigns' codes 11 and 12, the teams' default). `map.toml` and
  `structs.toml` updated; three inferred names renamed (`victory_upgrade_test`,
  `victory_dwellings_test`, `loss_hero_test`), three cited elsewhere kept with "named before its
  reading".
- **The census** (§2, a throwaway example over `h3_map::read`, not committed): 52 special goals and
  19 special losses; towns named by their entrance, heroes by their standing tile, monsters by
  their anchor; Thousand Islands' goal hero is a random one; Island of Fire plays alone with a goal
  without the standard victory (increment 1's one-team conquest must give way there).
- **The score** (§3): the factor's product exact in the x87; on Hard a base that is a multiple of
  10 scores one nearer zero than 13·base/10 (A-63); the Grail's bonus for the human who dug it up
  (D-88, the wiki says built).
- **Sources** (§6): VCMI 1.7.5's triggered events and the wiki's pages; D-85 to D-90, A-59 to
  A-63. **Dependencies** (§7): the Grail goal and bonus wait for E09's increment 8 (no Grail on the
  map); `EndReason` and `GameResult` are on the wire.
- **For T8b:** batch GAM-2's ten rows (§8; the writer and `h3-experiment` need the conditions),
  the interfaces' sketch (§9), rule groups `GAM-VIC`, `GAM-LOS`, `GAM-SCO` (§10), eight questions
  (§11).

### Increment 2, round 1: T8b, the checkpoint, the design note, the draft and the cut (2026-12-02, `adventure/e10-t8b`)

**Baseline:** `master` cc0f1f0 (T8a's #1309 merged; CI's run on it still going at the start); docs
only, so no build. The user's computer was connected at the start: staged `Heroes3.exe`,
`h3maped.exe`, both bitmap LODs, `maps.tar` and `extracted.tar` (SHA-256 equal to the PC's), not
needed by the note. **The checkpoint** (ADV-Q66; decisions 34 to 41): T8b whole; the cut as
recommended; **the moments the original's** (the recommendation was every check); A-60 and A-62
fixed; D-85 and D-89 the original's, A-59 fixed, A-61 and A-63 accepted; `TWN-STUB-16` lifted
here, `cross-lane`; the Grail goal built now. **The design note** `E10-design.md` §22 to §39 (the
file retitled for both increments):

- **Part E** (§22 to §25): the game's own `Victory`, `Goal` and `Loss` in `GameSetup`, towns by
  `TownId`, heroes and monsters by their object's index; the import's tiles (a town condition
  naming no town refused, map import v31); the build's settling (the standard flag, the drops with
  A-59 fixed and D-89, the victory artifact banned, the hero's record); the state's conditions and
  two latches (game state hash v44 once); the conditions' view public without a monster's index.
- **Part F** (§26 to §31): the moments' table (where the engine marks each of the original's
  callers; goals 1 and 2's callers pinned first by T10b1), the human test, the goals of a state
  (A-60 fixed; D-85), the goals of an event (A-62 fixed; D-90), the losses (the dismissal refused),
  the verdict's order (the goal, the pending loss, the conquest only with the standard and
  overriding the loss, no human left; Island of Fire plays on), `EndReason`'s three new reasons.
- **Part G** (§32 to §36): the score (exact, no float; constants with the executable's address;
  `ADV-STUB-23` for the Grail's finder), the wire per task, `ADV-STUB-9`'s fact, the env, the
  clients, the town lane, replays, properties, benchmarks, versions, ids, quirks
  (`ADV-QUIRK-63` to `-67` planned), stubs.
- **Part H** (§37 to §39): batch GAM-2 with **row GAM-2-11** for decision 36 (a trade's gold spent
  before the turn's end), the shared and `cross-lane` work, the rounds T9 to T12, nine exit
  criteria, the risks.

**The draft** `docs/lanes/adventure/adr-drafts/0017-e10-increment-2.md` (points 1, 8, 9, 10; the
`Dismiss` sentence replaced). ADR-0016 and ADR-0028 need none. **After the note** (decision 42):
accepted as written, with `h3-experiment`'s map spec `cross-lane` in T10c. The town lane's inbox
told (goal 4's `Built(26)` moment, `ADV-STUB-23`, `TWN-STUB-16` lifted by T10b2). Queued: T9, T10a,
T10b1, T10b2, T10c, T11, T12.

### Increment 2, rounds 2 and 3: T9, the draft applied, and T10a1, the conditions in the setup and the import (2026-12-02, `shared/e10-t9`, `adventure/e10-t10a1`, `cross-lane`)

**Baseline:** `master` 58f4362 (T8b's #1313 merged; CI green on cc0f1f0, the last code). The
user's computer was connected at the start: staged `Heroes3.exe`, `h3maped.exe`, the four LODs,
`maps.tar`, `extracted.tar` and `Objects.txt` (SHA-256 equal to the PC's). The setup's full
baseline died with a VM restart at its test step; CI's green run on `master` stands for it. **The
cut** (decision 43): T9, then T10a cut at the import and the build, T10a1 in this session;
`cross-lane` in T10a1 for the AI lane's `h3-cli/src/ai/census.rs` (the user's consent).

- **T9** (#1316, docs only): the draft applied to ADR-0017 points 1, 8, 9 and 10 (one wording
  change: the dismissal's sentence "nor is the hero the scenario's loss names", grammatical after
  its semicolon), the revision line, the ADR index; `docs/03-domain.md`'s victory and loss
  conditions, the standard victory, a goal met (moments, latch), the score; `docs/06-security.md`'s
  increment 2 section; the draft deleted (`cross-lane`, decision 42).
- **T10a1:** `h3_game::Victory`, `Goal`, `Loss` (`conditions.rs`) in `GameSetup::victory`, `loss`
  (the standard ones for a hand-built setup); the setup's check after the banned sets
  (`GameSetupError::Condition`: an artifact, creature or resource not the ruleset's, a town past
  the setup's towns, a hero past its placed heroes, a monster no wandering monster; *agent's call*
  for the hero and the monster). `h3_map::import` (`import/conditions.rs`, map import v32, E09 T67b having taken v31): a town
  by its entrance, a hero by the placed hero on the tile after TWN-SET-010's move (**its index
  among the setup's heroes**: heroes are no static objects, design note §23's "As built"), a
  monster by the first wandering monster anchored on the tile (its static index, which the
  build's `resolve_monsters` keeps: §39's point closed), `None` for either when the tile names
  none; the Grail's any town by the column `0xFF`; refused: a town condition naming no town
  (`VictoryTown`, `LossTown`), a negative count or amount (`VictoryAmount`), an unknown resource
  code. `h3_map`'s `UpgradeTown::hall` doc fixed (0 Town Hall to 2 Capitol; survey §1.1). GAM-VIC-001
  `implemented`. The census (`h3-map`'s `original_data`, `imported_conditions`): the 160 maps'
  conditions by kind as survey §2, every hero and monster found, the flags. The 143 golden
  adventure replays' `import_version` lines 30 → 31 alone (the build ignores the conditions until
  T10a2). The AI lane's inbox told.
- **Verify** (`--scope adventure --with-original-data`): every step but `check-lane` (`--cross-lane`
  ok); coverage 2 238 s; `bench-check` inside its gate (the fork workloads +1.69 % to +1.70 %, the
  rest within ±1.5 %); `h3-cli`'s adventure replays, `h3-protocol`'s fold, session and manifest
  tests, `h3-server`'s record tests and `h3-sim`'s adventure tests pass; `cargo check --workspace
  --all-targets` clean after merging `master` (T9's #1316 merged first).
- **CI on #1318** failed once in coverage: `h3-map`'s `every_step_keeps_the_commands_invariants`
  found a case (`cc 66804281…`) where an undefended town's capture took the last town of a player
  without a hero, so the command's check defeated it and freed its objects (E10 T4's GAM-END-001,
  -003): the plans' oracle for a capture's events now allows the `ObjectFreed` that follow
  (`play.rs`, not this task's behaviour; the case added to the regressions). Merging `master`
  then met the town lane's E09 T67b (#1317), which had taken map import v31: T10a1's is **v32**,
  the 143 replays' `import_version` lines 32.

### Increment 2, round 3: T10a2a, the build's settling and the state's conditions (2026-12-02, `adventure/e10-t10a2a`, `cross-lane`)

**Baseline:** `master` 88674e8 (T10a1's #1318 merged as 6ced22c, whose engine tree CI ran green
on ae8ea9f; the map client's commit after it). The user's computer was connected at the start:
staged `Heroes3.exe` (SHA-256 `aac39e8c…`), `h3maped.exe`, the four LODs, the DLLs, the sound
and video archives, `maps.tar`, `extracted.tar`, `Objects.txt`. The setup's full baseline was
stopped at its coverage step, CI's green run standing for it. **The cut** (decision 44): T10a2a
(the settling, the state, the rehash) now, T10a2b (the view and its wire) next; `cross-lane` for
the server lane's `h3-server/src/tests/record.rs` literals (the user's consent).

- **The reading checked again** (`scripts/exe.py fn 0x4BF780`): goals 0, 4 and 10 count the
  colours in the game (+0x1F636): one clears the standard flag, more **set** it (0x4BF862) unless
  a campaign decides (0x69774C); goal 5 sets it. The design note named only the clearing; built
  as the code (§24's "As built"). `hero_pool_init`'s mark of the victory's artifact (0x4C4EF4,
  +0x4E2B4) runs from `new_game_bans` before `artifacts_given_init` copies the bans into the given
  marks, so the setup's bans carry it.
- **Built:** `h3_game::conditions::Conditions` (the settled `victory`, `loss`, the latches
  `victory_met`, `loss_met`), `Conditions::settle` in `GameState::new` after the heroes are placed
  and drawn, on the towns' owners as built (GAM-VIC-001's drops, GAM-VIC-002's flag; A-59 fixed,
  `ADV-QUIRK-63`; D-87, D-89 the original's), `victory_artifact` joined to the adventure setup's
  bans (GAM-VIC-016), `GameState::victory`, `loss`; game state hash **v44** (the conditions and
  latches after the fixtures' switch). `Goal::Hero` and `Loss::Hero` take `Option<HeroId>` (the
  import gives the placed hero's; *agent's call*: the setup's index is the `HeroId`, so the
  settling's point 4 is the type). GAM-VIC-001 amended, GAM-VIC-002 and -016 written.
- **Tests:** `h3-game`'s `tests/conditions.rs`: the flag's rewrite (one player and two), every
  drop and keep (the `crossed` seats for A-59, an allied computer, two humans on one team), an
  unowned town, the Black Market's draw without the victory's ring, every encoding hashed apart.
  `h3-map`'s census (`original_data`, `built_conditions`): on the built games 52 special victories
  and 19 losses settled, no drop, 28 with the standard flag (goal 5's five added; no map plays
  goal 0, 4 or 10 alone), the victory's artifact drawn by nothing on its six maps, the seven heroes'
  records of their types.
- **The goldens:** the 143 adventure replays re-recorded from their commands (a scratch script,
  skill `homm3-rerecord-replays`): only the checkpoints, `final_hash` and
  `game_state_hash_version` moved; `h3-server`'s `tests/record.rs` literals (`cross-lane`).
  `h3-server`'s record tests, `h3-protocol`'s fold and session tests and `h3-cli`'s adventure
  replays pass. The server lane's inbox told.
- **The speed gate:** the first scoped verify failed bench-check on the five XL fork workloads
  (+2.02 % to +2.27 %; `master` itself +1.70 %, T10a1's and earlier creep). Against a `master`
  worktree on `fork-xl-144` (callgrind per function): the conditions inline cost 22 Ir a fork (the
  env's `fork` +10, `memcpy` +12: a bigger state), as an `Option<Arc>` of their own 19 (`fork`
  +16, the drop +3); inside the existing `Calendar` block (static facts, `None` on a map without
  events, E09 T18c's precedent) 0: `fork-xl-144` equal to `master`'s 389 600 024. Kept there, no
  baseline re-set; the hash encoding unchanged (the replays as rehashed). The trap in `TRAPS.md`.
- **Verify** (`--scope adventure --with-original-data`, after the `Calendar` block): every step
  but `check-lane` (`--cross-lane` ok); coverage 2 001 s; determinism; bench-check inside its gate
  (the XL forks at `master`'s +1.69 % to +1.70 %); original-data (the census above). `cargo check
  --workspace --all-targets`, clippy and fmt clean.
- **Found, not this task's:** `h3-map`'s `a_viewer_learns_nothing_it_cannot_see` failed on a random
  case (other guild slots under another seed) that fails the same on `master`'s code: the case
  left uncommitted, the lane's inbox has it.

### Increment 2, round 3: T10a2b, the conditions' view and its wire (2026-12-02, `adventure/e10-t10a2b`, `cross-lane`)

**Baseline:** `master` f6a6c12 (T10a2a's #1330 merged; CI's run on its code stood for the setup's
baseline, only the light gates run). The user's computer was connected at the start: staged
`Heroes3.exe` (SHA-256 `aac39e8c…`, equal), `h3maped.exe`, the four LODs, the DLLs, `maps.tar`,
`extracted.tar`. The cut was decision 44's; `cross-lane` for `h3-protocol` (the server lane's
mapping, decision 42) and the client lane's `h3-view` test literal of a wire observation.

- **Built:** `h3_game::ConditionsView` (`VictoryView`, `GoalView`, `LossView`) and
  `conditions::view` on the state's settled `victory` and `loss` (the latches never passed in):
  every field as the state holds it, a hero (goal 5, loss 1) as its record's `HeroTypeId` (an
  `Option`, always one after the settling), goal 7 as `GoalView::Monster` with no field (no
  object index, no tile); `GameObservation::conditions`, the same for every viewer. GAM-VIC-001
  amended (the view). No new rule id.
- **The wire** (protocol **v95**, `lib.rs`' line): `wire::game::Conditions { victory, loss }`,
  `Victory`, `Goal`, `Loss` (handles and ids `u16`, every variant a struct, as `Month`),
  `GameObservation::conditions`; `map::game::conditions_view`. No event: the conditions never change
  after the build, so the fold keeps the snapshot's (`tests/game_fold.rs`' part "the conditions",
  no stub).
- **Tests:** `h3-game`'s `tests/conditions.rs`: every goal and loss through the view with both
  flag pairs (a hero by its type, none without one, a monster by nothing); a built game's views
  for both players equal, the standard ones by default, goal 5 and loss 1 by their records' types
  with the build's flag, goal 7 and the time. `h3-protocol`'s `tests/game.rs`: every goal and loss
  maps back and round-trips (`conditions_back`), the JSON's form; `every_game_part` with a
  transport and the time; the fold's part over the golden replays. `h3-map`'s census
  (`original_data`, `built_conditions`): the first player's view shows the settled kinds and names
  each of the seven settled heroes by its record's type. The client lane's `h3-view`
  `game_record` test builds its snapshot with the standard conditions.
- **Verify** (`--scope adventure --summary --with-original-data`, restarted once after a VM
  restart): every step but `check-lane` (`--cross-lane` ok): coverage 1 984 s, determinism,
  bench-check inside its gate, original-data (the census above). `cargo check --workspace
  --all-targets` clean; `h3-protocol`'s `tests::game` and `tests::game_fold` (the golden replays'
  fold, the new part) pass; the clients' `h3-view` `game_record` tests pass.

### Increment 2: the readings for T10b1 and T10b2 (2026-12-02, `adventure/e10-t10a2b`, docs only)

The user (decision 45, at T10a2b's session, the computer about to go): T10b1 whole, and its code
readings now while `Heroes3.exe` is staged (SHA-256 `aac39e8c…`). `scripts/exe.py callers` on
every condition test, then the sites read in their functions.

- **Goals 1 and 2** (seven and eight sites, the survey's counts): the turn's end, a remote turn
  (network only), a human's visit (`visit_and_update`) and a computer's (`hero_visit_here`) after
  `visit_object` (its only two callers: every object visit tests at its end, after its dialogs and
  battles), a town visit's end (inside the visit), a map event after its rewards (not after a lost
  guard battle), goal 1 in `adventure_battle` only after a human attacker's win that raised
  creatures (no check there), goal 2 at a human's turn start before the timed events, and at the
  new day with current player 8: **A-64**, its defeated byte is the day, so it never meets
  (`next_player_turn` steps to 8 before `new_day`, 0x4C71B5). Mapped in design note §26 ("As
  read"): `TurnEnd`, a visit's end, `Event`, `HumanTurnStart`; `Battle` and `TownVisit` folded into
  the visit's end, `NewDay` dropped.
- **Goal 0:** `hero_give_artifact`'s test runs on its third argument; its 48 call sites' flag
  tabulated (a scratch script over `exe.py fn --around`): the pickups, rewards, gifts, the Grail's
  dig and the purchases test, the battle's spoils, a meeting's swap, the start's and the cheats do
  not (§28: the design note had named the spoils).
- **For T10b2:** Town Portal's arrival tests goal 10 alone (0x41D905; §29); `town_visit` 0x4AB179 is
  the stackless garrison hero leaving an undefended town (`TWN-QUIRK-11`; the engine's
  `release_town_hero`), its loss before the town's (§30).
- **The checkpoint** (decision 46): A-64 the original's (`ADV-QUIRK-68` planned, T10b1); the town
  visit's tests at the entry (a recruit or a trade in the screen it opened counting at the next
  moment, §39). Six site entries in `docs/exe/map.toml` (`scripts/exe.py check` and
  `check-exe-map` pass); the survey's A-64; T10b1's and T10b2's queue entries need no exe reading.

### Increment 2, round 4: T10b1a, the goals of a state at the turn's moments, the verdict (2026-12-03, `adventure/e10-t10b1a`, `cross-lane`)

**Baseline:** `master` 453f07c (T10a2b's #1334 merged; CI ran on it). The user's computer was
connected at the start: staged `Heroes3.exe` (SHA-256 `aac39e8c…`, equal), `h3maped.exe`, the
four LODs, `maps.tar`, `extracted.tar`, both `Objects.txt`. The setup's baseline stopped after its
test step (its full coverage would have filled the disk; CI's run on `master` stands). **The
user (decision 47)**, asked at the start over decision 45's one pull request: T10b1 cut at the
adventure's boundary (T10b1a now, T10b1b next); the writer's conditions pulled from T10c so that
the goals' maps and replays exist. `cross-lane` for `h3-protocol` (the wire, the golden counts)
and `h3-server`'s count.

- **Built** (`h3_game::state::goals`): `Moment` (`TurnEnd`, `HumanTurnStart`) and
  `GameState::moment`: nothing on a game without a special condition or for a defeated player;
  the goal's test where the moment tests it, then the time's, each latching its player unless a
  latch is set (an `Arc::make_mut` of the calendar's block). Marked in `end_turn` after
  `TurnEnded` and in `start_group` before a human's check (never the first turn). The human test
  (GAM-VIC-003; A-61 accepted, `ADV-QUIRK-65`); goal 0 by worn and backpack artifacts of the
  player's heroes and garrison heroes, a combination's parts on one hero (GAM-VIC-004); goal 1
  over the heroes on the map and `upper_bars` (A-60 fixed, `ADV-QUIRK-64`, GAM-VIC-005); goal 2
  by the treasury (GAM-VIC-006; A-64 accepted, `ADV-QUIRK-68`: no new-day moment); goals 3 and 4
  by the every-built set through the pack's roles (GAM-VIC-007, -008; *agent's call*: hall level
  code + 2, fort level code + 1, the `grail` role, the original's ids being those buildings in
  every faction; goal 4's owner the lowest colour's when several meet it); the time at a human's
  turn start (GAM-LOS-003).
- **The verdict** (`state/end.rs`, GAM-VIC-015, GAM-END-004 amended): the goal (goal 5 only for a
  team holding a human, A-62 fixed, `ADV-QUIRK-66`, tested with the latch set directly until
  T10b2), the loss (pending, cleared for a team without a human), the conquest only with the
  standard (overriding the pending loss), the pending loss, no human left; the latches it reads
  cleared. `EndReason::Goal { goal: GoalKind, player }`, `Lost { loss: LossKind, player }`,
  `TimeOut` (tags 2 to 4), `GoalKind`, `LossKind` with their codes; the result's hash extended
  (game state hash v44 kept: no earlier result hashes otherwise). **Measured:** the payloads grew
  `Option<GameResult>` from 3 to 5 bytes and `GameState` from 600 to 608: `fork-xl-144` and
  `fork-meeting-xl-144` at +2.01 % (gate 2 %; `master` +1.7 %). Fixed by design, not re-baselined:
  the state keeps the result packed in two bytes (`end::Ended`: the winner, the tag, the kind's
  code, the player), `GameState::result` unpacks it (no longer `const`): both at +1.64 %.
- **The wire** (protocol **v96**): `wire::game::EndReason`'s three variants, `GoalKind`, `LossKind`;
  `map::game::game_result`, `goal_kind`; the tests' `end_reason_back` (shared with
  `game_event.rs`), every kind round-trips, the JSON's form.
- **The writer** (decision 47): `writer::Conditions { victory, loss }` (`h3_map::model`'s types,
  the standard by default) and `write_with_conditions`; `write_laid_out` (and so `write`,
  `write_with`, `write_in`) writes the standard ones, so every fixture's bytes stay. `write_victory`,
  `write_loss` as the reader reads them; refused: an artifact or creature code past the format's,
  a resource past seven, a negative count or amount. Tests: every goal and loss round-trips in RoE,
  AB and SoD; the refusals. *Found by CI's Clients workflow:* the first cut put the conditions
  into `Extras`, which the map client lane's `h3-map-view` builds field by field (six literals),
  and `Layout` the generator lane's `h3-rmg` the same: a function of their own breaks no other
  lane.
- **The goal maps and replays** (`h3-map`'s `goals_map.rs`): one map, a condition each, six files
  `e10-goal-{artifact,creatures,resources,upgrade,grail}-36.h3m`, `e10-loss-time-36.h3m`, and six
  golden replays ended by them (`goal-resources-s1` at the human's day-2 turn start, after its
  income; `goal-upgrade-s1` after a Town Hall built; `loss-time-s1` `TimeOut` on day 2). The
  server lane's counts 140 to 146; `game_session.rs` counts the commands that end the game
  (`Seen::ends`), after which nobody has a turn.
- **The census** (`h3-map`'s `original_data`, `first_end_turn`): every shipped game's first End
  Turn: Island of Fire, the one game of one team (its goal without the standard), plays on; no
  other game ends there.
- **Tests** (`h3-game`'s `tests/goals.rs`, 13): each goal's test, the human test, a defeated
  player, a set latch kept, a test changing nothing but its latch, the turn's end and a human's
  turn start in play, the verdict's order (the conquest with and without the standard, over a
  pending loss, the goal before the loss, goal 5 and the losses for a team with and without a
  human), one team playing on, the fixtures' switch latching without an end, a standard game
  testing nothing.
- **Verify** (`--scope adventure --summary --with-original-data`): every step but `check-lane`
  (`--cross-lane` ok) on the first build; then, after the coverage gaps (the kinds' codes, the new
  tags and hashes, two `?` branches no caller reaches, a match arm behind an early return) and
  the packed result: coverage ok (175 files, no exclusion), `clippy`, the golden replays
  (`h3-cli`'s `adventure_replays`, the original data staged), `h3-protocol`'s `tests::game`,
  `bench-check` of both XL fork workloads (+1.64 %), `cargo check --workspace --all-targets`,
  `check-rules`, `check-docs`. Determinism and the original-data census ran on the first build
  (the packing changes no hash).

### Increment 2, round 4: T10b1b, the moments inside play, goals 8 and 9 (2026-12-03, `adventure/e10-t10b1b`, `cross-lane`)

**Baseline:** `master` 974aea3 (T10b1a's #1340, the town lane's #1338 with game state hash v45
and the AI lane's #1339 merged; CI's run on `master`'s previous head in progress). The user's
computer was connected at the start: staged `Heroes3.exe` (SHA-256 `aac39e8c…`, equal),
`h3maped.exe`, the four LODs, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`. The
setup's baseline passed every step up to coverage, then stopped (the disk; CI's run stands).
**The user (decision 48)**, asked at the start: T10b1b whole (not the recommended cut into the
builds and flags, then the visit's moments); the build's moment `cross-lane` in the town lane's
`build_told`.

- **Read first** (`scripts/exe.py`): the tests' callers: goal 3 `town_build_effects` 0x5BF0C9
  (every build), goal 4 `town_grail_build` 0x5D31D3 and `ai_town_visit` 0x52543C (the Grail's
  alone), goal 8 `set_dwelling_owner` 0x4C693B, goal 9 `set_mine_owner` 0x4C6792, goal 0
  `hero_give_artifact` 0x4E3384; the walk's end visits whatever object its last step returned
  (0x4080E9: a monster, a hero, a boat, a coast), a guard's attack (0x481900) none.
- **Built, the adventure:** `Moments { visit, event }` on `AdventureOutcome` (the hero of an
  object visit: every `visit`, a hero met or attacked, a boarding, a landing; never a guard's
  attack; an event's record, `give_event`) and `flagged_mine` (a mine's visit, a Lighthouse's,
  `give_won`'s mine). 82 of the adventure's outcome tests now expect the visit's moment
  (`AdventureOutcome::visited`, `visited_by`, `mine_flagged`, test-only); the event and the
  guard's no-moment asserted.
- **Built, the game** (`state/goals.rs`): `Moment::Visit`, `Event`, `Artifact`,
  `Built { town, building }`, `DwellingOwner`, `MineOwner`; `test_at` (the prologue shared with
  `artifact_gained`, which has the core alone); `tests_visits`; goals 8 and 9
  (`team_owns_every`, D-85: the Lighthouses); goal 2 no longer at every moment, goal 4 at the
  Grail's build alone. `Rest::Tests { event }` (hash kind 5, v45 kept: no earlier state holds
  one) held first in `settle_outcome` for a game whose goal is 1 or 2 and unlatched, so it runs
  last of the visit's rests once no decision of its owner is open. `change_hero` tests the
  artifact moment after an `AddArtifact` to an owned hero; the battle's spoils and the management
  commands call `change_hero_untested`. `build_told` marks `Built` after `TownBuilt`
  (`cross-lane`).
- **Measured** at the first build against a `master` worktree (`bench-check`, callgrind):
  `random-play-rewards-36` 1 105 108 762 Ir against 1 105 050 392 (+0.005 %),
  `random-play-economy-36` +0.004 %, `random-play-dwellings-36` +0.001 %, `fork-xl-144` equal
  (389 400 024). The design stood.
- **Tests:** `h3-game`'s `tests/moments.rs` (a visit's test held below the chest's choice, met
  at its close; one short; a game whose goal no visit meets holds nothing; an event's rewards; a
  pickup's artifact at once, the untested change, an ownerless one, another goal; the mines with
  a Lighthouse of the team, another's, none, an ally's; the dwellings; each moment's goals only),
  `tests/goals.rs` (a build ends the game at once, the Grail's build alone, a standard game tests
  nothing at every moment).
- **The goal maps and replays** (`goals_map.rs`, `Step`): `e10-goal-dwellings-36.h3m`,
  `-mines-36`, `-pickup-36` and their replays, each Orrin's one step onto (8, 9) on day 1;
  `goal-upgrade-s1` re-recorded to end at its build (the same final hash); the other 145 replays
  unchanged. The server lane's counts 149 (`h3-protocol`'s `game_fold`, `game_session`,
  `h3-server`'s `record`); both lanes' tests pass.
- **Residuals** (§39): a landing lost to its tile's guard still tests; an assembly tests nothing.
- **Verify** (`--scope adventure --summary --with-original-data`): every step but `check-lane`
  (`--cross-lane` ok) and coverage, whose nine misses were the new rest's hash
  (`rests.rs` kind 5), now hashed by `a_visits_test_waits_for_the_decision_it_opened` (left to
  CI's coverage); `bench-check` of every adventure workload, determinism; `original-data` passed
  once the staged sprite archives were copied in (the setup copies the engine's two LODs alone).
  Apart: `cargo check --workspace --all-targets`, `h3-map-view` in `clients/`, `h3-cli`'s
  `adventure_replays` (149, the shipped maps' three too), `h3-protocol`'s and `h3-server`'s
  replay tests.

### Increment 2, round 4: T10b2, the goals and losses of an event, the dismissal (2026-12-03, `adventure/e10-t10b2`, `cross-lane`)

**Baseline:** `master` b01b7d0 (T10b1b's #1344, the client lane's #1346, the AI lane's #1348, the
map client lane's #1349 and the town lane's #1345 with adventure state hash v32 merged; CI's run on
it in progress). The user's computer was connected at the start: staged `Heroes3.exe`,
`h3maped.exe`, the four LODs, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`. The
setup's baseline passed every step up to coverage, then stopped (the disk; CI's run stands).
**The user (decision 49)**, asked at the start with the cut into the battle's and the capture's
moments first: T10b2 whole.

- **Read first** (`scripts/exe.py`): `victory_town_visit_test` 0x5F2860's callers: `town_visit`
  0x4AB0A7 only when the town's owner is the current player (0x4AB095: an ally's town tests
  nothing), 0x4AB22A after an undefended capture's check (0x4AB1D7), never after a siege;
  `hero_relocate_spell` 0x41D905. `hero_screen_refresh`'s order: the town's visitor (0x4E1A6B),
  `hero_mission_critical` (0x4E1A8E), the last hero. Town Portal is not built (`ADV-STUB-20`,
  E09's increment 7): its arrival's moment to the town lane's inbox.
- **Built, the adventure:** `Moments::monster` (the object index of a wandering monster a hero
  removed: `end_monster_battle` after a win's treasure, `decline_offer`'s declined pursuit,
  `join` with or without room); three outcome tests expect it (`monster_gone`, test-only).
- **Built, the game** (`state/goals.rs`): `Moment::Defeated { hero, by }`, `Left { hero, owner }`
  (`battle_moments` after `end_battle`'s leaves: every hero gone, its defeat by the other seat's
  owner only between heroes; the attacker's owner the current player), `Captured { town, from }`
  (`before_capture`, `captured` around `town::capture` in `settle_outcome`, the released stackless
  garrison hero's loss first; a siege's capture through `give_won` too), `MonsterGone { index }`,
  `Entered { town, hero }` (the outcome's `town_entered` with the visit's hero, met only in the
  player's own town); goals 5, 6, 7, 10 (GAM-VIC-009 to -011, -014; `carries` shared with goal 0)
  and losses 0, 1 (`loss_met`: GAM-LOS-001, -002); `test_at` skips only a defeated player's goal.
  `critical_hero`, `wanted_hero`; `check_dismissal(…, critical)` refuses `ManageError::Critical`
  after `InTown` (`town/leave.rs`, `cross-lane`; the listing with it); `start_battle`'s
  `RetreatFacts::wanted`. Protocol v98 (`ManageReject::Critical`, `cross-lane`).
- **Measured** at the first build against a `master` worktree (`bench-check`, callgrind):
  `random-play-duel-36` 1 296 906 485 Ir against 1 296 910 449 (−0.0003 %),
  `random-play-rewards-36` −0.0002 %, `random-play-economy-36` +0.0024 %, `legal-towns-36`
  +0.0003 %. The design stood.
- **Tests:** `h3-game`'s `tests/goals.rs` (each event goal at its moment and no other, its player
  and human test; the transport's own town, parts, another town; the losses for the former owner,
  the verdict `Lost`; a battle's moments for a won, a lost, a drawn and a monster's battle, a
  standard game untouched; the capture with a stackless garrison hero, then goal 6 ending the
  game; the retreat fact; the dismissal refused and unlisted, allowed without the loss),
  `tests/monsters.rs` (goal 7 by a join, a let-go flight, a won battle, each ending the game).
- **The goal maps and replays** (`goals_map.rs`, `Step::Move`, `Battle`, `Offer`):
  `e10-goal-hero-36.h3m`, `-capture-36`, `-monster-36`, `-transport-36`, `e10-loss-town-36`,
  `-hero-36` and their replays `goal-hero-s1` (Red defends, Blue retreats), `goal-capture-s1`,
  `goal-monster-s1` (the flight let go), `goal-transport-s1`, `loss-town-s1`, `loss-hero-s1` (Red
  retreats), each ended on day 1; the other 149 replays unchanged (the shipped maps' three too).
  The server lane's counts 155; both lanes' tests pass.
- **Residuals** (§39): a capture meeting both a human team's loss and a computer's goal (computers
  too) ends by the goal here, by the loss in the original (its check between them); a hero beaten
  by a heroless town garrison meets no goal 5.
- **Verify** (`--scope adventure --summary --with-original-data`): every step but `check-lane`
  (`--cross-lane` ok): coverage (after three gaps closed: `Critical`'s text, the entry's moment
  without a dead branch, a battle without an attacker's owner), determinism, `bench-check` of
  every adventure workload, `original-data`. A first run's determinism did not start: a `cargo
  xtask` run beside it relinked its binary (`TRAPS.md`). Apart: `cargo check --workspace
  --all-targets`, `h3-cli`'s `adventure_replays` (155, the shipped maps' three too), `h3-protocol`'s
  and `h3-server`'s replay tests.

### Increment 2, round 5: T10c, the score, the experiment's spec (2026-12-03, `adventure/e10-t10c`, `cross-lane`)

**Baseline:** `master` c94e72f (T10b2's #1356, the AI lane's #1358, the client lane's #1359 and
the map client lane's #1360 merged; CI's run on it in progress). The user's computer was connected
at the start: staged `Heroes3.exe` (SHA-256 `aac39e8c…`, equal), `h3maped.exe`, the four LODs, the
DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, the saves and the `sod-install` texts.
The setup's baseline was stopped: the first edits had been made in its tree while it ran (its
xtask tests met a module declared before its file), so CI's run on `master` stands. **The user
(decision 50)**, asked at the start with the cut into the score and the experiment's spec: T10c
whole; the finder hashed only when set, as proposed.

- **Read first:** `difficulty_score_factors` 0x67F558 from `Heroes3.exe`: `0x3F4CCCCD`,
  `0x3F800000`, `0x3FA66666`, `0x3FCCCCCD`, `0x40000000` (0.8, 1, 1.3, 1.6, 2 as `f32`),
  13 421 773 / 2²⁴, 1, 10 905 190 / 2²³, 13 421 773 / 2²³, 2 exactly (the survey's §3).
- **Built, the game** (`state/score.rs`): `GameState::score(player) -> Option<Score>`
  (`h3_game::Score { base, total }`, `end.rs`): the base (GAM-SCO-001) from the day, the player's
  own towns at the end, the Grail's finder and a conquest; the total (GAM-SCO-002) the `i64`
  product over the factor's power of two, toward zero (A-63, `ADV-QUIRK-67` written). *Agent's
  calls* (change freely): a defeated player of the winning team has no score; a difficulty past
  the five scores with Normal's factor. `GameState::grail_finder` (`ADV-STUB-23` written: never
  set until E09's increment 8 digs): a byte (`NO_GRAIL_FINDER`, the original's −1), since an
  `Option<PlayerId>` grew `GameState` from 600 to 608 bytes (measured; the fork gate's trap) and
  the byte stays in the padding (600). Hashed only when set: the fixtures' switch's byte's bit 1,
  the id after it (v45's encoding extended; no golden moved). `GameObservation::score`, the
  viewer's own.
- **Built, the wire** (`h3-protocol`, the server lane's, `cross-lane`): protocol v100,
  `wire::game::Score`, `GameObservation::score`, `GameEvent::GameOver { result, score }`; the
  engine's `GameOver` is public, so `map::game::events` maps it without a score and
  `map::game::scored` adds the viewer's own, which the session's `tell` does for each viewer; the
  fold sets it with the result. The client lane's `h3-view` snapshot literal gained `score: None`.
- **Built, the experiment** (`h3-experiment`, the battle lane's, `cross-lane`, decision 42):
  `[map.victory]` (`VictorySpec`; `GOALS`, each goal's fields and no other) and `[map.loss]`
  (`LossSpec`), `h3_experiment::conditions` (checked by `build_only`, which writes the template's
  "Conditions" line), the CLI writing through `write_with_conditions`; `docs/experiments/
  README.md`'s paragraph.
- **The replays:** none re-recorded or rehashed (no hash moved); the shipped maps' three end
  replays checked with the original data (`the_shipped_maps_replays_end_with_reds_seven_days`).
- **Tests:** `h3-game`'s `tests/score.rs` (the base's terms; the totals on each difficulty and
  past them, the factors against the `f32` bits; the property against the exact `f32` product
  for every `i16` base; who scores after a conquest, a goal and the time; the finder's 25 and
  hash; the observation's own score), `h3-protocol`'s `game_event.rs` (`scored`), the fold's part
  "the end" and its golden run, `game_session.rs`, `game.rs`; `h3-experiment`'s two tests (each
  goal and loss read back from the written header, the template's line; the refusals).
- **Verify** (`--scope adventure --summary --with-original-data`): every step but `check-lane`
  (`--cross-lane` ok): coverage 1 672 s, determinism 521 s, `bench-check` of every adventure
  workload inside its gate (761 s; no re-baseline), `original-data` (re-run once the other two
  LODs and the `H3ab_bmp` texts were copied into the clone: `sandbox-setup.sh` copies two LODs
  and `H3bitmap`'s `Objects.txt` only, and the harvester's check wants `H3sprite.lod`). Apart:
  `cargo check --workspace --all-targets`, `h3-protocol`'s and `h3-server`'s tests, `h3-cli`'s
  `adventure_replays` (the shipped maps' three), `h3-experiment`'s tests, the clients' `h3-view`
  `game_record` tests (the clients' workspace check stopped at SDL's source build, as in other
  sandboxes).

### Increment 2, round 6: T11, batch GAM-2 (2026-12-03, `adventure/e10-t11`, `cross-lane`)

**Baseline:** `master` 5e2f90e (T10c's #1366 and the client lane's #1367 merged; CI green on it;
the setup's baseline ran the light gates only, the engine's code verified by CI). The user's
computer was connected at the start: the 58 files of the Wine set staged (the 18 non-music files
equal to `staged-sums-2026-11-25.txt`), the saves and the `sod-install` texts; the PC was not
needed after that. **The user (decision 51)**, asked at the start with the cut into the human's
own acts (T11a) and the rest (T11b): T11 whole, by sub-agents.

- **Two workers, one after the other** (the runner kept their reports): the first built and ran
  parts 2a to 2e (rows GAM-2-1, -2, -6, -7, -11; 35 minutes), the second 2f to 2l (rows GAM-2-3,
  -4, -5, -8, -9 and GAM-2-10's original half; 52 minutes). Twelve maps written by `h3-experiment`
  as T10c left it (no change), Easy but 2l (Hard), a hot seat or a single scenario as the row
  needs; two runs each, `h3adv.py compare` showing draws only (the starting bonus's gold and
  artifact, a monster's aggression, the week's creature).
- **Variants** (the nearest that still settles the row): GAM-2-1 with the garrison empty and the
  goal between the hero's count and twice it (the survey's setup reaches the count at the visit
  either way), and a control hire; GAM-2-7's hero starting in the town with the artifact (the
  victory's artifact is barred from the draws, so no Merchant sells it); GAM-2-4's last enemy out
  by its days (a computer avoids a target Red can reach); GAM-2-8 in two maps (a computer holding
  the goal's town is beaten only by taking it, which meets the goal); GAM-2-9 and -10 single
  scenarios (a hot seat's battle between two humans stops the auto combat).
- **The outcome** (survey `E10-conditions.md` §8.1): every row as read but **GAM-2-1: A-60
  refuted.** A hero moved into a garrison leaves its player's hero list, so the original counts its
  army once, in the town's bar, as the engine does (D-86 VCMI's); `ADV-QUIRK-64` withdrawn (the
  ledger), GAM-VIC-005's summary and source and two comments in `h3-game` corrected; no engine
  change. Confirmed: A-59 (`ADV-QUIRK-63`: the original drops goal 5 by Red's team byte against
  Blue's colour; the engine keeps it, fixed), A-62 (`ADV-QUIRK-66`: a computer's defeat of the
  goal hero ends nothing), A-63 (`ADV-QUIRK-67`: Hard's 220 scores 285), D-85 (the Lighthouses),
  D-88 (the Grail's +25 the digger's: 249 against 224), D-89, D-90, decision 36 (goal 2 at the
  turn's end), the bases 220, 222, 249, 224 by GAM-SCO-001's formula.
- **Rules `verified`** with the results as sources: GAM-VIC-001, -003, -005, -006, -009, -010,
  -011, -013, -014, -015, GAM-LOS-002, GAM-SCO-001 (its Grail term's engine half `ADV-STUB-23`),
  -002.
- **The harness** (`clients/capture/`, common): the won and lost screens after an End Turn, a
  turn's boxes and a `town` step, the steps after the end skipped; a monster's aggression
  required; a step's `+` field joining its actions'; a single scenario and a `new_game`'s own
  players, difficulty and bonus; `info` (the scenario information's marks and texts), `score`
  (the score screen dumped, the high score's entry read), the Grail's place written and a dig,
  `walk = "hero:<name>"`, `game:conditions`, `game:grail`; the README's paragraphs "The goals'
  moments" and "The conditions, the scenario's information and the score". The runner fixed
  `own_texts` (a map event's `text` was not read, so its box took the nearest GENRLTXT label).
  The base score is read from the screen's dump, not memory.
- **Index row:** `docs/experiments/README.md`'s batch table (the battle lane's file, `cross-lane`).
- **Verify** (`--scope adventure --summary --with-original-data`): every step passed (coverage
  2 168 s, determinism 622 s, `bench-check` 848 s inside its gate, `original-data`) but
  `check-exe-map` (the harness README cited the scenario information's vtable 0x641710; its
  `docs/exe/map.toml` entry added after, the check then passed alone) and `check-lane` (by design;
  `--cross-lane` passed). The harness's `test_h3adv.py` passes (28).

### Increment 2, round 7: T12, the audit; increment 2 closed (2026-12-04, `adventure/e10-t12`, `shared/e10-t12`)

One session, the user present at the start. Starting point: `master` 3ce078d (T11's #1377 merged
as abe4228; CI's run on it in progress at the start, its `Clients` workflow red on one region of
the client lane's `h3-view/src/remote/seen.rs`, not this lane's). The user's computer was
connected: 17 originals staged (the four LODs, both executables, the five DLLs, both `.snd`,
`H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar`, `extracted.tar`; SHA-256 equal to the PC's; no
MP3s: no harness run), then the PC went away. The setup's full baseline was stopped at coverage
in favour of CI's run on `master` (the skill's rule). **At its start** (the user, decision 52):
T12 whole; an engine fix of a few lines found by the audit inside it, a bigger one its own task.
The rules' tests were listed by a script over the `covers:` markers.

**The audit of increment 2's exit criteria** (design note §38), on the branch's code:

1. **The import.** `h3-map`'s original-data census (`SURVEY_CONDITIONS`): all 160 maps, victory
   108 standard and 52 special (goals 0 to 10: 5, 2, 1, 1, 7, 5, 14, 7, 5, 4, 1), loss 141
   standard and 19 special (a town 2, a hero 2, the time 15), the seven heroes and seven monsters
   found on their tiles, the Grail in any town once, 23 victories with the standard also and 38
   for computers too; `h3-map`'s `conditions.rs` (`each_goal_imports_with_its_codes_and_tiles_
   resolved`, `each_loss_imports_with_its_tile_resolved`, `a_town_condition_naming_no_town_and_a_
   negative_amount_are_refused`), `h3-game`'s `a_condition_naming_what_the_game_lacks_is_refused`.
   **Gap closed:** the reader's refusal was tested for code 11 alone; `unknown_condition_kinds_
   are_rejected` now refuses 11, 12 and 0xFE, each at its offset. **Holds.**
2. **The settling.** `the_build_rewrites_the_standard_flag_of_goals_0_4_5_and_10` (GAM-VIC-002),
   `the_build_drops_the_goals_and_losses_the_original_drops` (A-59 fixed, D-89), `an_unowned_town_
   drops_the_town_loss_and_keeps_the_capture`, `no_draw_of_the_build_gives_the_victorys_artifact`
   (GAM-VIC-016); the census on the built games (`SETTLED_CONDITIONS`: 52 victories and 19 losses
   settled, none dropped, 28 with the standard also, the artifact out of every draw on the six
   maps, each settled hero its record's type); GAM-2-3 (A-59), GAM-2-5 (D-89). **Holds.**
3. **The moments.** Each goal and loss latches only at its moments, for the current player with
   its human test: the turn's end (goals 0 to 4: `goals.rs`' artifact, creatures, resources,
   upgrade and Grail tests), a human's turn start (`a_human_turn_start_tests_only_the_resources_
   and_a_set_latch_stays`, `the_time_runs_out_at_a_humans_turn_start_past_the_days`), a visit's
   end and an event (`a_visits_test_waits_for_the_decision_it_opened`, `an_events_rewards_test_
   the_resources_goal_after_them`), an artifact (`a_rules_artifact_tests_the_artifact_goal_at_once_
   the_hero_screens_never`), a build (`the_town_goals_are_tested_at_a_build_the_grail_goal_at_the_
   grails_alone`), the flags (`moments.rs`' dwellings and mines), the events (`the_event_goals_are_
   met_at_their_events_by_their_players`, `the_monster_goal_is_met_when_the_monster_joins_flees_or_
   falls`, the transport's, `the_town_and_hero_losses_are_met_at_their_events_for_the_former_owner`,
   `a_capture_tests_the_released_garrison_heros_loss_then_the_town`), none in a standard game
   (`a_standard_game_tests_nothing`); every unit test's moment through `goals.rs`' `tested`, which
   checks that a test changes nothing but its latch; the fifteen goal and loss maps' replays
   (`goals_map.rs`); GAM-2-1, -6, -7, -8, -11 (decision 36's moments seen in the original).
   **Gap closed:** §35's "a latch is never set for a defeated player" had no test (it holds by
   construction: every test first requires the current player not defeated, §27). `h3-game`'s
   `random_turns_under_a_goal_or_the_time_end_by_the_verdict` (64 cases of random End Turns and
   hand-overs of three players on random teams under a resources goal, the time's loss or both,
   random amounts, days and flags): no latch outlives its command's check; a goal's end names a
   player not defeated whose team holds a human, or a goal for computers too, its team the
   winner; the time's end has no winner, past the days; a conquest only with the standard; each
   of the four ends reached (checked once by forbidding each). **Holds.**
4. **The verdict.** `the_verdict_reads_the_goal_then_the_loss_then_the_conquest_with_the_
   standard`, `a_goal_met_at_the_turns_end_ends_the_game_its_players_team_the_winner`, `a_hero_
   goal_counts_only_for_a_team_holding_a_human` (A-62 fixed), `a_game_of_one_team_plays_on_when_
   the_standard_does_not_count`, `an_endless_game_latches_but_never_ends`, `every_end_has_its_tag_
   codes_and_hash_and_the_state_keeps_it_packed`, the property above; the first End Turn's census
   (`FIRST_END_TURN`: no game of teams over at its first End Turn, Island of Fire plays on, no game
   of one team won by the conquest at once); GAM-2-4, -5, -8. **Holds.**
5. **The counts.** A-60: `the_creatures_goal_counts_each_army_once_a_garrison_hero_s_in_its_town`;
   batch row GAM-2-1 showed the original counting each army once too (A-60 refuted,
   `ADV-QUIRK-64` withdrawn by T11), so the engine's count is the original's, not a fix. D-85:
   `a_mines_flag_tests_every_mine_and_lighthouse_of_the_team`, GAM-2-2. D-90: `the_transport_goal_
   is_met_by_a_hero_carrying_it_into_its_own_town`, GAM-2-7. **Holds.**
6. **The dismissal and the retreat's fact.** `the_losss_hero_cannot_be_dismissed`
   (`ManageError::Critical`; `TWN-STUB-16` lifted), `a_battle_names_the_goals_hero_wanted_on_its_
   side` (`RetreatFacts::wanted`; `ADV-STUB-9` amended); `h3-protocol`'s `game_command.rs` maps
   `Critical`. **Holds.**
7. **The score.** `score.rs`' six: the base's terms, the total on each difficulty
   (`the_total_equals_the_f32_product`: every `i16` base on the five difficulties against the
   x87's product), the human winners' scores, the Grail's finder hashed only when set
   (`ADV-STUB-23`), the viewer's own; GAM-2-4 (Easy: 222 → 177), GAM-2-9 (Hard: 220 → 285,
   A-63), GAM-2-10 (the Grail's +25 the digger's: the original's half). **Holds.**
8. **The views, the wire, the env.** The conditions' view (`the_view_names_every_goal_and_loss_as_
   settled_a_hero_by_its_type_a_monster_by_nothing`, `every_viewer_sees_the_settled_conditions_the_
   heroes_by_their_types`; the census's first player's view), built from the settled conditions
   alone, so no latch reaches it; the score the viewer's own (`the_observation_shows_the_viewers_
   own_score`); the wire (`h3-protocol`'s `the_conditions_map_back_and_round_trip`, the end
   reasons' mapping and text, `the_viewers_score_is_told_with_the_games_end`, `Critical`), the
   fold gate over the golden replays. **Gap closed:** the env passes `GameResult` through whole,
   but no env test ended by a goal or the time: `h3-sim`'s `the_scenarios_goal_and_time_end_the_
   episode` (the duel won at Red's first End Turn by a resources goal: `Goal` for Red, Red's score
   set; with a one-day time loss ended at Red's day-2 turn start: `TimeOut`, no winner, no
   score). **Holds.**
9. **Ids, sources, tests; the gates; batch GAM-2.** GAM-VIC-001 to -016, GAM-LOS-001 to -003,
   GAM-SCO-001, -002 and the amended GAM-END-004 each with sources (the reading; VCMI or the wiki
   where they speak; the design; batch GAM-2 for the thirteen it reads) and tests (1 to 11
   `covers:` markers each); `ADV-QUIRK-63`, `-65` to `-68` in the ledger, `-64` withdrawn;
   `ADV-STUB-23` in `docs/stubs.toml`; `check-rules` passes. Batch GAM-2 run twice and scored
   (T11): every row as read but GAM-2-1, its rows' thirteen rules `verified`; the eight no row
   reads `implemented` (GAM-VIC-002, -004, -007, -008, -012, -016, GAM-LOS-001, -003). The gates:
   the verify below. **Holds.**

**A residual found** (design note §39): the resources goal, the one tested at a human's turn
start, latched there by a player whom the same check then defeats (its seven days out: a lone
player left without a town, its victory without the standard, the goal met by the day's mine
income) still wins: the verdict reads the latch after the eliminations, as the original's check
orders them (survey §1.4), and the defeated winner has no score. What the original shows then is
not read. No shipped map reaches it: the one resources goal (75 000 gold) counts the standard, so
the lone player has won by the conquest before.

**Increment 2 closed:** its scope (the sketch's item 2), decisions 33 to 52 and the task list
moved to `E10-archive.md`; the design note stays in `E10-design.md` (§22 to §39).

**The `shared/` task** (`shared/e10-t12`): ADR-0017 points 1, 2, 8, 9 and 10 as built (the
setup's hero by its `HeroId`, the moments as built, no new day's moment, the human test, the
verdict's reasons, the score's arithmetic, the views and their wire, the env's terminal, the
versions) and its history line; `docs/06-security.md`'s increment 2 section as built; the
README's E10 row (2 of 3) and `docs/BACKLOG.md`'s status.

**The queue:** T12 left it; **T13a** (increment 3's survey: the starting bonus and the handicap;
its cut at its start) and **T13b** (the checkpoint, the design note, the drafts and the cut)
queued.

**`master`'s CI red** on 3ce078d: its bench job failed on `week-start-taverns-36` (+2.05 %
against the 2 % gate), the drift the town lane's E09 T70 had foreseen (master +1.96 % in its
sandbox before its merge). This branch (master's engine code, tests only) measured 1 886 020
(+1.98 %) and re-baselined it, then took the town lane's own re-baseline on `master` (8d556f5,
CI's 1 887 159) at the merge of `master` 2049ae9. The `Clients` workflow's one region of `h3-view/src/remote/seen.rs` is
the client lane's.

**`cross-lane`** (the user's consent at T12): the env's test in the AI lane's `h3-sim`
(`src/adventure/tests/end.rs`), its inbox told.

**Verify** (`--scope adventure --summary --with-original-data`; the VM restarted once, the run
repeated): every step passed (coverage 1 751 s, determinism 507 s, bench-check 699 s,
original-data 60 s) but `check-lane` (by design; `--cross-lane` ok); `h3-sim`'s clippy clean.
After `master` 2049ae9 merged in (#1382, #1384, the AI and town lanes' `cross-lane` work): the
three new tests, `h3-game`'s and `h3-sim`'s end tests, `cargo check --workspace --all-targets`
and `check-lane --cross-lane` pass; CI's full verify is the record.

## Increment 3

### Increment 3, round 1: T13a, the starting bonus and handicap survey (2026-12-04, `adventure/e10-t13a`)

**The cut** (decision 53, the user at T13a's start after the reading was measured: the deciding
code about 140 instructions of `new_game_heroes`, the income's handicap read by E08 T77a2):
**whole**; not chosen: T13a and T13b's questions in one session; two parts, the bonus first.
**Baseline:** `master` 485621c (T12's #1385, #1386 merged; the setup's light gates green, CI's
fingerprint on that code); docs only, no build but the census. The user's computer was connected
at the start: staged the four LODs, both executables, the five DLLs, both `.snd`,
`H3ab_ahd.vid`, `battle-videos.vid`, `shell-videos.vid`, `maps.tar`, `extracted.tar` and the 40
non-campaign MP3s (`Heroes3.exe` SHA-256 equal). Survey `docs/rules/surveys/E10-bonus.md` §0 to
§9:

- **The reading** (§1): `new_game_heroes`' per-colour loop (0x4C018E to 0x4C042E, whole): the
  starting row, the bonus (Random 0..2, 1..2 without a hero in the list; gold 100 × 5..10; the
  faction's resource, wood and ore one draw of 5..10, the rare 3..6; a treasure to the colour's
  first hero, nothing without one), the drawn bonus kept at game +0x1F864, then the handicap × 0.85
  or × 0.7 on all seven; `player_daily_income`'s computer bonus (Expert and Impossible: wood and ore
  a quarter, then every resource but gold (d − 2) sevenths of the raised income, spread over the
  week) and handicap (r − r × 0.15 or 0.3); `player_gold_income`'s factors (a computer's × 0.75,
  × 1.25, × 1.5; the handicap's × 0.85, × 0.7); the other readers (the in-play scenario
  information `sub_567290`, a load's rows, the tutorial's and another start's fills). `map.toml`:
  seven sites and globals, two inferred functions (`scenario_info_run` 0x513740,
  `scenario_info_players_create` 0x567290); `structs.toml`: game +0x1F864 `bonuses`, the handicaps'
  and first heroes' readers.
- **The arithmetic** (§1.6): × 0.7 at 53 bits truncates one below 70 % for some amounts (20 500 →
  14 349, 1 350 → 944; A-65); × 0.85 and the subtractions are exact.
- **The census** (§3, a throwaway example over `h3_map::read`, not committed): 742 playable
  colours on 159 maps; 28 start without a hero (8 a human may play), the screen's own test agreeing
  on every colour; 3 without a town; on 46 colours the first hero in object order is not the type
  order's first (18 of fixed types).
- **Sources** (§4): VCMI 1.7.5's `initStartingBonus`, its free-form handicap and its weekly AI
  bonus; the wiki's Handicap and Difficulty level pages; D-91 (Random without a hero), D-92 (the
  artifact's hero), D-93 (the handicap's shape), D-94 (the computer's wood and ore compounding);
  A-65, A-66 (an Artifact bonus without a hero lost).
- **For T13b:** batch GAM-3's seven rows (§6; the harness's rows need the bonus and the hot seat's
  handicap, and two memory records), the interfaces' sketch (§7), rule groups `GAM-BON`, `GAM-HCP`,
  `GAM-DIF` (§8), eleven questions (§9).

**Verify:** docs only (no code changed; T8b's practice): `check-docs`, `check-exe-map`,
`check-lane`, `check-rules`, `check-stubs`, `check-arch`, fmt, clippy and the doc tests passed in the scoped
verify, stopped at its coverage step; CI's full verify is the record.

### Increment 3, round 1: T13b, the checkpoint, the design note, the draft and the cut (2026-12-04, `claude/lucid-ramanujan-zelyc7`)

**Baseline:** `master` 269952f (#1393, T13a's, and #1394 merged); docs only, no build. The user's
computer was not attached (no folder offered); nothing of the original data was needed. **The
checkpoint** (ADV-Q67, `QUESTIONS-ANSWERED.md`; decisions 54 to 61), two rounds before the note
and one after: the scope all three (the bonus, the handicap, the computer's factors: 54); D-91,
D-92, D-94 the reading's (55); D-93 the original's alone (56); A-65, A-66 accepted with no flag
(57); no bonus by default (58); `CLT-STUB-9`, `-10` here, `cross-lane` (59, not the
recommendation); batch GAM-3 beside the build (60); the note, the draft and the cut as written,
with the `cross-lane` changes (61). Survey question 9 the agent's call: the faction drawn at the
build.

- **Design note** `E10-design.md` §40 to §54 (Parts I to L): the setup's `bonus` and `handicap`;
  the build's per-player step (the seat's row, the bonus from the setup stream before the
  merchants, the first hero, a Random choice's faction, the handicap's start); the numbers as the
  adventure part's data (v28); the state's handicap and drawn bonus hashed when set, public in
  `PlayerView`; the day's income in the original's order with the Treasuries' interest apart
  (`town/income.rs`, `TWN-STUB-24`); the X87 arithmetic; the wire, the env, the clients, the
  experiment's spec; replay format v35; batch GAM-3; the rounds T14 to T17 and six exit criteria.
  Found while reading the engine: 16 fixture replays seat a computer (all on Normal), so the
  computer's row moves their hashes; the three `original/` replays too (the originals needed).
- **Draft** `docs/lanes/adventure/adr-drafts/0017-e10-increment-3.md` (points 1, 8, 9, 10).
- **The queue:** T13b left it; T14 to T17 queued; the inbox trimmed from 88 notes to 55 (33
  settled or informational notes to `QUEUE-ARCHIVE.md`, "moved 2026-12-04, E10 T13b").

### Increment 3, round 2: T14, the draft applied (2026-12-04, `shared/e10-t14`, `cross-lane`)

**Baseline:** `master` d5bb064 (T13b's #1399 merged); docs only. The user, after T13b: "if T14 is
small, do it now". The draft `0017-e10-increment-3.md` applied to ADR-0017 as written (point 1's
"The starting bonus and the handicap" after increment 2's paragraph; point 8's env choices; point
9's versions; point 10's day's income after "The week's economy"), its revision line, the ADR
index ("E10 increments 1 to 3, ADV-Q65 to ADV-Q67"); the draft deleted (`cross-lane`, as T9).
`docs/03-domain.md`: the starting bonus (the first hero, the drawn bonus), the handicap, the
computer's difficulty bonus. `docs/06-security.md`: increment 3's section (the choices the host's,
the handicap and the drawn bonus public without amounts, the computer by the seat's mark). The
README's and `BACKLOG.md`'s E10 rows (increment 3 refined, next the build). The lane's queue,
epic and HANDOFF in the same pull request (`cross-lane` label for the draft's deletion already).

### Increment 3, round 3: T15a, the setup's choices and the start (2026-12-04, `adventure/e10-t15a`, `cross-lane`)

**Baseline:** `master` 0a22a18 (T14 merged); the setup's baseline lost to a VM restart, CI's run
on `master` the baseline. The user's computer attached at the start: the four LODs, the
executables, the DLLs, the sounds, `H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar` and
`extracted.tar` staged (`Heroes3.exe` SHA-256 `aac39e8c…3d7d`, as before). **The cut:** the agent
proposed a split (T15a1 the versions, rows, handicap, goldens and census; T15a2 the bonus's logic);
the user chose **T15a whole**.

**Built** (design note §40 to §46, §50, §51):
- `h3-game`: `PlayerSetup::bonus` (`Option<BonusChoice>`: Artifact, Gold, Resource, Random) and
  `handicap` (`Handicap`: None, Mild, Severe), none by default; every literal elsewhere gains the
  defaults (`cross-lane`: `h3-sim`'s `tests/end.rs`, `h3-cli`'s `ai/census.rs`, the town lane's
  `town/tests.rs` and `town/tests/siege/ally.rs`, the client lane's `save/tests.rs`). The build's
  per-player step in a new `start.rs` (§41), run after the Portals' draws and before the
  merchants': each seat's row (the human row when `human`, else the computer row: GAM-RES-002
  amended, E08 decision 16 ends), the bonus (GAM-BON-001: Random by the first hero, D-91;
  GAM-BON-002: 100 × 5..10; GAM-BON-003: the faction's entry, a `Random` faction no start read
  drawn from the setup stream and kept in the pool, §43; GAM-BON-004: a treasure from the picker on
  the build's marks to the first hero by `HeroChange::AddArtifact`, nothing without one, A-66), then
  the handicap's cut of all seven amounts at 53 bits (GAM-HCP-001: `X87::int(r).times(share)`,
  `share` the 53-bit rounding of kept / 100; A-65). `Treasuries::from_rows` (each player its own
  start). `GameState::handicap`, `bonus`; the player's record keeps both.
- **The first hero** (§44): the player's hero of the pick's type for a human whose main town
  generates its hero from a fixed pick, else its lowest hero id (the setup's heroes in the map's
  object order come before the main towns' generated heroes). No first hero is kept.
- `h3-adventure` (part **v28**, §45): the rows' `computer_gold` (numerator, denominator; default
  [1, 1]), `computer_quarter` (resources), `computer_sevenths` (0 to 7), read from T15b;
  `[params.start]` (`StartParams`: the gold resource, unit, bounds, the artifact's class, the two
  shares; optional: none gives no bonus and cuts nothing); `[[bonus_resource]]` per faction
  (`BonusResource`; `AdventureCompileError::BonusResource`). The base pack's numbers with their
  sources; the AB pack's Conflux. `AdventureState::draw_start_artifact` beside `draw_merchants`
  (the town lane's `town/merchants.rs`, `cross-lane`: the marks are that block's).
- **The state hash** (§46, the agent's call): v45 extended, an unset player's encoding unchanged
  (T10c's precedent): the byte after a player's defeat, which held the days without a town's
  presence, gains bit 1 a handicap and bit 2 a drawn bonus, each value after the days.
- **Replay format v35** (§50): `PlayerChoices::bonus`, `handicap`, set over the import by
  `Replay::setup`; the file's `[[players]]` `bonus = "artifact" | "gold" | "resource" | "random"`,
  `handicap = "mild" | "severe"`, absent for none.
- **Rules and quirks:** GAM-RES-002 amended; GAM-BON-001 to -004, GAM-HCP-001 written
  (`implemented`; batch GAM-3 verifies them at T16); `ADV-QUIRK-69` (A-65) and `-70` (A-66).

**Tests:** `h3-game`'s `tests/start.rs` (15: each seat's row, a part without the parameters, the
gold's range, the resource's range and a Random faction drawn and kept, a player without a faction
or an entry, the treasure on the first hero and before the merchants' first, the first placed not
the list's first, a human's pick at a generating main town, Artifact without a hero, Random's kinds
with and without a hero, the handicap after the bonus, the shares' bits, A-65's amounts, the 53-bit
property, the hash only when set); `h3-adventure`'s `ruleset/tests/start.rs` (5: the compile, every
number moving the part's hash, each check); `h3-pack-adventure`'s original packs' numbers;
`h3-files`' players' choices round trip with the bonus and the handicap (verified on
`e09-towns-36`).

**Goldens:** all 163 adventure replays re-recorded from their own setups, seeds and commands with
a throwaway test (format and part hash on every one); the 16 computer-seat goldens (the goal and
loss maps, `teams-conquest-s1`) and the three `original/` replays moved their hashes too (the
computer row), every command accepted; `golden_adventure_replays_reproduce_their_hashes` and
`the_shipped_maps_replays_end_with_reds_seven_days` pass with the originals staged. The bot reports
moved only their adventure hash (`cross-lane`: `python/`).

**The census** (§44, §54; a throwaway example over the 159 shipped maps, the import and the build):
the import keeps every colour's heroes in the map's object order (742 of 742 colours); every map
builds with an Artifact bonus for every player; on all 65 colours with two or more heroes the
treasure goes to the first placed hero (18 fixed-type colours where it is not the type order's
first, 31 with a random hero, 16 the same); no placed hero starts with the Bow of the
Sharpshooter's other parts.

### Increment 3, round 4: T15b, the day's income (2026-12-04, `adventure/e10-t15b`, `cross-lane`)

**Baseline:** `master` 734b691 (T15a's #1412 merged); the setup's light gates on CI's fingerprint.
The user's computer attached at the start: the four LODs, the executables, the DLLs, the sounds,
`H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar` and `extracted.tar` staged (`Heroes3.exe` SHA-256
`aac39e8c…3d7d`, as before); the computer left during the session, nothing more needed. **The
cut:** T15b whole (the user's instruction for this session: confirm only a significantly big task's
seam; T15b is smaller than T15a).

**Built** (design note §47, §48):
- `h3-game`'s new `state/income.rs` (`scale`): for a computer (a player whose `human` is unset at
  the income: a hand-over changes it) its difficulty row's gold factor on the start's gold
  (GAM-DIF-002: trunc(fl(g × f)), f `X87::ratio` of the row's fraction), then the quarter on the
  row's resources and the sevenths on every resource but the gold (GAM-DIF-001: t = floor(7w / 4),
  s = sevenths × the income after the quarter, each spread as T div 7 + [k < T mod 7], k =
  (weekday − 1 − i) mod 7, the original's (date + 6 − i) mod 7; computed in 64 bits, saturating);
  then the handicap (GAM-HCP-002: the six r − fl(r × c), c `left_out` = the 53-bit (100 − kept) /
  100, 0.15 and 0.3 as `handicap_factors` 0x677998; the gold g × `share`, the start's double;
  A-65). `start::kept` serves both cuts. A part without `[params.start]` scales nothing (the gold
  is named there, as for the start's cut).
- `GameState::day_income`: the sources as before, then `scale` with the seat's row, handicap and
  the calendar's weekday today (the day already advanced at the income, as the original's
  `new_day`), then the Treasuries' interest outside both (TD-33). Its readers (the day's start,
  the Thieves' Guild's row, the computer's turn start and trades) take the scaled income.
- The town lane's `town/income.rs` (`cross-lane`, E10 decision 61): `add_income` returns the
  Treasuries' gold apart (index, sum) instead of adding it; the Ponds' resource stays inside.
  `TWN-STUB-24` lifted (registry entry removed; TWN-TRS-001's text amended).
- **The reading re-checked** at 0x4B8E4F to 0x4B9060 (`scripts/exe.py fn`): the quarter's
  (7w + 3·[w < 0]) sar 2 and the magic division by 7, the offsets 6 and 4, the sevenths' (date − i
  + 6) mod 7; the doubles' bits read from the executable (0x677998 0.15 and 0.3; 0x63BA08 0.75,
  0x63E698 1.25, 0x63B8D8 1.5; 0x63E690 0.85, 0x63E688 0.7).
- **Rules and quirks:** GAM-HCP-002, GAM-DIF-001, -002 written (`implemented`; batch GAM-3's rows
  GAM-3-4 to -6 verify them at T16); GAM-RES-003 amended; `ADV-QUIRK-69` gains the day's gold.

**Tests:** `h3-game`'s `tests/income.rs` (11): a core with the original's seven resources in its
order, red's town a silo of 6 wood and 6 ore and a Treasury: row GAM-3-6 day by day through the
day's start (wood 11, 11, 10, 9, 9, 9, 9 and ore 9, 9, 11, 11, 10, 9, 9 by the weekday, 68 each a
week; gold 750 and the Treasury's tenth outside on day 8), the gold by each difficulty and a human
whole, Expert's day, a hand-over read the next day (and by `day_income`'s projection), Mild and
Severe through a week with the Treasury uncut, a handicapped Impossible computer, A-65's day sums,
the doubles' bits, saturation and a part without the start's parameters; three properties (the
products equal the exact rational ones; a week's raise sums to its quarter and sevenths, the
compounded wood and ore at least the added sum; a cut income never above the uncut).

**Measured** (skill `homm3-bench-regression`, right after the first build, `master` in
`target/wt-master` in the same sandbox): `day-start-xl-144` 1 486 444 Ir against `master`'s
1 484 082 (+0.16 %), `day-start-towns-36` 3 167 045 against 3 165 177 (+0.06 %); per function
`GameState::day_income` +282 and +896 Ir (`scale` inlined), `town::add_income` −1 384 on the
towns' map, the rest the allocator. Inside the gate and the stored baselines: none re-baselined.

**Goldens:** the three `original/` replays (Easy, computer seats: the gold factor 3/4) re-recorded
from their own commands with a throwaway test (checkpoints and final hashes only);
`golden_adventure_replays_reproduce_their_hashes` (every other golden unchanged: their computers
play Normal) and `the_shipped_maps_replays_end_with_reds_seven_days` pass with the originals
staged. The bot reports unchanged (their seats human, the part unchanged).

### Increment 3, round 5: T15c, the views, the wire and the readers (2026-12-05, `adventure/e10-t15c`, `cross-lane`)

**Baseline:** `master` 1d3d636 (T15b's #1421 merged). The user's computer attached at the start:
the four LODs, the executables, the DLLs, `maps.tar` and `extracted.tar` staged (`Heroes3.exe`
SHA-256 `aac39e8c…3d7d`, as before); it left mid-session, nothing more needed. The setup's full
baseline was stopped in its coverage step (two CPUs, 45 minutes in); CI's run on `master` is the
record: its coverage job failed on the server lane's timing test
`tests::clock::a_spectator_watches_a_timed_game_through_a_restart_to_a_stalled_battles_void`
(`clock.rs`:810, a `None` turn under instrumentation; no file of this task's), re-run once. **The
cut:** the agent proposed T15c1 (the views, the wire, the goldens, the notes) and T15c2 (the
clients, the experiment); the user: T15c whole.

**Built** (design note §46's views, §49, §50):
- **The views:** `PlayerView::handicap` (`Handicap`) and `bonus` (`Option<Bonus>`, the drawn kind),
  from `GameState::handicap` and `bonus`, public (GAM-HCP-001, GAM-BON-001: the original's in-play
  scenario information shows every colour's; the amounts not told). No event (set at the build).
- **The wire** (`h3-protocol`, `cross-lane`): protocol **v110**, `wire::game::Player::handicap`
  (`Handicap`: `None`, `Mild`, `Severe`) and `bonus` (`Option<StartBonus>`: `Artifact`, `Gold`,
  `Resource`), mapped by `handicap_wire` and `start_bonus`; a fold keeps them. Tests: the round
  trip with each value (`each_handicap_and_drawn_bonus_maps_back_and_round_trips`), the JSON form.
- **The env** (`h3-sim`, the AI lane's): no change; `AdventureEnv` takes a seat's bonus and
  handicap with its setup (none by default); its inbox told.
- **The clients** (`cross-lane`, decision 59; E27 §46.3 and the client lane's `TRAPS.md` read):
  `h3_client::begin::setup` sets every colour's `PlayerSetup::bonus` (`bonus_choice` of its
  record's `Bonus`) and `handicap` (`handicap`: 0 none, 1 mild, any other severe, as
  `new_game_heroes` 0x4C03B1), a computer's colour too (its record's Random, as the original's
  per-colour loop gives every colour its record's choice); `CLT-STUB-9`, `-10` lifted (the
  registry's commented entries removed, the markers gone). `Game`'s `bonuses` and `handicaps`
  stay for the save's `[save]` table (the load's screen); the engine's own ride in the replay's
  choices (format v35), which a load sets with `Replay::setup` (an older save: none, decision 58).
  Tests: `the_records_bonuses_and_handicaps_reach_the_setup`, `the_recipes_begins_validate`
  extended (Arrogance staged: Red's Gold, the computers' Random).
- **`h3-experiment`'s spec** (`cross-lane`, as decision 42): `[[map.start]]` (`colour`, `bonus`,
  `handicap`, at least one; a known colour that plays, named once): the template's "Starting
  options" line (the advanced options; a handicap in a hot seat only); the map unchanged.
  `docs/experiments/README.md` documents it.
- **The goldens' tooling:** `PlayerChoices::set_over` (`h3-sim`'s `replay.rs`, the lane's): what
  `Replay::setup` did, shared with `h3 adventure run --script` of a replay file, which now keeps
  the replay's own players' choices (`read_script_choices`, `ScriptOptions::players`; a text
  script the import's), so a golden with choices re-records with them. The server lane's golden
  helper (`h3-protocol`'s `game_fold.rs` `golden`, `one`) builds with `Replay::setup` (it took the
  import at the replay's difficulty, which held only while no golden chose anything).

**The fixture map** `e10-start-36.h3m` (`h3-map`'s `tests/start_map.rs`, the writer): Red (human,
Castle) a Castle, a Sawmill, an Ore Pit, Valeska (type 1) placed before Orrin (type 0, the list's
first); Blue (human, any faction: Random) a random town and no hero; Tan (the computer's, Tower) a
Tower, a Sawmill, an Ore Pit and a Crystal Cavern and no hero. Its tests: the import's players and
choices, the build's bonuses (the Artifact on Valeska, Blue's resource of its drawn faction, Tan's
Artifact nothing, Blue's Random never the Artifact), and Tan's week on each difficulty
(`the_computers_week_on_each_difficulty`: gold 375, 500, 625, 750 a day; wood, ore and crystal
14, 14, 7 a week on Easy and Normal, 20, 20, 8 on Expert, 21, 21, 9 on Impossible).

**Goldens** (six new, 166 in all; the server lane's three counts bumped, `cross-lane`):
`start-bonuses-s6` (one day: Red's Artifact on Valeska, Blue's Resource 5 crystal of Rampart
drawn, Tan's Random drawn Gold), `start-random-s3` (one day: Red's Random the Artifact, Blue's a
resource, Tan's Artifact nothing), `start-handicaps-s1` (a week: Red Gold and Mild, Blue Resource
and Severe), `start-computer-easy-s1`, `-expert-s1`, `-impossible-s1` (a week each); recorded
from a script of End Turns, the choices set in the file's `[[players]]` and re-recorded from it
(seeds by a throwaway test of the draws). Every other golden unchanged; the bot reports unchanged.

**Not measured:** no hot path changed (the views' two fields, the begin's setup).

### Increment 3, round 6: T16, batch GAM-3 (2026-12-05, `adventure/e10-t16`, `cross-lane`)

**Baseline:** `master` 58deedf (T15c's #1434 merged; CI's run on it in progress at the start, the
setup's duplicate full run stopped, the skill's rule). The user's computer was connected at the
start: the 58 files of the Wine set staged (every SHA-256 equal to `staged-sums-2026-11-25.txt`),
the saves and the `sod-install` texts; the PC was not needed after that. Wine and the harness set
up by `clients/capture/setup.sh`. **The user (decision 62)**, asked at the start with the cut into
the start (T16a, rows 1 to 4) and the income (T16b, rows 5 to 7): T16 whole, by workers.

- **Two workers, one after the other** (the runner kept their reports and scored): the first built
  the harness's additions and ran parts 3a to 3d (rows GAM-3-1 to -5; 75 minutes), the second part
  3e (rows 6, 7; 13 minutes, no harness change). No variant: rows 1 and 3 on the shipped Rebellion
  and Arrogance themselves. Part 3e's computer holds eight placed heroes (the most a player may
  have), so a Tavern built on day 1 hires none with Estates or a gold specialty before the reads.
- **The outcome** (survey `E10-bonus.md` §6.1): **every row as read.** D-91 (24 games without a
  hero on Random: 9 Gold, 15 Resource, no Artifact), D-92 (the treasure on the first placed hero,
  its first worn position), A-66 (`ADV-QUIRK-70`: Artifact kept across the map change, nothing
  given, the drawn bonus Artifact), D-93 and A-65 (`ADV-QUIRK-69`: Severe's 20 900 → 14 629, 20 800
  → 14 559, a day's 2 850 → 1 994; Mild's 85 %; the six resources' cut), D-94 (Impossible's wood
  and ore compounded, 68 a week each, by weekday 11, 11, 10, 9, 9, 9, 9 and 9, 9, 11, 11, 10, 9,
  9), the gold factors 375, 625, 750 on a town's 500. Not predicted: the computer's chosen faction
  record (+0x1F6B0) is the scenario's drawn town when the map gives it no main town (§1.3's reading;
  nothing for the engine).
- **Rules `verified`** with the results as sources: GAM-BON-001 to -004, GAM-HCP-001, -002,
  GAM-DIF-001, -002, GAM-RES-002. The ledger's `ADV-QUIRK-69` and `-70` cite their rows.
- **The harness** (`clients/capture/`, common): each colour's bonus and the hot seat's handicap
  pressed from a recipe's `start` or the spec's `[[map.start]]`, each click checked to change only
  its colour's record, the choices checked before Begin and the handicaps after it; `pick` (maps
  selected in the scenario list in turn, each confirmed in memory by name); `maps` (shipped maps
  copied into the run's `Maps/`, the template built from the recipe, the map's opening boxes
  closed); a `read = true` step; the reads `start:chosen`, `start:<colour>[:part]` (the drawn
  bonus, the handicap, the chosen faction, the first hero), `resources:<colour>`,
  `hero_list:<colour>`; the README's paragraph; 8 new unit tests (91 pass). A trap added to the
  README: `compare` keys a record by its label up to the first colon (so the labels hold none);
  the fresh sandbox needed the disk check's ballast (the README's "Traps").
- **Index row:** `docs/experiments/README.md`'s batch table (the battle lane's file, `cross-lane`).

### Increment 3, round 7: T17, the audit; increment 3 and E10 closed (2026-12-05, `adventure/e10-t17`, `shared/e10-t17`)

One session, the user present at the start. Starting point: `master` 3c28f68 (T16's #1435 merged
as the session began; its engine code `c21a2e18…` verified by CI on 58deedf, so the setup's
duplicate baseline was stopped). The user's computer was connected: 12 originals staged (the four
LODs, `Heroes3.exe`, the five DLLs, `maps.tar`, `extracted.tar`; `Heroes3.exe` SHA-256
`aac39e8c…3d7d`, as before). **At its start** (the user): T17 whole, a fix of a few lines inside
it, a bigger one its own task (decision 63); after E10 the inbox's fixes before E12's refinement
(decision 64). The rules' tests were listed by a script over the `covers:` markers.

**The audit of increment 3's exit criteria** (design note §53), on the branch's code:

1. **The setup's choices, none by default.** `PlayerSetup::bonus` and `handicap` (`None`,
   `Handicap::None`); the import leaves both (`h3_map::import`, decision 58), as every
   `PlayerSetup` literal does; the replay file writes them only when set and reads none from an
   older file (`h3-files`' `the_players_choices_round_trip_through_the_file`: each kind and
   level, none, a file without `[[players]]`); every golden replay recorded before format v35
   verifies (the determinism gate; the three `original/` with the originals staged).
   **Gap closed:** §50's first property was not built. `h3-game`'s
   `without_a_choice_the_starts_parameters_change_nothing` (48 random setups: the seed, the
   difficulty, each seat human or a computer): with no choice, the start's parameters against a
   part without them give the same state hash at the build and after each of 1 to 9 days, a
   week's start included; with a handicap set it fails (checked once by hand). **Holds.**
2. **The build.** `tests/start.rs`: `each_seat_starts_with_its_row` (GAM-RES-002 amended),
   `random_draws_every_kind_with_a_hero_and_gold_or_resource_without` (GAM-BON-001, D-91),
   `the_bonus_gold_adds_a_hundred_times_five_to_ten` (GAM-BON-002),
   `the_bonus_resource_adds_the_factions_draw` and the two Random factions' (GAM-BON-003, §43),
   `the_bonus_artifact_is_a_treasure_on_the_first_hero_marked_before_the_merchants`,
   `the_first_hero_is_the_first_placed_not_the_lists_first`,
   `a_human_picks_hero_at_a_generating_main_town_is_its_first` (D-92),
   `an_artifact_bonus_without_a_hero_gives_nothing_and_stays_artifact` (A-66, `ADV-QUIRK-70`),
   `a_draw_that_finds_no_artifact_gives_nothing` (GAM-BON-004),
   `a_handicap_keeps_85_or_70_percent_of_each_amount_after_the_bonus` (GAM-HCP-001); `h3-map`'s
   `the_start_map_is_committed_as_written` and the goldens `start-bonuses-s6`, `start-random-s3`,
   `start-handicaps-s1`; T15a's census (the import keeps 742 of 742 colours' heroes in object
   order, the treasure on the first placed hero of all 65 colours with two or more, no shipped
   hero starting with the Bow of the Sharpshooter's other parts); batch rows GAM-3-1 to -4.
   **Holds.**
3. **The day's income.** `tests/income.rs`:
   `an_impossible_computer_s_wood_and_ore_follow_the_week_as_row_gam_3_6` (GAM-DIF-001, -002,
   D-94; the Treasury's tenth outside), `a_computer_s_gold_is_its_difficulty_s_share_and_a_human_s_whole`,
   `a_hand_over_makes_the_colour_s_income_a_computer_s_from_the_next_day`,
   `the_handicap_cuts_each_day_s_resources_and_gold_but_not_the_treasury` (GAM-HCP-002, TD-33),
   the properties `a_week_s_raise_sums_to_its_quarter_and_sevenths` and
   `a_handicapped_income_never_exceeds_the_same_without`; `h3-map`'s
   `the_computers_week_on_each_difficulty` and the goldens `start-computer-easy-s1`, `-expert-s1`,
   `-impossible-s1`; the town lane's `town::add_income` returns the Treasuries apart
   (`TWN-STUB-24` lifted); rows GAM-3-5 to -7. As built, a part without `[params.start]` scales
   nothing (`the_factors_saturate_and_a_part_without_the_start_s_parameters_scales_nothing`).
   **Holds.**
4. **The arithmetic.** `the_shares_are_the_originals_doubles`,
   `the_left_out_shares_are_the_originals_doubles`, `the_computer_s_gold_factors_are_the_originals_doubles`
   (each against the executable's bits), `severes_share_truncates_one_below_seventy_percent_for_some_amounts`,
   `severes_day_gold_truncates_one_below_seventy_percent_for_some_sums` (A-65, `ADV-QUIRK-69`),
   the properties `the_handicaps_cut_equals_the_53_bit_product` and
   `the_factors_equal_the_exact_rational_products`; rows GAM-3-4 and -5 (20 900 → 14 629, one
   below 70 %). **Holds.**
5. **Public, on the wire, chosen by the readers.** `every_viewer_sees_each_players_handicap_and_drawn_bonus`
   (`PlayerView::handicap`, `bonus`); `h3-protocol`'s
   `each_handicap_and_drawn_bonus_maps_back_and_round_trips` (protocol v110); the clients' begin
   (`h3-client`'s `the_records_bonuses_and_handicaps_reach_the_setup`; `CLT-STUB-9`, `-10` gone
   from `docs/stubs.toml`); `h3-experiment`'s `the_colours_starting_options_reach_the_template_only`
   (`[[map.start]]`); the env by construction (`AdventureEnv::new` and every reset build from its
   `GameSetup`, so a seat's choices are the setup's; the encodings unchanged, the AI lane told at
   T15c). **Holds.**
6. **Ids, sources, tests; the gates; batch GAM-3.** GAM-BON-001 to -004, GAM-HCP-001, -002,
   GAM-DIF-001, -002 and the amended GAM-RES-002, -003 each with sources (the reading, the wiki
   and VCMI where they speak, batch GAM-3) and tests (2 to 12 `covers:` markers each), all ten
   `verified` (T16); `ADV-QUIRK-69`, `-70` in the ledger; `TWN-STUB-24`, `CLT-STUB-9`, `-10`
   lifted; `check-rules` passes. Two stale catalog pointers fixed: GAM-RES-003's "none is
   defeated before E10" (a defeated player has none since T4) and GAM-RES-004's "a computer
   player's bonus and the handicap (E10)" (now GAM-DIF-001, -002, GAM-HCP-002). The bench: T15b's
   measurement inside the gate, CI's bench job green on `master` since. The gates: the verify
   below. **Holds.**

§54's risks all settled: the three `original/` replays re-recorded (T15a, T15b), the import's hero
order checked (the census), no combination completed at a shipped start. No residual.

**Increment 3 closed and E10 with it:** increment 3's scope (the sketch's item 3), decisions 53 to
64 and the task list moved to `E10-archive.md`; the design note stays in `E10-design.md` (§40 to
§54); the epic file says done (as E08's at T145).

**The `shared/` task** (`shared/e10-t17`): ADR-0017 points 1, 8, 9 and 10 as built (the first hero
by the lowest hero id, a refused give, the Random faction kept; the env's setup; the versions:
game state hash v45 extended, part v28, replay format v35, protocol v110; the day's income gated
by the start's parameters, the town paragraph's stale "wait") and its history line;
`docs/06-security.md`'s increment 3 section as built; the README's E10 row (3 of 3, done) and E13's
note; `docs/BACKLOG.md`'s E10 and E13 rows and the ordering note.

**The queue:** T17 left it. Decision 64: the inbox's fixes **F1** (`h3-map`'s play property, three
seeds), **F2** (its view property, four seeds), **F3** (`h3-adventure`'s reach property, one seed),
**F4** (MCL-Q88: the path to any reachable tile, with each step's day) and **F5** (MCL-Q87: the walk
as one command, streamed and cancellable), each cut with the user at its start; then E12's
refinement. The inbox trimmed: the notes settled by E10 (the market's recipients, T4; the shell's
needs, increments 1 to 3; the starting bonus's Artifact without a hero, A-66), by E31 T4c (the
battle sides' leave question), the reviews of merged changes with nothing to do and the
informational notes moved to `QUEUE-ARCHIVE.md`; the property seeds' notes taken into F1 to F3.

**Verify** (`--scope adventure --summary --with-original-data`, the branch's code): every step
passed (test 387 s, determinism 553 s, bench-check 784 s, original-data 54 s: the three
`original/` replays and the shipped maps' checks) but coverage: 20 regions of `h3-adventure`,
`h3-game` and `h3-heroes`, none touched by T17, never executed by the scope's crates' tests. Since
2026-12-04 the gate runs only the logic crates' and the `coverage_tests` adapters' tests, and
`cargo llvm-cov test -p h3-protocol` executes all 20 (`h3-protocol`, a logic crate, is the server
lane's): CI's full coverage covers them, the scoped gate cannot. A trap in `TRAPS.md`; the lane's
own tests for them an inbox note.

