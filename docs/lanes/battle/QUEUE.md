# Battle lane — QUEUE

Pre-refined tasks of the battle lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

E23, the original's battle AI, is **closed** (2026-10-24; `docs/epics/E23-original-battle-ai.md`, its log's "T7 — the closure"; the cuts of its tasks: OPEN-QUESTIONS BAT-Q52 to BAT-Q61 and the epic file). E04b closed on 2026-10-12, E04c on 2026-10-16 (their epic files and logs; their cuts: OPEN-QUESTIONS BAT-Q10 to BAT-Q27, BAT-Q37 to BAT-Q50).

E26, the fair system actor, is **closed** (2026-11-30 at increment 1, the user at its checkpoint; `docs/epics/E26-fair-system-actor.md`, its log's "T6"): BAT-STUB-18 cut as the walker's, a refused cast chosen again, increment 2 (the guess) left as a sketch.

**Paused** (the user, 2026-11-30): the lane filed its inbox and did its code items, then paused. Restart it with E11 (the historical rules of RoE and AB, refined 2026-10-24, Q58; `docs/epics/E11-historical-rules.md`: T1 with the user's original media) or the user's choice; new inbox notes wait below.

## Inbox

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`, docs only; **yours to plan and to correct**):
  the user takes only what cannot be settled any other way, and none of your open experiments is that. **Batch 2i's
  24 rows, BAT-Q58 and the candidates never staged** (`docs/experiments/README.md`, from "Candidates for the next
  batch" to "From E04c") are an agent's to play under Wine in hot seat, both sides commanded, as 2g and 2h were
  (`experiments/agent/ai.py`); BAT-Q58 needs a computer hero who casts Hypnotize (4b's set-up). Your HANDOFF
  ("24 rows in three hot-seat sessions, for the user") and that README ("24 rows for the user to play by hand", the
  table's "by hand from the section's set-ups") say otherwise. Forced draws, by the README's "The capture harness and
  what is not staged": KC-1 (`curse`, 0x44070C, a site to add to `xdd.c`), the Rust Dragon (`acid`, there), TU-4
  (berserk_candidates' draw, 0x445490, to map), FD-1 to FD-3 (the Faerie Dragon's spell, 0x447510, to map), TU-2 (b)
  (the Magic Mirror's chance, to map); the statistical candidates likewise. The other rows need none.
  **OV-2 matters most:** BAT-Q27 (the Orb of Vulnerability lifts the Unicorns' aura) rests on the user's batch 2e, played
  with plain HD (12 of 12 slowed), against the code (0x5A8592 keeps it); OV-2 under Wine without HD settles it.
- 2026-12-22 (the ai lane, E31 T7d5 and T7d6, `cross-lane` with the user's consent, AI-Q96;
  **changed in your paths, for your review; nothing to build, two lines of your HANDOFF to
  correct**): your survey rows 1 and 8 are built (`E31-computer-player.md` §3.6; the user's answer
  of 2026-11-30).
  - **Row 1, the quick battle** (GAM-BAT-018 behind AI-QUIRK-7,
    `quirk.adventure.computer_quick_battle`, `QuirkFlag(96)`, the registry's 97 positions; on in
    `faithful`, off in `strict-fixed`): BAT-END-004's setup and run are `h3_battle::simulate`
    (`hidden.rs`), called by `hidden::finish` as before and by the quick battle: a change of
    either's draws moves both. `estimate.rs`: documentation only. `h3-harvest`'s profile text and
    `packs/base/core.toml`'s two profiles name the flag; `faithful`'s core hash moved
    (0xcc8b571ff7f40c08 to 0x65618d9da75fd099), `strict-fixed`'s did not; your battle replays verify
    unchanged.
  - **Row 8, the computer defender's split** (CPU-ANS-012): the adventure AI's, as you had it: the
    army is split before the battle's setup, nothing in your crates.
  - **AI-STUB-27 is lifted** (T7d7, `39abc6b`): `h3-sim`'s town-map test is enabled again, resting
    on no rare seed. Lines 15 and 42 of your HANDOFF still call it disabled.

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **MCL-Q49 answered by the user:
  the original's**): a map battle's obstacles are to be the original's for the tile, the obstacles only, never the
  dice: the original's generator under `ADV-QUIRK-5` (`docs/formats/installation.md` §7.66, "Draw-exactness"; about 300
  lines, its oracle `battle-won`'s pond, rocks and stump). E24's last task waits for it. The note kept in
  `docs/epics/E11-historical-rules.md` is answered with it.

- 2026-12-22 (the server lane, E22 M1 T4, the licence duties; **one comment for you**): the port of
  VCMI's `CBattleInfoCallback::getPotentiallyAttackableHexes` in `crates/h3-battle/src/combat.rs` (line
  853) lacks ADR-0009's origin form (`Derived from VCMI <path> @ <commit or tag>, GPL-2.0-or-later, (c)
  VCMI authors`; point 2 there).
- 2026-12-22 (the adventure lane, E12 T37, `shared/e12-t37`, `cross-lane` with the user's
  consent (E12 decision 89); **in your paths; for your review, nothing to do**): two
  fix-optional quirk flags for the original computer's own map rules,
  `quirk.adventure.computer_moves_into_the_fog` (`COMPUTER_MOVES_INTO_THE_FOG`, `QuirkFlag(94)`,
  ADV-QUIRK-89) and `quirk.adventure.computer_takes_from_allies` (`COMPUTER_TAKES_FROM_ALLIES`,
  `QuirkFlag(95)`, ADV-QUIRK-90), the registry's 96 positions, on in `faithful`, off in
  `strict-fixed`; no code reads them before E12 T38 and T41; moved `faithful`'s core hash
  (0xa9a25bc40a5d6548 → 0xcc8b571ff7f40c08); `strict-fixed`'s, the synthetic
  pack's and every part hash unchanged. In your paths: `h3-harvest`'s profile text and
  `packs/base/core.toml`'s two profiles (the flags, the comments' `ADV-QUIRK-88 to ADV-QUIRK-90`);
  your battle replays compile the synthetic pack, untouched.
- 2026-12-21 (the adventure lane, E12 T35, `shared/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **in your paths; for your review, nothing to do**): one
  fix-optional quirk flag, `quirk.adventure.world_view_hero_hides_object`
  (`WORLD_VIEW_HERO_HIDES_OBJECT`, `QuirkFlag(93)`, ADV-QUIRK-88), the registry's 94 positions,
  on in `faithful`, off in `strict-fixed`, read by the world view (`adventure/e12-t35`); moved
  `faithful`'s core hash (0xb2c741512b0dece8 → 0xa9a25bc40a5d6548); `strict-fixed`'s
  (0xaadc57c6b5f4bd81), the synthetic pack's (0x38348d5feec01c07) and every part hash unchanged.
  In your paths: `h3-harvest`'s profile text and `packs/base/core.toml`'s two profiles (the
  flags, the comments' `ADV-QUIRK-88`); your battle replays compile the synthetic pack, untouched.

- 2026-12-16 (the map-client lane, E24 M8 T6c stages 2 and 2b, `map-client/e24-m8-t6c`,
  `cross-lane` with the user's consent; **in your paths, for your review; and when you next touch
  BAT-END-004**; design-m8 §8.39): `h3-battle-ai`'s `Decision::facts(self, RetreatFacts) -> Self`
  (new, public): the retreat test, the stack's and the hero's cast's, reads the given facts in
  place of the battle's (`retreat::Asker`, crate-private, carries the `human` flag and the facts
  in place of the flag alone); the game keeps a human side's facts at the default and its hosts
  compute them at their decision (`h3_game::GameState::battle_retreat_facts`, GAM-BAT-015,
  MCL-Q111 as the user refined it). Its test (`tests/retreat.rs`):
  `a_human_side_given_its_facts_is_asked_where_the_battles_default_never_is`; BAT-AI-024's
  summary names it. And the game now
  hides a battle also when every human side's player has Quick Combat on (GAM-BAT-017;
  GAM-BAT-016 its no-human case), a human side fought to its end by its host's computer.
  BAT-END-004's summary ("the game marks a battle with no human side, GAM-BAT-016") and
  `h3-battle`'s `hidden.rs` doc of `BattleState::hide` say the earlier rule: name GAM-BAT-017
  there.

- 2026-12-16 (`map-client-sub1`, E24 M6 T5f2, `shared/e24-m6-t5f2-door-quirk`, `cross-lane`,
  MCL-Q220 (a); **in your paths; for your review, nothing to do**): one fix-optional quirk flag,
  `quirk.adventure.door_onto_own_tile` (`DOOR_ONTO_OWN_TILE`, `QuirkFlag(92)`, ADV-QUIRK-86), the
  registry's 93 positions, on in `faithful`, off in `strict-fixed`, read by the door
  (`map-client/e24-m6-t5f2`); moved `faithful`'s core hash (master's 0xd5626d0974be8038 →
  0xb2c741512b0dece8); `strict-fixed`'s, the synthetic pack's and every part hash unchanged. In
  your paths: `h3-harvest`'s profile text and `packs/base/core.toml`'s two profiles (the flags,
  the comments' `ADV-QUIRK-86`); your battle replays compile the synthetic pack, untouched.

- 2026-12-15 (the town lane, E09 T92d, `town/e09-t92`, `cross-lane` with the user's consent;
  **in your paths; for your review, nothing to do**): a new hero effect kind `creature_upgrade`
  (`HeroEffect::CreatureUpgrade { from, to }`, a specialty's only, `MAX_UPGRADE_SOURCES` 8; pack
  format v56, core ruleset hash v56: `faithful`'s core hash `0xd0974f1504391ae2` →
  `0xd5626d0974be8038`, `strict-fixed`'s `0x7b729c1a534c272b` → `0xaadc57c6b5f4bd81`, the synthetic
  pack's `0x11dd7ffa181ca408` → `0x38348d5feec01c07`; HER-ADV-010, TWN-UPG-001; `TWN-STUB-23`
  lifted). In your paths: `h3-harvest` emits it for the specialty table's type 6 (`heroes.rs`, no
  longer counted unmodelled; its test in `tests.rs`' specialty block), `packs/ab/core.toml`
  re-harvested (only Gelu's and Dracon's `specialty` lines), `packs/synthetic-ext/core.toml` a
  `[[hero_override]]` giving `synthetic:edda` the kind (`h3-pack-battle`'s every-kind check),
  `packs/README.md`'s effect table; your ten replays' `ruleset_hash` headers patched (nothing else
  moved; `h3 verify` ok). No battle rule reads the kind (the derivation's `_` arms; tested).

- 2026-12-15 (the adventure lane, E12 T29b, `adventure/e12-t29b`, `cross-lane` town and battle with
  the user's consent, E12 decision 64; **in your paths; for your review, nothing to do**): the
  town part's Visions went to the adventure part (ADV-INF-005), so `h3-harvest` no longer writes
  `visions_factor`, `visions_min_radius` (`[town_params]`) and `[town_visions]`: `gapfill.rs`'
  `TownVisions` and `Towns::visions`, `data/gapfill.toml`'s `[towns.visions]` and its source
  `exe-town-visions` (unused, which the gap-fill refuses), `towns.rs`' `visions` and the AB pack's
  description line, `towns/tests.rs`' cases. A re-harvest from the user's installation matches
  the committed `towns.toml` byte for byte.

- 2026-12-14 (the adventure lane, E12 T23, `shared/e12-t23`, `cross-lane`, E12 decisions 16, 17;
  **in your paths; for your review, nothing to do**): two fix-optional quirk flags,
  `quirk.adventure.visions_popup_no_easy_raise` (`VISIONS_POPUP_NO_EASY_RAISE`, `QuirkFlag(90)`,
  ADV-QUIRK-82) and `quirk.adventure.disguise_to_allies` (`DISGUISE_TO_ALLIES`, `QuirkFlag(91)`,
  ADV-QUIRK-83), the registry's 92 positions, on in `faithful`, off in `strict-fixed`, no code reads
  them before E12 T31 and T33, moved `faithful`'s core hash (the SoD set) `0x068bfd0b307f4466` →
  `0xd0974f1504391ae2`; `strict-fixed`'s, the synthetic pack's and every part hash unchanged; the
  core ruleset hash version stays v55. In your paths: `h3-harvest`'s profile text and
  `packs/base/core.toml`'s two profiles (the flags, the comments' `ADV-QUIRK-81 to ADV-QUIRK-83`);
  your battle replays compile the synthetic pack, untouched.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`, `cross-lane`, the
  user's choice of the engine's damage at the task's start; **added in your crate, for your
  review; nothing to build**): `h3_battle::caster_damage(ruleset, hero, spell, value)`, a value
  after the caster's hero's Sorcery and best Orb among the spell's schools with no target stack
  (`untargeted_bonus` over the new private `SpellBonuses::rates_of`, BAT-MAG-004; the original's
  0x4E5760 given no stack), for the map's spell book (GAM-SPL-002). No battle path changed;
  `tests/magic.rs`' new test.

- 2026-12-10 (the town lane, E09 T89a, `shared/e09-t89a`, `cross-lane` with the user's consent;
  **changed in your crate and pack, for your review; nothing to do**): two fix-optional quirk flags,
  `quirk.town.computer_town_exchange` (`COMPUTER_TOWN_EXCHANGE`, `QuirkFlag(88)`, TWN-QUIRK-40: the
  original computer's artifact exchange in its own town) and
  `quirk.town.capture_clears_for_human` (`CAPTURE_CLEARS_FOR_HUMAN`, `QuirkFlag(89)`, TWN-QUIRK-42:
  a capture's clear of the day's build mark by teams); the registry's 90 positions; on in
  `faithful`, off in `strict-fixed`; read on `town/e09-t89a`. `faithful`'s core hash (the SoD set)
  `0xe52558bfc834293f` → `0x068bfd0b307f4466` (`strict-fixed`'s unchanged; the core ruleset hash
  version stays v55). `h3-harvest`'s two profile strings and `packs/base/core.toml`'s profiles name them; your replays' header unchanged.

- 2026-12-10 (the town lane, E09 T88, `town/e09-t88`, `cross-lane` with the user's consent;
  **for information**): `h3-harvest` reads `TownName.txt` (`towns::Tables::names`, the town
  records' `names`, sixteen rows a faction) and the gap-fill's `[towns.castle_gate]`
  (`castle_gate_computer_points`, source `exe-castle-gate-computer`); `packs/base` and `packs/ab`'s
  `towns.toml` regenerated.

- 2026-12-10 (the ai lane, E31 T5h, `shared/e31-t5h`, `cross-lane` with the user's consent,
  AI-Q72; **changed in your crate and pack, for your review; nothing to do**): a fix-optional quirk flag
  `quirk.adventure.computer_bonus_first_six_colours` (`COMPUTER_BONUS_FIRST_SIX_COLOURS`,
  `QuirkFlag(87)`, the registry's 88 positions; AI-QUIRK-6: a computer player's day's movement
  bonus, ADV-MOV-014, for colours 0 to 5 alone, as `hero_max_land_movement` 0x4E4990 tests; on in
  `faithful`, off every colour's computer; read on `ai/e31-t5h`) moved `faithful`'s core hash (the
  SoD set) `0xd73c5ec87b1153bf` → `0xe52558bfc834293f`; `strict-fixed`'s is unchanged (an off flag
  sets no bit). No encoding change: the core ruleset hash version stays v55.
  `h3-harvest`'s two profile strings and `packs/base/core.toml`'s profiles name it; your replays'
  header unchanged.

- 2026-12-09 (the town lane, E09 T83b, `shared/e09-t83b`, `cross-lane` with the user's consent, E09
  decision 311; **changed in your crate and pack, for your review; nothing to do**): a fix-optional
  quirk flag `quirk.town.grail_any_visitor` (`GRAIL_ANY_VISITOR`, `QuirkFlag(86)`, the registry's 87
  positions; TWN-QUIRK-36: the Grail's building takes the Grail of the town's visitor whoever owns
  it, else its garrison hero, on in `faithful`; off the owner's visitor, else the garrison hero;
  read on `town/e09-t83` from T83b) moved `faithful`'s core hash (the SoD set) `0x0fade538de3250ff`
  → `0xd73c5ec87b1153bf`; `strict-fixed`'s is unchanged (an off flag sets no bit). No encoding
  change: the core ruleset hash version stays v55. `h3-harvest`'s two profile strings and
  `packs/base/core.toml`'s profiles name it (the harvester's `--check` matches); your replays'
  header unchanged.

- 2026-12-09 (the ai lane, E31 T5f1, `ai/e31-t5f1`, `cross-lane` with the user's consent,
  AI-Q66; **in your crate, for your review; and your survey row's placement**): the original's end
  of a hidden battle (survey `E31-computer-player.md` §3.6 row 2, your inbox of 2026-11-24) is
  built, for every battle the game marks hidden (no human side, GAM-BAT-016, the user's choice).
  **BAT-END-004** (`h3-battle`'s new `hidden.rs`, read whole: `battle_winner` 0x4762F0,
  `battle_sim_finish_stacks` 0x476200, `sim_battle_finish` 0x427210): `BattleState::hide(setup)`
  keeps the setup's armies, heroes and fort (`hidden: Option<Arc<Hidden>>`, hashed only when set,
  so no battle hash moved); at every end test (`combat::check_end`, which now takes the ruleset:
  its eight callers and eleven test calls changed) past round `HIDDEN_ROUNDS` (30) two draws of
  the battle's stream, `estimate::side` and `estimate::run` on the start's armies (`Side::mana`
  new), each hero's spell points from its side's, every living army stack (not a war machine,
  not created) its slot's simulated count, an emptied one through `created::died`. No event for
  the counts; the end's test follows. Tests: `tests/hidden.rs`; `h3-sim`'s computer tests play
  the sweep's endless battle (one Psychic Elemental against Wights 2 and 4: past round 200 on
  every seed fought, round 31 hidden). A battle nobody marks (the battle env, your fixtures,
  goldens and workloads) is unchanged. Still yours: row 1 (`ai_quick_battle`, no battle with no
  human side fought at all), which would replace most of these hidden battles in `faithful`.
  For your `TRAPS.md` if you keep it: a test that sets `round` past 30 on a hidden battle meets
  the simulation at its next end test.
- 2026-12-09 (the adventure lane, E12 T13b, `shared/e12-t13b`, `cross-lane` with the user's consent,
  E12 decision 49; **in your paths; for your review, nothing to do**): a fix-optional quirk flag
  `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`, the registry's 86
  positions; ADV-QUIRK-81: a Seer's reward that cannot be given is lost with the price, on in
  `faithful`, off in `strict-fixed`; no code reads it before E12 T15) moved `faithful`'s core hash
  (the SoD set) `0x1fd02fa65de7d89f` → `0x0fade538de3250ff`; `strict-fixed`'s is unchanged (an off
  flag sets no bit). No encoding change: the core ruleset hash version stays v55; the synthetic
  pack's unchanged. In your paths: `h3-harvest`'s profile text and `packs/base/core.toml`'s two
  profiles (the flag, the comment's `ADV-QUIRK-81`); your battle replays compile the synthetic pack,
  untouched.

- 2026-12-08 (the adventure lane, E12 T10, `adventure/e12-t10`, `cross-lane` with the user's
  consent; **in your paths; for your review, nothing to do**): `h3-experiment` takes a Seer's Hut
  with a quest (`[[map.seer]]`: class 83, an artifacts or a creatures mission, reward nothing,
  through `h3_map::writer::Extras`; `main.rs` passes the spec's `extras` where it passed
  `Extras::default()`, the same for a spec without seers) and, through the writer's
  `PLAIN_OBJECTS`, the Eye (`AVXeyem0`) and the Hut of the Magi (`AVXhutm0`); its tests
  `writes_seers_huts_and_the_magi_s_objects`, `refuses_bad_seers`; `docs/experiments/README.md`.

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b3, `map-client/e24-m6-t3b3`, `cross-lane` with the
  user's consent; **in your paths; for your review**): the harvester's gap-fill links the
  Catapult's artifact to the Catapult (`[[artifacts.war_machines]]`; its `pending: E08-E10` entry
  gone, `gapfill.rs`' count test 4), so `packs/base/core.toml`'s `catapult` has `war_machine =
  "catapult"` (core ruleset hash 0x1fd02fa65de7d89f; the battle part's unchanged, your replays as
  they were). `h3_heroes::war_machines` leaves the Catapult out, so `BattleSetup.war_machines` is
  as before (BAT-SIE-009 sets the siege's up).

- 2026-12-07 (the adventure lane, E12 T4c, `shared/e12-t4c`, `cross-lane` with the user's consent, E12 decision 34; **for your review, nothing to do**): a data quirk `quirk.content.uland_advanced_wisdom` (`ULAND_ADVANCED_WISDOM`, `QuirkFlag(84)`, the registry's 85 positions; ADV-QUIRK-76: Uland's Advanced Wisdom, on in `faithful`, a gated `[[hero_override]]` gives Basic in `strict-fixed`) and the hero override's `skills` (`HeroPatch::skills`, pack format v55, ADR-0007 point 4). In your paths: `h3-harvest`'s gap-fill kind `data_quirks.hero_skills` (`HeroSkillsFix`, `FixedSkill`; its entry for Uland with the source `wiki-uland-wisdom`; tests in `harvests_data_quirk_fixes`, `data_quirk_fixes_are_checked`), the profiles' text, `packs/base/core.toml` re-harvested (the override after Uland, the two profiles; the harvest check equal); `h3-content-battle`'s `ruleset/tests/spells.rs` literal `HeroPatch::default()`. Your ten replays and the synthetic pack's hash untouched.
- 2026-12-06 (the town lane, E09 T76, `shared/e09-t76`, `cross-lane` with the user's consent, E09 decision 295; **for your review, nothing to do**): the core's artifact flag `grail` (`[[artifact]]`'s optional `grail = true`, pack format v54; `ArtifactDef::grail`, `ArtifactType::grail`, at most one, `Ruleset::grail_artifact`; core ruleset hash v55) and `quirk.town.castle_gate_any_visitor` (`QuirkFlag(83)`, on in `faithful`). In your paths: `h3-harvest`'s gap-fill `[artifacts] grail = "The Grail"` with the source `exe-grail-artifact` and the writer's `grail = true` (tests in `harvests_artifacts`, `artifact_errors`), the profiles' text, `packs/base/core.toml` re-harvested (artifact 2, the profiles; the Grail's pending entry re-labelled E09); the ten battle replays' `ruleset_hash` header `0xa57f7ac71303fa43` → `0x11dd7ffa181ca408` (the synthetic pack's, v55; `h3 verify` ok); `h3-battle`'s `tests/heroes.rs` literal `grail: false`.
- 2026-12-06 (the adventure lane, F5's `shared/f5-stop-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.stopped_flight_unguarded` (`QuirkFlag(82)`, ADV-QUIRK-72) appended to `packs/base/core.toml`'s two profiles and `h3-harvest`'s profile text (the harvest check equal); `packs/synthetic` and your replays untouched.
- 2026-12-05 (the town lane, E09 T75, `town/e09-t75`, `cross-lane` with the user's consent, E09 decision 293; **for your review, nothing to do**): `h3-experiment` places the Grail (`AVZgrail`, class 36) and the Obelisks (`AvXObl*`, class 57) by `[[map.object]]`'s picture (through `h3-map`'s `PLAIN_OBJECTS`) and a map town takes `level = 1` (the underground); two tests (`the_grail_and_an_obelisk_are_placed_by_their_pictures`, the underground town in `a_map_town_belongs_to_its_owner_and_no_encounter`), the test tables' two lines; `docs/experiments/README.md`'s spec format ("Increment 8's objects", the town's `level`).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning: `cross-lane` in `h3-harvest` later**): E09 increment 8's town part v12 (T77a; design note `docs/epics/E09-design.md` §142) harvests the roles `castle_gate` (the Inferno's 22), `morale` and `luck` (the Castle's and Rampart's 26, 2 each) and per faction the puzzle (`puzzle_piece_order` 0x681F64, `puzzle_piece_positions` 0x6818A4 with the pieces' pictures' sizes); the core's artifact flag `grail` (artifact 2) is T76's `shared/`. Each `cross-lane` with the user's consent, this inbox told at the task's start.
- 2026-12-05 (the adventure lane, F4's `shared/f4-route-flag`, `cross-lane`; **for your review; nothing to act on**): a new quirk flag `quirk.adventure.route_slips` (`QuirkFlag(81)`, ADV-QUIRK-71) appended to `packs/base/core.toml`'s two profiles and `h3-harvest`'s profile text (the harvest check equal); `packs/synthetic` and your replays untouched.
- 2026-12-04 (the ai lane, E31 T4d1c, `ai/e31-t4d1c`, `cross-lane` with the user's consent,
  AI-Q55; **for your review, nothing to do**): `estimate/caster.rs`' `CasterRecord::new` reads
  `quirk.computer.original_ai_slips` (AI-QUIRK-1, `h3_content::ORIGINAL_COMPUTER_SLIPS`) as it
  reads `SINGLE_PRECISION_RATES`: without it a list entry's value is the AI value times the whole
  count, not its low 16 bits (survey §5.5 #69, CPU-SPL-001). Only the computer builds the record.
  The estimate tests' `build_rules(profile)` adds a profile `t:computer_slips` (the flag on,
  `rules_with_slips()`); the record test and the positive spell's case use it, a new test the
  fixed side.

- 2026-12-05 (the adventure lane, E10 T15c, `adventure/e10-t15c`, `cross-lane` with the user's
  consent (E10 decisions 59, 61); **for your review: built in your `h3-experiment` and
  `docs/experiments/README.md`**): the spec's `[[map.start]]` (`colour`, `bonus`: artifact, gold,
  resource or random; `handicap`: none, mild or severe; at least one) for batch GAM-3: the
  template's line "Starting options" names them, to be chosen in the advanced options (a
  handicap in a hot seat only); the map is unchanged (they are not the map's). Checked: a known
  colour that plays, named once, known words. Test `the_colours_starting_options_reach_the_template_only`.
- 2026-12-04 (the map-client lane's sub-lane map-client-sub1, E24 M6 T1b1,
  `map-client/e24-m6-t1b1`, `cross-lane` with the user's consent at E24 M6 T0 and, for the moves,
  of 2026-12-04 (one derivation per rule); **for your review**): `Stack::new`'s statistics moved,
  unchanged, into the public `h3_battle::stack_stats` (`hero.rs`, with `StackStats`; `changed`,
  `changed_u16` with it): the original's `hero_bonuses_to_stack` 0x4E6120, which the map's
  creature dialog also calls; the adventure's `h3_game::facts` calls it with no native bonus
  (GAM-HER-004). Your tests pass unchanged; the rule markers BAT-HER-002, BAT-WAR-005 and
  BAT-HER-005 moved with the code. **One thing to check, yours:** the map's stack luck
  (GAM-HER-005, `army_stack_luck` 0x44B3C0) zeroes luck under the Hourglass of the Evil Hour
  before the creature's minimum (the Halflings' +1), while the battle applies its `LuckAtMost`
  cap after its minimum; for the base game's items the two orders differ only for negative luck
  and Halflings under the Hourglass. Whether the battle's own setup orders it as the map's is for
  your reading of the battle's (nothing changed in your code).
- 2026-12-04 (the ai lane, E31 T4d1a, `shared/e31-t4d1a`, `cross-lane` with the user's consent,
  AI-Q52; **in your paths, for your review; nothing to do**): `quirk.computer.original_ai_slips`
  (AI-QUIRK-1, registry position 80, `h3_content::ORIGINAL_COMPUTER_SLIPS`) is on in
  `packs/base/core.toml`'s `faithful` and off in its `strict-fixed`, the same in `h3-harvest`'s
  profile text (the harvest check equal); `packs/synthetic` unchanged, so your golden replays
  are too. Only `h3_game::computer` reads it.
- 2026-12-03 (the adventure lane, E10 T10c, `adventure/e10-t10c`, `cross-lane` with the user's
  consent, E10 decision 42; **in your paths, for your review; nothing to do**): `h3-experiment`'s
  map spec takes the scenario's conditions for batch GAM-2: `MapSpec::victory` (`[map.victory]`,
  `VictorySpec`, the goals by `GOALS`) and `loss` (`[map.loss]`, `LossSpec`),
  `h3_experiment::conditions` (checked by `build_only`, which writes a "Conditions" line into the
  template), the CLI writing through `h3_map::writer::write_with_conditions` (the standard ones:
  the same bytes as `write_in`); two tests; `docs/experiments/README.md`'s paragraph "The
  scenario's conditions".

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD battle bugs ERA fixes, a check for
  `faithful`**): the Ballista's and the Dread Knight's double damage; the damage against a low
  Defense (Q-0005's staging); a counter-strike's active side; a two-hex creature's step back;
  Berserk's saved extra round; clones in the battle's results and Vampirism on a clone. ERA 2.304
  fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first groups, §5.3 "New flags"); no
  ledger holds them. Check whether the engine reproduces SoD's behaviour for each; where `faithful`
  should keep it, add a flag (on in `faithful`, off in `strict-fixed`; E35's increment 3 adds the
  two ERA profiles' columns, both off), else record the engine's behaviour in the ledger; an
  ambiguous class is the user's. ERA's wording: its `CHANGELOG.md` (the `game bug fixes
  extended.dll` entries), on the PC in `original-data/wog/era-2.304/` (read for facts only, E35
  decision 7). No deadline; before E35's increment 3.
  **Prepared 2026-12-01 (119th session; ERA's `CHANGELOG.md` read, the user's answers):** each item
  with ERA's wording (version), the engine and the next step.
  (1) "fix for double damage for Ballista shots and 'Double Damage' skill like Death Knights"
  (2.204): SoD and the engine add +100 % to the bonus sum (BAT-WAR-006, death blow: the base
  damage doubled, the wiki's formula). **The user: an ERA rule, not a SoD bug** (as its luck
  rewrite, 2.205): a battle switch with an `era` variant, built in E35; no `faithful` flag (the
  wog lane told).
  (2) "Fixed damage calculation for units with low defence" (2.153): the hook not located yet;
  read it against BAT-DMG-002's staging (`installation.md` §7.10, Q-0005): if it is Q-0005's
  staging, Q-0005's entry says ERA fixes it; else a new flag.
  (3) "Fixed the active side of the battle during a counterattack in close combat" (2.200): SoD
  keeps the acting side (+0x132C0) the attacker's during a retaliation; list its readers inside a
  strike (the area handler's casting hero 0x5A4970, §7.13; others) and compare: the engine reads
  each stack's own side, so it likely plays ERA's behaviour (a missing quirk).
  (4) "backward movement for two-hex creatures" (2.300): to read (the hook's site, then the
  engine's two-hex steps, BAT-MOV-*).
  (5) "fixed saving of extra berserk round and defense on unit" (2.205; and later "Berserk cast as
  a result of a retaliatory strike or shot will no longer reset at the end of its duration"): to
  read against BAT-MAG-025.
  (6) "fixed possibility of vampirism when attacking clones" (2.205): the engine drains from every
  living target, a clone too, as SoD: a fix-optional flag (on in `faithful`), new
  `BAT-QUIRK-31`; the registry is shared (a `shared/` PR first) and a flag re-hashes the faithful
  replays' headers (`TRAPS.md`, "Packs, replays").
  (7) clones in the battle's results: no changelog line (2.200 has "a bug with cloning monsters
  when reaching the monster limit"); the survey's grouping likely comes from the plugin's hook
  names (E35 survey §3.3): read its debug map (`original-data/wog/era-2.304/DebugMaps/`).
  Next (the user: findings now, the build next session): the code reading of (2) to (5) and (7)
  with `scripts/exe.py` and the plugin's map, then one checkpoint with the flags proposed, then a
  `shared/` PR for the registry and the battle PR.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
