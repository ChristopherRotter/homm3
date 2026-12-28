# Battle lane — QUEUE archive

Finished history and informational notices moved out of `QUEUE.md` on 2026-10-24, verbatim, so that the queue holds only what is open. Nothing here is a task. Grep it when a doc, a decision or a commit cites an entry (`git grep -n 'T21b' docs/lanes/battle/QUEUE-ARCHIVE.md`). New finished items are appended at the top of their section.

## Notices from other lanes and finished items, newest first

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **MCL-Q49 answered by the user:
  the original's**): a map battle's obstacles are to be the original's for the tile, the obstacles only, never the
  dice: the original's generator under `ADV-QUIRK-5` (`docs/formats/installation.md` §7.66, "Draw-exactness"; about 300
  lines, its oracle `battle-won`'s pond, rocks and stump). E24's last task waits for it. The note kept in
  `docs/epics/E11-historical-rules.md` is answered with it.
  **Done 2026-12-28** (`battle/inbox-2026-12-28-obstacles`, in the inbox sweep's combined pull request):
  `h3_battle::generate_original_obstacles` (BAT-GEO-004, GAM-BAT-001), draw by draw; all 36 recorded battlefields
  match (`crates/h3-pack-battle/tests/original_obstacles.rs`). A hidden battle's layout rests on the reading alone.

- 2026-12-28 (the battle lane, `battle/inbox-2026-12-28`, the inbox sweep the user asked for; the entries below moved
  verbatim from `QUEUE.md`): **settled.** Each change was looked at as merged.
  - **Built:** ADR-0009's origin comment on `combat::pattern_hexes`, and on two more ports that lacked it:
    `terrain::generate_battlefield_obstacles` (VCMI's `BattleInfo::setupBattle`) and `h3-experiment`'s `BUILDINGS`
    (its `gameConfig.json`), each at the tag 1.7.5 their docs already named. BAT-END-004 and `hidden.rs` name
    GAM-BAT-017.
  - **A fault found and fixed:** `BattleState::determinized` left a hidden battle's simulation inputs as they were, the
    other side's real hero among them (its book, skills and artifacts are private). A world's simulation now fights
    the guessed hero (`tests/hidden.rs`). No choice moves: the policy never plays a world on, and only the game hides a
    battle.
  - **The Hourglass's order (T1b1's question):** the original's battle sets luck to 0 before everything and stops
    there, without the Halflings' minimum (0x43DF20, `installation.md` §7.26); its map zeroes the base luck and then
    applies the minimum (0x44B3C0). So the two do differ, and the engine follows each for a luck of 0 or more. The
    remaining difference is built: a luck cap of 0 now sets a negative luck to 0 too, as the original stores it
    (read whole again by the coordinator; BAT-LCK-001, `h3_battle_ai::POLICY_VERSION` 22, the bot reports
    regenerated). Cursed Ground already gave 0.
  - **No fault found:** `simulate` and the hidden battle's end, `stack_stats`, `caster_damage`, `Decision::facts`,
    `CasterRecord`'s slip flag, the harvester's and `h3-experiment`'s additions. The registry's 97 positions (93
    live, 4 retired) stand in both profiles of `packs/base/core.toml` and of `h3-harvest`'s text, all on in
    `faithful` and off in `strict-fixed` (compared by a script; no re-harvest, the original files were not there).
  - **A coverage gap on `master` closed:** `h3_battle::forfeit` (GAM-END-010, E24 M8 T10) was run by `h3-game`'s
    tests alone, so the lane's scoped coverage failed; `tests/flee.rs` tests it now.
  - **Moved on:** batch 2i, BAT-Q58 and the unstaged candidates are task BAT-2i, an agent's; the HANDOFF and
    `docs/experiments/README.md` say so. AI-STUB-27 is out of the HANDOFF.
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

- 2026-12-01 (the battle lane, #1292; the entry below moved verbatim from `QUEUE.md`):
  **settled.** The user had the test disabled (AI-STUB-27): it rests on one rare seed meeting
  every feature, none of the seeds 1 to 4 400 does since #1288; the ai lane restructures it (its
  inbox).
- 2026-12-01 (the rmg lane, E14 T5e; **for your review with the ai lane**): since #1288 merged, `master`'s CI (a39bc45, run 46696750138) fails the ai lane's `h3-sim` test `the_env_plays_the_town_map_to_its_end_of_days` (`Played { undefended: 0, … won: 0, lost: 3 }`): #1288's battle fixes changed the played games' outcomes; the ai lane's inbox has it.
- 2026-12-01 (the battle lane's inbox, `battle/inbox-e18`, `cross-lane` (`h3-ffi`); the user
  chose all of it, the counts' rows all now; the entries below moved verbatim from `QUEUE.md`):
  **settled.** (a) **Built:** CT-4 to CT-6 and CT-10, the war machine kinds
  (`h3_content_battle::machines`): a machine's role (shooting, ammo supply, first aid; a closed
  set of behaviours) comes from its data, its kind is its place, its role's
  (`war_machine_positions`) or a pack's `[[war_machine]]` row of its own beside it (pack format
  v54), at most four kinds (16 army slots + 4 + the Catapult = 21 records, asserted); the battle
  sets up, records (the Catapult, then by role: shooters, first aid, ammo supply) and slots (a
  row's after the turrets', 23 for the first) by kind, the Ballista's rules by role (BAT-QUIRK-23,
  Q-0004 on every shooting machine); the hero's controls stay by role (`MachineControl`:
  Artillery, First Aid, Ballistics; the commands too), so a kind of an existing role needs no
  field. SoD's rulesets have no rows: the battle part hash v8, slots and replays unchanged. L1
  (HT-8, the hota lane's observation) is data either way: no row, the Cannon takes the
  Ballista's place (one per side); a row, beside it. CT-7 (`LevelValues`: 1 to 8 values, hashed
  without a length), CT-14 (the computer's `u64` stack masks and `u32` record bits asserted),
  CT-15 (`MAX_SPELL_LEVEL`), CT-29 (a hashed LOD directory, `HotA.lod`'s key at offset 12,
  refused; `H3sprite.lod` holds 0x7E0213 there and reads as plain), CT-32 (`h3 bench-computer
  --packs-dir --packs --profile`). **Checked, loud or right as they are:** CT-8, CT-9 (compile
  errors), CT-12 (an obstacle type's hexes a compile error, the removable count a setup error),
  CT-13 (wall targets and turrets compile errors; the Ballistics records are the skill's
  levels), CT-16 to CT-21, CT-24, CT-25, CT-27, CT-28 (the SoD harvest reads only a known build's
  executable, `KNOWN_BUILDS`, and SoD's archives, its counts checked: O1 by construction; an
  extension's tables are its own harvest module's, E34 T2a, E35 T2a), CT-22 (unmodelled kinds
  reported), CT-26 (an unknown pack refused), CT-30, CT-31 (`h3-experiment` maps by name and
  refuses an unknown one). **Kept for the extension's build:** CT-11 (`MAX_BACKGROUND`, a viewer's
  picture index no rule reads: HotA's fields' picture counts widen it with E34's client
  milestone), CT-23 (Interference's and Runes' rows: HotA's harvest module). §3 reaches the harvest
  (CT-19) with the town lane's lines and steps (CT-66 on). (b) `packs/README.md`: "Enabling
  packs" (the ranking), "Game options", "Switch variants", the scenario's `ranking` and
  `[scenario.options]`. (c) `ScenarioDef.ranking`, `.options`, `ruleset_setup()`;
  `h3-files::load_scenario` no longer strips them. (d) `h3_pack_battle::compile_setup` (texts
  `[core, options, battle]`; `compile` is it without options files); `h3-ffi`'s `scenario_env`
  and `add_to_batch` compile with the scenario's setup (a scenario with a ranking or options
  shares no ruleset), `add_encounters` stays on the original packs; `bench-computer` as CT-32;
  `h3-cli/src/adventure/` (the adventure lane's) plays the original packs, nothing to give, as
  the adventure and ai lanes noted for theirs. (e) and the Q60 note: E11's T4 folded into
  ADR-0031 point 4, its "Scope", decision 4 and exit criteria amended.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61; ADR-0006 and ADR-0007 amended).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "battle": hard CT-4 to CT-7; soft CT-8 to CT-15, CT-22,
  CT-23, CT-26, CT-29, CT-32; ports CT-16 to CT-21, CT-24, CT-25, CT-27, CT-28, CT-30, CT-31 (O1
  accepted: a port keeps SoD's tables, keyed by content key, and refuses content it has no row
  for); §3 for the harvest; L1 (the Cannon). Fixed with your current work (Q60 decision 4).
  (b) **`packs/README.md`** (yours): the setup's ranking (the tie-break by pack id holds only for
  unranked independent packs), `options.toml` and the `[[switch]]` rows of `core.toml`
  (`h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`).
  (c) **Scenario files:** `ranking` and `options` in `[scenario]` are taken out by
  `h3-files::load_scenario` before `h3_pack_battle::parse_scenario`, which refuses unknown fields:
  move them into `ScenarioDef`, so `h3-ffi` and the clients read such files too.
  (d) **Profile-only compiles** (no ranking, no options): `h3-pack-battle::compile` and its
  callers in `h3-cli` (`main.rs:228`, `adventure/mod.rs:56`, `:116`, `adventure/bench.rs:182`) and
  `h3-ffi` (`scenario.rs:39`, `:90`, `:139`, `:151`): pass a `RulesetSetup` where a game needs
  them; `h3-harvest`'s SoD compiles are right as they are (O1).
  (e) **E11:** its T4 is ADR-0031 point 4 (the editions are switches with the variants `base`,
  `ab`, `sod`, provided by those packs without toggles): point E11's T4 line there; the battle
  part's `SwitchRegistry` (context `battle`) comes with the first switch, its subsumed flags
  through `SwitchValues::effective_quirks`.
- 2026-12-01 (shared, E18's refinement, Q60; **yours, for E11**): E11's edition differences
  (RoE, AB, SoD) become E18's **switches**, with variants `base`, `ab`, `sod` beside `hota` and
  `era` (E18 decision 3). E11's T4 ADR draft folds into ADR-0031 (E18 T2); E11 builds its
  differences as switches. Amend E11's epic (its T4 and "Scope") at its next session.
- 2026-12-01 (the ai lane, E31 T3, `ai/e31-t3`, docs and two comments; **for your information; nothing to do**):
  E31 T3c will add the original's building ids (0 to 43) to `h3-harvest`'s town writer
  (`cross-lane`, the user's consent, AI-Q46): one harvested field per building in the packs'
  `towns.toml`, which the town lane owns; the harvester's `--check` stays green with the packs
  regenerated in the same pull request.
- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 T66 (`cross-lane`) adds the town part v11's building roles (`visit_primary`,
  `visit_experience`, `stables`, `lighthouse`, `treasury`, `pond`, `cover`, `necromancy`) and the
  Pond's parameters (`docs/epics/E09-design.md` Part I §122) to the packs' `towns.toml`, and to the
  harvest where it writes them.

- 2026-11-30 (the battle lane's inbox, `battle/inbox-2026-11-30`; the entry below moved verbatim
  from `QUEUE.md`, the last of the 2026-10-19 consolidation): **settled.** Eight of the nine
  sources reworded to the current readings (BAT-MAG-006's search order, 022, 032, 035, 048, 049,
  057, 066; BAT-MOR-004's still right); `installation.md` §7.21's BAT-Q33 line corrected, and
  §7.58's stops against §7.16's filed as a reading to check (the experiments README); `t:faithful`
  documented (`tests/support.rs`, `TRAPS.md`), not renamed (102 files).
- **Docs:** code-reading sources that word older readings: BAT-MAG-006, 022, 032, 035, 048, 049, 057, 066, BAT-MOR-004; the battle tests' profile `t:faithful` has no quirks (a misleading name). (`packs/README.md`'s "Profiles" and `installation.md` §7.23's order: done 2026-11-02.)
- 2026-11-30 (the battle lane's inbox, `battle/inbox-2026-11-30`; the entries below moved verbatim
  from `QUEUE.md`): **settled.** BAT-TER-005's hero half stays the battle's: calling
  `spell_masteries_on` would move the battlefield's raise across the seam (the masteries arriving
  raised, every scenario's and replay's hero with them) for no change of behaviour; both read the
  battlefield's `expert_schools`. The code left over: BAT-STUB-1's mark stays with the stub and
  BAT-Q35 until an encoding bump; no bound on the `SpellDamage` rates (their sums saturate, and a
  bound would refuse inputs the derivation may give); no bound on a turn-stopping change's fixed
  duration (trusted pack data, its `u16` bounds it); `stack_spell` and `spell_obstacles`
  documented as trusted-only, a side's view being its observation's. The doubts: A6 fixed (the
  end checked last at a round start, `BattleEnded` the last event; BAT-END-001), B7 fixed (with
  BAT-QUIRK-5 off a created stack is no Sacrifice target either; BAT-MAG-036, the ledger), D4
  fixed (an opening Dispel needs no active effect; BAT-MAG-068), B9 documented (BAT-ATK-004: no
  creature of the original walks back), D5 not a defect (a resisted jump is the search's skip,
  `chain_lightning_passes_over_a_stack_that_resists_a_jump`). Each fix has a test that fails
  without it; no hash moved.
- 2026-11-21 (the adventure lane, E08 T137b, `adventure/e08-t137b`, docs only; **for later,
  nothing blocks**): `h3_heroes::spell_masteries_on(details, core, SchoolRaise)` (T141b, ADR-0013 point 17
  drafted, E08 decision 405) gives Expert for the raised schools: BAT-TER-005's hero half could
  call it instead of its own raise, at your choice of when (`cross-lane` then). *Built by T141b
  (2026-11-24):* `SchoolRaise::Schools(b.expert_schools.iter().copied().collect())` answers as
  `Battlefield::raises` (a `SchoolSet`); `SchoolRaise::All` raises every spell.

Consolidated on 2026-10-19 (the user): the entries from E01 to E04c's closure are merged below by kind, done and duplicate parts dropped; the origin stays in brackets (an epic and task, a review report such as r3 or F-r2b-2). History: git. Items for other lanes went into their inboxes; the First Aid Tent became BAT-Q51. The addresses are readings of the executable, the reviews' not read a second time. Where the readings stand: `installation.md` §7.8–§7.33; the reviews' reports stay on `battle/e04b-t11b-review-reports` and `battle/e04c-t10b-review-reports`; their experiment candidates are in `docs/experiments/README.md` ("From the battle queue's inbox", "From the E04b review", "From E04c").
- **Code left over:** BAT-STUB-1's per-stack mark at the next observation-encoding bump, with BAT-Q35's answer (`cross-lane` with the AI lane). From E04b's review fixes: a bound on the `SpellDamage` rates in `hero::check` (the fix saturates instead; r1 F-5); a `fixed` duration of up to 65 535 rounds on a turn-stopping change still compiles (r2b F-7); `h3_battle::stack_spell` answers without a viewer and `BattleState::spell_obstacles()` returns the hidden ones too (none leaks today). Doubts of the fold-in's read, none a defect: at a round start the end check comes before the obstacles' countdown, so `ObstacleRemoved` can follow `BattleEnded`, a draw there untested (A6); without BAT-QUIRK-5 a created stack is still a Sacrifice target (B7); a walker that strikes and returns is put back without entering anything when its start is out of reach, its path computed once across rebirths (B9); `magic::opening` asks for an active effect where a hero's Expert Dispel does not; a stack that resists while a chain looks for its next stack is passed over without `SpellResisted`.
- 2026-11-30 (the battle lane's inbox, `battle/inbox-2026-11-30`; the entry below moved verbatim
  from `QUEUE.md`): **settled.** The identity lines are in `installation.md` §1 (the WoG
  installation's table); the 3.2 build is E11's lead ("Leads for T3").
- 2026-11-30 (the wog lane, E35 T1a, `wog/e35-t1a`; **yours: identity lines for `docs/formats/installation.md`, when you next touch it; and a lead for E11 T1**):
  the user's second installation `D:\Heroes3\HoMM 3 WoG` is ERA 2.304 with the WoG mod 3.9.20
  (`docs/rules/surveys/E35-wog.md` §1.1). Its `Heroes3.exe`, the four LODs and every other file of
  Complete are byte-identical to Complete's (only `SMACKW32.DLL` replaced). Lines for §1, as the
  wog lane proposes them: `h3era.exe` 3 801 088 bytes, SHA-256
  `451e208cb2985bca75330f0e3c52f89f9219c0c3701bc6e1f354217890c36181`, VERSIONINFO OriginalFilename
  `H3WOG.EXE`, FileVersion 3.5; `Mods/WoG/Data/hmm35wog.pac` 23 122 056 bytes, LOD kind 200, 925
  entries, SHA-256 `5f4f0b602a0841c729cead908f6b1fb756a38cdf68bd815d5164abe5590a8a93`.
  `h3_formats::lod` and `::text` read every WoG `.pac` and table (no gap). **The E11 lead:**
  `h3era.exe`'s first four sections are **SoD 3.2's code, unencrypted** (290 of H3API's 325 ported
  functions start with the same bytes at their 3.2 address as `Heroes3.exe` at its 4.0 one), with
  WoG's hooks patched in: a readable 3.2 build beside the SafeDisc-protected retail one
  (`e11-sod32-findings.md`), if E11 T1 wants one. The copy is on the PC in
  `original-data/wog/era-2.304/`.
- 2026-11-30 (the battle lane's inbox, the user: the lane files its inbox and pauses; the entries
  below moved verbatim from `QUEUE.md`): **settled.** The notices need nothing (read at the
  triage). E31 T1b's three rules answered by the user (the AI and adventure lanes' inboxes): (1)
  and (2) copied as a configuration entry, a faithful quirk; (3) the adventure AI's, its inputs
  under the fair-or-faithful rule of the battle actor. E08 T118b2's design was built by T124a;
  T118a's open D-69 and T124a's unread battle-AI reading of the bank flag went to
  `docs/experiments/README.md` ("From the battle queue's inbox, 2026-11-30"); the scenario and
  replay key `creature_bank` (T122, T124a) to `TRAPS.md`. Also moved: the E11 leads (MCL-Q49,
  E08 T130, E09 T32, the Stronghold's draw) to `docs/epics/E11-historical-rules.md`, "Leads";
  the readings of the consolidated list and the client's walk to the experiments README; the
  performance note to `TRAPS.md`; the tooling list to `BACKLOG.md`'s discovered work, the `.h3m`
  writer's pictures to the adventure lane's inbox.
- 2026-11-27 (the rmg lane, E14 T4b, `shared/e14-t4b`, `cross-lane` with the user's consent, E14 decision 12; **in your paths, for your review; no rule of yours changed**): `h3-formats`' executable reader gained the object settings the map generator uses (`exe::ObjectSettingsData`, `RmgData.object_settings`, the four tables in `RmgTables`), and `h3-harvest`'s rmg harvest each `objects.txt` line's `.msk` (width, height, colour mask) and those settings, with an original-data check `examples/original_data.rs` (skipped without the data).
- 2026-11-26 (the AI lane, E31 T2f, `ai/e31-t2f`, `cross-lane` with the user's consent, AI-Q37;
  **yours from now on, nothing to do now**): the value of a morale or luck change
  (`ai_morale_change_value` 0x435850, BAT-AI-016) moved from `h3-battle-ai`'s `spells/boosts.rs`
  into `h3_battle::estimate`'s `estimate/morale.rs` (public: `change_value`, `morale_values`,
  `luck_values`, `MORALE_LIMIT`), its unit test with it (`estimate/morale/tests.rs`); the battle
  AI's evaluators call it through a thin adapter to their `Signed` (Mirth, Sorrow, Misfortune,
  the removals). No value changed (`h3-battle-ai`'s 148 tests unchanged). The adventure's computer
  player reads it for the artifacts' morale and luck (CPU-ART-003), with the slip as read.
- 2026-11-26 (the AI lane, E31 T2e, `ai/e31-t2e`, `cross-lane` with the user's consent, AI-Q36;
  **yours from now on, nothing to do now**): `h3_battle::estimate` has a second part,
  `estimate/caster.rs`: the adventure computer's caster record and spell values
  (**`CasterRecord`**, public; CPU-SPL-001 to -006 in `docs/rules/catalog/computer.toml`), on the
  battle's spell helpers. `aim.rs`'s `hero_value` (BAT-AI-008) now asks it (`SpellCaster`,
  `best_spell_value` with the damage kind): its private `spell_value`, `Caster`, the curve and
  its constants moved there, one implementation (ADR-0030 point 6); every battle test passes
  unchanged and the odds' numbers are the same where reachable (a negative side strength, only
  beyond 2^31, now follows the original's arithmetic). The estimate tests' helpers are
  `pub(super)` and their ruleset has AI values and a free `quake` for `caster/tests.rs`.
  `installation.md` §7.39: with no enemy army the cost counts the own Mages neither (0x4E52DA),
  corrected.
- 2026-11-26 (the town lane, E09 T56, `town/e09-t56`, `cross-lane` with the user's consent,
  E09 decision 220; **in your paths, for your review, nothing to do**): `h3-formats`'
  `TownTables`/`TownData` read two more tables, `blacksmith_machine_creatures` 0x642E90 (a
  creature a faction) and `skeleton_transformer_targets` 0x6412FC (145 creatures,
  `TRANSFORMER_CREATURES`), `docs/formats/installation.md` §7.61's table; `h3-harvest`'s town
  harvest writes the five trade roles (the gap-fill's `[towns] role`), each Blacksmith's
  `war_machine` (the table's creature as the gap-fill's `[[artifacts.war_machines]]` artifact) and
  the Ballista Yard's (`[towns.trades] machine_of`), the trades' `[town_params]`
  (`[towns.trades]`, source `exe-town-trades`) and each pack's `[town_transformer]` dragons (the
  table's creatures that become its one target that is not its own); the role list `ROLES` holds
  24; `packs/README.md`'s town line. The packs re-harvested: only the three `towns.toml` changed.
- 2026-11-25 (the AI lane, E31 T2c, `ai/e31-t2c`, `cross-lane` with the user's consent, AI-Q34;
  **yours from now on, nothing to do now**): a new public module **`h3_battle::estimate`**, the
  original's computer's simulated combat (T2b's sides and melee moved from `h3_game::computer`,
  T2c's casts; rules `CPU-SIM-001` to `-010` in `docs/rules/catalog/computer.toml`): `side`, `run`,
  `Side::strength`, `Side::survivors` on contract inputs. The user: the battle provides the battle
  estimate entirely (ADR-0027 point 6's pattern); `h3_game::computer::fight` calls it, the quick
  battle will (§3.6 row 1). Its casts reuse your spell rules through four small additions in
  `magic.rs` and `mana.rs`, no behaviour changed: `creature_factor` (0x44A4D0's creature part, no
  aura), `creature_damage` (the target's part of `spell_damage`, extracted), `rate_value` and
  `creature_share` (out of `effect_factor` and `share`), `Guard::of_heroes`,
  `armies_cost_change` (out of `cost_change`), and `mastery_at` taking a hero's `HeroMagic`. A
  change of those rules moves the estimate's numbers (its tests in `src/estimate/tests.rs`;
  `tests/mod.rs`'s `support` is `pub(crate)` for them). Two more state rows for the quick battle,
  survey §5.5 #65 (an other spell sets a stack's value per hit point to the new value over old
  value × old value per hit point) and #66 (an other spell and a raise leave the side's strength),
  beside #7, #8, #63 and #64.
- 2026-11-24 (the AI lane, E31 T1b, `ai/e31-t1b`, docs only; **for your decision, nothing to
  build now**): the original's computer player gives its battles three rules a human's lack
  (survey `docs/rules/surveys/E31-computer-player.md` §3.6 rows 1, 2 and 8; E31 decision 2: the
  owning lane decides whether the engine copies each, keyed on the players' `human`). (1) **No
  battle without a human side is fought**: `ai_quick_battle` 0x4270C0 decides it, a computer
  against neutrals included, by the simulated combat (§2.2) and three draws (the winner, the
  survivors, experience, artifacts, the Grail, the town, Necromancy, Eagle Eye); its three
  candidate flaws are §5.5's #7 to #9. (2) A hidden (Quick Combat) battle past round 30 is re-fought
  by the simulation from its start (`sim_battle_finish` 0x427210 from 0x476200), for a human's
  Quick Combat too. (3) A computer defending hero with the better Tactics merges and splits its army
  after the sides are set (`ai_battle_army_split` 0x42DB20; its i16 wrap and division by zero are
  §5.5's #37, #38). Until you decide, the engine fights every battle and the computer's side is
  played by `h3-battle-ai` (ADR-0030, accepted 2026-11-25,
  points 2, 6, 7: if you build (1) or (3), the simulated combat moves to a `computer` module of
  your crate, owned by the ai lane by path, and both call it). With the adventure lane (the
  trigger).
  - 2026-11-25 (the AI lane, E31 T2b, `ai/e31-t2b`; **for the same decision, nothing to do
    now**): the simulated combat's sides and melee are ported (`h3_game::computer`'s `sim.rs`,
    CPU-SIM-001 to -005, the casts AI-STUB-7 until T2c). Its blind re-read found two more
    candidates of (1), §5.5's #63 (a hero's shooters' share is the Archery bonus alone over 5,
    so 0 without the skill, against 0.2 without a hero) and #64 (the wall halving spares the
    Arch Magi, creature 35, alone; the port reads your part's `no_wall_penalty`, which the Magi
    have too).
- 2026-11-22 (the adventure lane, E08 T140, `shared/e08-t140`, `cross-lane` with the user's
  consent; **in your paths, nothing to do**): `h3-harvest`'s two profile texts and
  `packs/base/core.toml`'s two profile lines gained increment 15's six fix-optional flags
  (`quirk.adventure.flight_reads_hidden`, `door_reads_hidden`, `scuttle_reads_hidden`,
  `summon_boat_by_steps`, `spell_recast_refused`, `door_failure_charged`: `QuirkFlag(45)` to
  `(50)`, on in `faithful`, off in `strict-fixed`; their ids in the lines' comments). The base
  faithful ruleset hash moved to `0x0ee6066a4c802530`; `RULESET_HASH_VERSION` and the pack format
  kept; the ten battle replays (synthetic) unchanged; your HANDOFF's versions line updated. ADR-0013
  point 17 (`spell_masteries_on` with an explicit raise, from E08 T141b) is open to your hero casts
  at your choice of when (`cross-lane` only when you take it).
- 2026-11-21 (the adventure lane, E08 T138, `adventure/e08-t138`, `cross-lane` with the user's
  consent; **in your paths, nothing to do**): `h3-experiment` gained batch E15's fields:
  `[[map.prison]]` (`PrisonSpec`, a prisoner's `HeroSpec` without owner or tile, its type used),
  the Market of Time `AVXmktt0` in `Tables::plains` (appended: `Objects.txt` has none),
  `HeroSpec::ground` (the ground under the hero checked, `GROUND_NAMES`) and `[[map.hidden]]`
  (`HiddenSpec`: tiles a player has not explored at the start, checked against the start's
  reveals); `MapSpec`'s two new vectors default empty, so no spec changes. Tests:
  `builds_increment_15_s_objects`, the tables' test with the Market of Time last. A worn Spell
  Scroll holds no spell in the format: a spec's scroll to wear is picked up from `[[map.scroll]]`.
- 2026-11-20 (the town lane, E09 T46, `town/e09-t46`, `cross-lane` with the user's consent;
  **in your crate, for information; nothing to do**): `h3-harvest` now harvests `SPTRAITS.TXT`'s
  town columns (fields 16 to 24 of the hero spells' rows, `heroes::spell_guilds`) into each
  record's `[town.guild]` of the town files, and the gap-fill's `[towns.mage_guild]` with eight
  guild roles (`exe-mage-guild`); your spells' records did not change. Two things to know: **a
  `[towns]` role without `faction` now goes only to the factions whose list holds the building**
  (an error when none does; the Mage Guilds 3 to 5 are not every faction's), and the fixture's
  spell rows (`tests.rs`' `hero_tables`) have Zap's town column 1 and Bolt's nine at 0. The
  report's SPTRAITS line and `packs/README.md` no longer list the town chances as not harvested.
- 2026-11-19 (the town lane, E09 T39b1, `town/e09-t39b1`, `cross-lane` with the user's consent, E09
  decision 152; **your harvester changed, for your review; nothing to do**): the town part v8's
  Thieves' Guild rows: `h3-harvest`'s gap-fill `[towns.guild]` (`resources`, `RESTYPES.TXT`'s
  indexes [[6], [0, 2], [1, 3, 4, 5]], its source `exe-thieves-guild`) and `gapfill.rs`'
  `TownGuild`, written by `towns.rs`' `guild_rows` as `guild_resources = [["gold"], ["wood",
  "ore"], ["mercury", "sulfur", "crystal", "gems"]]` in the base pack's `[town_params]` (the
  harvest moved that one line); its tests in `towns/tests.rs`; `packs/README.md`'s towns row a
  clause.
- 2026-11-19 (the AI lane, E25 T38a, `cross-lane` with the user's consent at T37, AI-Q19; **your
  paths changed, for your review; no battle version moves**): `h3_battle::reach_seen_by` and
  `SeenReach` (`movement.rs`): a stack's reach as a viewer may know it, the rules' movement within
  its speed now (`reach`'s second instance), its walk stopping only at the pits both its controller
  and the viewer see (`obstacles::pits_seen_by_both`) and a town's moat; tests
  `src/tests/reach.rs`. Observation v23's reach block reads it (`h3_sim::observation::ReachBlock`):
  a change to movement, the stops, the gate or `computer::shoots` moves the AI lane's encoding
  (its tests compare the block with the legal attacks; two worlds of a battle must encode alike).
  The replays, the state hash and the battle workloads are unchanged.
- 2026-11-19 (the adventure lane, E08 T128, `adventure/e08-t128`, `cross-lane` with the user's
  consent, E08 decisions 374, 375; **your paths changed, for your review; no battle rule or
  version moved**; it replaces T127b's planned note): `h3-experiment`'s `[[map.object]]` takes the
  seven trade classes by picture (`h3_map::writer::TRADE_OBJECTS` among `PLAIN_OBJECTS`, so
  `Tables::plains` holds them); `MapSpec::banned_artifacts` by name (written beside the editor's
  default bans, refused in RoE); an RoE map's hero may list its own army, experience, skills and
  artifacts with no `primary` and no `spells` (its type's: `hero()` takes `roe`, `hero_summary`
  says "its hero type's primary skills"). Tests: `builds_increment_14_s_objects`,
  `builds_an_roe_map` extended, the tables' test with two trade lines; the experiments README
  ("Increment 14's objects", `format`, the batch table's row E08 14). The writer's `Map` gained
  `banned_artifacts`: a `Map` literal needs the field. No field for a player's starting resources
  (the format holds none: batch E14 reads Blue's treasury from memory).
- 2026-11-17 (the adventure lane, E08 T124a, `adventure/e08-t124a`, `cross-lane` with the user's
  consent, E08 decision 353; **your paths changed, for your review; your versions moved**): the
  bank battle in your crates (design `E08-design.md` §13, its *As built*). `BattleState` holds
  `creature_bank` and each side's `bank_supply` (battle state hash **v56**, after the anti-magic
  flag); `begin` opens no tactics phase with it; `generate_setup_obstacles` gives none (nor the
  boats' hexes) and `setup` refuses obstacles or a siege beside the flag (the new
  `SetupError::InvalidCreatureBank`); `war_machines` sets up none, a listed ammo supply of a side
  with a hero supplying it (`ammo_supplied` reads `bank_supply` beside a living cart: only the
  bank's case of your r3); each stack at `BattleParams::bank_position(side, ordinal)`. The battle
  part's `bank_positions` (**v8**, pack format **v53**, `packs/README.md`) is harvested from
  0x63D0E0 by `h3_formats::exe::bank_hexes` (`installation.md` §7.62; `KnownBuild::bank_hexes_va`,
  `Inputs::bank_hexes`), so the re-harvest checks it; the synthetic pack's by hand.
  BAT-SET-001, BAT-TAC-001, BAT-GEO-004, BAT-WAR-001, BAT-WAR-004 amended; tests in
  `src/tests/banks.rs`; the ten battle goldens rehashed (only hash lines and the version). Still
  yours: a `creature_bank` key in the scenario files and battle replays (with the replay format's
  bump) when one first needs it, and `h3-battle-ai`'s reading of the flag (the original's battle AI
  and +0x53C5: unread, design §21).
- 2026-11-16 (the adventure lane, E08 T122, `shared/e08-t122`, `cross-lane` with the user's
  consent, E08 decision 350; **your paths changed, for your review; no version moved**): the seam
  has `BattleSetup::creature_bank: bool` (`h3-contracts`; default `false`; ADR-0022 point 8, now
  in the ADR with points 2, 3, 6, 7 amended). Your two exhaustive literals take `false`
  (`h3-pack-battle`'s `ScenarioDef` resolve, `h3-files`' `ReplayDoc`), each with a comment that
  the scenario and replay key is yours to add when one first needs it; every other literal takes
  the default. Nothing reads the flag until E08 T124a (the rules, `cross-lane`, your review).
- 2026-11-15 (the adventure lane, E08 T119, `adventure/e08-t119`, `cross-lane` with the user's
  consent, E08 decision 346; **your paths changed, for your review; no version moved, no engine
  code**): `h3-experiment`'s `HeroSpec` gained `slots` (the army's slots, one per `army` stack,
  each below 7 and distinct; none: 0 onwards; the template names them), refused with `defaults`;
  `[[map.object]]` takes the creature banks by picture through `Tables::plains` (the writer's
  `PLAIN_OBJECTS` now holds `BANK_OBJECTS`: 16, 24, 25, 84, 85; class 16 past subclass 6
  refused), the doc of `ObjectSpec::picture` and of `Tables::plains` lists them; two tests
  (`builds_increment_13_s_objects`, `rejects_mistakes_in_increment_13_s_objects`) and the tables'
  test's five lines; `docs/experiments/README.md`'s paragraph "Increment 13's objects", the
  `slots` field and the batch table's row E08 13.
- 2026-11-15 (the adventure lane, E08 T118b2, `adventure/e08-t118b2`; **the bank battle's design,
  accepted by the user; for your review before E08 T124a builds it in your crate, `cross-lane`**;
  `docs/epics/E08-design.md` §13, draft `docs/lanes/adventure/adr-drafts/0022-increment-13.md`; E08
  decisions 343, 344): one setup flag `BattleSetup::creature_bank` (`shared/`, E08 T122, with every
  exhaustive literal's `false` in your crates); with it **no tactics phase** (BAT-TAC-001; the flag
  in the state, since `setup` and `begin` may be apart), **no obstacles** (`generate_setup_obstacles`
  none; a setup with obstacles or a siege beside the flag refused, a new `SetupError`), **no war
  machine set up** (listed ones checked, not placed, not in the outcome) **with the Ammo Cart's
  supply kept** for a side listing one (BAT-WAR-004's bank case only; your r3 point on a destroyed
  cart stays yours), and **the layout**: a Tier 2 `[battle]` parameter `bank_positions` (attacker
  (6, 3), (10, 3), (5, 5), (8, 5), (11, 5), (6, 7), (10, 7); defender (15, 0), (15, 10), (2, 10),
  (2, 0), (15, 5), (2, 5), (8, 0); 0x63D0E0), each side's stacks by their ordinal among the filled
  slots, the formation ignored, compiler-checked so no placement fails (BAT-SET-001). Not in the
  observation (decision 344). Versions in T124a: battle state hash v56, battle part v8, pack
  format v53, your golden replays rehashed. **Yours to add when a scenario first needs one:** a
  `creature_bank` key in the scenario files and battle replays (with the replay format's bump).
  Also: D-67 corrected (E08 decision 342): `adventure_battle` gives a human's levels at 0x4AE324
  before a bank's reward; of its 14 callers only `bank_battle_reward` passes the flag.
- 2026-11-15 (the adventure lane, E08 T118a, `adventure/e08-t118a`; **the creature bank battle,
  for your review**; survey `docs/rules/surveys/E08-banks.md` §5, the epic's decision 338): the
  user gave the bank battle to the adventure lane, `cross-lane`, in E08 increment 13, after a
  `shared/` change of `BattleSetup` (`h3-contracts`); tell its inbox if you see a better shape or
  want to build it yourselves. What the original's bank flag (battle +0x53C5, H3API's
  `creatureBank`; `adventure_battle`'s last argument, stored by `battle_side_setup` 0x463C48) does:
  **no tactics phase** (0x462C5D, BAT-TAC-001's note); **no obstacles** (0x4662B3, BAT-GEO-004);
  **no war machines on the field** (`battle_war_machine_stacks` 0x463758; the Ammo Cart's passive
  test reads the hero's artifact, BAT-WAR-004, so its unlimited shots stay); **the layout**
  (0x4636B7, the table `bank_battle_hexes` 0x63D0E0): each side's stacks, in slot order, on the
  hexes of their **ordinal among the filled slots**, the formation ignored: the attacker 57, 61,
  90, 93, 96, 125, 129, the defender 15, 185, 172, 2, 100, 87, 8 (BAT-SET-001 amended). The guards
  defend without a hero (owner −1). The sea banks (the Shipwreck 85, the Derelict Ship 24) are
  fought on the deck by the caller's battlefield key, as now. Open for you (D-69, batch E13's
  E13-4): a two-hex guard on 172, 2 or 87: which hexes it covers under BAT-SET-001's footprint
  rule (VCMI keeps a second table, 171, 1, 86, for two-hex guards). The battle's stored seed is
  170 101 x + 223 252 y + 250 037 z + 82 037 of the bank's tile (unread inside the battle).
- 2026-11-30 (the battle lane, `battle/invariant-hp`; the entry below moved verbatim from
  `QUEUE.md`): **settled.** A Cure gave back what Poison took of a stack whose top creature was
  whole at the poisoned value and told nothing (no hit points healed, no `SpellHealed`): it now
  emits `SpellHealed` with 0 (BAT-MAG-044); the state was right, no hash moved. The seed is in
  the regressions file; `poison_takes_a_tenth_at_the_strike_and_each_round_and_stays_until_a_cure`
  covers it.
- 2026-11-28 (the adventure lane, E10 T3b2, PR #1232's CI; **yours: a failing property case on `master`**):
  `tests::properties::every_step_preserves_the_invariants` failed in CI's coverage job by chance:
  a stack's `(count, top_hp)` went from `(5, 7)` to `(5, 10)` with no event explaining it
  (`src/tests/properties.rs:1408`). Replay: append
  `cc 22164a97227072bb67bbb85ce0ae2b321d2d94c6b6e2f5479c2fa46ad43acb8d` to
  `crates/h3-battle/proptest-regressions/tests/properties.txt`, then `PROPTEST_CASES=1 cargo test -p
  h3-battle --lib -- tests::properties::every_step_preserves_the_invariants`: fails in 2.5 s on
  `master` db1b64f (the PR changes no battle file; CI run 46190540807, job 141120220380, has the
  minimal input). Not added to the regressions file by the adventure lane, so `master` stays green
  until you take it.
- 2026-11-30 (E26's checkpoint; the entry below moved verbatim from `QUEUE.md`): **settled.**
  A refused cast is chosen again (the hero's without its spell, a creature's as the stack's
  action without a creature cast; ADR-0027 point 3 as amended); both open points answered: the
  stack acts once no cast is left, and the properties now meet it on real battles too
  (`E26-log.md` T6).
- 2026-11-21 (the AI lane, E25 T43, docs only; **for E26's checkpoint, with BAT-STUB-19**): the
  fair actor can stall a battle. When the cast its hero picks on its world is one the battle
  refuses, `checked` gives Defend for the stack's whole turn, and the same cast is picked again
  next turn. Seen in `h3 ai ceiling`'s rollouts (`E25-log.md` T43, "The stalled game"): the
  report set's siege_hero episode 54, the improved seat attacking, side worlds (the defender's
  hero a guess). After a Wait at step 24, both sides' fair actors pick Armageddon at every turn
  (`unchecked`: `Cast { spell: #26, target: None }`); `validate` refuses it
  (`InvalidSpellTarget`, `no_target`: no stack it could affect), and every stack of both sides
  defends for about 110 rounds until the war machines and turrets end it (step 1 550). The
  all-seeing actor on the same states attacks, shoots and casts. The world misses what makes
  the battle refuse the cast (the other hero's spell defences, guessed). Reproduction: from the
  repository's root, `h3 ai ceiling --episodes 100 --opponents system --budget 4 --worlds side
  --out <copy of python/records/ceiling/report-side-4-games.toml>` plays that game alone on the
  run's build (`master` at 6fd5e34; a later engine change moves the identity, and the file is
  refused); its first decision runs the stalling rollouts.
  Open points: whether a refused hero cast should give the stack's own action instead, and
  whether a real battle (the fair actor's world against the true battle) can meet it too.
- 2026-11-15 (the battle lane's inbox session; the entries below moved verbatim from `QUEUE.md`):
  **settled.** CLT-Q69 (a)'s engine split built (`BattleState::setup`, `begin`, `has_begun`; the
  server lane's inbox told); CLT-Q63 (a) and the retreat test's reading at an automatic war
  machine's turn written up as BAT-Q65 (the user's choice of design); G1 built (the observation's
  `forbids_casting` and `spell_level_limit`, the wire's `SideView`, protocol v69); the Catapult's
  equal-bounds draw recorded under "Numbers and draws" (stream only, not changed: the engine's
  stream is not the original's); the E11 note in the epic's "Leads for T3"; TWN-STUB-8's branch
  read (`installation.md` §7.27) and the draw queued for E11; the world property's siege case
  fixed (see the HANDOFF's session entry); `installation.md` §7.27's Fortress buildings
  corrected and the keep's mask noted; the Angelic Alliance read and compared, BAT-Q66; Acid
  Breath's dispels read: nothing to end (§7.10), BAT-MAG-010 and BAT-MAG-046 hold.

- 2026-11-13 (the adventure lane, E08 T115a, `adventure/e08-t115a`, `cross-lane` with the user's
  consent; **informational**): `h3_heroes::HeroDetails` lost `bonuses` (the battle bonuses are the
  hero on the map's) and `derive_battle_hero(details, bonuses, ruleset)` takes them as its second
  argument (`h3_heroes::BattleBonuses::NONE` for none, else the unmarked pair as the temporary
  source and each once-mark as `EffectSource::Visit { mark }`): `h3-pack-battle`'s tests lost the
  literals' `bonuses` line and pass `NONE`. No battle rule or hash moved.

- 2026-11-10 (the client lane, E17 M6 T7c; **the user's answers, for you when you take them**):
  (1) **CLT-Q69 (a), drawing a battle's start:** what the start does before the first turn (a
  siege's turrets and Catapult acting on their own in round 1, a first-acting Wraith's mana
  drain, a first stack's regeneration or opening spells, a freeze) is not drawn, because every
  viewer's first snapshot is taken after it (the engine has no state before
  `BattleState::start`). The user chose an engine split: `BattleState::start` as the setup and
  its first activation, so the server lane's session can hold the battle before its start until
  every seat is held (its inbox has its half). The client then plays the start's `Events` as a
  command without a command; until then it opens the battle as the start left it. (2)
  **CLT-Q63 (a):** the user wants the original's retreat test at an automatic war machine's turn
  copied (your entry of 2026-11-06 below): once the engine hands that turn to the side's
  controller, or asks the test there, the client asks a human Auto Combat's question at it;
  nothing changes in the client until then.

- 2026-11-09 (the server lane, before E16 M5 T3c; **the user's decision**; informational): **`h3-cli`'s
  library moved into the new crate `h3-files`**, yours as `h3-cli` is (`lanes.toml`; ADR-0005's
  amendment): the pack and scenario loaders, the battle replay file, the commands' text form and
  `verify_file`, verbatim (`CliError` is `h3_files::FileError`). `h3-cli` keeps `run_random`,
  the AI's and the adventure's commands and re-exports the rest, so its callers and tests are
  unchanged; a change to the replay file format goes to `crates/h3-files/src/lib.rs` now.

- 2026-11-06 (the adventure lane, E08 T98a2, branch `adventure/e08-t98a2`; informational): **`random_between` 0x50B230 draws nothing when its bounds are equal** (read whole: it returns the bound before `crt_rand`, 0x50B236). The Catapult's automatic aim among one weakest wall (`catapult_tie_draw` 0x473DA0) therefore takes no draw in the original, where `h3_battle::siege`'s `aim_with` draws `rng.range_inclusive(1, 1)` (a `below(1)` that consumes one value): the outcome is the same, only the stream's position differs (matters only where a sequence's draws are matched). **For the epic E11's catalogue (RoE and AB):** the adventure map's space key revisits the entered object under a hero at no points in SoD's executable with no version test; the wiki says it does not work in RoE (survey `docs/rules/surveys/E08-teleporters.md` §11).

- 2026-11-06 (the client lane, E17 M6 T5b2a): **the original's retreat test at an automatic
  war machine's turn.** The battle loop runs `ai_battle_action` 0x477EE0 for every stack that
  acts on its own (0x4744CF), the Ballista included when its hero lacks Artillery or it has no
  hero (`stack_automatic` 0x474BF0, 0x474C59; the map's "The automatic Ballista takes this path"
  at 0x4221F0). So the retreat test (BAT-AI-024) is asked at that turn first: a computer side
  retreats there, a human's side is asked (CLT-Q63). The engine plays the automatic Ballista
  itself (BAT-WAR-002) and asks no test there. Arrow towers not read. A cross-lane PR from the
  client lane could follow once CLT-Q63 is answered.

- 2026-11-05 (the client lane, E17 M6 T5a, gap G1; **the user's requirement**: a server game
  behaves exactly as a local one; with the server lane's wire): **a public per-side fact of the
  heroes' casting limits.** The original's book
  shows the Orb of Inhibition's box naming its wearer (GENRLTXT 684) and Recanter's Cloak's
  limit (537) to both sides (`docs/epics/E17-design.md` §12.17); a seat's observation holds only
  its own hero's `no_casting` and `level_limit` (`OwnHero`, private, ADR-0013 point 9). Asked:
  each side's in `SideView` (whether its hero forbids casting, its spell level limit), public as
  the original shows them; the server lane maps it (a version). Until then a server's client
  shows the entry's box where a local one shows the Orb's or the Cloak's (the client's
  `CLT-STUB-1`); local play is exact.

- 2026-11-05 (the town lane, E09 T8b1, `town/e09-t8b1`; **for a task of yours when RoE and AB
  rules are played**, `TWN-STUB-8`): the base pack's walled Stronghold (a Citadel or a Castle)
  draws the usual natural obstacles in a siege (TWN-SIE-005, `h3_towns::siege_obstacles`; the
  SoD pack clears it). The game cannot draw them yet: `generate_setup_obstacles` places none at a
  fort and `generate_battlefield_obstacles` knows no walls, so an obstacle on a wall hex makes
  `BattleState::start` refuse the siege (`SetupError::InvalidSiege`). The original's 0x466010
  keeps each obstacle hex off a blocked hex (the walls get the blocked bit first, 0x4662E3) and
  takes a branch for a siege of town type 6 on the game's version (0x466147 to 0x466194, not read;
  `installation.md` §7.26). Wanted: that branch read and a draw that keeps off the walls (a
  siege-aware `generate_*`, or the walls' hexes as an input); the game then calls it for a siege
  whose town draws natural obstacles (`h3_game`'s `town::siege_setup`, `TWN-STUB-8`).

- 2026-11-04 (the town lane, E09 T7b2a, `town/e09-t7b2a`; **a failing property case on `master`'s
  code, for a task of yours**): a local `cargo test --workspace` found a case of `h3-battle`'s
  `tests::properties::a_world_shows_its_viewer_the_battle_and_reads_nothing_hidden`
  (`properties.rs:3370`): the defender's observation at round 2 of a siege (a Castle town, fort 1)
  differs between the battle and its world. Independent of T7b2a (`h3-battle` depends on nothing
  it changed); reproduced by appending `cc 4cad6d100daee416d444b56e63fed21f1c92753203fcb88c33ec2cee9d69f1ec`
  to the property's regression file (not committed).

- 2026-11-03 (the town lane, E09 T5b1; **a doc to correct**, no rule): `docs/formats/installation.md` §7.27's
  defending hero's bonuses name the Fortress' building 21 the Blood Obelisk and 22 the Glyphs of Fear; by the
  text files' rows and the requirements (22 needs 21) 21 is the Glyphs of Fear and 22 the Blood Obelisk. The
  values stand as read (21 +2 attack, 22 +2 defense: the code and VCMI; the game's descriptions say the reverse,
  E09 TD-8, decision 30). The same section's "which buildings that mask holds is not read" (the keep, 0x5BF4F0)
  is now read: the faction's building list less the forbidden, never the Village Hall (survey
  `E09-towns.md` §16.4).

- 2026-11-03 (CLT-Q40's request, carried by BAT-Q64; **a rule to check**, a code reading: compare
  with the wiki and VCMI): the original's Angelic Alliance joins the alignments when *any* hero of
  the side's player wears it, on the map or in a town (+0x54B2 from `player_hero_wears_artifact`
  0x4BACB0, read at 0x463AE2; the stacks' update reads it at 0x4697F2), where BAT-HER-007 takes the
  battle's hero's.

- 2026-10-22 (E23 T4c's blind check; a rule to confirm): the original's end routine 0x444510 returns early only for Disrupting Ray (47), so a dispel or Cure that reaches Acid Breath (80) may end it; BAT-MAG-010 keeps every permanent effect. Read the dispels' callers or play a batch row (Cure on a stack under Acid Breath) and align BAT-MAG-010 or record why not.

- 2026-11-07 (the adventure lane, E08 T102, `shared/e08-t102`, `cross-lane`; for your
  information, nothing to do): **your harvester and packs** gained increment 11's shared part: the
  gap-fill's Sea Captain's Hat carries the new kind `whirlpool_protection` beside its spells and
  sea points, with three sources (`exe-whirlpool-protection`, `vcmi-whirlpool-protection`,
  `wiki-whirlpool-protection`); `base` re-harvested: only the Hat's line. `synthetic-ext`'s
  `wayfarer_sash` carries the kind (`h3-pack-battle`'s every-kind check). Pack format v51, core
  ruleset hash v52: your ten replays' headers moved only (synthetic faithful
  `0x9c7c97831143d1f1`); your HANDOFF's shared versions updated. The experiments README's batch
  E11 row is **evaluated** (E08 T101). No battle rule reads the kind.

- 2026-10-27 (the AI lane, E25's refinement, AI-Q10; **for you, later: a fair system actor**):
  the user decided that an actor reading hidden facts must not train agents, and that a **fair
  variant** of the system actor is phased in, for you to design and build at a later time
  (ADR-0027 point 4's announcement; an amendment of that point, your draft). It decides only on
  what its side may know; once built it is the default everywhere (the env, training, the
  server, the clients), with today's faithful, all-seeing computer kept as a game's option.
  Today's stays as it is: E25's target, playing in no agent's training. What it reads that a
  player may not (the AI lane's reading, not exhaustive): the enemy hero's spell book,
  masteries, spell bonuses and cost changes (`aim.rs`: `best_area_spell` for the area threat,
  BAT-AI-007; `spell_protection`, BAT-AI-016; `hero_value` in the odds, BAT-AI-008), the enemy
  hero's damage skills (`protection`'s Armorer) and its stacks' magic resistance
  (`magic::effect_factor`) in the estimates, the enemy side's hidden pits in its reach maps
  (`computer::reach_map`, BAT-AI-007). The ways offered at the refinement: the port unchanged on
  a world built from its side's observation, the hidden part guessed by a prior (E06's
  determinized worlds, `BattleState::determinized`, ADR-0025 point 12a) or assumed absent; or its
  reads rewritten. The AI lane would train against it and may imitate it (E25 decision 3).
  *Done 2026-11-02:* refined into E26 (BAT-Q63; `docs/epics/E26-fair-system-actor.md`): the port
  on its side's world, the queue's E26 tasks.

- 2026-10-30 (the client lane, E17 M5 T5b2; **a difference from the original, for you to
  look at**): the turn order after a created stack's round. `seq-summon.toml` (hot seat, seed 1):
  Orrin summons two Fire Elementals (speed 6) at the Swordsmen's (speed 5) turn, the Swordsmen
  defend, the elementals wait, the Archers defend, the elementals defend at their waited turn;
  round 2 then starts with the elementals in the original (the harness's memory: the active
  stack stays attacker record 1 at 1 200 ms) but with the Swordsmen in the engine
  (`RoundStarted { round: 2 }`, `TurnStarted { stack: 0 }`). The client's `summon-turn`
  sequence stops before round 2; the commands that showed it are in its comment's history (the
  E17 log, "M5 T5b2"). **Settled 2026-11-02 (113th session):** no difference of the engine: the scenario loads `base` alone, where the elementals are neutral (speed 6, the Swordsmen native on grass at 6, the tie to the lower slot); with `ab` they are Conflux natives (7) and the engine's round 2 starts with them, as the original's (SoD). A note in the client lane's inbox.

- 2026-10-29 (the client lane, E17 M5 T5a, `cross-lane` with the user's consent; **done in
  your crate, for you to review**): a Clone or Summon Elemental that finds no place now reports
  it: `EventKind::NotCreated { side, creature, count, original }` (public; BAT-MAG-037's "Not
  modelled" sentence replaced), from `created::clone`'s `None` place and after `created::summon`'s
  columns; no state changes. The original shows a message box for a clone (0x5A6E22, GENRLTXT
  189); its summon writes its line and calls 0x47A100 with hex −1, which reads past the hex
  records (CLT-Q33, `docs/epics/E17-design.md` §7.25). Wire v36 (`h3-protocol`, the server lane's
  inbox). Tests: `tests/created.rs`'s two no-place cases. **Settled 2026-11-02 (113th session):** reviewed: nothing to change.

- 2026-10-29 (the client lane, E17 M5 T4c2b, `cross-lane` with the user's consent; **done in
  your crate, for you to review**): a placement in the tactics phase is the original's walk
  (action 2 through the move handler 0x445950; `docs/epics/E17-design.md` §7.24). `h3_battle`
  `tactics::place` now walks a walker's placement position by position along
  `movement::placement_path` (the pathfinder with the tactics query, 0x5239D0, 0x4B34DE) for a
  recording sink, so viewers animate it; and for every sink where a step may open a town's closed
  gate (a defender's stack), which opens it at the step (0x442186) and closes it behind the stack
  (`siege::close_gate`), as a walk does. Found by `walls_and_the_moat_agree_with_movement`; tests
  in `tests/tactics.rs` and `tests/sieges.rs`; BAT-TAC-002 and BAT-MOV-003 amended. The
  pathfinder's "not modelled" note dropped the placement. Nothing to act on unless you disagree. **Settled 2026-11-02 (113th session):** reviewed: nothing to change.

- 2026-10-29 (the adventure lane, E08 T69; **observations for BAT-TER-002 and BAT-GEO-004**,
  both `implemented`): batch E8b read the original's battles at sea (`experiments/results/E08-batch-8b.md`,
  `-run2.md`; survey `E08-sea.md` §15). One hero in a boat (E8-11, E8-13, E8-14): water, no special
  field, the ship flag, one obstacle 55 (three hexes: 98, 114, 115; 79, 96, 97; 90, 106, 107), as
  `deck`; both in boats (E8-12): exactly the 32 hexes of `boats` (0x63D368). Add them as
  observations when you next touch the catalog; nothing to change. **Settled 2026-11-02 (113th session):** both sources added.

- 2026-10-28 (the client lane, E17 M5 T4a; **for you to judge: `h3_formats::text` and quotes**):
  the executable's text-table readers make each run of quotes in a field one, after cutting a
  quoted field's closing quote (`text_table_records` 0x5BBBA0 at 0x5BBD29 to 0x5BBD6A; the
  columns' reader 0x5BBE70 has the same code; `docs/epics/E17-design.md` §7.19).
  `h3_formats::text::TextTable::parse` keeps them as the file has them (its test
  `quoted_fields_span_lines_and_keep_inner_quotes`), so GENRLTXT's record 33 reads
  `""I will accept…""` where the game shows `"I will accept…"`. The client's catalogue makes the
  runs one where it reads a field (`h3_view::text::pack`), so nothing of yours has to change for
  it; a harvested name or text with doubled quotes would differ from the game's. Your call
  whether the parser should follow the executable. **Settled 2026-11-02 (113th session):** `TextTable::parse` follows the executable: a run of quotes in a quoted field reads as one (`installation.md` §4); no harvested text had one. Notes in the client and map-client lanes' inboxes.

- 2026-10-27 (the AI lane, E06 T9d; **for you, a comment only**, when you next touch the file):
  `crates/h3-battle/src/world.rs`'s module documentation cites `docs/epics/E06-design.md` §14,
  deleted at E06's closure: its text is kept in `docs/epics/E06-log.md`, "The design note at
  closure", §14. Also for your information: E06 T9b's review found three gaps of a world against
  ADR-0025 point 12a.2 (the other hero's morale and luck modifiers kept, the magic limits
  recomputed with the guess, a commanded war machine automatic without a guess), now AI-STUB-1's
  (E25, `docs/stubs.toml`); nothing to do before E25. **Settled 2026-11-02 (113th session):** the citation fixed.

- 2026-10-27 (the adventure lane, E08 T60a, `adventure/e08-t60a`, `cross-lane` with the user's
  consent; for your information, nothing to do): **`HeroDetails` gained `bonuses`**
  (`h3_heroes::BattleBonuses`: morale and luck until the end of the hero's next battle, and
  once-marks; HER-ADV-008). Every `HeroDetails` literal of `h3-pack-battle`'s tests (`src/tests.rs`,
  eleven `tests/harvested_*.rs`) got `bonuses: Default::default()`; a new literal needs it too.
  `derive_battle_hero` adds the bonuses to the own side's `Morale` and `Luck` effects, so a battle
  from the map may now carry morale or luck a hero's skills and artifacts do not explain; the
  seam and your rules are unchanged, and every bonus is 0 until increment 7's objects (T62). **Settled 2026-11-02 (113th session):** informational.

- 2026-10-27 (the adventure lane, E08 T59, `shared/e08-t59`, `cross-lane`; for your information,
  nothing to do): **your harvester and packs** gained increment 7's shared part: the gap-fill's
  `[heroes.params]` `mana_ceiling = 999` (source `exe-mana-ceiling`) written into `[hero_params]`
  (pack format v48, read by `h3-heroes` from E08 T60), and both profiles name
  `quirk.adventure.roe_witch_hut_mask` and `quirk.adventure.full_backpack_refuses` (registry
  positions 37 and 38, `ADV-QUIRK-21` and `-22` in `docs/rules/quirks-adventure.md`): your next
  flag is position 39. `base` re-harvested: three lines. Core ruleset hash v49: your ten replays'
  headers moved only (synthetic faithful `0xf957d87efe3a32c6`). **Settled 2026-11-02 (113th session):** informational.

- 2026-10-30 (the adventure lane, E08 T81b, `shared/e08-t81b`, `cross-lane`; for your information,
  nothing to do): **your harvester and packs** gained increment 9's shared part: the gap-fill's
  `[[heroes.skill_effects]]` for Estates (`daily_resource` gold 125, 250, 500) and Mysticism
  (`mana_regain` 2, 3, 4), `[heroes.resource_specialty]` (specialty kind 2: 1 a day, gold 350),
  `[heroes.params]`' `base_mana_regain` and `regain_specialist_bonus` (1, 1), the income and mana
  artifacts' effects (the Cornucopia's 4 of four, the Wizard's Well's `full_mana`), the
  `[[creature_abilities_outside_battle]]` table (the Crystal Dragon's `weekly_resource`, written as
  the core file's `abilities_outside_battle`: `split.rs` keeps `abilities` the battle file's), four
  sources (`exe-daily-income`, `exe-mana-regain`, `vcmi-income`, `wiki-income`); the `pending`
  list keeps the Grail and the Legion. Pack format v50; `base`, `ab` and `sod` re-harvested: only
  those lines. `synthetic-ext` carries the four kinds (`wayfarer_sash`) and the ability (the
  Lurker); `h3-pack-battle`'s every-kind check counts six generic arguments. Core ruleset hash
  v51: your ten replays' headers moved only (synthetic faithful `0xb0bd4ac2601bb638`). No battle
  rule reads the kinds or the ability. **Settled 2026-11-02 (113th session):** informational.

- 2026-10-29 (the adventure lane, E08 T70, `shared/e08-t70`, `cross-lane`; for your information,
  nothing to do): **your harvester and packs** gained increment 8's shared part: the gap-fill's
  `[[heroes.skill_effects]]` for Navigation (`navigation` 1, 2, 3), `sea_movement_points` for the
  Necklace of Ocean Guidance (1 000) and the Sea Captain's Hat (500, beside its two spells),
  `free_boarding` for the Admiral's Hat, the three out of the `pending` list, four sources
  (`exe-sea-movement`, `exe-free-boarding`, `vcmi-sea-movement`, `wiki-sea-movement`); pack format
  v49, read by `h3-heroes` from E08 T71. `base` and `sod` re-harvested: only those lines;
  `synthetic-ext`'s `wayfarer_sash` carries the three kinds (`h3-pack-battle`'s every-kind check).
  Core ruleset hash v50: your ten replays' headers moved only (synthetic faithful
  `0x382b666869803877`). No battle rule reads the kinds. **Settled 2026-11-02 (113th session):** informational.

- 2026-10-27 (the AI lane, E06 T6f and T8b, `claude/jolly-volta-qejdfa`, `cross-lane` with the
  user's consent; **for you**): two additions to `h3-battle` the AI lane made and reads.
  **`h3_battle::turn_order(&Observation) -> TurnOrder`** (`turn.rs`): the rest of the round's
  turns and the next round's, sharing `next_active`'s key (`OrderKey`), so a change of the order
  rules (BAT-TRN-001..003, BAT-SIE-011/016) changes both at once; the AI lane's observation v22
  encodes it per stack, and a battle client could show it as a queue. **A search agent's worlds,
  `BattleState::determinized` and `reseed`** (`world.rs`, ADR-0025 point 12a): a copy with
  everything a side may not know (`observe_as`'s list) replaced; `state::world_templates`,
  `obstacles::place_unseen_again` and `Created::set_templates` serve it, and `templates` takes
  the armies' creatures. **A change of what a side may not know** (a new hidden field, a new
  hidden obstacle kind) **changes `world.rs` in the same change** (the ADR's point 2), as it
  changes `observe_as`; the property `a_world_shows_its_viewer_the_battle_and_reads_nothing_hidden`
  catches most. A trap for your `TRAPS.md` ("Battle code"). Known gap: AI-STUB-1. **Settled 2026-11-02 (113th session):** the trap is in `TRAPS.md` ("Battle code").

- 2026-10-24 (the E11 refinement, `shared/e11-refinement`, Q58): **E11 is yours to lead**
  (`docs/epics/E11-historical-rules.md`): the historical rules of RoE and AB from the user's own
  original media. **The order (the user, 2026-10-24):** E23 closed first (`battle/e23-closure`),
  then one session on this inbox's leftovers, and only then E11's T1 (sourcing and catalogue, with
  the user, when the media are at hand). The sketch's "AB and SoD completeness" is folded; E03's
  note that AB/SoD abilities "stay E11" is history (built in E04b). **Settled 2026-11-02 (113th session):** the order stands in the queue's "Next".

- 2026-10-23 (the AI lane, E06 T6a; the preview part done 2026-10-24, BAT-DMG-011): **the
  gated batch benchmark with `System` seats** (ADR-0027 point 11, E23 exit criterion 4),
  `benches/ai/batch-system-neutral-v1.toml` (the neutral kinds, the system actor defending; 6.81
  G instructions at `POLICY_VERSION` 19, about 532 000 a caller step), is lane-only: a change of
  `h3_battle_ai` moves it, and the AI lane re-baselines it. **Settled 2026-11-02 (113th session):** the trap is in `TRAPS.md` ("Packs, replays, benchmarks").

- 2026-10-23 (the AI lane, E06 T7c, `claude/bold-curie-a42rc4`; **for you, with each
  `h3_battle_ai::POLICY_VERSION` bump**): the system actor is now a bot of the AI lane's tables,
  `python/records/bots-report-v1.json` (it against Random, Aggressor, Greedy on the report set)
  and the new `bots-neutral-v1.json` (every bot attacking it on the neutral set v1); both name
  the policy version (`engine.system_policy`), and the AI lane's Python test fails when it is
  stale. A pull request that changes the computer's choices regenerates both (from the root, in
  release about 85 s and 15 s; `python/records/README.md`):
  `cargo run --release -p h3-cli -- ai eval --set report-v1 --json python/records/bots-report-v1.json`
  and the same with `--set neutral-v1 --json python/records/bots-neutral-v1.json`. Today's
  numbers (version 18): the system actor beats Greedy 0.653 and Aggressor 0.681 on the report
  set, and attacks best on the neutral set (value +0.285, Greedy's +0.223). **Settled 2026-11-02 (113th session):** the trap is in `TRAPS.md` ("Packs, replays, benchmarks").

- 2026-10-20 (the adventure lane, E08 T24b1, `adventure/e08-t24b1`; hygiene, with your next change to the file): `crates/h3-harvest/data/gapfill.toml`'s source `exe-necromancy` has `url = "docs/epics/E08-design.md"`; that note was rewritten for E08 increment 4 and no longer holds the Necromancy section: `docs/epics/E08-log.md` (T19a2b) does. Increment 4 will also want gap-filled hero data (the experience table, the forced skills, the classes' offer intervals: `E08-design.md` §1, §10); the cut (T24b2) asks you. **Settled 2026-11-02 (113th session):** the source's url already reads `docs/exe/map.toml`.

- 2026-10-24 (the adventure lane, E08 T49a, `adventure/e08-t49a`, `cross-lane` with the user's
  consent; for your information, done in your paths): **`HeroDetails.worn` is by position**
  (`Vec<Option<ArtifactInstance>>`, one entry per position of `h3_heroes::positions`: SoD's 19,
  AB's 18; ADR-0013 point 1). `h3_heroes::wearing(ruleset, list)` places a list at the first
  positions that take its artifacts (one that finds none is left out), `first_position` gives one;
  `validate` refuses a wrong length or an artifact on another slot's position. Your
  `h3-pack-battle` tests (`src/tests.rs`, eleven `tests/harvested_*.rs`) build details with
  `wearing`; the random details place each draw at its first position (the same draws, the same
  kept artifacts); `hero_details_fit_the_harvested_slots` states the Alliance's locked head and
  AB's four misc positions by position. `war_machines` lists them in position order. Nothing else
  of yours changed; `h3-experiment` builds maps through the writer, untouched.

- 2026-10-23 (the adventure lane, E08 T45, `shared/e08-t45`, `cross-lane` with the user's consent;
  for your information, nothing to do): **pack format v47, core ruleset hash v48**: two hero-effect
  kinds (`meeting_spells`, `gives_spell_book`; ADR-0013 points 3 and 14) that only `h3-heroes`
  reads (from E08 T49), nothing the battle sees. In your paths: the gap-fill gives Scholar's levels
  (2, 3, 4) and Titan's Thunder's `gives_spell_book` (out of the pending list), with six sources;
  `packs/base/core.toml` and `packs/sod/core.toml` re-harvested (only those lines);
  `synthetic-ext`'s `wayfarer_sash` uses both kinds (your every-kind check); the ten battle
  replays' headers (`ruleset_hash` only: synthetic faithful `0x3156c56f2211ba02`). Your HANDOFF's
  shared versions say so.

- 2026-10-22 (the adventure lane, E08 T41's shared part, `shared/e08-t41`, `cross-lane` with the
  user's consent; for your information, nothing to do): **flag 30 retired**
  (`quirk.adventure.flying_inland_price`, `ADV-QUIRK-16` withdrawn at ADV-Q22: the original's
  flying price is the rule in every profile). Its registry position stays taken (`RETIRED`; your
  next flag is still 33); in your paths both harvested profiles (`h3-harvest`) and
  `packs/base/core.toml` lose the line. `base:faithful`'s core ruleset hash moved
  (`0xde583eb06ef4dd73`); strict-fixed's, the synthetic packs' and the battle replays' did not.

- 2026-10-22 (the adventure lane, E08 T39, `adventure/e08-t39`, `cross-lane` with the user's
  consent, E08 decision 86; for information, nothing to do): Q-0005's ledger entry
  (`docs/rules/quirks-ledger.md`) names HER-ADV-003, a Logistics specialist's day's land points in
  single precision (`h3_heroes::land_points`, the same `grown` arithmetic as Learning's;
  observed by batch E5's E5-2), in its rules, regression tests and decisions.

- 2026-10-22 (the adventure lane, E08 T36b, `adventure/e08-t36b`, `cross-lane` with the user's
  consent, E08 decision 81; for information): `h3-experiment`'s `[map]` takes `banned_skills`
  (skill names; the writer's `Map::banned_skills`, SoD's header bits); batch E5e uses it to force
  a level-up's two offers. Nothing else of the crate changed.

- 2026-10-22 (the adventure lane, E08 T36a, `adventure/e08-t36a`, `cross-lane` with the user's
  consent; for information): `h3-experiment`'s `[[map.object]]` takes the trees (classes 135,
  137, 155) and the Border Gates (212) since the writer's `PLAIN_OBJECTS` holds them (no body);
  batches E5a and E5b use them. Nothing else of the crate changed.

- 2026-10-22 (the adventure lane, E08 T35b, `shared/e08-t35b`, `cross-lane` with the user's consent,
  E08 decision 79; for your information, nothing to do): **T35 is built** (the note below).
  `h3_content::HeroEffect` gained `pathfinding`, `land_movement`, `land_movement_points`, `flying`,
  `water_walking` and `scouting_radius` (codes 45 to 50; no `BattleEffect`: `derive_battle_hero`
  ignores them, no match needed a new arm); the registry flags 30 to 32
  (`quirk.adventure.flying_inland_price`, `drop_ignores_artifacts`, `radius_waits_for_a_step`;
  on in `base:faithful`, off in strict-fixed; your next flag is 33); **pack format v46, core
  ruleset hash v47**. In your paths: the gap-fill's three skill entries, five artifact entries and
  eight sources (`exe-movement`, `exe-step-cost`, `exe-scouting`, `vcmi-movement`, four wiki
  pages), the six artifacts out of the `pending` list, both harvested profiles with the three
  flags, `exe-necromancy`'s url now `docs/exe/map.toml`; `packs/base/core.toml` re-harvested (only
  those lines), `packs/README.md`'s effect table; your ten golden replays' headers (`ruleset_hash`
  only: commands and state hashes unchanged). Q-0005's rules list gains HER-ADV-003 with E08 T39,
  when the rule exists.

- 2026-10-22 (the adventure lane, E08 T34b, `adventure/e08-t34b`; for your information, nothing
  to do now): **increment 5's proposed cut touches your paths** once the user accepts it
  (ADV-Q21; `docs/epics/E08-design.md` §4, §11, §12). T35, a `shared/` and `cross-lane` pull
  request: `h3-content` gains six hero-effect kinds (codes 45 to 50, adventure-only: the battle's
  translation skips them) and three quirk flags (the next free registry positions, 30 to 32 unless
  you take one first), pack format v46 and core ruleset hash v47 (or the next free numbers), the
  harvester's gap-fill gives Pathfinding, Logistics, Scouting and six artifacts their effects
  (the packs regenerated, `packs/README.md`), its source `exe-necromancy` repointed to `E08-log.md`,
  Q-0005's ledger entry names HER-ADV-003, and your golden replays' headers move with the faithful
  hash. T36: batch E5's specs in `h3-experiment` (a ground under a hero, a border gate, unexplored
  strips), `cross-lane`.

- 2026-10-21 (the adventure lane, E08 T32a, `adventure/e08-t32a`, `cross-lane` with the user's consent, E08 decision 67; for your information, nothing to do): `h3-experiment`'s `[map]` gained `level_limit` (the scenario's) and `[[map.object]]` (a visitable object without a body, the Cartographers so far: `h3_map::writer::Plain`, `PLAIN_OBJECTS`; the tiles it covers stay free of heroes, monsters, piles and towns); `Tables` gained `plains`; `docs/experiments/README.md` documents both and lists batch E4.

- 2026-10-20 (the adventure lane, E08 T27, `adventure/e08-t27`, `cross-lane` with the user's consent, E08 decision 62; for your information, nothing to do): `h3_heroes::HeroDetails` gained `offered` (`OfferLevels`, the levels of the last Wisdom and school offers) and the details' validation (so `derive_battle_hero`) now refuses an experience above 1 810 034 206 and a level above the experience's level (HER-EXP-002: level 74 is the highest). Your `h3-pack-battle` tests were changed with it: every literal gained `offered: Default::default()`, a hero above level 1 carries `h3_heroes::experience_for(params, level)`, and the random heroes of `harvested_heroes.rs` and `harvested_sieges.rs` take levels 1 to 74 (was 255). A new test hero above level 1 needs its experience too.

- 2026-10-20 (the adventure lane, E08 T26b, `shared/e08-t26b`, `cross-lane` with the user's consent, E08 decision 61; for your information, nothing to do): **T26 is built** (T24b2's note of the same day). `packs/{base,ab,synthetic}/core.toml` gained the hero data from the harvester's gap-fill: `[hero_params]`'s `experience`, `max_level`, `wisdom` and `schools` (`[heroes.params]`; `HeroPacks.skills` carries the skills' keys to `write_hero_params`), every `[[hero_class]]`'s `offer_intervals` (`[heroes.offer_intervals]`), `ab`'s `[[hero_class_override]]` for the Elementalist under `quirk.content.elementalist_offer_intervals` (`[[data_quirks.class_intervals]]`, ADV-QUIRK-10); pack format v44, core ruleset hash v46; two flags at registry positions 27 (`quirk.adventure.level_up_from_seed`) and 28, both in the harvested profiles (so BAT-QUIRK-25's `quirk.battle.original_ai_slips` takes the next free position, 29) (the strict profile's comment gained the missing BAT-QUIRK-24). `HeroClassDef` has a new required field (`offer_intervals`) and `HeroParamsDef` four: your test packs in `h3-battle`'s `tests/support.rs` and `h3-content-battle`'s `tests/spells.rs` gained the field. Your ten replays keep their commands and state hashes; only `ruleset_hash` in their headers moved. Still to come: **T32a** (round 4) gives `h3-experiment`'s spec the map's level limit and, if the writer refuses it, two grounds on one tile (batch E4, survey `E08-progression.md` §7).

- 2026-10-20 (the adventure lane, E08 T22b, `adventure/e08-t22b`; for BAT-SET-001, nothing to do now): **the formation tables read in the code.** `battle_war_machine_stacks` (0x463600, from 0x463652) places each army in slot order on `battle_army_hexes` (0x63D0A8: the attacker 1, 35, 69, 86, 103, 137, 171, the defender 15, 49, 83, 100, 117, 151, 185) at the index `loose_formation_slots` (0x63D118) or `tight_formation_slots` (0x63D1DC) gives for the number of stacks: both match BAT-SET-001's pack tables row for row, so its tight table no longer rests on VCMI and the wiki alone (an `original-data` source when you next touch it). The tight table applies only when the side's hero has the formation bit (+0x48 bit 0) **and** its player is human (+0x54A4): a computer player's hero always fights loose (a quirk candidate for E23 or E10; the battle reads `BattleSetup.formations` and `human` as the game sets them). With its argument set the function takes another table (a creature bank's, not read). The adventure's side: `ADV-QUIRK-8` (the map's tight flag reaches no hero in the original; the engine keeps it), survey `E08-battles.md` §6.4.

- 2026-10-19 (the adventure lane, E08 T22a1, `adventure/e08-t22a1`, `cross-lane` with the user's consent; for your information, nothing to do): `h3-experiment` gained batch E3's shape: `[map] difficulty` (the template's line), `[map.underground]` with its patches (`rock` too), an encounter's `level`, a monster's `disposition` and `flees` (the defaults keep the old savage monster that never flees, so the committed specs build the same maps), a pile row's `level`, `guards` and `question`; `h3_map::writer` the `Underground` level and `Pile.guards`. The spec format in `docs/experiments/README.md` (yours) says so.

- **From the AI lane (2026-10-19, E05 T7, `cross-lane` with the user's consent; for your information):** `h3_battle::preview` (BAT-DMG-011, AI-Q6) reads an attack's or shot's first strike before it is made, through `combat::strike_preview` on the real strike's stages (`strike_inputs`) without the rolls. A change to the strike's stages flows into it; `tests/preview.rs` checks that a real strike lands within its preview. It shows no retaliation, second strike, secondary target or reflection (the user): keep it so unless AI-Q7 says otherwise.

