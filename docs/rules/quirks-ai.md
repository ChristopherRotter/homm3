# Quirks ledger: ai lane

Known differences between the original's computer player (GOG Complete's `Heroes3.exe`, SoD's code; E31) and a clean design, in the rules and values of `h3_game::computer` (`CPU-` rules, `docs/rules/catalog/computer.toml`). Classes, the decision guide and profiles are in `docs/04-rules-and-sources.md` §4; the entry template in `docs/rules/quirks-ledger.md` (the battle lane's ledger). Ids are `AI-QUIRK-<n>` (`docs/08-work-process.md`, "Lanes").

**Where the candidates come from**: the survey `docs/rules/surveys/E31-computer-player.md` §5.5 classifies the 62 quirk candidates of the reading (the user at the checkpoint, AI-Q31). This ledger takes them as their ports land:

- **slip** (36): a value or choice of the computer's own that reads a wrong record, argument or test, or computes a slip, and changes only the computer's choices. All of them sit behind **AI-QUIRK-1** (`quirk.computer.original_ai_slips`, fix-optional: kept in `faithful`, valued as the rule in `strict-fixed`; the ADR draft's point 10, as BAT-QUIRK-25 for battle). Its entry below lists each slip as it is built (since E31 T4d1a), each confirmed by a blind re-read of its deciding addresses before it is built (Q30), with its test.
- **state** (6): the lane that owns the rule enters its own entry when it builds the rule (survey §5.3; the battle, adventure and town lanes' inboxes).
- **exploit-fix** (5, then #81 to #83 found by the ports): a crash or a corrupted state, never reproduced. The ones in the computer's own code are below; the map loader's two (§5.5 #54, a 49th Seer's Hut divides by zero at the load; #60, a creature quest's counts read without a length test) are the adventure lane's reader's refusals, in its inbox (E31 T1b).
- **none** (13) and **fixed** (2: #36 and #55, the Seer's luck reward valued as luck in every profile): ported as read, or as the rule, without an entry.

## Entries

### AI-QUIRK-1 — The original computer's slips in its own values and choices (E31 T1b; survey §5.5)
- Class: fix-optional (ADR-0030 point 10, AI-Q31: one flag for every slip, as BAT-QUIRK-25 for battle)
- Context / rules affected: computer, its values and choices only (`CPU-` rules; `h3_game::computer`, and the search's in `h3_adventure::search`); never a rule's outcome
- Original behavior: where a value or choice of its own reads a wrong record, argument or test, or computes a slip (a 32-bit wrap, a wrong constant), the computer keeps it: the survey's 49 rows of class `slip` (§5.5), each as read in `faithful`.
- Intended/expected behavior: each value or choice as the rule it values (`strict-fixed`): the "without the flag" side of each slip below.
- Impact: gameplay-altering (the computer player's choices)
- Community status: unknown
- Sources: code reading (survey §5.5; each slip confirmed by a blind re-read of its deciding addresses before it is built, Q30)
- Flag: `quirk.computer.original_ai_slips` (registry position 80, `h3_content::ORIGINAL_COMPUTER_SLIPS`; registered at E31 T4d1a, `shared/e31-t4d1a`). Built (E31 T4d1a, the values' first nine; blind-confirmed by a fresh reader of the disassembly, the main session comparing): #3, the Fountain and the Idol of Fortune as their bare fractions, always 0 (`ai_object_value`'s cases at 0x52894F and 0x528B13; without the flag the Fountain's week's luck where its player knows it, else one, and the Idol's day's morale or luck, times the hero's strength; CPU-OBJ-010), with E23's slip 12 in the computer's own calls of `ai_morale_change_value` 0x435850 (a rise from below 0 valued as one across 0; without the flag the points it crosses; CPU-OBJ-002, CPU-ART-003); #4, the luck clamp's start replaced by 3 less the luck (0x527DB6; without the flag the change capped at 3 less the luck; CPU-OBJ-002); #5, the War Machine Factory's price ignored within a cost of 500 (0x5251D8; without the flag always counted, at the visit's cost 0 too; CPU-OBJ-011); #17, a new magic school valued at Expert (0x524D73; without the flag at Basic; CPU-SKL-002); #18, the Ballista's `q s` in 32 bits (0x4337C3; without the flag in 64; CPU-ART-009); #20, the University's four skills summed past its one gold test (0x525C17, 0x525C7B; without the flag the best it may learn, no more than its free slots and than 2 000 gold apiece buys, only those above 0; CPU-SKL-003); #72, the Stables' upgrade by the Cavaliers' stacks (`army_count_type` 0x4E2340; without the flag by their count; CPU-OBJ-010); #73, the Sirens valued without the hero's mark (0x529288; without the flag 0 to a hero that holds it; CPU-OBJ-010). Built (E31 T4d1b, the artifacts' 11; blind-confirmed likewise; three fixed sides the user's, AI-Q54): #40 and #41, the list's rows of the weapons and shields 7 to 11 and 13 to 17 one point short and the Thunder Helmet's and Titan's Cuirass's 12 and −3 (0x63AC7C; without the flag +2 to +6, +10 and −2: `artifacts::FIXED`, CPU-ART-001); #42, Spellbinder's Hat on the mana code and the mana code's Wisdom test (0x432720 at 0x43273A; without the flag the hat's level-5 spells valued as a tome values its school's, the mana code with the power's test alone; CPU-ART-001, -004, -006); #44, code 18 0 to a hero without a book (0x432F90 at 0x433024, 0x526D40 at 0x5270B2; without the flag an artifact that gives a book values its spell on the record the book makes, 0 under the Orb of Inhibition; CPU-ART-006); #46, a worn orb valued from s/2 to s (0x432890; without the flag from s to 2s as a candidate, the +100 % model kept; CPU-ART-006); #47, a candidate cloak or orb keeping the hero's own magic (0x432A50 at 0x432A95; without the flag less the same as a worn one; CPU-ART-004); #48, a worn Hourglass reading the hero's luck 0 (0x432BA0, `hero_luck` 0x4E36C0 at 0x4E36F4; without the flag the luck before the cap; CPU-ART-003); #49, a Legion part's counted value 1 to a hero on a town's gate that is not its garrison hero (0x432D70; without the flag the product, the visitor's Legion growing its town, TWN-GRO-001; CPU-ART-007); #50, the movement code reading neither land nor sea (0x4326E0; without the flag land points on land, sea points in a boat, by the artifact's and its parts' effects, Angel Wings anywhere; CPU-ART-004); #52, the 32-bit products of a value by a parameter (0x4325A0, 0x432560, 0x4326E0, 0x432720, 0x432640, 0x4330B0, 0x433130, the Ballista's q at 0x4337B1; without the flag in 64 bits, the quotient held to 32; CPU-ART-004, -005, -008, -009); #70, the last replaceable position's worn value (0x433A41 to 0x433A6F; without the flag the least valuable; CPU-ART-010). To come: T4d1c the army, town and start values' 6 (#13, #14, #67 to #69, #71), T4d2 the towns' and the answers', T4d3 the planning's and the search's.
- Defaults: faithful = on, strict-fixed = off
- Regression test: each slip's rule tests both settings: `crates/h3-game/src/computer/objects/tests.rs::without_ai_quirk_1_the_object_values_are_their_rules` (#3, #5, #72; their flag's sides in the tests above it) and `ai_quirk_1_the_luck_clamp_and_the_sirens_mark_both_ways` (#4, #73); `artifacts/tests.rs::without_ai_quirk_1_a_rise_from_below_zero_and_the_ballista_are_their_rules` (slip 12, #18, both sides); `spells/tests.rs::without_ai_quirk_1_a_new_school_and_a_university_are_their_rules` (#17, #20); `artifacts/tests.rs::without_ai_quirk_1_the_listed_rows_are_the_artifacts_bonuses` (#40 to #42's rows), `without_ai_quirk_1_the_army_codes_are_their_rules` (#42's mana, #47, #50, #52), `without_ai_quirk_1_a_worn_hourglass_loses_the_heros_luck` (#48), `without_ai_quirk_1_the_spell_codes_are_their_rules` (#42's hat, #44, #46), `without_ai_quirk_1_the_least_valuable_is_replaced` (#70), `the_town_codes` (#49), each both ways
- Decided by / date: the survey's second look (E31 T1b) and the user at the checkpoint, 2026-11-24 (AI-Q31); every slip in increment 4, 2026-12-03 (AI-Q52)

### AI-QUIRK-2 — The Angelic Alliance's alignments: a creature without a faction throws
- Class: exploit-fix
- Context / rules affected: computer, an army's values (`ai_stack_marginal_value` 0x42C830 at 0x42C8B6, `ai_stack_to_replace` 0x42C690 at 0x42C781); survey §2.3 (a), §5.5 #12; the `CPU-` rule of the army values when it is ported (E31 increment 2)
- Original behavior: with the Angelic Alliance worn by any of the player's heroes (the plan's flag), a stack's alignment is its faction's position in the nine-town set. A creature without a faction (a neutral, RoE's elementals 112 to 115) has faction −1, a position past the set's nine: the library's range check throws `std::out_of_range`. Reached by a neutral dwelling's value or an exchange with neutral creatures; whether anything catches the exception was not read (a crash if nothing does).
- Intended/expected behavior: a creature without a faction is the neutral alignment, with or without the Alliance, as `ai_army_plan_alignments` 0x42C060 counts it (the neutral and Conflux stay apart there).
- Impact: game-breaking (a crash) where reached
- Community status: unknown
- Sources: code reading (survey §2.3, "Quirk candidates" (a); `docs/exe/map.toml` 0x42C8B6)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/computer/armies/tests.rs::a_neutral_under_the_alliance_is_its_own_alignment_in_every_profile` (E31 T2g, CPU-ARM-001): under the Alliance a neutral stack's purchase and an exchange with one, and a replacement under morale-bad asking a neutral's alignment, the neutral its own alignment; the plan reads no profile, so the same under each of the test core's two
- Decided by / date: the survey's second look (E31 T1b), the user at the checkpoint, 2026-11-24 (AI-Q31)

### AI-QUIRK-3 — The formation keeps a stack's count in 16 bits
- Class: exploit-fix
- Context / rules affected: computer, the formation of an army (`ai_army_arrange` 0x42D8E0: the count stored at 0x42D922, read back with its sign at 0x42DA39 and 0x42DAD9), called by the exchanges, the town visit's recruits, the hero prospects and the battle's split; survey §3.3 (b), §5.5 #27; the `CPU-` rule of the formation when it is ported (E31 increment 3)
- Original behavior: every stack is taken out into a list whose entries keep the count as a signed 16-bit value, then put back by `army_add_stack`: a stack above 32 767 comes back wrapped (40 000 → −25 536, kept negative; 65 536 → 0).
- Intended/expected behavior: the formation moves stacks between slots and keeps every count whole; in the port it is a sequence of the game's stack moves, which change no count.
- Impact: game-breaking (a negative or lost stack, a corrupted army)
- Community status: unknown
- Sources: code reading (survey §3.3, "Quirk candidates" (b); `docs/exe/map.toml` 0x42D8E0)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: when the formation is ported (E31 increment 3): an army with a stack of 40 000 and one of 65 536 arranged, both profiles, the counts unchanged
- Decided by / date: the survey's second look (E31 T1b), the user at the checkpoint, 2026-11-24 (AI-Q31)

### AI-QUIRK-4 — The battle's split divides by zero
- Class: exploit-fix
- Context / rules affected: computer, the army's split at a battle's start (`ai_battle_army_split` 0x42DB20, `ai_army_split_into_free_slots` 0x42DD70 at 0x42DDA1); survey §3.5 (b), §5.5 #38; the `CPU-` rule of the attacker's split when it is ported (E31 increment 4). The defender's split is a rule (§3.6 row 8, the battle lane's): its own entry when that lane builds it.
- Original behavior: each own stack's parts are its AI value × count divided by the threshold T (5 or 1 times the strongest enemy stack's value), taken as a signed 16-bit value: a T whose low half is 0 (a multiple of 65 536), or an empty enemy army (the strongest value 0), divides by zero. (That T wraps above 32 767 is a separate candidate, #37, a state one.)
- Intended/expected behavior: a threshold of 0 splits nothing.
- Impact: game-breaking (a crash)
- Community status: unknown
- Sources: code reading (survey §3.5, "Quirk candidates" (b); `docs/exe/map.toml` 0x42DDA1)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/computer/battle/tests.rs::the_split_stops_with_no_free_slot_and_never_divides_by_zero` (CPU-ANS-012, E31 T4c): a split against an empty army, against a threshold whose low half is 0 (5 × 65 536) and with S of 0 below a wrapped own sum, no stack split; the split reads no profile, so the same under each
- Decided by / date: the survey's second look (E31 T1b), the user at the checkpoint, 2026-11-24 (AI-Q31)

### AI-QUIRK-5 — A hire's prospects read a path's absent guard before the pathfinder's nodes
- Class: exploit-fix
- Context / rules affected: computer, a hire's prospects in a town (`ai_town_hero_prospects` 0x431BD0: the guard test at 0x431F11 and in the heroes' loop at 0x4320F5; the search's none written at the start, `pathfinder_run` 0x56B8CA); survey §3.2, §5.5 #83; CPU-TWN-014 (E31 T3d)
- Original behavior: a candidate whose node's key is below 0 adds its value to the node of the guard its path met (+0xC) unless that guard's column, shifted into a word's top ten bits, is 0x3FC0 or more (a column of 255 to 511). A path that met no guard keeps the start's packed −1 (column 0x3FF): the test takes it for a guard at the tile (−1, −1, −1), whose node lies before the pathfinder's nodes; its reached flag is read and cleared and its key raised, a write outside the array. A key below 0 without a guard comes from a guarded teleporter's exits or a Castle Gate not built. The heroes' loop reads the same node's key the same way (a read only).
- Intended/expected behavior: a path with no guard counts its candidate whole and adds no guard's key to a hero's.
- Impact: game-breaking (a write outside the pathfinder's nodes)
- Community status: unknown
- Sources: code reading (E31 T3d; survey §3.2, §5.5 #83; `docs/exe/map.toml` 0x431F11, 0x56B8CA)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/computer/hire/tests.rs::the_tally_counts_the_candidates_their_guards_and_the_heroes_reached` (CPU-TWN-014): a candidate with a key below 0 and no guard counts whole; the tally reads no profile, so the same under each
- Decided by / date: the ai lane at E31 T3d (2026-12-02), by the survey's class (§5.5: a corrupted state is an exploit-fix, AI-Q31)
