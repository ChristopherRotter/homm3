# E31 — design note (working detail; not binding)

The handover beside ADR-0030 (`docs/adr/0030-original-computer-player.md`, the draft until AI-Q32). E31 is
closed (2026-12-23); the file stays because the code, the trace specs and the capture harness cite §1,
§2 and §5. The reading: `docs/rules/surveys/E31-computer-player.md` (cited as §n).

## 1. The traces (decision 1; written at T1b)

A few short traces, a computer player's first days compared decision by decision where the
engine's state can be made to equal the original's. Not a gate corpus.

**Maps:** three small maps compiled by `h3-experiment` (`experiments/specs/E31-trace-*.toml`, the
ai lane's), everything placed so that no setup placeholder draws: no random object, monster, hero,
town, resource or pile; each placed hero with its army, skills, spells and experience given; no
wandering monster within reach in the trace's days (their aggression is a setup draw) and no battle
between two computers (§2.2: the original simulates it, decision 7 of the ADR draft); one human
seat far away that only ends its turns.

| Trace | Map | Difficulty | Days | Compares | With |
|---|---|---|---|---|---|
| T-A | one computer town (Castle) and two heroes, mines, piles, chests, a few visitable objects the engine has | Normal | 1–7 | the heroes' order, each destination and end tile, the visits and their answers, the resources | increment 2 (days 1–3), 4 (to day 7) |
| T-B | T-A's with a Grail and two Obelisks, an Expert computer | Expert | 1–7 | T-A's fields, the Grail (target, refreshes, dig, building), the generator's state after the turn start (experiment X1) | increment 5 (T5h: equal on days 1 to 7) |
| T-C | two computer towns, a Tavern, a Marketplace, the gold short for the first builds | Hard | 1–7 | the builds, the trades, the hires, the recruits, the garrison, the guild's and the stock's buys | increment 3 |

**What is compared:** after each computer turn, the heroes (tile, points, the destination fields
+0x35 to +0x41, army), the player (resources, the record at 0x692950 + 0x98 × colour: the weights),
the towns (built, garrison, the visitor). The draw-free decisions (builds, hires, recruits, trades,
answers: §4.4 has no draw in them) must be equal. A destination is equal when the best candidate's
score is more than 100/76 times the second's (the noise of §1.9 cannot reorder them); otherwise it
is recorded as noise-bound, and only its membership in the candidates is compared.

**Harness (built at T2k):** the runbook's "The computer's trace (E31 T2k)" in
`clients/capture/README.md` (`h3trace.py run`, `parse`, `diff`; `xdd.c` section 12's hooks of the
computer's turn, whose memory cannot be polled while no human sees its heroes); the engine's side
`h3 ai trace` (`h3-cli`'s `src/ai/trace.rs`) with the memory's opt-in record. Learned at T-A: seed
the original's generator; force its destination noise (`H3AINOISE`, the call at 0x42FBE9) to the
engine's draws, so that every destination compares, not only those that are not noise-bound; write
the engine's setup draws (chests, the start's level-ups of placed heroes) into the original before
the first computer turn; keep what an increment does not port idle on the map (T-A's daily drain, no
Tavern, no wood or ore; AI-Q44). Learned at T-C (E31 T3g): write the treasury, the tavern offers
with their heroes, the guilds' slots and the merchants' stock as the engine's, and the offers again
before each computer turn (a hire's next offer is each side's draw); give the humans a town (a
player without one loses on day 7); compare the towns by their records' index and the end of each
turn, the mean weight at the middle (a payment with trades sets it again); tune the map on the
engine's side until the days hold the decisions to compare. Since T7d4 a new trace also needs each
hero's fight factor written into the original (+0x47A, CPU-SIM-014; `sync` in `h3trace.py` does not
yet, the lane's queue), and since T7d6 a battle between computers is decided at its start under
`faithful` on both sides, each from its own draws. The traces' outputs stay uncommitted (ADR-0009);
their results go into the rule catalog's sources (`observation`).

## 2. The confirmation experiments (the second look, T1b)

Two readings decide a classification and want the original's behaviour seen (Q30):

- **X1, the turn start's reseed** (§4.4): on T-B, the C runtime's seed read after
  `player_puzzle_target` 0x4BAE50 returns on days 2 to 4: expected colour × 424 909 + 423 869 while
  no piece is uncovered, the same on each day.
- **X2, the records across games** (§4.6): in one process, a first game to a computer's turn
  start; then a second game loaded in which a computer hero levels up as a defender before its
  player's first turn (the human attacks it on day 1 and loses); the record's gold weight (+0x90)
  read at the level-up: expected the first game's last value, not 0 or a fresh one.

**X1 ran at E31 T5h** (trace T-B): every seed as read (the colour's while no piece is uncovered,
the Grail tile's and its two draws after the Obelisk, none once the Grail is dug); the user
(AI-Q71): recorded, not reproduced, so the port keeps ADR-0030 points 5 and 8 (no reseed).
**X2 was dropped** (AI-Q60): the port starts its records empty whatever it shows, so the reading
stays its source and the quirk candidate stays not reproduced.

## 3. What the port needs from the other lanes (the seam)

| Need | Where | Lane | When |
|---|---|---|---|
| The pathfinder's query with an overlay (the boat marks, §1.3, §1.10) and the original's fog test for a computer (ADV-MOV-008) | `h3_adventure::search` (built: the original's computer pathfinder, the marks and the fog the caller's, `SearchAsks`, `SearchFog`) | ai, `cross-lane` (AI-Q41) | done at T2i0 |
| Each object's contents and guards read as the original reads them (the faithful policy reads the whole state) | `h3-adventure`'s public accessors | adventure | increments 2, 4 |
| A town's buildable set, prices and growth as the original's build choice reads them | `h3-towns`, `legal_commands` | town | increment 3 |
| The hero's derived values (the spells and masteries, the movement) | `h3-heroes` (ADR-0013 point 2) | adventure | increment 2 |
| The level-up's and the retreat's computer facts (ADV-STUB-8, lifted at T7f5; ADV-STUB-9) | `h3-game` | adventure | increment 4 |
| The rule rows of §3.6 decided (the quick battle, Dimension Door's points, the Castle Gate, the Shipyard, the patrol, the artifact price, the defender's split) | their lanes | battle, adventure, town | their decision; the policy plans as a human until then |
| A computer seat in the env and the server | `h3-sim`, `h3-protocol`, `h3-server` | ai (the server's `cross-lane`, AI-Q60) | increment 5 |
| The player's world for the fair variant (§5) | `h3-adventure`, the towns' crates, `h3-game` | ai, `cross-lane` (AI-Q82), each part then its lane's | increment 6 (T6e1 to T6e4) |

## 4. The memory (ADR draft point 5)

`Memory` per computer player, from §4.6: carried between its turns: per hero the destination
(+0x35 to +0x40) and the points beyond (+0x41); within a turn: the phase cursor (start, first
pass, middle, second pass), the heroes done (the original's sleep +0x11C), the must-go (+0x43),
the record's weights (+0x128 f64[7], their means +0x160, +0x164), the Grail target (+0x39), the
Eye value (+0x04), the gold weight (+0x90), the danger map, the threats (+0x11D per enemy hero, a
town's +0x3) and the hero values (+0x109, +0x47A to +0x48E, f32). The hero values are read in other
players' turns by the quick battle (§4.6); the policy's own answers in other turns read the record
of its last start. The patrol (+0x44 to +0x46) is the map's (the adventure lane's state).

**For the whole game** the memory keeps each hero type's two draws of the fight factor (T7d4,
CPU-SIM-014: drawn at the player's first turn's start; the original's +0x47A, which no engine rule
reads, so it stays the policy's) and, in the fair variant, what its player last saw left in each
Black Market and at the Artifact Merchants (T7d1, `computer::stock`); **for the week**, in the fair
variant, what its own visits left (T7c1, `computer::left`).

## 5. The player's world (T6d; the checkpoint AI-Q82)

The fair variant (ADR-0030 point 14 as amended at T6d) runs the port on its player's **world**: a
copy of the game in which everything the player may not know (`docs/06-security.md`'s lists, as
`h3_game::observe` builds them) is the projection's fact or a plain guess from public facts. The
checklist is survey §5.2 (46 rows since T6e4b1, checked by row against the projection and the port's
read sites). The tasks that build it (T6e1 to T6e4) delete what they build here.

**The shape.** `GameState::world(&self, rules, viewer, seed) -> GameState`, assembled from one part
per context, each beside its `observe` as trusted tooling (as `h3-battle`'s `world.rs`): the
adventure map's (`AdventureState`, with its static map rebuilt for the viewer), the towns' (the town
store and its records) and the game's own (players, treasuries, decisions, the heroes' details, the
tavern and the pool, the streams). `choose_fair(state, rules, player, memory, rng)`, `choose`'s
signature, draws the world's seed from `rng`, builds the world and runs the port on it, unchanged
but for one switch: its searches' fog is `SearchFog::Human` (AI-Q41: the fair one plans as a human),
where the faithful passes `Computer` (`plan/reach.rs` twice, `plan/field.rs`, `plan/danger.rs`,
`start.rs`). A fair player's memory only ever sees worlds, and one answer of its player's own
listing (a dig on an event's tile, below), so it holds nothing hidden; a host never
hands one variant's memory to the other. Its battles stay `h3_battle_ai::choose_fair`'s (E26). The
rules that call the computer's numbers (point 6: the level-up's default answer, the defender's
split) are rules and read the game. The defender's split (T7d5, CPU-ANS-012) is one computation for
both variants: what it reads of the attacker (its stacks, its hero's attack and defence, that its
Tactics is lower) the battle shows the defender from its start. The quick battle (T7d6, GAM-BAT-018,
`faithful` alone) is a rule too: a battle with no human side opens for no seat, so neither variant
plays it. The fight estimate (CPU-SIM-012) reads the asking hero's factor alone, always the player's
own, so the fair one guesses no other player's (T7d4).

**The properties** (each part's tests, then `choose_fair`'s; the exit's):

1. *Invisible:* the viewer's observation of the world is its observation of the game.
2. *One projection, one world:* two games with the same observation for the viewer give equal
   worlds (by the world's canonical encoding), so `choose_fair` gives them one command and one
   memory. The pairs come from generators that move only what the viewer may not know (another
   player's treasury, a hidden count, an unseen hero or town, the terrain under the fog), each
   part's beside its world, as `hidden_state_never_changes_an_observation` does for `observe`.
3. *Idempotent:* the world of a world is that world.

Properties 1 and 2 with the engine's rule that a refusal tells nothing hidden (`docs/06-security.md`)
make every fair command one that the game accepts; the sweep checks it (T6g).

**Ids and indices.** The world keeps every id the projection shows: the players, the `HeroId`s
(public looks), the `TownId`s (ADR-0028 point 3: a seen town's id counts the towns before it),
tiles, and an object's type and anchor, which the commands name. Object, boat and monster indices
are hidden (objects are listed in map order, never by index): the world's objects are numbered
anew in map order, so property 2 holds exactly, and every per-object table moves with them. No
command and no memory field holds such an index (the memory holds tiles, `HeroId`s and `TownId`s:
checked at T6d). **The towns** (AI-Q82 (3)): every `TownId` up to the highest the viewer sees
(the town store, the static map's town list and the counts of row 21 are read densely:
`Gates::read`'s `map_while`), an unseen one a neutral placeholder with no place on the world's
map (no owner, its type's standard set without a fort, an empty garrison, no hero), none beyond.

**Built at T6e1** (`h3_adventure`'s `state/world.rs`, `AdventureState::world`; its module
documentation is the record): the fog (the deep fog `StaticTile::HIDDEN`, the fringe by
`ADV-QUIRK-1`, a wandering monster on it in either profile, an object seen in part whole, a blocker
cut to the tiles shown), the objects numbered anew with their tables, the towns' slots (a
placeholder right before the next seen town, on no tile), the heroes, their boats and the empty
ones seen, the explored layers, the viewer's flags and knowledge, rows 1 to 3, 5 to 8, 20, 21, 23,
40 and row 11's army.

**Built at T6e2** (AI-Q84: whole; `state/world/contents.rs`, its module documentation the record):
every hidden part of a seen object, its observation's fact or a plain guess, the viewer's own
knowledge kept: a monster at its word's middle count (E31 T7c2; the least before), every guard none
but a mine's (its owner's team's, else what its hint shows) and a bank's (the level its team's hint
names); a map garrison at the viewer's level (its words' middle counts at two Taverns, a week's
growth of each creature at one: E31 T7c2; one nobody owns three weeks' growth at one, and three such
stacks of level 3 where nothing is shown: E31 T7c3); what an object gives its least or none (an
artifact lying in sight itself since E24 L5, whose observation names it; before, a placed one's
identity was none too); the mines', Shipyards', quests' and
Black Markets' parts; the weekly, dwelling, camp, fountain, spring, merchant, emptied and sold
blocks. What the game shows beside the map (a map garrison's level, an open window) is the caller's
(`WorldShown`, AI-Q84); rows 9, 10, 12 to 16, 22, 32 to 37 and the new rows 41 to 45 are built; row
27 moved to T6e4.

**Built at T6e3** (AI-Q85: whole; `h3_towns`' `world.rs`, `Towns::world` and `TownShown`, and
the towns' arms of `h3_adventure`'s `world.rs` and `world/contents.rs`; their module
documentation the record): the town store's slots up to the highest town the viewer is shown,
placeholders below it (the part's first record's faction, a neutral standard set without a
fort); a town shown its buildings (its owner, an ally's visitor's player) as the view shows it
(the guild's shown slots, the view's fourteen counts); every other shown town a guessed record,
its faction's standard set (`town_buildings_setup`'s without the draw) with the chains of the
facts it is shown (its view's fort and Capitol; the top level's hall and the Grail building and
Silo its income implies), nothing forbidden, available or in its guild, Portal or Pond; a name
from its view, an Aurora set where its buildings show, no events. On the map: another's town's
garrison its upper bar at the viewer's level (as a map garrison's), no garrison hero but the
viewer's own (the observation names none), a loose formation, a boat spot its owner's team's,
the towns' sea points the viewer's own. What the viewer is shown of each town (`TownShown`) is
the caller's, as `WorldShown`: `GameState::world` passes its town views' levels at T6e4. Rows 17,
18, 24, 29 and 38 are built. **Property 1's one gap:** the popup's top-level mark of a garrison
hero (TWN-VEW-001, `TownOwnerView::garrison_hero`) of another player's town is not kept (no hero
id to keep it with); T6e4's property states it.

**Built at T6e4a** (AI-Q86: T6e4 cut in two; `h3_game`'s `state/world.rs`, its module
documentation the record): `GameState::world(rules, viewer, seed)` assembled from the three
parts, each given what the game's own observation of the viewer shows: the heroes' types and the
armies the game shows (an ally's, a meeting's: `WorldShown::army`, new), each map garrison's and
town's level by its object index, the open window (a hire window or a market on the map), the
Artifact Merchants' window (a town's market with its Buy screen), each town's level of its view
(`TownShown`). The game's own: every stream and the master seed from `seed`; another player's
treasury empty (row 25) and its turns without a town none; another player's decisions and every
rest none, the viewer's with the objects they name by index renumbered by type and anchor and its
battle as its side knows it (`BattleState::determinized`, E26's world); the hero store up to the
highest id the world keeps (the heroes on its map and in garrisons, the viewer's tavern heroes,
the heroes the conditions and the quest log name), each the viewer is shown the details of as it
is, every other its type's starting record (rows 11's and 28's details: GAM-HER-001's defaults
without a draw, which give the spell book its type starts with and the Catapult every record
wears, where the table below said no artifacts), an id below the highest kept and not kept the
first type's (the store is read densely), the level seeds drawn anew; each tavern hero of the
viewer's as its view shows it (row 39: the view's spell points, not the maximum; its backpack's
hidden places, which the view counts, the last shown again, not none, so that property 1 holds);
the pool (`HeroPool::world`, the town lane's file): the types out of the map's game out, the
world's heroes' types taken by their owners and recorded, the viewer's tavern as it is with its
heroes' away records at their day's maximum, every other type free with every colour's bit; the
calendar's conditions, the timed events that fire for the viewer today and its own build's town
events. **Property 1's gaps** now three: T6e3's garrison-hero mark; an open garrison exchange's
view, which names its garrison by object index (a leak of an index, the adventure lane's inbox);
until T6e4b row 27's guards. Rows 11's and 28's details, 25 and 39 are built.

**Built at T6e4b1** (AI-Q87: T6e4b cut in two; the module documentation of `h3_game`'s
`state/world.rs`, `h3_adventure`'s `state/world.rs` and `world/contents.rs` the record): every other
player's heroes' points (row 31) their world's day maximum, none spent (`AdventureState::start_turn`
on the world: their world's details and army, no week marks, the towns' sea points 0 and the seen
Lighthouses' flags); another computer's kind (row 46, new: the original's +0x34, its heroes'
movement bonus; the Thieves' Guild alone shows it, from level 3 since T7f4, and the world does not
take it from there) its seat's start, 0. The viewer's open offer is the adventure part's
(`WorldShown::offer`, the caller's): a guarded artifact's or scroll's named stack alone at its
word's middle count, a monster's price to join its count, a dwelling's guards' creature and word its
week's guards alone at the word's middle (row 27; the least before E31 T7c2). For the world of a
world to keep the question's guards, `question_guards` tells an artifact or scroll by its kind, not
by what it carries (equivalent in every game: `visit_artifact` takes one that carries none unasked);
property 1's row-27 gap is closed, two remain (T6e3's garrison-hero mark, the open exchange's
index).

**Built at T6e4b2** (AI-Q88: whole; `h3_game`'s `state/world/grail.rs`, its module documentation
the record; the design's "else its target" read the hidden Grail and was replaced): rows 4 and 19.
The place: where the viewer's puzzle shows a view, each tile of the map (level, row, column)
*fits* when the view it would lay (the tile less the view's Grail place, shifted by the tile's own
draws) agrees with the tiles shown, off the map where shown off it, on it with the shown terrain
wherever the viewer knows the terrain (explored or fringe); one placement among the fits: the
first fitting tile; several: the first whose view shows no tile the viewer knows, else the first
(the Obelisks keep their value, and the computer's pick in the world finds no tile to dig until
the puzzle singles a placement out); no view: no Grail. The world of a world picks it again (its
view shows the known terrain and the deep fog). The presence: buried, but where the viewer is
shown the Grail as its own (a hero whose details it is shown carrying it, a town of its own with
its building; the game records no finding team). The finder (GAM-SCO-001) the viewer's alone. The
adventure part keeps both as the caller's (`WorldShown::grail`); its static map counts the
numbered Obelisks it does not keep (property 1 broke on any map with an unseen Obelisk: the
observation's count of them is public).

**Built at T6f1** (AI-Q89: T6f cut in two; `h3_game::computer::choose_fair`, CPU-TRN-007):
`choose`'s port (`play`) on the player's world, `GameState::world(rules, player, seed)` with the
seed drawn from a copy of the stream (the policy's own draws in `choose`'s order, as
`h3_battle_ai::choose_fair`'s). The world is built only when the port would play (`plays`: no
other player's level-up holds the game, and the player acts, has a decision or a level-up, or
its memory holds an errand of the day; facts the player knows), so a host asking every player in
turn pays one world per command, not per player. The fog is the planner's (`Planner::fog`), passed
from `choose` (`Computer`) or `choose_fair` (`Human`) through the turn's frame, the hire's
prospects and the walk's replans to the three planning searches (`plan/reach.rs` twice,
`plan/field.rs`); the threat searches (`plan/danger.rs`, `start.rs`) run mode 3, which has no fog
test, and pass `Computer` for both. Its memory is a plain `Memory` (no variant mark: the host keeps
them apart, T6f2). Checked: on the planning fixture's three days and on its own world and a pair
(another treasury), one command, memory and stream; on the five played maps for a week and on
random towns, every player fair, every command applied and the game's own world giving it again.

**Built at T6f2** (AI-Q90; `h3_game::computer::Variant`): every host plays one variant for a game's
life, every seat it hosts alike: a player's commands by `Variant::choose`, its battle sides and the
neutral seat by the variant's battle seat (`h3_sim::computer::fight`: `h3_battle_ai::choose` or
`choose_fair`). The hosts: `h3_sim::computer::Host` (`play`, the env's seats, `h3 ai computer` and
`sweep` with `--variant`) and the server's game session, whose variant is the offer's `Computer`
(`Fair` the fair, `AllSeeing` the faithful), named at each hosting.

**The streams.** The world's master seed and its streams (the game's, the towns', the taverns')
come from `seed`. The port reads none of them (its draws are the caller's, ADR-0030 point 8:
checked at T6d): they matter for the hygiene (no server-only stream in a world) and for guesses
that sample later.

**The replacements** (survey §5.2's rows; F the projection's fact, G a plain guess from public
facts, N none: absent or empty; the part that builds it; AI-Q82 (2): plain guesses first, each
measured, better ones later):

| Rows | What | Replacement | Part |
|---|---|---|---|
| 30 | Town Portal's narrowed destination | F: every town of the team is seen (the team's explored layer) | none needed |
| 6, 7, 23 | The candidates, the fog test, the prospects' search | the fog (built at T6e1), with the fair switch (`SearchFog::Human`) | ai (built at T6f1) |
| 26 | A computer ally's plans | its plans recomputed on the world's ally (its towns, heroes and empty treasury built) | none needed |

The difficulty and the players' `human` flags are public (setup facts; the difficulty has no field
of the observation yet) and stay. **Guesses that change the play** (kept in the first version,
measured at T6g and in increment 7's head-to-head): an empty Pandora's Box is worth 0, a town's or a
player's garrison at level 0 looks free, an unvisited Seer's Hut is worth its floor and an unvisited
Quest Guard never opens, a placed artifact is worth the least (its value since E24 L5,
`POLICY_VERSION` 46, not measured yet), an unknown bank is its first level,
start-sized enemy armies underestimate the threats; another team's town is its standard set with
what it shows (no Castle Gate, no dwelling past the second, no guild spells), its garrison hero
dropped. Three of the first version's guesses were replaced at T7c, measured by ablation: a count
known by its word (its least, now its middle: +0.18 of the day-28 score on generated maps 0 to 99,
where it was chosen; on fresh maps the variant then plays even, `E31-log.md` T7c2, T7c4), a garrison
known by its creatures (one of each, now a week's growth: no gain in score, attacks lost on the
other player's towns 24 to 13 %) and a map garrison nobody owns (empty where nothing is shown, now
manned as maps man them: Fort Noxis 0.225 to 0.450, no other game of the duel changed, T7c3). A
guess for a town's garrison at level 0 and a placed artifact at the mean value were tried and gained
nothing. A dig's refusal on an event's tile is not in the world, which would show it on tiles no hero
stands on; the policy asks its player's listing where it would dig and remembers the refusal until
the week turns (AI-Q98, T7f3; CPU-TRN-007). (A boat's landing on an event's tile, AI-STUB-45: lifted
at T7a, the world keeping the refusal on the explored coast.)

**What the policy remembers for its world** (E31 T7c1, T7d1). The Artifact Merchants' and a Black
Market's stock has no entry in the world while its window is closed to the player; a sold-out one
has its entries, empty. The fair variant fills the gap itself (`h3_game::computer::stock`): it opens
the merchants' window at a visit before it plans the purchases (CPU-TWN-029), values a stock it
never saw at its mean over the artifacts not banned, and one it saw at what was left then
(CPU-OBJ-017), kept in the policy's memory for the whole game. It opens no window for an artifact it
knows is not there. And a world has no history: what its own visits emptied is full again in the
next call's, so the policy keeps what they left until the week turns (`computer::left`,
CPU-TRN-007). What the original gives an unexplored tile, the fair variant gives the explored tile
that uncovers one, and a gate or monolith whose exit its world does not hold (`plan::frontier`).

**The cost.** A world a call: the static map rebuilt for the viewer (XL 41 472 tiles and its
objects), the towns, the heroes. **Measured at T6e4b2** (`h3 ai computer --worlds true`: the
acting player's world built before each computer's command, `h3_sim::computer::play_with`; the
release build, callgrind collecting `GameState::world`): on `computer-turns-towns-36`'s games
(36 × 36, 7 843 computer commands) 0.84 M Ir and 0.075 ms a world, 0.59 s added to the run's 1.62 s,
about 28 % of `choose`'s own 3.0 M Ir a command; on Myth and Legend (XL, eight computers,
Impossible, days 1 to 7) 46 M Ir and 3.3 ms a world, 11.6 s added to the run's 12.4 s, so a mean turn
of about 450 ms for the faithful's 220 ms, past point 13's 300 ms. Of the XL world, the adventure
part is 86 %: the fringe test per tile (`fog::on_fringe`, its eight neighbours read anew at each
tile and each object's tile, through `Sight::shows` and the blockers' `cut`) 61 %, the game's
observation 14 %; the Grail's scan below 1 %. On the town map the observation is 52 % (the heroes'
facts, `derive_battle_hero`), the adventure part 41 %. So before the host's cache, a fringe plane
built once a world (as the observation builds its own) is the first cut; if T6g's sweep still finds
a game over its budget, the static part (the fog's map and the seen objects' records) is cached by
the host until the viewer's explored tiles or an object change, an optimisation that changes no
choice.

**Cut at T6g** (AI-Q91, `cross-lane`; no world changed, the property `h3-adventure`'s
`state/tests/world_sight.rs`): the adventure part's `Sight` is two planes built once a world from
`fog::Sight::of` (the tiles seen whole; the tiles near, explored or on the fringe), a footprint's
tiles read from them a row of eight columns at a time (a blocker's cut, a typed object's test),
the deep fog's loop row by row, and `Visits::remembered` looks the viewer's and its heroes' bits
up once. On Myth and Legend (XL, Impossible, days 1 to 7, 3 557 worlds): 3.30 ms a world → 1.82
(the planes) → 1.62 (the set bits) → 1.39 ms (the windows, the marks); of what is left (callgrind
on days 1 and 2 before the windows) the game's observation is about half (its objects' test by
`MapObject::tiles`' 48 offsets, the heroes' views) and `StaticMap::finish`'s hash about a tenth,
neither the world's own code (a faster `TileMask::offsets` would move a dozen other workloads
past their 2 % gates). The slowest game (that map, faithful profile, Impossible, fair) 307 ms a
turn → 286 ms, under XL's 300; the sweep's numbers in `E31-log.md` T6g. The host's cache stays
the next cut, not built.

**Cut again at T7c6** (AI-Q99, `cross-lane`; no world changed): `GameState::world` builds no observation
any more, it asks the functions of the parts it needs; `Sight` tells most objects by one bit (the
anchors whose window holds a tile seen, those whose window is all seen); the static map's hash is
computed only for who asks. A world on S 2.08 M → 0.63 M Ir, on XL 12.48 M → 1.96 M, its share of
`choose_fair` 51 → 24 % and 58 → 18 %. The host's cache is still not built.

**Who builds, and the cut** (AI-Q82 (1), (4)): the ai lane, `cross-lane`, all three parts; each
task tells the owning lane in its inbox, which then owns its part with a trap (a change of what a
viewer may know changes the world in the same change). T6e1 the adventure map's world (the fog,
the objects numbered anew with their per-object state, the towns' slots, the heroes' places,
armies and boats: rows 1 to 3, 5 to 8, 20, 21, 23, 40, row 11's army); T6e2 the objects' contents and guards (rows 9, 10, 12 to 16, 22, 32 to 37, 41 to 45); T6e3 the
towns (rows 17, 18, 24, 29, 38; a town's garrison, formation and boat spot, the towns' sea
points); T6e4 the game's part (rows 4, 11's details, 19, 25 to 28, 31, 39, the streams, the Grail's
presence), `GameState::world` and the three properties, passing the adventure part's `WorldShown`
(the heroes' types, the map garrisons' and towns' levels, the open window) and the town store's
`TownShown` (each town's level of its view), the cost measured; cut in two at its start (AI-Q86):
T6e4a the assembly and the game's own fields, T6e4b the Grail, row 31's points, row 27 and the
cost, itself cut in two (AI-Q87): T6e4b1 rows 31, 27 and 46, T6e4b2 the Grail and the cost. Then
T6f `choose_fair` with the fog switch and the hosts' choice (cut in two, AI-Q89: T6f1
`choose_fair` and its property, T6f2 the hosts), T6g the close.
