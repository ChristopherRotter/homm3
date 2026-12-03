# Quirks ledger: rmg lane

Known differences between the original's random map generator (GOG Complete's `Heroes3.exe`, SoD's code; E14) and a clean design. Classes and the decision guide are in `docs/04-rules-and-sources.md` §4; the entry template in `docs/rules/quirks-ledger.md`. Ids are `RMG-QUIRK-<n>` (`docs/08-work-process.md`, "Lanes").

**Profiles** (E14 decision 4): `faithful`, the default and the one the oracle checks byte for byte, reproduces every entry; `fixed` corrects the `fix-optional` ones; `exploit-fix` entries (a crash, a hang, a corrupt map) are fixed in both. How the generator's two profiles sit in the game's profiles (`faithful`, `strict-fixed`, ADR-0007) is T1c3's ADR draft; below, "fixed" is the generator's.

**Classified by the user, 2026-11-24 (E14 T1c2)**, from the quirk candidates of the survey `docs/rules/surveys/E14-generator.md` (§1, §2.1 to §2.5, §2.7, §3.1) and `docs/lanes/rmg/ORACLE.md`. **Confirmation** (`docs/04-rules-and-sources.md` §4, "Confirm before flagging"): every entry rests on one code reading; it is confirmed when the port's step reproduces the phase oracle's step dump and draw log on the corpus (the step named in the entry), `exploit-fix` entries need none. Until then the entry says "unconfirmed"; a step that does not match re-reads the entry first.

## Entries

### RMG-QUIRK-1 — Zones whose town-type bytes nobody writes
- Class: fix-optional (the user, 2026-11-24, T1c2: "model the oracle")
- Context / rules affected: step 2, `rmg_level_zones_partition` 0x53E050; `rmg_zone_generator_init` 0x5329E0 and its draw `rmg_zone_town_type_draw` 0x532A5B; survey §2.2, §3.2 (ZON)
- Original behavior: step 2 builds a temporary zone on the stack for each level's fit tests, and a water zone through operator new (0xD4 bytes) for each water point. Neither writes the town-type bytes +0x41..+0x49 before `rmg_zone_generator_init` counts them: the count decides whether 0x532A5B draws (`rand() %` the count) and which town type the zone generator gets. A water zone's +0x40, +0x84, +0x94, +0xC..+0x18 and its zone generator's +8 are not written either. Under Wine (ORACLE.md, "The phase oracle") the temporary zone drew in every corpus case that runs step 2 (18 of 21; the other three have one level and no water); water zones drew 11 or 17 times in the water-heavy cases; `l1-4p-b`'s second map in one game drew once less and differs, moved by the environment's size. **Measured** (E14 T3a, the memory record, `clients/capture/rmg/zones.txt`; ORACLE.md, "The memory record and the fixed environment"): the temporary zone's bytes are the stack's, the same in every start and environment tried, 5 to 7 town types set in each of the corpus's 29 (it draws every time); a water zone's are the heap's (pointer-like values), set in 42 of 44; the water zones' follow the size of the game's environment block in 16-byte steps, and a map moves only where a water zone's set count crosses 0 (one draw fewer); the bytes' values (not whether each is 0) and the zone generator's +8 differ between fresh starts.
- Intended/expected behavior: zeroed bytes: no town type set, no draw.
- Impact: gameplay-altering (the stream shifts from step 2 on: a different map for the same seed); the drawn town type of a water zone reaches its guards' creatures.
- Community status: unknown
- Sources: code reading (survey §2.2, quirk candidates); observation (ORACLE.md, the phase oracle's draw log; E14 T3a, the memory record)
- Flag: `quirk.rmg.zone_memory_model` (registry position 56, E14 T3c)
- Defaults: faithful = on (the **oracle model**: the bytes as a fresh start's first map holds them under the oracle, measured by the phase hooks in T3a, `zones.txt`, in the form fresh starts agree on; the model's form left open at increment 3's checkpoint for increment 4, E14 decision 11), fixed = off (zeroed, no draw). **Provisional form (E14 T3d):** whether each byte is 0, as constants in `h3-rmg` (`ZoneMemory::TEMPORARY`: town types 0BB, +0x40, +0x84 and +0x94 set; `ZoneMemory::WATER`: all nine, likewise), a trace's measured bytes in their place (`Trace::zone_memory`; the corpus test feeds `zones.txt`'s). The temporary zone's town type is never read (type 3): only its draw counts, and it draws in all 29 records. With the measured bytes step 2 equals the oracle's on 24 of 24; with the model's own on 22 (`l1-4p-b`'s and `xl2-4p-seed0`'s water zone with none set draws once less); the water zones' town types differ in 4 cases (masks 1FE, 187, 080), which reaches their guards in later steps. **Through step 7 (E14 T4e):** the model's own bytes give the oracle's steps 2 to 7 on 23 of 25 (`l1-4p-b`, `xl2-4p-seed0` differ from step 2); in the corpus no step to 7 changes with a water zone's town type: only `m2-4p`'s sixth water zone draws another (Stronghold for the oracle's Tower, mask 187), its steps 3 to 7 equal. The first reader is step 10 (a water zone's treasure guards, its monsters matching its town, +0x94 set in the model); the form is asked at increment 4's checkpoint. A water zone's +0x8 (its second town type) stays unmodelled (-1; the heap's value differs between fresh starts). **Through step 10 (E14 T5e):** the model's own bytes give the oracle's steps 2 to 10 on 23 of 25 (the same two from step 2; `m2-4p`'s Stronghold water zone still equal through step 10). Step 10 reads a water zone generator's +0x8 (`ValueInput.town_type`: its creature rewards', dwellings' and seer huts' creature values) but no prototype of those types (6, 17, 83) stands on water, so a candidate it values finds no prototype and draws nothing: every +0x8 from -1 to 8 gave the same step 10 on all 25 (measured with the port's water zones set to each); its form reads nothing there.
- Limits (documented, not a defect of the port): a second map in one game, another size of the game's environment and Windows' memory are out of reach; the byte-for-byte claim holds for a fresh start's first map under the oracle's fixed environment (`h3drive.py`'s `H3_FIXED_ENV` with the record's paths; `docs/lanes/rmg/TRAPS.md`, "The oracle"). The variation T1c2's and T2c's sandboxes saw in `m2-4p`'s first map was their environment's size (T3a).
- Regression test: since E14 T3d, `h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14` (to step 2 until T3e, to step 3 until T4b, to step 7 until T5b, to step 8 until step 9 in T5b) and `the_corpus_appends_the_originals_water_zones` (the measured bytes), `the_oracle_models_own_bytes_give_the_whole_stream_on_all_but_two` (steps 2 to 8 until T5e; no town-type-valued type on water), `strict_fixed_zeroes_step_2s_unwritten_bytes`; `h3-rmg`'s `the_unwritten_bytes_follow_the_flag_and_the_trace`
- Decided by / date: the user, 2026-11-24 (T1c2); measured (E14 T3a); ported with the provisional form (E14 T3d); the form left open at increment 3's checkpoint (the user, 2026-11-27, E14 decision 11: the constants stay provisional until increment 4, where the water zones' town types reach their guards); left provisional until step 10 (decision 19); **the form final** (the user, 2026-12-01, E14 decision 24, increment 5's checkpoint): the model's own bytes (`ZoneMemory::TEMPORARY`, `ZoneMemory::WATER`) are `faithful`'s, steps 2 to 10 equal on 23 of 25 with them, `l1-4p-b` and `xl2-4p-seed0` its documented limit; increment 6's whole-stream comparison checks it again

### RMG-QUIRK-2 — A river delta's x bound reads the next cell
- Class: fix-optional (the user, 2026-11-24, T1c2: the oracle model, as RMG-QUIRK-1)
- Context / rules affected: step 15, `rmg_river_delta_site_mark` 0x548A40; survey §2.5, §3.2 (RDR)
- Original behavior: the site's x is bounded by `x > width`, so x = width is accepted: the test reads the next row's first cell (deterministic; the next level's first at a level's last row) and, at the map's last cell, one cell past the cell array, whose bytes decide whether that delta site is marked. The test reads a cell's land (+0x24 bits 0-5) and its entrance bit (+0x28 bit 22). *(E14 T6d1, the oracle model as data, `rivers.rs`' `PAST`:)* the memory record logs the 0x30 bytes past the array at step 15's first call (`rmg1.memory`'s `past` line): +0x24 and +0x28 zero on all 25 corpus cases (land 0 without an entrance; the rest a heap header on S and M maps, zero on L and XL). Past the array the read decides nothing the fixed bound would not: toward N from the map's last cell the cell across must be water, which land 0 is not; elsewhere (beyond the water toward E or S) the site's inland run leaves the map; the mark never lands past the array. The next row's first cell decides: a site toward N or S from the last column (that cell water) and a site toward E marked on the next row's first cell (on the left border, so its delta's stroke toward the water leaves the map: the original's line runs about 2³² cells). Measured (T6d1, `faithful`): past reads 21 on the corpus, 158 in 200 port-only runs, none deciding; next-row reads 2 769 and 26 465, deciding 0 sites on the corpus and 4 in 3 port-only runs (S and M two-level islands maps, an XL one: e.g. XL, one level, 2 humans and 1 computer, no water, weak monsters, SoD, seed 1 906 061 066, "8XM12", whose (0, 65) and (0, 66) take E's direction bit): a border cell's direction bit, draws and rivers unchanged.
- Intended/expected behavior: x < width; nothing past the row.
- Impact: gameplay-altering, rare (a delta site at a row's end); a crash where a lower course ends on a delta site the next row's first cell marked on the left border, its delta's stroke leaving the map (in `faithful` the port's typed error, RMG-QUIRK-4's form; not reached on the corpus nor in 200 port-only runs, E14 T6d1; `fixed`'s bound never reaches it)
- Sources: code reading (survey §2.5)
- Flag: `quirk.rmg.delta_bound` (registry position 74, E14 T6d2, decisions 25 and 30)
- Defaults: faithful = on (the next row's cell as read; the cell past the array as the oracle model gives it), fixed = off
- Regression test: since E14 T6d1, `h3-rmg`'s `the_delta_bound_reads_the_next_row_only_as_read` (both behaviours through `RiverInput::delta_bound`: on, a site toward N from the last column kept by the next row's first cell and one toward E marking that cell; off, both refused; the map's last cell's read past the cells giving the model's words) and the corpus's step 15 with the bound as read (`h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end`); the flag since E14 T6d2 (the property test runs `strict-fixed` with it off). Measured off (E14 T6d2, `faithful` with the flag off over the corpus, to the end): no case differs (the bound decides no site there).
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed; the left-border delta's stroke recorded here, a typed error (the user, 2026-12-02, E14 decision 30)

### RMG-QUIRK-3 — Divisions and moduli by zero
- Class: exploit-fix (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_zone_place` 0x53B970 with no candidate (its draw 0x53BB5F); a jitter limit of 0 (`rmg_border_jitter_draw` 0x53C0F2: a zone of scaled size 0 on a jagged border, an island zone of size 1); `rmg_junction_path_draw` for a zone of size 0; `rmg_object_choose` 0x546190's density filter for a template with no blocking or enterable cell (0x546398) and its weighted choice over kept generators whose densities sum to 0 (`rand() %` 0 after the draw 0x546489; E14 T5d); a terrain picture set missing a shape (water 24, rock 16 and 24) reached by slot 5; `rand() % 0` without shipyard or gate prototypes and a modulus 0 without monolith prototypes (step 6); `rmg_map_outline_clear` 0x531170 over an empty outline (a prototype whose anchor row has no blocked cell: its ring index is i mod 0; no line of the classes `rmg_map_can_place` places reaches it, E14 T4a); survey §2.2 to §2.4, §2.7.3; the dialog's teams draw `rand() % players` (0x586183) with no players (E14 T2c: `resolve_random` refuses them, RMG-SET-001); the writer's teams' draw (`rmg_teams_draw` 0x54ABA6) for a colour playing both human and computer only, a human start's and a computer start's towns at its position, whose second group's draws then run one past its room (`rand() %` 0 teams with room; E14 T6d2; no SoD template puts the two starts at one position)
- Original behavior: a division by zero, which nothing catches: `rmg_run` catches only the file's open failure (code 1), `random_map_generate` and its callers nothing (E14 T3b, survey §1.2); the game fails there, no map.
- Intended/expected behavior: the generation fails with a typed error naming the cause; no map.
- Impact: game-breaking (a crash) where reached; as read none is reachable with the shipped tables and objects (increment 6's census confirms it).
- Sources: code reading (survey §2.2 "Clocks, retries, limits, failures", §2.3 and §2.4 "Faults reachable only with other data", §2.7.3)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, fixed = fixed
- Regression test: each case when its step is ported (a table or template that reaches it gives the typed error); step 1's since E14 T3c (`h3-pack-rmg`'s `step_1s_divisions_by_zero_are_refused`: `GenerateError::NoPosition`, a zone of base 50 000 whose points' squared distances wrap; `GenerateError::LayoutSpan`, two zones of base -1); step 2's jagged limit 0 since E14 T3d (`step_2s_jagged_limit_of_0_is_refused`: a zone of base 0, `GenerateError::Partition` with `PartitionFault::Limit`); step 3's since E14 T3e: an island's coast of limit 0 (`rmg_coast_jitter_draw` 0x53CE1D, a zone of scaled size below 2: `step_3s_coast_limit_of_0_is_refused`, `GenerateError::Terrain` with `TerrainFault::CoastLimit`), a shape missing from a picture set (`h3-rmg`'s `a_missing_shape_is_refused`, `PaintFault::NoPicture`; never with the shipped sets in the corpus); step 6's since E14 T4c: an islet whose terrain's set lacks a shape (`step_6s_islet_without_its_shape_is_refused`, `GenerateError::Paint` with step 6 and `PaintFault::NoPicture`; never in the corpus); step 7's since E14 T4e: a junction path's split in a zone of size 0 (`rmg_junction_jitter_draw` 0x5444B4; `h3-rmg`'s `a_junction_paths_midpoint_moves_within_the_zones_size`, `JunctionFault::Size`, `GenerateError::Junction`; never in the corpus); step 10's object choice since E14 T5d (`h3-rmg`'s `a_density_filter_dividing_by_zero_is_refused` and `a_density_divides_by_the_occupied_cells`: a template all passable, the candidate refused with `ObjectFault::Density`, the others chosen among; `a_weight_without_a_choice_is_refused`: kept densities summing to 0, no object, `ObjectFault::Weight`; never with the shipped tables as far as the corpus reaches (the original generates it, where it would fail; the shipped densities are 2 to 2000); `GenerateError::Objects` with step 10 once the step is wired in); the teams' draw since E14 T6d2 (`h3-rmg`'s `a_colour_in_both_groups_draws_past_the_computers_room`: four draws, then `GenerateError::Teams`). Step 2's other divisions cannot divide by zero: the clip tests its divisors, and no triangle is flat (the triangulation keeps -1 for one)
- Decided by / date: the user, 2026-11-24 (T1c2)

### RMG-QUIRK-4 — Unchecked reads, writes and nulls
- Class: exploit-fix (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_border_guard_place` 0x540D60 returning colour 0 when a tent exists but no Border Guard of its colour; `rmg_path_carve` 0x5408E0 and the seer huts' create methods (0x534B90, 0x534CC0, 0x534DB0: a quest artifact of type 65 for dirt) with a null prototype (`rmg_prototype_draw` 0x546040 returns null without candidates; E14 T4a read its callers); `rmg_monolith_border_guard` 0x542B00 marking five cells without a bounds check (a monolith on the map's edge wraps to the next row or level); `rmg_connection_by_monoliths` 0x542CE0 reading the exit list at the entrance's index unchecked; `rmg_seer_hut_place` 0x54B490 reading past the artifact prototypes when none has the quest's id; survey §2.3, §2.4; `rmg_generate_map`'s positions (0x5499BF to 0x549ACD, E14 T2c): a start zone's position below -1 or above 7 indexes its two eight-byte arrays outside the frame, and starts running out (fewer distinct starts than the players, or than the players and computers) write past them, a ninth player clearing the drawn template's index at ebp-4 and every one writing a colour past +0xF00 (AB's 2SM2i(2) with four players; `PositionError`, RMG-TPL-008); `rmg_zones_lay_out` 0x53BDBE reading the colour of any zone with colour towns or castles by its position, past the eight above 7 (E14 T4e: a treasure or junction zone's refused with the positions, `PositionError::Outside`); `rmg_object_choose` 0x546190 walking past its kept generators when a density is negative (0x5464B8 reads the entry past the last; E14 T5d: `ObjectFault::Weight`, `h3-rmg`'s `a_weight_without_a_choice_is_refused`) and indexing the counts, limits and object settings by an object generator's type unchecked (the compiler refuses a type past the 232, `RmgCompileError::GeneratorTables`, `h3-pack-rmg`'s `the_generators_tables_are_checked_and_replaced`); step 10's pile (E14 T5d): `rmg_pile_site_fits` 0x5355E0 reading an entrance's neighbours row-major unchecked, `rmg_pile_outline_trace` 0x535EE0's ring off the pile, whose bit 23 `rmg_pile_build` writes unchecked (`rmg_map_cell_at` 0x546990), and `rmg_pile_fill` 0x546520's loop, which does not end for objects with no blocked or entrance cell (they take no room on the pile; its vectors grow until memory runs out); *(E14 T6d1, decision 30:)* step 15's dry flood: a course whose flood reaches no target paints from the last cell it examined when that cell carries the target bit (0x54887A, 0x5492A7, survey §2.7.4); a seed on an earlier river (cost 0) paints the start alone, as read in every profile; a refused cell (no previous cell) sends the walk before the cell array: the original reads there, for a lower course ORs bit 30 there, and strokes from (-1, -1) about 2³² cells through memory until it crashes; the port's `RiverFault::Outside` (`GenerateError::Rivers`). Measured (`faithful`, the corpus and 200 port-only runs): (`faithful`, the corpus and 200 port-only runs): no upper course ran dry (65 and 580); lower courses ran dry 8 of 65 and 70 of 580, the last examined cell with bit 30 in 0 and 5: 4 a seed (cost 0) on an earlier lower river, already of the type, so nothing painted; 1 refused (XL, two levels, 1 human and 7 computers, teams 1 and 7, no water, normal monsters, SoD, seed 84 677 005: an icy course walled in its snow, the last cell taken on row 1, its N (29, 0) a swamp border cell): the original paints an icy river on that cell, ORs bit 30 into the cell 145 × 144 + 1 cells before the array (about 1 MB into the heap below it) and strokes to (-1, -1), about 2³² visits writing types, pictures and marks through memory below the cells until an access violation: the game crashes; the port reports `RiverFault::Outside` (`GenerateError::Rivers`). No painter off the map (a last cell taken on row 0)
- Original behavior: memory read or written out of bounds, or a null used; reachable only with other data as read.
- Intended/expected behavior: the generation fails with a typed error.
- Impact: game-breaking (memory corruption or a crash) where reached
- Sources: code reading (survey §2.3, §2.4, "Faults reachable only with other data")
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, fixed = fixed
- Regression test: each case when its step is ported; the positions' cases since E14 T2c (`h3-rmg`'s `positions_outside_the_arrays_are_refused`, `h3-pack-rmg`'s `two_sm2i_2_gives_the_third_player_a_seventh_start`; a treasure zone's colour town past the positions since E14 T4e, `a_towns_colour_outside_the_positions_is_refused`, which also reaches step 4's owner read with a position below -1); step 2's two since E14 T3d (`PartitionFault::Outside`, `h3-rmg`'s `straight_lines_are_bresenhams_from_the_lower_x` and `a_fills_start_clipped_off_the_map_is_a_fault`): `rmg_line_draw` 0x53C220 indexes the cells unchecked, and the borders can give it a point off the map (a side's clipped end b and a later side's clipped start are never tested; survey §2.2, "Step 2 as ported"); `rmg_zone_flood_fill` 0x53D380 uses its clipped start untested. Neither occurs in the corpus. Step 3's two since E14 T3e (`h3-rmg`'s `step_3s_faults_are_refused`, `a_pinched_cell_that_cannot_be_mended_is_refused`): an island without a polygon (`rmg_island_shape` 0x53D1C0 reads its first corner from the vector's start: `TerrainFault::NoPolygon`), a pinched cell whose resolution changes nothing (`terrain_painter_finish` 0x5B72F0 would loop for ever: `PaintFault::Stuck`; as read every resolution changes a cell). Step 6's one since E14 T4c (`h3-rmg`'s `a_zone_byte_past_the_generators_is_left_unwalled`): `rmg_zone_borders_close` 0x53F880 takes the zone generator by a cell's zone byte unchecked; unreachable in the port (step 2 writes only zone generators' ids, a byte of 0x80 or more reads as no zone), such a cell is left unwalled, no error. Step 7's since E14 T4e (`h3-rmg`'s `the_walk_back_and_passage_points_off_the_map_are_refused`, `step_7_takes_the_junction_zones_not_of_water`; `GenerateError::Junction` with `JunctionFault::Outside`): `rmg_junction_zone_paths` 0x5446A0 reads a passage point's cell and walks its previous cells back unchecked; a point on the zone's water, whose cost step 7 does not reset, could lead back to a land cell it reset (previous -1) that its flood never reached. Never in the corpus. Step 10's pile since E14 T5d (`h3-rmg`'s `a_sites_faults_are_refused`: `ObjectFault::Outside`, `ObjectFault::NoObject`, the site refused; `a_ring_off_the_pile_is_a_fault`: `ObjectFault::Outside`, the cells on the pile marked; `a_full_pile_ends_its_fill_with_a_fault`: `ObjectFault::PileFull`, the fill ended once the pile holds 256 objects); never with the shipped objects (every body within 3 to 12, every generator's template with a blocked cell); `GenerateError::Objects` with step 10 once the step is wired in; step 15's since E14 T6d1: `h3-rmg`'s `a_flood_run_dry_paints_from_its_last_neighbour_with_the_bit` (the start painted alone from a seed on an earlier river; a refused last cell `RiverFault::Outside`; the last cell taken on the first row, the painter's N point off the map) and `the_steps_faults`
- Decided by / date: the user, 2026-11-24 (T1c2); step 15's dry flood joined (the user, 2026-12-02, E14 decision 30)

### RMG-QUIRK-5 — A zone without an empty cell seeds its flood with another zone's cell
- Class: exploit-fix (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_zone_paths_connect` 0x5405D0 (steps 6 and 9); survey §2.3
- Original behavior: the fallback seed keeps the previous zone's coordinates when a zone has no empty cell, so the zone's paths are carved from a cell of another zone; reachable only with other data as read. **Read again in E14 T4c (survey §2.3, "Step 6's plan as ported"):** the coordinates kept are the last zone generator's seed that had one (cost 0, its zone's floods done), whose fallback mark and flood change nothing; the carving then reads the zone's own cells, no path runs through another zone. Only a first zone generator without such a cell takes the stack's bytes. **Reached by the shipped data:** `l1-4p-c`'s ninth zone generator, a water zone of step 2 at x = −14 without a cell, after eight that seeded; the oracle's step 6 dump equals the port's floods there with no seed made.
- Intended/expected behavior: the generation fails with a typed error (a zone that cannot hold a path). **As ported (the user, 2026-11-27, RMG-Q3, E14 decision 14):** refused (`GenerateError::NoEmptyCell`) only when no zone generator before had a seed; after one, no seed is made (the original's no-op), so `l1-4p-c` generates as the original.
- Impact: corrupt map (paths through a foreign zone) where reached; as read in T4c, none after a seeded zone generator, the stack's bytes before one
- Sources: code reading (survey §2.3); observation (the phase oracle, `l1-4p-c`'s step 6 dump, E14 T4c)
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, fixed = fixed
- Regression test: `h3-rmg`'s `a_zone_without_an_empty_cell_is_refused_before_any_had_one` (since E14 T4c; also `a_zone_byte_past_the_generators_is_left_unwalled`'s plan); `h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14` (`l1-4p-c`)
- Decided by / date: the user, 2026-11-24 (T1c2); narrowed by the user, 2026-11-27 (RMG-Q3, E14 decision 14)

### RMG-QUIRK-6 — Computer teams above the computers
- Class: exploit-fix (the user, 2026-11-24, T1c2: input validation)
- Context / rules affected: `random_map_generate` 0x5860E0, the dialog's computer-teams choice (survey §1.1, row 4; §3.2 RMG-SET-002)
- Original behavior: a computer-teams count above the computers becomes the players' count (as read; whether the dialog can give it was not read).
- Intended/expected behavior: the port takes explicit choices (a Random choice is the caller's, drawn from the game's own state) and refuses a teams count outside 0..computers with a typed error.
- Impact: none known (the dialog's range not read)
- Sources: code reading (survey §1.1)
- Flag: none (validated in every profile)
- Defaults: faithful = fixed, fixed = fixed
- Regression test: E14 T2c, `SettingsError::ComputerTeams` from `resolve_random` and `Settings::check` (`h3-rmg`'s `choices_the_original_would_go_wrong_on_are_refused`, `settings_the_tab_cannot_give_are_refused`)
- Decided by / date: the user, 2026-11-24 (T1c2)

### RMG-QUIRK-7 — Border Guards on both sides with crossed keys
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 6, a connection with the border-guard flag (`rmg.txt` column 80): `rmg_border_guard_place` 0x540D60 from the connection functions; survey §2.3
- Original behavior: the guard is tried at P with its Keymaster's Tent in the other zone, then at Q with its tent in this one (gates likewise). When both succeed the passage holds two guards in a row, each one's key lying beyond the other guard: neither side passes unless another route reaches a tent.
- Intended/expected behavior: one guard per passage (the second try only when the first fails).
- Impact: gameplay-altering, possibly game-breaking (a connection shut from both sides); frequency on the corpus measured when step 6 is ported
- Sources: code reading (survey §2.3)
- Flag: `quirk.rmg.border_guard_both_sides` (registry position 62, E14 T4d2)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `a_land_passages_border_guards_take_the_next_colours_and_ring_themselves`, `gates_border_guards_mark_the_cells_beside_them` and `monoliths_border_guards_join_the_zones_again_first` (each both halves: on, the second guard placed after the first; off, not tried; E14 T4d2); reachable only with RMG-QUIRK-27 off (in `faithful` no Border Guard is placed)
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed

### RMG-QUIRK-8 — A shipyard's Border Guards seek their tent in the water zone (retired: not a quirk)
- Class: none: considered, not a quirk (retired by the user, 2026-11-30, E14 decision 18; before: fix-optional, the user, 2026-11-24, T1c2)
- Context / rules affected: step 6, a shipyard connection with the border-guard flag (three guards before the shipyard's entrance); `rmg_connection_by_shipyard` 0x541AD0 (the tent's zone generator pushed at 0x541FA1), `rmg_border_guard_place` 0x540D60; survey §2.3
- Original behavior (read again, E14 T4d2): the tent goes to the connection's far zone generator, a template zone: a flagged connection is a template connection (step 2's water connections carry no flag), and `rmg.txt`'s zone terrain columns are "Match to town" and Dirt to Lava, no water, so no template zone is water. T1c2's "water zone" was a misreading; the tent never goes to one.
- Intended/expected behavior: as the original (the tent in the land zone across the connection).
- Impact: none (unreachable under any template)
- Sources: code reading (survey §2.3, E14 T1c2; read again E14 T4d2)
- Flag: none (never registered; the name `quirk.rmg.shipyard_guard_tent_on_water` unused)
- Regression test: `h3-rmg`'s `a_shipyards_border_guards_take_their_tent_in_the_far_zone` (the one behaviour since E14 T4d2: the tent sought in the far zone, none placed without room there, placed with it)
- Decided by / date: the user, 2026-11-24 (T1c2); retired: the user, 2026-11-30 (E14 decision 18)

### RMG-QUIRK-9 — Underground zones walled along wide connections
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 6, the zone walls (`rmg_zone_borders_close` 0x53F880); survey §2.3
- Original behavior: on level 1 every zone is walled off from its neighbours, even along a wide connection (`rmg.txt` column 79), which on level 0 leaves the border open.
- Intended/expected behavior: wide connections open on both levels.
- Impact: gameplay-altering
- Sources: code reading (survey §2.3, "The zone walls")
- Flag: `quirk.rmg.underground_wide_walled` (registry position 63, E14 T4d2)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `zones_are_walled_except_along_wide_connections_on_level_0` (both halves since E14 T4d1: on, level 1 walled along the wide connection; off, level 1 as level 0); the corpus's 8 two-level cases run it on
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed

### RMG-QUIRK-10 — RoE guards: creature 117 drawn uncounted
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_guard_monster_create` 0x540B20 (steps 6, 8, 10); survey §2.3
- Original behavior: for RoE the creatures 0-116 are filtered and counted, but the draw walks down from 144, so creature 117 (when it has a prototype) can be drawn without being counted, shifting the choice; a creature that passes the tests without a monster prototype is counted but cannot be walked to.
- Intended/expected behavior: the draw walks the counted creatures only.
- Impact: gameplay-altering (RoE maps only)
- Sources: code reading (survey §2.3)
- Flag: `quirk.rmg.roe_guard_walk` (registry position 64, E14 T4d2)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `roe_walks_from_144_and_draws_creature_117_uncounted` (both halves, E14 T4d1); no RoE oracle case
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed

### RMG-QUIRK-11 — RoE clears Fortress, not Conflux, from the monster towns
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_template_zones_read` 0x538480; the guards' creatures (`rmg_guard_monster_create` 0x540B20); survey §2.1, §3.2 RMG-TPL-003
- Original behavior: for RoE the town types clear the ninth (Conflux), but the monster towns clear byte +0x9D (column 65, Fortress) instead of +0x9E: an RoE zone's Fortress monster setting is lost.
- Intended/expected behavior: clear +0x9E (Conflux, AB's town) for RoE.
- Impact: gameplay-altering (RoE maps: no Fortress guards from a zone's monster setting)
- Sources: code reading (survey §2.1)
- Flag: `quirk.rmg.roe_monster_town_byte`
- Defaults: faithful = on, fixed = off
- Regression test: the templates since E14 T2c (`h3-rmg`'s `a_kept_templates_zones_are_renumbered_and_its_connections_filtered`, `h3-pack-rmg`'s `roe_zones_lose_a_monster_town_by_the_flag`, both profiles); the guards when step 6 is ported (an RoE case)
- Decided by / date: the user, 2026-11-24 (T1c2); flag at registry position 52 since E14 T2c; the reading confirmed by a second look (E14 T2c, a fresh agent's re-read of 0x5386C4 to 0x538889); unconfirmed by the oracle (no RoE case yet)

### RMG-QUIRK-12 — A zone without a town type draws among four entries
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 1, the town type of a zone whose +4 is -1 (no town type set, no colour choice), from `rmg_terrain_towns` 0x682450 (four entries per terrain); survey §1.5, §2.2
- Original behavior: the count is always 4, so the padding (-1) and repeated entries are drawn: sand, snow and lava half Castle, water three quarters Castle, Conflux on rough also in RoE.
- Intended/expected behavior: the draw among the terrain's own town types only (and none of another version).
- Impact: gameplay-altering (Castle over-represented)
- Sources: code reading (survey §2.2)
- Flag: `quirk.rmg.terrain_towns_count` (registry position 57, E14 T3c)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-pack-rmg`'s `a_zone_without_a_town_type_draws_its_second_by_the_flag` (both profiles, RoE's Conflux); the corpus's `the_corpus_lays_the_zones_out_as_the_original`
- Decided by / date: the user, 2026-11-24 (T1c2); confirmed by the phase oracle (E14 T3c, `layout.txt`: of the corpus's 201 zones without a town type, 55 drew -1 and 62 Castle)

### RMG-QUIRK-13 — Step 5 skips a least town step 4 never placed
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: steps 4 and 5, `rmg_zone_first_town` 0x544A50 and `rmg_zone_towns_place` 0x544AE0; survey §2.2
- Original behavior: step 4 places at most one town; step 5 skips the first of the first kind asked for even when step 4 failed, so a zone (for example one without a town type set, refused by the central placement) ends one least town short.
- Intended/expected behavior: step 5 skips only the town step 4 placed.
- Impact: gameplay-altering
- Sources: code reading (survey §2.2)
- Flag: `quirk.rmg.least_town_skipped` (registry position 60, E14 T4b)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `step_5_skips_the_least_town_step_4_never_placed_by_the_flag` (both sides, SoD's and RoE's type draws) and `h3-pack-rmg`'s `a_least_town_step_4_never_placed_comes_in_step_5_by_the_flag` (both profiles); the corpus's steps 4 and 5 (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14`) with the flag on
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed: the corpus agrees with the flag on, but no corpus zone tells the two sides apart (step 4 places at the first kind asked for or at none; the corpus's two zones whose step 4 failed, RMG-QUIRK-25's, fail step 5 either way, with the same draws; E14 T4b)

### RMG-QUIRK-14 — Step 2 mixes map and template units
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 2, `rmg_zone_position_fits` 0x53AD60; survey §2.2
- Original behavior: map distances are compared with the existing zones' base sizes in template units, the temporary zone carrying a scaled size.
- Intended/expected behavior: every size scaled to the map.
- Impact: gameplay-altering (where water zones and empty points may lie)
- Sources: code reading (survey §2.2)
- Flag: `quirk.rmg.partition_units` (registry position 58, E14 T3c)
- Defaults: faithful = on, fixed = off
- Regression test: since E14 T3d, `h3-rmg`'s `the_fit_compares_template_units_by_the_flag`; the corpus's step 2 (`h3-pack-rmg`)
- Decided by / date: the user, 2026-11-24 (T1c2); confirmed by the oracle (E14 T3d: with scaled sizes `s1-2p` alone would get 12 water zones, the original none)

### RMG-QUIRK-15 — A pile without a guard monster stays unguarded
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 10, `rmg_pile_build` 0x5466E0 and `rmg_guard_monster_create` 0x540B20; survey §2.4. T5d measured (the 25 corpus cases before each one's first hook / 200 port-only runs before theirs): a guard value in 2 608 / 18 034 piles, no monster in 6 (all `m1-2p-ready`) / 3, placed unguarded 1 / 1 (whole runs: 6 and 1 / 6 and 1)
- Original behavior: a treasure pile whose value calls for a guard (2000 or more) but finds no monster in range is placed unguarded.
- Intended/expected behavior: the pile not placed (the user, 2026-12-01, E14 decision 24; the other reading, the strongest monster in range below the value, not taken: it would invent a selection and add draws).
- Impact: gameplay-altering (valuable treasure unguarded)
- Sources: code reading (survey §2.4)
- Flag: `quirk.rmg.pile_unguarded` (registry position 70, E14 T5e)
- Defaults: faithful = on, fixed = off: the pile not placed (the second of the two intended behaviours: no monster is invented, no draw added): released as one whose guard finds no cell (its objects released and deleted, `Pile::release`; RMG-TRS-012), the build refused, the band's next try follows. Measured alone (E14 T5e, the corpus): step 10 changes in 1 case of 25 (`m1-2p-ready`), steps 1 to 9 never.
- Regression test: `h3-rmg`'s `a_pile_without_a_fitting_monster_stays_unguarded` (on, since E14 T5d) and `a_pile_without_a_fitting_monster_is_released_with_the_fix` (off: refused with the same draws, every use count back to 0; a fitting monster still guards); the point `Pile::build` in `treasures.rs`; through the profiles, `h3-pack-rmg`'s `arbitrary_settings_never_panic` (`strict-fixed`) and `the_corpus_with_the_piles_fixed_differs_from_step_10_on` (the three flags off: the oracle's draws and dumps through step 9 in all 25, step 10 changed in 22; E14 T5e)
- Decided by / date: the user, 2026-11-24 (T1c2); confirmed by step 10's corpus (E14 T5d); the fixed side chosen (the user, 2026-12-01, E14 decision 24)

### RMG-QUIRK-16 — Generated Witch Huts' 16-bit skill mask
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: the writer, `rmg_witch_hut_object_write` 0x5340C0; survey §2.5
- Original behavior: every generated Witch Hut is written with the allowed-skills mask 0xEFDF: skills 0-4, 6-11 and 13-15 only, never Navigation (5), Necromancy (12) or any of 16-27 (`Untitled.h3m`'s eleven agree). The mask looks cut to 16 bits.
- Intended/expected behavior: every skill but Navigation and Necromancy (0x0FFFEFDF).
- Impact: gameplay-altering
- Sources: code reading (survey §2.5; re-read at E14 T7a: the constant at 0x534141, written as a u32 from AB on, nothing in RoE); observation (`Untitled.h3m`, Complete's `random_maps`)
- Flag: `quirk.rmg.witch_hut_mask` (registry position 77, E14 T7c3, decision 34)
- Defaults: faithful = on, fixed = off (0x0FFFEFDF from AB on; RoE's huts carry no mask either way)
- Regression test: both sides since E14 T7c3: `h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end` and `the_islands_draw_and_dump_as_the_phase_oracle_to_the_end` (on: the whole map equal on 25 of 25 since E14 T7c2, its 40 generated Witch Huts with 0xEFDF; each map written again with the `strict-fixed` core, off: the same huts with 0x0FFFEFDF)
- Decided by / date: the user, 2026-11-24 (T1c2); confirmed by the corpus's written maps (E14 T7c2, 40 Witch Huts in 25 cases)

### RMG-QUIRK-17 — The road flood's monolith jumps: one-way both ways, anchor to anchor
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 14, `rmg_roads_lay` 0x548290, `rmg_road_cost_flood` 0x547880 (RMG-RDR-003); survey §2.5
- Original behavior: the road flood treats a one-way monolith as two-way and jumps to the far monolith's position (its anchor, a blocked cell of the 3×2 sprite, not its entrance); the walk back then paints the jump like any other step: one straight road between two linked monoliths that share a row or column, across whatever lies between (the painter refuses only water and rock), from and onto the anchors (E14 T6c; the oracle's too: 2 to 58 road cells on blocked cells in 5 of the 25 corpus maps).
- Intended/expected behavior: one-way monoliths followed in their direction only; a jump lands on the far monolith's entrance and no road is painted across it (each side's road ends at its monolith's entrance).
- Impact: gameplay-altering (minor: where roads run; a road across open land between aligned monoliths lowers the movement cost where no path runs); cosmetic under objects
- Sources: code reading (survey §2.5); observation (the phase oracle's step-14 dumps, E14 T6c)
- Flag: `quirk.rmg.roads_one_way_monoliths` (registry position 75, E14 T6d2, decisions 25 and 28)
- Defaults: faithful = on, fixed = off (a one-way entrance leads to its exits only, an exit nowhere; every jump, two-way too, lands on the far monolith's entrance; the walk back ends the painter at a jump, so each side's road ends at its monolith's entrance)
- Regression test: on, since E14 T6c: `h3-rmg`'s `monoliths_reach_their_list_and_subclass_both_ways` (an exit's flood reaches its entrance at + 50) and `h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end` (RMG-RDR-003, -004); off, since E14 T6d2: `monoliths_off_lead_one_way_to_entrances_and_no_road_crosses_a_jump` (two-cell monoliths: from the exit's side the entrance's unreached, the jump landing on the exit's entrance, no road on the anchors or the wall between; as read the road runs straight across both) and the two-way half of `monoliths_reach_their_list_and_subclass_both_ways`. Measured off (E14 T6d2, the corpus to the end): 6 of 25 differ from step 14 (`m2-3p-c2-islands`, `l1-4p-a`, `xl1-6p-c2`, `xl2-4p-seed0`, `xl2-8p-t4-islands` in draws and cells, `xl1-4p-seed1` in cells only).
- Decided by / date: the user, 2026-11-24 (T1c2); widened to the jumps' landing and straight run by the user, 2026-12-02 (E14 decision 28); the anchor-to-anchor runs confirmed by step 14's corpus (E14 T6c), the one-way half unconfirmed

### RMG-QUIRK-18 — A zone of town type -1 values neutral creatures
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: `rmg_creature_generator_value` 0x534310, `rmg_dwelling_generator_value` 0x5347F0, `rmg_seer_creature_value` 0x534AF0 (the creature rewards', dwellings' and seer huts' creature rewards' value test against the zone generator's +0x8 town type); RMG-OBJ-003; survey §2.1
- Original behavior: a zone generator's town type can be -1 (step 1's draw, RMG-QUIRK-12); the neutral creatures (town -1) then pass the creature and dwelling value test as the zone's own town.
- Intended/expected behavior: neutral creatures valued as of another town.
- Impact: gameplay-altering
- Sources: code reading (survey §2.1)
- Flag: `quirk.rmg.neutral_town_value` (registry position 68, E14 T5c)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `each_kind_values_itself_for_a_zone` (both halves: a neutral creature reward and dwelling valued by a zone of town type -1 with the flag, refused without; E14 T5c); `h3-pack-rmg`'s `the_originals_object_generators_follow_the_format` (the profiles: the Troll's reward 15 360 in `faithful`, -1 in `strict-fixed`). Step 10 (E14 T5d) reads it
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed

### RMG-QUIRK-19 — Shipyard sites counted more than once
- Class: fix-optional (the user, 2026-11-24, T1c2)
- Context / rules affected: step 6, a water connection: `rmg_shipyard_site_fits` 0x541960 and the draw `rmg_shipyard_site_draw` 0x541D6C; survey §2.3
- Original behavior: a site found from several neighbouring cells enters the list once per cell, so it is drawn by that weight.
- Intended/expected behavior: each site once.
- Impact: gameplay-altering (minor)
- Sources: code reading (survey §2.3)
- Flag: `quirk.rmg.shipyard_sites_repeated` (registry position 65, E14 T4d2)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `a_shipyard_takes_a_shore_site_and_guards_its_entrance` (both halves: three sites drawn among, two; E14 T4d1); the corpus's 8 cases placing shipyards run it on
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed

### RMG-QUIRK-20 — A pile's box one cell past its zone (retired: not a quirk)
- Class: none: considered, not a quirk (retired by the user, 2026-12-01, E14 decision 22; before: fix-optional, the user, 2026-11-24, T1c2)
- Context / rules affected: step 10, `rmg_pile_place_in_zone` 0x5470D0; survey §2.4. E14 T5d's reading: both boxes' greatest are already + 1 (`rmg_zone_bounds_compute` 0x53BC40, `rmg_pile_bounds_compute` 0x535DF0), so the box ends at the zone's greatest cell at most and as read `faithful` equals the intended. T5d measured (the 25 corpus cases before each one's first hook / 200 port-only runs before theirs): no placed pile's box passes its zone generator's box or its zone's cells (0 of 1 603 / 10 411; whole runs 0 of 6 173 / 52 432), the zone generator's box is the zone's cells' extent + 1 at every placing, and 73 / 526 boxes end on the zone's greatest column or row (the bound reached, never passed)
- Original behavior: the pile's offsets run to the zone's maximum + 1 − the pile's size, so its box may end one cell past the zone's; the fit test still applies.
- Intended/expected behavior: the box inside the zone's.
- Impact: none (the box never passes the zone's: T5d's reading and measurement)
- Sources: code reading (survey §2.4)
- Flag: none (never registered; the name `quirk.rmg.pile_box_past_zone` unused)
- Regression test: the `faithful` side since E14 T5d (`h3-rmg`'s `the_offsets_keep_the_box_in_the_zones_box`; the point `Pile::place_in_zone` in `treasures.rs`); the flag at T5e
- Decided by / date: the user, 2026-11-24 (T1c2); retired: the user, 2026-12-01 (E14 decision 22)

### RMG-QUIRK-21 — Cosmetic: the painters' pictures, rivers under objects, the description
- Class: fix-optional, **one flag for all** (the user, 2026-11-24, T1c2)
- Context / rules affected: the terrain painter (steps 3, 6, 11, 15), the road and river painter (14, 15), step 13's score (RMG-OBS-006), step 15's rivers, the writer's header; survey §2.4, §2.5, §2.7.2 to §2.7.4
- Original behavior:
  1. `terrain_painter_queue_neighbours` 0x5B50F0 tests the axes with an else-if: when N is queued S is not re-tested (E after W likewise), so a foreign neighbour the new cell has pinched may stay a 1-wide strip.
  2. The last pass's group 3 gives sand-corner shape 8 with the mirroring inverted where one side is a dirt border.
  3. `road_river_rect_clear` 0x4FA080's right column stops one row short when the cleared cell lies on the map's second-last row: that corner neighbour keeps a stale picture.
  4. Rivers test no objects or obstacles: a river can run under them.
  5. The description prints the town of the colour's index, not the town chosen, and "humans" counts the computers too.
  6. Step 13's obstacle score never reads the Overlap column (`rmg_obstacle_score` 0x536BC0 sets a blocking cell's flag to 1 at 0x536D34, losing its 2 and 4): an obstacle whose blocking cell lies on another object's blocked cell scores that row's Adjacent value instead of its Overlap value (−5000 for 9 027 of AB's 11 881 pairs), so obstacles stack their bodies on others' where the table refuses it; passability is the same either way (E14 T6a; survey §2.4, "The score as read whole"; the user, 2026-12-01, E14 decision 26).
  7. The river view marks a river cell's surroundings (bit 31 on its 3 × 3, bit 30 cleared on its 5 × 5's riverless cells) only when it writes a picture (slot 1), never when only the type is set (slot 2): a new river cell whose stored picture already fits gets no marks of its own, so a later lower course may run beside it or end on a stale bit 30 next to it (E14 T6c; measured at T6d1, `faithful`, the corpus and 200 port-only runs: (`faithful`, the corpus and 200 port-only runs): river cells typed without a picture written on them 0 of 2 080 and 4 of 16 399 (in 4 runs; e.g. XL, one level, 7 humans, no water, strong monsters, SoD, seed 1 700 155 628, "Ring"); every river cell still has bit 31 (from a neighbour's picture); no later lower course entered a cell beside such a cell nor ended on a bit 30 within its 5 × 5: no effect measured; the user, 2026-12-02, E14 decision 30).
- Intended/expected behavior: the pictures as the neighbours give them, rivers on cells without objects (E14 T6d1: their ends excepted, a source's cell under its lake or Gem Pond; the seeds under the Water Wheel untested as read), the description's town and count as chosen (E14 T7c3: the humans the colours the setup marks human, the computers the rest of the players and the computers, an agent decision), the obstacles' Overlap values read, every river cell painted marked.
- Impact: cosmetic
- Sources: code reading (survey §2.5, §2.7.2, §2.7.3, §2.7.4; 5 re-read at E14 T7a: the description's sprintf at 0x549DF6 takes +0xF48 before the colour loop recounts it, and the town choice's name is `rmg_town_names` 0x68272C indexed by the colour at 0x549FBA)
- Flag: `quirk.rmg.cosmetic` (registry position 59, E14 T3c)
- Defaults: faithful = on, fixed = off
- Regression test: the painter's half (1, 2) since E14 T3e: `h3-rmg`'s `the_cosmetic_flag_queues_both_and_keeps_group_3s_mirroring` (both behaviours), the corpus's step 3 with the flag on (`faithful`); 6 since E14 T6b: `h3-rmg`'s `the_overlap_column_is_read_only_with_the_cosmetic_flag_off` (both behaviours: on, a blocking cell over another object's blocked cell adds the row's Adjacent value; off, the store at 0x536D34 skipped, so the cell keeps its flags 2 and 4 and adds the Overlap value, −5000 for an object without a row, its depth compared too), the corpus's step 13 with the flag on (`h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14`); 3 since E14 T6c: `h3-rmg`'s `the_right_column_is_fitted_whole_only_with_the_cosmetic_flag_off` (both behaviours: on, a road cleared on the map's second-last row leaves the right column's last-row cell unfitted, a diagonal corner's stale shape 5 kept; off, that cell fitted again, shape 4; `Brush::clear` in `strokes.rs`), the corpus with step 14 (`h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end`); 4 since E14 T6d1: `h3-rmg`'s `rivers_run_under_objects_only_with_the_cosmetic_flag_on` (both behaviours: on, a course runs under an obstacle; off, a course refuses a neighbour holding an object, its list not empty (an object's blocked cell or entrance, obstacles included), before the draw, unless it carries the course's target bit, so the upper course still ends on a source's cell under its own object), the corpus's step 15 with the flag on; 5 since E14 T7c1 as read, both sides since E14 T7c3: `h3-pack-rmg`'s `a_generated_map_is_written_with_its_packs_texts` (on: red's town choice named by its index, the players as run as the humans; off: the town chosen named, the humans the colours the setup marks human and the rest of the players among the computers; the corpus has no town choice); 7 since E14 T6d1: `h3-rmg`'s `the_river_view_marks_its_surroundings` (both behaviours: on, a corner whose stored picture fits typed without marks; off, the cell visited marked, its 3 × 3's bit 31 and bit 30 cleared above it; `Brush::visit` in `strokes.rs`), the corpus's step 15 with the flag on
- Decided by / date: the user, 2026-11-24 (T1c2); unconfirmed; 7 joined (the user, 2026-12-02, E14 decision 30)

### RMG-QUIRK-22 — 8XM8's decimal zone ids (a data quirk)
- Class: fix-optional, data (the user, 2026-11-24, T1c2)
- Context / rules affected: both `rmg.txt` tables (AB's and SoD's), template 8XM8; the harvest (increment 2, `packs/ab/rmg.toml`, `packs/sod/rmg.toml`); survey §3.1
- Original behavior: six connection rows give their first zone as 5.9, 6.3, 6.7, 7.1, 7.5 and 7.9 (a filled series); `c_atoi` reads 5, 6, 6, 7, 7, 7, so human start 8 has no connection, starts 5 and 7 three, 6 two.
- Intended/expected behavior (a documented guess): every start zone has two rows to its own treasure zones in the table (1 to 17 and 18, 2 to 23 and 24, … 5 to 35 and 36), and the six rows continue it: 6, 6, 7, 7, 8, 8 (6 to 37 and 38, 7 to 41 and 42, 8 to 47 and 48).
- Impact: game-breaking for one player (a start zone without any connection) on that template
- Sources: original data (`rmg.txt`, both archives; survey §3.1)
- Flag: `quirk.content.rmg_8xm8_zone_ids` (the pack keeps the values as read and an override gated by the flag, ADR-0007 amendment E04b T8e)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-pack-rmg`'s `eight_xm8s_zone_ids_follow_the_flag` (the packs' rmg part in `faithful` and `strict-fixed`, AB's tables and SoD's) and its `original_data` check (`--with-original-data`: `strict-fixed` differs from the text tables by these six ids only); the override is the gap-fill's `data_quirks.rmg_zone_ids`, harvested into `packs/ab/rmg.toml` (E14 T2b, 2026-11-25)
- Decided by / date: the user, 2026-11-24 (T1c2); original data, confirmed

### RMG-QUIRK-23 — A start zone without a colour town takes a neutral main town
- Class: no flag (the user, 2026-11-24, T1c2: as the original, in every profile)
- Context / rules affected: steps 4 and 5 (`rmg_zone_first_town` 0x544A50, `rmg_zone_towns_place` 0x544AE0) and the writer's player block (`rmg_write_header` 0x549CB0); the game's start (`main_town_heroes` 0x4CA040); TWN-SET-001 (the player's main town, the town lane); survey §3.3.4
- Original behavior: a colour's main town is its start zone's first town placed (zone generator +0x30), written at the town's entrance as the editor writes it. When the zone asks for no town of its colour (SoD's and AB's Dragons, zone 32: purple's computer start with neutral densities only), that town is neutral: purple's main town is a neutral town. The original starts such a map (observed on `l2-2p-c4-islands`, T1c2): the town stays neutral, purple's generated hero stands on its entrance as its visitor, purple owns no town; `main_town_heroes` matches the town by its entrance without an owner test.
- Intended/expected behavior: as the original (no fix chosen: a `fixed` variant would be a map the original never makes, and the map is playable as written).
- Impact: gameplay-altering (that colour starts without a town, a hero at a neutral town's gate)
- Community status: unknown
- Sources: code reading (survey §2.5, §3.3.4); observation (the oracle's `l2-2p-c4-islands`, the game's memory after the start; T1c2)
- Flag: none (the rule in every profile)
- Defaults: faithful = original, fixed = original
- Regression test: steps 4 and 5 (E14 T4b): `h3-pack-rmg`'s `a_start_zone_without_colour_towns_takes_a_neutral_first_town` (`l2-2p-c4-islands`: purple's first town a neutral castle, by step 5's densities, the corpus's comparison); the writer's half since E14 T7c1 (read at T7a: the header's colour loop writes the town at the zone's +0x30 whatever its owner, 3 neutral main towns of 1 944 over the corpus and 298 port-only runs, survey §2.5): `l2-2p-c4-islands`' header names purple's neutral castle its main town as the original's (`clients/capture/rmg/kept.txt`'s `head=`, `h3-pack-rmg`'s `the_islands_draw_and_dump_as_the_phase_oracle_to_the_end`); the game's start on such a map waits for the town lane (its inbox: whether `GameSetup::validate` accepts a main town of another owner, as the original does)
- Decided by / date: the user, 2026-11-24 (T1c2); confirmed (observation)

### RMG-QUIRK-24 — A start zone without Ownership marks a phantom human start 7
- Class: fix-optional (the user, 2026-11-25, E14 T2c)
- Context / rules affected: `rmg_generate_map` 0x549930's positions (0x5499BF to 0x5499F9, RMG-TPL-008); AB's tables (also SoD's, which keep them): 2SM2i(2)'s human starts 3 and 5, 2SM0k's computer starts 3 to 8, whose Ownership (column 13) is empty; survey §2.1, §3.1
- Original behavior: a start zone's position is its Ownership less 1, -1 for these. The zones' pass marks `human[p]` and `start[p]` (two eight-byte arrays at ebp-0x14 and ebp-0xC); for -1 its `start[-1]` is `human[7]` and its `human[-1]` a byte of the colours' list, which is written over next. So any such zone, human or computer start, adds a human start at position 7, which no zone has: with 2SM2i(2) and three players the third player's colour goes to position 7 and the two zones without Ownership stay without a colour (position -1 reads +0xEE0, -1); with four the starts run out (RMG-QUIRK-4).
- Intended/expected behavior: a zone without Ownership marks no start.
- Impact: gameplay-altering (a player without a start zone; what steps 4 and 5 and the writer then give that colour and those zones is read with their steps)
- Community status: unknown
- Sources: code reading (E14 T2c, `rmg_generate_map` 0x5499A1 to 0x549ACD; a second look by a fresh agent's re-read); observation (E14 T3a, the oracle's corpus cases `s1-3p-2sm2i2`, `s1-2p-2sm0k`, `s1-1p-c1-2sm0k`, `docs/lanes/rmg/ORACLE.md`): with 2SM2i(2) and three players the original writes a map whose description says three humans and whose player block has two, red and blue with their main towns, tan (the third) neither playable nor with a town; 2SM0k with two players, and with one and a computer, gives both their main towns (the phantom start 7 unused there)
- Flag: `quirk.rmg.unowned_start_seventh` (registry position 53)
- Defaults: faithful = on, fixed = off
- Regression test: `h3-rmg`'s `a_start_without_ownership_marks_the_eighth_human_start`, `h3-pack-rmg`'s `two_sm2i_2_gives_the_third_player_a_seventh_start` (both profiles)
- Decided by / date: the user, 2026-11-25 (E14 T2c); confirmed by the oracle (E14 T3a: the third player without a start zone is left out of the written map)

### RMG-QUIRK-25 — A zone whose fill finds no free cell keeps only its border cells
- Class: fix-optional (the user, 2026-11-27, increment 3's checkpoint, E14 decision 11)
- Context / rules affected: step 2's fill, `rmg_zone_flood_fill` 0x53D380 and its tail 0x53D640 (RMG-ZON-013); steps 4 on, which place a zone's towns, mines and treasures in its cells; survey §2.2
- Original behavior: the fill starts at the zone's centre (or the cell left of it when the centre is not free); when both lie on borders, the zone gets no cell from its fill, only its border cells (T3b's corner case). In the corpus 20 zones in 6 of the 24 cases (T3d's count): 13 water zones and 7 land zones (`xl1-4p-seed1`'s zone 3, `xl2-8p-t4-islands`' zone 4, five of `xl2-4p-seed0`'s).
- Intended/expected behavior: a zone's region filled from a free cell of it, so that its objects have room.
- Impact: gameplay-altering for a land zone (its towns, mines and treasures on its border cells only); a water zone's cells are painted water either way. **T4b:** both corpus land zones that are start zones get no town in the original (steps 4 and 5 equal the oracle's): `xl1-4p-seed1`'s zone 3 (human start 4, 133 border cells) and `xl2-8p-t4-islands`' zone 4 (human start 5, 225), two human players without a town
- Sources: code reading (survey §2.2, T3b); observation (the phase oracle: the port, equal to the oracle on step 2, counted the cases, T3d; on steps 4 and 5, T4b)
- Fix (E14 T4b, survey §2.2 "Steps 4 and 5 as ported (T4b)"): with the flag off, a fill whose start and the cell left of it are not free starts at the free cell of the level nearest the zone's centre (squared distance, the first row by row) outside the free regions in which the later zones' fills start (their start, or its left cell); none, no fill. The regions of the zones filled before are no longer free, so a zone never takes another zone's region; an orphan region (no zone's fill starts in it) goes to the nearest such zone
- Flag: `quirk.rmg.fill_start_on_border` (registry position 61, E14 T4b)
- Defaults: faithful = on (the original's border cells only), fixed = off (the fix above)
- Regression test: `h3-rmg`'s `a_fill_whose_start_lies_on_borders_starts_from_a_free_cell_by_the_flag` (both sides, a claimed region left alone, no free cell left), `h3-pack-rmg`'s `a_zone_whose_start_lies_on_borders_gets_its_region_by_the_flag` (both profiles: `strict-fixed` gives both start zones their region and colour's town); the faithful side is the corpus's steps 2 to 5 (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14`)
- Decided by / date: the user, 2026-11-27 (increment 3's checkpoint)

### RMG-QUIRK-26 — A one-way monolith connection's entrances share their channel's exits
- Class: fix-optional (the user, 2026-11-27, E14 decision 12)
- Context / rules affected: step 6, `rmg_connection_by_monoliths` 0x542CE0 and `rmg_zone_connections_make` 0x543240's index (RMG-CON-017); the game's channels (ADV-TEL-002, -003); survey §2.3
- Original behavior: a one-way connection takes entrance and exit prototypes of one index, so one channel, and places an entrance and an exit in each zone: each entrance leads to either exit, its own zone's among them. The index wraps after the two-way and one-way prototypes (AB 6, SoD 16), so a later connection shares a channel's monoliths with an earlier one.
- Intended/expected behavior: each entrance leads to the other zone.
- Impact: gameplay-altering (a hero may come out in the zone he left; channels mixed across connections)
- Sources: code reading (survey §2.3, E14 T4a)
- Flag: `quirk.rmg.monolith_channels_shared` (registry position 66, E14 T4d2)
- Defaults: faithful = on (as read), fixed = off: each direction its own channel where one is free (E14 T4d1, the smallest fix): a one-way connection at channel j that is not the cycle's last takes the next, j + 1, for the other zone's entrance and this zone's exit (this zone's entrance and the other zone's exit keep j), so each entrance's only exit is in the other zone; the index then moves by 2. At the last channel no channel is free and it keeps one; the wrap after n45 + n43 (channels of earlier connections used again, two-way ones too) stays, no channel being free then. The placings and their draws are the same in number and order, only the prototypes differ
- Regression test: `h3-rmg`'s `one_way_monoliths_share_a_channel_or_take_two_by_the_flag` (both halves, the last channel's) and `pass_2_moves_the_monolith_index_by_the_channels_taken` (the index by 1 or 2; E14 T4d1); on, the corpus's 3 cases with one-way monoliths (`l1-4p-a`, `xl1-6p-c2`, `xl2-8p-t4-islands`) equal the oracle's step 6
- Decided by / date: the user, 2026-11-27 (E14 decision 12)

### RMG-QUIRK-27 — The Keymaster colour nobody initialises: no Border Guard, no Keymaster's Tent
- Class: fix-optional (the user, 2026-11-30, E14 decision 17)
- Context / rules affected: step 6, `rmg_border_guard_place` 0x540D60 (RMG-CON-019) and `rmg_monolith_border_guard` 0x542B00; step 10, the Keymaster's Tents' generator (`rmg_keymaster_generator_value` 0x534FA0, generator 7, increment 5); survey §2.1, §2.3
- Original behavior: the generator is `rmg_generate_and_write` 0x54BF60's stack object (0x14E0 bytes at ebp − 0x14EC), and neither `rmg_generator_create` 0x537B10 nor `rmg_generator_base_init` 0x536070 nor the caller writes the Keymaster colour +0xF5C; its only writes (0x540F6C to 0x540FA3, `rmg_keymaster_guard_pile_place` 0x54BA22 to 0x54BBC1, `rmg_generator_remove_object` 0x54BD47 to 0x54BD7E) follow a placed tent. Its first read is the stack's leftover word: `rmg_border_guard_place` seeks the Keymaster's Tent prototype whose subtype equals it, finds none and returns −1 before any object, mark or draw (0x540DBF), so the connection takes its guard monster; step 10 values a tent only while +0xF5C is its colour (0x534FA6), so it never offers one. Observed: the seven flagged oracle maps of E14 T4d1 (Ready or Not, Worlds at War) place no Border Guard and draw nothing at 0x542A8F (T4d1 read it as "the tents find no room"); no corpus map holds a Keymaster's Tent or Border Guard (survey §3.3.2's census); players report that neither ever appears on the original's random maps (the Heroes wiki, "Random Map", Adventure Map). The monoliths' Border Guard still runs the joining again (`rmg_zone_paths_connect` 0x5405D0) before its colour test.
- Intended/expected behavior: the colours handed out from 0 (the code's own reset at 0x540F6C: 0, then the first colour not marked in +0x1100): a flagged connection gets its Border Guard and its Keymaster's Tent, step 10 offers tents.
- Impact: gameplay-altering: the templates' Border Guard connections (Gauntlet, Ready or Not, Worlds at War: rmg.txt column 80) and step 10's tents never appear; with the fix on, RMG-QUIRK-7's and -8's behaviours become reachable.
- Community status: known as an observation (Heroes wiki, "Random Map": Border Guards and Keymaster's Tents never appear on random maps); its cause not stated there
- Sources: code reading (E14 T4d2: the constructor, the stack frame, every write of +0xF5C); observation (ORACLE.md: E14 T4d1's seven maps, the census); wiki (https://heroes.shoutwiki.com/wiki/Random_map)
- Flag: `quirk.rmg.keymaster_colour_unset` (registry position 67, E14 T4d2)
- Defaults: faithful = on (no colour: the word's value was not measured; any value that is no tent's subtype behaves alike, and the oracle's maps and the players' reports show none that is), fixed = off (+0xF5C 0 at the start).
- Limits (documented): a second map in one game, or another environment's stack, could leave a word that is a colour 0 to 7; not seen.
- Regression test: on, `h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14` (`m1-2p-ready`'s three flagged connections made by land without a Border Guard, as the oracle's) and `h3-rmg`'s `a_land_passage_without_its_border_guard_falls_back_as_read` (no colour: nothing placed or drawn, the monster); both halves, `h3-rmg`'s `the_keymaster_colours_are_handed_out_from_0` and `monoliths_border_guards_join_the_zones_again_first` (on, the joining again but no guard; off, the guards placed); off, the placed guard in `a_land_passages_border_guards_take_the_next_colours_and_ring_themselves`, `gates_border_guards_mark_the_cells_beside_them` and `a_shipyards_border_guards_take_their_tent_in_the_far_zone` (E14 T4d2)
- Decided by / date: the user, 2026-11-30 (E14 decision 17)

### RMG-QUIRK-28 — The towns counted per zone by the zone's town type
- Class: fix-optional (the user, 2026-12-01, E14 decision 20)
- Context / rules affected: the count between steps 8 and 9, `rmg_generate_map` 0x549BAE to 0x549C0C inline (RMG-CON-022); its readers in step 10, `rmg_creature_generator_value` 0x534310, `rmg_dwelling_generator_value` 0x5347F0, `rmg_seer_creature_value` 0x534AF0 (RMG-OBJ-003, increment 5); survey §2.4 ("Step 9 as ported (T5b)"'s quirk candidate)
- Original behavior: +0xF60 and the nine words +0xF64 count the zone generators with a town (+0x3C), each once by its own town type (+0x4), not the towns: a zone generator counts once however many towns it holds and whatever their types (a neutral town's type redrawn by step 5, 0x544DEC and 0x544E22). A zone generator of town type −1 (a zone without town types, its towns drawn among all) indexes +0xF64 − 4, +0xF60 itself: it counts twice in all and in no type. Step 10's creature Pandora's Boxes, dwellings and seer huts' creature rewards raise a creature's value by its town's share s / +0xF60, so that share is smaller on such maps.
- Intended/expected behavior: the towns counted: each once in all and once by its own type.
- Impact: gameplay-altering (step 10's creature, dwelling and seer hut values, so which objects step 10 chooses); 29 shipped template zones ask for towns with no town type allowed (Ring's 8, Dragons' 18, one each in Ready or Not, Worlds at War, Newcomers); 4 corpus cases (`m2-2p`, `l2-2p-c4-islands` 18 such zone generators each, `l1-4p-c` 4, `m1-2p-ready` 1)
- Sources: code reading (survey §2.4, E14 T5b; the count's port, `h3-rmg`'s `towns::counted`)
- Flag: `quirk.rmg.town_count_by_zone` (registry position 69, E14 T5c)
- Defaults: faithful = on (as read), fixed = off: each town steps 4 and 5 placed counts once in +0xF60 and once in +0xF64 by its own type, its placed town object's subclass (its prototype's subtype, 0 to 8), whatever its zone generator's type; a zone generator's own type and +0x3C are not read. The count sees the placed towns (the generator's town list), so no zone type stands in for a town's.
- Regression test: `h3-rmg`'s `the_towns_are_counted_by_their_zone_generators_town_type` (on) and `the_towns_are_counted_by_their_own_type_with_the_fix` (both halves over one placing: on 3 in all, type 2 once; off 5, types 2, 4, 6, 7); through the profiles, `h3-pack-rmg`'s `arbitrary_settings_never_panic` (`faithful` per zone generator, `strict-fixed` per placed town by its object's subclass); on, `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14` stays equal (the counts change no draw or mark before step 10; E14 T5c)
- Decided by / date: the user, 2026-12-01 (E14 decision 20); confirmed by step 10 (E14 T5d): with the counts as read the 25 corpus cases draw as the original's up to their first placed hook, with the towns placed 6 differ before it (`m2-2p`, `l1-4p-c`, `l2-4p`, `l2-2p-c4-islands`, `xl1-4p-seed1`, `m1-2p-ready`: the four above and both Dwarven Tunnels cases)

### RMG-QUIRK-29 — A pile's guard frees the cells round a shifted cell
- Class: fix-optional (the user, 2026-12-01, E14 decision 22)
- Context / rules affected: step 10, `rmg_pile_guard_place` (0x535405 reads the template the marks' loop left in a register, the last treasure's, not the monster's), `rmg_pile_fits_at`; RMG-TRS-006, -007; survey §2.4. Found by E14 T5d (W3); ported as read (`treasures.rs`'s `Pile::guard`). T5d measured (the 25 corpus cases before each one's first hook / 200 port-only runs before theirs): offsets (1, 0) in 45 of 490 / 425 of 3 254 placed guarded piles (9 % / 13 %), never another (the last treasure of 15 classes)
- Original behavior: the guard's freed cells (its 8 neighbours and the cells beyond) are taken round its cell less the last treasure's entrance offsets, and that cell is stored as the guard's entrance, which the fit test keeps in 1..W − 2 and away from monsters: after a treasure entered off its anchor, the guard's east marks stay and become obstacles at the commit and cells up to three columns west are kept free. On the map a kept-free way to a treasure that avoids the guard's 3 × 3 exists in 20 % of these piles (9 of 45 / 84 of 425), against 3–4 % of guarded piles without the shift: **the treasure reached round its guard**.
- Intended/expected behavior: the cells freed round the guard's own cell (offsets (0, 0)), its own cell stored as its entrance.
- Impact: gameplay-altering (guarded treasure reachable without the fight, as RMG-QUIRK-15, far more often)
- Sources: code reading (survey §2.4, E14 T5d); the corpus's draws equal the phase oracle's with it as read
- Flag: `quirk.rmg.pile_guard_shift` (registry position 71, E14 T5e, decision 21)
- Defaults: faithful = on, fixed = off: offsets (0, 0), the cells freed round the guard's own cell and that cell recorded as its entrance (the monsters' and Border Guards' templates have their entrance at their anchor, so this is also the guard's own template's offsets); a Keymaster's Tent's Border Guard alike (`Pile::guard` serves both). Measured alone (E14 T5e, the corpus): step 10 changes in 20 cases of 25, steps 1 to 9 never.
- Regression test: on, `h3-rmg`'s `the_guard_frees_round_the_last_treasures_offsets` and the corpus to step 10 (`h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14`, since E14 T5d); off, `the_guard_frees_round_its_own_cell_with_the_fix` (the same draws, the guard's own cell recorded, its marked neighbours freed); through the profiles, `arbitrary_settings_never_panic` (`strict-fixed`) and `the_corpus_with_the_piles_fixed_differs_from_step_10_on` (the three flags off: the oracle's draws and dumps through step 9 in all 25, step 10 changed in 22; E14 T5e)
- Decided by / date: the user, 2026-12-01 (E14 decision 22)

### RMG-QUIRK-30 — A pile's way in may lie in another zone
- Class: fix-optional (the user, 2026-12-01, E14 decision 22)
- Context / rules affected: step 10, `rmg_pile_fits_at` (the way in: the last entrance beside a free ring cell over a map cell kept free, its zone not tested); RMG-TRS-007; survey §2.4 ("The pile ring", T5a). Ported as read (`treasures.rs`'s `Pile::fits_at`). T5d measured (as RMG-QUIRK-29): of the placed piles 22 / 92 take a first way in of another zone, 8 / 34 (0.5 % / 0.3 %) have none in their own
- Original behavior: a pile of zone A can open into a neighbouring zone B: a player in B takes A's treasure without passing the A–B connection and its guard.
- Intended/expected behavior: the way-in cell in the pile's zone (with the test, 5 / 25 placed piles go elsewhere, 3 / 13 are not placed).
- Impact: gameplay-altering (minor: a zone's treasure budget reachable from its neighbour)
- Sources: code reading (survey §2.4, E14 T5a)
- Flag: `quirk.rmg.pile_way_in_other_zone` (registry position 72, E14 T5e, decision 21)
- Defaults: faithful = on, fixed = off: the way in also needs its map cell's zone byte to be the id of the zone the pile is placed in (a band's zone, or a hook's near zone); the next neighbour is tried, none refuses the offset. Measured alone (E14 T5e, the corpus): step 10 changes in 11 cases of 25, steps 1 to 9 never.
- Regression test: on, `h3-rmg`'s `a_pile_fits_where_its_footprints_way_in_and_ring_allow` and the corpus to step 10 (since E14 T5d); off, `a_piles_way_in_keeps_to_its_zone_with_the_fix` (a way in of zone 1 refused, one in the zone beside it taken); through the profiles, `arbitrary_settings_never_panic` (`strict-fixed`) and `the_corpus_with_the_piles_fixed_differs_from_step_10_on` (the three flags off: the oracle's draws and dumps through step 9 in all 25, step 10 changed in 22; E14 T5e)
- Decided by / date: the user, 2026-12-01 (E14 decision 22)

### RMG-QUIRK-31 — Rocks and reefs on the sea a zone wall leaves unprotected
- Class: fix-optional (the user, 2026-12-01, E14 decision 27)
- Context / rules affected: step 6's walls (`rmg_zone_borders_close` 0x53F880, RMG-CON-005: beside a wall, water, of a water zone or of none, loses bit 27 with the walled cell's other 3×3 empties; survey §2.3) and step 13's score (`rmg_obstacle_score` 0x536BC0 refuses a blocking cell only where bit 27 is set; RMG-OBS-006; survey §2.4, "Bit 27 on water beside a wall", E14 T6a). Ported as read (T4c's walls, T6b's `obstacles.rs`). **T6b measured** (the ring: water without bit 27 when step 13 starts; a strait: a component of passable water, 8-connected, split by step 13): the corpus (the port equal to the oracle there): 161 of 34 209 obstacles in 9 of 25 cases (rocks 147: 35, reefs 161: 126) put a blocking cell on 250 of the 3 751 ring cells; 3 cases split a sea, `m2-4p` (1 799 cells into 1 613, 169 and 2), `xl2-8p-t4-islands` (56 into 35, 11 and 1), `xl1-4p-seed1` (one cell cut off). 98 port-only runs (S to XL, one and two levels, water normal, islands and none, seeds drawn; 2 more refused by their template): 330 of 126 721 obstacles in 38 runs (147: 58, 161: 272) on 533 of 7 923 ring cells; 9 seas split in 7 runs, 3 of them cutting off 10 cells or more (2 002 into 1 002, 967 and 15; 108 into 81, 16 and 6; 889 into 865 and 18), the other 6 at most 4; 2 pockets wholly covered. So rocks and reefs on the ring do close straits, sometimes whole sea lanes.
- Original behavior: a rock (`rand_trn.txt` row 147) or reef (161) may put a blocking cell on that ring of sea; step 13's last pass gives bit 27 back only to the ring's cells left uncovered. Seas split; a boat's lane can be cut.
- Intended/expected behavior: the sea beside a wall, water zones' water and water of no zone alike, keeps bit 27, so no obstacle stands on it (the user, E14 decision 31: decision 27 named only water of no zone, which holds little of the ring).
- Impact: gameplay-altering (where boats reach; 3 of 25 corpus maps, 7 of 98 port-only runs)
- Sources: code reading (survey §2.3, §2.4, E14 T4c, T6a); measured on the port (E14 T6b)
- Flag: `quirk.rmg.walled_sea_unkept` (registry position 76, E14 T6d2, increment 6's one re-hash, decisions 25, 27)
- Defaults: faithful = on, fixed = off: the walls leave bit 27 on water of no zone
- Regression test: on, the corpus (`h3-pack-rmg`'s `the_corpus_draws_and_dumps_as_the_phase_oracle_to_the_end`, since E14 T6b); off, since E14 T6d2: `h3-rmg`'s `a_walls_3x3_takes_bit_27_from_the_sea_only_as_read` (the sea beside a wall keeps bit 27, the zone's land loses it either way). Measured (E14 T6d2, after step 6 in `faithful`): 12 of 25 corpus cases have water a wall took bit 27 from, mostly water zones' water (e.g. `xl2-8p-t4-islands` 1 165 cells of water zones, none of no zone; the four islands cases only water zones'), so the fixed side keeps bit 27 on every water cell (decision 31); off, those 12 differ from step 6.
- Decided by / date: the user, 2026-12-01 (E14 decision 27); the fixed side widened to every water cell by the user, 2026-12-02 (E14 decision 31)

## Considered, not quirks

Reproduced in every profile, no flag (the user, 2026-11-24, T1c2: group E of the classification, and the oracle's memory bits). A later reading that shows one changes a map's gameplay re-opens it here.

| Candidate | Why not a quirk | Survey |
|---|---|---|
| `rmg_map_cell_reset` 0x530F10 leaves +0x14, +0x18, bits of +0x24, +0x28, +0x2C to memory | no map changed by them; the port zeroes them (a fresh start's first map holds 0) | ORACLE.md |
| The terrain painter's cell-word fill takes the map interface's address | never read before a load | §2.7.1 |
| `rmg_object_choose` draws a prototype per candidate generator before the choice | the stream's order, no other effect | §2.4 |
| The river floods draw per neighbour examined, a cell popped again drawing again | the stream's order | §2.5 |
| Shipyard and gate prototypes drawn before any site is sought | the stream's order | §2.3 |
| An unmirrored shape 4 keeps picture 0 without a draw | the stream and the stored picture, as read | §2.7.4 |
| Repainting redraws every painted cell; a pinched cell drawn twice; each finish re-fits the whole map; a ring gap's own-terrain diagonal redrawn | the stream's order; the pictures as the rules give | §2.7.2, §2.7.3 |
| `terrain_painter_set_cell` 0x5B4B20 never erases its own cell from set 1 | no other effect found | §2.7.2 |
| Mine sites' and the density filter's running best (the scan order decides; T5d: the filter's best is the density that last emptied the list, not the greatest kept: one up to 4/3 of it is kept without raising it) | the selection rule as it is | §2.4 |
| `rmg_connection_by_land`'s shortcut for a least cost of 1 | dead (entering costs are 10 or more) | §2.3 |
| `rmg_zone_candidates_filter`'s free-level test skips index 0 | no effect (index 0 lies on an occupied level) | §2.2 |
| Islet candidates not restricted to the zone's cells | harmless (the others are seeds at 0) | §2.3 |
| The distance flood ignores what the cells hold | the distance as defined | §2.1 |
| A tent or quest artifact taken off without delete leaves its template written | an unused template in the file | §2.4 |
| `rmg_obstacle_fill_from`'s SoD test refuses none of the 45 types | no effect | §2.4 |
| A seer hut's creature reward of another town valued -1334, not -1 | equivalent: every band's minimum is 0 or more in both tables (§3.1) | §2.1 |
| Guards per way: one per land passage and shipyard, two for gates and monoliths, each of the full value | design | §2.3 |
| Mines and treasures index the guard tables by the zone's strength plus the map's, connections by the map's alone; strength none gives no guard | design | §2.4 |
| Seer hut quests: treasure-class artifacts 0-143 only; under 20 left, no seer hut | design | §2.4 |
| A Border Guard's pile and a seer hut never go to a neighbouring zone while a farther one fits | design | §2.4 |
| Underground, every cell neither free nor holding an object becomes rock (no obstacles there) | design | §2.4 |
| Every map bans artifacts 127 and 128 besides the combination artifacts | design | §2.5 |
| Prisons draw heroes below 145 for AB and SoD (SoD's campaign heroes never) | design | §2.1 |
| A main town written at the town's entrance (`Untitled.h3m`'s towns two cells right of it) | the format's convention: the editor writes the same (553 of 553 shipped main towns), the reader expects it | §2.5, §3.3.4 |
| `rmg.txt`: connections whose four positions are empty (never kept), treasure zones with an Ownership and colour towns, zones without terrain, monster town or bands | the tables' data as the game reads them | §3.1 |
| T3b: `rmg_segment_clip` clips a side's line, not the side: a side wholly off the map whose line crosses it gives a point on the map's edge (the borders' first side and edge walk stop at it; step 2's water–water connection takes it); T3d: 104 times in 19 of the 24 corpus cases | the original's geometry, harmless and accepted (the user, 2026-11-27, increment 3's checkpoint, E14 decision 11): every profile follows it, no flag | §2.2 |
| Start zones with Ownership 0 (position −1: 2SM2i(2)'s human starts 3 and 5, 2SM0k's computer starts 3-8; their positions' mark is RMG-QUIRK-24) ask for no town of their colour: steps 4 and 5 read the colour at +0xEE0 for position −1, which `rmg_generate_map` clears to −1 and nothing writes; 2SM2i(2)'s start 3 and 2SM0k's 3 and 4 get no town, 2SM2i(2)'s start 5 and 2SM0k's 5 to 8 their one least neutral town each, a village of their drawn town type (T4b: ported, equal to the oracle) | the templates' data as the game reads them; no player owns those positions in the written map (RMG-QUIRK-24): accepted for now (the user, 2026-11-27, E14 decision 13), every profile follows it, no flag; to be compared with VCMI's and HotA's generators later | §3.1 |
| T4c: a lane's end segment whose other point lies off the map frees no 3×3: the lane's last cell on the map can stay an obstacle, the lane stopping one cell short of the edge | no reachability changed (nothing lies past the edge); a few edge cells take obstacles in step 13 (the user, 2026-11-30, increment 4's checkpoint, E14 decision 19) | §2.3 |
| T4c: the zone walls' second pass (`rmg_zone_borders_close` 0x53F880) re-marks only the walled cell, not its 3×3: no change (not ported) | a no-op; a 3×3 would be a guess that thickens every map's walls (decision 19) | §2.3 |
| T4c: a water zone's cost flood can start a seal (any zone's flood that crossed onto water next to shore land, a water zone's too) | the seal's intent, separating unconnected zones: coast cells between two unconnected water zones sealed, the open sea between them left (decision 19) | §2.3 |
| T4c: a seal paints a water cell with the first shore land of its 3×3 in row order, possibly a third zone's | cosmetic: the sealed cells are obstacles (step 13) (decision 19) | §2.3 |
| T6a: the obstacle score's beside marks are clipped to map columns and rows from 1: an object on row 0 or column 0 beside a blocking cell is not counted (its Adjacent value missed) | the map's top and left edges only (the user, 2026-12-01, E14 decision 26) | §2.4 |
| T6a: a delta site with no delta prototype for its land drops the lower course (only the site painted) | never with SoD's table (8 lines allowed on every land) (decision 26) | §2.7.4 |
| T6a: the bit 30 a lower course leaves on its cells is never a later course's end (bit 31 refuses every river cell) | no effect (decision 26) | §2.5, §2.7.4 |
| T6a (the wog lane's check, E35 WOG-Q5): a gate connection draws one gate prototype for both ends and tests neither end's land against its terrains (`rmg_map_footprint_blocked` tests water only) | SoD's one gate line (`AvTCave`) allows every land but water, so never with SoD's table; the port does the same (`plan/connect.rs` `by_gate`); ERA 2.150 fixes it for terrain-specific gate lines: a flag only when ERA's data reach the generator (E35's increment 13) (decision 26) | §2.3 |
| Both 6LM10 templates connect zone 13 to itself: made twice by monoliths with both ends in the zone (`l1-4p-a`: two one-way connections, 8 monoliths leading back into it, two channels taken from later connections; T4d1, confirmed by the oracle) | a template data quirk, as RMG-QUIRK-22: teleporters within one zone, nothing blocked (decision 19) | §2.3, §3.1 |
| T4c: a cell of cost 1 beside the joined region keeps its 1 on a later re-flood (step 9's, 0x542B00's; T5b: within every joining, step 6's too), so it is carved again | harmless, accepted (the user, 2026-12-01, E14 decision 20): every profile follows it, no flag. T5b measured (25 corpus cases, the port equal to the oracle through step 9): every carve's walk ends at a cell of cost 1, which the flood from the carve's start leaves at 1 unexpanded; reached in every case, in step 6's joining (242 of 1 341 carves are such re-carves) and step 9's (489 of 1 507); 0x542B00's joining never runs in the corpus. A re-carve walks that one cell: no mark, object or draw changes; its flood rewrites the floods around it (2 067 and 3 550 cells' fields), which can redirect the pass's later carves; a cell before the carve's start in the scan stays kept free at cost 1 (519 after step 9, 4 to 90 a case). A fix (the zero rule tested first) in step 9 alone: no draw changes, the floods in all 25 cases, the marks of 18 cells in 4 (`m2-3p-c2-islands` 9: 3 cells kept free elsewhere; 3 of bit 26 beside a path in `l2-2p-c4-islands`, `xl1-6p-c2`, `xl2-4p-seed0`); in every joining: the stream diverges in 6 cases (in step 6's connections in 4, step 7 in 1, step 8 in 1), step 6's marks differ in 6 of the other 19. No later step read so far reads step 9's costs (step 14 resets them) | §2.3 |
| T5b: `rmg_mine_place` keeps reading the last mine prototype's template (SoD's: a 3-wide sulfur mine), not the drawn mine's: the kept-free cell, the guard and the resources' row come from it | harmless, accepted (the user, 2026-12-01, E14 decision 20): every profile follows it, no flag; reached in all 25 cases; with SoD's data every mine's entrance is (1, 0), so only the resources' row differs: under a 4- or 5-wide mine its right part only (x − 3 to x + 1) | §2.4 |
| T5a: the pile ring lists a cell in a one-cell notch up to 4 times, and the guard's `rand() %` (0x5353B9) counts the repeats (`treasures.rs`'s `Pile::guard`) | harmless, accepted (the user, 2026-12-01, E14 decision 22): every profile follows it, no flag: the guard stands on a ring cell where it fits either way, only the cells' weights differ. T5d measured (the corpus before each case's first hook / 200 port-only runs): the cell drawn other than a deduplicated list's in 13 of 490 / 86 of 3 254 placed guarded piles (2.7 %) | §2.4 |
| T5a: the ring's repeats add open-to-closed changes in `rmg_map_outline_clear`'s test, so an offset that cuts nothing apart can be refused (`treasures.rs`'s `Pile::fits_at`) | harmless, accepted (the user, 2026-12-01, E14 decision 22): every profile follows it, no flag: it refuses valid offsets only, never takes a bad one. T5d measured (as above): 84 of 80 737 / 569 of 625 772 outline tests (0.1 %); 18 / 136 placed piles would go elsewhere, 18 / 78 unplaced would be placed | §2.4 |
| T5c: a creature reward's count is its level's budget over its AI value, 0 for the Azure (132) and Crystal (133) Dragons in AB and SoD, so a Pandora's Box or seer hut of 0 dragons is a generator valued 0 (a seer hut's −1333) | harmless, accepted (the user, 2026-12-01, E14 decision 22): every profile follows it, no flag: unreachable in step 10's piles. T5d measured (as above): the 8 generators tested 75 656 / 524 624 times, never kept (no ask's least below 12; −1333 fails "0 or more"). T5e: a replacement's ask (v to 1.5 v) admits a generator valued 0 only at v = 0 (a seer hut's creature reward worth 1999 to 2001; a tent's v is its table value, a hut of 0 dragons is never placed); the corpus's one replacement (`xl1-6p-c2`'s seer hut) asked 2 466 to 3 699 (a Shrine), and no treasure of the 25 cases holds a 0-count reward | §2.1 |
| T5d: a pile whose fill totals 0 (a first object of value 0, a target below 4) is no pile: `rmg_pile_build` returns false without releasing its objects (use counts stay raised, a prison's hero stays drawn) | harmless, accepted (the user, 2026-12-01, E14 decision 22): every profile follows it, no flag: never with the shipped bands (the 53 templates' 1 844 counting bands all have lows of 100 or more); increment 7's census watches other data | §2.4 |
| T5e: a removed quest artifact (its seer hut found no zone) is counted out by the class it has now, the artifact's 5 (`rmg_generator_remove_object` 0x54BCDC, its entrance's zone 0x54BD30), where its placing counted the random artifact's 65 (`rmg_seer_hut_place` moves only the use counts): +0x1110 and the zone's +0x44 end one low for 5 and one high for 65. Neither type is limited (`rmg_type_limit_map`, `_zone`: 32000) nor offered by a generator; `xl1-6p-c2`'s one removal | harmless, accepted (the user, 2026-12-01, E14 decision 23): every profile follows it, no flag: no shipped type limit or generator reads class 5's or 65's counts (increment 7's census watches other data) | §2.4 |
| T5e: a seer hut that finds no near zone while its own count drops the artifacts left under 20 gets no replacement: `rmg_seer_hut_place` sets +0x10B4 (0x54B4F1) before it values the hut's generator for the replacement (0x54B70B), which then is −1 (the ask −1 to −1 takes nothing); not in the corpus (its one failure was not blocking) | harmless, accepted (the user, 2026-12-01, E14 decision 23): every profile follows it, no flag: a valid map with one object fewer; not in the corpus (its one failed hut came before the block) | §2.4 |

## Open (classified when read)

| Candidate | What decides | Survey |
|---|---|---|
| T4c: a zone's enclosed free pockets become joined regions of their own, with no path to the rest of the zone | whether a later step places objects there (no hero can reach them): deferred to increment 7's census (decision 19) | §2.3 |
| T3b: the borders' edge walk draws straight to the re-entry point whenever it shares x or y with the current point, also across the map: a cell whose one side on the map is axis-aligned gets a straight chord over its jagged side, in both zones' ids; the cells between are reached by no fill (water on level 0, rock on level 1, as read). **T3d: never in the corpus** | cosmetic or a fix, once a census shows it (increment 7's census, E14 decision 11) | §2.2 |
| T3b: a cell with no side on the map (meant for one holding the whole map) gets the whole frame drawn in its id, also a water zone's cell wholly off the map. **T3d: never in the corpus** | whether such a cell occurs (a census) (increment 7's census, E14 decision 11) | §2.2 |
| T3b: a point inserted where a vertex already is is dropped: the second zone at one point draws the first's cell again and has none of its own. **T3d: never in the corpus** | whether two of step 2's points can coincide (a census) (increment 7's census, E14 decision 11) | §2.2 |
