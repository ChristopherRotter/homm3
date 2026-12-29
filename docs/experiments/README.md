# Experiments in the original game

Staged battles that the user plays in the original game to settle disputed rules and to confirm
quirks before they are implemented (OPEN-QUESTIONS Q28, Q30; E04a T2). The engine writes the maps;
agents never write into the installation. Results hold for the user's version only: **SoD,
Complete 4.0**; a rule settled here is `observation`-sourced with that version.

## Flow

1. An agent writes a **spec** (`experiments/specs/<batch>.toml`, committed) and compiles it:

   ```
   cargo run -p h3-experiment -- experiments/specs/<batch>.toml --install original-data/install \
       --map experiments/out/<batch>.h3m --template experiments/results/<batch>.md
   ```

   The map goes into the gitignored `experiments/out/`; the **results template** is committed.
   `--list heroes|creatures|skills|artifacts|spells` prints the names a spec may use (heroes with
   class and specialty).
   **The stamp** (E08 decision 18, from batch 2): 8 hex digits of the CRC-32 of the spec's text,
   Windows line endings made Unix ones (a Windows and a Linux checkout agree). The map's
   description starts with `Stamp <hex>.` (the scenario list shows it) and the template's top
   says `**Stamp `<hex>`.**`; the user compares them before playing. A mismatch means the map
   is not from the template's build (batch 1a's stale map, T10c): compile again and copy the map
   in the same step. An agent checks a map in hand by reading its description back (`h3-map`) or
   by the stamp of the committed spec (`h3_experiment::stamp`). The stamp covers the spec's text
   only, not the compiler or the installation's tables: after a compiler change, compile every
   staged batch again before the user plays it.
2. The user copies the map into the game's `Maps` folder, plays it as the template says and fills
   in the template in the repo.
3. The agent evaluates the filled template against the spec's predictions and records the result
   in the rule catalog (the rule's source becomes `observation`), the quirks ledger (a confirmed
   quirk, Q30) or OPEN-QUESTIONS (if the result is unclear).

**Agents running a batch themselves** (the user, 2026-10-13): the client lane's capture harness
(`clients/capture/README.md`, E17 M2 T1/T3) is a good basis for agents to play these experiments
without the user. It runs the original game unattended under Wine in the cloud sandbox (a copy in
`original-data/wine/`, never the installation), steers its menus by fixed coordinates and
recognises screens by probe pixels (`h3drive.py`), runs it on a virtual clock (`xdd.dll`) and
reads its state from memory (`h3mem.py`: the battle's stacks; the adventure map's heroes,
players and paths; the address map in `docs/exe/`). Before a batch relies on it: plan it with the
batch (recipes for the batch's own clicks and memory reads for what the template asks),
cross-check the first run against a batch the user already played (the battle's E04a batch 1a:
its R1 matched the user's log, E04c T3), and record the run's setup in the source (the same Complete 4.0 `Heroes3.exe`,
but under Wine and without the HD mod the user plays with). The staging it needs (the
executable, its DLLs, the LODs and sound archives) is listed in the runbook; the user's computer
must be online for it.

**On the adventure map it is built** (E17 M2 T6, 2026-10-13; `clients/capture/README.md`, "An
experiment batch"): a recipe in `clients/capture/batches/<batch>.toml` (the spec's procedure as
steps: a hero, a tile clicked twice, the template's fields each step fills, turns ended) and

```
python3 capture/h3adv.py batch capture/batches/<batch>.toml   # from clients/
```

compile the spec, check the stamp, play the map in hot seat and write the results template filled
in (`clients/out/batches/<batch>/<batch>.md`, a note at its top on how it was played), which an
agent evaluates like a filled one from the user. E08 batch 2 cross-checked: D3a–D3d as the user's
results, every field; D5's piles within their ranges (`docs/epics/E17-design.md` §6.3). Since
E17 H1 and H2 (2026-10-19) it also answers Yes/No questions, plays battles started from the map
(by auto combat, a retreat or a surrender), chooses the difficulty, walks on the underground,
scrolls the hero list, plays a second day and reads heroes' experience, levels and skills and a
tile's monster (the runbook, "An experiment batch"); what a batch still needs the client lane
builds when the batch asks (its queue's inbox).

**The battle's openings** (E04c T3): `experiments/agent/opening.py` (below, "One encounter's
map"). **Trap: the starting bonus.** The harness begins a single scenario with its default, a
random starting bonus, which a third of the time gives the hero an artifact (seen: Necklace of
Swiftness, Clover of Fortune, Cape of Conjuring, and a +1 morale): read the hero's worn artifacts
(hero +0x12D) and play a battle again when one appears (`opening.py --allow`). The first battle
batches run so: E04c 3a and 3b.

**A siege played by an agent** (E04c T5e): `experiments/agent/siege.py <out> <maps…>` plays each
map's encounter in hot seat (Red and Blue human, so the agent commands both armies, a town's
garrison too) from a plan in the script (round, stack, action: move, attack from a side, shoot,
wait, defend; every other turn defends), stepping the clock 10 ms at a time and reading the
stacks, the gate, the walls and the mines after each step (`timeline.jsonl`, `steps.jsonl`, one
summary line per step). Rounds are counted by the stacks' turn flags (+0x4F0, cleared at a round's
start); the keep and the Catapult act on their own. Batch 3c ran so. `siege.py`'s "walls" are the
parts' picture state (+0x13FA8); their hit points are +0x13F60.

**The Catapult and Earthquake played by an agent** (E04c T6d): `experiments/agent/catapult.py`
builds on `siege.py`: a plan's step holds for a round or from a state on (a wall destroyed), the
Catapult under Ballistics is aimed at the first standing target of a list (a click on its aim
hex), a hero casts the first spell of its book (`c`, then the book's first slot at 243, 125), and
the parts' hit points (+0x13F60), the stacks' flags (+0x84, dead 0x200000) and each change of
the parts (`walls.jsonl`) are read. Rounds are counted by the living creatures' acted bits
(0x4000000, cleared at a round's start): the turn flags' clear moment lasts less than a step once
the keep is down and the Catapult has no target. A hero with a spell book lights the panel's book
button, so the battle screen is recognised without its probes. The game's draws repeat exactly
from run to run of the same map. Batch 3d ran so.

**The arrow towers played by an agent** (E04c T7c): `experiments/agent/turrets.py` builds on
`catapult.py`: a turret's shot is its target's drop of hit points while the turret is the battle's
last activated stack (+0x132B8/+0x132BC: an automatic turret is the active stack +0x132C8 only for
an instant), the order within a round the order of activations; a commanded turret is clicked at
its target, a Wait pressed. With a human command in the battle the later draws varied between runs
(AT: two variants in four runs, every command at the same game time), so such rows want two runs.
Batch 3e ran so.

**A town's other rules played by an agent** (E04c T8): `experiments/agent/town.py` builds on
`catapult.py`: it reads each stack's morale and luck (+0x4E8, +0x4EC) and the battle manager's
town, fort, moat and tactics flags at the opening, and at every turn it commands the battle
window's surrender (2001) and retreat (2002) buttons (the window +0x132FC, its items a list from
+0x2C, next +0x8, id +0x10; a disabled button's word +0x16 has the bit 0x8); a planned cast clicks
the stack's own hex if the plan says so (Teleport's first target) and then tries hexes in order
until one starts something within 1.5 s (a refused click changes nothing read), else Escape. Both
human players get a random starting bonus: a Blue hero's artifact is retried as Red's. Batch 3g
ran so.

**The automatic Ballista played by an agent** (E04c T7e): `experiments/agent/ballista.py` runs
`turrets.py`'s play on the open map: the Red hero steps east into the Blue hero
(`h3drive.into_battle`), every stack defends (a commanded Ballista too: the plans list a Defend for
every machine record), and Red's Ballista's shot is its target's drop of hit points while it is the
last activated stack, printed one line per shot. Batch 3h ran so.

**Both sides commanded** (batch 2g, 2026-10-24): `ai.py` plays a hot-seat battle against a Blue
hero too (Red and Blue human: the agent commands every side's stacks from the plan), forces one
draw before a stack's command (a plan step `roll`), reads the surrender dialog's price (`price`),
the battle window's Surrender, Retreat and Wait buttons at every commanded turn, each stack's
retaliations left and the forced draws' counters; a run is played again while either hero wears a
starting bonus's artifact (up to eight times; three runs needed five to seven).

**The original's computer played against by an agent** (E23 T7): `experiments/agent/ai.py <out>
<recipe>` plays one map per run of a recipe (`experiments/agent/E23-batch-4a.toml`: each run an
encounter, its difficulty, forced rolls, a seed, Red's plan, the rounds before Red retreats) on
the stepped clock: Red's stacks follow the plan (else Defend), the other side's computer acts on
its own, and every change of the battle's state is written to `timeline.jsonl` (the battle
manager's action +0x3C to +0x48 as the dispatcher runs it, the turn flags, each stack's hex,
count, flags, spells, a Faerie Dragon's drawn spell, the walls in a siege), the opening with the
setup's human bytes, the players' gold and the field's blocked hexes. `ai_turns.py <run>
--actions` lists the actions, the evaluation's evidence. A run's `seed` idles the clock before
Red's first command: the fidgets draw from the rules' generator, which the battle's setup seeds
from its tile (0x463A08), so a seed gives the computer's later draws another stream on the same
field (it acts first, the seed does nothing); `auto` plays Red by auto combat (the computer's
stack turn with Red's human flag). **Traps:** at the frozen clock the computer answers a command
in the same instant, so its Defend or Wait, the round's end and the next start can pass between
two reads (a slower Red stack's turn shows its flags); a frozen pick never becomes the active
stack, the pointer still names the one before; the computer's stack turn clears the pointer
before it writes its action; a Defend written at a turn's start is the turn's default, and the
predictions may leave a passing value (read the last); count rounds by a turn flag falling, not
by the acted bits; the computer's Tan hero gets a random starting bonus too (the recipe checks
only Red's); the battle log's entries read as empty strings this way. Batches 4a to 4c ran so.

## Spec format (`h3-experiment`, `crates/h3-experiment/src/lib.rs`)

- `[map]`: `name`, `description`, `size` (36, 72, 108 or 144), `terrain` (any land terrain; the
  battlefield of every encounter on it), `instructions` (the template's numbered introduction).
  `[[map.patch]]` (E08 T10a, the adventure map's experiments): `terrain`, `from = [column, row]`,
  `to` (inclusive), a rectangle of another terrain (also `water`, E04c T3: the coast, and `rock`,
  E08 T22a1); a later patch covers an earlier one. The
  writer gives every tile an interior picture of its terrain (the ranges the game's own maps use,
  `docs/formats/h3m.md`), so the game draws a hard edge between two terrains.
  `[[map.road]]` (E08 T10a): `kind` (dirt, gravel, cobblestone), `row`, `from` and `to` (the
  west and east end's columns): a straight road of at least two tiles with the pictures the
  game's own maps give such a road.
  `[[map.pile]]` (E08 T16b): `resource` (wood, mercury, ore, sulfur, crystal, gems, gold),
  `row`, `from` and `to` (columns, inclusive; equal for one pile) and `amount` (as the map stores
  it: gold in hundreds, at most 524 287 (`0x7FFFF`, refused above); 0, the default, is drawn when
  the game starts): a resource pile on every tile of the row
  from `from` to `to`, the template from `Objects.txt` (class 79). A pile is visited from a
  neighbouring tile and the visit ends the move; the template does not list piles, the
  encounters' procedures say where they are. Since E08 T22a1 a row may lie on the underground
  (`level = 1`) and be guarded: `guards` (`[creature, count]`, one to seven stacks, every pile
  of the row with the same) and `question` (the text the game shows before the guards' battle;
  absent, the guards fight at once; only with guards).
  `[[map.ground]]` (E04c T3): `picture` (a special ground's picture in `Objects.txt`: `AVXcrsd0`
  Cursed Ground 21, `AVXplns0` Magic Plains 46, `AVXcf0` Clover Field 222, `AVXcg1`–`7` and
  `AVXmp1`–`7` the SoD Cursed Ground 223 and Magic Plains 230, `AVXef0`, `AVXff0`, `AVXhg0`,
  `AVXlp0`, `AVXmc0`, `AVXrk0` the other fields, `AVXfw0` Favorable Winds) and `at = [column,
  row]`, its bottom-right tile. The picture covers its width leftwards and its height upwards, every
  tile of it (its `.msk`): the `0` pictures 6 × 4, `AVXcg5` and `AVXmp5` 3 × 3. Heroes and
  monsters stand on it; the grounds are written first, so they are drawn below; two may overlap
  (the game takes the last, E08 T32a's batch E4b checks it).
  `[[map.object]]` (E08 T32a): an object without a body, `picture` (the Cartographers:
  `AVXmapw0` water, `AVXmaps0` land, `AVXmapu0` subterranean; since E08 T36a the trees, classes
  135, 137 and 155 in `Objects.txt` (`AVLtr3d0`, `avlautr0`, `AVLPNTR0`: one tile), and the
  Border Gates, `AVXbgt00` light blue … `AVXbgt70` black) and `at`, its bottom-right tile, on
  the surface or, since E08 T99a, on `level = 1` (the land Cartographer covers `at` and its entrance, the tile west of it; a Border
  Gate `at` and the two tiles west of it, the middle one its entrance). No hero, monster, pile or
  town stands on a tile it covers: a hero comes to it in play.
  `level_limit` (E08 T32a): the scenario's level limit (0, the default: none).
  `banned_skills` (E08 T36b): the secondary skills the map bans, by `SSTRAITS.TXT` name (none,
  the default): no level-up offers a banned skill the hero does not know (HER-LVL-003), so a map
  banning all but two forces a level-up's offers for heroes who know neither (batch E5e). The
  scenario's information does not show them: the spec's instructions say so.
  `banned_spells` (E09 T44, batch TWN-5): the hero spells the map bans, by `SPTRAITS.TXT` name
  (none, the default): no guild draws one; an RoE map holds none.
  `difficulty` (E08 T22a1: `easy`, `normal`, `hard`, `expert` or `impossible`): the template
  says to choose it in the scenario list (the map does not hold it; the harness's recipe names
  it too). `[map.underground]` (E08 T22a1): a second level, `terrain` (a land terrain) and its
  own `[[map.underground.patch]]` rectangles (`rock` for walls); no roads or grounds on it.
  `[[map.town]]` (E23 T7): a town no encounter fights, `entrance = [column, row]`, `faction`,
  `owner` (`blue`, the default, `tan`, `neutral` or, E08 T78, `red`), `buildings`, `fort`,
  `garrison` as an opponent's town below: batch 4b's Tavern town of Tan's, which the computer's
  retreat test asks for; batch E9b's town of each player, which a run past the seventh day needs
  (a player without a town is defeated seven days after, the original's countdown); batch TWN-1's
  standard sets with and without a Fort and its explicitly empty garrisons (E09 T3a). Since E09
  T44 (batch TWN-5) a map town also takes `required_spells` and `banned_spells` (hero spells by
  `SPTRAITS.TXT` name: a guild slot of a spell's level takes the first required one not
  excluded; a banned one is never drawn) and `main = true` (its owner's main town, in the
  header; at most one per player, not a neutral town; the owner's allowed towns are then its
  faction alone) with `generates_hero = true` (the game generates the owner's starting hero
  there, of the town's faction, drawn at the new game unless the player picks one). Since E09
  T54 (batch TWN-6) a Conflux's `buildings` also name its `artifact merchants` (bit 10) and
  `magic university` (bit 18), the AB pack's slots (VCMI's table lists no Conflux building).
  Since E09 T75 (batch TWN-8) a map town takes `level = 1` (on the underground, which
  `[map.underground]` adds).
  `format` (E08 T56): `sod` (the default) or `roe`, the map in the RoE format (version `0x0E`,
  batch E7's row E7-7): no level limit, banned skills or artifacts, towns, hero spells or primary
  skills (its heroes take `defaults`, or since E08 T128 their own army, experience, skills and
  artifacts with no `primary` and no `spells`: their types', batch E14's E14-14) and RoE's codes
  only; `h3-map`'s writer refuses the rest.
  **Increment 7's objects** (E08 T56, batch E7; on the surface, templates from `Objects.txt`):
  every `[[map.object]]` and the tables below take `grid = { columns, rows, step = [columns,
  rows] }`, copies with the first on `at`, columns eastwards and rows southwards. `[[map.object]]`
  takes the objects without a body too: the Corpse `AVXskds0`, the Pyramid `AVXprmd0` (it covers
  `at` and the tile west of it), the Learning Stone `AVSgzbo0`, the Treasure Chest `AVTchst0`,
  the University `AVSuniv0` (4 × 3, entered at the tile west of `at`), the Wagon `AVTwagn0`,
  the Warrior's Tomb `AVXtomb0` (as the Pyramid). With a body: `[[map.artifact]]` (`artifact`
  by name, or `random`: `any`, `treasure`, `minor`, `major`, `relic`, the classes 65 to 69),
  `[[map.scroll]]` (`spell`), `[[map.shrine]]` (`level` 1 to 3; `spell`, or none: drawn at the
  new game), `[[map.hut]]` (a Witch Hut, entered at the tile west of `at`; `skills`, or none: the
  editor's, every skill but Leadership and Necromancy), `[[map.pandora]]` and `[[map.event]]`
  (`players` by colour, `computer`, `removed`, true by default). Pickups, boxes and events take
  `text` and `guards` (their message record: with guards the text is the question before the
  battle; absent or empty, the game's own, by class: an artifact's guards ask a question naming
  them (D-29), a scroll's fight at once, survey `E08-rewards.md` §3.2, §4), boxes and events
  `gives` (a reward record:
  `experience`, `mana`, `morale`, `luck`, `resources = { gold = 100 }`, `primary`, `skills`,
  `artifacts`, `spells`, `creatures`). The template does not list them: the procedures say where
  they are.
  **Increment 8's objects** (E08 T67, batch E8; survey `docs/rules/surveys/E08-sea.md` §5, §11):
  `[[map.object]]` takes an empty boat (`AVXboat0` to `AVXboat2`, the boat's type 0 to 2: as a
  hero's template, the boat stands on the tile west of `at`, on water, which it blocks and where
  it is visited: a hero on land beside it clicks it to board), Flotsam `AVAflot0`, the Sea Chest
  `AVXccht0`, the Shipwreck Survivor `AVAsurv0` (each on `at`, visited from a neighbour) and the
  holes (`AVLholg0` grass, `AVLhold0` dirt, `AVLhlds0` sand, `AVLhlsn0` snow, `AVLhols0` swamp,
  `AVLholr0` rough, `AVLholx0` subterranean, `AVLholl0` lava: passable, nothing visited, 1 × 1
  by their `.msk`, read in T67); `[[map.bottle]]` an Ocean Bottle (one tile, as Flotsam) with its `text`
  (empty, the default: the game's own); `[[map.ground]]` Favorable Winds (`AVXfw0` to `AVXfw7`,
  water only; their `.msk` sizes 6 × 4, 8 × 6, 6 × 6, 8 × 3, 3 × 6, 3 × 3, 5 × 2 and 2 × 5, as the
  Clover Field's eight). A hero (`at`) or an opponent monster (its own `at`, below) may stand on
  water: the original gives a hero placed there no boat (D-44); a hero "in a boat" is one beside
  an empty boat that boards it in play.
  **Increment 9's objects** (E08 T78, batch E9; survey `docs/rules/surveys/E08-economy.md` §15,
  increment 9's design note §4; on the surface): `[[map.ownable]]` an ownable object by its
  `picture` and `at`, with its `owner` (`red`, `blue`, `tan` or `neutral`, the default; a colour
  that owns one plays): a mine (class 53, the subclass its resource), each entered at the tile
  west of `at`, its row blocked from two columns west of `at` to `at` (the grass sawmill `AVMsawg0`
  three columns west, its top row's two east tiles too; the ore pit `AVMore0` and the gem pond
  `AVMgems0` also the row above): the sawmill, `AVMore0`, the alchemist's lab `AVMalch0`, the
  sulfur dune `AVMsulf0`, the crystal cavern `AVMcrys0`, `AVMgems0`, the gold mine `AVMgold0`;
  the abandoned mine `AVXabnd0` (53.7) or SoD's grass one `AVXamGr` (220.7, which the game loads as
  53.7), shaped as a mine, always neutral, with `resources` (at least one by name: the game draws
  one when the map loads); the Lighthouse `AVXlths0` (the tile `at`, blocked and visited from a
  neighbour); the Shipyard `AVXshyd0` (three tiles on `at`'s row, entered at the middle one, land
  only; its boat tile is the first clear water tile of the twelve around its entrance, survey
  §5.1). The format holds no guards for a mine: they are left in play (Leave Guards), an
  abandoned mine's Troglodytes drawn when the game starts. `[[map.object]]` takes the weekly
  objects: the Windmill `AVMwndd0` (it blocks only its entrance, the tile west of `at`), the Water
  Wheel `AVMwwhl0` (two rows of three ending on `at`, entered at `at`), the Mystical Garden
  `AVTmyst0` (three tiles, entered at the tile west of `at`). `[[map.monster]]` a wandering monster
  of no encounter: `creature`, `count`, `at` (any terrain), `level`, `grows` (false, the default:
  the map's "does not grow" flag, as every encounter's monster), `disposition`, `flees`.
  `[[map.timed_event]]` the map's timed events, in the order the game fires them on a day: `day`
  (the game's day it first fires on, 1 or later; the file stores the day before), `interval` (0,
  the default: once), `players` by colour, `human` (true, the default), `computer`, `resources =
  { gold = -500 }`, `message`, `name`. A hero's Estates and Mysticism are its `skills`, a resource
  specialty its `type`'s (`specialty = "resource crystal"` checks it), the income artifacts its
  `artifacts`. The template lists none of these: the procedures say where they are.
  **Increment 10's objects** (E08 T89a, batch E10; survey `docs/rules/surveys/E08-dwellings.md`
  §13, increment 10's design note §16; on the surface): `[[map.ownable]]` also takes a dwelling by
  its `picture`, with its `owner`: of one creature (class 17, the subclass its type in `CrGen1.txt`
  order: the Guardhouse `AVGpike0`, the Barracks `AVGswor0`, the Dragon Cliffs `AVGgdrg0`, …) or of
  several (class 20: the Elemental Conflux `AVGelem0`, the Golem Factory `AVGgolm0`). Most block
  two tiles on `at`'s row and are entered at `at` (the Guardhouse also blocks the tile north-west
  of `at`; the Conflux two rows of three, entered at the tile west of `at`; the Dwarf Cottage
  `AVGdwrf0` entered west of `at`; the Angel Portal `AVGangl0` blocks the two tiles west of `at`,
  entered at the nearer: `Objects.txt`'s masks). It takes a random dwelling not tied to a town,
  with its `owner`: `avrcgen0` (216) with `factions` (by name, at least one) and `levels = [lowest,
  highest]` (1 to 7 as the game counts them; the file's codes 0 to 6); `avrcgen1` to `avrcgen7`
  (217, the level 1 to 7) with `factions`; `avrcgn00` to `avrcgn08` (218, Castle to Conflux) with
  `levels`. Each blocks 2 × 2 tiles ending on `at`, entered from either bottom tile, until the
  game draws what it becomes when it starts, with that dwelling's own footprint (survey §3.2). The
  format holds no guards for a dwelling: the game sets them (survey §2.2). `[[map.object]]` takes
  the Refugee Camp `AVGrefg0` (two tiles on `at`'s row, entered at `at`; no body: the game draws
  its creature). `[map] teams = [["red", "blue"]]`: the map's alliances, each team's colours (a
  colour that plays, on one team at most; a playing colour in none plays alone); the template's
  top names them. A hero's seven stacks with a creature in several needed nothing new (`army`).
  **Increment 11's objects** (E08 T99a, batch E11; survey `docs/rules/surveys/E08-teleporters.md`
  §2, §12, increment 11's design note §16): `[[map.object]]` takes the teleporters on either
  `level`, each by its picture, which names the class and the channel: the one-way entrances
  `AVXmn1b0`, `AVXmn1r0`, `AVXmn1y0` (channels 0 to 2) and SoD's `AVXmn4i0` … `AVXmn8i0` (3 to
  7), their exits `AVXmx1b0`, `AVXmx1r0`, `AVXmx1y0`, `AVXmn4o0` … `AVXmn8o0`, the two-way
  monoliths `AVXmn2g0`, `AVXmn2o0`, `AVXmn2p0`, `AVXmn4b0` … `AVXmn8b0`: channels 0 to 3 entered
  at `at`, 4 to 7 at the tile west of it, which they also block; the Subterranean Gate `AvTCave`
  (three tiles ending on `at` and the middle one above them, entered at the tile west of `at`);
  the Whirlpool `AVXwhrl0` (the 3 × 2 tiles ending on `at`, all six entered, on water). A gate
  takes `pair` (the `at` of the gate on the other level it is paired with, or `"none"`) and
  `vcmi_pair`, checked when the map is built: the original walks the gates' entrances by level,
  row and column and pairs each unpaired one with the unpaired later one on another level at the
  least truncated distance `⌊√(dx² + dy²)⌋`, the first on a tie; VCMI takes the least squared
  distance in the same order (D-56); a failed check lists the other level's gates with both
  distances. An empty boat may lie on a Whirlpool's tile (E11-17), written after the Whirlpool
  (the tile's class is the boat's whatever the order: a boat is shown on top and put back on top at
  a tile's refresh, E08 T99b2b's reading; the batch sees it), one a tile (keep it
  off a Whirlpool's top-left tile, whose word the other five copy: the compiler does not check it;
  a tile whose class is the boat's stays out of the Whirlpools' list, never drawn: survey §3.1,
  E08 T99b2b); `vcmi_tile = true` checks that it is the tile VCMI takes for the Whirlpool's
  visitable one (VCMI 1.7.5's `calculateVisitableOffset`: the visitable tile nearest the anchor, its row
  first; for `AVXwhrl0` the anchor), `false` that it is another. No hero starts in a boat (the
  map gives a hero placed on water none): a hero on the shore beside the boat boards it in play.
  The engine refuses such a map (a boat on a tile an object covers), so a walk's price is read on
  a copy without those boats. The worn Hats needed nothing new (`artifacts = { head = "Sea
  Captain's Hat" }`, batch E8's).
  **Increment 12's objects** (E08 T109a, batch E12; survey
  `docs/rules/surveys/E08-garrisons-bonuses.md` §1, §2, increment 12's design note §18; on the
  surface): `[[map.ownable]]` takes a garrison by its `picture`, with its `owner` (neutral by
  default), its `army` (as a hero's, at most seven stacks of one or more; none: empty) and
  `removable` (true by default; `false` needs the SoD format): the horizontal `AVCgar10` and its
  anti-magic `AVCgar20` (class 33; `at` and the two tiles west of it, entered at the middle one),
  the vertical `AVCvgr` and its anti-magic `avcvgarm` (AB's 219, not in an RoE map; `at` and the
  two tiles above it, entered at the middle one). A hero visits a garrison by stepping onto its
  entrance; none may start there. `[[map.object]]` takes the fifteen bonus visitables, each by its
  picture (no body; `Objects.txt`'s masks): the Swan Pond `AVSclvd0`, `AVSclvg0` or `AVSclvs0`,
  the Faerie Ring `AVSring0` and the Temple `AVStmpl0` entered at the tile west of `at`; the
  Mermaids `AVXmerm0` and the Sirens `AVXsirn0` (on water) visited at the tile west of `at` from
  a neighbouring water tile, never entered and not from the three tiles above; the Fountain of
  Fortune `AVSfntn0`, the Fountain of Youth `AVXfyth0`, the Idol of Fortune `AVSidol0`, the Magic
  Well `AVXwelg0`, `AVXwelr0` or `AVXwlsn0`, the Rally Flag `AVXrlly0` and the Stables
  `AVXstbl0` entered at `at` (a hero stands on it after the visit, Space visits it again); the
  Buoy `AVSbuoy0` (on water) visited at `at` from any of its eight neighbours, never entered; the
  Magic Spring `AVXmags0` and the Oasis `AVXosis0` entered at `at` and the tile west of it (two
  entrances); the Watering Hole `AVXwtrh0` at `at` and the three tiles west of it (four). The
  modes are the original's class lists (`object_classes_not_entered` 0x63AA58,
  `object_classes_from_above` 0x63AB00), not the templates' blocked tiles: batch E12 stood on the
  Wells and the Idol and visited the Sirens, the Buoy and the Mermaids from the water beside them
  (survey §15; ADV-Q51, E08 decision 317). A Blue hero (E12-4) is an `[[encounter.also]]` with `owner = "blue"`, a
  hero's army at the start its `army`; the format holds no spell points for a hero (every hero
  starts full; the user at T109a's start: none needed). Since E08 T109b (E12-17) `[[map.object]]`
  also takes increment 7's School of War `AVSwar20` (no body; it blocks `at`'s two west tiles,
  the four of the row above ending on `at` and the middle two of the row above that, and is
  entered at the tile west of `at`, not from above).
  **Increment 13's objects** (E08 T119, batch E13; survey `docs/rules/surveys/E08-banks.md` §1,
  increment 13's design note §19): `[[map.object]]` takes the creature banks by picture (no body;
  the level, the guards and the reward are drawn by the game at the start, never the map's): the
  Cyclops Stockpile `AVXbnk10`, the Dwarven Treasury `AVXbnk20`, the Griffin Conservatory
  `AVXbnk30`, the Imp Cache `AVXbnk40`, the Medusa Stores `AVXbnk50`, the Naga Bank `AVXbnk60` and
  the Dragon Fly Hive `AVXbnk70` (class 16 by subclass), the Crypt `AVXgyds0`, `AVXgyne0` or
  `AVXgysn0` (by the second terrain mask sand; dirt, grass, swamp; snow), and Dragon Utopia `AVSutop0`; on water the Derelict
  Ship `AVAdlic0` and the Shipwreck `AVAwrek0` or `AVAwre20`. Each has one entrance on its bottom
  row, which its picture also blocks: at `at` for the Griffin Conservatory, the Imp Cache and
  `AVAwre20`, else the tile west of `at`. A hero steps onto every land bank's entrance and onto
  the Derelict Ship's from a boat, and visits the Shipwreck from a neighbouring tile (the coast or
  a boat; `object_classes_not_entered` lists 85 alone, design note §3). The writer refuses class
  16 past subclass 6 (the game indexes its kinds' table by it unchecked). A hero's skills, war
  machines (`"war machine 1"` to `4`) and worn artifacts are `[encounter.hero]`'s as for a battle,
  a boat an `AVXboat0` to `AVXboat2` beside the hero's tile.
  **Increment 4's Tavern objects** (E09 T34, batch TWN-4; survey `docs/rules/surveys/E09-tavern.md`
  §3, §6): `[[map.object]]` takes the adventure map's Tavern `AVXtvrn0` (class 95, entered at the
  tile west of `at`) and the Den of Thieves `AVXdend0` (class 97, entered at `at`), both without a
  body, each blocking `at` and the tile west of it. A map's allowed heroes are always the editor's
  default: batch TWN-4b's few free types are the capture harness's narrowed pool instead.
  **Increment 14's objects** (E08 T128, batch E14; survey `docs/rules/surveys/E08-trades.md` §1,
  increment 14's design note §7, §20): `[[map.object]]` takes the trades and services by picture
  (no body, subclass 0; a Black Market's stock is the game's draw at the start, never the map's):
  the Altar of Sacrifice `AvXAltar`, the Black Market `AVXmktb0`, the Hill Fort `AVXhild0` or
  `AVXhilg0` (the editor's dirt or grass picture), the Trading Post `AVXpost0` (dirt and grass) or
  `AVXpstr0` (rough) and `AVXpsSn` (snow, class 221), each entered at `at`; the War Machine
  Factory `AVGsieg0` and the Freelancer's Guild `avxfgld`, entered at the tile west of `at`. Each
  blocks `at` and the tile west of it (the guild also the second tile west), its entrance among
  them; the hero stands on the entrance (the original's class lists, not the mask), and none is
  entered from above. The guild and the snow post are AB's: the writer refuses them in an RoE map.
  `banned_artifacts` (`[map]`, E08 T128): the artifacts the map bans besides the editor's default
  ones (127 to 143), by `ARTRAITS.TXT` name (none, the default): no Black Market draws one (E14-3);
  an RoE map holds none. A hero's secondary skills, war machines, worn artifacts and backpack (and
  `fill_backpack` to 64) are the spec's already. A hero placed with `experience` takes its levels at
  the new game, the computer choosing every offer (GAM-SET-002): batch E14 gives such a hero eight
  skills at Expert, so its levels at load add primary skills only.
  **Increment 15's objects** (E08 T138, batch E15; survey `docs/rules/surveys/E08-spells.md` §1,
  §15, increment 15's design note `docs/epics/E08-design.md` §7, §19): `[[map.prison]]` places a
  prison (class 62) on `at`, its entrance, where the freed hero appears (it also blocks the tile
  west of it), on `level`; its `[map.prison.prisoner]` is a hero's spec without `owner` and `at`
  (a prison has no owner): type, specialty, experience (its levels at load, as a placed hero's),
  primary and secondary skills, army, artifacts, spells. The prisoner's type is used as a placed
  hero's and leaves the map's pool (the editor's maps), but it counts in no player's heroes. The
  Market of Time is `[[map.object]]`'s `AVXmktt0` (class 50, no body; `Objects.txt` has no line
  for it: the writer carries `Titans Winter`'s template), entered at `at`, blocking `at` and the
  tile west of it. **Increment 8's objects** (E09 T75, batch TWN-8; survey
  `docs/rules/surveys/E09-travel-grail.md` §4, §6): `[[map.object]]` takes the Grail `AVZgrail`
  (class 36; the writer gives it the radius 0: the game buries the Grail on `at` with no draw)
  and the Obelisks `AvXOblB`, `AvXOblG`, … (class 57, no body; numbered at the new game by their
  entrances, level, row and column), on either `level`. `ground` (`[encounter.hero]`, any hero): the special ground the hero stands on
  at the start ("cursed ground", "magic plains", "lucid pools", … or "none"), checked against the
  spec's `[[map.ground]]` pictures. `[[map.hidden]]` (`from`, `to`, `level`, `player`, the default
  red): tiles the player must not have explored at the start, checked against the original's
  start reveal (ADV-FOG-002's disk around each of the player's heroes with its radius, a hero with
  its type's skills or artifacts taken as 10; its towns 5, a Tower 20; its other owned objects 3).
  A worn Spell Scroll holds no spell in the format: a hero wears a scroll it picks up from a
  `[[map.scroll]]`.
  **The scenario's conditions** (E10 T10c, batch GAM-2; survey `docs/rules/surveys/E10-conditions.md`
  §1.1, §8): `[map.victory]` a special victory, `goal` with its fields, any other refused:
  `artifact` (`artifact`), `creatures` (`creature`, `amount`), `resources` (`resource`,
  `amount`), `upgrade` (`at`; `hall` "town hall", "city hall" or "capitol", `castle` "fort",
  "citadel" or "castle", each the first by default), `grail` (`at`, or none: any town), `hero`,
  `town`, `monster` (`at`), `dwellings`, `mines`, `transport` (`artifact`, `at`); `level` the
  tile's, `standard` (the standard victory counts too) and `computers` (the goal counts for the
  computers too), both false by default. `[map.loss]` a special loss: `kind` "town" or "hero"
  (`at`) or "time" (`days`, lost on the first day past them). A town's tile is its entrance, a
  hero's and a monster's their own tile; the game resolves them (GAM-VIC-001: a tile naming
  nothing is refused when the map loads in the engine, dropped by the original's start for a hero
  or a monster). None: the standard ones. The template's first lines name them, to be checked in
  the scenario information.
  **The colours' starting options** (E10 T15c, batch GAM-3; survey `docs/rules/surveys/E10-bonus.md`
  §6): `[[map.start]]` with a `colour` that plays (named once), its `bonus` ("artifact", "gold",
  "resource" or "random") and its `handicap` ("none", "mild" or "severe"), at least one of them.
  The map does not hold them: the template's line names them, to be chosen in the scenario
  screen's advanced options (a handicap only in a hot seat), and the engine's half sets them in
  its setup (`PlayerSetup::bonus`, `handicap`). None: the template is silent (the original's
  Random bonus, no handicap).
  **Seer's Huts and the Magi** (E12 T10, batch MOB-1): `[[map.seer]]` a Seer's Hut (class 83)
  with `at` (the hut is the tile west of it), `picture` (`AVXseer0` by default, `AVXseey0`,
  `AVXseeb0`), `level`, and exactly one mission, not empty: `artifacts = ["Sea Captain's Hat"]`
  (bring artifacts) or `creatures = [["Pikeman", 10]]` (bring creatures, 1 to 7 stacks); no
  deadline, no texts, the reward nothing (the writer's extras, written after the other objects;
  SoD maps only). The template lists each with its quest. `[[map.object]]` takes the Eye of the
  Magi `AVXeyem0` (class 27, entered at `at`) and the Hut of the Magi `AVXhutm0` (class 37, the
  tile west of `at`), no body.
- `[[encounter]]`: `id` (also the hero's name in the game), `title`, `questions`, `level` (E08
  T22a1: 1 puts the encounter's heroes and opponent on the underground; the template says so),
  `procedure`
  (steps), `record` (`field = "…"` for a value, `table = [columns]` + `rows`, or `labels` for rows whose
  first column is filled in), `predictions`
  (for the evaluating agent; never shown in the template).
- `[encounter.hero]`: `type` (name, or id if the name occurs twice), `specialty` (checked against
  the executable so that no hero with an interfering specialty slips in), `owner` (red/blue; since
  E23 T7 also `tan`, a computer player: the map lets no human play it, so hot seat with Red and
  Blue leaves it to the computer; an opponent hero or town of Tan's fights as the computer's),
  `at = [column, row]` (the hero's tile instead of the encounter's place in the grid; the
  opponent stands one column east unless it has its own `at`), `defaults = true` (E08 T10a: army,
  experience, primary and secondary skills, artifacts and spells all the hero type's own, as the
  map editor places a hero; the spec then lists none of them, and `primary` is required only
  without it),
  `experience`, `primary`, `skills` (`[name, level]`), `army` (`[creature, count]`), `slots`
  (E08 T119: the army's slots, one per stack in `army`'s order, each below 7 and distinct; none:
  0 onwards; batch E13's bank battle places the stacks by their ordinal among the filled slots),
  `artifacts`
  (slot name → artifact; slots are checked against `ARTRAITS.TXT`), `backpack` (artifact names,
  carried but not worn; E04b batch 2f), `fill_backpack` (E08 T56: an artifact filling the
  backpack after `backpack` up to 64, batch E7's full backpacks), `spells` (`SPTRAITS.TXT`
  names, ids below 70; needs a worn `spell book`, E04b batch 2a). Skills, artifacts and spells
  replace the hero type's defaults, so heroes have no spell book unless one is listed. A hero
  starts with full mana: 10 × knowledge (no Intelligence), so knowledge sets the mana.
- `[encounter.opponent]`: `monster` + `count` (a wandering monster one column east of the hero, or
  on E08 T67's `at = [column, row]`, of any terrain; savage
  and never fleeing unless E08 T22a1's `disposition`, `compliant` … `savage`, and `flees = true`
  say otherwise; it does not grow; E08 T56's `treasure = { text, resources = { gold = 1000 },
  artifact }`, given when it is beaten),
  `[encounter.opponent.hero]` (a Blue hero) or `[encounter.opponent.town]` (E04c T5b: a siege): its
  entrance is the tile north of the encounter's hero, its picture needs 5 columns west of the
  entrance, 2 east and 5 rows north (give the hero `at`); `faction` (castle … conflux), `owner`
  (`blue`, the default, or `neutral`), `buildings` (the built ones by name: `fort`, `citadel`,
  `castle`, `tavern`, `town hall`, `mage guild 1`, `dwelling 1`, `upgraded dwelling 1`, `horde 1`,
  … and the faction's special buildings, `escape tunnel`, `brotherhood of the sword`, …; the
  Village Hall always; absent, the editor's standard set, with a Fort when `fort = true`, E09
  T3a), `garrison` (`[creature, count]`, at most seven; absent, the map's default: an owned town's
  empty, a neutral town's drawn at the start; `[]` an explicitly empty custom garrison, E09 T3a)
  and `tight`; with an
  `[encounter.opponent.hero]` beside it, that hero is the town's visiting hero, on its entrance.
  `[[encounter.also]]` (E08 T10a): more heroes of the
  encounter, each with its own `at`, named as their hero type unless `name` is given (scouts that
  explore a route, inspections of many heroes). Encounters are laid out in a grid; a hero type
  may appear once per map, a player may have eight heroes, two objects never share a tile.

**One encounter's map** (E04c T3): `--only <id>` instead of `--template` writes a map with that
encounter alone, in its place (the others are still checked; grounds, patches and piles stay): the
capture harness steps the only hero into its opponent. `experiments/agent/opening.py <out>
<maps…>` opens each map's battle under Wine and prints, as one JSON line per map, what the battle
manager and each stack hold at the opening (the special field +0x53C0, the terrain, the anti-magic
and ship flags; per stack creature, count, speed, native flag, morale +0x4E8 and luck +0x4EC, set
by 0x469750 at the start). `experiments/agent/crosscheck_r1.py` replays batch 1a's R1 (six attacks,
damage from the Golems' hit points) as the harness's cross-check.

Running a spec in our engine (to print predictions automatically) is not built (BACKLOG; Q37:
revisit with the next batches, E04b); the predictions are computed by hand or with a script and
written into the spec.

**Traps of a batch** (from the battle lane's HANDOFF, 2026-10-19): a predicted count needs a
throwaway test in `crates/h3-cli/tests` on the base pack (every stack defends). Wandering monsters
act on their own: a Blue hero holds still. Check each move against the creature's speed (the
armies start 14 columns apart). A single-alignment army has +1 morale: mix two where an extra
turn spoils a count. Every hero has a Catapult. A rerun is no new sample (the draws repeat); a
random starting bonus may arm a hero: play again. Count rounds by the acted bits
(`catapult.py`). A worktree runs the harness through a symlinked `original-data`. The idle
fidgets draw from the rules' generator (`docs/epics/E17-design.md` §7.2), so how long a player
waits changes later rolls: a batch that compares random outcomes keeps its timing fixed (the
capture harness's frozen clock does; the client lane, E17 M2 T3).

## Status

| Batch | Purpose | State |
|---|---|---|
| smoke (`E04a-smoke.h3m`) | prove that the game accepts our files | **works** (user, 2026-10-03) |
| 1a (`E04a-batch-1a`) | Q23 damage rounding (three encounters that separate exact, single, double and x87-style arithmetic), Q21 death stare, the hero's attack in the Ballista, Basic Artillery and First Aid control, Ballista ammunition (S-01), Elixir of Life regeneration (S-04), the Swordsman specialties (S-03) | **evaluated** (2026-10-03): `docs/epics/E04a-log.md`, "The design note at closure"; the First Aid Tent with the skill is left for 1b |
| 1b (`E04a-batch-1b`) | tactics: zone, war machines, placement rules, the disabled Tactics formation (OQ-1–OQ-3); surrender price, discounts and consent (D-1, D-2, D-5); Shackles of War against a monster (D-6); experience for war machines and with Learning, captured war machines (D-3, OQ-6, OQ-5); Necromancy rounding (D-7); the commanded First Aid Tent (T7b leftovers); war machines with creature artifacts and the Golden Bow, the Ballista's range penalty (artifacts open 1–2); Angelic Alliance mixing (artifacts D1); Xeron's speed (H-2) | **evaluated** (2026-10-04): `docs/epics/E04a-log.md`, "The design note at closure"; decisions in OPEN-QUESTIONS Q32; not staged: D8 (an E08–E10 input) |
| 2a (`E04b-batch-2a`) | Chain Lightning by screen or hex distance and its tie order (Q44, X-6), aiming Fireball and Implosion and the aimed stack's resistance roll (BAT-MAG-003/007/008, X-5), a spell specialist's rounding with Sorcery against creature levels, Golems and elementals and the Gold Dragon's immunity (X-1, X-2), the Orb with Sorcery (X-1), costs with Mages, Pegasi and Familiars and casting in the Ballista's turn (X-3, X-4), the tactics hand-over (Q40) | **evaluated** (2026-10-06): `docs/rules/surveys/E04b-magic.md` §13, `docs/epics/E04b-log.md` (T2e); Q40 answered; the costs (R6) open for T7 |
| 2b (`E04b-batch-2b`) | the x87 precision of the damage stages, 53 or 64 bits (Q50), Counterstrike's extra round (Q-0008), Fire Shield's reflection base (Q-0010), Shield with Basic Armorer in one product and Armorer alone (BAT-DMG-002, Q-0005), a counter pair: Bloodlust and Weakness add up, Haste and Slow cancel (Q47), an Armorer specialist at level 10 (Q45 (b)) | **evaluated** (2026-10-07): every encounter as the engine's faithful prediction (53 bits; Q-0008, Q-0010, Q47, Q45 (b) observed); `docs/epics/E04b-log.md` (batch 2b folded in) |
| 2c (`E04b-batch-2c`) | the anchor hexes of natural obstacles (Q55: Remove Obstacle, Fire Wall and a flyer on the free hex beside an obstacle, three battlefields), Fire Wall burning on entering, Wait and Defend, the defender's Force Field and Fire Wall shapes (BAT-MAG-027/028), a walker's path among equally short ones past a Fire Wall (BAT-MOV-003), Berserk between two equally near stacks (BAT-MAG-025), Hypnotize against a wounded stack, Expert and Basic Cure on a hypnotized stack (BAT-MAG-026, Q-0012) | **evaluated** (2026-10-07): every encounter as the engine's faithful prediction (H1's round 3 after the user's correction, BAT-Q2); A2 confirms Q55's anchors; `docs/epics/E04b-log.md` (batch 2c folded in) |
| 2d (`E04b-batch-2d`) | where a clone appears, its turn, shots, rounds and death by any damage, and the surrender price with a clone (CL1; BAT-MAG-038, BAT-FLE-002); a clone on its own crowded two-hex original (CL2, BAT-QUIRK-7); Resurrection's and Sacrifice's targets (RA1, BAT-QUIRK-5, S-15) and corpses (RA4); Basic Resurrection's temporary creatures at the battle's end, with a Ballista too (RA2, RA3; BAT-QUIRK-6, S-20); Necromancy and experience from created stacks, the elementals' native terrain (NE; BAT-Q7, BAT-TER-001); Summon Elemental's place, a dead elemental's slot, the limit of 20 stacks, a side left with only elementals against an elimination, a retreat and a surrender (SU; BAT-MAG-037/039, BAT-Q7) | **evaluated** (2026-10-08): as the code reading everywhere but the elementals' native terrain (natives on grass, as the engine; the reading of 0x43D730 refuted); the engine's surrender price refuted (created stacks left out; fixed); BAT-QUIRK-7 observed (fix-optional), BAT-Q7 answered; `docs/epics/E04b-log.md` (batch 2d folded in) |
| 2e (`E04b-batch-2e`) | the code reading of the casting limits and the spell defences where the wiki or VCMI disagree (BAT-Q21, BAT-Q22): the Faerie Dragons and Ogre Magi under the Orb of Inhibition (OI), Blind at Troglodytes, Mirth and Sorrow at golems and elementals and Poison at Gargoyles under the Orb of Vulnerability (OV), the Unicorn aura under it (UA, mass Slow four times), Recanter's Cloak against Stone Gaze and the Archangel (RC), Power of the Dragon Father against Poison and the Thunderbirds' bolt with the Death Stare as a control (DF), Bless, Curse, Precision, Fortune, Misfortune and Slayer at the war machines (WM; BAT-MAG-061, 062, 064, 066, 067) | **evaluated** (2026-10-11): the code reading everywhere but the Unicorn aura, which the Orb lifts as the wiki and VCMI say (12 of 12 slowed); the Faerie Dragons are stopped by the Orb of Inhibition (the engine followed the wiki and VCMI: fixed); RC's Stone Gaze (8 attacks) and DF's bolt and Poison (3 and 4) are weak, as no save in battle allowed the planned tries, but decisive with UA's aura (the user, BAT-Q27); `docs/epics/E04b-log.md` (batch 2e folded in) |
| 2f (`E04b-batch-2f`) | increment 17's opening-spell candidates and T8b's leftovers (BAT-Q27): when the defender's Armor of the Damned casts with its first stack blinded (AD; the code and the wiki against VCMI, BAT-Q23) and under the Orb of Inhibition (AO); BAT-Q24's learning after a won battle: a level-1 and a level-3 spell without Wisdom (EL), a spell book in the backpack (EB), Basic Wisdom as the control (EW); Power of the Dragon Father against its hero's Bless (DF), the Pendant of Second Sight against the Unicorns' Blind (PS), a hypnotized stack and its owner's Pendant of Life against Death Ripple (HP; BAT-MAG-063, 064, 068, 069) | **evaluated** (2026-10-11): every point as the engine and the code: the opening spells at the first stack that takes its turn and under the Orb; Eagle Eye's learning needs a worn book and Wisdom + 2 (BAT-Q24: the code, against VCMI; the message names the unlearned picks too); the Dragon Father, the Pendant (0 blinds in 41 attacks) and the controller's Pendant as predicted; `docs/epics/E04b-log.md` (batch 2f folded in) |
| 3a (`E04c-batch-3a`) | the special battlefields (E04c T3): morale, luck and the native bonus on Cursed Ground against plain grass with an army of morale −3 (D-1, S-28; BAT-TER-003, 006), the SoD pictures of Cursed Ground and Magic Plains (D-4), Clover Field with Stronghold, Fortress, Conflux and town-less creatures (D-2), Holy Ground, Magic Plains and Lucid Pools as controls | **evaluated** (2026-10-13), **run by an agent** on the capture harness (the first battle batch so; batch 1a's R1 replayed first as the cross-check): every value as the code reading: Cursed Ground morale and luck 0 for every stack, −3 included, and no native bonus; the SoD pictures make the fields 2 and 1; Clover Field +2 for towns 6–8 only (VCMI refuted); S-28 not a quirk (BAT-Q39). `docs/epics/E04c-log.md`, T3 |
| 3b (`E04c-batch-3b`) | which tile decides the battlefield, the attacker's or the defender's, for a Clover Field and for the shore (the adventure lane's derivation, survey §4) | **evaluated** (2026-10-13), run by an agent: the defender's tile for both; the first run found no shore at all, as our writer did not set the coast flag `0x40` that every game map has (now written, `docs/formats/h3m.md`). `docs/epics/E04c-log.md`, T3 |
| 3c (`E04c-batch-3c`) | a siege's walls, gate and moat (E04c T5e): the moat's stop, damage on entering, landing and defending in place and its −3 defense below 0 at an Inferno with a Citadel (D-10; BAT-SIE-004 to 006), the gate's opening, closing and passage and the shots through the closed and the open gate at a Castle with a Fort (D-8; BAT-SIE-003, 008), the Tower's mines (D-9; BAT-SIE-007) | **evaluated** (2026-10-14), **run by an agent** in hot seat with both armies commanded (`experiments/agent/siege.py`): every value as the code reading and the engine: the moat 90 each time, the strike in the moat 127 (VCMI 125), the walk around a moat hex, the gate open with a stack on it and closed after the walk out, refused with a stack on 94; the shot through the open gate half (46), through the closed one a quarter (17); ten hidden mines of 150, a walker over three of them losing 450 and walking on. `docs/epics/E04c-log.md`, T5 |
| 3d (`E04c-batch-3d`) | the Catapult, Ballistics and Earthquake (E04c T6d): the automatic Catapult's aim and a destroyed wall's and gate's passage at a Castle with a Citadel (D-11, D-13; BAT-SIE-010 to 012, 014), the misses and re-aims under Advanced Ballistics at a Fort (D-12; BAT-SIE-011, 014), Earthquake by both sides at a Citadel (D-14, D-15, S-08; BAT-SIE-015) | **evaluated** (2026-10-14), **run by an agent** (`experiments/agent/catapult.py`): every value as the code reading: the walls first, then the gate, then the keep; misses on the nearest other wall; 78 opened, 62 not; the destroyed gate passable without the moat; the defender's Earthquake drew the absent towers and their destruction marked its first stack dead (the engine harms none, BAT-QUIRK-22). `docs/epics/E04c-log.md`, T6 |
| 3e (`E04c-batch-3e`) | the arrow towers (E04c T7c): the turrets' counts and order and the keep's and towers' damage at Castle towns (BAT-SIE-016, BAT-SIE-018, D-18), under the target's Air Shield and Armorer (S-06, D-16) and the defender's Archery (S-07, D-17), a keep commanded with Artillery, the automatic keep's target between ten Marksmen and one (D-19) | **evaluated** (2026-10-14), **run by an agent** (`experiments/agent/turrets.py`): every value as the code: N = 5, the keep, the upper and the lower tower first every round, then the Catapult; the shots within 2N..4N, lowered by Air Shield (9, 7, 7, 7, 8) and Armorer (mean 12.3), unchanged by Archery: S-06 and S-07 refuted in the user's version; the commanded keep one shot a turn, a Wait accepted. **D-19: the keep shot the single Marksman first**, as the wiki's computer rule, not the engine's (BAT-Q45). `docs/epics/E04c-log.md`, T7 |
| 3f (`E04c-batch-3f`) | the automatic turret's target (E04c T7d): the Fight Value against the AI value, the turns to attack, desperate mode, a war machine's share (BAT-SIE-020 to 023) | **evaluated** (2026-10-14), **run by an agent** (`turrets.py`): every target as the code. `docs/epics/E04c-log.md`, T7d |
| 3g (`E04c-batch-3g`) | the siege's other rules (E04c T8): the battle window's Surrender and Retreat buttons at a Castle, a Rampart and a Stronghold with the Escape Tunnel (BAT-SIE-024), the defenders' morale and luck (BAT-SIE-025), Teleport at Basic, Advanced and Expert across the moat and the walls (BAT-SIE-026, D-20), Force Field beside the walls (BAT-SIE-027) | **evaluated** (2026-10-15), **run by an agent** (`experiments/agent/town.py`): every value as the code; the Brotherhood of the Sword replaces the Tavern's morale (+2 in all, D-21: the wiki refuted, VCMI agrees). `docs/epics/E04c-log.md`, T8 |
| 3h (`E04c-batch-3h`) | the automatic Ballista's target (E04c T7e): a tie to the later stack, the turns against "can attack next turn", desperate mode, the value of a small stack, an enemy Ballista under Expert Artillery and without (BAT-WAR-008, BAT-SIE-021) | **evaluated** (2026-10-15), **run by an agent** (`experiments/agent/ballista.py`): every shot as the code reading once the estimate starts from the Ballista's record (2..3, not its hero's multiplied range: the first port's predictions for TU and DN refuted, the port fixed); VCMI's rule refuted (TI, DE, DN, AR). `docs/epics/E04c-log.md`, T7e |
| E23 4a (`E23-batch-4a`) | the original's computer for a side without a hero (E23 T7; survey `E23-battle-ai.md` §3): S-25's let-off from a forced bad-morale freeze (LO, BAT-Q33), no Wait below Hard (W1), the walls test's wrong records (S4, slip 2), the elementals never casting (C1), the Faerie Dragon's casts and their free hex (C2), the raise against the walker's value (C3a, C3b), the Ogre Mages' skip (C4) | **evaluated** (2026-10-23), **run by an agent** (`experiments/agent/ai.py`): as the code reading in every row: 28 of 105 neutral picks let off, a human's none; Defend on Normal, Wait on Hard; a garrison holding behind a destroyed mid-upper wall, sallying behind the mid-lower; no elemental cast; 8 dragon casts of 8, the area spells at the free hex; an attack instead of raising Peasants, two Champions raised; Bloodlust at every turn without a walker's value (Normal), 3 skips of 21 with one (Easy). `docs/epics/E23-log.md`, T7 |
| E23 4b (`E23-batch-4b`) | a computer player's hero (Tan, `owner = "tan"`; E23 T7): the let-off for a computer player (LC), the shooter's tactics placement (H1), the hero's cast only when due now (H3), the never-cast spells (H4), the retreat test's share and cap on Hard (R1a, R1b) | **evaluated** (2026-10-23), **run by an agent**: as the reading in every row but one: 14 of 60 Tan picks let off; Bless at the Archers' own activation; no cast of the six spells; a retreat at 0.143, a fight at 0.172 and a retreat at the next activation at 0.158; **H1 against the port**: the Archers go to hex 15, the port's to 9 (the original's neighbour table has no side-column neighbours; the battle queue's inbox) |
| E23 4c (`E23-batch-4c`) | batch 4a's rest (E23 T7): the walker's draw between two equal targets (W3, ten seeds), the Ogre Mages' strength floor (C4f3, C4f2), the besieger's wall shot and walk with Red in auto combat (SC: S1, S2), the automatic First Aid Tent's patient (TP, TP2, TP3: BAT-Q51) | **evaluated** (2026-10-23), **run by an agent**: as the reading: both targets across the seeds (6 and 4); the lone Champion blessed only by weaker casters; the tent heals the stack whose top creature lost the most, 7 of 7 with two hurt (against BAT-WAR-003's uniform draw, BAT-Q51); SC's locked-out wall shot not reached (Red's Catapult breached first) |
| 2g (`E04b-batch-2g`) | the battle lane's inbox (2026-10-24): BAT-Q62's breath into a side column with its control (BR, BC), the surrender price after a Basic Resurrection (SP, BAT-Q28 row 7), a striker the Fire Shield killed and the next attacker (FS, row 4, S-23), Resurrection at a two-hex corpse's head with a later corpse on its rear hex (RS, row 10, S-24) | **evaluated** (2026-10-24), **run by an agent** (`experiments/agent/ai.py`, hot seat, both sides commanded): as the code reading in every row: the Ballista's rear hex in column 16 spared, its front hex in column 15 struck (BAT-QUIRK-28); 750 before and after the raise, 0 with fewer left than raised (BAT-FLE-002 aligned); the retaliation spent on the dead Archangel, the Royal Griffins not struck back (BAT-QUIRK-29); the Swordsman raised (BAT-QUIRK-30). SP's counts as the user's RA2 (the harness's check) |
| 2h (`E04b-batch-2h`) | batch 2g's second map (a player has at most eight heroes): a hypnotized stack's morale and luck (HM), elementals summoned in the wait phase and Wait there (WP, WK; row 8), a freeze before a speed tie (FT, row 9), Wights wounded after they waited (TS), Archers that shoot from a Fire Wall and burn to death (MR, its control MRc) | **evaluated** (2026-10-24), **run by an agent**: as the code reading: the controller's morale 4 and luck 3 (BAT-MAG-026 aligned); the slower Pikemen before the summoned elementals, the Wait button disabled and the W key ignored (BAT-TRN-002 aligned); the Demons before the Medusas after the Wolf Riders' freeze (BAT-TRN-001 aligned); no regeneration in the wait phase (BAT-TRN-005, as the engine); the good-morale draw taken before the burn (the dying Archers keep the bit; no outcome differs, BAT-MOR-003) |
| E08 1a (`E08-batch-1a`) | the adventure map's first batch (E08 T10a): when a day's movement points are set, two hot-seat battles that take a slow stack out of an army in the other player's turn, on day 1 and day 2, and a dismissed slow stack as their control (ADV-Q4, ADV-MOV-002); which tile prices a step off a road, on grass onto swamp and on swamp onto grass (ADV-Q3's D-2, ADV-MOV-003); the land table as a control (ADV-MOV-001). Paths are counted by their marks: scouts explore each walker's row beyond the farthest predicted step. Both specs were reviewed by a second agent before staging | **evaluated** (2026-10-12): as the code reading everywhere: points set at the owner's turn start on day 1 and day 2 (2000, not 1560; ADV-Q4 answered), off a road the tile left prices the step both ways (9 and 14 steps), the land table (15). The map played was a stale build without Q4c (the review's control); the user's statement stands in for it (no change of the day's points when a stack is dismissed or gained). `docs/epics/E08-log.md`, T10c |
| E08 1b (`E08-batch-1b`) | the starting army of sixteen heroes placed with everything their hero type's own, over up to eight loads: the independence of the second and third slots' rolls and the war machine's chance (ADV-Q6, GAM-SET-001) | **evaluated** (2026-10-12): one load sufficed: a hero with its third stack but not its second (VCMI's single roll refuted) and a war-machine hero without its war machine (the wiki's 100 % refuted), as the code reading; ADV-Q6 answered; `docs/epics/E08-log.md`, T10c |
| E08 2 (`E08-batch-2`) | the adventure map's second batch (E08 T16b), the first with the stamp: the points left after a step (D-3, ADV-Q3; ADV-MOV-006): sand onto a cobblestone road with 200 points (the survey's example: 50 left and one more road step by the reading and the wiki, 0 and no step by VCMI), onto a dirt road as the control (no step for any source; 0 left by the reading and VCMI, 50 by the wiki), 100 and 50 points left off a road (100 by the reading and the wiki, 0 by VCMI; 0, 0 and 50); the amounts of random resource piles (D-5, ADV-Q10; ADV-PIK-001): 16 wood and 16 mercury piles picked up one by one (a wood pile of 5 or a mercury pile of 6 refutes VCMI's ranges; neither in 32 refutes the reading, 0.054 % under it). Hot seat, one day: Red walks, Blue collects | **evaluated** (2026-10-13): as the code reading everywhere: D3a 50 points kept on a cobblestone road and a further step (VCMI: 0), D3b 0 on a dirt road and no step (the wiki: 50), D3c 100 kept on snow (VCMI: 0), D3d 50 dropped to 0 (the wiki: 50); D-5's piles: wood 5–9 with three of 5, mercury 3–6 with four of 6 (VCMI's ranges refuted). The stamp matched. `docs/epics/E08-log.md`, T16c |
| E08 3a–3c (`E08-batch-3a`, `-3b`, `-3c`) | increment 3's monsters and battles (E08 T22a2a, T22a2b): the monster's answer at r = 0.5 exactly, with its own type for sympathy and on Easy (D-8 to D-10; ADV-MON-007), the split's upgraded stack and its survivors after a retreat (D-11, A-6; ADV-MON-009, -010), the default experience of the heroes off the map (D-12), a custom experience of 5 000 at load, a surrender's gold between two players (D-13) and the defender's tight formation from the map | **evaluated** (2026-10-20), **run by an agent** (the capture harness, E08 T22a3; Easy for 3a, Normal for 3b and 3c): as the code reading everywhere: the flee offers on Easy and the battles on Normal (D-9, D-10), the join offer at Diplomacy 3 only for aggression 3 twice (D-8), Halberdiers at both draws of 50 (D-11), 23 Pikemen kept of 30 after a retreat (A-6, which the engine fixes: ADV-QUIRK-7), a 90 among 152 heroes (D-12), 1 200 gold from the surrendering attacker's player to the winner's (D-13); VCMI's way: four level-ups' gains at load and the map's tight formation reset to loose (ADV-QUIRK-8, fixed). The stamps matched. `docs/epics/E08-log.md`, T22b |
| E08 4a–4c (`E08-batch-4a`, `-4b`, `-4c`) | increment 4's hero progression (E08 T32a, decision 67; survey `E08-progression.md` §7): the levels at load chosen by the computer's evaluation or always left (D-20), level 10's primary row (D-15), the Elementalist's Wisdom at level 3 (D-16, A-10), three dialogs after one battle (§2.1), a known school's weight (D-17), each predicted from the hero's seed byte by `crates/h3-map/examples/e4_score.rs`; the level limit at load and at a gain (D-21, D-19; 4b, a map of its own); decision 45's rows (4c: the topmost of two grounds, a full army's raised Skeletons, a destroyed Ballista's artifact, an attack on a hero on a Cartographer) | **evaluated** (2026-10-21), **run by an agent** (the capture harness, E08 T32b2; 4a four times, 4b and 4c once as committed; Easy; scored in T33): as the code reading in every row but one: 65 of 66 heroes fit `e4_score`'s reading whole (the 66th in its skills, a starting bonus's Centaur's Axe in its attack); conclusive against the other source, none for it: always-left 16 of 20 (D-20), VCMI's row by the old level 7 of 12 (D-15), intervals 3 and 3 12 of 12 (D-16, A-10), the levels drawn up front 8 of 8 (§2.1), VCMI's school weight 1 of 12 (D-17, settled by the one: the user, ADV-Q18); the limit at load and at the cap (D-21, D-19); the topmost ground, 6 Skeleton Warriors for 9 Skeletons (VCMI's 9 refuted), the destroyed Ballista's slot empty; **E4-10 against the engine**: no path and no battle from above onto a hero on a Cartographer's entrance, the original's test reading the object under the hero (0x4FCBD0): the engine follows it (ADV-OBJ-004, the user, ADV-Q18); `docs/epics/E08-log.md`, T32b2 and T33 |
| E08 5a–5e (`E08-batch-5a` to `-5e`) | increment 5's movement and scouting (E08 T36a, T36b, decisions 78, 80, 81; survey `E08-hero-movement.md` §9): 5a the day's points by Logistics, Boots of Speed, Equestrian's Gloves and a creature specialty (E5-1, a check), flying's price on an inland and a coastal cobblestone road (D-24, E5-4), water walking's price across a lake (E5-5, a check), a Fortress army on swamp under the RoE Cursed Ground (D-23, E5-6a) and the SoD one, class 223 (E5-6b, the agent's call: whether the loader gives it class 21); 5b where a move may end, a tree beyond a tree line and a water tile (D-25, E5-7), a flight through a strip of unexplored tiles with a walker as the control (A-13, E5-9), a flight over a Border Gate without its key (E5-11); 5c and 5d a Logistics specialist's day's points in single precision or exact (D-22, E5-2: Gunnar, Kyrre and Dessa levelled at load to 2, 3, 6 and 12, scored from the seed byte and the recorded skills by `e4_score`); 5e, on a map banning every skill but Logistics and Scouting, a level-up's Logistics and Boots of Speed put on in the day (E5-3, a check) and a level-up's Scouting and the Spyglass put on in the day, with probe tiles at distance 6 (D-26, E5-10) | **evaluated** (2026-10-22), **run by an agent** (the capture harness, E08 T37b; 5a, 5b and 5e once, 5c and 5d twice; Easy; scored in T38, survey `E08-hero-movement.md` §13): as the code reading in every row but one: D-22 single precision six conclusive heroes of six, D-23 both Cursed Grounds (21, 223), D-25, D-26 (no reveal in the day nor at the new day), A-13 (the flyer crosses the unexplored strip), E5-11 (over a Border Gate without its key), the consensus rows; **E5-4 against the reading's D-24**: an inland road's steps cost 50 under Angel Wings; the re-read found the tile bit the price tests means "no object blocks the tile", not the coast, which also corrected A-14's gap and A-11 (the user, ADV-Q22); `docs/epics/E08-log.md`, T37b and T38 |
| E08 6 (`E08-batch-6`) | increment 6's army and hero management (E08 T46, T47b1, decisions 100, 105, 107, 109; survey `E08-army.md` §9), one map of 14 heroes: the army dialog with a full army and a compliant group, OK without a change and room made by a dismissal (E6-1, E6-2); a hero's last stack in the exchange (E6-3); the split into a one-stack hero's empty slot (A-16, D-27; E6-4); the tactics formation off and on against a monster (E6-6); Scholar's limits from both sides (E6-7); Wizard's Well's questions, its position and a right-click in the backpack (§5.3, D-28; E6-8); Titan's Thunder's book (E6-9); the backpack's arrow (E6-10); a meeting's price (E6-11); E6-5 (a stack of 40 000, A-15) dropped by E08 decision 109 | **evaluated** (2026-10-23), **run by an agent** (the capture harness, E08 T47b2; three runs, every field the same; Easy; `experiments/results/E08-batch-6.md`, two lines filled by the agent from run 3: E6-7's composed message, E6-8's screen; scored in T48, survey `E08-army.md` §13): every row as the code reading, three of them against VCMI: A-16 and D-27 (E6-4: the split's maximum leaves 1 and gives 9), §5.3 and D-28 (E6-8: the assembly question once per player and on the right click, the Well on the first position that takes it, a combination in the backpack only shown), the backpack's arrows rotating the array (E6-10); the consensus rows E6-1 to E6-3, E6-6, E6-7, E6-9 and E6-11 confirmed; no question |
| E08 7a, 7b (`E08-batch-7a`, `-7a-roe`, `-7b`) | increment 7's rewards on the map (E08 T56, decisions 129 to 132, 139, 142; survey `E08-rewards.md` §11, 23 rows in two runs): 7a the pickups and the objects that teach, a guarded artifact without a text (D-29), where a pickup's artifact goes (D-30), 40 random artifacts (D-31), chests and the Learning Stone with Basic Learning, chests, a monster's treasure, Corpses, Wagons and Tombs with a full backpack, 15 random Shrines (D-34), 30 Universities (D-36), two Tombs and a battle (E7-1 to E7-6, E7-8 to E7-11; a 72 map), and its RoE map's 60 Witch Huts (E7-7: D-33, A-21); 7b Pandora's Box's skill, mana, Learning and spells (D-37 to D-39), the Pyramid's golems (D-40), an event's stop, colours and repeats, a box's artifact and creatures without room, a looted Pyramid twice, the Pyramid's spell without Expert Wisdom, a path past a hidden event (A-23) (E7-12 to E7-23; skills banned but Wisdom and Learning) | **evaluated** (2026-10-27), **run by an agent** (the capture harness, E08 T57: 7a four times, the RoE map once, 7b three times, the last of each recorded; Easy; `experiments/results/E08-batch-7a.md`, `-7a-roe.md`, `-7b.md`; scored in T58, survey `E08-rewards.md` §15): every dispute's row as the code reading, conclusive against VCMI or the wiki (D-29 to D-31, D-33 with A-21, D-34, D-36 to D-40), the full-backpack rows (the count tested before a free position) and the consensus rows confirmed; **E7-23 against the reading's A-23**: a path crossed a hidden event (the corridor half's targets were unexplored, so it tested nothing); the re-read found an event's tile no stop for the pathfinder (`place_object_tiles` clears its entrance bit), A-23 withdrawn (decision 131); no question; `docs/epics/E08-log.md`, T57 and T58 |
| E08 8a, 8b (`E08-batch-8a`, `-8a-water`, `-8b`) | increment 8's boats and the sea (E08 T67, decisions 162, 163, 165, 174; survey `E08-sea.md` §11, 16 rows in two runs): 8a movement and the shore, the Admiral's Hat's conversion at boarding and landing with about 50 points left after the step and a control (D-41, E8-1, E8-2), a landing at an event's, a hole's and a free coastal tile (D-42, E8-3), 80 points on Favorable Winds: a diagonal, then a straight step (D-43, E8-4), a Flotsam beside the coast for a flyer's click, a flyer's arrow key, a water walker and a walker (D-45, E8-7), the day's sea points (E8-10, A-28), a guarded landing (E8-15), Blue boarding Red's boat (E8-16); its water map a hero written on water (D-44, E8-5); 8b a full backpack at Sea Chests and Survivors (E8-6), the sea pickups' draws (E8-8), Ocean Bottles' default texts (E8-9), the deck and the two boats (E8-11, E8-12), a monster on water (E8-13), events on water (E8-14) | **evaluated** (2026-10-29), **run by an agent** (the capture harness, E08 T68a: the water map twice and 8a three times, the last of each recorded; T68b: 8b four times, two recorded; T69b: the one-row batch E8c, `E08-batch-8c`, once; Easy; `experiments/results/E08-batch-8a.md`, `-8a-water.md`, `-8b.md`, `-8b-run2.md`, `-8c.md`; scored in T69 and T69b, survey `E08-sea.md` §15, §16): D-41 to D-43 conclusive for the reading against VCMI; D-44 (a hero written on water stays on foot; the import keeps refusing it, ADV-Q34); A-28 confirmed (not reproduced); **E8-7 against the reading's D-45**: the flyer's click found no path to a sea pickup, reverted to the wiki's and VCMI's side; the re-read raised **D-46** (a flight over a water tile holding an object), confirmed by E8c's E8-17 (ADV-Q35, decision 179); the consensus rows and the draws confirmed; `docs/epics/E08-log.md`, T68a to T69b |
| E08 9a, 9b (`E08-batch-9a`, `-9b`) | increment 9's mines, the week and owned objects (E08 T78, decisions 193, 198, 201, 202; survey `E08-economy.md` §15 and design §17, 12 rows in two runs): 9a the visits, a neutral abandoned mine's Troglodytes split or not (D-47, E9-1), an owned mine's guards: Leave Guards, the question, the field and who plays them (E9-2), flagging, a second visit and another player's flag (E9-3), two Lighthouses at sea and their surroundings at load (E9-4, A-33), a Shipyard's boat at a visit, its refusal with a hero on the boat tile and its use without a visit (E9-5); 9b the day's start over fifteen days, no income on day 1 and the mines' (E9-6), the heroes' and the Crystal Dragon's income (E9-7), the weekly objects through two weeks and one load for every player (E9-8, decision 201), the monsters' growth in sixteenths and its cap (D-49, A-32; E9-9, E9-10), timed events (E9-11), spell points (E9-12) | **evaluated** (2026-10-30), **run by an agent** (the capture harness, E08 T79a: 9a five times, two recorded; T79b: 9b three times, two recorded; every reading the same but the draws; Easy; `experiments/results/E08-batch-9a.md`, `-9a-run2.md`, `-9b.md`, `-9b-run2.md`; scored in T80, survey `E08-economy.md` §19): every row as the code reading but one: D-47 (E9-1: an abandoned mine's Troglodytes split as a wandering monster's, seeded by the entrance), D-49 (E9-9: the growth in sixteenths, 51 and 97 against VCMI's 52 and 98) and A-32 (E9-10: 4 095 capped to 4 000) confirmed against VCMI; an owned mine's guards played by their human owner (E9-2); the Cornucopia's 5 (E9-7); one load a week for every player (E9-8); **E9-4 against the reading's A-33**: Lighthouses owned at load revealed their surroundings on day 1; the re-read found the game's start revealing around every owned object (`reveal_owned` from `adventure_manager_start`), A-33 withdrawn; no question; `docs/epics/E08-log.md`, T79a, T79b and T80 |
| E08 10a, 10b (`E08-batch-10a`, `-10b`) | increment 10's dwellings and hiring (E08 T89b, decisions 237, 244, 246; survey `E08-dwellings.md` §13 and design §16, nine rows in two runs, E10-2 dropped by decision 238): 10a the visits, a neutral dwelling's guards, their question's size word, their unsplit and unowned battle and the flag (E10-1), a Guardhouse's free Pikemen twice and to a full army (D-52, E10-3), the most and the purchase at one's own Barracks and the dialog closed after it (E10-4), the other resource bounding the most (E10-5), an ally's dwelling in a hot seat of two allies and a computer enemy (E10-6), three random dwellings' kinds, anchors and entrances (E10-7); 10b the week's refill of counts and guards, owned or not (E10-8), a Refugee Camp through a week: its draw, the rest, deserted, a new draw (E10-9), the hint and the popup (E10-10) | **evaluated** (2026-11-03), **run by an agent** (the capture harness, E08 T90): every row as the reading predicts (D-52 confirmed); `docs/epics/E08-log.md`, T91 |
| E09 TWN-1 (`E09-batch-1`) | increment 1's towns (E09 T3a, decision 15; survey `E09-towns.md` §13): the editor's standard sets at day 1, owned and neutral, with and without a Fort, over three new games (TWN-1-1, TD-3); a neutral town's explicitly empty custom garrison and eight drawn ones (TWN-1-2, TD-5); the garrison's merge into a lone visitor's seven stacks at a siege, the defender's win and the attacker's (TWN-1-3, TD-7); a siege won against a neutral town, then a later step onto the gate (TWN-1-4) | **evaluated** (2026-11-03), **run by an agent** (the capture harness, E09 T3b: two whole runs recorded, Easy, hot seat; `experiments/results/E09-batch-1.md`, `-run2.md`; scored in T3c, survey `E09-towns.md` §15): every row as the code reading: the level-2 dwelling in 21 of 96 owned towns with a Fort and none without one (VCMI's level 1 always and 50 in 100 refuted), both dwellings in every neutral town; the empty custom garrisons empty 12 of 12 (VCMI draws them); the merge by greatest gain, its ties and its extra round as predicted (VCMI's refuted); after a siege won the attacker outside with the step paid, no town screen, the garrison's leftovers lost. **Not predicted:** building 23 in every Rampart, Necropolis and Conflux town of the standard set (not in VCMI); re-read in T5b (`TWN-Q5`, decision 25); `docs/epics/E09-log.md`, T3b and T3c |
| E08 11a, 11b (`E08-batch-11a`, `-11b`) | increment 11's teleporters (E08 T99b1, T99b2a, T99b2b, decisions 269, 274 to 277; survey `E08-teleporters.md` §12 and design §16, 19 rows in two runs): 11a the jumps: a path past a two-way monolith and the arrival (E11-1, E11-2; D-58), a guard beside an exit (E11-3), a one-way exit and an exit held by one's own hero (E11-5, E11-4), a gate's meeting and battle (E11-6, E11-7), a gate without a pair and the gates' tie (E11-8, E11-9; D-56), a Whirlpool's weakest stack, a tie, lone stacks and the bound, the Hats (E11-10 to E11-13; D-54, D-55, A-38), Replay Opponent Turn over an enemy's jump into the shroud (E11-18, A-41), the guards at a jump and a revisit (E11-19); 11b the space key: at an owned dwelling and at a two-way monolith with 0 points (E11-14), a channel of four pressed 60 times (E11-15, D-53), three Whirlpools pressed 60 times with a hero of the team on one's visitable tile and an empty boat on another's (E11-17, D-57), a Whirlpool landing on an enemy hero and the next turns (E11-16, A-37) | **evaluated** (2026-11-07), **run by an agent** (the capture harness, E08 T100a, T100b; three runs each): every row as the reading predicts but E11-19 (the guard beside the entrance fought before the jump, against the design's call: E08 decision 279, the guard first for every entered object, ADV-Q47); D-53 to D-58 confirmed, A-37, A-38 and A-41 as read, A-43 found (not reproduced, decision 280); survey `E08-teleporters.md` §15, `docs/epics/E08-log.md`, T101. Batch E11c (below) ran decision 279's investigation |
| E08 11c (`E08-batch-11c`) | decision 279's investigation (E08 T103c, decisions 279, 282, 284; design §16, the agent's call; four rows, Red's turn of day 1): a one-way exit's arrival beside a guard, Space on it and the step off into the guard's zone (E11-20), a guarded mine and a guarded Learning Stone, which came first by the memory at the battle's opening (E11-21, E11-22), Space back and forth on a two-way pair whose exit is guarded (E11-23) | **evaluated** (2026-11-07), **run by an agent** (the capture harness, E08 T103c; three runs, alike but the starting gold and a level-up's offers): every row as read: the guard before the mine's flag and the stone's experience (decision 279's order for every entered kind, T103d), no fight on a one-way or two-way arrival or at the key's visit; survey `E08-teleporters.md` §15.1, `docs/epics/E08-log.md`, T103c |
| E08 12a, 12b (`E08-batch-12a`, `-12b`) | increment 12's garrisons and bonus visitables (E08 T109b, decisions 299 to 303, 309, 312 to 314; survey `E08-garrisons-bonuses.md` §12 and design §18, 17 rows in two runs): 12a the garrisons, day 1: a move through an own vertical garrison (E12-1, D-59), an empty neutral garrison on the way (E12-2), an own garrison not removable (E12-3, D-61), a hero in an anti-magic garrison attacking out of it and attacked in it (E12-4, D-60), an owned garrison's reveal at the start (E12-5), a neutral garrison won (E12-6); 12b the bonus visitables through days 1 to 8 and the first days of weeks 3 and 4: the Sirens before and after a battle (E12-7, E12-8; D-64, A-44), a Magic Spring's entrances (E12-9, D-62), the Stables visited again (E12-10, D-63), the Idol and the Temple by the day (E12-11), two Fountains of Fortune (E12-12), the movement objects and the Admiral's Hat (E12-13, E12-15), the hint's bonus lines (E12-16) and a School of War without gold (E12-17) | **written** (2026-11-11; not run yet: the recipes and the runs are E08 T110) |
| E08 13 (`E08-batch-13`) | increment 13's creature banks (E08 T119, decisions 339, 343, 345, 346; survey `E08-banks.md` §11 and design §19, 12 rows in one run, days 1 and 2): the 27 records drawn at the start (E13-1), a declined Stockpile and Crypt with their hints for both players (E13-2, D-66), the bank battle's rules against a Dwarven Treasury with Expert Tactics, two war machines and four stacks in slots 0, 2, 4, 6 (E13-3), the Griffins' hexes (E13-4, D-69), the deck from the coast and from a boat (E13-5), the dialogs after a full army's win (E13-6, D-67), Dragon Utopia's artifacts into a full hero's backpack (E13-7, D-68), looted banks searched again (E13-8), a retreat (E13-9), the rewards' resources (E13-10, D-65), where the hero stands (E13-11), the Shipwreck's water tile under a flight and a water walker (E13-12) | **written** (2026-11-15; not run yet: the harness, the recipe and the run are E08 T120) |
| E08 14 (`E08-batch-14`, `-14-roe`) | increment 14's trades and services (E08 T128, decisions 368, 373; survey `E08-trades.md` §18 and design §20, 17 rows in one run and the RoE map, day 1 and Red's day 29): the Freelancer's Guild's sale (E14-1, D-71) and its most (E14-2), the two Black Markets' draw with bans, unchanged at day 29 (E14-3), a purchase with no room (E14-4, A-46), the Trading Post's trades and a transfer to Blue (E14-5, E14-6), the Altar's screens by faction (E14-7), its artifacts (E14-8), the special ones and the Catapult (E14-9, D-72, A-47), creatures with Learning (E14-10, D-73) and the most (E14-11), the Hill Fort's prices (E14-12, D-74, with four Air Elementals) and states (E14-13), the RoE elementals (E14-14), the War Machine Factory (E14-15), where the hero stands at each (E14-16), a level-up over the Altar (E14-17) | **written** (2026-11-19; not run yet: the harness, the recipe and the run are E08 T129) |
| E08 15 (`E08-batch-15a`, `-15b`, `-15c`) | increment 15's Prison, Market of Time and adventure spells (E08 T138, decisions 398 to 408; survey `E08-spells.md` §15 and design §19, 16 rows in three maps, days 1 and 2): the freed prisoner (E15-1) and the eight on the map with a garrison hero (E15-2), the Market of Time's step (E15-3), Cursed Ground and an anti-magic garrison (E15-4), Dimension Door on Magic Plains five times (E15-5), with few points (E15-6), onto water (E15-7, A-52), its cursor over hidden tiles (E15-8, A-53) and dy +9 (E15-16, A-54), Summon Boat's choice (E15-9a, E15-9b, D-75), Scuttle Boat under the fog (E15-10, A-50), Fly's casts (E15-11), Water Walk in a boat (E15-12, A-49), a flight through a hidden strip (E15-13, A-13), Water Walk facing hidden water (E15-14, D-78), a bookless hero's scroll (E15-15, D-79) | **written** (2026-11-21; not run yet: the harness, the recipes and the run are E08 T139) |
| E09 TWN-2 (`E09-batch-2a`) | increment 2's hall (E09 T14a, decisions 41, 42; survey `E09-construction.md` §1, §6, §11; design §33): the Conflux's upgraded Altar of Fire (40) at the hall of a town with the Altar of Fire but not the upgraded Altar of Air (38), with a control town that has it (TWN-2-1, TD-9); Red's hero in its ally Blue's town (one team, both human) at the hall's Tavern: built or refused, and whose treasury pays (TWN-2-2, TD-11) | **evaluated** (2026-11-07), **run by an agent** (the capture harness, E09 T14b: two runs recorded, Easy, hot seat, Tan a computer enemy; `experiments/results/E09-batch-2a.md`, `-run2.md`; scored in T14c, survey `E09-construction.md` §13): TD-9 as the code reading (40 refused without 38, the text naming 38; built in the control; VCMI's and the wiki's refuted); **TD-11 against the reading's prediction**: the ally's visitor refused (Build greyed with every requirement met); the re-read found the build dialog's owner test (0x5D5AE2), so only the owner builds, as VCMI (decisions 41 and 42 stand; no question). **Not predicted:** the town screen's display pieces in the standing set (Castle 23, Stronghold 27, Fortress 23, Conflux 22), nothing for the engine; `docs/epics/E09-log.md`, T14a to T14c |
| E09 TWN-3 (`E09-batch-3a`, `-3b`) | increment 3's growth, recruitment and rows (E09 T23, decisions 74, 83; survey `E09-growth.md` §14; design §47, §55): a creature's month on an upgraded and a base dwelling (TWN-3-1, TD-13); every part of a dwelling's growth in one town (TWN-3-2); the Plague in an owned and a neutral town (TWN-3-3, TD-14); the neutral garrisons over eight weeks (TWN-3-4, TD-15); the Portal of Summoning (TWN-3-5, TD-16, T-11); a purchase with a garrison hero, the visitor's move refused, the garrison hero's points (TWN-3-6) | **evaluated** (2026-11-11), **run by an agent** (the capture harness, E09 T23: two runs of each part, Easy, hot seat; the week's and month's kinds forced as draws, the date written to each week's last day, the garrisons' and the Portal's draws logged; `experiments/results/E09-batch-3a.md`, `-3a-run2.md`, `-3b.md`, `-3b-run2.md`; scored in T23, survey `E09-growth.md` §17): every row as the code reading in every read: only the exact creature doubles (VCMI's level refuted); §1's sum to the unit; the neutral Plague loses ⌈g ÷ 2⌉; a replay of §4 over the logged draws predicts all 56 garrison and count reads of each run; the Portal's count set at the growth, unplagued, its first creature at the town screen; the purchase into the garrison hero's army, one count for an upgraded dwelling's two creatures, the move refused (GENRLTXT 276), the garrison hero's points full next turn. **Not predicted:** the Portal's count stale while it has no creature; the town's hire dialog closes after a Recruit; nothing for the engine; `docs/epics/E09-log.md`, T23 |
| E09 TWN-4 (`E09-batch-4a`, `-4b`, `-4c`) | increment 4's Tavern (E09 T34, decisions 103 to 107, 117, 118; survey `E09-tavern.md` §9, §13; design §78), eight rows in three maps: 4a the two players' offers over eight weeks with the taverns' draws and their ranges (TWN-4-1, TWN-4-8: the Conflux classes' weight), a hire from each slot and its replacement (TWN-4-2), the Recruit button with a visitor and at 5, 7 and 8 heroes on the map beside a garrison hero (TWN-4-6); 4b a retreat in the owner's turn and one in another's, a surrender and a loss (TWN-4-3, TWN-4-4: TD-18), a dismissed hero with artifacts drawn again from a narrowed pool (TWN-4-5, T-14); 4c the Thieves' Guild at one to five taverns and at the Den of Thieves (TWN-4-7: TD-23, T-17) | **run** (2026-11-16, twice each, by the capture harness; scored in the survey's §9) |
| E09 TWN-5 (`E09-batch-5a`, `-5b`) | increment 5's mage guild (E09 T44, decisions 167 to 171; survey `docs/rules/surveys/E09-guild.md` §9, §18; design §97), five rows in two maps: 5a a spell both required and banned by its town (TWN-5-1, TD-25), the Aurora Borealis against the town's and the map's bans (TWN-5-2, TD-26, T-18), the Library built with a visitor (TWN-5-3), a main town's hero on day 1 (TWN-5-4, TD-10); 5b the Mana Vortex with a garrison hero and a visitor over three weeks (TWN-5-5, TD-27) | **evaluated** (2026-11-20), **run by an agent** (the capture harness, E09 T44: two runs of each part, Easy, hot seat; `experiments/results/E09-batch-5a.md`, `-5a-run2.md`, `-5b.md`, `-5b-run2.md`; scored in the survey's §21): every row as the code reading in both runs: the ban wins over the requirement; the Aurora teaches the map's ban (T-18 confirmed) but not the town's; the Library's spares shown and learned at once (5, 4, 3, 2, 1 to 6, 5, 4, 3, 2); the main town's hero knows the guild's spells on day 1; the Vortex at the screen's opening, the garrison hero first, never at a turn's start; VCMI's refuted on TD-10, TD-25, TD-26 and TD-27 |
| E09 TWN-6 (`E09-batch-6a`, `-6b`, `-6c`, `-6d`) | increment 6's trades (E09 T54, decisions 201 to 206, 218; survey `docs/rules/surveys/E09-trades.md` §11; design §117), eight rows in four maps: 6a the Marketplaces' count at 2, 4 and 8 (TWN-6-1, D-70), the artifact sale after the backpack's arrow (TWN-6-3, T-20), Ring of the Magi's price (TWN-6-4), a garrison hero at the merchants, the Freelancer's Guild, the Blacksmith and the Ballista Yard (TWN-6-5, TD-28); 6b an ally's merchants at a count of 0 (TWN-6-2, TD-29, T-19); 6c the merchants' stock on day 1 and day 29 with 18 of the 21 minors placed (TWN-6-8, D-32); 6d a Fortress's second boat on its docked one (TWN-6-6, TD-31, T-21) and the Conflux's University on a map banning Fire Magic (TWN-6-7, TD-30, T-23) | **evaluated** (2026-11-25), **run by an agent** (the capture harness, E09 T54: two runs of each part, Easy, hot seat; `experiments/results/E09-batch-6a.md` to `-6d.md` and their `-run2.md`; scored in the survey's §14): every row as the code reading in both runs: 37, 62, 112; the visitor only (GENRLTXT 274); free at an ally's merchants with no Marketplace; the price of backpack place 0 for the artifact shown; 600 for Ring of the Magi; a second boat on the one spot through the dock's pixel; a banned school taught; the unplaced minors on day 1, all seven redrawn on day 29; T-19, T-20, T-21, T-23 and T-28 confirmed, VCMI's refuted on D-70, TD-28 to TD-31 and D-32 |
| 2i (`E04b-batch-2i-a` to `-c`) | the battle lane's inbox (2026-12-01; "Batch 2i" below, three maps): the controller against the owner (CO-1, CO-2: BAT-Q67, BAT-Q68), Blind and Berserk on the active or a berserk stack (TU-2, TU-4, BE-1: BAT-Q71, BAT-Q73, BAT-Q75), Defend by a war machine and a reborn Phoenix (WM-1, TU-1: BAT-Q69, BAT-Q70), the breath by the facing (TU-3, BAT-Q72), BAT-Q28 rows 1, 3, 5, 6, 11, 12 and 13's knights (CH-1, DB-1, QS-1, RT-1, OV-1, OV-2, DA-1, KC-1), BAT-Q32's key path (FD-1 to FD-3), S-26 and S-27 (OB-1, WB-1), the Angelic Alliance on another hero (AA-0 to AA-2, BAT-Q66) | **written** (2026-12-01; not played: an agent's, under Wine in hot seat from specs it compiles, OV-2 first) |
| E10 GAM-1 (`E10-batch-GAM-1a` to `-1e`) | E10 increment 1's teams and the game's end (E10 T5, decisions 18, 28 to 30; survey `docs/rules/surveys/E10-teams.md` §10, §10.1; design `E10-design.md` §19), eight rows in five maps, the capture harness, two runs each: 1a seven days without a town to the defeat (GAM-1-1); 1b a town lost and taken back (GAM-1-2), the computer's defeat and its objects freed (GAM-1-3); 1c the allies' meeting, town, popup, fog and Town Portal (GAM-1-4), a conquest by the team (GAM-1-5); 1d a human defeated in its own turn (GAM-1-7) and no human left (GAM-1-6); 1e the siege of an ally's visitor (GAM-1-8). All as read but GAM-1-7 (the original keeps the defeated human's map until its End Turn: ADV-QUIRK-62, a clients' rule) |
| E10 GAM-2 (`E10-batch-GAM-2a` to `-2l`) | E10 increment 2's victory and loss conditions and the score (E10 T11, decisions 36, 51; survey `docs/rules/surveys/E10-conditions.md` §8, §8.1; design `E10-design.md` §37), eleven rows in twelve maps, `[map.victory]` and `[map.loss]`, the capture harness, two runs each: 2a the creatures goal and a garrison hero (GAM-2-1); 2b the mines goal and a Lighthouse (GAM-2-2); 2c the monster goal by a join for gold and a flight (GAM-2-6); 2d the transport goal's moment (GAM-2-7); 2e the resources goal by a trade (GAM-2-11); 2f, 2g goal 5's start drop by the teams (GAM-2-3); 2h goal 5's hero beaten by a computer, then the conquest (GAM-2-4); 2i the hero loss with two human teams and one human (GAM-2-5); 2j, 2k the capture goal without the standard (GAM-2-8); 2l the score's Grail bonus and Hard factor (GAM-2-10, the original's half; GAM-2-9). All as read but GAM-2-1 (A-60 refuted: a garrison hero leaves its player's hero list, its army counted once; `ADV-QUIRK-64` withdrawn) |
| E10 GAM-3 (`E10-batch-GAM-3a` to `-3e`) | E10 increment 3's starting bonus, handicap and the computer's difficulty factors (E10 T16, decisions 60, 62; survey `docs/rules/surveys/E10-bonus.md` §6, §6.1; design `E10-design.md` §52), seven rows in five parts, `[[map.start]]` and two shipped maps, the capture harness, two runs each: 3a Random without a hero, 24 new games on Rebellion (GAM-3-1); 3b Artifact on the first hero in object order (GAM-3-2); 3c Artifact kept from Arrogance onto Rebellion, no hero (GAM-3-3); 3d a hot seat's Mild and Severe at the start and on day 2 (GAM-3-4, -5); 3e a computer's wood and ore raise on Impossible over a week, its gold factor on Easy, Expert and Impossible (GAM-3-6, -7). All as read (D-91 to D-94, A-65, A-66) |

**How the user plays** (2026-10-03): the Complete edition's `Heroes3.exe` started through a HotA
installation's HD Mod launcher (HD Mod 5.6 R9). The HD Mod's always-on changes are crash fixes; its
gameplay fixes come only with the optional HD+ setting (Clone, Quick Combat, neutrals with the
Angelic Alliance, a hero without an army, AI turns, merchants;
https://www.sites.google.com/site/heroes3hd/eng/original-game-bug-fixing). Batch 1a was played with
HD+ on (no fix touches it); from batch 1b on the user plays with plain HD. Observation sources name
the setup. **The game cannot be saved during a battle** (batch 2e): an encounter that needs many
tries replays the battle from a save made before it, so plan few, long rounds instead of reloads.
A stack either moves or Defends in a turn, never both (batch 2f): a procedure that walks a stack
up says so and lets it end its turn there.

Not staged: Q22 (jousting: path length or distance). Showing it needs a controlled detour and,
because Champion damage is random, many repetitions; reading the game's code is the cheaper last
resort (Q29) when T-tasks need it. Q26 and First Aid with the skill are settled by the code
reading in `docs/formats/installation.md` §7.5.

**Candidates for the next batch** (E04a T12c review, 2026-10-05): rules implemented after VCMI or
by generalisation and not observed in SoD. (1) Spirit of Oppression against a creature's minimum
morale (Minotaurs; VCMI lets the cap win, BAT-HER-003; the original's text only says it negates
all morale bonuses). (2) Luck and the Artillery double damage on one shot: added or multiplied
(VCMI adds, BAT-WAR-006). (3) The surrender price with an Ammo Cart and a First Aid Tent (only the
Ballista was observed, BAT-FLE-002). (4) The Bow of the Sharpshooter: may a shooter next to an
enemy still attack in melee (BAT-HER-006 lets it only shoot). (5) The order in which the tactics
phase hands over the stacks and what "next creature" does (OPEN-QUESTIONS Q40, with the
experiment; the user: the order is a regular round's, but "next creature" acts more like Wait).
Batch 2a staged (5) with the magic candidates (answered: Q40); (1)–(4) wait for a later batch,
as do Q-0005's single-precision resistance (a one-point difference in a chance), Q43 (the sprite
offset in Chain Lightning's jumps), a skill specialist's growth at a high level (Q45) and the
spell costs with Mages and a dead Pegasus (R6, T7); from T4a, a Magic Mirror sending a spell to the
caster's own war machine (VCMI never does) and Sorrow surviving a Basic Anti-Magic. Batch 2c staged
Q55 with T5a's and T4c's candidates (the user, Q56); the others above still wait. From T5c1
(Quicksand, read in the code, `docs/formats/installation.md` §7.16): the pits by mastery (4, 4, 6,
8) and none on a corpse's hex; the natives' sight fixed at the battle's start (BAT-QUIRK-1: a side
whose natives died still sees Quicksand cast later); a two-hex walker stopped by its rear hex; whether
the interface offers an attack from a seen pit and what happens (BAT-QUIRK-2); Fire Wall's cursor
refused on the other side's hidden pit (Q-0002); a hypnotized walker stopped by its owner's pit
without revealing it. From T5c2 (Land Mine, `installation.md` §7.17): the spell book refusing Land
Mine against an army whose only natives are immune to it (Green Dragons on grass: the code
refuses, the wiki says it is cast); a stack teleported onto an unseen enemy mine that then
defends (the mine goes off); a walker that survives a mine walking on and still attacking; a
hypnotized stack crossing its owner's mine unharmed and the caster's mine harmed; a fire-immune
stack crossing a mine that stays. From T5b (Remove Obstacle, `installation.md` §7.15): Remove
Obstacle at Basic refused on a Fire Wall and at Advanced on a Force Field; a usual obstacle's anchor
hex that a second usual obstacle covers (Remove Obstacle there takes the covering one, after which
the hex leads to no obstacle: 0x466B30 clears it); the original's random obstacles placed on
another obstacle's free anchor hex (the generator's anchor test was not read). Batch 2d staged T6a's and T6b's
candidates (the user, T6 checkpoint 2026-10-08: BAT-QUIRK-7, BAT-Q7 and the clone's shots before
they are decided) but two: a clone killed by 0 damage (the original kills a clone whatever the
damage, VCMI 1.7.5 not by 0; no hero spell deals 0 in SoD) and the game setting that keeps the
elementals' native terrain (0x43D730, not read; batch 2d showed them native in the user's setup). New from batch 2d: a reused record's losses (SU a's casualties list 2 Air Elementals of at least 4 killed) and so the Necromancy from elementals killed before their record was reused. From T7a1 (the strike's spells,
`installation.md` §7.20; the wiki was not consulted): Black Knights cursing with 25 %; a Dragon
Fly's Weakness at Advanced (−6 attack) and not renewed on a weakened stack; a Thunderbird's bolt
refused by Green Dragons (Lightning Bolt's level) and halved by Protection from Air; a retaliating
Unicorn's Blind stopping a Wolf Rider's second strike; a hypnotized Unicorn blinding its owner's
stack. From T7a2 (the statuses): a petrified stack struck for half that then retaliates (the
strike ends the petrification first); Poison's lost hit points staying after it ends and coming
back with a Cure; 9-hit-point creatures poisoned once and aged keeping 4 (Q-0005; exact 5);
Age leaving a wounded top creature at 1 hit point. From T7a3 (Bind, Acid Breath): a bound stack
freed by its Dendroid's walk or death and by Teleport on either; still bound while a second
Dendroid binds it;
Dendroids binding a Ballista (no test); Dispel ending Bind, Cure not; a raised stack that the
same Dendroid killed and strikes again (BAT-Q8); Acid Breath stopping at defense 0 and not
undone by Dispel; the Rust Dragon's extra damage (half a roll of 50 per dragon: 25 each). Batch 2e staged BAT-Q21's and BAT-Q22's points (T8b, T8b3); T8b's other candidates wait: a Unicorn's Blind against a Pendant of Second Sight, a hypnotized stack protected by its controller's Pendant, a hero's own Bless at its Dragon Father stacks.

**From the battle queue's inbox** (moved there at E04b T11a, the closure's triage; none staged
yet). From T4b: a blind stack acting in the same round after a shot ends its blindness; one
forgetful archer dealing full damage. From T7b2a: a Faerie Dragon's Chain Lightning or Fireball
aimed at an own stack (the cursor allows it, a hero's Chain Lightning does not); its Magic Arrow
sent by an enemy Magic Mirror to an own Black Dragon (BAT-QUIRK-9's faithful variant); a Frost
Ring that must be centred on a stack it then spares. From T7b2b: a Genie that only ever casts
Slayer while a dead king-1 enemy lies on the field (BAT-QUIRK-10). From T6c and T7b3: an
Archangel resurrecting a wounded Archangel stack of its own side (the cursor allows another, not
itself); Demons raised from Demons into the same slot, and their place in the turn order on a
speed tie; a Pit Lord's raise with a hypnotized Pit Lord. From T7b4: Enchanters whose side's
first stack is dead (BAT-QUIRK-13: no spell on their own side any more) or a shooter (never
Bloodlust); the round of the first cast in the first battle after launching the game against a
later one (BAT-QUIRK-14); a hypnotized Enchanter casting for its controller. From T7c1: a Wraith
that waits (no drain at its turn in the wait phase) and one with good morale (two drains in a
round; VCMI drains once per round); a hero's Familiars channelling above its maximum mana;
Familiars of the caster's side hypnotized by the enemy (they channel to the enemy hero). From
T7c2a: a hero's Magic Arrow at Faerie Dragons sent back about one cast in five; a hypnotized
Faerie Dragon (Hypnotize takes it, as the code reads); Efreet Sultans reflecting 20 % of a
strike's first stage, raised by their hero's Sorcery; Psychic Elementals against Skeletons
(half) and against Pikemen (full); Magic Elementals against Black Dragons (half) and against Red
Dragons (full). From T7c2b and T7c3: a Phoenix killed by a retaliation getting its good-morale
turn; Phoenixes killed by their own hero's Armageddon; a stack frozen by Fear on its good-morale
turn; Fear at the battle's first activation (never, without Tactics); a hypnotized Azure Dragon
frightening its controller's stacks (BAT-QUIRK-18). From T8c and T8d (left out of batch 2f): a
first stack frozen by bad morale delaying the opening spells; Eagle Eye's float truncation (a
Basic Eagle Eye specialist at level 2 has 43 %, not 44 %: statistical, many casts; only if a
cheap setup exists). From batch 2f's design: the engine never offers a hero's negative spell at
its own hypnotized stack (the spell's side is tested by the stack's owner), while the defences go
by its controller (BAT-MAG-063); the original's cursor there is not read. From E04b T11a: a stack
whose blindness ends in the wait phase is not checked for bad morale (BAT-MOR-004, the code).

**From the E04b review** (T11b, 2026-10-12; batch 2g played rows 4, 7 to 10 and BAT-Q62; batch 2i, below, stages rows 1, 3, 5, 6, 11, 12, 13's knights, BAT-Q32's key path, S-26 and S-27).
The review's code readings that stand against VCMI or the wiki, or alone (OPEN-QUESTIONS BAT-Q28, BAT-Q32 and BAT-Q33; BAT-Q29 to BAT-Q31 are answered and the engine follows the readings there, so their rows are confirmations only; the quirk candidates S-23 to S-27 of `docs/rules/surveys/E04b-magic.md` §16), grouped by
set-up ("row" is a row of BAT-Q28). *One Faerie Dragon session* (dragons led by a hero; the F key
casts the drawn spell, the cursor is the control; it joins T7b2a's candidates above): F at a stack
under Expert Magic Mirror, ten casts: none is sent away (the reading, VCMI, the wiki and the engine since BAT-Q29's answer); with Fireball or Frost Ring drawn, F and a click on an empty hex
between two stacks: cast (the reading) or refused, and the two corners, F after the side's hero has
cast this round and F for dragons without a hero (the reading: it reads a hero that is not there,
so a battle that may crash; BAT-Q32); one dragon's Fireball under the Orb of Tempestuous Fire: 120
(the reading and the engine since 2026-10-13) or 80 (VCMI), its Magic Arrow 70 either way (BAT-Q28
row 2); batch 2e's OI set-up again with F pressed on the dragons' turn: cast (the reading and the
engine since 2026-10-13) or refused (the batch tried only the cursor; BAT-Q32, BAT-Q21 point 1). *One row each:* Chain Lightning's tie: an enemy stack A as the first target, one
stack of each side of one creature type (Q43's offset cancels) two hexes from A in A's row: the
attacker's stack is struck second (the reading) or the defender's (row 1); defense 12, Defend,
Expert Stone Skin, right-click: 20 (the reading) or 21, and a defending stack of defense 0 struck
by Rust Dragons: Acid Breath lands (the reading) or not (row 3); an Archangel with 5 hit points
left attacks 20 Efreet Sultans and dies of the reflection, then a second stack attacks the Sultans
in that round: not struck back (the reading) or struck back (row 4, S-23); Cavaliers with their
front hex on a seen Quicksand pit ordered three hexes along the row: one hex (the reading) or three
(row 5); a stack acts in round 1 and is killed, is raised in round 2 on another stack's turn: no
turn in round 2 (the reading) or one, with a control killed before it acted (row 6); the surrender
dialog with 5 of 10 Swordsmen (750) and after a Basic Resurrection to 8: still 750 (the reading) or
1 200 (row 7); stacks of speed 3 and 4 wait, and in the slower one's turn of the wait phase its
hero summons Air Elementals (speed 7): the stack of speed 4 acts next (the reading) or the
elementals, and is Wait offered to them (the reading: no); with it, a stack frozen by bad morale
followed by a speed tie across the sides: the frozen stack's side goes first (the reading) or the
other (rows 8, 9); Wolf Riders die, a Swordsman dies later on their rear hex, Resurrection aimed at
the Wolf Riders' front hex: the Swordsman comes back (the reading) or the Wolf Riders (row 10,
S-24); Basic Dispel's cursor on an own stack whose only effect is Acid Breath: refused (the
reading) or offered (row 12); Frenzy on a stack that defends twice and then attacks: still frenzied
(VCMI) or not (the reading; BAT-MAG-019; only if the wiki is silent); Berserk on a stack whose own
side has a hidden pit on its short way: does it go round (the reading and the engine; BAT-Q31, answered: kept as the original). The earlier
candidate "whether the interface offers an attack from a seen pit" (BAT-QUIRK-2) is answered by the
review's reading: it offers none, and the engine accepts none since BAT-Q30's answer; one look at the cursor confirms it. Two rows on battles
that may crash or hang, only for their ledger lines: a Fire Wall removed at once by Expert Dispel,
a Force Field cast onto its hexes, then the round in which the Fire Wall would have ended (S-26);
elementals summoned in the wait phase and blinded before their turn (S-27). *Statistics rows:*
neutral stacks at morale −3 over a few hundred activations: 18.75 % freeze (the reading) or 25 %
(BAT-Q33, S-25); the strike's spells where VCMI contradicts the reading (BAT-Q28 row 13; most are
candidates "From T7a1" to "From T7a3" above): by counting, the Black and Dread Knights' and the
Mummies' Curse (25 %; VCMI 20, 20 and 50 %) and the Rust Dragon's extra damage (20 %; VCMI 30 %);
by one observation each, new here: a stack blinded by Unicorns retaliating at half, Stone Gaze
resisted by Dwarves, Age on 25 hit points (13, the reading, or 12), Poison counted per round or per
own turn; Dwarves beside the first target of a four-target Chain Lightning, the other stacks far:
struck in about 99 % of the casts (a roll at every jump) or 80 % (VCMI: one roll per cast;
BAT-MAG-006). *The Orb of Vulnerability rows* (BAT-MAG-066; BAT-Q21 asked for experiments on this
Orb): batch 2e's UA again with a control, the same battle without the Orb to show that the set-up
produces resists, and at least 30 rolls beside the Unicorns with it (0.8^30 = 0.1 % under the
reading; row 11); the defender's hero wears the Orb and the attacker's Chain Lightning jumps near
the attacker's own Black Dragons: struck (the reading) or not (row 11); A wears the Orb, B the
Pendant of Negativity: A's Lightning Bolt cursor at B's stack (no target by the reading and the
wiki, a hit in VCMI), and Slow from the Orb's owner at stacks under Power of the Dragon Father
(BAT-MAG-063, 064).

**BAT-Q28's record** (moved from OPEN-QUESTIONS on 2026-10-19; the open rows stay there). Row 2, built after the wiki sided with the reading (the user, 2026-10-13: a stack's area spell or chain takes its controller's hero's bonuses, BAT-MAG-048); the review's row was:

| # | The reading (deciding address) | VCMI; the wiki | The engine then | The reading in play; the experiment |
|---|---|---|---|---|
| 2 (r1 F-12, r5a F-3) | A creature's area spell or Chain Lightning takes the damage bonuses of the acting side's hero (Sorcery, an Orb, a specialty); its bolts take none (0x5A4970, 0x5A6360) | no bonus for any creature's cast; not checked | none (BAT-MAG-048, 049) | 46 of 100 Faerie Dragon draws under such a hero; one dragon's Fireball under the Orb of Tempestuous Fire: 120 (reading) or 80 |

**On record, no decision now** (row 13: the engine follows the reading, VCMI differs: reading / VCMI; wiki checks and statistics rows can settle them). After a strike (BAT-MAG-040 to 047; r4b F-5): the Black Knights' Curse at 25 / 20 %, the Mummies' at 25 / 50 %; the Rust Dragon's extra damage at 20 / 30 %; a stack blinded by Unicorns retaliates at half / never; the Dragon Flies' Weakness −6 / −3; the Thunderbirds' bolt is Lightning Bolt / a level-0 spell; Stone Gaze can be resisted / cannot; Poison: a tenth per round, kept when it ends / per turn to −30 %, given back; Age halves 25 to 13 / 12; Bind ends when the binder moves or dies / at the bound stack's turn. Chain Lightning (006; r1 F-11): a candidate rolls resistance at every jump / once per cast. Frenzy (019; r2b F-4) lasts by the stack's turns / to its first strike. The Ogre Mage's Bloodlust (048; r5a F-5): 6 / 3 rounds; the aimed stack of a creature's cast never rolls resistance / rolls. The Master Genie (050): 6 / 5 rounds, with Frenzy / without. The Phoenix (059; r5b F-6): a failed rebirth uses it up / does not. Fear (060): Gargoyles can be frightened / cannot; no roll in the wait phase / one. Familiars the cast killed (055) channel nothing / channel. The Orb of Vulnerability (063, 064, 066; r6 F-3) leaves the Pendants', Armageddon's Blade's and the Dragon Father's immunities / lifts them (not "agreed by all", as BAT-Q21 has it). Hypnotize and Berserk (025, 026, BAT-RNG-001, BAT-ATK-003; the relations the review's fix took from the reading): a hypnotized shooter is blocked by its own side's stacks / by the controlling side's; a multi-headed strike hits a stack its own side hypnotized / spares it; hypnotized Unicorns protect the side that controls them / their own; two stacks are hostile whenever either is berserk / VCMI has that only for a berserk shooter's blocking.

**The wiki checks (2026-10-13;** quotes and pages: `docs/experiments/README.md`, "The wiki checks"**).** Row 2: **the wiki sides with the reading** (Sorcery: "Sorcery also boosts damage spells cast by creatures under the hero's control"; Faerie Dragon: Magic Arrow, Ice Bolt and Lightning Bolt "are not affected by damage increases from the hero's Sorcery secondary skill or elemental orbs equipped"), so the reading and the wiki stand against VCMI and the engine. Rows 4 and 10: **the Horn of the Abyss changelog fixed both as bugs** (1.7.1: "when attacking stack died from Fire Shield, retaliation strike into nowhere still happened"; 1.5.4: a two-hex corpse whose hind hex a one-hex corpse covers could not be targeted by Resurrection and Raise Dead "even when pointing at its front hex"), so the original has them: survey S-23 and S-24 have a second source. Row 11: (b) the Orb of Vulnerability page lists the Unicorns' aura among what the Orb negates, as the engine; (a) on casting the page fits the engine ("the opponent can cast spells … but only on the troops of the owner of the Orb"), the chain is not mentioned. Row 13: the wiki agrees with the engine (the reading) on the Mummies' 25 %, the Rust Dragon's 20 %, the Unicorns' Basic Blind (half), the Dragon Flies' Advanced Weakness (−6), Poison per round and kept, Age rounded up (13), Bind ended by the binder's move or death, Frenzy until the stack's turn in the next round, the Ogre Magi's and Master Genies' power 6 (6 rounds) with Frenzy in the Genies' list, no Gargoyles among the Fear-immune, the Orb leaving artifact immunities and a hypnotized shooter blocked by its previous owner's stacks; **it contradicts it twice:** the Black and Dread Knights' Curse at 20 % (as VCMI; the re-read of 0x440702 confirms one draw at 25 % for creatures 66, 67 and 141) and the Curse after a strike "Advanced" for the knights and the Mummies (the reading: every strike spell at mastery 0, power 3, 0x468990; Curse's value at Advanced is 1, so the cursed stack would deal its minimum − 1 instead of its minimum). Rows 1, 3, 5 to 9, 12 and the rest of row 13: the wiki is silent.

**From E04c** (moved there at E04c T10a, the closure's triage; none staged). From T5a (BAT-Q41,
survey S-29): a Stronghold with a Citadel on an AB-format map in the Complete game (a moat or
natural obstacles: the game's version; the writer writes SoD maps only). From T7e
(`installation.md` §7.33): a computer player's automatic Ballista on Easy (0x435CB0 divides
nothing there: the engine's default setup; hot seat makes both sides human), the / 10 of a
candidate that loses its turns, a hypnotized candidate. From T8 (§7.32): a hypnotized stack
between armies of different morale, its morale read before and after the next action (the
original's controller, the engine's owner). From T9 (survey D-22): a defending hero's Ballista at
a town without a fort (the code sets it up, VCMI does not). From T10a (survey D-23): a tie
between a First Aid Tent and an Ammo Cart in the computer's aim (the later record: the Ammo Cart
in the original's order). From T10b (the review, BAT-Q50): whether the original offers the
commanded Catapult a Wait (the engine refuses it, as Defend, which batch 3d B saw do nothing);
which side's stack acts after the Catapult at equal top speeds in rounds 1 and 2 (the engine, by
the pick 0x4650BB: the attacker's; `installation.md` §7.29); the defender's Fire Elemental summoned
with columns 12–15 of the inner yard filled, so that its place is the gate's hex (BAT-SIE-028,
review F-r6-3): whether the gate opens (+0x53A4 1 after the cast: the code reading, the engine) or
stays closed (3: VCMI).

**The wiki checks** (the review's 49 wanted checks, done 2026-10-13 with the user's approval:
raw pages of heroes.thelazy.net through WebFetch, verbatim quotes; SoD arguments of `swh`). Each
outcome names the rule or question; pages without a link are `https://heroes.thelazy.net/index.php/<Page>`.
- *The wiki agrees with the engine* (a wiki source for the rule; no change): Dispel (Basic own,
  Advanced any, Expert all units; "Spells/Abilities unaffected by Dispel: Disrupting Ray, Acid
  Breath"; Hypnotize lists Dispel among the spells that end it: BAT-MAG-016, 026); Disrupting Ray
  ("the target was killed and resurrected the disrupting ray effect still remains", BAT-MAG-010);
  Slayer unskilled ("only ... when fighting Dragons, Hydras and Behemoths", BAT-MAG-014); Frenzy
  ("Until target troop's action turn in the next round", BAT-MAG-019; VCMI: to its first strike);
  Anti-Magic ("removes negative spell effects (e.g. Curse) but not positive", BAT-MAG-021; its own
  side blocked only in user commentary); Adela ("3% for every N hero levels, where N is the level of
  the target creature": the levels divided first, BAT-MAG-020); Hypnotize ("a ranged hypnotised
  unit can be blocked by its previous owner's troops", "retaliates as normal", BAT-MAG-026);
  Sacrifice (Efreet, Efreet Sultans and Phoenixes among the creatures "immune to Sacrifice (or
  resurrection via Sacrifice)"; Gold Dragons sacrificed, not raised; the victim "non-summoned,
  non-hypnotized and non-cloned", BAT-MAG-036); the strike's spells: Mummies 25 %, Rust Dragon 20 %,
  the Unicorns' Basic Blind (retaliation at 50 %), the Dragon Flies' Advanced Weakness, Paralyze's
  retaliation at "a quarter", a petrified stack halved "both melee and ranged" and striking back at
  full strength, Poison 10 % "for every combat round", at most 50 %, "the maximum health remains
  decreased", ended by Cure only, Age "down to 50% (rounded up)", Bind until the Dendroids "move or
  perish" or Dispel or Teleport, the Thunderbird's bolt raised by neither Sorcery nor the Orb
  (BAT-MAG-040 to 047; BAT-Q28 row 13); BAT-ATK-004's two quotations (both verbatim); the Ogre Magi's
  and Master Genies' power 6 at Advanced, Frenzy in the Genies' list, no Slayer without level 7
  troops (BAT-MAG-048, 050); the Enchanters' eight spells at Expert every three rounds for three
  rounds (BAT-MAG-053; the page's Stone Skin "11.9%" is a slip: its column then sums to 94.2 %, the
  engine's weight 15 gives 17.9 %), and "the spell relevance is calculated based on stats of the
  first stack only (fixed in HotA)" (BAT-QUIRK-13); Fear's immune list without Gargoyles, 10 %, "only
  at the beginning of enemy stack's turn" (BAT-MAG-060); the Phoenixes' rebirth "divided by 5" plus
  20 % for each remaining one, once per combat (BAT-MAG-059); the elementals' half damage ("not
  halved against targets affected by Anti-Magic", BAT-DMG-010's first wiki source); Familiars'
  20 % "rounded down", once whatever the stacks; Mages and Pegasi counting "if ... present at the
  beginning of the combat" (BAT-MAG-055, BAT-QUIRK-15); the Orb of Vulnerability ("Does not affect
  ... the immunities given by artifacts"; it negates the Unicorns' aura: BAT-MAG-063, 064, 066;
  row 11); the Paralyze and Petrifying attack pages ("negated by the Recanter's Cloak and Cursed
  Ground, but not by the Orb of Inhibition", BAT-MAG-062); the Badge of Courage ("Immunity to mind
  spells (removed in Horn of the Abyss)", BAT-MAG-065); Fire Shield ("only the stronger Fire Shield
  takes effect", BAT-MAG-058); the Ammo Cart ("until the Ammo Cart is destroyed, after which their
  shots will deplete as normal", BAT-WAR-004, against the review's r3 reading); the HotA changelog's
  1.7.1 "if you summon 20 stacks and then destroy some of them, you still can't summon new stacks"
  (dead ones counted, BAT-MAG-037) and 1.7.0 "AI-controlled heroes' spells were not reflected by
  the Magic Mirror" (BAT-MAG-022's note).
- *The wiki sides with the reading against the engine* (decisions for the user, OPEN-QUESTIONS):
  the Faerie Dragons' area spells and Chain Lightning take the hero's Sorcery and orbs, their bolts
  do not (Sorcery, Faerie Dragon; BAT-Q28 row 2); the Orb of Inhibition and the anti-magic garrison
  do not stop them ("must press F or G", BAT-Q32); the retaliation at a striker the Fire Shield
  killed and the raise of the corpse on a two-hex corpse's rear hex, fixed as bugs in HotA 1.7.1 and
  1.5.4 (rows 4 and 10, S-23 and S-24); the natives' sight as the original times it (Land Mine
  "started the battle with"; Quicksand "has a creature fighting on native terrain": BAT-Q34).
- *The wiki contradicts the engine and the reading:* the Black and Dread Knights' Curse at 20 %
  (as VCMI; the code draws 25 % for knights and Mummies alike, re-read at 0x440702); the strike's
  Curse "Advanced" (the code: mastery 0, power 3; a cursed stack's minimum − 1 or its minimum).
- *Silent* (the experiments stay): Chain Lightning's ties beyond "randomly chosen" and its roll per
  jump (row 1); a worked Sorcery number (BAT-MAG-004); the Unicorns' aura for a hypnotized stack
  (BAT-MAG-008); a mass or battle-wide spell that affects nobody (BAT-MAG-003; HotA 1.8.0 made
  Berserk refuse an area without a creature); the Faerie Dragons' area spells at an empty hex in
  SoD (the page has it under HotA, BAT-Q32); Magic Mirror and war machines (BAT-MAG-022); a morale
  or luck base beyond ±3 under the four spells (BAT-MAG-011); computer and neutral sides' morale
  (BAT-Q33); Acid Breath after death and a raise (BAT-MAG-046); the Defend bonus under later
  spells (row 3); the Behemoths' rounding (BAT-DMG-006); a retaliation ending Frenzy; the Fire
  Shield page itself (row 4); who may attack an own berserk stack (BAT-MAG-025); a two-hex stack
  in a pit and an attack from a pit (row 5); a Harpy returning onto a Fire Wall (BAT-ATK-004); a
  timed obstacle removed early (S-26); a raised stack's turn (row 6); the surrender price of raised
  creatures (row 7: "half the recruitment cost of the remaining creatures"); expired clones and the
  20 stacks (BAT-MAG-037); the Thunderbird's bolt against immunities; Stone Gaze against
  resistance; a failed rebirth (BAT-MAG-059); the wait phase's order and a frozen stack in the
  speed tie (rows 8, 9: "The units naturally cannot wait again" is about the second phase); mana
  above the maximum (BAT-MAG-055); the Dragon Father against creature abilities (BAT-MAG-064);
  Eagle Eye's 43 % and 64 % (classic 30, 40, 50 %; BAT-MAG-069); the Enchanters' first round; the
  First Aid Tent's patient ("the top creature of an allied stack", chosen by the computer).

**From BAT-Q36** (2026-10-13; `installation.md` §7.25): a two-hex shooter's shot at a target behind
it, 10 hexes from its rear hex and 11 from its front hex: full damage (the reading, the engine since
BAT-Q36) or half (VCMI); e.g. the attacker's Medusas on (12, 5) shooting a stack on (2, 5), a
control on (1, 5). **From the wiki checks:** Swordsmen (damage 6 to 9) cursed by Black Knights strike for 6
per creature before the attack and defense factor (the reading: Curse at mastery 0) or 5 (the
wiki's Advanced Curse, value 1, BAT-MAG-011); the statistics row on the knights' 25 % above carries
the wiki's 20 % too.

**From BAT-Q62** (E23 T7, 2026-10-23): played as batch 2g BR and BC (2026-10-24): BAT-QUIRK-28.
**Trap (a two-hex attacker's place):** the original takes the clicked neighbour of the target as a
two-hex attacker's rear hex when its head then has room, else as its head; a control planned
"from (14, 5)" went to the tail there, so batch 2g's attacks from the left instead.

**From the battle queue's inbox, 2026-11-30** (moved at the battle lane's triage before it
paused, the user; every point read in `installation.md` §7.63 to §7.67, 2026-11-30, which keep
what each found; the block's earlier text: git). Settled: the conflicts of sources are OPEN-QUESTIONS BAT-Q67
to BAT-Q76, their rows and what batch 2g left are batch 2i (below), and the differences the code
settles were built in the fix pass, 2026-12-01 (A-1, B-1, B-2, D-1, D-2, D-5 to D-8, E-1, E-2;
D-3 and D-4 not built: the battle's random stream is not the original's, §7.66). The computer's
action 0x477EE0 for an automatic stack is read in §7.68 (BAT-Q65, BAT-Q77); for a berserk stack
whose walk finds no path it stays unread (BAT-Q75 (b)). Still open from it: Q43 (the sprite
offset in Chain Lightning's jumps, OPEN-QUESTIONS).

The smoke map is generated by `cargo run -p h3-map --example smoke_map --
original-data/extracted/H3bitmap/Objects.txt experiments/out/E04a-smoke.h3m`.

## Batch 2i (the battle inbox, 2026-12-01)

The battle lane's inbox, read in `installation.md` §7.63 to §7.67 (2026-11-30), and what batch 2g
left: 24 rows, grouped into three sessions (one map each) by what they need. An agent plays them under
Wine in hot seat, both sides commanded, as 2g and 2h ("Both sides commanded" above), not the user
(the user, 2026-12-22); **OV-2 first**: BAT-Q27 rests on it. Named 2i because `E04b-batch-2h` is batch 2g's second map. No spec is
written yet: an agent with cargo may turn each map into `experiments/specs/E04b-batch-2i-a.toml`
to `-c.toml` (the format above) instead of the editor steps. "The reading" is the code reading the
row names, "the engine" `h3-battle`'s faithful profile at `master` of 2026-12-01.

**Every map.** SoD format, 36 × 36, sand (native to no town: no native bonus, BAT-TER-001). Each row
is a pair: a Red hero one tile west of its Blue hero, pairs at least two tiles apart (a player has
at most eight heroes). Heroes at level 1 with attack and defense 0 unless given, the power named,
knowledge 10 for a caster (full mana), only the secondary skills, spells (in a Spell Book),
artifacts and war machines listed, and the army in the order listed (k stacks start on these rows
of column 1, Red, or 15, Blue: 1 [5], 2 [2, 8], 3 [2, 5, 8]; a two-hex stack's hex is its rear
one, BAT-SET-001). Play in hot seat, Red and Blue human, both starting bonuses set to gold (a
random one may add an artifact); a Red hero steps east into its Blue hero, so Red attacks and you
command both sides. **Save on the adventure map before each battle**: the game cannot save inside
one, and a try replays the battle from that save. A stack the procedure does not name Defends,
also on a good-morale turn. Hexes are (column, row): columns 0 to 16 from the left, rows 0 to 10
from the top; in an odd row the upper neighbours of (c, r) are (c − 1, r − 1) and (c, r − 1), in
an even row (c, r − 1) and (c + 1, r − 1), below likewise; distances as `Field::distance`
(BAT-GEO-001). An obstacle on a named hex or across a named path: move the pair to another tile
(the obstacles come from it). **Record** in `experiments/results/E04b-batch-2i.md`: one heading per
row with what its "read" names and anything odd, and the set-up (the user's game: SoD Complete 4.0
through the HD Mod launcher, plain HD).

### Session 1 (map `2i-a`): Hypnotize, Blind and Berserk (seven pairs)

- **CO-1** (BAT-Q67: the bows of a hypnotized shooter; two pairs). Red: power 10, Expert Air
  Magic, Hypnotize; 20 Archers. Blue: 20 Harpy Hags F, 20 Archers, 20 Harpy Hags G. Pair 1: Red's
  hero wears the Golden Bow; pair 2: Blue's does, Red's not. *Play:* round 1, F flies left (two
  rounds to (4, 2), 12 hexes from Blue's Archers on (15, 5)); at Red's Archers' turn Red's hero
  hypnotizes Blue's Archers. Round 2: F lands on (4, 2); Red's Archers shoot G on (15, 8), 16 hexes
  away (the control); Blue's Archers, commanded by Red, shoot F. *Read:* both shots' damage (the
  log; 6 against 6, factor 1). *Means:* pair 1: control full (40 to 60); the hypnotized shot full:
  the controller's bow (the reading, BAT-Q67 (b)), half (20 to 30): the owner's (the engine and
  VCMI, (a)). Pair 2 the mirror image (control half; half: the reading; full: the engine). One
  read (+0x288) decides the walls' and the adjacent shot's sites too.
- **CO-2** (BAT-Q68: who commands the rest of a turn whose Hypnotize ends in it; two pairs). Red:
  power 10, Hypnotize, Dispel; pair 1 Advanced Water Magic, pair 2 Expert; 10 Pikemen. Blue: Magic
  Arrow; 10 Pikemen N, 5 Swordsmen S, 10 Peasants. *Play:* round 1, N walks to (15, 4), S's upper
  right neighbour; at Red's Pikemen's turn Red's hero hypnotizes S. Round 2, S's turn (Red
  commands): Red's hero casts Dispel at S (pair 2: Expert, every stack). *Read*, before S acts: the
  cursor over N (an attack?); the spell book button (whose book, and may Blue cast: Blue has not
  this round); the retreat and surrender buttons (whose dialog; cancel it). Then S Defends.
  *Means:* an attack on N, Red's book, no Blue cast: the controller keeps the turn (the reading,
  (b)); Blue's book with Magic Arrow castable, no attack on N: the owner commands at once (the
  engine and VCMI, (a)).
- **TU-2** (BAT-Q71: a Blind on the active stack in its own turn; one pair). Red: power 10, Expert
  Air Magic, Hypnotize, Blind; 10 Pikemen alone (no war machine). Blue: Expert Air Magic, Magic
  Mirror; 5 Swordsmen alone. *Play (a):* round 1, at the Pikemen's turn Red's hero hypnotizes the
  Swordsmen; round 2, the Swordsmen's turn (Red commands): Red's hero casts Blind at them. *(b),
  from the save:* round 1, at the Swordsmen's turn Blue's hero casts Magic Mirror on them; at the
  Pikemen's turn Red's hero casts Blind at the Swordsmen; a try counts when the mirror sends it to
  the Pikemen (else reload). *Read:* whether the blinded active stack can still be ordered to move
  or attack, or the next stack's turn begins. *Means:* it acts: the reading and the engine ((a));
  its turn ends: VCMI ((b)). If the cursor refuses Red's Blind at the stack it controls in (a), (b)
  alone decides (that cursor is not read: BAT-MAG-063's note).
- **TU-4** (BAT-Q73: a berserk shooter's nearest stacks; one pair, two placements). Red: 5 Archers
  alone, on (1, 5). Blue: Berserk; 2 Green Dragons, 20 Harpy Hags. *Play:* round 1, the Dragons
  fly onto (6, 5) and (7, 5) (the front hex five hexes from the Archers, the rear hex, their
  position, six); the Harpy Hags fly towards (5, 3) (five from the Archers). Round 2: the Harpy
  Hags land on (5, 3); at their turn Blue's hero casts Berserk at the Archers. Then every Blue
  stack Defends and each Archers' turn is a try (cast Berserk again if it ends): ten rounds.
  Placement 2, from the save: the Harpy Hags on (6, 3), six away. *Read:* each shot's target.
  *Means:* placement 1 only the Harpy Hags ten times: the positions (the reading, (b)); both
  stacks: the front hexes (the engine and VCMI, (a); ten of one under an even draw: 1 in 1 024).
  Placement 2 both: the reading; only the Dragons: the engine.
- **BE-1** (BAT-Q75: a berserk flyer's walk that finds no path; one pair). Red: Advanced Fire
  Magic, Berserk; Griffins alone, on (1, 5) and (2, 5). Blue: Force Field; 10 Sprites T (speed 9,
  before the Griffins). *Play:* round 1, T's turn: Blue's hero casts Force Field at (11, 5) (it
  covers (11, 5) and (11, 4)); T flies to (12, 5). The Griffins' turn: Red's hero casts Berserk at
  a free hex beside them (Advanced: its area takes them, BAT-MAG-025); note whether Red can still
  command them in this turn (a Blind's case, BAT-Q71) or they act at once; if commanded, Defend.
  Round 2, the Griffins' turn (T beyond their speed; their search ends on (11, 5), which they cannot
  take). *Read:* whether the game waits for Red's command on the berserk Griffins and takes it,
  they do nothing, or they fly towards T; then, from the save, the same with Auto Combat pressed at
  that point (the options' Auto Combat Creatures on): what they do. *Means:* Red's command taken:
  the reading (handed to its side's control; BAT-Q75 (c), an exploit, or (b)); nothing: the engine
  ((a)); towards T: VCMI. The Auto Combat answer is what 0x477EE0 does with a berserk stack ((b)).

### Session 2 (map `2i-b`): Defend, turns and strikes (eight pairs)

- **DB-1, DA-1, WM-1** (BAT-Q28 rows 3 and 12, BAT-Q69; one pair). Red: power 1, Expert Earth
  Magic, Basic Water Magic, Basic Artillery, Basic First Aid, Stone Skin, Dispel; Ballista, First
  Aid Tent; 5 Crusaders (defense 12), 10 Pikemen, 100 Peasants. Blue: 1 Rust Dragon. *Play:*
  round 1, the Rust Dragon strikes the Peasants (Acid Breath: defense 1 to 0, right-click); the
  Crusaders Defend (right-click: 14); at the Pikemen's turn Red's hero casts Stone Skin (Expert,
  +6) at the Crusaders; the Peasants Defend (1); at the Ballista's and the Tent's turns press
  Defend. Round 2: the Rust Dragon strikes the defending Peasants; at the Crusaders' turn choose
  Dispel and hold it over the Peasants, then the Crusaders, and cast nothing. *Read:* the defense
  the stats dialog shows for the Crusaders after the Stone Skin, the Ballista and the Tent after
  their Defend (and whether the log says they defend), the Peasants after the second strike and at
  their next turn; the Dispel cursor on each. *Means:* DB-1: 20, and the Peasants 0: the bonus
  sits inside the defense (the reading); 21 and 1: recomputed at each strike (the engine). WM-1:
  Ballista 10, Tent 0, no log line: no bonus (the reading, BAT-Q69 (b)); 12 and 1 with the line:
  VCMI and the engine ((a)); the Crusaders' 14 is the control. DA-1: refused on the Peasants (only
  Acid Breath), offered on the Crusaders: the reading; offered on both: the engine.
- **TU-1** (BAT-Q70: a reborn active Phoenix's Defend; one pair). Red: power 40, Death Ripple; 5
  Phoenixes. Blue: power 10, Implosion; 50 Pikemen. *Play:* round 1, the Phoenixes Defend
  (right-click: 18 to 21, the control); at the Pikemen's turn Blue's hero casts Implosion at them
  (about 850: one wounded Phoenix left; else reload). Round 2, the Phoenix's turn: Red's hero
  casts Death Ripple (about 210): it dies and one comes back (the log), still the active stack;
  press Defend. *Read:* its defense and whether the log says it defends. *Means:* 18, no line: no
  bonus for a stack marked acted (the reading, (b)); 21 with the line: the engine and VCMI ((a)).
  Decided with WM-1 (one routine).
- **TU-3** (BAT-Q72: the breath by the striker's facing; one pair). Red: 2 Green Dragons. Blue:
  three stacks of 10 Harpy Hags, T, U, V. *Play:* round 1, the Dragons fly into the right half, off
  the Harpies' way (e.g. (12, 9) and (13, 9)); the Harpy Hags fly towards T (6, 5), U (5, 4),
  V (6, 4). Round 2: the Harpies land; everyone Defends. Round 3: the Dragons fly leftwards and
  strike T from below, landing on (5, 6) and (6, 6) (T is above their middle; a landing elsewhere
  voids the try: the trap under "From BAT-Q62"). Control, from the save: the Dragons stay where
  they start in rounds 1 and 2 and in round 3 fly rightwards onto (5, 6) and (6, 6). *Read:* which
  of U and V the breath strikes. *Means:* V after the leftward flight and U in the control: the
  facing (the reading, (b)); U both times: by side (the engine and VCMI, (a)).
- **RT-1** (BAT-Q28 row 6: a raised stack's turn; one pair). Red: Resurrection; 1 Royal Griffin X,
  1 Pikeman Y, 10 Peasants Z. Blue: 20 Marksmen, 20 Marksmen. *Play:* round 1, X flies to the
  middle (it acts); the first Marksmen shoot X dead, the second Y (before its turn). Round 2: at Z's
  turn Red's hero casts Resurrection at X's corpse. *Read:* whether X gets a turn in round 2 or round
  3 begins (the Marksmen act). Control, from the save: raise Y instead (a turn in round 2 by every
  source). *Means:* no turn for X: a dead stack's round state frozen (the reading); a turn: reset
  (VCMI and the engine).
- **QS-1** (BAT-Q28 row 5: a two-hex walker on a pit; one pair). Red: Expert Earth Magic,
  Quicksand; 5 Cavaliers. Blue: 10 Peasants. *Play:* round 1, at the Cavaliers' turn Red's hero
  casts Quicksand (eight pits at random, shown to Red); pick a pit P with its left neighbour free
  and three free hexes right of it in its row, reachable without crossing another pit, and move
  the Cavaliers so that their front (right) hex stands on P (reload when none suits). Round 2:
  order them three hexes right. Control, from the save: three hexes left. *Read:* how far they walk
  each time. *Means:* one hex right and three left: stopped by the pit hex they keep covering (the
  reading); three both ways: the hexes a stack starts on never stop it (the engine and VCMI).
- **KC-1** (BAT-Q28 row 13: the knights' Curse; one pair). Red: no Luck; 2 Black Knights. Blue: 50
  Swordsmen. *Play:* the Knights walk to the Swordsmen (two rounds) and strike them once a round;
  the Swordsmen only Defend. *Read:* the strikes until the log names a Curse; the Swordsmen's count
  N after that strike and their retaliation's damage (the curse lands before it, `installation.md`
  §7.20). *Means:* N × 6 × 0.85 (about 255 at 50; Swordsmen 10 against 16): Curse at mastery 0,
  the minimum damage (the reading, the engine); N × 5 × 0.85: Advanced, the minimum − 1 (the wiki
  and VCMI, BAT-MAG-011). The 25 % against 20 % needs about 1 000 strikes by hand: the harness, below.
- **CH-1** (BAT-Q28 row 1: Chain Lightning's tie; one pair). Red: power 10, Chain Lightning; 20
  Swordsmen. Blue: 30 Harpy Hags A, 20 Swordsmen, 10 Peasants. *Play:* round 1, A flies to (8, 5);
  the two Swordsmen stacks walk to (6, 5) (Red's) and (10, 5) (Blue's), both two hexes from A (one
  creature type: Q43's offset cancels). Round 2: at Red's Swordsmen's turn Red's hero casts Chain
  Lightning at A. *Read:* each Swordsmen stack's losses (the second target takes half the first's
  damage, about 137, the third a quarter). *Means:* Red's struck second: the attacker's stacks
  searched first (the reading); Blue's: the engine (BAT-MAG-006).
- **OV-1** (BAT-Q28 row 11 (a): a chain under the other hero's Orb of Vulnerability; one pair).
  Red: power 10, Chain Lightning; 2 Black Dragons. Blue's hero wears the Orb of Vulnerability; 30
  Harpy Hags A alone. *Play:* round 1, the Dragons fly onto (6, 5) and (7, 5); A flies to (8, 5),
  beside them. Round 2: at the Dragons' turn Red's hero casts Chain Lightning at A. *Read:* whether
  the Black Dragons lose hit points. *Means:* struck: either hero's Orb counts in a chain (the
  reading); not: only the caster's Orb at its own stacks (the engine).

### Session 3 (map `2i-c`): the aura, the Faerie Dragons' key, two crash rows, the Alliance

Six Red heroes and two Red towns without a hero; Red's armies here are of one town or neutral, so
the Alliance changes no other row. Red's turn: OV-2, FD-1 and FD-2, OB-1, WB-1, AA-0, AA-1; end the
turn; Blue's turn: AA-2, then FD-3 (it may crash). **The control pass:** load the day's first save,
put Red's Orb of Vulnerability and H1's Angelic Alliance into their backpacks (the hero screen),
play OV-2 and AA-1, end the turn, play AA-2.

- **OV-2** (BAT-Q28 row 11 (b): the Unicorns' aura under the Orb, with its control). Batch 2e's UA
  (`experiments/specs/E04b-batch-2e.toml`): Red with Expert Earth Magic, Slow, the Orb of
  Vulnerability and 10 Pikemen; Blue with 2 Unicorns, 5 Centaurs, 5 Gnolls, 5 Pikemen, 20 Peasants
  and 5 Goblins, its hero with Expert Water Magic and Dispel. *Play:* round 1, Blue's five other
  stacks go next to the Unicorns (UA's procedure). Rounds 2 to 7: at Red's Pikemen's turn Red's
  hero casts Slow (every Blue stack); at Blue's Peasants' turn (after the Pikemen) Blue's hero
  casts Dispel (every stack clean). *Read:* per cast, the stacks that resist (the log; a
  right-click shows Slow). *Means:* with the Orb no resist in 30 rolls beside the Unicorns: the Orb
  lifts the aura (BAT-MAG-066, the user's call in BAT-Q27, the wiki); about six: the reading
  (0x5A8592; 0.8^30 = 0.1 % under the rule). The control pass must show about one in five
  resisting, else the set-up proves nothing.
- **FD-1, FD-2** (BAT-Q32 (1): the Faerie Dragon's F key; one pair). Red: Magic Arrow; wears the
  Orb of Tempestuous Fire; 1 Faerie Dragon. Blue: 20 Pikemen, 20 Pikemen. *Play:* round 1, the
  Dragon Waits (its spell is drawn again at each turn); the Pikemen walk to (14, 4) and (14, 6),
  leaving (14, 5) free between them. At each Dragon turn the log names the drawn spell; Wait or
  Defend until it is Fireball or Frost Ring. FD-1: press F and click (14, 5). FD-2, at a later such
  turn: Red's hero first casts Magic Arrow at a Pikemen stack, then press F. *Read:* FD-1 whether
  the spell is cast at the free hex and, for a Fireball, the damage per stack; FD-2 whether F does
  anything (the cursor on a stack still casts?). *Means:* FD-1 cast: the key aims area spells as a
  hero's (the reading; BAT-Q32's wider targets); refused: the engine's targets; 120 per stack: row
  2 as built, 80: VCMI. FD-2 nothing: the key path returns once the side's hero has cast (0x59EC76).
- **FD-3** (BAT-Q32 (1), the heroless corner; Blue's turn, last). Red's town T1 (no Fort, no hero)
  with 1 Faerie Dragon; a Blue hero with 10 Pikemen attacks it. At the Dragon's turn (Red commands)
  press F. *Read:* a crash, nothing, or a cast (at which strength). *Means:* the key path reads the
  side's hero without a test (0x59ECB4): a crash or nonsense is the reading's guess, a normal cast
  says it is safe; either way the engine needs a rule for a heroless side's key (BAT-Q32).
- **OB-1** (S-26: an obstacle removed twice; may crash). Red: power 5, Fire Wall, Force Field; 10
  Swordsmen. Blue: Expert Water Magic, Dispel; 10 Pikemen. *Play:* first the control: round 1,
  Red's hero casts Fire Wall at (13, 5) (it covers (13, 5) and (13, 4)): it is gone in round 3
  (batch 2c). Then, from the save: round 1, the Fire Wall; at the Pikemen's turn Blue's hero casts
  Dispel (Expert: the Fire Wall goes). Round 2: Red's hero casts Force Field at (13, 5) (the same
  two hexes). Round 3: order the Pikemen (on (15, 5)) onto (13, 5). *Read:* whether the Force Field
  still stands and blocks them, is gone, or the game crashes. *Means:* gone or a crash: the round
  start removes the dispelled Fire Wall again, S-26 confirmed (an exploit-fix: the engine stays,
  BAT-MAG-030); it stands to round 4: refuted.
- **WB-1** (S-27: a stack summoned in the wait phase and blinded before its turn; may hang). Red:
  power 5, Summon Water Elemental; 20 Peasants. Blue: Blind; 10 Pikemen. *Play:* round 1, both
  stacks Wait. The wait phase, slowest first: at the Peasants' turn Red's hero summons Water
  Elementals; at the Pikemen's turn Blue's hero casts Blind at them. *Read:* whether round 2 begins
  or the battle hangs at the elementals' pick (end the game then). *Means:* a hang: S-27 confirmed
  (an exploit-fix: the engine passes a blind stack, BAT-TRN-001); round 2: refuted.
- **AA-0, AA-1, AA-2** (BAT-Q66: the Angelic Alliance worn by another hero of the player). Red's H1
  wears the Angelic Alliance; H1 and H2 each have 10 Pikemen, 10 Centaurs and 10 Gremlins (Castle,
  Rampart, Tower), no Leadership and no morale artifacts. Red's town T2 (Castle, no Fort, no
  Tavern) holds the same three stacks and no hero. AA-0: H1 attacks a Blue hero with 1 Peasant
  (the wearer's army: +1 by every source, a check of the set-up; H1 must survive). AA-1: H2 attacks
  a Blue hero with 1 Peasant. AA-2 (Blue's turn): a Blue hero attacks T2. *Read:* the morale a Red
  stack's stats dialog shows at the battle's start. *Means* (BAT-HER-007: the three towns join
  under the Alliance): AA-1 and AA-2 +1: any hero of the player wearing it counts (the reading,
  BAT-Q66 (b)); −1 (three alignments): the wearer's army only (VCMI, the wiki, the engine, (a)).
  The control pass gives −1 for both.

### The capture harness and what is not staged

The harness (`clients/capture/README.md`, "Forced rolls") could force a draw where these rows
count or reload: **KC-1** with a site `curse` added to `xdd.dll`'s table at 0x44070C
(strike_spell_choice's `random(1, 100) <= 25`; `docs/exe/map.toml`'s `curse_draw`, not in the
table yet: the client foundation's, a common path): `roll:curse:25` cursed by the
code's 25 %, not by 20 %, controls `roll:curse:20` and `roll:curse:26`, and Mummies with
`roll:curse:40` (VCMI's 50 %); the Rust Dragon's extra damage with the existing `acid` site,
`roll:acid:25` (none by the code's 20 %, VCMI's 30 %); **TU-4** through berserk_candidates'
draw (0x445490 through `random_between` 0x50B230; its call's address to map), two forced shots
instead of ten rounds; **FD-1 to FD-3** through the Faerie Dragon's spell draw (0x447510's
`rand() mod` the weights' sum; to map); **TU-2 (b)** through the Magic Mirror's chance (to map).
`fail = ["good_morale", "bad_morale"]` keeps every row's turn order. A harness run plays hot seat
without the HD mod (record that in the source).

Not staged: row 13's other points (a blinded stack retaliating at half, Age, Poison, the Dragon
Flies, the Rust Dragon's 20 % and the Mummies' 25 % without forced draws: the wiki sides with the reading;
Stone Gaze against Dwarves and Chain Lightning's roll per jump: on record, no decision waits);
row 11's Pendant of Negativity and Dragon Father lines (BAT-MAG-063, 064: the wiki agrees);
BAT-Q32 (2) and D-7 under the Orb of Inhibition (built; the fix pass); BAT-Q74 and BAT-Q76 (no
row); the survey's E23 row 4a P1 (the reading agrees).
