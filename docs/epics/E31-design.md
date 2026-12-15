# E31 — design note (working detail; not binding)

The handover beside ADR-0030 (`docs/adr/0030-original-computer-player.md`, the draft until AI-Q32). Each
task that builds a section deletes it (`docs/adr/README.md`, "Keep ADRs short"); the file goes when
E31 closes. The reading: `docs/rules/surveys/E31-computer-player.md` (cited as §n).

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
`h3 ai trace` (`h3-cli`'s `src/ai/trace.rs`) with the memory's opt-in record. Learned at T-A:
seed the original's generator; force its destination noise (`H3AINOISE`, the call at 0x42FBE9) to
the engine's draws, so that every destination compares, not only those that are not noise-bound;
write the engine's setup draws (chests, the start's level-ups of placed heroes) into the original
before the first computer turn; keep what an increment does not port idle on the map (T-A's daily
drain, no Tavern, no wood or ore; AI-Q44). Learned at T-C (E31 T3g): write the treasury, the
tavern offers with their heroes, the guilds' slots and the merchants' stock as the engine's, and
the offers again before each computer turn (a hire's next offer is each side's draw); give the
humans a town (a player without one loses on day 7); compare the towns by their records' index
and the end of each turn, the mean weight at the middle (a payment with trades sets it again);
tune the map on the engine's side until the days hold the decisions to compare. The traces'
outputs stay uncommitted (ADR-0009); their results go into the rule catalog's sources
(`observation`).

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
| The level-up's and the retreat's computer facts (ADV-STUB-8, ADV-STUB-9) | `h3-game` | adventure | increment 4 |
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

## 5. The player's world (T6d; the checkpoint AI-Q82)

The fair variant (ADR-0030 point 14 as amended at T6d) runs the port on its player's **world**: a
copy of the game in which everything the player may not know (`docs/06-security.md`'s lists, as
`h3_game::observe` builds them) is the projection's fact or a plain guess from public facts. The
checklist is survey §5.2 (40 rows since T6d, checked by row against the projection and the port's
read sites). The tasks that build it (T6e1 to T6e4) delete what they build here.

**The shape.** `GameState::world(&self, rules, viewer, seed) -> GameState`, assembled from one
part per context, each beside its `observe` as trusted tooling (as `h3-battle`'s `world.rs`): the
adventure map's (`AdventureState`, with its static map rebuilt for the viewer), the towns' (the
town store and its records) and the game's own (players, treasuries, decisions, the heroes'
details, the tavern and the pool, the streams). `choose_fair(state, rules, player, memory, rng)`,
`choose`'s signature, draws the world's seed from `rng`, builds the world and runs the port on it,
unchanged but for one switch: its searches' fog is `SearchFog::Human` (AI-Q41: the fair one plans
as a human), where the faithful passes `Computer` (`plan/reach.rs` twice, `plan/field.rs`,
`plan/danger.rs`, `start.rs`). A fair player's memory only ever sees worlds, so it holds nothing
hidden; a host never hands one variant's memory to the other. Its battles stay
`h3_battle_ai::choose_fair`'s (E26). The rules that call the computer's numbers (point 6: the
level-up's default answer, the defender's split) are rules and read the game.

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

**The fog.** Explored tiles as they are. The fringe (ADV-FOG-005) with its terrain and, under
`ADV-QUIRK-1`, its objects and heroes; a wandering monster in either profile (E08 decision 40).
The deep fog `StaticTile::HIDDEN` (blocked land with nothing on it, `SearchFog::Assumed`'s
precedent), so no search passes it and no candidate lies there; an object seen in part stays whole
(ADV-FOG-004), and the guard flags and the teleporters' channels are computed again on what stays.

**The streams.** The world's master seed and its streams (the game's, the towns', the taverns')
come from `seed`. The port reads none of them (its draws are the caller's, ADR-0030 point 8:
checked at T6d): they matter for the hygiene (no server-only stream in a world) and for guesses
that sample later.

**The replacements** (survey §5.2's rows; F the projection's fact, G a plain guess from public
facts, N none: absent or empty; the part that builds it; AI-Q82 (2): plain guesses first, each
measured, better ones later):

| Rows | What | Replacement | Part |
|---|---|---|---|
| 1, 2, 5 | Enemy heroes: place, reach, threat, danger | F: each hero the viewer sees (id, owner, tile, boat; type public). N: an unseen one is absent (no threat, defence or danger from it) | adventure |
| 11, 28, 31 | A seen enemy hero's details, army and day of points | G: its type's starting record (class primaries, starting skills and spells, no artifacts, mana its maximum), its type's starting troops at each range's low end, no week marks, no sea points; the attack and defence factor from them. A world keeps details for every hero it keeps (`fighter`, `reaches` and the danger map skip a hero without). F once E12's quick view (ADV-Q75) lands: its creatures and count words | game (details), adventure (army) |
| 29 | The team's Castle Gates, the visitors | F: the viewer's towns' gates, an ally's while its own hero visits it. G: no gate in any other town. Visitors F where seen, else N | towns |
| 30 | Town Portal's narrowed destination | F: every town of the team is seen (the team's explored layer) | none needed |
| 3, 20, 40 | The Eyes, Observatories, Pillars; boats under the fog | F: the explored bits, the seen objects and boats. N: under the deep fog (no scouting term there) | adventure |
| 6, 7, 23 | The candidates, the fog test, the prospects' search | the fog above, with the fair switch (`SearchFog::Human`) | adventure, ai |
| 8 | Guards and teleporter exits under the fog | F: the monsters on explored and fringe tiles, the guard flags recomputed. N: the deep fog's. Exits: the seen monoliths of the channel; an unseen gate's pair N | adventure |
| 21 | The map's counts of towns and mines | F: the world's towns (above), its seen mines and Lighthouses | adventure |
| 9 | Monsters' and guards' counts | G: a monster at its count word's lower bound (1 for the first word). A mine's guards F for its team, else one stack of the named creature at the word's lower bound (N when none is named). A pile's, artifact's, scroll's or box's guards N | adventure |
| 10 | A map garrison's army | F at the viewer's level: all of it at level 3; at level 2 each stack at its word's lower bound; at level 1 each creature at 1; at level 0 empty | adventure |
| 12 | Pandora's Boxes, events | G: an empty box. N: events (the port values them 0) | adventure |
| 13, 36 | Banks and their kin | G: the first level whose guards' total matches its team's mark's word (else the first level), not upgraded, its artifacts' count by the level; looted where the viewer's team's mark says so. Another team's looting N | adventure |
| 14 | A Prison's prisoner | G: a prisoner with an empty army | adventure |
| 15, 37 | Seer's Huts | F: a visited hut's quest from the log (held while listed). N: an unvisited one's reward; the defeat record (a mission is met only as the log shows) | adventure |
| 16 | Dwellings | G: its counts one week's growth, its guards the kind's full guards (N for its owner's team). F while its question or hire window is open. The dwellings counted are the seen ones | adventure |
| 32, 33, 34 | Piles, campfires, scrolls, random artifacts; camps; an abandoned mine's production | G: a pile's or campfire's lowest amount of its shown resource, a scroll's and an artifact's draw none (valued as nothing), a camp's creature none. A mine's production F for its owner's team, else G the kind's resource and base amount | adventure |
| 22, 35 | The Artifact Merchants' and a Black Market's stock | F while its window is open to the viewer. G: empty (CPU-TWN-022's purchases then idle: an `AI-STUB` at T6e2) | adventure (merchants: town) |
| 27 | A guarded visit's question | the world of rows 9, 12, 13 and 16, with the open question's facts: its named stack at its word's lower bound, a join's count from its price | game |
| 17, 18, 24, 38 | Another's town; the humans' towns on Easy; an ally's visit value | F: owner, faction, fort and Capitol (TWN-VEW-001), the garrison at the viewer's level as row 10, an ally's top level (hall, income), an ally's buildings and guild while its own hero visits (TWN-VEW-004). G: buildings its type's standard set with the shown fort's and Capitol's chains and the hall and Silo its shown income implies, no garrison hero, nothing available, no guild spells. The `built` set is made to give the public values (`fort_level` and the hall are computed from it) | towns |
| 4, 19 | The Grail | G: the world's Grail on the tile the viewer's puzzle places (the one placement whose uncovered terrain matches its explored tiles), else its target, else none; dug only on its team's `Dug { found }` | towns, game |
| 25, 26 | The allies' treasuries and plans | G: an ally's treasury 0; its plans recomputed on the world's ally (its towns and heroes as above) | game |
| 39 | The tavern offers | F: the tavern's view (army, formation, tactics, the backpack's first five and its count). G: nothing more carried, points at the hero's maximum, no learned spells, spell points at its maximum | game |

The difficulty and the players' `human` flags are public (setup facts; the difficulty has no field
of the observation yet) and stay. **Guesses that change the play** (kept in the first version,
measured at T6g and in increment 7's head-to-head): an empty Pandora's Box is worth 0, a garrison
at level 0 looks free, an unvisited Seer's Hut is worth its floor, start-sized enemy armies
underestimate the threats, the merchants are never bought from.

**The cost.** A world a call: the static map rebuilt for the viewer (XL 41 472 tiles and its
objects), the towns, the heroes. T6e4 measures it on `computer-turns-towns-36` with the fair
variant; if T6g's sweep finds a game over its budget (point 13), the static part (the fog's map and
the seen objects' records) is cached by the host until the viewer's explored tiles or an object
change, an optimisation that changes no choice.

**Who builds, and the cut** (AI-Q82 (1), (4)): the ai lane, `cross-lane`, all three parts; each
task tells the owning lane in its inbox, which then owns its part with a trap (a change of what a
viewer may know changes the world in the same change). T6e1 the adventure map's world (the fog,
the objects numbered anew with their per-object state, the towns' slots, the heroes' places,
armies and boats: rows 1 to 3, 5 to 8, 20, 21, 23, 40, row 11's army); T6e2 the objects' contents and guards (rows 9, 10, 12 to 16, 22, 27, 32 to 37); T6e3 the
towns (rows 17, 18, 24, 29, 38); T6e4 the game's part (rows 4, 11's details, 19, 25, 26, 28, 31, 39,
the streams), `GameState::world` and the three properties, the cost measured. Then T6f `choose_fair`
with the fog switch and the hosts' choice, T6g the close.
