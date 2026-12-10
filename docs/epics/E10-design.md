# E10 design notes: increment 1 (the teams and the game's end), increment 2 (the conditions and the score) and increment 3 (the starting bonus and the handicap)

Increment 1's note is §1 to §21 (Parts A to D); increment 2's is §22 to §39 (Parts E to H, from
"Increment 2" below); increment 3's §40 to §54 (Parts I to L, from "Increment 3"). The code cites
each as "increment N's design note §M".

Written by T1b (2026-11-27; E10 decisions 4, 5, 7 and the checkpoint's 9 to 19). The code cites it
as "increment 1's design note §M". Inputs: the survey `docs/rules/surveys/E10-teams.md` ("survey
§N" below), ADR-0016, ADR-0017, ADR-0028 (point 6, the town commands). Drafts:
`docs/lanes/adventure/adr-drafts/` `0016-e10-increment-1.md` (points 1, 4, 5, 6),
`0017-e10-increment-1.md` (points 1, 2, 3, 6, 8, 9) and `0028-e10-increment-1.md` (point 6: an
ally's town, `cross-lane`, decision 17). ADR-0015 needs none (no crate, no dependency).

**The checkpoint's answers** (ADV-Q65, the user at T1b's start; decisions 9 to 18): T1b whole (9);
the build teams first, then the end, then the hand-over and the hand-overs, the batch and the audit
(10); the check at the original's moments (11, D-80); the warnings' boxes as the original's, A-55
and A-56 accepted (12); no check at the first turn's start, A-57 accepted (13); the original's end
once no human is left, the result naming the team left when the players left are one team (14,
D-84); a removed player's colour handed to the computer player, as the original's network drop,
and increment 1 builds the engine's half (15, D-83; D-81 moot); the allies' gifts give-only into
empty places (16, D-82); an ally's town built by this lane, `cross-lane` (17); batch GAM-1 before
the build's last round (18). After the note: the cut, the drafts and the agent's calls as written
(19, §20).

## Part A — the teams

### 1. The setup and the import (GAM-TEM-001; map import v30)

- `PlayerSetup` gains `team: u8`. `h3_map::import` sets it from `Teams::of_player[colour]` when
  the map has teams (`RawMap::teams`), else the player's index (every colour its own team, E10
  decision 2). The census (survey §1): every map's codes are dense below its `count` over the
  playable colours, so a team is an index `0..teams` either way.
- `GameState::new` checks the teams (*agent's call*): every team below the player count and every
  team below the highest one used held by a player, else `GameSetupError::Team` (a setup the
  increment cannot represent, as the other checks). No team changes during play: no diplomacy
  (decision 2; survey §6, no code writes the bytes). *As built (T3a):* the adventure checks them
  (`SetupError::Team`, the game's `GameSetupError::Adventure`): it indexes its explored layers by
  team, so the check sits where the layers are made, and the game needs none of its own.
- The writer and `h3-experiment` keep their `teams` field (E08 T89a); the import's version moves
  because `GameSetup` now carries what it dropped (map import v30).

### 2. The state: the team in the game and the adventure (`allied` by state)

- `h3-game`'s `PlayerState` holds the team (copied from the setup, hashed with the player).
- `h3-adventure` holds the teams by player in its **static part** (ADR-0016 point 1: never
  changed, shared by forks, hashed once). `h3_adventure::allied(a, b)` (`state/economy.rs`, "the
  player alone until E10") becomes `AdventureState::allied(&self, a, b)`: same team, a player with
  itself included (`players_same_team` 0x5296D0). Every one of the 22 sites (survey §7) passes the
  state; the game's sites (`garrisons.rs`, `town/view.rs`, `computer/start.rs`) call it through
  the adventure state they hold. The adventure's own "same player" tests that the original makes
  team tests move too: the meeting (`state.rs`' `Meets::Hero`'s owner test, `jumps.rs`' exit
  holding an own hero; §5) and the teleporters' exits (`teleport_exit_draw` 0x4CDB80, survey §6).
- The 72 places that name E10 as the place teams or the end arrive (survey §7; `git grep -n E10
  crates`) are swept by the task that builds their rule: each comment rewritten or its code
  changed (T3a the teams', T4a the defeat's); none left naming E10 for increment 1's facts.
- Measured at T3a's first build (`homm3-bench-regression`): `allied` sits in the step and the
  garrisons' passage (the reach); a table read per call instead of an equality.

### 3. The fog per team (GAM-TEM-002, amends ADV-FOG-003; adventure state hash v31)

Every reveal goes to the player and every player of its team, the Cover of Darkness hides from
every team but the owner's (survey §6, "The fog"). With fixed teams the members' explored layers
are always equal, so the adventure keeps **one explored layer per team** (`explored: Vec<BitGrid>`
by team, not by player; *agent's call*): a reveal writes it once, a viewer reads its team's. Every
reveal ADR-0016 point 5 lists (a step's, a placement's, a flag's, a town's, a jump's, the door's,
the Cartographer's, `strict-fixed`'s new-day reveal, the failed casts' tiles) is its team's; the
fringe is the team's. A defeated player's layer is its team's and stays.

### 4. What allies share on the map (the rules that name the team keep their rules)

The rules that already say "the team" (ADV-VIS-006, ADV-BON-009, ADV-OWN-001, ADV-DWL-004,
ADV-GAR-003, -004, ADV-SHY-003, ADV-MIN-002, ADV-BNK-003, ADV-TEL-003; survey §12) lose their
"the player alone until E10" and are re-tested with allies on batch E10's map (E08 T89a's
`teams`): an ally's mine, Lighthouse, dwelling, Shipyard or garrison is not flagged; a mine's
Leave Guards is the owner's alone; an ally's dwelling opens the hire dialog **read-only**, `Close`
alone (batch E10's E10-6; ADR-0017 point 6 already says it; built by E10 T3b1: whatever its
levels, nothing free, the original's 0x4ABAC4 read; the flag not stored but read from the
source's owner, `AdventureState::hire_read_only`, so no hash moved and the wire's `Hire`, which
the clients build, gains no field: a viewer reads it from the dwelling's owner); an ally's
Shipyard offers its boat; a garrison of the team is exchanged and
passed short of the destination without a visit (`step_garrison_pass` 0x48154B); a visit's marks
(the tiles' visited bits, the kinds, the banks', the obelisks') are the team's; a monolith's exit
holding a hero of the team is no candidate. **Not shared** (survey §6): treasuries, the border
gates' keys, the turn, a town's recruitment and buildings.

### 5. The meeting of an ally's hero (GAM-TEM-003, amends GAM-MET-001, GAM-DEC-003; decision 16)

- A step toward a hero of the team meets it (`visit_hero` 0x4A2800); an enemy's is a battle as
  before (GAM-BAT-004), in a town the town's visit (TWN-VIS-002). The adventure's outcome names the
  `Meeting` as for an own hero; the Scholar's teaching runs as between one's own (HER-SPL-007: both
  heroes learn, `meeting_scholar` 0x4A2940).
- The game opens the meeting as the **visitor's owner's** decision (GAM-DEC-001; `MeetingOpened`
  to it alone). While it is open, the management commands act on the visitor's own hero as today;
  onto the ally's hero only **gifts**: a stack moved into an **empty slot** of the ally's army
  (`swap_army_move` 0x5B0DA0: no merge, no swap; the visitor's last stack stays, ADV-ARM-002), an
  artifact moved into an **empty place** or the backpack (`swap_worn_click` 0x5AF590,
  `swap_backpack_click` 0x5AF990). Nothing is taken from the ally's hero and none of its own
  settings changes (formation, flag, assembly, a split on its army): each such command is a typed
  refusal (`GameCommandError::AllyHero`, *agent's call* for the name), changing nothing.
- The ally is told its hero's changes as its own (`StackChanged`, `HeroChanged` to the owner), not
  the meeting. The system actor's default answer stays `Close`.
- **As built (E10 T3b1, 2026-11-28):** the user's call at T3b's start (decision 20): while the
  meeting is open the visitor's owner sees the ally's hero's details whole and its army, as the
  exchange screen's other hero (`HeroInfo::details` and the new `HeroInfo::army`); after
  `MeetingOpened` the hero is told part by part (`GameEvent::MeetingPartSeen`, `MeetingPart`:
  the head, the stacks, the skills, the worn artifacts, the backpack's, the spells: the events
  are `Copy`, as the hire's parts); each gift's change is told to the visitor's owner too; the
  close ends the view. *Agent's calls:* the adventure holds the ally's hero as a bar not the
  player's (`Held::Ally`, a command's target only), so the one owner rule (ADV-GAR-003) makes a
  gift an empty slot's and a split into one a gift (the original's split dialog not read); the
  game's `check_gift` refuses the rest with `AllyHero(hero)` before the adventure;
  `docs/06-security.md`'s line on the view waits for T7's `shared/` amendments. Protocol v89
  (`h3-protocol`, `cross-lane`); no state hash moved (the decision holds nothing new).

### 6. The views for the team (GAM-TEM-004, amends ADV-FOG-006, ADV-GAR-006, the town's view)

A viewer sees a hero of its team at the popup's top level (`hero_popup` 0x416590, 0x4166BB: level
2, the exact army, as Visions 2), a town of its team at level 3 (`town_popup_level` 0x416E63) and
a garrison of its team at level 3 (`garrison_popup` 0x416F80); a mine of its team names its
resource (`mine_hint_text` 0x40D670). The owner's own facts stay the owner's (a hero's details,
a town's buildings outside a visit, the treasury). Each `PlayerView` (public) gains its `team`.
*As built (T3b2):* towns, garrisons and mines were at the team's level since T3a; an ally's hero's
army in `HeroInfo::army` (`observe`, `reveal`), each change told to the ally after the command
(`HeroStackSeen`, a diff taken only when some player has an ally); the team's knowledge with it
(ADV-VIS-006: the 12 callers of 0x4FBF90 read; the Corpse's, Lean To's, Spring's and
University's the player's own; `ObjectKnown` part by part to each ally learning anew; `Find::team`,
adventure ruleset part v27). Protocol v91 (E09 T59b2 took v90).

### 7. An ally's town (the town lane's code, `cross-lane`; decision 17, `TWN-STUB-21`)

The town modules (`src/town*` of `h3-adventure`, `h3-game`, `h3-map`; `h3-towns`) are the town
lane's (`lanes.toml`); the user consented to this lane building them in `cross-lane` pull
requests (decision 17), the town lane's inbox told at each.

- **Entering:** a step onto a gate of a town of the team is no siege and enters it (TWN-VIS-001
  reads `allied` already); its guild teaches the visitor its spells as an own town's (0x5BE030;
  `guild.rs`' "an ally's visitor of the town still takes what the owner's opening gives"), and its
  buildings are told to the visitor's player at that visit (ADR-0016 point 6, built for allies now).
- **The trades** (`TWN-STUB-21` lifted): the window's hero at an ally's town is the visitor, its
  player the actor: the Marketplace's window, the Artifact Merchants and the Freelancer's Guild at
  the **current player's** count (TD-29, batch TWN-6's TWN-6-2: an ally's town counts the visitor's
  player's Marketplaces, `TWN-QUIRK-17`'s at least 1), the University, the Skeleton Transformer and
  the Blacksmith (E09 T59) as at an own town. **Building and recruiting stay the owner's** (TD-11:
  the build dialog's owner test 0x5D5AE2; the hire sells nothing to an ally's visitor): typed
  refusals as today (`NotOwner`).
- **The siege of an ally's visitor** (ADR-0016 point 4: "a typed refusal, a stub until E10"):
  another team's step onto the gate of a town whose visitor is the owner's ally. Its original rule
  (is the garrison merged into the ally's army, TD-7, and whose side is it) is **read at T3c's
  start** (`town_visit` 0x4AAFD0 with `town_defended` 0x5BDFE0; survey `E09-towns.md` §7.2, §9.2)
  and checked by batch GAM-1's row 8 (§19). **As read and built (T3c1, 2026-11-30; decision 22;
  survey §6.1):** the garrison merges into the ally's hero's army as into an own visitor's
  (TD-7), and the siege is the **town owner's side** (`town_visit` passes the town's owner,
  0x4AB319; `battle_side_setup` 0x4639F0 side 1's player): its seat, funds, human flag and
  colour; the hero's own facts stay its owner's (the merge's slots, the battle's changes, the
  levels, the loss: `hero_level_up` 0x4DA720 reads its +0x22). VCMI keeps the hero's owner's side.
  *Agent's call:* a visitor of another team than the town owner's (a map's placement alone)
  defends on its own side. `h3_game`'s `town::defending_side` (the seat in `start_battle`), the
  heroes' owners in `end_battle`; no hash, no wire change.
- **T3c2 as planned (2026-11-30; decisions 23, 24; survey `E09-trades.md` §2.1, §2.2, §4, §5.4,
  §6.5, §7.7 read the paths, no new reading):**
  - **The access:** `player`'s town command at a town of another player is **an ally's visit**
    when the owner is `player`'s ally (`AdventureState::allied`) and the town's visitor is
    `player`'s hero (the original opens an ally's screen only at the visit); anything else of
    another player's stays `NotOwner`. Building, hiring, recruiting, the rows, the garrison, the
    guild's spell book and the tavern stay the owner's (TD-11).
  - **The window** (`TownCommand::Market`, TWN-MKT-002): at an ally's visit it opens only where
    the Artifact Merchants (Tower, Dungeon, Conflux) or the Freelancer's Guild (Stronghold) stand,
    since the Marketplace's own click tests the owner (0x5D388A) while those entries test none
    and their window reaches the resource and transfer screens (§2.2); the window's hero is the
    visitor, the trades those of an own town's window with that hero, at `player`'s count (TD-29,
    at least 1, `TWN-QUIRK-17`) and treasury.
  - **The University, the Transformer, the Blacksmith and the Ballista Yard** at an ally's visit:
    the visitor the student, the army transformed (never the ally's garrison or garrison hero:
    the original's upper-bar selection there was not read, §12; *agent's call*) and the machine's
    buyer; `player` pays. **The boat** (TWN-SHY-001): `player` builds, owns and pays (§5.4).
  - **An own town's ally visitor** (decision 24): never the window's hero, the student, the army
    or the buyer; the original's service of any visitor is fixed (no flag).
  - **The screen** (`TWN-STUB-11`, TWN-VEW-004 amended): `player` sees an ally's town's
    buildings (`TownView::buildings` whole: the sets, the available creatures, the Portal, the
    guild) while its hero is the town's visitor, told as the owner's: at the step that enters,
    at the visitor's leaving, and at every change while it stays.
  - **The listing** (`legal_commands`) lists those commands at an ally's visit as at an own town.
- **Town Portal** lists the towns of the hero's team (survey §6): written into `ADV-STUB-20`'s
  reason by T3a for E09's increment 7, which builds the spell.

## Part B — the game's end

### 8. The state of a player and of the game (game state hash v41)

- `PlayerState` gains `defeated: Option<Defeat>` (`Defeat { day: u32, why: DefeatReason }`;
  `DefeatReason::{NoHeroNoTown, DaysOut}`) and `days_without_town: Option<u8>` (the original's
  +0x3D: `None` for its −1, else 0 to 7). The `human` flag it already holds can now change (§14).
- `GameState` gains `result: Option<GameResult>` (`GameResult { winner: Option<u8>, why:
  EndReason }`, the winner a team; `EndReason::{Conquest, NoHumanLeft}`; increment 2 adds the
  conditions' reasons). *Agent's call* for every name.
- In the observation: each `PlayerView` its `team`, `defeated` and `human` (public: the kingdom
  panel's flags, survey §6); its `days_without_town` its owner's only; `GameObservation.result`
  public.

### 9. The check and its moments (GAM-END-006; decisions 11, 13)

`GameState::check_end` (*agent's call* for the name) does survey §2's eliminations in colour order,
then §12's verdict. It is idempotent and runs (survey §4.1):

1. **after every command and system command** that the game accepted, except `EndTurn` (a
   player's or the system's: its own two points stand for it): the original's 37 calls follow
   everything that can change a hero's or a town's count or an owner, and a check that finds
   nothing changes nothing;
2. **at a turn's end**, after `TurnEnded` and before that player's count-down (`next_player_turn`
   0x4C7019, 0x4C7133);
3. **at a human player's turn start** (`player_turn_start` 0x4CC831; `PlayerState::human`), before
   the turn's timed events (the days' box comes after them, 0x4CC8DA); a computer's turn start runs
   none; **the game's first turn runs none** (A-57 accepted, `ADV-QUIRK-61`: `play_run` 0x4EFC58;
   building the state checks nothing).

A days' defeat therefore lands at the first check after the seventh turn's end: the next player's
turn end, a human's turn start, or (the engine's residual, §21) the next player's first command,
where the original waits for its first checked action. The same seven turns (D-80).

### 10. Elimination and the seven days (GAM-END-001, -002)

At each check, for every player not defeated, by its heroes (on the map, a town's visitor or
garrison hero; a prisoner is nobody's) and its towns (survey §2's table):

| Heroes | Towns | Days | The check |
|---|---|---|---|
| any | ≥ 1 | any | the days cleared (`None`) |
| 0 | 0 | any | **defeated**, `NoHeroNoTown` (§11) |
| ≥ 1 | 0 | `None` | the days set to 7: `LastTownLost` (§15) |
| ≥ 1 | 0 | 0 | **defeated**, `DaysOut` (§11) |
| ≥ 1 | 0 | 1 to 7 | nothing |

**The count-down** at each turn's end of the outgoing player (point 2 of §9, after its check):
its days lowered by one when above 0 (every player's turn, a computer's too). **At its turn start**
a player with days tells `DaysLeft { player, days }` to itself (ArrayTxt 128, at 1 ArrayTxt 129;
the box is a human's, the event every player's). So: a start without a town sets 7 at the first
End Turn and shows 6 to 1 at the next turn starts; a town lost in an enemy's turn sets 7 at that
capture's check and shows 7 to 1; seven own turns either way (survey §2's timeline; `game-week`).

### 11. A defeated player (GAM-END-003; survey §3, `player_defeated` 0x4F11A0)

In the original's order, at the check: its `defeated` set (the day, the reason); its
**Shipyards, mines and Lighthouses, dwellings and garrisons neutral** (each told as
`ObjectFreed { object_type, anchor }` to the players that see it and to the old owner, *agent's
call*; a mine's guards and a garrison's army kept; ADV-OWN-004, the dwellings' town counts
following); its **heroes into the pool from the last of its list** by E09's leave
(`town::leave::leave` with `Leave::Gone`: off the map, a town's slot cleared, a boat freed
(`BoatRemoved`), one creature of the first starting stack, spell points full, artifacts kept;
`HeroRemoved` to the players that saw it); its **two tavern offers freed** (a retreated or
surrendered hero still in them goes to the pool; the original's step 1). Not touched: its
treasury, its marks, its artifacts on the map. Then:

- **Its turn**, when it is the one acting (its last hero lost in its own battle): ended at once,
  `TurnEnded` told, the group's turn going on with the others (ADR-0017 point 3, "or left the game";
  *agent's call*, batch GAM-1's row 7 checks it).
- **It leaves every loop over players** (the original's readers of the defeated bytes, game
  +0x1F636): the turn order (`next_player_turn` 0x4C70BB), the day's income (`player_daily_income`
  0x4B8B03; GAM-RES-003 to -005), the week's tavern heroes (`new_day_week_events` 0x4C8A85,
  `tavern_new_heroes`), the Thieves' Guild's rows (`thieves_guild_fill` 0x5DDDB9), the market's
  recipients (`market_window_run` 0x5EA315; ADV-MKT-004's "while nobody leaves it");
  increment 2's conditions' tests. The computer's (`ai_*`) are E31's.
- Its commands: it never acts again (`NotYourTurn`); a system command naming it is refused
  (`GameCommandError::Defeated`).

### 12. The verdict (GAM-END-004, -005; decision 14)

After the eliminations, with `left` the players not defeated (survey §4.2, the viewing human's
team read for every human at once):

1. **One team left** and a human among `left`: the game is over, `Conquest`, that team the winner
   (GENRLTXT 660 for its humans; a defeated ally is of the winning team, the clients decide what
   it shows);
2. **No human among `left`**: over, `NoHumanLeft`, the winner the one team left if `left` is one
   team (computers only: the human's screen is the original's "lost" either way), else none;
3. otherwise the game goes on.

A game **built with no human player** never ends by rule 2 (the original cannot start one): it
plays to one team (*agent's call*, for E31's computer games and an env that marks no seat).
Increment 2's special conditions come before rule 1 (the original's order) and its loss is then
overwritten by a conquest in the same check (survey §4.2).

### 13. After the end (GAM-END-007; survey §4.3)

The check that ends the game sets `result`, ends the acting players' turns (no `TurnEnded`) and
**drops every open decision** (a battle's aftermath's level-up, the capture's town: the original
shows no town screen after a capture's check; *agent's call*), then tells `GameOver { result }` to
every player. The command that ended it keeps its events up to the check. From then **every
command and system command is refused** (`GameCommandError::GameOver`, nothing changed),
`legal_commands` is empty and no day or turn advances.

### 14. The hand-over (GAM-END-008; decision 15)

`SystemCommand::HandOver { player }` (the host's alone, ADR-0017 point 2; SRV-Q29's "removing a
player"): the player's `human` cleared, `PlayerHandedOver { player }` told to every player
(GENRLTXT 470's chat line, survey §5), then the check (so the last human handed over ends the game,
§12 rule 2). Its turn, its decisions and its pieces stay as they are: the host plays the colour
from then on with its system commands (point 2's `EndTurn`, `Answer`, `Battle`) and, with E31,
the original's computer player; the battles read the cleared flag (BAT-MOR-004's human side).
Refused, changing nothing: a defeated player (`Defeated`), one already a computer
(`GameCommandError::NotHuman`, *agent's call*). No player command removes a player (the original
has no resignation; the server maps a resign or a dropped seat to it).

## Part C — events, views, the wire, the env

### 15. Events and projections (decision 12: A-55, A-56 accepted, `ADV-QUIRK-59`, `-60`)

| Event | Told to | The clients' box (the original's) |
|---|---|---|
| `LastTownLost { player }` | the player | GENRLTXT 7 only when the player is the one acting (A-55) |
| `DaysLeft { player, days }` | the player, at its turn start | ArrayTxt 128 (`days`), 129 at 1 |
| `PlayerDefeated { player, why }` | every player | 96 to itself when acting, else 6 (`NoHeroNoTown`); 8 to itself when acting, else 9 (`DaysOut`): in practice 9, its own name to itself (A-56) |
| `ObjectFreed { object_type, anchor }` | the players that see it, the old owner | none |
| `PlayerHandedOver { player }` | every player | GENRLTXT 470 |
| `GameOver { result }` | every player | GENRLTXT 660 to a winning human; the end screens (E27 M5) |

The engine tells the facts whenever they happen; A-55 and A-56 are the clients' rule (the shell's
and the map client's), accepted as the original's boxes: `ADV-QUIRK-59` (A-55) and `-60` (A-56)
record them with the box each client shows. A days' reset is no event (the town's capture tells
it; the owner's observation shows the days). *As built (T7, decision 31):* `GameOver` is the last
event of the command that ended the game, after `apply`'s tells, an `EndTurn` whose turn start's
check ended it too. `ADV-QUIRK-62` (A-58, decision 30) is the clients' as A-55 and A-56: a human
defeated in its own turn keeps its map until its End Turn after GENRLTXT 96.

### 16. The wire, the env, the server, the clients

- **Wire** (`h3-protocol`, the server lane's; the global trap "engine types on the wire",
  `cross-lane` at each task): the new events, `SystemCommand::HandOver`, the errors `AllyHero`,
  `Defeated`, `GameOver`, `NotHuman`, the observation's fields; protocol v87 at the first (E09 T58b took v86; as built: E09 T59a took v87, E09 T59b1 v88, E10 T3b1 v89, E09 T59b2 v90, E10 T3b2 v91, so T4b the next).
- **The env** (`h3-sim`, the AI lane's, `cross-lane`): `AdventureEnv`'s step reports the end
  (`result`) and each player's defeat; a defeated or ended seat is never `to_move`; the action
  encoding stays v23 (E09 T58b's; the hand-over is the host's, no player entry). The reward is E13's.
- **The server** (`h3-server`, its lane): a hosted whole game ends at `GameOver` ("never ends
  before E10" lifted there), a seat that leaves is handed over (when is the server's call), its
  turns ended by the host's clock until E31.
- **The clients:** the end screens (E27 M5: the result, each colour's defeat, why and the day),
  `MCL-STUB-4` (the map client's seven days, E24) lifted by §15's events.
- *As built (T4, T6, T7):* protocol **v92** (T4: the end's events, rejections and fields) and
  **v94** (T6a: the hand-over and `NotHuman`; v93 the battle lane's BAT-Q65 (b)); the env
  (`AdventureEnv::new`) plays by the rules: `StepResult::result` on the terminal step,
  `defeated` the step's new defeats, `truncated` the day limit alone, no defeated or ended seat to
  move; `AdventureEnv::endless()` keeps the fixture maps' long games (decision 26: its tests, the
  protocol's random plays, the server's journal measure, the bench's `--endless` workloads); the
  action encoding v26 (E09 T59b2's) and the observation unchanged. The server's policy (when a
  seat that leaves is handed over), the end screens and `MCL-STUB-4` are their lanes' (the inboxes
  told at T4 and T6).

### 17. Replays, maps, properties, benchmarks

- **Replays** (the adventure replay format v29; E09 T58b took v28; as built: E09 T59a took v29, E09 T59b1 v30, E09 T59b2 v31, so T6 the next): the word `hand-over <player>`, the game's end
  recorded and checked at the replay's end; golden replays of the three shipped
  maps that start Red without a town (Adventures of Jared Haret, Knee Deep in the Dead, Pirates!:
  defeated after seven own turns), an allied map's meeting and shared fog, a conquest and a
  no-human end; the existing ones rehashed (`homm3-rerecord-replays`).
- **Maps** (`h3-experiment`'s writer): an allied hot seat with the six rows' layouts (§19).
- **Properties:** no command is accepted after `GameOver`; a defeated player is in no loop and
  owns nothing; the team's members see the same tiles; the check is idempotent (a second call
  changes nothing); the random play's oracles (`play.rs`) know the new events.
- **Benchmarks:** the random-play workloads at their baselines (the `allied` read, §2; the check
  after every command, §9), a game played to its end baselined.
- *As built (T4, T6):* replay format **v32** (T4: `endless`, decision 26) and **v33** (T6a: the
  word `system for <p> hand-over`); the end is checked through the final hash (the game state hash
  v43 holds the defeats, the days and the result), the shipped maps' replays also by their events
  (`adventure_replays`' `the_shipped_maps_replays_end_with_reds_seven_days`). The goldens: the
  three shipped maps (`fixtures/replays/adventure/original/`, run only with the original data
  staged), `teams-conquest-s1` on a fixture map `h3_map::writer` wrote (`e10-teams-36.h3m`: the
  allies' meeting with a gift, the shared fog, Tan out after seven turns, the conquest on day 8)
  and `towns-handover-s1` (two hand-overs, the no-human end); the 44 E08 fixture replays without a
  town per player recorded `endless`. The properties in `h3-game`'s `tests/end.rs` (the check's
  idempotence, random turns and hand-overs) and `h3-map`'s `tests/end.rs` (random play to the end:
  `GameOver` last since decision 31); `random-play-end-duel-36` baselined (545 669 949 Ir).

### 18. Versions, rule ids, quirks, stubs

- **Versions:** map import v30 (§1), adventure state hash v31 (§2, §3), game state hash v41 (§2:
  the players' teams, T3a) and v42 (§8, T4a; E09 T59b1 took v42, so T4a the next), adventure replay format v29 (§17; E09 T59a took it,
  E09 T59b1 v30, E09 T59b2 v31, T6 the next); protocol v87 (E09 T59a took it; v88 E09 T59b1's; v89 E10 T3b1's, §5; v90 E09 T59b2's; v91 E10 T3b2's, §6; the
  server lane's; E09 T58b, merged after this note, took replay format v28, protocol v86 and the
  action encoding v23). The adventure ruleset part
  v27 (as built: T3b2's `Find::team`, §6); the core ruleset hash and the quirk flags stay (no flag).
- **Rule ids** (survey §12): `GAM-TEM-001` to `-004`, `GAM-END-001` to `-008`; amended: ADV-FOG-003,
  -006, ADV-GAR-006, GAM-MET-001, GAM-DEC-003, ADV-OWN-004 (built), the town lane's trades' rules
  (TWN-STUB-21's) and the siege's (TWN-VIS-002) by T3c.
- **Quirks:** `ADV-QUIRK-59` (A-55), `-60` (A-56), `-61` (A-57), accepted, no flag; written by the
  task that builds their events (T4a).
- **Stubs:** `TWN-STUB-21` and `MCL-STUB-4` lifted; `AI-STUB-18` (the computer's ally values) stays
  E31's with the teams readable; `ADV-STUB-20` gains the team list (§7). No new stub.
- *As built (T7):* map import v30, adventure state hash v31, adventure ruleset part v27, game
  state hash **v43** (T4; E09 T59b1 took v42), adventure replay format **v33**, protocol **v94**
  (above); `GAM-END-008` written by T6a; `ADV-QUIRK-62` (A-58) by T5; `TWN-STUB-21` lifted by T3c2,
  `MCL-STUB-4` the map client lane's.

## Part D — batch GAM-1 and the cut

### 19. Batch GAM-1 (survey §10, amended; decision 18)

Hot seat, Easy, on maps written by `h3-experiment` (`teams` since E08 T89a), two runs each, on the
client lane's capture harness; run **before the build's last round** (decision 18), so the
build's rounds 3 and 4 start from the readings and round 6 folds its outcome in. Rows GAM-1-1 to
-6 as survey §10, and two added:

| Row | What | Predicted | Settles |
|---|---|---|---|
| GAM-1-7 | Red and Blue humans on two teams, Tan computer: Red, without a town, loses its last hero attacking Tan's in its own turn | GENRLTXT 96, then the turn passes to Blue at once (or End Turn alone is offered) | §11's turn |
| GAM-1-8 | Red and Blue allied humans, Tan computer: Blue's hero visits Red's town (with a garrison); Tan's hero steps onto the gate | as T3c1's reading (§7): a siege, Red's garrison merged into Blue's hero's army, the defending side Red's (Red's colour, Red plays it) | §7's siege |

Rows 1 to 3 and 5 to 7 need colours started without a town or a hero: T5a checks the writer's
fields and asks the battle lane's consent for any it adds. A verdict against a reading moves its rule in round 6 (T6), before the audit.

### 20. Shared and `cross-lane` work; the building tasks; the exit criteria

**Decision 19** (the user after the note, ADV-Q65's last round): the cut, the three drafts and the
agent's calls as written.

**Shared:** T2 (`shared/`, `cross-lane`): the three drafts applied as accepted (ADR-0016 points 1,
4 to 6; ADR-0017 points 1 to 3, 6, 8, 9; ADR-0028 point 6); `docs/03-domain.md`'s terms (team, an
ally, defeated, the seven days, the game's result, a hand-over); `docs/06-security.md`'s lines (the
hand-over the host's alone, every command refused after the end, a player's days its own); the
audit's `shared/` task (T7) amends them as built with batch GAM-1's outcome. **`cross-lane`
elsewhere:** the town modules (T3a's `allied` sites in `town.rs`, `town/view.rs`; T3c whole;
decision 17), `h3-protocol` at each wire task, `h3-sim` (T6), `h3-experiment` (T5a, if a field is
needed; its consent asked there). **The inboxes:** town (decision 17, T3c's scope), server (§16,
the hand-over, protocol v87), AI (the terminal, the `human` marks and §12's rule 2, E31 plays a
handed-over colour), client (E27 M5's facts, A-55 and A-56's boxes), map client (`MCL-STUB-4`'s
events).

**The building tasks**, in rounds of one or two (each task's cut confirmed at its start):

| Round | Tasks | Content |
|---|---|---|
| 2 | **T2** | `shared/` (`cross-lane`): the drafts applied, the glossary, `docs/06-security.md` |
| 3 | **T3** | T3a: the teams in the setup and the state, `allied` by state at every site, the fog per team, §4's rules re-tested with allies, the E10 marks of the teams (§1 to §4; map import v30, adventure state hash v31), measured at once. T3b: the allies' meeting and the views (§5, §6; decision 20: T3b1 §5 with §4's read-only dwelling, T3b2 §6 with the team's knowledge). T3c (`cross-lane`): an ally's town (§7), the siege's reading first |
| 4 | **T4** | T4a: the defeat (§8 to §11: the check's moments, elimination, the seven days, a defeated player's steps and the loops; game state hash v42, as built v43 (E09 T59b1 took v42); ADV-QUIRK-59 to -61). T4b: the verdict and after the end (§12, §13), the events and the wire (§15, §16; protocol v87) |
| 5 | **T5** | Batch GAM-1: T5a its maps (§19), T5b the run on the harness, scored (needs the PC) |
| 6 | **T6** | The hand-over (§14), the env's terminal (`cross-lane`), the replay format v29, the maps, replays, properties and benchmarks (§17); batch GAM-1's outcome folded in |
| 7 | **T7** | The audit against the exit criteria; the ADR amendments as built (`shared/`); increment 1 closed; increment 2's survey queued |

*Agent's call:* the teams first (decision 10), the hot-path change measured in the first task; the
town part last in its round (another lane's files; its reading first); the end's state and check
before its events and wire, so protocol v87 moves once; the hand-over with the env and the replays,
so the replay format moves once.

**Increment 1's exit criteria:**
1. The 160 shipped maps import with their teams (51 with, 109 each colour its own); `allied` reads
   them at every site; no team changes during play (GAM-TEM-001).
2. Every reveal and hide is the team's; the members of a team see the same tiles (GAM-TEM-002).
3. An ally's hero is met with give-only gifts; an ally's ownables are not flagged, a garrison of
   the team passed, an ally's dwelling read-only; the views at the team's level; an ally's town
   entered, taught, traded at and never besieged, built and recruited by its owner alone
   (GAM-TEM-003, -004, the town lane's rules; §4 to §7).
4. A player with no hero and no town is defeated at the check; one with heroes and no town after
   seven of its own turns, a town back clearing the days; the three shipped maps without a starting
   town replayed to their seventh turn (GAM-END-001, -002).
5. A defeated player's ownables are neutral with their guards and armies, its heroes in the pool
   from the last with one creature and their artifacts, its tavern offers free; it is in no turn
   and no loop over players (GAM-END-003).
6. The game ends by conquest when one team with a human is left, and when no human is left, the
   winner the team left if one; checked at the original's moments, none at the first turn's start
   (GAM-END-004 to -006).
7. After the end every command is refused, changing nothing, and no decision is open (GAM-END-007).
8. The hand-over is the host's alone and makes the colour a computer for the battles and the
   verdict (GAM-END-008).
9. A viewer sees and is told what §8 and §15 say; the wire, the env's terminal and the replays as
   §16, §17.
10. Every new rule has its id, source and tests; the gates pass (coverage, determinism with the new
    and rehashed replays, the benchmarks at their baselines); batch GAM-1 run and scored (T5), its
    rows' rules `verified`.

### 21. Risks and open points

- **Elimination touches every loop over players** (the epic's risk): §11's list is the original's
  readers of the defeated bytes; a loop the engine has and the original's list lacks (the env's
  seats, the server's) is found by the property "a defeated player is in no loop" and the sweep of
  the E10 marks.
- **The check after every command** (§9) can defeat a player out of days at the next player's
  first command, where the original waits for a checked action: the same turn and the same seven
  days; the events' order differs only then. The audit looks at it on the replays.
- **The team in the hot path** (§2): a regression above the gate is settled at T3a.
- **The town part is another lane's code** (decision 17): T3c's pull request may meet the town
  lane's own work in the same files; it merges `master` first and tells the town lane's inbox at its
  start.
- **No human left** reads `PlayerSetup::human`: an env or a server that marks its seats wrongly
  ends a game early (or, with no human at the build, never by that rule); the AI and server lanes'
  inboxes say so.
- **Not read:** the network's turn and messages (0x691209), the cheats' win and loss, the
  computer's reads of the teams (E31), the scenario's conditions (increment 2).

# Increment 2 (the special victory and loss conditions and the score)

Written by T8b (2026-12-02; E10 decisions 5, 7 and the checkpoint's 34 to 41). The code cites it
as "increment 2's design note §M". Inputs: the survey `docs/rules/surveys/E10-conditions.md`
("survey §N" in this part), ADR-0017. Draft: `docs/lanes/adventure/adr-drafts/`
`0017-e10-increment-2.md` (points 1, 8, 9, 10). ADR-0016 needs none (the adventure's state holds
nothing new: its outcome reports the moments, point 10's crossing), nor ADR-0028 (the dismissal's
refusal is ADR-0017 point 1's `Dismiss`; the town lane's file changes `cross-lane`, decision 40).

**The checkpoint's answers** (ADV-Q66, the user at T8b's start; decisions 34 to 41): T8b whole
(34); the build setup first, then the tests and the verdict, then the score, the stubs and the
writer, then batch GAM-2 and the audit (35); **each goal tested only at the original's moments**,
not at every check (36; the recommendation was every check); A-60 fixed, each army counted once
(37); goal 5 for the winner's team when it holds a human (38, A-62 fixed); D-85 and D-89 the
original's, A-59 fixed, A-61 and A-63 accepted (39); `TWN-STUB-16` lifted here, `cross-lane` in
the town lane's `town/leave.rs` (40); the Grail goal built now, tested on a state holding building
26 (41). The survey's other disputes as it recommends (*agent's calls*, changeable): D-87 (one
player alone, goals 0, 4, 10 without the standard) and D-88 (the Grail's bonus for the human who
dug it up) the original's; D-90 (the transport at a visit) the original's, as decision 36 asks.

## Part E — the conditions in the setup and the state

### 22. The setup's conditions (GAM-VIC-001)

`GameSetup` gains `victory: Victory` and `loss: Loss`, the game's own types (`h3_map`'s raw
`Victory`, `VictoryGoal` and `Loss` stay the reader's; *agent's call* for every name):

- `Victory::Standard` or `Victory::Special { goal, standard_also, computers_too }`;
- `Goal::Artifact(ArtifactTypeId)`, `Creatures { creature, count: u32 }`, `Resources { resource,
  amount: u32 }`, `Upgrade { town: TownId, hall: u8, fort: u8 }`, `Grail { town: Option<TownId> }`
  (`None` any town), `Hero(Option<u32>)`, `Capture(TownId)`, `Monster(Option<u32>)`, `Dwellings`,
  `Mines`, `Transport { artifact, town: TownId }`, in the file's code order (0 to 10, the tag);
- `Loss::Standard`, `Town(TownId)`, `Hero(Option<u32>)`, `Time { days: u16 }`.

A hero and a monster are named by the static map object's index (`None` when the import finds no
object of the kind at the tile, dropped at the build, §24); a town by its `TownId` (ADR-0028 point
3). The shell fills both for its own games (CLT-Q79); a hosted game takes the map's (the server
changes neither, *agent's call*).

### 23. The import (map import v31)

`h3_map::import` resolves the tiles (survey §2, §4): a town by its entrance (the anchor less two
columns: goals 3, 4 with a tile, 6, 10, loss 0); a hero by the tile it stands on (the anchor less
one column), or the hero object on the town whose entrance the tile is (Wings of War's, moved there
by TWN-SET-010): its object index, a random hero (Thousand Islands) included; a monster by its
anchor (a random monster's object too, drawn in place at the build: T10a confirms the index is
kept). Codes 11 and 12 stay refused (E20's, E34's). **A town condition naming no town is refused**
(`h3_map::import`'s error; the original crashes on goal 6 and loss 0 and never meets 3 or 10 then;
no shipped map, so *agent's call*: one rule for all, `TownId` never optional but goal 4's any
town). A negative count, amount or day refused likewise. The census test in `h3-map`'s
`original_data` (52 special victories, 19 special losses, every one resolved) as increment 1's
teams census.

*As built (T10a1, decision 43; map import **v32**, the town lane's E09 T67b having taken v31):* a hero is named by its index among the setup's heroes (its
`HeroId` at the build; heroes are no objects of the static map, so "the object's index" is the
monster's alone); the random monster's index holds through the build (`AdventureState`'s
`resolve_monsters` draws its creature into the same object, the objects walked beside the
setup's). The Grail's "any town" is the reader's column `0xFF`. The import's refusals are
`ImportError::VictoryTown`, `VictoryAmount` (a negative count or amount) and `LossTown`, and an
unknown resource code; the setup's check (`h3_game::conditions::check`, after the banned sets)
refuses with `GameSetupError::Condition` an artifact, creature or resource not the ruleset's, a
town past the setup's towns, a hero past its placed heroes or a monster that is no wandering
monster (*agent's call*: the hero and the monster as the town). The census (`h3-map`'s
`original_data`): 108 and 52 victories by goal as survey §2, 141 and 19 losses, every hero and
monster found, the flags 23 and 38.

### 24. The build's settling (GAM-VIC-001, -002, -016; survey §1.2)

`GameState::new`, after the heroes are placed and drawn:

1. **The standard flag** (GAM-VIC-002): goal 5 sets it; goals 0, 4 and 10 clear it when the game
   has one player (D-87); the others keep the setup's.
2. **The drops**, each to `Standard`, in the original's order: goal 5 when no hero of the object
   is on the map or **its owner's own team holds a human** (A-59 fixed, `ADV-QUIRK-63`: the
   original compares a human's team byte with the owner's colour number); goal 7 when the object
   is no monster on the map (the standard flag then set: the victory is `Standard`); goal 6 when
   its town's owner's team holds a human; loss 1 when no hero of the object is on the map, when
   two or more teams hold a human (D-89, the original's) or when its owner's team holds none (an
   unowned hero kept); loss 0 when two or more teams hold a human, when the town is unowned or its
   owner's team holds none.
3. **The victory artifact** of goals 0 and 10 joins the banned artifacts of the random draws
   (GAM-VIC-016; `hero_pool_init` 0x4C4EF4), whatever the setup's list.
4. **The hero's object settled** to its `HeroId` (the record the object placed or drew, survey §4:
   the original's "by type"), kept in the state.

"Holds a human": a player of the team with `human` set (at the build here; at the test in §27).
A setup naming a `TownId` out of range is refused (`GameSetupError::Condition`, *agent's call*).

*As built (T10a2a, decision 44):* `h3_game::conditions::Conditions::settle` on the built
adventure (each town's owner as built), called in `GameState::new` after the heroes are placed and
drawn. Point 1 as the code (`victory_standard_set` 0x4BF780): goals 0, 4 and 10 clear the flag
with one player and **set** it with two or more (0x4BF862; the note named only the clearing), goal
5 sets it; a campaign's branch is E20's. Point 3 joins the artifact to the setup's bans in its
adventure setup (`victory_artifact`), so the given marks the Merchants resume hold it too
(`artifacts_given_init` copies the bans after `hero_pool_init` marked it). Point 4: the setup
names the hero by its `HeroId` (`Goal::Hero`, `Loss::Hero` take `Option<HeroId>`, the import
gives the placed hero's), which is the record the build places or draws, so the settling only
reads its owner. Every placed hero has an owner, so the loss's "unowned hero kept" never arises.

### 25. The state and the views (game state hash v44)

- `GameState` holds the settled `victory` and `loss` (the hero's as its `HeroId`) and **two
  latches**, `victory_met: Option<PlayerId>` and `loss_met: Option<PlayerId>`: the original's met
  flags and colours (+0x48, +0x49; +0x22, +0x23), set by the tests (§26), read by the verdict
  (§31). All hashed, in one version (T10a adds the latches with the conditions, so the hash moves
  once; T10b1 sets them).
- **The conditions' view** (`GameObservation::conditions`, public: the original's scenario
  information and the end messages, survey §3): the goal's kind and flags, its artifact, creature
  and count, resource and amount, its town's `TownId`, its hero's type; the loss's town, hero type
  or days. **No monster's index and no tile:** an object is named by type and anchor, never by
  index (`docs/06-security.md`); goal 7's messages take no value. A town's id is public by the
  same rule as its views' (each player holds the map file). A drawn random hero's type is public
  from the build (*agent's call*; T10a compares E27's scenario information, §21).
- The latches are not shown: the original shows nothing until its check.

*As built (T10a2a, decision 44):* the state's `Conditions` (the settled `victory`, `loss`, and
the latches `victory_met`, `loss_met`, unset until T10b1) in the state's `Calendar` block (`None`
on a map without events and with the standard victory and loss; a latch's write copies the block:
a field of their own cost the XL fork workloads 19 to 22 Ir a fork, over the gate), hashed after
the fixtures' switch (game state hash **v44**: the victory's tag, goal code and fields, its two flags; the
loss's tag and code; each latch as an option); `GameState::victory`, `loss` public. The view and
its wire are T10a2b's (decision 44).

*As built (T10a2b):* `GameObservation::conditions`, an `h3_game::ConditionsView` (`VictoryView`,
`GoalView`, `LossView`: the state's types with a hero as `Option<HeroTypeId>`, the record's type,
and goal 7 as `GoalView::Monster` with no field; always a type, the build dropping a goal or loss
that names no placed hero), from `conditions::view` on the state's `victory` and `loss` alone, so
no latch can reach it; the same for every viewer. The wire (protocol **v95**):
`wire::game::Conditions` with `Victory`, `Goal`, `Loss` (handles and ids as `u16`, every variant
a struct, as `Month`); no event, the fold keeping the snapshot's (`tests/game_fold.rs`' part "the
conditions").

## Part F — the tests and the verdict

### 26. The moments (decision 36; GAM-VIC-004 to -014, GAM-LOS-001 to -003)

Each goal and loss is tested only where the original calls its test (survey §1.3), **for the
current player**: the player whose turn runs (ADR-0017 point 7's one-player groups), at a turn's
end the outgoing player, at a turn's start the incoming one, in a battle the attacking hero's
owner (the original's battles are its current player's). The game marks each moment where it does
the original's event: `GameState::moment(rules, moment, player)` (*agent's call* for the name)
runs the settled goal's or loss's test when its set holds the moment and latches the result (a
latch once set is kept until the verdict reads it). It changes nothing else and tells nothing; a
standard condition returns at once (the 108 and 141 maps, every fixture), measured in T10b1.

| Moment | Where the engine marks it | Tests |
|---|---|---|
| `TurnEnd` | `end_turn`, after `TurnEnded`, before its check | goals 0, 1, 2, 3, 4 |
| `HumanTurnStart` | the turn start, before its check (none at the game's first, A-57) | goal 2, loss 2 |
| `NewDay` | the day's start (`state/day.rs`): a met goal runs the check there | goal 2 |
| `Artifact` | an artifact a hero of the player gains by a rule (a pickup, a reward, a battle's spoils, a purchase): the adventure's outcome reports it, the game's own gains mark it | goal 0 |
| `Battle` | a battle's settle (`state/battle.rs`) | goal 1 |
| `Event`, `Visit` | a map event, an object's visit: the outcome reports it | goals 1, 2 |
| `TownVisit` | a hero's entry into a town (`AdventureOutcome::town_entered`) | goal 1 |
| `Built(b)` | a town's building built (the game's dispatch of the town's build) | goal 3; goal 4 for building 26 |
| `DwellingOwner` | a dwelling flagged (`flagged_dwelling`) | goal 8 |
| `MineOwner` | a mine, an abandoned mine or a Lighthouse flagged (a new outcome flag) | goal 9 |

The event goals and losses (§29, §30) test at their own events with the event's facts. The
original's callers of goals 1 and 2 are counted (seven and eight) but not all named: **T10b1 pins
them first** (`scripts/exe.py`'s cross references) and maps each to an engine site; a caller with
no site is a residual (§39). The adventure's outcome gains the moments it reaches (`moments`, a
small set, and goal 7's object, §29): point 10's crossing, no adventure state. Against "every
check" (the recommendation not taken): a goal reached and lost again between two moments does not
win (gold from a trade spent before the turn's end; batch row GAM-2-11).

*As read (2026-12-02, before T10b1; decisions 45, 46; `scripts/exe.py callers`, the sites in
`docs/exe/map.toml`):* goal 1's seven sites (`scenario_condition_test` 0x5F1B10) and goal 2's
eight (`victory_resources_test` 0x5F1C80), each mapped:

| Site | Goals | What runs there | Engine moment |
|---|---|---|---|
| `next_player_turn` 0x4C6FFD, 0x4C7004 | 1, 2 (with 0, 3, 4) | the outgoing turn's end, before its check | `TurnEnd` |
| `next_player_turn` 0x4C76AD, 0x4C76B4 | 1, 2 (with 0, 3, 4) | a remote turn's tests after `network_game_send` | none: network play only (§39) |
| `visit_and_update` 0x4AAB80, 0x4AAB9C | 1, 2 | a human's object visit (the walk's end, Space), after `visit_object` returned: after its dialogs and any battle it began; each test's check when met | `Visit` at the visit's end |
| `hero_visit_here` 0x4ACD31, 0x4ACD4F | 1, 2 | a computer's object visit (`ai_hero_step`, `ai_hero_walk`; the network's replay), after `visit_object` | `Visit` at the visit's end |
| `town_visit` 0x4AB3DC, 0x4AB3EC | 1, 2 | a town visit's end: after a human's town screen or `ai_town_visit`, an undefended capture's screen, a siege won or lost; not after the visitor's battle beside a garrison hero (0x4AB2B1 returns) | inside `Visit` (`town_visit` runs only inside `visit_object`, whose caller tests again); at the entry (decision 46) |
| `event_fire` 0x4A0FD9, 0x4A0FF4 | 1, 2 | a map event's fire at the step, after its rewards; a lost guard battle returns first | `Event` after the rewards |
| `adventure_battle` 0x4AE66D | 1 | only an attacker's win that raised creatures for a human attacker, after the raise's box; no check | none: the visit or event that began the battle tests at its end (a raise only adds) |
| `new_day` 0x4C8227 | 2 | after the day's income, with `current_player` 8: its defeated byte is the day (+0x1F63E, 1 to 7), so it never meets (**A-64**) | none (decision 46: the original's, accepted, `ADV-QUIRK-68`) |
| `player_turn_start` 0x4CC823 | 2 | a human's turn start, after the loss's days (0x4CC816), **before** the map's and the towns' timed events | `HumanTurnStart`, before the day's timed events |

So goals 1 and 2 test at `TurnEnd`, at each visit's end and at `Event`; goal 2 also at
`HumanTurnStart`. **A visit's end** is every object visit by any player's hero, a town's included,
once the visit is over: in the engine the move's step when it opens nothing, else the answer that
closes its decision or the settle of the battle it began (the original's dialogs and battles run
inside the visit). The table's `Battle` and `TownVisit` rows fold into it for goal 1, and the
`NewDay` row is dropped (decision 46). **The town screen** (decision 46): the original tests after
the screen a human's visit opened closes, so a recruit or a trade in it counts at once; the engine
tests at the entry, and such a purchase counts at the next moment (§39).

*As built (T10b1a, decision 47):* `GameState::moment(rules, Moment, player)` in
`h3_game::state::goals`, marked in `end_turn` after `TurnEnded` (`Moment::TurnEnd`) and in
`start_group` before a human's check (`Moment::HumanTurnStart`, only with the check: never the
game's first turn). A game whose calendar block holds no special condition returns at once (no
block, or the standard pair); a latch's write copies the block (`Arc::make_mut`). The other
moments are T10b1b's.

*As built (T10b1b, decision 47):* the adventure's outcome names its moments
(`h3_adventure::Moments`: `visit`, the hero of an object visit, set by `visit` for every object
and by the step for a hero met or attacked, a boat boarded and a coast landed on, never for a
guard's attack; `event`, the hero a map event's record was given to, `give_event`) and a mine's,
an abandoned mine's or a Lighthouse's flag (`AdventureOutcome::flagged_mine`, the visit's and
`give_won`'s). `settle_outcome` holds a visit's or an event's tests as the outcome's lowest rest
(`Rest::Tests`, hash kind 5; game state hash v45 kept) only when the settled goal is 1 or 2 and
unlatched (`tests_visits`): the rest runs once its owner has no open decision, after the rests
above it (a won battle's reward, a jump), so it is "the move's step when it opens nothing, else
the answer that closes its decision or the settle of the battle it began"; a held visit after a
guard holds its own. `Moment::DwellingOwner` and `MineOwner` are marked at once in
`settle_outcome` (after the Portal's draw); `Moment::Built { town, building }` in `build_told`
after `TownBuilt` (the town lane's file, `cross-lane`: a command's and a town event's build);
`Moment::Artifact` in `change_hero` for an `AddArtifact` to a hero with an owner
(`GameState::artifact_gained`, the core alone; the spoils and the management commands call
`change_hero_untested`). **Measured** at the first build against `master` 974aea3
(callgrind, `bench-check`): `random-play-rewards-36` +0.005 %, `random-play-economy-36` +0.004 %,
`random-play-dwellings-36` +0.001 %, `fork-xl-144` equal (`GameState` and `Held` unchanged in
size).

### 27. The human test (GAM-VIC-003; A-61 accepted, `ADV-QUIRK-65`)

Goals 0, 1, 2, 6, 8, 9 and 10 count only when the current player's team holds a human (its
`human` flags at the test: a handed-over colour no longer counts) or the goal's `computers_too`;
goals 3, 4, 5 and 7 never test it (the original's; the editor sets the flag for 3, 4 and 7 on
every map, goal 5 is the verdict's, §31). Every test first requires the current player not
defeated.

### 28. The goals of a state (GAM-VIC-004 to -008, -012, -013)

- **0, an artifact** (GAM-VIC-004): a hero of the current player (on the map, a visitor, a
  garrison hero) holds it, or one hero holds every part of a combination's set (no shipped map;
  the parts from the core's combinations). Met by the current player.
- **1, creatures** (GAM-VIC-005): the type's count (its upgrade not counted) over the current
  player's heroes, garrison heroes included, and its towns' garrisons **without a garrison hero**:
  each army once (A-60 fixed, `ADV-QUIRK-64`, decision 37; D-86 as VCMI). Met by the current
  player. GAM-2-1 confirms the reading.
- **2, resources** (GAM-VIC-006): the current player's stock of the resource at least the amount.
- **3, the town's upgrade** (GAM-VIC-007): the condition's town has an owner and its hall code
  (0, 1, 2: buildings 11, 12, 13) and fort code (0, 1, 2: buildings 7, 8, 9) built; another code
  never. Met by the town's owner, a computer too.
- **4, the Grail** (GAM-VIC-008; decision 41): a town of the current player's team (the
  condition's, or any) has building 26. Met by that town's owner. Built and tested now on a state
  given building 26; met in play once E09's increment 8 builds the Grail (its build is a `Built(26)`
  moment, no change on this side).
- **8, the dwellings** (GAM-VIC-012): every dwelling of classes 17 and 20 owned by the current
  player's team; an unowned one fails it. Met by the current player.
- **9, the mines** (GAM-VIC-013): every mine, abandoned mine and **Lighthouse** (classes 53, 220,
  42; D-85 the original's, the wiki's) owned by the current player's team. GAM-2-2 confirms.

*As read (before T10b1, decision 45):* goal 0's `Artifact` moment is `hero_give_artifact`'s test
(0x4E3384), which runs only on its third argument: set by a map artifact's pickup (plain, guarded,
taken, fought for or paid), a spell scroll, a reward (`grant_rewards`: an event, Pandora's Box), the
Sea Chest, the Shipwreck Survivor, the Corpse, the Treasure Chest, the Wagon, the Warrior's Tomb, a
monster's treasure, a bank's or a Seer's reward, the Grail's dig, a purchase (the Artifact
Merchants, the Blacksmith, the recruit dialog, the guild's Spell Book) and the computer's
purchases and visits; **clear** for the battle's spoils (`battle_capture_artifacts` 0x46A070:
§26's table named them wrongly; the turn's end tests them), a meeting's swap, the hero screen's
cursor and the start's gifts (the starting bonus's artifact 0x4C03AC tests: increment 3's, never
the goal's, GAM-VIC-016).

*As built (T10b1a):* goal 0 by worn and backpack artifacts of the player's heroes on the map
and its garrison heroes, a combination's parts on one hero; goal 1 over the player's heroes on
the map plus `AdventureState::upper_bars` (a garrison hero's army in its town's bar, the town's
garrison empty under it: each army once); goal 2 by the treasury; goals 3 and 4 read the town's
every-built set through the town pack's roles (*agent's call*: hall level code + 2, fort level
code + 1, the `grail` role; the original's ids 7 to 9, 11 to 13, 26 are those buildings in every
faction), goal 4's owner the lowest colour's, then the first town, when several meet it.

*As built (T10b1b):* goal 0 also at `Moment::Artifact`; goals 1 and 2 at `Visit` and `Event`
(goal 2 no longer at every moment); goal 3 at every `Built`, goal 4 at the `Built` of a building
with the town pack's `grail` role; goals 8 and 9 (GAM-VIC-012, -013) over the static map's
ownable objects of the `Dwelling` kind, or of the `Mine`, `AbandonedMine` and `Lighthouse` kinds
(D-85), each owned on the current player's team (`team_owns_every`), at `DwellingOwner` and
`MineOwner` alone.

### 29. The goals of an event (GAM-VIC-009 to -011, -014)

- **5, a hero** (GAM-VIC-009): at the settle of a battle between heroes: an attack won, the
  attacker's owner for the defender's hero; lost (a retreat and a surrender too), the defender's
  owner for the attacker's hero; both lost, both. Met when the hero is the settled `HeroId`, by the
  winner's owner. A hero lost to a monster or a neutral town: no owner, nothing. The verdict counts
  it only for a team holding a human (§31, A-62 fixed, `ADV-QUIRK-66`, decision 38). A re-hired
  hero of the type is the same record and counts again (the original's by type).
- **6, a town's capture** (GAM-VIC-010): at `town::capture` (`settle_outcome`, a siege's capture
  as a rest of the visit included), the condition's town: the new owner, with the human test.
- **7, a monster** (GAM-VIC-011): at its removal by a battle won (after its treasure), a flight
  (not after a fight) or a join (free or for gold): the outcome names the object; met by the
  hero's owner when it is the condition's. GAM-2-6 confirms the flight.
- **10, the transport** (GAM-VIC-014): at a hero's entry into a town (`town_entered`: own, or
  after its capture) and Town Portal's arrival (marked by T10b2 if the arrival reports no entry):
  the condition's town and a hero holding the artifact (by its owner) or every part of its
  combination (by the current player). Not while the hero stays (D-90; GAM-2-7).

*As read (before T10b1, for T10b2):* Town Portal's arrival (`hero_relocate_spell` 0x41D905)
tests goal 10 alone, with the chosen town's entrance and the hero, after the mana is spent, and
runs the check when met: no town visit (no goals 1, 2). T10b2 marks the arrival if the engine's
reports no entry.

*As built (T10b2, decision 49):* four moments in `state/goals.rs`, each marked where the event
happens, tested for the current player (who must not be defeated for a goal) and latching as
§26's: `Moment::Defeated { hero, by }` and `Left { hero, owner }` in `end_battle` after the heroes
left the game (`GameState::battle_moments`: every hero `AdventureState::end_battle` returned as
gone, its defeat by the other side's seat only when both sides had a hero, the attacker's owner
the current player); `Captured { town, from }` in `settle_outcome` after `town::capture`, with the
former owner and the garrison hero read before it (`before_capture`, `captured`: a siege's
capture through `give_won` too); `MonsterGone { index }` from the adventure's
`Moments::monster` (`end_monster_battle` after a win's treasure, `decline_offer`'s pursuit
declined, `join`, with or without room); `Entered { town, hero }` at the outcome's `town_entered`
with `Moments::visit`'s hero, after the town's buildings' visit, met only in the player's own town
(the original tests an own-team town's visit only when its owner is the current player, 0x4AB095;
an undefended capture's entry at 0x4AB22A; a siege's capture never, its winner outside). The
transport's hero holds the artifact or every part of its combination (`carries`, shared with
goal 0). **Town Portal** is not built (`ADV-STUB-20`, E09's increment 7): its arrival marks
`Moment::Entered` there (the town lane's inbox). A standard game reads nothing (`has_conditions`).

### 30. The losses (GAM-LOS-001 to -003)

- **0, a town** (GAM-LOS-001): at the capture of the condition's town, for its former owner.
- **1, a hero** (GAM-LOS-002): at a battle's settle where the hero leaves its player (lost,
  retreated, surrendered) and at the original's town visit's site (`town_visit` 0x4AB179: T10b2
  reads what leaves there), for its former owner. **Its dismissal is refused** (decision 40,
  `TWN-STUB-16` lifted, `cross-lane`): `check_dismissal` takes the loss's hero from its callers and
  refuses it (`ManageError::Critical`, *agent's call*), the legal listing with it (ADR-0017 point
  1's `Dismiss`).
- **2, the time** (GAM-LOS-003): at a human's turn start, the day past the days (day 85 for 84):
  for the current player. The original's extra test at a network turn's end has no engine site
  (no network game): no visible difference (§39).

*As read (before T10b1, for T10b2):* `town_visit` 0x4AB179 is the undefended town (no garrison
creature, no other visitor) whose garrison hero has no stack (`TWN-QUIRK-11`): that hero leaves
the game as the enemy enters, before the owner changes; the loss's test for it (its owner the
loss's colour) and the check at once, then the capture and the town's loss test (0x4AB1D0). The
engine's site is `town::capture`'s `release_town_hero`: the hero's loss before the town's.

After §24's drops the losses 0 and 1 stand only when one team holds the humans and owns the piece.

*As built (T10b2, decision 49):* the losses' tests read no defeat (`loss_hero_test` 0x5F2E10 and
`loss_town_test` 0x5F2E40 test none; `test_at` now skips only a defeated player's goals). Loss 1 at
`Moment::Left` (every battle, a monster's too) and at the capture, the released garrison hero's
first (`captured`); loss 0 at `Moment::Captured`, for `from` (a neutral town's capture meets
nothing). **The dismissal:** `check_dismissal(adventure, player, on, critical)` with
`GameState::critical_hero()` (the settled loss's hero) from `dismiss` and `legal_management`:
`ManageError::Critical` after `InTown`, before `LastHero` (`hero_screen_refresh` 0x4E1A6B, then
0x4E1A8E); protocol v98 (`ManageReject::Critical`, `cross-lane`); `TWN-STUB-16` lifted.

### 31. The verdict (GAM-VIC-015, amends GAM-END-004; survey §1.4)

After the eliminations (§10), with the latches:

1. **A goal met** by `c`: for goal 5 with no human on `c`'s team, the latch is cleared and the
   check goes on (A-62); otherwise the game is over, `Goal { goal, player: c }`, the winner `c`'s
   team (a computer's too: the humans then lose).
2. **A loss met** by `c`: the time, or a town or hero with a human on `c`'s team, makes a pending
   end, `Lost { loss, player: c }` or `TimeOut`, no winner; a town or hero loss of a team without
   a human (all handed over) is cleared.
3. **The conquest** (GAM-END-004) only when the victory is standard or allows it: it ends the game
   and overrides step 2's pending loss (the original overwrites it in the same check). A game
   built with one team (decision 27) keeps its first-check conquest only when the standard counts:
   Island of Fire plays on to its monster or its 112 days.
4. The pending loss ends the game.
5. **No human left** (GAM-END-005), as before.

`EndReason` gains `Goal { goal: GoalKind, player }`, `Lost { loss: LossKind, player }` and
`TimeOut` (tags 2, 3, 4; *agent's call*); `GameResult` keeps its shape. The end and its refusals
as §13, `GameOver` last (decision 31). The endless switch (decision 26) latches but never ends.

*As built (T10b1a):* `verdict` (`state/end.rs`) as the five steps, each latch it reads cleared
(`Arc::make_mut` on the calendar's block); `EndReason::Goal { goal: GoalKind, player }`, `Lost {
loss: LossKind, player }`, `TimeOut` (tags 2, 3, 4; `GoalKind::code`, `LossKind::code`), the
result's hash extended with the kind's code and the player (no earlier result hashes otherwise:
game state hash v44 kept); protocol v96. The state keeps the result packed in two bytes
(`end::Ended`): the payloads grew `Option<GameResult>` from 3 to 5 bytes and `GameState` from 600
to 608, the XL fork workloads to +2.01 % (gate 2 %); packed, +1.64 % (`master` +1.7 %). Goal 5's and the losses' latches are tested by setting
them directly until T10b2 sets them in play. The shipped maps: Island of Fire, the one game of
one team, plays on past its first End Turn; no other game ends there (h3-map's census).

## Part G — the score, the wire, the stubs

### 32. The score (GAM-SCO-001, -002; A-63 accepted, `ADV-QUIRK-67`)

- `GameState::score(player) -> Option<Score>` once the game is over, for a human player on the
  winning team (none for a loss, a no-human end or a computer): `Score { base: i32, total: i32 }`.
- **The base** (GAM-SCO-001): 200 − (day + 10) / (towns + 5), `i32` division toward zero, the day
  from 1 and the player's own towns at the end; + 25 when the player found the Grail
  (`grail_finder`, built now and never set: **`ADV-STUB-23`**, E09's increment 8's dig sets it for
  a human current player, D-88); + 25 when the reason is `Conquest`.
- **The total** (GAM-SCO-002): trunc(base × F), F the difficulty's `f32` factor exactly
  (13 421 773 / 2²⁴, 1, 10 905 190 / 2²³, 13 421 773 / 2²³, 2): an `i64` product divided toward
  zero, no float. On Hard a multiple of 10 scores one nearer zero (200 → 259; A-63 accepted). The
  factors are constants with the executable's address (`difficulty_score_factors` 0x67F558), as
  `DAYS_WITHOUT_TOWN`: no rule of play reads them (*agent's call*, not ruleset data).
- `GameObservation::score` is the viewer's own; the env may read `GameState::score`.

*As built (T10c, decision 50):* `GameState::score` and the formula in `state/score.rs`
(`base`, `total`, `DIFFICULTY_SCORE_FACTORS` as numerators over powers of two, checked against the
executable's `f32` bits; a property against the `f32` product computed exactly). *Agent's calls:*
a defeated player of the winning team has no score (the original shows its win screen to a human
still playing); a difficulty past the five scores with Normal's factor. The finder is a byte of
the state (`NO_GRAIL_FINDER`, the original's −1): an `Option<PlayerId>` grew `GameState` from 600
to 608 bytes (the fork gate, `TRAPS.md`), the byte stays in its padding. It is hashed only when
set (the fixtures' switch's byte's bit 1, the id after it): v45's encoding extended, no golden
replay moved. The wire (protocol v100): `wire::game::Score`, `GameObservation::score`, and
`GameEvent::GameOver`'s `score`, which the engine's public `GameOver` does not carry: the session
adds the viewer's own to its projection (`map::game::scored`), and the fold sets it with the
result.

### 33. The events, the views and the wire

- No new event: `GameOver { result }` carries the new reasons; nothing tells a latch.
- `GameObservation` gains `conditions` (§25, T10a) and `score` (§32, T10c).
- **The wire** (`h3-protocol`, the server lane's mapping in the same pull request, `cross-lane`;
  the global trap): the conditions' view (T10a), `EndReason`'s variants (T10b1), `ManageError::
  Critical` (T10b2), the score (T10c); the protocol's number at each, the server lane's.

### 34. Elsewhere

- **`ADV-STUB-9`'s fact** (decision 6): `RetreatFacts::wanted` set at `start_battle` for the side
  whose hero is the settled goal 5's (whatever the flags or the side: `ai_retreat_test` 0x41E570);
  the stub's other facts stay E31's, its reason amended (T10b2). *As built (T10b2):*
  `GameState::wanted_hero()` read before the battle's draws; the battle state hashes the fact, so
  only a goal 5 game's battles hash otherwise.
- **The env** (`h3-sim`, the AI lane's): the terminal reports the new reasons; the seats' `human`
  marks decide which goals count (§27); `h3-sim` and `h3-ffi` change `cross-lane` only where their
  build breaks, else their inbox (T10b1's note).
- **The clients:** the end screens from `result` and `conditions` (E27 §5.2), the score (CLT-Q105);
  the client and map-client lanes' inboxes, told by the wire tasks.
- **The town lane:** `TWN-STUB-16` lifted by T10b2 (`cross-lane`); E09's increment 8's Grail meets
  goal 4 through `Built(26)` and its dig lifts `ADV-STUB-23` (its inbox, T8b).

### 35. Replays, maps, properties, benchmarks

- **The writer** (`h3_map::writer`) writes the conditions' record (T10c), for the fixtures and
  batch GAM-2; `h3-experiment`'s map spec with it (`cross-lane`, decision 42).
- **Replays:** a fixture map per goal kind ended by its goal, one by the time, one by each loss
  (T10b1, T10b2); Island of Fire played past its first check (original data only); the shipped
  maps' end replays re-recorded where a condition changes their end; every golden replay rehashed
  for the game state hash (skill `homm3-rerecord-replays`). The replay format does not move (the
  setup comes from the map).
- **Properties:** a standard game plays as before (increment 1's properties unchanged); a latch is
  never set for a defeated player; a test changes nothing but its latch; the score's total equals
  the `f32` product (in the test, against `f32` arithmetic).
- **Benchmarks:** the moments sit on hot sites (each visit, battle, artifact); T10b1 measures the
  fixture workloads against `master` at its first build (skill `homm3-bench-regression`).

*As built (T10b1a, decision 47):* the writer's record from `writer::Conditions` (`victory`,
`loss`: `h3_map::model`'s raw types, the standard by default) through `write_with_conditions`;
`write_laid_out` and the others write the standard ones, so every fixture's bytes stay (not
`Extras` or `Layout`, which the map client and generator lanes build field by field); six maps
(`goals_map.rs`: one map, a condition each) and six golden replays, `goal-artifact-s1`,
`-creatures-s1`, `-resources-s1` (met at the human's day-2 turn start), `-upgrade-s1` (a Town
Hall built, then End Turn), `-grail-s1` and `loss-time-s1`; the server lane's golden counts 146.
*As built (T10b1b):* three more maps and replays met inside play on day 1 by Orrin's one step onto
(8, 9): `goal-dwellings-s1` (a neutral Guardhouse flagged beside Red's own), `goal-mines-s1` (a
neutral Sawmill beside Red's own), `goal-pickup-s1` (500 gold, the visit's end); `goal-upgrade-s1`
re-recorded to end at its build (the same final hash); counts 149. The other replays moved no line
(a standard game holds no rest).

*As built (T10c, decision 50):* `h3-experiment`'s `[map.victory]` (`VictorySpec`: `goal` by
`GOALS`, each goal's fields and no other, the flags `standard` and `computers`) and `[map.loss]`
(`LossSpec`: `kind`, `at` or `days`), turned into `writer::Conditions` by
`h3_experiment::conditions` (checked at the build, which also writes the template's
"Conditions" line) and written by the CLI through `write_with_conditions`; the standard ones
write the bytes as before. The shipped maps' three end replays (`original/`) stay as recorded:
no condition changes their end (GAM-1-1's timeline, checked with the original data) and no hash
moved, so none was re-recorded.

*As built (T12, the audit):* the properties' "a latch is never set for a defeated player" holds by
construction (every test first requires the current player not defeated, §27) and is checked in
random play: `h3-game`'s `random_turns_under_a_goal_or_the_time_end_by_the_verdict` (random End
Turns and hand-overs under a resources goal, the time's loss or both: no latch outlives its
command's check, each end's reason consistent with the condition and the human test); "a test
changes nothing but its latch" is checked at every unit test's moment (`goals.rs`' `tested`).

### 36. Versions, rule ids, quirks, stubs

- **Versions:** map import v31 (T10a), game state hash v44 (T10a: the conditions and the
  latches); `h3-protocol`'s at each wire task (the server lane's). Unchanged: the adventure state
  hash, the ruleset parts, the replay format, the action encoding.
- **Rule ids** (survey §10): `GAM-VIC-001` to `-016`, `GAM-LOS-001` to `-003`, `GAM-SCO-001`,
  `-002`, each written by its task; GAM-END-004 amended by T10b1.
- **Quirks:** `ADV-QUIRK-63` (A-59, fixed), `-64` (A-60, fixed; withdrawn by T11, batch GAM-2 row 1), `-65` (A-61, accepted), `-66`
  (A-62, fixed), `-67` (A-63, accepted), `-68` (A-64, accepted, decision 46; T10b1), each written
  by the task that builds it; no profile flag
  (a fixed exploit or a reading with no engine counterpart, the viewing player).
- **Stubs:** `ADV-STUB-23` (the score's Grail finder, E09) written by T10c; `TWN-STUB-16` lifted
  and `ADV-STUB-9`'s reason amended by T10b2.

## Part H — batch GAM-2 and the cut

### 37. Batch GAM-2 (survey §8; decision 35)

Rows GAM-2-1 to -9 as planned, after T10c (the writer), and **GAM-2-11** for decision 36: goal 2,
the amount reached by a Marketplace trade and spent below it before End Turn (no win), and kept
(won at the turn's end). GAM-2-10 (the Grail's +25) is the original's reading alone, on a shipped
map's Grail dug up; the engine's half comes with E09's increment 8. A row against its reading
opens a fix task before the audit.

### 38. Shared and `cross-lane` work; the building tasks; the exit criteria

**Decision 42** (the user after the note, ADV-Q66's last round): the cut, the draft and the
agent's calls as written.

**Shared:** T9 (`shared/e10-t9`): the draft applied to ADR-0017 (points 1, 8, 9, 10);
`docs/03-domain.md`'s terms (a victory condition, a loss condition, the standard victory, a goal
met, the score); `docs/06-security.md`'s lines (the conditions public with their ids, never a
monster's index or a tile; a met goal untold until the check; the score the viewer's own). The
audit's `shared/` task amends them as built. **`cross-lane` elsewhere:** `h3-protocol` at each wire
task, the town lane's `town/leave.rs` (T10b2, decision 40), `h3-experiment` (T10c, decision 42),
`h3-sim` and `h3-ffi` only if their build breaks (T10b1). **The inboxes:** town (T8b: goal 4 and
`ADV-STUB-23`), server, AI, client and map client (told by the wire tasks).

**The building tasks**, in rounds of one or two (each task's cut confirmed at its start):

| Round | Tasks | Content |
|---|---|---|
| 2 | **T9** | `shared/`: the draft applied, the glossary, `docs/06-security.md` |
| 3 | **T10a** | the setup, the import, the build's settling, the state and the conditions' view (§22 to §25; map import v31, game state hash v44; GAM-VIC-001, -002, -016; `ADV-QUIRK-63`; the wire); cut by decision 43 into **T10a1** (§22, §23, the setup's check; map import v31) and **T10a2** (§24, §25; game state hash v44, the wire) |
| 4 | **T10b1** | the moments (their callers pinned first), the human test, the goals of a state and the time, the verdict and its reasons on the wire (§26 to §28, §30's time, §31; `ADV-QUIRK-64`, `-65`; measured at once) |
| 4 | **T10b2** | the goals of an event, the town and hero losses, the dismissal refused (`cross-lane`), the retreat's fact (§29, §30, §34; `ADV-QUIRK-66`) |
| 5 | **T10c** | the score (§32; `ADV-QUIRK-67`, `ADV-STUB-23`), the writer's conditions and the experiment's spec (`cross-lane`), the replays (§35) |
| 6 | **T11** | batch GAM-2 (§37; needs the PC) |
| 7 | **T12** | the audit against the exit criteria; the ADR as built (`shared/`); increment 2 closed; increment 3's survey queued |

*Agent's calls:* the setup and the state first, so the hash moves once (T10a); the state goals and
the verdict together (the end's reasons on the wire once, T10b1); the event goals with the town
lane's file last in round 4; the writer with the score so the batch follows the build.

**Increment 2's exit criteria:**
1. The 160 shipped maps import with their conditions resolved (52 special victories, 19 special
   losses); codes 11 and 12 and a town condition naming no town refused (GAM-VIC-001).
2. The build settles them as the original: the standard flag, the drops (A-59 fixed, D-89), the
   victory artifact out of the random draws (GAM-VIC-001, -002, -016).
3. Each goal and loss is tested at the original's moments for its player with its human test and
   latched, at no other moment (GAM-VIC-003 to -014, GAM-LOS-001 to -003).
4. The verdict: the goal, the loss, the conquest only with the standard (overriding the loss), no
   human left; goal 5 for a team holding a human; Island of Fire plays past its first check
   (GAM-VIC-015).
5. A garrison hero's army counted once (A-60), the Lighthouses with the mines (D-85), the
   transport at its visit (D-90).
6. The loss's hero cannot be dismissed; the retreat's fact set for the goal's hero.
7. A won game's score per winning human, exact on every difficulty (GAM-SCO-001, -002; A-63).
8. A viewer sees and is told what §25 and §33 say; the wire and the env's terminal as §33, §34.
9. Every new rule has its id, source and tests; the gates pass (coverage, determinism with the new
   and rehashed replays, the benchmarks at their baselines); batch GAM-2 run and scored, its rows'
   rules `verified`.

*Audited (T12, 2026-12-04):* each of the nine holds; three gaps closed by tests (the reader's code
12, the env's terminal by a goal and by the time, the property above); the evidence in
`E10-log.md`.

### 39. Risks and open points

- **The moments' sites:** pinned before T10b1 (§26's "As read"). Residuals: the remote turn's
  tests (network play, no engine site); the town screen a human's visit opened (decision 46: a
  recruit or a trade in it counts at the next moment, the original's at once); the new day's
  dead test (A-64, the original's). T10b1b's: a landing whose tile's guard beats the hero still
  tests at the battle's end (the original's step returns no object then, so its walk tests
  nothing); an artifact assembled in the hero screen tests nothing, as the reading's cursor (the
  turn's end does).
- **A battle closed by the defender's command:** its moments are the attacker's owner's (the
  turn's player); the check waits for the battle's end as in increment 1.
- **The original's moments miss a state reached between them** (decision 36): the intended
  behaviour; GAM-2-11 shows it.
- **A random monster or hero named by its object:** T10a confirms the build keeps the object's
  index through the draw (else the import names the drawn object at the build).
- **The hero by its record:** a goal 5 hero retreated and re-hired by another player keeps its
  record; the goal follows the record, as the original follows the type.
- **Not read:** the campaigns' conditions and kept heroes (E20), codes 11 and 12 (E20, E34), the
  computer's reads of the conditions beyond the retreat (E31), the cheats' win and loss.
- **A defeated player's goal (T12):** the resources goal latched at a human's turn start by a
  player the same check then defeats (its seven days out, alone, its victory without the standard,
  the goal met by the day's mine income) wins with no score: the verdict reads the latch after the
  eliminations, the original's order (survey §1.4); the original's screen then not read. No
  shipped map reaches it (the one resources goal counts the standard).
- **T10b2's residuals:** the original runs the check at once after an undefended capture's losses
  (`town_visit` 0x4AB192, 0x4AB1D7) and only then tests the transport; the engine latches all and
  its verdict reads the goal first, so a capture that meets both a loss of the human team and a
  computer's goal (computers-too) ends by the goal, the original's by the loss (the humans lose
  either way). A hero beaten by a town's garrison without a hero (an owned town's) meets no goal 5
  (§29's "between heroes"; the original passes the town's owner as the defending colour there:
  not read further).

# Increment 3 (the starting bonus and the handicap)

Written by T13b (2026-12-04; E10 decisions 5, 7 and the checkpoint's 54 to 60). The code cites it
as "increment 3's design note §M". Inputs: the survey `docs/rules/surveys/E10-bonus.md` ("survey
§N" in this part), ADR-0017. Draft: `docs/lanes/adventure/adr-drafts/0017-e10-increment-3.md`
(points 1, 8, 9, 10). ADR-0016 needs none (the adventure gains one draw on its artifacts' marks at
the build, no state), nor ADR-0028 (the town lane's `town/income.rs` reports the Treasuries' gold
apart, `cross-lane`, §47).

**The checkpoint's answers** (ADV-Q67, the user at T13b's start; decisions 54 to 60): the scope
all three, the bonus, the handicap and the computer's difficulty factors (54); D-91, D-92 and D-94
the reading's (55); D-93 the original's handicap alone, nothing of VCMI's (56); A-65 and A-66
accepted with no flag (57); no bonus and no handicap by default for the import, a hand-built setup
and an older replay (58); `CLT-STUB-9` and `-10` lifted here, `cross-lane` (59); batch GAM-3
beside the build, once the user's computer is attached (60). *Agent's calls* (changeable): the
faction of a Random choice drawn at the build when the resource bonus alone reads it (survey §9
question 9; §43); the numbers as the adventure part's data (§45); the new facts hashed only when
set (§46); a combination the bonus's artifact completes not assembled at the build (§44).

## Part I — the setup and the start

### 40. The setup's choices (GAM-BON-001, GAM-HCP-001)

`PlayerSetup` gains two fields (`h3-game`'s types; *agent's call* for every name):

- `bonus: Option<BonusChoice>`: `None` no bonus (the default, decision 58; the original's other
  start with the loading screen's steps gives none either, survey §1.5), else
  `BonusChoice::Artifact`, `Gold`, `Resource` or `Random`, in the original's code order (0 to 3,
  the record's +0x6C).
- `handicap: Handicap`: `None` (the default), `Mild` or `Severe` (0 to 2, +0x78).

Nothing is validated beyond the values, which the types hold: Artifact for a player with no hero
is accepted and gives nothing (A-66 accepted, decision 57, `ADV-QUIRK-70`); Resource under a
Random choice is accepted (the original's screen skips it; the engine draws the faction, §43); a
handicap for any seat, a single human's and a computer's included (the original's screen offers it
in the hot seat and network play only: the shell's rule; the wiki's "a human or a computer may get
one"). The host chooses both (the shell, the server, the env, `h3-experiment`); `h3-map`'s import
leaves the defaults (a map holds neither). Every `PlayerSetup` literal outside `h3-game`
(`h3-map`'s import and tests, the example `original_data`, `h3-sim`'s `tests/end.rs`, `h3-cli`'s
`ai/census.rs`) gains the defaults in the same pull request, `cross-lane` where the file is another
lane's (mechanical, as T3a's team).

### 41. The build's per-player step (GAM-RES-002 amended, GAM-BON-001 to -004, GAM-HCP-001)

`GameState::new` runs the original's per-colour loop (survey §1.2) for each player in the setup's
order (colour order; every player plays: no colour has neither a hero nor a town, survey §3):

1. **The starting row** (GAM-RES-002 amended, decision 54): the difficulty's human row for a
   player whose `human` is set, its computer row otherwise (the pack's, unused until now; E08
   decision 16's "every player the human row" ends). The original's draw of a computer's kind (P
   +0x34) is E31's: not drawn. *Amended by E31 T5h (AI-Q72; GAM-SET-005):* drawn first, before
   the row, for a computer (0 to 2 from the setup stream; a human's 3), so a game with a computer
   seat moves the stream's later draws.
2. **The bonus** when one is set (§42 to §44): Random drawn and kept as the player's drawn bonus
   (§46); the gold, the resource or the artifact given.
3. **The handicap's start** (GAM-HCP-001): each of the seven amounts r ← trunc(fl(r × f)), f the
   double 0.85 or 0.7, in `h3_kernel::arith::X87` at 53 bits (§48; A-65 accepted,
   `ADV-QUIRK-69`).

The bonus draws **from the setup stream**, after every other draw of the build and **before the
Artifact Merchants' stock** (`town::merchants::at_setup`, the stream's last draws), so the
merchants' picker sees the bonus's artifact marked given (survey §1.2). The treasuries are made
from the rows, the bonus's amounts and the handicap. A game with no bonus draws nothing more: the
setup stream, the merchants' stock and every golden replay's draws stay (decision 58). A campaign's
skip of the bonus is E20's.

### 42. Random, gold and the resource (GAM-BON-001 to -003; D-91 the reading's)

- **Random** (GAM-BON-001): with a first hero (§44) a draw of 0 to 2 (artifact, gold, resource),
  without one of 1 to 2 (gold, resource; D-91, decision 55; row GAM-3-1).
- **Gold** (GAM-BON-002): + 100 × a draw of 5 to 10.
- **The resource** (GAM-BON-003): by the player's faction (§43, §45): Castle, Necropolis,
  Stronghold and Fortress one draw of 5 to 10 added to wood and to ore; Rampart crystal, Tower gems,
  Inferno and Conflux mercury, Dungeon sulfur a draw of 3 to 6. A player with no faction (a start
  with no choice) gets nothing, as the original's faction outside 0 to 8 (no shipped colour). The
  engine draws each amount once (the original draws 3 to 6 first and discards it for the wood and
  ore factions): the streams are the engine's (ADR-0003), the distribution the original's.

### 43. The faction of a Random choice (agent's call; survey §9 question 9)

The resource reads the player's resolved faction (TWN-SET-001, `HeroPool`'s: a fixed choice, a
town's, or the build's draw for a start that reads it). A Random choice no start reads is drawn
today at the player's first tavern fill, from the taverns' stream (E09's design note §61). **The
resource bonus draws it at the build** when it needs it (the bonus Resource, or Random drawn as
the resource), from the setup stream with the fill's draw (uniform over the allowed factions), and
keeps it as the player's faction, so the first fill reads it and draws none. The original draws
every Random choice before the new game (a human's at the header's read, a computer's at the begin:
survey §1.1), so its faction too is fixed before the bonus. Only a game with a resource bonus and
such a choice moves its taverns' stream. Not chosen: the bonus after the first fill (its artifact
must draw before the merchants, which would split the bonus in two).

### 44. The artifact and the first hero (GAM-BON-004; D-92 the reading's, A-66 accepted)

- **The first hero** (D-92, decision 55; row GAM-3-2), derived by the build for each player and
  kept only for the bonus: for a human player, the hero its generating main town gets from a fixed
  pick (`PlayerStart`'s pick; a Random pick is the original's −1); else its first placed or random
  hero in the setup's order (`GameSetup::heroes`: the import keeps the map's object order, which
  T15a checks against survey §3's 46 colours where it is not the type order's first); else its
  main town's generated hero (a computer's, a Random pick's). None: no first hero.
- **The artifact:** a treasure from the random artifacts' picker (ADV-OBJ-006, class Treasure, as
  `random_artifact_of_level(2)`) on the marks the build's draws left (the bans, the victory's
  artifact among them, GAM-VIC-016, and every artifact drawn before), marked given: a new
  `h3-adventure` draw on the adventure state's marks beside the merchants' (*agent's call* for its
  name). Given to the first hero by `h3_heroes::HeroChange::AddArtifact` (HER-CHG-002: the first
  worn position that takes it, else the backpack's end; the original's `hero_give_artifact` with
  its flags 1, 1), on the build's store before it is shared. No first hero: nothing drawn, the
  drawn bonus still Artifact (A-66, `ADV-QUIRK-70`; row GAM-3-3). A refused give (no position, a
  full backpack: never at a start) gives nothing (*agent's call*).
- **A combination it completes** (SoD; Bow of Elven Cherrywood is the one treasure part): not
  assembled at the build; its player assembles it by the command, as after any pickup
  (HER-ART-006). The original asks the local human at once and builds a computer's (survey §1.2):
  the computer's is E31's turn, a prompt the clients' (*agent's call*; §54). Goal 0's test after
  the give (the original's third flag) never meets (the victory's artifact is never drawn): not
  run.

### 45. The numbers as data (adventure ruleset part v28)

ADR-0006 tier 1, in the adventure part beside the starting rows (GAM-RES-002's `adventure.toml`,
the adventure lane's pack; *agent's call*: the game's rules read the adventure part's parameters
as the rows do):

- **the bonus:** the gold's unit and range (100; 5 to 10); per faction (the core's keys) its
  resources and range (survey §1.2's nine cases);
- **the handicaps:** per level the percent kept (85, 70); the arithmetic is the original's two forms
  (§48);
- **the computer's factors** per difficulty row: its gold factor as a fraction (3/4, 1, 1, 5/4,
  3/2) and its resource raise (the quarter on wood and ore, and the (d − 2) sevenths on the six:
  none, none, none, one, two; the shape T15a's).

Each double the original multiplies by is the 53-bit rounding of its fraction (`X87::ratio(85, 100,
53)` is 0x3FEB333333333333), a unit test checking each against the executable's bits (survey
§1.6); `h3-kernel` gains nothing. Every replay's `adventure_ruleset_hash` moves with the part (a
header line, no state).

### 46. The state and the views (game state hash v46)

- `GameState`'s player record gains its **handicap** (read every day, §47) and its **drawn bonus**
  (`Option<Bonus>`: `Artifact`, `Gold` or `Resource`; none without a choice), hashed **only when
  set** (a flag of the players' encoding, as T10c's finder); the first hero is not kept. A game
  with neither hashes as before. *Agent's call:* v46 if the encoding of an unset player moves, else
  v45's extended (T10c's precedent); T15a decides at the build.
- **The views:** `PlayerView` gains `handicap` and `bonus` (the drawn kind), public: the original's
  in-play scenario information shows every colour's handicap and drawn bonus (survey §1.5). The
  amounts are not told: the player sees its treasury and its hero.
- No event: the start is the first observation's, as the taverns' first fill.

**The goldens:** 16 of the fixtures' adventure replays seat a computer (the goal maps and
`teams-conquest-s1`, all on Normal): their computer's treasury starts with the computer row, so
their hashes move from the start; the commands stay (no computer seat in them buys more than its
row; T15a confirms by replaying). The shipped maps' three end replays (`original/`) likewise, re-
recorded with the originals staged (the user's computer; until then `--with-original-data` fails
on them, which the lane HANDOFF names). Every other replay keeps its hash.

## Part J — the day's income

### 47. The income's order (GAM-DIF-001, -002, GAM-HCP-002; TD-33; `TWN-STUB-24` lifted)

`day_income` composes a player's income as the original's `player_daily_income` (survey §1.4):

1. **The six resources** as now (the mines, the towns' silos and Ponds, the heroes' artifacts and
   specialists, the armies' weekly resources); **the gold** as `player_gold_income`'s sum (the
   gold mines, the towns', the heroes' and garrison heroes') **without the Treasuries' interest**.
2. **A computer's gold factor** (GAM-DIF-002): trunc(fl(g × f)), f the difficulty's; a computer is
   a player whose `human` is unset now (read each day: a hand-over changes it, as the original's P
   +0xE2).
3. **A computer's resource raise** (GAM-DIF-001; Expert and Impossible; D-94 the reading's,
   decision 55; row GAM-3-6): wood and ore + t div 7, + 1 when k < t mod 7, t = trunc(7w / 4); then
   every one of the six + s div 7, + 1 when k < s mod 7, s = (d − 2) × its income after the
   quarter; k = (weekday + offset) mod 7 with the original's offsets (wood 6, ore 4; resource i 6 −
   i) and the calendar's weekday (`GameState::weekday`, the original's +0x1F63E) at the new day's
   income.
4. **The handicap** (GAM-HCP-002; D-93 the original's, decision 56): each of the six r ←
   trunc(fl(r − fl(r × c))), c 0.15 or 0.3; the gold trunc(fl(g × f)), f 0.85 or 0.7 (A-65: one
   below 70 % for some sums).
5. **The Treasuries' interest** (TWN-TRS-001) added to the gold outside both factors (TD-33, E09
   decision 244); the Ponds' resource is inside (step 1).

The town lane's `town::add_income` reports the Treasuries' gold apart (`cross-lane` in
`town/income.rs`, lifting `TWN-STUB-24`; the user's consent at the note's acceptance). Its readers
take the raised and handicapped income, as the original's (the Thieves' Guild's row, the
computer's weights through the public `day_income`, E31 T2d). A defeated player has no income, as
now.

### 48. The arithmetic (A-65 accepted, `ADV-QUIRK-69`)

Every product in `X87`: the integer exact (`X87::int`), the factor its 53-bit value, `times` and
`minus` as the FPU rounds, then `trunc` (`crt_ftol`); no float. As survey §1.6: mild exact,
severe's start and day's gold one below 70 % for some amounts, the day's six never; the computer's
factors exact (computed the same way all the same). A property checks the products against the
doubles' products in exact rationals, as T10c's for the score.

## Part K — elsewhere

### 49. The wire, the env, the server, the clients

- **The wire** (`h3-protocol`, its version the server lane's; `cross-lane` in the task that adds the
  views, the global trap): `PlayerView`'s `handicap` and `bonus`.
- **The env** (`h3-sim`, the AI lane's): a seat's bonus and handicap among `AdventureEnv`'s setup
  choices, none by default; `cross-lane` only where its build breaks, else its inbox; the
  encodings unchanged.
- **The server** (its inbox): a hosted game's seats choose both in its lobby, the setup as the
  shell's.
- **The clients** (decision 59, `cross-lane` in T15c): `h3_client::begin::Game` hands its
  `bonuses` and `handicaps` into the setup's players (the screen's `Bonus` to `BonusChoice`, its
  handicap to `Handicap`), lifting `CLT-STUB-9` and `-10`; the save's `[save]` table as E27 §46.3
  and the client lane's `TRAPS.md` say (read first); the map client's in-play scenario information
  (E24) from `PlayerView`, its inbox.
- **`h3-experiment`'s spec** (`cross-lane`, as decision 42): each player's bonus and handicap, for
  batch GAM-3.

### 50. Replays, properties, benchmarks

- **Replays** (adventure replay format **v35**): `PlayerChoices` gains the bonus and the handicap
  (written only when set; an older replay reads none, decision 58). New goldens on fixture maps:
  each bonus kind (Random with and without a first hero, Artifact on a first hero that is not the
  list's first, Artifact without a hero, the resource of a Random choice), mild and severe through
  a week's incomes, a computer on Easy, Expert and Impossible through a week (the raise's days).
- **Properties:** with no bonus and no handicap a game plays as before (random setups); a
  handicapped income never exceeds the same income without; a week's raise sums to its quarter
  and sevenths for an unchanged income; the products equal the exact rational ones.
- **Benchmarks:** `day_income` runs each day for every player and in the computer's and the
  Thieves' Guild's reads: T15b measures the day workloads against `master` at its first build
  (skill `homm3-bench-regression`).

### 51. Versions, rule ids, quirks, stubs

- **Versions:** game state hash v46 (or v45 extended, §46), adventure ruleset part v28 and
  adventure replay format v35 (T15a); `h3-protocol`'s at T15c (the server lane's). Unchanged: the
  adventure state hash, the map import, the action encoding.
- **Rule ids** (survey §8): `GAM-BON-001` to `-004`, `GAM-HCP-001` (T15a), `GAM-HCP-002`,
  `GAM-DIF-001`, `-002` (T15b); GAM-RES-002 amended (T15a), GAM-RES-003 amended (T15b: the
  computer's bonus and the handicap no longer "not modelled").
- **Quirks:** `ADV-QUIRK-69` (A-65, accepted, no flag; T15a, the day's gold T15b), `ADV-QUIRK-70`
  (A-66, accepted; T15a).
- **Stubs:** `TWN-STUB-24` lifted (T15b), `CLT-STUB-9`, `-10` lifted (T15c); both `cross-lane`.
- **Disputes:** D-91, D-92, D-94 the reading's (decision 55), D-93 the original's (56).

## Part L — batch GAM-3 and the cut

### 52. Batch GAM-3 (survey §6; decision 60)

The seven rows as planned, with the harness's additions (each row's bonus pressed and the hot
seat's handicaps; the drawn bonus at game +0x1F864 + c and the day's income at P +0x108 read from
memory; the capture harness is a common path), run once the user's computer is attached and
`h3-experiment`'s spec has the choices (T15c); the engine's half on writer maps, as GAM-2's. A row
against its reading opens a fix task before the audit.

### 53. Shared and `cross-lane` work; the building tasks; the exit criteria

**Decision 61** (the user after the note, ADV-Q67's last round): the note, the draft, the cut and
the agent's calls as written, with the `cross-lane` changes below.

**Shared:** T14 (`shared/e10-t14`): the draft applied to ADR-0017 (points 1, 8, 9, 10);
`docs/03-domain.md`'s terms (the starting bonus, the handicap, the computer's difficulty bonus);
`docs/06-security.md`'s line (each player's handicap and drawn bonus public; the choices the
host's). The audit's `shared/` task amends them as built. **`cross-lane` elsewhere:** the
`PlayerSetup` literals (T15a), the town lane's `town/income.rs` (T15b), `h3-protocol`, the clients
and `h3-experiment` (T15c), `h3-sim` only where its build breaks. **The inboxes:** server, AI and
map client (T15c's notes), town (T15b's change told).

**The building tasks**, in rounds of one or two (each task's cut confirmed at its start):

| Round | Tasks | Content |
|---|---|---|
| 2 | **T14** | `shared/`: the draft applied, the glossary, `docs/06-security.md` |
| 3 | **T15a** | the setup's choices, the build's step (the rows by seat, the bonus with its first hero and faction, the handicap's start), the numbers as data, the state (§40 to §46; game state hash v46, adventure ruleset part v28, replay format v35; GAM-RES-002, GAM-BON-001 to -004, GAM-HCP-001; `ADV-QUIRK-69`, `-70`); the goldens rehashed (the three originals when staged) |
| 4 | **T15b** | the day's income (§47, §48; GAM-DIF-001, -002, GAM-HCP-002; `TWN-STUB-24` lifted `cross-lane`; measured at once) |
| 5 | **T15c** | the views and the wire, the env, the clients' stubs, the experiment's spec, the new goldens (§46's views, §49, §50; `cross-lane`) |
| 6 | **T16** | batch GAM-3 (§52; needs the user's computer) |
| 7 | **T17** | the audit against the exit criteria; the ADR as built (`shared/`); increment 3 closed, and E10 with it (the README's row, `BACKLOG.md`) |

*Agent's calls:* the start whole in one task, so the hash and the replay format move once (T15a);
the income apart, being a hot path measured on its own (T15b); every reader and the `cross-lane`
changes outside the engine last (T15c), so the batch follows the build.

**Increment 3's exit criteria:**
1. A setup carries each player's bonus and handicap, none by default; the import, a hand-built
   setup and an older replay build as before (decision 58).
2. The build gives each player its seat's starting row, the bonus as the original (Random gold or
   resource without a first hero; the faction's resource; a treasure to the first hero, nothing
   without one), then the handicap on all seven (GAM-RES-002, GAM-BON-001 to -004, GAM-HCP-001;
   D-91, D-92; A-66).
3. The day's income as the original: a computer's gold factor and resource raise, the handicap on
   the six and the gold, the Treasuries outside (GAM-DIF-001, -002, GAM-HCP-002; D-94; TD-33).
4. The arithmetic exact against the original's doubles (A-65).
5. Each player's handicap and drawn bonus public in the views and on the wire; the env, the
   clients (`CLT-STUB-9`, `-10` lifted) and the experiment's spec choose them.
6. Every new rule has its id, source and tests; the gates pass (coverage, determinism with the new
   and rehashed replays, the benchmarks at their baselines); batch GAM-3 run and scored, its rows'
   rules `verified`.

### 54. Risks and open points

- **The three original replays** move with the computer's row: re-recorded once the originals are
  staged (T15a if the user's computer is attached, else a residual in the lane HANDOFF until then).
- **The import's hero order** is taken as the map's object order (§44): T15a checks it on the 46
  colours (original data).
- **A combination** the bonus's treasure completes is not assembled at the build (§44): no shipped
  map starts a hero with the other parts of Bow of the Sharpshooter (T15a checks with the census).
- **Not built here:** the computer's kind draw and its other reads at the start (E31), the
  tutorial's Random for every colour (decision 1), the campaigns' bonuses (E20), the network
  game's records (the host's).
