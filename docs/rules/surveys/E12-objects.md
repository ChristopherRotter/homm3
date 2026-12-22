# E12 map objects survey (E12 T1)

E12's one survey (E12 decisions 1, 4, 5, 8): every family of the epic's scope, read from
`Heroes3.exe` (the Complete edition, SHA-256 `aac39e8c…`) with `scripts/exe.py`, compared with the
wiki and VCMI 1.7.5, with a census of the 160 files of the installation's `Maps` (`h3_map::read`;
159 scenarios and `Tutorial.tut`) and of the generated maps where a family has one. Each family was
read by one narrow sub-agent (decision 5); the runner wrote the synthesis (§6) and the proposed cut
(§7) for T2. Addresses and names: `docs/exe/map.toml`; record layouts: `docs/exe/structs.toml`. Ids:
disputes from D-95, quirk candidates from A-68, batch rows `MOB-<n>-<m>` (decision 9).

## 0. The refinement's census (2026-12-05, `master` 9501ed8)

All 160 shipped maps import whole (`h3-map`'s `original_data`: "imported and valid: 160"). The classes the import leaves as untyped blockers, scenery (114 to 211 but the hole, 124) aside, objects / maps (a throwaway reader over `h3_map::read`, not committed):

| Class | Object | Objects / maps | Home |
|---|---|---|---|
| 83 | Seer's Hut | 265 / 66 (3 without a quest) | E12 |
| 215 | Quest Guard | 114 / 31 | E12 |
| 27 | Eye of the Magi | 173 / 46 | E12 |
| 37 | Hut of the Magi | 106 / 44 | E12 |
| 15 | Cover of Darkness | 105 / 50 | E12 |
| 91 | Sign | 328 / 66 | E12 |
| 80 | Sanctuary | 127 / 71 | E12 |
| 57 | Obelisk | 1 051 / 127 | E09 increment 8 (town lane) |
| 36 | Grail | 21 / 21 | E09 increment 8 (town lane) |

The quests' missions, Seer's Huts / Quest Guards: level 22 / 29, primary skills 28 / 7, defeat a monster 33 / 5, artifacts 125 / 15, creatures 26 / 2, resources 28 / 48, be a hero type 0 / 4, be a player 0 / 4; defeat a hero none shipped; no deadline set. The Seer's Huts' rewards: artifact 73, creatures 56, resources 48, experience 45, primary skill 26, spell 6, secondary skill 2, spell points 2, morale 2, nothing 2 (luck none).

## 1. The quests (Seer's Hut 83, Quest Guard 215)

Read by the family (a) sub-agent (E12 T1, 2026-12-06). The path: the human player's visit
(`visit_and_update` 0x4AAAA0 → `visit_object` 0x4A84F0, case 83 at 0x4A9E18, case 215 at
0x4A8E74), the quests' vtable slots it calls, the battle's and the monster offers' hooks, the map
loader and the new game's setup; the computer's reads only by pointer (E31). Addresses and names:
`docs/exe/map.toml`; the quest's layout: `structs.toml` `quest`, `quest_guard_record` (new) and
`seer_hut_record` (E31's).

### 1.1 Findings in short

- **A quest belongs to its object, not to a player.** One record per hut or guard: the quest, a
  visited bit per colour, a Seer's reward. Any player's hero that meets the mission may complete it;
  completion clears the quest for everyone (a hut stays and gives the empty message, a guard leaves
  the map). The visited bits only choose the proposal text and fill each player's log.
- **The check is on the visiting hero, at the visit only** (vtable +8): its level, its primary
  skills (worn artifacts included, clamped as shown: 0..99, Spell Power and Knowledge at least 1),
  its own army (exact creature type, upgrades not counted), its artifacts (worn or in the backpack,
  by id), its owner's treasury, its type, its colour; a defeat mission reads a record the battle
  wrote. The computer's pathfinder runs the same check (E31 §4.2).
- **The take** (vtable +0xC) exists for artifacts (each listed id once: the backpack first, then the
  body; never the Spell Scroll), creatures (whole slots of the exact type, first to last: **the
  hero's last stack too**, A-68) and resources (from the owner's treasury); the other six types take
  nothing.
- **The visit:** a first visit by the colour shows the proposal, a later failing one the progress
  text; then the colour's bit is set and the check runs; a human is asked (yes completes, no leaves
  everything as it was: the question comes back at every visit); the computer completes a Seer's
  quest only when the reward is worth more than the quest's price, a guard's whenever the check
  passes. Completion: the take, then (Seer) the reward, then the quest cleared.
- **The Seer's reward is a one-part reward record**: the same limits as Pandora's Box's
  `grant_rewards` (ADV-RWD-001, HER-CHG-003): experience × Learning; spell points added and the
  total held to 999 (above the maximum allowed, D-38); morale or luck until the end of the next
  battle; a resource; a primary skill unclamped (ADV-QUIRK-13's wrap); a secondary skill learned
  (below eight known) or raised to the level, else nothing; an artifact unless the backpack holds 64;
  a spell with a Spell Book, level ≤ Wisdom + 2, not known, else nothing; creatures by
  `army_add_stack`, without room the human's army dialog (GAM-DEC-004). **The take comes first**: a
  reward that cannot be given is lost with the price paid (5 of the 6 shipped spell rewards need
  Advanced or Expert Wisdom).
- **The deadline** (none shipped): a quest expires when its stored day is below the absolute day
  ((month × 4 + week − 5) × 7 + day, from 1). An expired Seer acts as one without a quest (its
  quest kept, still in the log); an expired **Quest Guard shows its message and blocks forever**.
- **The defeat missions** resolve the map's identifier at the new game: a hero to its type, a
  monster to its tile. A monster's quest records the **first colour** whose hero beat it, let it
  flee or took it into its army; a hero's records **every colour** that beat that hero type in a
  battle (a draw counts for both sides). Only that colour may complete. A battle with no human side
  never records (A-69). An identifier not found makes the quest impossible.
- **Quest artifacts are banned from random draws** at the load (every version); reward artifacts are
  not.
- **The log** lists, for a human colour, the huts and guards that still hold a quest and that the
  colour visited; no deadline test, no other player's quests.

### 1.2 The reading

**The record and the vtable.** `quest_create` 0x573240 builds a type 1 to 9 (sizes 0x44 to 0x60) on
`quest_init` 0x56CB80; `quest_vtables` 0x64174C has 15 slots per type. The slots read here (+4, the
computer's price, is E31's; +0x10 to +0x20 the texts, cited from E24):

| Type | Check (+8) | Take (+0xC) | Map load (+0x30) |
|---|---|---|---|
| 1 level | 0x56D490: hero +0x55 (i16) ≥ +0x40 (signed) | none (`empty_ret_4`) | 0x56EDF0: u32 |
| 2 primary skills | 0x56DA70: per skill the hero's +0x476 byte (signed; above 99 → 99; ≤ 0 → 0, Spell Power and Knowledge 1) ≥ the quest's i8 | none | 0x56DE90: four bytes |
| 3 defeat a hero | 0x56E3E0: the owner's bit in +0x48 (owner < 0: false) | none | 0x56EDF0: the identifier |
| 4 defeat a monster | 0x56EBD0: +0x4C equals the owner (owner < 0: false) | none | 0x56EDF0: the identifier |
| 5 artifacts | 0x56F800: a non-empty list, each id `hero_has_artifact` 0x4D91B0 (19 body positions, 64 backpack places) | 0x56F860: `hero_take_artifact` 0x4E2DD0 per id | 0x56FEA0: a count byte, i16 ids, each banned (0x570071) |
| 6 creatures | 0x570760: a non-empty list, each type's `army_count_of_type` 0x44ADC0 (exact type) ≥ its count | 0x5707C0: per type, slots 0-6 of that type cleared (`army_clear_slot`) while the count left covers them, else the slot lowered by it | count byte, (u16, u16) pairs |
| 7 resources | 0x5717B0: the owner's seven (game +0x20B6C, i32) ≥ the quest's (signed) | 0x571800: the seven subtracted | 0x571BB0: 28 bytes |
| 8 be a hero | 0x571F00: hero +0x1A (type) equals +0x40 | none | 0x572230: a byte |
| 9 be a player | 0x5724F0: the owner equals +0x40 | none | 0x572230: a byte |

Every map load ends in `quest_base_map_load` 0x56CE50: the deadline (i32) into +0x3C, then the map's
three texts (proposal, progress, completion). Each listed entry is checked and taken alone: a
duplicated artifact passes with one copy (the take then removes one per entry while any is left); a duplicated creature type is
checked against the total twice (none shipped). `hero_take_artifact` (read whole): the Spell
Scroll (1) is refused at once; else the first backpack place holding the id (the rest shifted
down), else the first body position (`hero_remove_artifact` 0x4E2BD0). A part assembled into a
combination holds no position (its place is a lock count, +0x1C5), so **neither the check nor the
take sees it** (D-95). The creature take may clear every slot: nothing keeps a last creature (A-68).

**The visit.** `seer_hut_visit` 0x573670 (E31, re-read at its human branches) and
`quest_guard_visit` 0x572B60 (read whole here; args: the 5-byte record, the hero, the human flag,
the tile, the position) share the shape:
1. No quest: the Seer sets the colour's bit and a human gets the empty message (one of three by
   `crt_rand`, 0x57396B); the guard does nothing.
2. Deadline passed (the test inlined, as `quest_deadline_passed` 0x56CCB0): the Seer as 1 (the
   quest itself kept); the guard shows a human its expired text (the guard texts' +0x324 of its
   variant) and returns: **no bit, no removal**; the computer nothing.
3. A human: the proposal (vtable +0x14) when the colour's bit is clear, else the progress text
   (+0x10) when the check fails. Then the current player's bit is set and the check runs: failing
   ends the visit.
4. Passing: a human gets a yes/no box (the Seer's with the reward's picture); yes (0x7805 or 0x7809)
   completes, no ends the visit with nothing changed but the bit. The computer: the Seer's value
   test (`seer_hut_ai_accept` 0x5738FF, E31 §3.5); the guard at once (0x572D2A).
5. Completion: the take (+0xC, the hero); the Seer `seer_reward_give` 0x573C80 then the quest
   pointer cleared; the guard `artifact_pickup_remove` 0x49E170 (the object off the map, its
   sound and dissolve) then the quest pointer cleared. The quest object is not freed.

So a first visit that already meets the mission shows the proposal and then the question. The
guard's record (5 bytes, game +0x1FBE4, `quest_guard_load` 0x5734E0 on `quest_guard_record_init`
0x572B50: the type byte, `quest_create` with the guard flag, the type's map load) and every quest
of both kinds goes into the map's quest list (game map +0xB4, `load_object_body` 0x50349C).

**The rewards** (`seer_reward_give`, E31's reading, its branches re-checked here at 0x573D95 to
0x573EDD; `seer_hut_load` 0x574610 for the widths):

| Kind | Given | Limit, and what a failure leaves |
|---|---|---|
| 1 experience | a × `hero_learning` (f32, truncated), `hero_gain_experience` | the level limit's |
| 2 spell points | +a to hero +0x18 | the total held to 999 (above the maximum; above 999 falls to it, HotA fixed) |
| 3, 4 morale, luck | +a (i8) to +0x11A / +0x11B | until the end of the next battle (`hero_battle_bonuses_clear`); the reader clamps |
| 5 resource | `give_resource` (index a, u32 b) | none |
| 6 primary skill | +b (i8) to +0x476 + a | unclamped: past 127 wraps (ADV-QUIRK-13) |
| 7 secondary skill | unknown: learned at b only below eight known; known below b: raised to b (`hero_learn_secondary_skill`, at most Expert) | eight known, or known at b or above: nothing; no class or ban test |
| 8 artifact | `hero_give_artifact` 0x4E3070 (the first body position, else the backpack; goal test on) | 64 in the backpack: nothing, even with a body position free |
| 9 spell | `hero_learn_spell` | no worn Spell Book, level above Wisdom + 2, or known: nothing |
| 10 creatures | `army_add_stack` (count i16) | no room: a human's `army_full_dialog` 0x5D11D0 (what stays in it is lost); the computer's `ai_join_without_room` |
| 0 nothing | nothing | the price is still taken (2 shipped huts) |

The take runs before the give, so every "nothing" above costs the quest's price. These are the
limits of `grant_rewards` 0x49FA90 part by part (E08-rewards §7.4: D-37, D-38), so the Seer's
reward is a reward record with one part.

**The deadline.** `quest_deadline_passed` (E31's reading) has one caller, the pathfinder's guard
case; both visits inline it. The day counted is the absolute day from 1; expired when the stored
value is below it, so a stored D is valid through day D. Nothing runs at a turn's start: no
message, no removal, no log change; an expired guard keeps blocking every path
(`pathfinder_quest_guard_case` 0x56ABD3 answers no).

**The guard's passage.** Before completion the guard blocks (its visit is the only way past; the
pathfinder lets a path through it only in the computer's search modes, from 4: E31 §4.2). Completion removes the
object for everyone (a `be player` guard opened by red is open to blue). No per-hero or per-player
passage.

**The identifiers.** At the new game, after the heroes are placed (`new_game_heroes`, 0x4C0054 to
0x4C0078), every quest of the list runs its slot +0x38: type 3 `quest_hero_resolve` 0x56E6F0 seeks
the hero records 155 down to 0 whose +0x1E (inferred: the map's identifier) equals +0x40, the
type into +0x44 or −1; type 4 `quest_monster_resolve` 0x56EF20 asks `object_identifier_position`
0x4CEF10 (the table game +0x4E7C0, (identifier, packed position) pairs, searched from the end;
none: all ones) for +0x44, the tile's creature into +0x48 (its name only); not found: no texts and
a quest no hook can meet. The records: `quests_hero_defeated` 0x505D20 calls every quest's +0x24
(type 3: `quest_hero_defeated` 0x56E550, the colour's bit into +0x48 when the hero type matches and
the colour is not neutral); `quests_monster_defeated` 0x505D60 calls +0x28 (type 4:
`quest_monster_defeated` 0x56ED40, the colour into +0x4C when none is there yet and the tile
matches). Callers: `adventure_battle` 0x4AD470 after a shown battle (`adventure_battle_quest_hooks`
0x4AE45A: a defender's win or a draw records the attacking hero for the defender's owner; an
attacker's win or a draw records the defending hero, or with none the battle's tile, for the
attacker's owner), `monster_flee_offer` 0x4A6EDA (let go), `monster_join_free` 0x4A70EE and
`monster_join_for_gold` 0x4A7444 (either player kind). A battle without a human side goes to
`ai_quick_battle` at `adventure_battle_without_human` 0x4AD5EE and returns before the hooks (A-69).
Hence: a monster beaten by another colour makes the quest that colour's alone; a retreated,
surrendered or dismissed hero stays the target (the type, not the object), and every colour that
beats it later may complete; a monster gone at the start (none shipped) or killed by a computer
in a battle without a human leaves the quest impossible for all.

**The log.** `quest_log_state` 0x4039B0 (E24) enables the button for a human viewer with a visited
quest. `quest_log_open` 0x52E430 (read here at its list): the Seer's Huts, then the guards, whose
record holds a quest, whose bit for the colour is set and whose type has its log text; no deadline
test, so an expired quest stays; a completed one leaves (the pointer cleared). The items' texts
(`quest_log_item_text` 0x52E270 → `seer_hut_log_text` 0x574070, `quest_guard_log_text` 0x572D60) and the minimap were not read.

**The forms.** `seer_hut_load` (E31): RoE (game +0x1F86C 0x0E) an artifact byte (−1 none) as a type
5 quest without deadline or texts (banned at 0x5746DF), the reward kind read even without a quest;
AB and SoD the type byte, `quest_create` and the map load above (AB's ids u16 as SoD's). The Quest
Guard has one form (AB and SoD maps). The generator (`rmg_seer_object_write` 0x533A90, E14 §2.1 row
23 and §2.4): a Seer only, one treasure artifact it placed, no deadline, the reward experience or
gold (5 000 to 20 000) or a creature stack; E14's corpus places 120 huts in 19 of 25 cases.

**The computer's reads** (pointer only): E31 §3.5 (`ai_seer_hut_value` 0x5735A0, `seer_reward_value`
0x573A70, A-candidate (a) the luck reward) and §4.2 (the price slot, the guard's pathfinder case).
For `AI-STUB-20` (the Seer's part) and `AI-STUB-23` (the guard's part) to lift, E12 must expose:
per object the quest's mission, deadline and reward, whether it is still held, the colour's
visited bit, the check for a hero (the nine rows above, the defeat records included) and the
quest's price inputs (the mission's artifacts, creatures, resources).

**Not read.** The texts and pictures (`sub_45BAD0`, `sub_573F10`, the hints, the log's items);
`quest_monster_resolve` past 0x56EFED and `quest_hero_resolve` past 0x56E7F3 (texts); the
savegame slots (+0x2C, +0x34); who fills the identifier table +0x4E7C0 and hero +0x1E; what a
hero with no creature does afterwards (A-68); `ai_quick_battle` (whether it records anything:
its callees were not searched; the hooks' only callers are the four above).

### 1.3 The census

Over the 160 shipped maps (`h3_map::read`, a throwaway counter; §0's mission and reward counts
confirmed):

| Version | Seer's Huts / maps | Quest Guards / maps |
|---|---|---|
| RoE | 22 / 9 (3 without a quest, all here) | 0 |
| AB | 115 / 27 | 72 / 14 |
| SoD | 128 / 30 | 42 / 17 |

- **The guards' missions:** level 29 (5 to 12, 11 at 10); resources 48 (gold alone 39: 4 000 to
  50 605, 28 of them 5 000 to 10 000; one other resource alone 9); artifacts 15 (single ones, and the trios 66-67-68 and
  46-110-118); primary skills 7 (8/8 pairs, one skill at 6 or 7); defeat a monster 5; creatures 2
  (75 Sprites); be a hero 4 (Gelu and Dracon, held in Prisons on Peaceful Ending); be a player 4
  (red and blue, Pestilence Lake).
- **Defeat a monster:** 38 (33 huts, 5 guards), every identifier found; 24 name a random monster
  (classes 74, 75, 162: drawn in place, the tile kept). Defeat a hero: none.
- **Deadlines:** none set. **Duplicates** in a list: none. **The Spell Scroll or a war machine**
  asked: none.
- **Parts of SoD combinations asked:** 65 of the 140 artifact missions name one; 27 of them on 11 SoD
  maps (D-95). Two missions ask for a combination (Admiral's Hat).
- **Rewards at a limit:** spells 6 (Summon Boat; Dimension Door ×3, level 5: Expert Wisdom;
  Armageddon and Clone, level 4: Advanced); secondary skills 2, both at Expert (Water Magic,
  Sorcery: nothing with eight known); spell points 100 ×2; morale +3 ×2; creatures 56 (up to 400
  Pikemen: the army dialog without room); nothing 2 (Pandora's Box: a resource quest and a level 30
  quest); primary skills up to +16; one artifact reward is a combination (Admiral's Hat).
- **Values past the signed reads:** none (levels ≤ 30, skills ≤ 25, resources ≤ 50 605, reward
  amounts small).

### 1.4 VCMI 1.7.5 and the wiki

VCMI 1.7.5 (`lib/mapObjects/CQuest.cpp`, `lib/rewardable/Limiter.cpp`,
`lib/mapping/MapFormatH3M.cpp`) and the wiki ([Seer's Hut](https://heroes.thelazy.net/index.php/Seer's_Hut),
[Quest Guard](https://heroes.thelazy.net/index.php/Quest_Guard),
[HotA changelog](https://heroes.thelazy.net/index.php/Horn_of_the_Abyss_(Changelog)), retrieved
2026-12-06) **agree** on: the proposal, progress and completion flow with a refusable question
(`CGSeerHut::onHeroVisit`; wiki: "prompted a question whether or not he wants to receive the
reward"); the defeat missions completed only by the defeating player (`checkQuest`'s
`destroyedObjects`; wiki: "can only be completed by the player who actually defeated the required
hero/wandering monster", which "can lead to some quests becoming un-completable"); the guard
removed on completion (`removeObject` for subID 0; wiki: "When Quest Guard is passed, it
disappears"); the spell reward's Wisdom (`canLearnSpell`; wiki: "the proper level of Wisdom skill
is required"); the skill reward without class test (wiki: "ignoring hero class restrictions");
exact creature types; the quest artifacts banned (`allowedArtifact.erase`); the log per player
(`AddQuest` at the first visit); the deadline's day (`lastDay <= date - 1`).

**Differences:**
- **The guard after its deadline:** VCMI marks the quest completed at the new turn, so the guard
  becomes passable (`CGQuestGuard::passableFor`); the reading and the wiki ("the Quest Guard will
  be remain in place forever") agree: it blocks. Not a dispute (consensus); no shipped deadline.
- **D-95, a part inside a combination.** Reading: not seen by the check, not taken (§1.2). VCMI:
  counted (worn locks and backpack combinations, `Limiter::heroAllowed`) and the combination
  disassembled at the take (`CQuest::completeQuest`). Wiki: silent. Impact: 27 missions on 11 SoD
  maps; a player holding the assembled combination must disassemble it first (original) or not
  (VCMI). Recommendation: the original. Batch row **MOB-1-1**: on an SoD test map, a hero wearing
  an assembled Admiral's Hat visits a Seer asking for the Sea Captain's Hat: the progress text
  (original as read) or the question.
- **A-68, the whole army** (quirk candidate). Reading: the take can leave a hero with no creature.
  VCMI documents it as an original bug (`h3BugQuestTakesEntireArmy`, off by default: the check then
  needs one creature beyond the mission unless the reward gives creatures). Wiki: silent. Suggested
  class: **exploit-fix** (state-corrupting: the engine keeps a hero's last stack, ADV-ARM-004), with
  VCMI's rule; or `fix-optional` if the user wants armyless heroes modelled. Batch row **MOB-1-2**:
  a Seer asking for exactly a hero's whole army: the hero after it (moves, battles).
- **A-69, defeats in battles without a human** (quirk candidate). Reading: not recorded (§1.2).
  HotA 1.8.1 fixed it ("AI vs AI battles did not trigger the check for completing 'defeat a hero'
  and 'defeat a monster' quests"); VCMI records every removal. Suggested class `fix-optional`
  (faithful on). Impact: only a computer's own completion.
- **Duplicates in a list** (none shipped): VCMI counts them; the original checks each alone.
  Recommendation: refuse at the import.
- The 999 cap on spell points: HotA 1.7.0 fixed "spell points reduction to 999 in the Seer's Hut";
  the rule is D-38's (decided for the record), kept.

### 1.5 The engine today

- `h3-map` parses both bodies (`model/objects.rs`: `SeerTask`, `Quest`, `Mission`, `Reward`;
  `parse/objects.rs` `seer_hut`, `quest`, `reward`): RoE's artifact as a type 5 quest; a hut without
  a quest skips one byte as the reward kind (the original reads the reward by its kind: equal on
  the shipped maps); `Mission::PrimarySkills` and `Resources` unsigned where the original compares
  signed; identifiers of heroes, monsters and towns kept (`HeroBody`, `MonsterBody`, `TownBody`).
- The import: `codes::object_type` has no type for 83 or 215, so both are `Blocker`s and their
  bodies fall in `import/mod.rs`'s `_ => {}`; nothing bans the quest artifacts from the random
  draws.
- `generated.rs`: `Body::Seer { quest, reward }` written as a one-artifact mission and
  `seer_reward` (experience, creatures, gold).
- Reusable: the reward record (`state/records.rs` `give_record`, ADV-RWD-001; `h3_heroes::grant`,
  HER-CHG-003), the army dialog (`h3-game`'s `Decision::ArmyDialog`, GAM-DEC-004), the offers' yes/no
  (`Offer`), the object removal of the pickups, E10's condition resolution (E10-design §23: a
  monster by its object, random ones kept in place).
- Stubs: `AI-STUB-20` (83's part), `AI-STUB-23` (215's part).

### 1.6 For the cut

**Rule ids proposed (`ADV-QST-*`):** 001 the quest record (per object; any player completes; the
colours' bits); 002 the nine checks; 003 the three takes (A-68's answer); 004 the Seer's visit
(texts as events, the question, a refusal); 005 the Seer's reward as a one-part reward record (the
take first); 006 the deadline (absolute day; the Seer empty, the guard blocking); 007 the guard's
visit, removal and the search's pass (lifts `AI-STUB-23` with E31's port); 008 the defeat records
(the battle's result, the flee, the joins; A-69); 009 the identifiers resolved at the build (not
found: impossible; random monsters in place); 010 the quest artifacts banned from random draws; 011
the log's facts in the projection; 012 the import (three forms; refusals: duplicates, signed
overflows, a reward kind with no quest, an unknown hero or monster identifier: agent's call
whether refused or kept impossible); 013 the generated Seer.

**ADR points touched:** ADR-0016 point 1 (per-object state: the quest held, the colours' bits, the
defeat records), point 4 (two kinds: a Seer's Hut visited from a neighbouring tile, a Quest Guard
blocking until removed; the search's pass), point 6 (the log); ADR-0017 point 6 (the question and
the army dialog as pending decisions), point 10 (the take and the reward cross by outcome: the
treasury's resources, the hero half), point 11 (the battle's result feeds the defeat records);
ADR-0015 point 4 (the import, a map import version).

**Stubs lifted:** `AI-STUB-20` (the Seer's Hut), `AI-STUB-23` (the Quest Guard), `cross-lane` per
decision 7.

**Security views** (`docs/06-security.md`, "What a viewer may know: the adventure map"): the
missions and rewards are in the map file (public, as E10's conditions); the visit's texts,
question and reward are the visitor's owner's; the colours' bits and defeat records each player's
own; the log lists the own colour's held quests (the original lets a player see a quest it visited
leave its log when another completes it: kept); a guard's removal is told to those who see it.

**Questions for the user:**
1. A-68: (a) the original (armyless heroes); (b) VCMI's rule, always (recommended: state-corrupting);
   (c) (b) as `fix-optional` with (a) under faithful.
2. D-95: (a) the original, the part must be loose (recommended, MOB-1-1 to confirm); (b) VCMI's
   disassembly.
3. A-69: (a) `fix-optional`, faithful on (recommended); (b) always fixed (HotA, VCMI).

**Size:** about 8 E08-style tasks: the import and kinds with the bans and identifiers (2), the
checks and takes with the Seer's visit and reward (2), the guard and the search's pass (1), the
defeat hooks (1), the log's projection and security (1), `AI-STUB-20` with the generated Seer's
end to end (1).

## 2. The information objects and the four information spells

Read by the family (b) sub-agent (E12 T1, 2026-12-06). The path: the human player's visit
(`visit_object` 0x4A84F0: class 15 case 13 at 0x4A8CAC, 27 case 20 at 0x4A8E8C, 37 case 29 at
0x4A923A), the cast (`adventure_spell` 0x41C490, E08 T137a) and the readers of its fields (the
popups, the world view); the computer's by pointer only (E31).

### 2.1 Findings in short

- **The Eye of the Magi (27)** is an entered object (not in the classes visited from beside,
  `object_classes_not_entered` 0x63AA58; D-96) whose visit only shows a human a message: no mark,
  no reveal; the computer's visit does nothing.
- **The Hut of the Magi (37)**, at every visit by either player kind, reveals radius 10
  (`reveal_disk`, ADV-FOG-002's shape) around **every Eye on the map, both levels** (no link by
  subclass), for the visitor's team; no mark, so every visit repeats it.
- **The Cover of Darkness (15)**, at every visit by either kind, hides radius 20 around its
  entrance, on its level, from **every team but the visitor's** (the tiles become unexplored);
  then every player's owned heroes, towns, mines, Lighthouses, dwellings, garrisons
  and Shipyards re-reveal around themselves (`reveal_owned`). No mark, no owner, no day limit.
  It is the Necropolis building's rule (TWN-COV-001, built) at a visit instead of each day.
- **Visions (2)** sets the hero's day level to the cast's mastery (0 to 3, overwritten by a
  later cast), cleared at the new day; a Rogue (143) in the army makes it 3 for as long as it
  stays. Reach: the spell's effect for the level (1, 1, 2, 3) × Power (1 to 99), at least 3, same
  level, dx² + dy² **strictly below** r². What it raises, by the viewer's **own** heroes:
  a monster's popup at any level (the screen's selected hero only): the exact count and its answer
  (fight, flee, join, join for the price); another hero's at level ≥ 2: the exact quick view; a
  town's or garrison's at 3: the top level (TWN-VEW-003, ADV-GAR-006 already built for the Rogue).
- **Disguise (4)** sets the day level likewise (no Rogue). The hero's quick view then shows every
  stack as the army's most valuable type (AI value), the counts real (levels 0, 1) or 0
  (Advanced); Expert: as the most valuable creature of the owner's starting faction, counts 0.
  **No viewer test**: the owner's team sees it too (D-97). Until the new day.
- **View Earth (3) and View Air (5)** open the world view once (a screen; the cost after it): the
  symbols of unexplored objects of the kinds by mastery, **in their owners' colours**. Earth: piles;
  Advanced + mines; Expert + the terrain. Air: artifacts (not Spell Scrolls); Advanced + heroes;
  Expert + towns. **Nothing lasts**: no explored tile changes.
- **The computer** never reads Visions or Disguise (every read of hero +0x10E and +0x129 is the
  cast's, the record copies', the save's or a popup's); its map casts are the walk's (E31).

### 2.2 The reading

**The Hut** (case 37, read whole to 0x4A940B): a human's message (ADVEVENT 61); the hero stopped
(`adventure_hero_stop`); for each level, column and row, a tile whose class (+0x1E) is 27 with
the entrance bit (+0xD 0x10): `reveal_disk(x, y, level, current player, 10, 0)` (0x4A933B), then
for a human only the view centred on it, the minimap and a 2 000 ms wait; the view restored. No
tile word, no hero bit, no team mark written. `reveal_disk` sets the bits of the player's team
(game +0x1F879): one explored layer per team, as E10 built it.

**The Eye** (case 20, 0x4A8E8C): a human gets ADVEVENT 48; a computer goes to the no-visit case
0x4AA7CE. Its class is not in 0x63AA58, so it is entered like every class without the flag
(E08-objects §2.1; the harvested `object_not_entered` agrees).

**The Cover** (`visit_hide_area` 0x4A14B0, read whole; args the tile, the packed position, the
human flag): a human's ADVEVENT 31; a network game's message; `hide_disk(x, y, level, current
player, 20)` at the visited position (0x4A1570); `reveal_owned` 0x4C7C50 (0x4A157B); the view
redrawn. `hide_disk` (E09 T62) keeps only the bits of the player's team. `cover_of_darkness_hide`
0x4C7BA0 is the **Necropolis building's** day (E09's TWN-COV-001), not this object's.
`covered_view_redraw` 0x4CA5B0 and `covered_view_new_week` 0x4CA840 (the epic's inputs) are the
screen's cover between turns (E24).

**Visions.** The cast (0x41C551): +0x129 = the mastery, GENRLTXT 66 to a human, the cost.
`hero_visions_level` 0x4E5DE0 and `hero_visions_reach` 0x4E5E10 (E09's readings) have four
callers, all popups:
- `hero_popup` 0x416590 (read to the quick view's call): the best level among the shown
  player's heroes reaching the target's tile; the quick view's level 2 for the viewer's team,
  that best ≥ 2 or the debug flag; else 1. `town_popup` 0x4167A0, `garrison_popup` 0x416F80: the
  same best, the top level at 3 (E09, E08 T108a1).
- `monster_popup` 0x417150 (read to 0x41733F): only the **screen player's selected hero**
  (`game_screen_player` +4): in reach with a level ≠ −1 (or the debug flag), the answer by the
  visit's thresholds (`monster_visit_decision` 0x4A7740's: the aggression against the power step
  `monster_popup_power_step` 0x4A76C0 + Diplomacy + sympathy; join free at ≤ Diplomacy + sympathy
  + 1, for gold at ≤ 2 × Diplomacy + sympathy + 1, flee unless it never flees or equals the sum),
  the price the gold cost × the count; but **without the visit's Easy raise** of a human's
  Diplomacy (0x4A787E: +1, at most 3; A-70). Else the ordinary popup (not read).

**The quick view** (`hero_displayed_army` 0x52EAD0, read at its level and army parts; callers
`hero_popup` and, at level 2 for the own heroes, the hero and town screens 0x4DE31C, 0x5D40A9,
0x5D4126): level ≥ 2 adds the four primary skills, the spell points (+0x18), morale and luck;
level ≥ 1 the army: Disguise (+0x10E) −1 or above 2 keeps the types, 0 to 2 takes the most
valuable type (creature +0x40) of the stacks (0x52EF95: the empty-slot test compares the slot's
index, not its type, A-71), 3 the most valuable creature (descending ids, first on a tie) whose
faction is the owner's chosen faction (game +0x1F6B0; creatures 0 to 144, an RoE game 0 to 117
with the elementals factionless); every non-empty slot shows that type; the count is 0 when
Disguise ≥ 2; at level 2 the count as a number (thousands with `k` from 10 000), at level 1 its
size word.

**The world view** (`view_world_run` 0x5FBF90, read whole; args the spell, the mastery): six flags
cleared, then View Earth sets `view_world_resources` 0x6AAB79, from Advanced
`view_world_mines` 0x6AAB68, at Expert `view_world_terrain` 0x6AAB78; View Air
`view_world_artifacts` 0x6AAC08, from Advanced `view_world_heroes` 0x6AAC30, at Expert
`view_world_towns` 0x6AAC14 (the V key: none). `view_world_symbol` 0x5F80E0 (read whole): an
entrance tile of class 5 or 65 to 69 (artifact), 34 or 70 (hero), 53 (mine; 220 loads as 53), 76
or 79 (pile), 77 or 98 (town) is drawn when the viewer explored it (`tile_vision_word`) or its
kind's flag is set; `view_world_symbol_draw` 0x5F73B0: the frame plus 19 × the owner (neutral the
last block), never which hero, faction or amount. At Expert Earth `view_world_objects_pass` 0x5F82E0
(one slice, 0x5F84C3) draws an unexplored cell's decoration; six sibling drawers test the flag
(not read). The minimap is drawn once after with the mines, heroes and towns flags; no world view
function calls `reveal_disk`.

**The day.** `new_day` (E08 §4.3) sets +0x10E and +0x129 to −1 for every hero; nothing else but
the casts writes them.

**Not read:** the quick view's layout; `creature_quantity_word` of 0; the six terrain drawers;
the ordinary monster popup; the network messages; Expert Disguise for a colour with no chosen
faction; the hints of 15, 27, 37 (`object_popup_text`).

### 2.3 The census

Over the 160 shipped maps (the throwaway counter; §0's totals confirmed):

| Version | Maps | Eyes / maps | Huts / maps | Covers / maps |
|---|---|---|---|---|
| RoE | 49 | 58 / 16 | 32 / 15 | 24 / 14 |
| AB | 55 | 51 / 18 | 30 / 17 | 61 / 27 |
| SoD | 56 | 64 / 12 | 44 / 12 | 20 / 9 |

- **Every** Eye, Hut and Cover has subclass 0, no body, one visitable tile, one picture each
  (`AVXeyem0`, `AVXhutm0`, `AVXcovr0`): VCMI's subclass link changes nothing shipped.
- Eyes per Hut map: 1 to 11 (3 on 14 maps). **A Hut without an Eye:** `Titans Winter` (2 Huts:
  their visit reveals nothing). **Eyes without a Hut:** `Noahs Ark` (7), `Treasure Hunt`,
  `Vial of Life` (1 each). Underground: 31 Eyes, 20 Huts, 19 Covers; 12 Eyes lie on a level with
  no Hut (the Hut crosses levels).
- Covers by map size: S 11, M 15, L 16, XL 8 maps.
- **The spells' sources** are E08-spells §1.3's: Spell Scrolls View Earth 5, View Air 10; Pandora's
  Boxes and events Visions 7, Disguise 2, View Earth 2; one placed hero's Disguise; Ayden's View
  Earth; each banned on 2 maps; besides the mage guilds. **Rogues:** 7 wandering stacks on 5 maps,
  no placed hero's army.
- The generator places none of the three (E14's survey names none).

### 2.4 VCMI 1.7.5 and the wiki

VCMI 1.7.5 (`CGMagi`, `config/objects/coverOfDarkness.json` with `Rewardable::Interface` and
`CGameHandler::changeFogOfWar`, `config/spells/adventure.json`, `CGHeroInstance::hasVisions`,
`CGameInfoCallback::getHeroInfo`/`getTownInfo`, `CGCreature::getPopupText`, `ViewWorldEffect`)
and the wiki
([Hut of the Magi](https://heroes.thelazy.net//index.php/Hut_of_the_Magi),
[Eye of the Magi](http://heroes.thelazy.net/index.php/Eye_of_the_Magi),
[List of adventure map objects](https://heroes.thelazy.net/index.php/List_of_adventure_map_objects),
[Visions](https://heroes.thelazy.net/index.php/Visions),
[Disguise](https://heroes.thelazy.net/index.php/Disguise),
[View Earth](https://heroes.thelazy.net/index.php/View_Earth),
[View Air](https://heroes.thelazy.net/index.php/View_air), retrieved 2026-12-06) **agree** on: the
Hut's radius 10 around "all" Eyes, every visit; the Cover's radius 20 for "non-allied players",
VCMI sparing what a player's own objects see (`reveal_owned`); Visions' radius (×1, ×2, ×3 Power,
at least 3, strict), monsters with the join answer, heroes from Advanced, towns at Expert, the
Rogue as Expert, one day; Disguise's levels (VCMI's code is the reading's; wiki "longest owned
town"); the views' kinds, owners (`ObjectPosInfo`), unexplored only, no Spell Scrolls (wiki).

**Differences:**
- **D-96, the Eye entered or visited from beside.** Reading: entered (0x63AA58 lacks 27). VCMI:
  `blockVisit` (visited from the neighbouring tile). Wiki: silent. Impact: whether a hero ends on
  the Eye's tile (173 Eyes, 46 maps), a path's stop. Recommendation: the reading. Batch row
  **MOB-1-3**: a hero ordered onto an Eye: on its tile after the message, or beside it.
- **D-97, Disguise towards the owner's team.** Reading: no viewer test; an ally's level 2 view is
  disguised (counts 0 from Advanced). VCMI: enemies only. Wiki: "from enemy players". Impact: team
  games' knowledge of an ally's army (E10 shows it exact, `HeroStackSeen`). Recommendation: the
  reading for allies; the owner keeps its true army (its own view, ADV-FOG-006). Batch row
  **MOB-1-4**: hot seat, red and blue allied, red casts Disguise at Advanced; blue right-clicks
  red's hero.
- **Which heroes' Visions count** (not a dispute: VCMI simplifies): the original takes the best of
  the viewer's own heroes for heroes, towns and garrisons, the selected hero for monsters; VCMI the
  selected hero for all, and no garrison (`getTownInfo`: access only). E08 already built the
  garrison's (ADV-GAR-006).
- **A recast lowers** the level (overwritten; VCMI keeps the higher, `INDEPENDENT_MAX`): only a
  recast on other ground differs. VCMI links a Hut to its subclass's Eyes: all are 0 (§2.3). The
  reading kept for both.
- **A-70** (quirk candidate): Visions' monster answer omits the visit's Easy raise of a human's
  Diplomacy, so on Easy it may say "fight" or "for gold" where the visit offers to join (for less).
  VCMI asks the visit's own function. Suggested class `fix-optional` (faithful on). Batch row
  **MOB-1-5**: Easy, Diplomacy Basic, a monster at the boundary: the popup against the visit.
- **A-71** (quirk candidate): Disguise's best-type loop does not skip an empty slot (it compares
  the slot's index with −1); the value read (creature −1's, a static 12) is below every creature's
  (Peasant 15), so the result never changes. Class `preserve` (no effect).

### 2.5 The engine today

- `h3-map` parses the three classes (no body); the import has no type for 15, 27 or 37
  (`codes::object_type`): **blockers** today.
- The explored layer: one `BitGrid` per team (`state.rs` `explored`, E10 T3a); `fog::reveal`
  (ADV-FOG-002) and `fog::hide` (TWN-COV-001, the same disk); `AdventureState::hide_covered`
  (`town/cover.rs`) hides for every team but the owner's, re-reveals by `reveal_all_owned` and
  tells `TilesHidden` per team: the Cover object reuses it, the visitor's team kept. An
  observatory's `Effect::Reveal` (`TilesRevealed`) is the Hut's, once per Eye.
- The views: `observe.rs` shows another player's hero with no army (ADV-FOG-006: the right-click
  view never built), a monster by creature and count word (`MonsterView`), a town and a garrison
  at their levels with the Rogue's Visions (`h3-game` `town/view.rs` `visions`, `garrisons.rs`;
  the town part's `TownParams::visions_factor` 3, `visions_min_radius` 3, `visions_creatures`);
  reach changes not told (`TWN-STUB-13`).
- The cast: `GameState::check_cast` refuses the four as `MapCastError::NotOnMap`
  (`ADV-STUB-19`: `AdventureRuleset::adventure_spell` binds none); `DaySpells`
  (`state/spells.rs`: fly, water walk, doors) has no Visions or Disguise level.
- Stubs: `ADV-STUB-19`, `AI-STUB-10` (the Eye value 0), `AI-STUB-20` (the Hut's part),
  `TWN-STUB-13`.

### 2.6 For the cut

**Rule ids proposed (`ADV-INF-*`):** 001 the Eye (entered, D-96; a message event); 002 the Hut
(every Eye, both levels, radius 10, every visit, the visitor's team; `TilesRevealed`); 003 the
Cover object (radius 20 on its level, every team but the visitor's, `reveal_all_owned`,
`TilesHidden`; TWN-COV-001's code); 004 the Visions and Disguise day levels in `DaySpells` (the
mastery, overwritten, cleared at the new day; the hash); 005 Visions' reach (the core's effect by
level × Power, at least 3, strict; a Visions creature as level 3); 006 Visions' monster view
(count and answer, A-70); 007 the hero quick view: level 1 to every viewer that sees the hero
(types and count words), level 2 to the team and Visions ≥ 2 (exact, primary skills, spell points,
morale, luck); 008 Disguise on that view (D-97); 009 Visions' top level of towns and garrisons by
the cast (TWN-VEW-003, ADV-GAR-006 widened) and the reach changes told (lifts `TWN-STUB-13`);
010 View Earth's and 011 View Air's world view (kinds by mastery, owners, unexplored only, a
one-shot fact); 012 the import (15, 27, 37 typed; a map import version); 013 the Eye value and the
Hut's object value (lift `AI-STUB-10`, `AI-STUB-20`'s Hut part: E12 exposes the Eyes' entrances
and the Hut's class to `h3_game::computer`, whose vision circle exists, E31 T2h; the walk zeroes
the value after a Hut, E31 §1.10).

**ADR points touched:** ADR-0016 point 4 (three kinds, the Hut's map-wide target), point 5 (a
visit hides: the fog's loss already allowed), point 6 (the views, the one-shot world view);
ADR-0017 point 2 (viewers); ADR-0013 (the day's spell state with E08's); ADR-0015 point 4 (the
import version).

**Stubs lifted:** `ADV-STUB-19`, `AI-STUB-10` and `AI-STUB-20` (Hut, `cross-lane`, decision 7),
`TWN-STUB-13` (with the town lane, `cross-lane`).

**Security views** (`docs/06-security.md`, the adventure map): the Hut adds the disks to the
visitor's team's layer (each tile's content, ADV-FOG-004), told as an observatory's; the Cover
takes the disk from every other team's layer (the tiles' heroes and objects, the visitor's
position), `TilesHidden` to each such team only; Visions gives the caster's owner, in reach until
the new day (or while a Rogue stays): a monster's count, answer (a bound on its aggression and
flee flag) and price; another team's hero's exact stacks, primary skills, spell points, morale and
luck; a town's or garrison's counts, hall and income; Disguise changes every other viewer's
stack types and counts (the owner's own view untouched); View Earth and Air tell the caster's
owner once, of unexplored objects of the kinds: a pile's tile and resource, a mine's tile,
resource and owner, an artifact's tile, a hero's tile and owner, a town's tile and owner, at
Expert Earth the terrain; no explored layer changes.

**Questions for the user:**
1. D-96: (a) the Eye entered, the class table (recommended, MOB-1-3 to confirm); (b) VCMI's.
2. D-97: (a) Disguise shown to the owner's allies too, the owner's own view true (recommended,
   MOB-1-4); (b) enemies only (VCMI, the wiki).
3. A-70: (a) `fix-optional`, faithful on (recommended); (b) always the visit's answer.
4. Visions' monster view: (a) by any own hero in reach, as the other three popups (recommended:
   the game has no selected hero; a player can select each); (b) a selected hero in the state.
5. View Earth and Air: (a) a one-shot event to the caster's owner (recommended, the original's
   screen); (b) a memory kept until the new day.
6. Visions' data: (a) the town part's `visions_*` move to the core (the spell's effect; the least
   radius and the creatures as adventure part data), a town part version with the town lane
   (recommended); (b) the adventure reads the town part's.
7. The hero quick view's level 1 (types and words to every viewer): (a) built in E12 with
   Disguise (recommended: Disguise is meaningless without it); (b) later.

**Size:** about 7 E08-style tasks: the import and the three kinds (1); the Eye and Hut values (1);
the day levels and casts (1); the hero quick view with Disguise (2); Visions' other views and the
reach told (1); the world view's event (1).

## 3. The Sign, the Sanctuary and every class left

Read by the family (c) sub-agent (E12 T1, 2026-12-06). The path: the human player's visit
(`visit_object` 0x4A84F0: class 80 case 56 at 0x4A9D68, class 91 case 67 at 0x4A9FC0), the
pathfinder's two Sanctuary tests (`pathfinder_expand` 0x4B2300 at 0x4B263F and 0x4B2842) and the
class tables of `object_settings_init` (E08-objects §2.1, §2.3); the computer's by pointer (E31,
`AI-STUB-23`). The census: every class of the 160 shipped maps against the import's table
(`codes::object_type`) and the editor's object list (`H3bitmap/Objects.txt`).

### 3.1 Findings in short

- **The Sign (91)** is entered (neither in `object_classes_not_entered` 0x63AA58 nor in the
  from-above list 0x63AB00): the hero steps onto its one tile (blocked and visitable), not from
  the three tiles above. A human is shown the map's text; a Sign without one shows one of 25
  default texts **chosen by its column, x mod 25** (`sign_default_texts` 0x696C74), not at
  random. No mark, nothing given, never removed; the computer's visit does nothing. It is the
  Ocean Bottle's code (E08-sea §8.5, ADV-PIK-017) without the removal; the Bottle is visited from
  beside, the Sign entered.
- **The Sanctuary (80)** is entered likewise (not from above). Every visit shows a human one fixed
  message (ADVEVENT 114): no mark, no owner, no limit of days, no cost; the computer's visit does
  nothing.
- **Its protection is the passage's, not the visit's.** The pathfinder takes the tile of a hero
  standing on a Sanctuary's entrance as flown over only, never a path's end, for every hero **of
  another owner** (0x4B2842: the owners compared, not the teams): no battle, and no meeting of an
  ally's hero either; the owner's own heroes meet it as anywhere. The human's path and the
  computer's walk both come from the pathfinder, so no move reaches it; no other way to a battle
  with a standing hero is known (monsters stand still; a teleporter's exit is no Sanctuary).
- **The computer:** its threat runs (mode 3) take an empty Sanctuary's entrance as flown over too
  (0x4B263F), so it rates no danger there; its hero on a Sanctuary does not step off when it
  finds nothing (E31 §1.9); the object is worth 0 (E31 §2.1).
- **Every class left:** the 160 maps hold 168 classes: the 119 the import types, 37 decorations
  (the original's decoration flag 0x63A854: 114 to 161 and 165 to 211; the hole 124 is flagged and
  typed, the random monsters 162 to 164 neither flagged nor untyped), the heroes 34 and 70, the
  boat 8 and **exactly the nine untyped classes of §0** (none missed). The editor's list adds
  only the hero placeholder 214 (no shipped map; refused today, E20). Unknown to every table:
  0, 1, 3, 40 and from 232; none shipped.
- **The import keeps an untyped class as a blocker** (its footprint, no type, never visited), not
  dropped as CT-60 says; the reader reads an unknown class with no body (CT-59). Refusing unknown
  classes refuses no shipped map once the nine are typed or listed.

### 3.2 The reading

**The Sign** (case 67, 0x4A9FC0 to 0x4AA077, read whole): a computer (the fourth argument false)
or a record index of −1 goes to the no-visit case 0x4AA7CE; else the object's message record
(E08-sea §8.5's loader: a has-text byte set when the text has a character, the text): the byte
set, a message box with the text; clear, with `sign_default_texts[x mod 25]`, x the visited
tile's column (the packed position's low 10 bits, 0x4AA02E). Then the visit returns: no tile,
hero or team mark, no removal. The Bottle's case 0x4A9AFA is the same code followed by the
pickups' tail, so E08's reading covers the Sign's; the differences are the removal and the side
(59 is in 0x63AA58, 91 is not).

**The Sanctuary** (case 56, 0x4A9D68 to 0x4A9DAF, read whole): a computer to 0x4AA7CE; a human
gets a message box with ADVEVENT 114; return. Nothing else is written.

**The passage** (`pathfinder_expand`, the two sites and their branches only). 0x4B2842, every
mode (E31 T2i0's reading confirmed): a target tile of class 34 with the entrance bit; the hero
found by the tile's word; its "on an object" byte (+0x10) set, the class beneath (+0xC) 80 and
its owner (+0x22) not the searching hero's: a flight only, without bit 10, so no path ends there
and a human's path does not pass it either (E08-hero-movement §3.1; E08-sea's D-46). The same
owner: the ordinary hero step (the meeting). 0x4B263F, mode 3 only (`SearchMode::Threat`: the
danger map, the threat fold): a tile of class 80 with the entrance bit, an empty Sanctuary (with
a hero on it the tile's class is 34, the other test's), is a flight only, without bit 10.

**Not read:** `hero_move_step`'s own test of a hero on a Sanctuary (the move follows the
pathfinder's path); `load_object_body`'s default for a class it does not know; the hints
(`object_popup_text`); the network messages; the computer's modes 4 and 5 beyond the two sites.

### 3.3 The census

Over the 160 shipped maps (the throwaway counter; §0's totals confirmed):

| Version | Maps | Signs / maps | Without text | Sanctuaries / maps |
|---|---|---|---|---|
| RoE | 49 | 132 / 21 | 4 | 39 / 20 |
| AB | 55 | 120 / 26 | 0 | 50 / 28 |
| SoD | 56 | 76 / 19 | 0 | 38 / 23 |

- Every Sign and Sanctuary has subclass 0 and one visitable tile. **Signs:** five pictures (220,
  46, 35, 21, 6 objects), each one tile, blocked and visitable; 58 underground; **one on water**
  (`Pandora's Box`, 134, 104, surface: reached by a boat as any entered object on water, E08-sea;
  not read further). The 4 without text lie on `Realm of Chaos` and `Realm of ChaosA` (columns
  mod 25: 16, 16, 20, 20).
- **Sanctuaries:** one picture, two tiles blocked, the entrance the right one; 18 underground; per
  map 1 (41 maps), 2 (10), 3 (14), 4 (6); no placed hero starts on one.

**Every class**, by the import's treatment:

| Kind | Classes shipped | Objects |
|---|---|---|
| typed (`codes::object_type`: every class it types) | 119 | 97 622 |
| decoration flag, untyped (scenery) | 37 | 278 559 |
| heroes (34, 70; the import's hero placements) | 2 | 284 |
| boat (8, the map's boats) | 1 | 118 |
| untyped, not scenery: §0's nine (15, 27, 36, 37, 57, 80, 83, 91, 215) | 9 | 2 290 |

- **The editor's list** (SoD's `Objects.txt`, 1 326 templates): 166 classes beside its default
  entry (class 0); every one is on a shipped map but 214. The maps add 34, 70 (the heroes'
  pictures) and 50 (the Market of Time: one object on `Titans Winter`, a template of the map's
  own). Every shipped (class, subclass) pair (heroes, monsters, artifacts not compared) is in
  the list but 50/0: 574 shipped, 611 listed.
- **Each untyped class's home:** 83, 215 (§1), 15, 27, 37 (§2), 80, 91 (here): E12; 57 and 36:
  E09 increment 8 (the town lane); 214: E20 (refused); the 37 decorations: scenery; 0, 1, 3, 40
  and from 232: to refuse (E18's O4).
- **The generated maps:** the generator's object generators (`packs/sod/rmg.toml`, 74 classes)
  hold three untyped classes, 57, 80 and 83 (no Sign, Eye, Hut, Cover, Grail or Quest Guard);
  E14's corpus (`E14-generator.md` §3.3.3): 115 Seer's Huts on 18 maps, 278 Obelisks on 20 and
  5 Sanctuaries, of 21, all blockers today (ADR-0029).

### 3.4 VCMI 1.7.5 and the wiki

VCMI 1.7.5 (`CGSignBottle::initObj` and `onHeroVisit`, `config/objects/generic.json` "sign" and
"sanctuary", `CGObjectInstance::onHeroVisit`'s Sanctuary case,
`PathfinderUtil::evaluateAccessibility`, `ObjectTemplate.cpp` `isOnVisitableFromTopList`) and the
wiki ([Sign](https://heroes.thelazy.net/index.php/Sign),
[Sanctuary](https://heroes.thelazy.net/index.php/Sanctuary), retrieved 2026-12-06) **agree** on:
the Sign shows its text, gives nothing ("do not give any bonuses") and stays; it is entered
(VCMI's `blockVisit` only for the Bottle) and not from above; the Sanctuary's visit is the one
message (VCMI's text 114), free, with no limit ("remain there indefinitely"); a hero on it is not
reached by another owner's hero (VCMI: blocked when the hero's owner is not the player; wiki:
"cannot be attacked by enemy heroes", "visited by only one hero at a time").

**Differences**, none a dispute (no new `D-`, `A-` or `MOB-1-` id):
- **The text of a Sign without one:** by column (the reading), at random (VCMI's `randsign`, the
  wiki): no rule reads a text; the client shows the original's (E08-sea §8.6's call for the
  Bottle). 4 Signs shipped.
- **An ally on a Sanctuary:** the reading and VCMI test the owner, so an ally's hero there is not
  met (GAM-TEM-003's meeting refused); the wiki names only enemies. Kept as read.
- No quirk candidate: the computer's empty visits change nothing (the Sign stays anyway, unlike
  A-27's Bottle); the record index −1 never occurs (every Sign gets a record, E08-sea §8.5).

### 3.5 The engine today

- `h3-map` parses both (`Body::Sign(Text)` for 59 and 91; 80 without a body); `codes::object_type`
  has no arm for 80 or 91: **blockers** (their tiles blocked, never visited, a step onto the
  entrance `AdventureCommandError::Visit`); no hero can stand on a Sanctuary.
- The Bottle's kind is built: `ObjectKind::Message { leaves }`, `Effect::Message`, the event
  `MessageRead { hero, object_type, anchor }` to the visitor's owner (`state.rs`, `command.rs`);
  its comment already names the Sign (`leaves` false).
- The passage (`reach.rs`, `MoveHero`): a step toward another player's hero is a battle
  (GAM-BAT-004), toward an own or an ally's a meeting (GAM-MET-001, GAM-TEM-003); no Sanctuary
  test. The search (`search/expand.rs`) holds 0x4B263F and 0x4B2842 as comments under
  `AI-STUB-23`; `computer/plan.rs` `step_off` names the Sanctuary under the same stub.
- **An untyped or unknown class** is kept as a blocker without an error (`import/mod.rs` `typed`:
  the `else` of `codes::object_type`, ADR-0016 point 4); 18 and 19 are refused (`DwellingClass`),
  214 is `Unsupported::HeroPlaceholder`; the reader's `_ => Body::None` (`parse/objects.rs`)
  reads no bytes. Of the 119 typed classes, 43 refuse an undefined subclass
  (`ImportError::Subclass`), 54 and 5 check theirs as a creature or an artifact, and 74 take any
  subclass, 63 (the Pyramid) among them: WoG's new objects are its subtypes in a 0x33 map (E35
  W13), which would import as Pyramids. HotA's classes (format 0x20, refused by the reader today,
  CT-44) and WoG's: E34's and E35's per-format tables, not read.

### 3.6 For the cut

**Rule ids proposed (`ADV-OBJ-*`):** 009 the Sign (91 → `base:sign`, subclass 0 only, entered, not
from above, `Message { leaves: false }`; `MessageRead`; the empty text the client's, by column);
010 the Sanctuary's visit (80 → `base:sanctuary`, likewise; a message event at every visit); 011
the Sanctuary's passage: a step toward a hero standing on a Sanctuary's entrance, of another
owner, is refused (no battle, no meeting) in `reach` and `MoveHero`; the computer's search the
same in every mode, an empty entrance flown over in `Threat`, a hero there not stepping off
(lifts `AI-STUB-23`'s Sanctuary half; the Quest Guard's half with §1's increment); 012 the
import's class rule: each class typed, scenery by the original's decoration flag, a hero or a
boat, else **refused** (a new `ImportError`, E18's O4; CT-60 amended: kept as a blocker, not
dropped), 57 and 36 kept as listed blockers under an E09 stub until E09 increment 8 types them;
a map import version.

**ADR points touched:** ADR-0016 point 4 (two kinds; a class without a type a blocker only as
scenery, any other refused), ADR-0015 point 4 (the refusal at the import, the import version),
ADR-0029 (the generated Sanctuaries no longer blockers; its line's Obelisk stays E09's).

**Stubs lifted:** `AI-STUB-23`'s Sanctuary half (`cross-lane`, decision 7). New: one for 57 and 36
as listed blockers (E09), unless E09 increment 8 merges first.

**Security views** (`docs/06-security.md`, the adventure map): the Sign's `MessageRead` to the
visitor's owner (the text is the map's, public with it); the Sanctuary's refusal tells the mover
nothing beyond the hero and the object it already sees on an explored tile (ADV-FOG); the import's
refusal is the host's, before any player.

**Questions for the user:**
1. An ally on a Sanctuary: (a) the owner test, an ally not met (recommended: the reading and
   VCMI); (b) the team test (an ally may meet).
2. The E09 classes when the import starts refusing: (a) 57 and 36 listed blockers with a stub
   to E09 increment 8 (recommended: E12 does not wait); (b) the refusal after E09 increment 8.
3. Where the scenery list lives: (a) adventure part data harvested from 0x63A854, as the rmg
   part's `object_decoration` (recommended: HotA and WoG differ per edition); (b) a constant
   in the import's table.
4. Unknown subclasses: (a) E12 refuses unknown classes; the (class, subclass) pairs with E18's
   per-format object lists, E34 and E35 (recommended); (b) E12 also refuses the pairs SoD's
   `Objects.txt` lacks now (every shipped pair is listed but 50/0, which would be added).

**Size:** about 3 E08-style tasks: the Sign and the Sanctuary's visit with the import (1); the
Sanctuary's passage in `reach`, `MoveHero`, the search and the step-off, `AI-STUB-23`'s half (1);
the import's class rule with the scenery data and `original_data`'s gate "no untyped class
outside scenery" (1).

## 4. The adventure inbox, sorted

Sorted 2026-12-06 (decision 1 (e)): `docs/lanes/adventure/QUEUE.md` at `master` 951a1d8, `## Inbox` to the end, 41 836 bytes, 45 notes, numbered here in its order (newest first).
Dispositions: **E12** (the family or "new"), **user** (a question below), **owner** (another lane's), **archive** (done, superseded or informational), **§5** (decision 8: measured there).

| # | Date, from | The note | Disposition | Reason |
|---|---|---|---|---|
| 1 | 12-05, town (E09 T75) | the writer's Grail and Obelisk bodies for batch TWN-8 | archive | merged (`writer.rs`: `GRAIL_OBJECT`, `OBELISK_OBJECT`); "nothing to do" |
| 2 | 12-05, map-client-sub1 (M6 T2b) | a war machine bought with 64 artifacts in the backpack; the original refuses | user | MCL-Q203 open, a quirk's class (Q1) |
| 3 | 12-05, map-client (M8 T2a) | ADR-0020's amendment accepted: the map's pictures beside the import, built `cross-lane` | owner: map-client | in its queue (M8 T2b); we review its pull request |
| 4 | 12-05, map-client (M8 T0) | M8 announced: pictures from the host, a hostile map refused whole | archive | superseded by #3 (the draft accepted) |
| 5 | 12-05, town (E09 T74) | E09 increment 8's map side `cross-lane` in our crates (part v29, import v33) | owner: town | T77b to T83 in its epic; it asks whether we cross: answered at T2 (below) |
| 6 | 12-05, map-client (M5 closure) | a hero brought into sight drawn by MCL-Q39's and -Q58's stopgap | archive | Q39 (a) built by F5 (`HeroStepped::points`, the walk stepped); Q58 is #21 |
| 7 | 12-05, adventure (E10 T17) | 20 regions only `h3-protocol`'s tests execute: the scoped coverage fails | E12: new | still open (`TRAPS.md`'s trap); a fix first; `town/capture.rs`, `town/hire.rs` the town lane's |
| 8 | 12-03, ai (E31 T4b) | the level-up's army counted (info); an ally's meeting: the computer's exchange | user | (2) is `AI-STUB-39`, a computer-only rule (Q2) |
| 9 | 12-03, map-client (M5 T9c1) | visited boxes and the Library's refusal need an event | user | MCL-Q42 open (Q3) |
| 10 | 12-02, rmg | `h3_map`'s tests about 20 of the coverage job's 46 to 56 minutes | §5 | decision 8 |
| 11 | 12-01, town (E09 T64) | the Kingdom Overview dismisses a visitor's last stack (T-33) | E12: new | fixed by construction (ADV-ARM-004); no ledger row (grep): the ledger task |
| 12 | 12-01, shared (E18 T6) | the counts audit's adventure rows; O4, an unknown class refused | E12: §3 | O4 (CT-44, -59, -60) is ADV-OBJ-012; the other rows beside the base game (Q60 (4)) |
| 13 | 12-01, map-client (M5 T6e2) | a bank's win names its strongest guard | user | MCL-Q85 open (Q3) |
| 14 | 12-01, map-client (M5 T6e1) | a guarded artifact's question names its first stack | user | MCL-Q84 open (Q3) |
| 15 | 12-01, wog (E35 T1f) | five SoD adventure bugs ERA fixes: checked, flagged or in the ledger | E12: new | WOG-Q5 (2): "now", before E35 increment 3; no ledger row (grep) |
| 16 | 11-30, battle | the user: quick battles a faithful quirk; the defender's split E31's | owner: ai | in the ai lane's inbox already; nothing of ours |
| 17 | 11-30, battle | the writer's tile pictures beyond dirt, grass and water | archive | done: every terrain's interior pictures since E08 T10a (`Terrain::interior_view`) |
| 18 | 11-30, ai (E31 T2j) | the computer's fog, a flyer's guard at the walk's end, the free Door | user | `AI-STUB-24`, `-25` (epic E08, closed) wait on it (Q2) |
| 19 | 11-27, map-client (M5 T4c) | the facts audit: MCL-Q61, -62, -63, -65, -69 | user | Q61, Q65 M6 T3's `cross-lane`; Q62's Sign and Seer texts E12; rest Q3 |
| 20 | 11-26, map-client (M5 T4b) | a mark-only visit, an object's own text, an added artifact's place | user | MCL-Q59 open; `SRV-STUB-4`, `-7` (Q3) |
| 21 | 11-26, map-client (M5 T3b) | a hero's facing in the state and the view | user | MCL-Q58 open (Q3) |
| 22 | 11-25, town (E09 T53) | increment 6's `cross-lane` plans in our paths (T57 to T59b) | archive | done: E09 increment 6 closed 2026-12-01 |
| 23 | 11-24, ai (E31 T1b) | the computer's rows 3 to 7 and 9; a team's meeting; two loader crashes | user | rows Q2; the meeting D-82; the crashes ADV-QST-012's (not yet in §1.6) |
| 24 | 11-24, map-client (M5 T0) | the engine the only authority: Pandora's record, a mine's production, texts | user | Q54, Q55 answered (a), unbuilt (`SRV-STUB-10`); Q53 built (Q3) |
| 25 | 11-23, map-client (M4 T6) | a hero into sight, a mine's production, the seven days' warnings | archive | Q53 built (M5 T11b); the seven days E10 T4's (`DaysLeft`, told); Q55 is #24 |
| 26 | 11-21, map-client (M4 T5b2) | an abandoned mine's resource at its flag | user | MCL-Q48 open (Q3) |
| 27 | 11-21, client (E27 M4 T6) | a `Replay` returning the state; a wording; two comments; humans after a load | E12: new | all open (grep; `HandOver` only clears a flag); (4) a seam: its checkpoint |
| 28 | 11-21, map-client (M4 T4c2) | another player's hero taking an object from beside | user | MCL-Q46 open (Q3) |
| 29 | 11-20, map-client (M4 T4c) | other players' points; a step seen by one end | user | MCL-Q43, -Q44 open (Q3) |
| 30 | 11-20, map-client (M4 T4b1) | a choice's and an offer's parts; a once-per-hero refusal | user | MCL-Q41, -Q42 open; `SRV-STUB-5` (Q3) |
| 31 | 11-19, map-client (M4 T4a1) | each step's points; the week's name; the seven days | user | Q39 (a) built (F5), the seven days (E10); MCL-Q40 open (Q3) |
| 32 | 11-19, town (E09 T41) | the services renumbered; GAM-BAT-003, ADV-VIS-008 played by TWN-4 | E12: new | both still `implemented`: `verified` in the ledger task; (1) informational |
| 33 | 11-19, map-client (M4 T3b2) | the cursor's facts, a bank's guards; no Seer or Guard in the views | user | MCL-Q37 open (Q3); the quests typed by §1 (ADV-QST-012) |
| 34 | 11-19, map-client (M4 T3b1) | a hero's morale, luck and "can move" in its view | user | morale, luck MCL-Q65 (M6 T3); "can move" MCL-Q36 open (Q3) |
| 35 | 11-19, map-client (M4 T3a) | the identity withdrawn; a random artifact's, dwelling's drawn type; MCL-Q21 | archive | superseded by #3 (a random object's picture as it became); Q21 answered |
| 36 | 11-12, client (E17 M7 T4) | the harness check's growth: offers, a guarded pile, level 1 | E12: MOB-1 | the user: "when a batch needs it"; MOB-1 is the lane's next |
| 37 | 11-09, server (E16 M5 T3c2) | the fold's gaps `SRV-STUB-4` to `-11`, each an event field of ours | user | SRV-Q26, -Q27 decided; the stubs open (grep) (Q3) |
| 38 | 11-09, E08 T104 | the gates' pairing 91.6 % of the XL build | §5 | decision 8 |
| 39 | 11-06, town (E09 T8c2) | Visions' parameters in the town part; the popups | E12: §2 | ADV-INF-005, -009; §2.6 Q6 (the move to the core) |
| 40 | 11-03, E08 T87 | the month's walk's tile test | §5 | decision 8 |
| 41 | 10-23, E08 T42 | a flyer's or water walker's reach 1.9 times a walker's | §5 | decision 8 |
| 42 | 10-22, battle (E23 T4c) | the neutral seat may call the battle AI | archive | built: `h3_sim::computer` plays an unowned side by `h3_battle_ai::choose` |
| 43 | 10-22, ADV-Q20 | A-13: flights over the unexplored | archive | decided (ADV-Q63: `ADV-QUIRK-15` fix-optional), built E08 T142b; ADV-GAR-004 `verified` |
| 44 | 10-20, E08 T24a2b1 | levels at load: prisoners, random heroes, map-wide experience | archive | built E08 T141a, E09 T37b (GAM-SET-002); a banned skill D-18's (ADV-Q15) |
| 45 | 10-20, E08 T22b | a computer's side always fights loose | user | a computer-only rule beside `ADV-QUIRK-8` (Q2) |

**Two notes came after the sort** (merged from `master` cb730cd, 2026-12-06, at the inbox's top;
numbered on, so the numbers above stay 951a1d8's order):

| # | Date, from | The note | Disposition | Reason |
|---|---|---|---|---|
| 46 | 12-06, map-client (E24 M8 T2b1) | `h3_map::pictures` beside the import; a class taken out of the static objects goes into `import::in_static_layer` | E12: §3 | ADV-OBJ-012's class rule keeps that predicate in step (the pairing tests, `original_data`'s check) |
| 47 | 12-06, town (E09 T76) | core ruleset hash v55, pack format v54, `QuirkFlag(83)`; our replays re-recorded | archive | informational; the lane HANDOFF's versions follow it |

**Counts** (47 notes): E12 9 (§2 1, §3 2, MOB-1 1, new 5: two fixes #7, #27; a ledger task #11,
#15, #32 with Q1's row); user 20 (Q1 1, Q2 4, Q3 15); owner 3; archive 11; §5 4.

### 4.1 Questions for the user

1. **#2, MCL-Q203:** the engine sells a War Machine Factory's machine to a hero with 64 artifacts
   in its backpack; the original refuses (GENRLTXT 327), though the machine takes its own
   position. (a) the engine's rule, a ledger row (harmless: the backpack is untouched); (b) the
   original's refusal (a `HireError` of its own); (c) (b) under `faithful` only. **Recommended
   (a)**, as MCL-Q203: no recording reaches 64.
2. **#8, #18, #23, #45, the original computer's own rules on the map** (E31 decision 2: the owning
   lane decides each, keyed on `human`; the policy plays as a human meanwhile): the fog (row 9:
   one step into the unexplored with a town, none without) and a flyer's guard met only at its
   walk's end (`AI-STUB-24`); the free Dimension Door (row 4, `AI-STUB-25`); a boat from afar at
   another's or an unowned Shipyard (row 3); the Castle Gate's jump and the Black Market's price
   (rows 5, 7, with the town lane); the patrol radius kept (row 6, `AI-STUB-5`); the exchange with
   an ally's hero (`AI-STUB-39`; a human gives gifts only, D-82); a computer's side always loose
   (beside `ADV-QUIRK-8`); an explorer's 50 points (not read). (a) each copied as the original's,
   a computer-only rule and a faithful configuration entry (as the user took E31 T1b's battle rows
   1 and 2), built as one E12 increment after the families, rows 5 and 7 by the town lane,
   `AI-STUB-24` and `-25` (epic E08, closed) re-pointed to E12; (b) decided row by row at T2,
   built outside E12; (c) none copied: every player under the human's rules, each asymmetry a
   ledger row, the stubs closed. **Recommended (a)**: E31's faithful port needs them, and they
   are engine rules (E31 decision 2), not the behaviour E12 decision 1 leaves out.
3. **#9, #13, #14, #19 to #21, #24, #26, #28 to #31, #33, #34, #37, the facts the map client asks
   of the engine:** open with the user, MCL-Q36 ("can move"), -Q37, -Q40 to -Q44, -Q46, -Q48,
   -Q58, -Q59, -Q62 (beyond E12's objects), -Q63, -Q69, -Q84, -Q85; answered (a) but unbuilt,
   MCL-Q54 (Pandora's record) and -Q55 (a mine's production); the fold's `SRV-STUB-4` to `-11`.
   (a) the map-client lane builds each `cross-lane` in our crates when its milestone needs it,
   after its question's answer (as M5 T11b built MCL-Q53 and M6 T3 builds Q61, Q65, Q66), the
   notes handed to its inbox as one list; E12 builds only its objects' facts (the Seer's and the
   Sign's texts, the quests' views); (b) E12 takes them as one increment after the families, the
   open questions asked at T2; (c) kept here for a later adventure task. **Recommended (a)**: the
   client knows when it draws each fact, the user set that pattern at M6 T0, and E12 stays on the
   map's objects; (c) keeps the queue over its aim.

### 4.2 For T2

- **To `QUEUE-ARCHIVE.md`** (verbatim): the ten archive notes (#1, #4, #6, #17, #22, #25, #35,
  #42 to #44); #3 and #16 (their lanes hold them); #5 once answered; the E12 and §5 notes (#7,
  #10 to #12, #15, #27, #32, #36, #38 to #41) once the cut places each in the epic; the user's
  notes once answered (Q1 #2; Q2 four; Q3 fifteen).
- **To other inboxes:** the town: the answer to #5 (E12's class refusal, 57 and 36 per §3.6 Q2;
  our import versions after its v33, by merge order), #7's two modules if their tests go
  `cross-lane`, Q2's rows 5 and 7 under (a); the map-client: under Q3 (a) one note listing the
  ids (their details stay in `docs/OPEN-QUESTIONS.md`), and Q1's answer; the ai: Q2's answer
  (`AI-STUB-5`, `-24`, `-25`, `-39`). #12's other rows: one line in the lane's `TRAPS.md` (a
  change to a file a CT row names fixes the row; E18 §2). #23's two crashes (a 49th Seer's Hut
  divides by zero; a creature quest's counts read without a length test) join ADV-QST-012.
- **The queue after:** the header and T2's tasks (3.3 KB today) and the archive's pointer: about
  4 to 6 KB with every note gone (the recommended answers), within the 15 KB aim; under Q3 (c)
  the fifteen fact notes (13.1 KB) stay: about 18 KB, over it.

## 5. The performance notes, measured

Measured 2026-12-06 on `master` 951a1d8's code in the sandbox: `cargo xtask bench-check --workload <w>` (each inside its gate, the change against its baseline in brackets), `callgrind_annotate --inclusive=no|yes`; the query and landing counts from three more callgrind runs of the same `h3 adventure bench` commands with `--separate-callers` (the counted queries apart from the agent's identical listing). **Fix:** an E12 task whose gate is the workload's baseline re-set down; **close:** the note archived with these numbers.

### 5.1 #38, the gates' pairing (E08 T104, decision 285; 11-09)

Claim: `pair_gates` 91.6 % of `build-gates-xl-144` (898.7 M of 981.3 M Ir; two builds of 8 116 gates, about 17 M visits a build at 26 Ir).

| Workload | Total Ir | `channels::build` (`pair_gates` inlined) self / incl. |
|---|---|---|
| build-gates-xl-144 | 981 516 379 (+0.03 %) | 877.2 M (89.4 %) / 898.7 M (91.6 %) |

**Moved:** nothing (the inclusive count is the note's to the instruction; 27 ms a build here). The shipped maps hold 602 gates on 98 maps (`E08-teleporters.md` §0, about 6 a map): a few thousand Ir of a build's 41 M. **Levers:** (a) a compacted list of the unpaired entries drops the 16.5 M visits to paired entries of the 32.9 M (about 7 of the 53 Ir a paired and an unpaired visit cost together, estimated): about 15 % of the workload, more only if the tighter loop vectorizes (T104's two rewrites of the loop measured +27 % and +44 %); (b) design §18's row band: most of the pairing on this map (each partner straight below), a second structure, the walk order's tie kept. **Close:** the cost exists only on the crafted worst case; the workload stays its guard.

### 5.2 #40, the month's walk's tile test (E08 T87, decision 230; 11-03)

Claim: 12.7 M Ir a creature month's start (T86b2: the loop 49 %, `event_at` 15 %, the draws 13 %, `live` 7 %); test the tile from the static map's flags, without an event lookup per tile.

| Workload | Total Ir (3 starts) | `start_month` self / incl. |
|---|---|---|
| month-start-xl-144 | 36 285 407 (±0) | 22.8 M (62.8 %) / 34.7 M (95.6 %) |

Inside it: the draws 4.96 M (13.7 %), `Occupancy::live` 2.75 M (7.6 %), the 608 monsters' `add_object` 2.58 M (7.1 %) and viewers 1.63 M (4.5 %). **Moved:** F5 (951a1d8) inlined `event_at`, whose bit per tile (`events_at`, T62b2) is already the static test: −5.7 % on `master` before it; 12.1 M a start (0.7 ms here). Almost every land tile is free on this map (about 38 000 draws a start of 39 000 land tiles), so flags skip little: the lever is the loop's own 183 Ir a tile, half of it at best, about 30 % of the workload; the draws, adds and views (25 %) are the rule's. **Close:** 12.1 M Ir once a creature month (4 months of 10) costs what about 80 walker queries do (§5.3).

### 5.3 #41, a flyer's or water walker's reach (E08 T42, T75a, T75b; 10-23)

Claim: a lifted query 279 k Ir against a walker's 148 k (1.9 times); the duel's play +56 % a step; `expand_layered` 52 % of the sea's play; a boat's query 2.29 M Ir, 8.7 % in `Search::landed` (`day_points` at every landing).

| Workload | Total Ir | Lever self / incl. |
|---|---|---|
| reach-xl-144 | 449 320 838 (+1.01 %) | the walkers' search, for comparison |
| reach-lifted-xl-144 | 1 146 223 475 (−0.19 %) | `expand_layered` 290.9 M / 1 035.4 M (90.3 %); `passage` in it 609.3 M (53.2 %) |
| random-play-duel-36 | 1 388 798 151 (+0.02 %) | `expand_layered` 270.0 M / 898.1 M (64.7 %) |
| random-play-sea-36 | 2 971 080 320 (+0.78 %) | `expand_layered` 452.8 M / 1 561.0 M (52.5 %); `day_points` 30.8 M (1.0 %) |
| reach-sea-xl-144 | 5 342 558 874 (+0.65 %) | `landed` 61.2 M / 443.2 M (8.3 %); `day_points` 382.0 M (7.2 %) |

**Moved:** T142b's faithful flight over the unexplored (+43 % nodes) widened the gap: a lifted query 394.2 k Ir against a walker's 154.5 k (2.55 times; 2 908 queries each), from 1.31 times the nodes (268 661 pops against 204 531) at 1.94 times the Ir a node (4 266 against 2 197): the walker's loop tests its steps inline, the layered loop asks the generic `AdventureState::passage` (about 290 Ir a call) at each of its eight steps. A boat's query 2.47 M (2 160 queries); `day_points` runs 99 216 times, 46 a query, 3 850 Ir each. The duel's +56 % a step was not re-measured (it needs the duel without its lifted heroes). **Levers:** (a) the landing's points once a query (a `OnceCell` in `Search`, the week's land points with them): −374 M, **−7.0 %** of reach-sea-xl-144, −1.0 % of random-play-sea-36; (b) the layered step's common case (an explored free land tile; plain water for a flight) inline as the walker's, `passage` for the rest, the ties' order kept: not measured; at 1.5 times a walker's node, about −20 % of reach-lifted-xl-144, −15 % of random-play-duel-36, −12 % of random-play-sea-36. **Fix** both: (a) one small task; (b) the largest single cost of random play with a flyer, the RL's hot path: one tuning task (AGENTS.md's loop rule), the replays unchanged (the same reach and paths).

### 5.4 #10, `h3_map`'s tests in CI's coverage job (the rmg lane; 12-02)

Claim: `h3_map`'s binary the coverage job's largest, 1 168.8 to 1 284.3 s of its 46 to 56 minutes; ours when the job nears its 60.

| `master` run, job | Duration | `h3_map`'s tests |
|---|---|---|
| 47443452385 (1d3d636, 12-04, the last whose coverage ran them), coverage 145449463785 | 48.7 min, the step 2 882.0 s | 1 335.0 s instrumented: 46 % of the step |
| 47635795526 (951a1d8), coverage 146038816096 | 14.3 min, the step 822.7 s | not run |
| the same run, gates 146038816070 | 12.6 min, `test` 656.7 s | 70.9 s uninstrumented (278 tests): 11 % of `test` |

**Moved:** `shared` b69cf87 (#1430, 12-05) gives coverage only the logic crates and the `coverage_tests` adapters (`xtask/src/coverage.rs`' `covered_packages`); `h3-map`, an adapter, runs in `gates`' `test-rest` (`docs/05-testing.md`, "Each code state once"). Coverage's largest is now `h3_pack_rmg`'s 349.1 s (42 % of the step, the rmg lane's). **Close:** the job takes 14 of its 60 minutes and the binary is out of it; no lever left to us.

### 5.5 For the cut

- #38: closed with §5.1's numbers; to the archive; `build-gates-xl-144` stays the guard.
- #40: closed with §5.2's numbers; to the archive.
- #41: (a) one task beside any reach task: `Search::landed`'s points once a query, reach-sea-xl-144 re-set down (−7 %); (b) one tuning task after the families: reach-lifted-xl-144, random-play-duel-36 and random-play-sea-36 re-set down.
- #10: closed: nothing to build; to the archive.

## 6. Synthesis

Written by the runner from §1 to §5 (each family's "For the cut"); the questions are ADV-Q70
(`docs/OPEN-QUESTIONS.md`), asked at T2.

### 6.1 In short

- **The quests (§1)** are per object, not per player: any player's hero that meets the mission at
  a visit completes it for everyone, the price taken before the reward (a reward the hero cannot
  take is lost). The deadline makes a Seer empty and a Quest Guard a wall (none shipped). Defeat
  missions record the colour that beat the named monster or hero in a battle with a human side.
  The reward is E08's one-part reward record, with its limits. About 8 tasks.
- **The information objects and spells (§2):** the Hut of the Magi shows every Eye on the map
  (radius 10, the visitor's team, every visit); the Eye itself only talks; the Cover of Darkness
  hides radius 20 from every other team at every visit, the owned objects re-revealing (the
  Necropolis building's rule, built). Visions and Disguise are day levels that change what the
  popups and the hero quick view show; View Earth and View Air are a one-shot world view that
  changes no explored tile. Mostly projection rules: every one is a `docs/06-security.md` view.
  About 7 tasks, the hero quick view's level 1 (needed by Disguise) among them.
- **The Sign, the Sanctuary, every class (§3):** both objects are entered and only talk; the
  Sanctuary's protection is the passage's (another owner's hero never reaches a hero standing
  on it, allies included). Exactly the nine classes of §0 are untyped (none missed); refusing
  unknown classes refuses no shipped map; the scenery rule is the original's decoration flag
  (114 to 161, 165 to 211); CT-60 is mis-described (kept as a blocker, not dropped); WoG's
  class-63 objects would import as Pyramids today (E35's). About 3 tasks.
- **The inbox (§4):** 45 notes: 8 for E12, 20 behind three user decisions, 3 to their owners, 10
  to the archive, 4 performance notes (§5). With the recommended answers the queue drops to
  about 5 KB.
- **The performance notes (§5):** three closed with their numbers (the gates' pairing, a
  crafted map's cost; the month's walk, little to gain; `h3_map`'s CI time, gone from the
  coverage job since #1430); one to fix, the lifted reach (now 2.55 times a walker's query): the
  landing's day points once a query (−7 % on `reach-sea-xl-144`, beside any reach task) and a
  tuning task on the layered search (estimated −15 to −20 %).

### 6.2 Disputes, quirk candidates and batch MOB-1

| Id | Point | Sources | Recommended | Row |
|---|---|---|---|---|
| D-95 | an artifact mission met by a part inside an assembled combination | reading: not seen, not taken; VCMI: counted and disassembled; wiki silent | the reading | MOB-1-1 |
| A-68 | a creatures mission takes the hero's last stack | reading; VCMI calls it an original bug | `exploit-fix`, VCMI's keep-one rule (the engine never leaves a hero armyless) | MOB-1-2 (the armyless hero after) |
| A-69 | a battle with no human side records no defeat | reading; HotA fixed it; VCMI records | `fix-optional`, faithful on | — |
| D-96 | the Eye of the Magi entered, not visited from beside | reading (the class table); VCMI from beside | the reading | MOB-1-3 |
| D-97 | Disguise shown to the owner's allies too | reading (no viewer test); VCMI, wiki: enemies only | the reading | MOB-1-4 |
| A-70 | Visions' monster answer ignores Easy's Diplomacy +1 that the visit gives | reading | `fix-optional`, faithful on | MOB-1-5 |
| A-71 | Disguise's best-type loop does not skip an empty slot | reading; never changes the result | `preserve`, no flag | — |
| D-98 | a human's flight over another owner's hero on a Sanctuary (T8b) | reading: no path over it (D-46's mechanics); E12 T8a: a flight passes | T8a's rule until the row (decision 42) | MOB-1-7 |
| A-72 | Disguise shown to its owner too (T10, row 4's control) | the original (MOB-1-4: the owner's quick view disguised); the survey's ADV-FOG-006 keeps the owner's view true | increment 3's checkpoint | MOB-1-4 (played) |
| A-73 | the world view draws an abandoned mine (53.7) with the wood pile's symbol: its subclass 7 + 5 is `VWsymbol.def`'s frame 12 (T34a) | reading (`view_world_symbol` 0x5F80E0, the tile's subclass +0x22) | a kind of its own, the client draws the original's picture (E12 decision 75, `ADV-QUIRK-87`) | — |
| D-99 | a hero (34) or an empty boat (8) on an entrance hides the object's world view symbol: the tile's class is the hero's or the boat's (T34a) | reading (`view_world_symbol` reads +0x1E, not `tile_object_class` 0x4FCBD0); VCMI's `ViewMechanics` lists the objects themselves, both shown | a `fix-optional` quirk, `ADV-QUIRK-88` (E12 decision 79, T35): the reading under `faithful`, both shown under `strict-fixed` | — |

**A-74 to A-80** (E12 T36a, T36b: the original computer's own map rules; readings, no batch; each
in design note `E12-design.md` §55 to §63), closed by the user at ADV-Q76 (2026-12-21): A-74 a
computer's step tests no fog (`ADV-QUIRK-89`, `fix-optional`); A-75 its flyer's guard met only where
the flight is to end (`FlyTo`, under `ADV-QUIRK-72`); A-76 a step not paid in mid-flight
(`ADV-QUIRK-91`, `exploit-fix`); A-77 its Dimension Door free of points (`ADV-QUIRK-92`,
AI-QUIRK-1's flag); A-78 a patrol kept past a defeat (`ADV-QUIRK-93`, `preserve`); A-79 its exchange
with an ally's hero (`ADV-QUIRK-90`, `fix-optional`); A-80 its side always loose (`ADV-QUIRK-92`).

**A-87** (E12 T46; a reading, no batch; survey `E09-hero-buildings.md` §8.5): in a hot seat the
exchange opens the creature dialog over a team-mate's stack too, so the acting player may dismiss it
or, a specialist's, upgrade it at its own price; refused by the engine as every change of an ally's
hero (`AllyHero`, GAM-TEM-003), the original's rule in every other game type and VCMI's.

**Batch MOB-1** (decision 6: only the disputes): rows 1 to 5 above, on the capture harness
(`docs/experiments/README.md`), with the harness check's growth the client lane offered (§4 #36:
offers, a guarded pile, the underground) if a row needs it. Each row decides its increment's
rule: rows 1, 2 the quests', 3 to 5 the information objects'.

**At T2** (E12 decisions 11 to 17, 22): the batch runs beside the build (T10), each rule built on
its row's recommended side meanwhile; **row 6** added: an ally's hero steps toward a hero standing
on a Sanctuary's entrance (the owner test as read and in VCMI: refused, no meeting; the team test:
they meet), deciding ADV-OBJ-011 in increment 1. A-69 is always fixed (no row); D-97's row decides
whether a `fix-optional` quirk exists (decision 16).

**At T8b** (2026-12-08, E12 decision 42, ADV-Q72): **D-98**, a flight over another owner's hero
on a Sanctuary. The reading (§3.2, and the search as ported at T8b): the tile a flight only,
without a place, the hero's stop (class 34) with no flying copy, so its stop node is a leaf in the
human's mouse search (mode 0) and the computer's modes 1 and 2, gone past from mode 3 for an
enemy's, never for an ally's (`pathfinder_pass_through`'s case 34): no human path over it, as
D-46's water objects (E08-sea §15, §16, confirmed). E12 T8a's rule (design note §3): a flight
passes over it for every player (`MoveHero`, the reach). The engine keeps T8a's rule; **row 7**
added: a human's flyer beside an enemy hero standing on a Sanctuary's entrance, the tile beyond
reachable only over it (the reading: no path over it, the plain arrow beyond; T8a: a path over
it), deciding ADV-OBJ-011's flyer half in increment 1.

**At T10** (2026-12-08, E12 T10): batch MOB-1 played whole by the capture harness (Complete 4.0
`Heroes3.exe` under Wine without HD, hot seat; `experiments/results/E12-batch-MOB-1a.md` to
`-1e.md`, stamps `88ec4a5a`, `6a7078f2`, `a1dac5ad`, `3739e764`, `1dcff47c`). **Every row went the
reading's way:** row 1 (D-95) the part inside an assembled Admiral's Hat not seen (the progress
text, nothing taken; a loose Sea Captain's Hat completes); row 2 (A-68) the whole army taken, the
armyless hero moves (the day's top land points, 2000) and a monster's attack is a defeat at once
(GENRLTXT 309, no battle): the ledger's original side of decision 12's fix; row 3 (D-96) the Eye
entered (the hero on its tile); row 4 (D-97) an ally sees the Disguise (Advanced: every stack as
the army's best type, counts 0), so decision 16's `fix-optional` quirk exists; row 5 (A-70)
Visions' answer counts Diplomacy but not Easy's +1 that the visit adds; row 6 an ally's hero not
met (the owner test stays); row 7 (D-98) no human flight over an enemy hero on a Sanctuary (E12
decision 43: refused for everyone, ADV-OBJ-011 amended and `verified`). **New: A-72** (row 4's
control): the disguised hero's **owner** sees the disguise too (no viewer test at all); the
survey's "the owner keeps its true army" (ADV-FOG-006) is then the engine's choice, not the
original's: for increment 3's design note and checkpoint. No row needed the harness check's
growth (§4 #36); the harness gained a Seer's texts (`seer_record`) and a quick view's army
(`popup:army`).

### 6.3 What the build touches

- **ADRs:** ADR-0015 point 4 (the import: refusals, each increment's map import version);
  ADR-0016 points 1 (per-object state: the quests, the colours' bits, the defeat records), 4
  (the new kinds: entered, from beside, a guard until removed, a Hut's map-wide target; a class
  without a type only as scenery), 5 (a visit that hides), 6 (the quest log, the views, the
  one-shot world view); ADR-0017 points 2 (viewers), 6 (the quest's question and the army
  dialog as pending decisions), 10 (the take and reward by outcome), 11 (the battle's result
  feeds the defeat records); ADR-0013 (the day's spell levels); ADR-0029 (the generated
  Sanctuaries and Seer's Huts no longer blockers).
- **Stubs lifted:** `ADV-STUB-19`; `AI-STUB-10`, `-20` (the Seer's Hut, the Hut of the Magi),
  `-23` (the Sanctuary, the Quest Guard), `cross-lane` (decision 7); `TWN-STUB-13` with the town
  lane. New: one for the Obelisk and the Grail as listed blockers (E09 increment 8), unless it
  merges first. `AI-STUB-24` and `-25` still name the closed E08 (§4 Q2).
- **Security** (`docs/06-security.md`, the adventure map): the quest log and the visit's texts
  the visitor's owner's; the Hut's and the Cover's disks into and out of a team's explored layer;
  Visions' and Disguise's changes to what each viewer sees of another's heroes, monsters, towns
  and garrisons; the world view's one-shot facts; the Sanctuary's refusal telling nothing new.
- **Other lanes:** the town (the Visions data to the core, a town part version; `TWN-STUB-13`;
  57 and 36's refusal; the coverage regions in its two modules), the ai (three stubs, §4 Q2's
  rows), the map client (§4 Q3's facts; the Seer's and Sign's texts, the quest log, the quick
  view), the server (each increment's protocol version for the new commands and events).

### 6.4 The questions for T2 (ADV-Q70)

The cut itself (§7), then the families' (each with the recommended answer first):

1. The cut: the order and sizes of §7 (recommended), or the quests first.
2. Batch MOB-1: beside the build, the engine on the recommended side meanwhile (recommended), or
   before the increments that need it.
3. §1.6 Q1, A-68: VCMI's keep-one rule always (`exploit-fix`); the original's; `fix-optional`.
4. §1.6 Q2, D-95: the part must be loose; VCMI's disassembly.
5. §1.6 Q3, A-69: `fix-optional`, faithful on; always fixed.
6. §2.6 Q1, D-96: the Eye entered; VCMI's from beside.
7. §2.6 Q2, D-97: Disguise to allies too; enemies only.
8. §2.6 Q3, A-70: `fix-optional`, faithful on; always the visit's answer.
9. §2.6 Q4, Visions' monster view: any own hero in reach; a selected hero in the state.
10. §2.6 Q5, View Earth and Air: a one-shot event; a memory until the new day.
11. §2.6 Q6, Visions' data: moved to the core with the town lane; read from the town part.
12. §2.6 Q7, the hero quick view's level 1: in E12 with Disguise; later.
13. §3.6 Q1, an ally on a Sanctuary: the owner test (not met); the team test.
14. §3.6 Q2, the Obelisk and the Grail: listed blockers with a stub to E09; the refusal after E09
    increment 8.
15. §3.6 Q3, the scenery list: adventure part data from 0x63A854; a constant in the import.
16. §3.6 Q4, unknown subclasses: classes now, pairs with E18's per-format lists; pairs now too.
17. §4.1 Q1, MCL-Q203: the engine's rule and a ledger row; the original's refusal; under
    `faithful` only.
18. §4.1 Q2, the original computer's own map rules: one E12 increment, computer-only and
    faithful; row by row at T2, built elsewhere; none.
19. §4.1 Q3, the map client's facts: built by the map-client lane `cross-lane` when it needs them;
    one E12 increment; kept here.
20. §5.5 #41: (a) beside increment 1's reach task and (b) a tuning task at the end (recommended);
    (b) closed with its numbers.

Left to the increments' checkpoints, not T2: §4 #27 (4), humans changed after a load (a seam);
which of §1.6's import refusals are refused or kept impossible (ADV-QST-012, with §4 #23's two
loader crashes).

## 7. The proposed cut

Four increments, each as E08's and E10's (decision 6: drafts and a design note, the user's
acceptance, the build in rounds, an audit), the smallest first so the import's class rule, which
every later increment extends, lands before the large families; sizes in E08-style tasks.

| Increment | Scope | Tasks | Lifts | MOB-1 |
|---|---|---|---|---|
| 1. The class rule, the Sign and the Sanctuary | §3 (ADV-OBJ-009 to -012); §5 #41 (a) in the Sanctuary's passage task; §4's small fixes: #7 (the coverage regions, the town's two modules `cross-lane`), the ledger task (#11, #15, #32, MCL-Q203's row) | 5 | `AI-STUB-23` (Sanctuary) | — |
| 2. The quests | §1 (ADV-QST-001 to -013, with #23's two loader crashes) | 8 | `AI-STUB-20` (Seer), `-23` (Quest Guard) | rows 1, 2 |
| 3. The information objects and the four spells | §2 (ADV-INF-001 to -013), §4 #39 (Visions' data) | 7 | `ADV-STUB-19`, `AI-STUB-10`, `-20` (Hut), `TWN-STUB-13` | rows 3 to 5 |
| 4. The computer's map rules and the close | §4 Q2's rows (if (a); rows 5 and 7 the town lane's), §5 #41 (b), the audit of E12's exit criteria | 6 | `AI-STUB-5`, `-24`, `-25`, `-39` (by Q2) | — |

About 26 tasks. **Alternatives:** the quests first (the most objects: 265 Seer's Huts on 66 maps, 114 Quest
Guards on 31, and every generated map's Seers), then increment 1's scope; or the information objects before the quests
(ADV-STUB-19 has waited since E08). **Exit:** increment 3 or 4 meets exit criterion 1
(`original_data`'s census shows no untyped class outside scenery but the listed 57 and 36, or none
once E09 increment 8 merged). Each increment's design note goes to `E12-design.md`, its records to
`E12-log.md`, its checkpoint question from ADV-Q71.
