# Quirks ledger: ai lane

Known differences between the original's computer player (GOG Complete's `Heroes3.exe`, SoD's code; E31) and a clean design, in the rules and values of `h3_game::computer` (`CPU-` rules, `docs/rules/catalog/computer.toml`). Classes, the decision guide and profiles are in `docs/04-rules-and-sources.md` §4; the entry template in `docs/rules/quirks-ledger.md` (the battle lane's ledger). Ids are `AI-QUIRK-<n>` (`docs/08-work-process.md`, "Lanes").

**Where the candidates come from**: the survey `docs/rules/surveys/E31-computer-player.md` §5.5 classifies the 62 quirk candidates of the reading (the user at the checkpoint, AI-Q31). This ledger takes them as their ports land:

- **slip** (36): a value or choice of the computer's own that reads a wrong record, argument or test, or computes a slip, and changes only the computer's choices. All of them sit behind **AI-QUIRK-1** (`quirk.computer.original_ai_slips`, fix-optional: kept in `faithful`, valued as the rule in `strict-fixed`; the ADR draft's point 10, as BAT-QUIRK-25 for battle). The id is reserved: its entry is written with the first slip built (E31 increment 4), each slip confirmed by a blind re-read of its deciding addresses before it is built (Q30) and listed there with its test.
- **state** (6): the lane that owns the rule enters its own entry when it builds the rule (survey §5.3; the battle, adventure and town lanes' inboxes).
- **exploit-fix** (5, then #81 to #83 found by the ports): a crash or a corrupted state, never reproduced. The ones in the computer's own code are below; the map loader's two (§5.5 #54, a 49th Seer's Hut divides by zero at the load; #60, a creature quest's counts read without a length test) are the adventure lane's reader's refusals, in its inbox (E31 T1b).
- **none** (13) and **fixed** (2: #36 and #55, the Seer's luck reward valued as luck in every profile): ported as read, or as the rule, without an entry.

## Entries

### AI-QUIRK-1 — reserved: the original's slips (E31 increment 4)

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
