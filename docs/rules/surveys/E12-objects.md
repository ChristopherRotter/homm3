# E12 map objects survey (E12 T1)

E12's one survey (E12 decisions 1, 4, 5, 8): every family of the epic's scope, read from
`Heroes3.exe` (the Complete edition, SHA-256 `aac39e8c…`) with `scripts/exe.py`, compared with the
wiki and VCMI 1.7.5, with a census of the 160 shipped maps (`h3_map::read`; the 160th file of
`maps.tar` is `Tutorial.tut`) and of the generated maps where a family has one. Each family was read
by one narrow sub-agent (decision 5); the runner wrote the synthesis (§6) and the proposed cut (§7)
for T2. Addresses and names: `docs/exe/map.toml`; record layouts: `docs/exe/structs.toml`. Ids:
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

## 3. The Sign, the Sanctuary and every class left

## 4. The adventure inbox, sorted

## 5. The performance notes, measured

## 6. Synthesis

## 7. The proposed cut
