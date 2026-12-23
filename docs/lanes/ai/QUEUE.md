# AI lane — QUEUE

Pre-refined tasks of the AI lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E05** closed 2026-10-20, **E06** closed 2026-10-27 (`t7-1` the battle AI v1 and the baseline); their tasks' history and E06's closing numbers in `QUEUE-ARCHIVE.md`.

**E25** (`docs/epics/E25-battle-ai-v2.md`, AI-Q10; record `E25-log.md`): increments 1
to 10 closed (`E25-archive.md`; increment 10, the ceiling, 2026-11-23: against the fair actor
+0.085 on the side's worlds, +0.115 on the true battle; #2 +0.026, the rollouts +0.059 over it;
`E25-log.md` T42 to T44); **`e25-structure-1` #2 the current best** (AI-Q17, T29: 0.511 and
0.507 against the fair and the all-seeing system actor, the neutral set +0.302). **A long run
stops early** (the user, 2026-11-18, T36): `[gate] futility` at least 1, gates at least every
quarter of the budget, the check named in its rule (`TRAPS.md`, Python). **Paused after
increment 10** (the user at T45, 2026-11-23, AI-Q23): increment 11, expert iteration, when it
resumes (the epic file); its tasks are cut then.

**E31** (`docs/epics/E31-original-computer-player.md`, AI-Q22; refined 2026-11-21): in progress
(since T45, AI-Q23); **increment 1 closed 2026-11-24** (AI-Q31), **increment 2 closed
2026-12-01** (T2k, AI-Q44, AI-Q45), **increment 3 closed 2026-12-03** (T3g, AI-Q51; AI-Q49 not
reproduced), **increment 4 closed 2026-12-07** (T4e2, AI-Q59), **increment 5 closed 2026-12-10**
(T5i, AI-Q76: 1 600 games to day 28 without a problem, the budget per map size), **increment 6
closed 2026-12-16** (T6g, AI-Q93: the fair variant; 1 600 games of each variant to day 28, the
budget held); their tasks in
`QUEUE-ARCHIVE.md` or `E31-archive.md`, their records in `E31-log.md`.

- **E31 increment 7** (fair against faithful head to head, the closure; refined 2026-12-21,
  AI-Q94; the epic file's "Increment 7": its decisions and task table). T7a done (AI-STUB-45
  lifted); T7b cut in two (AI-Q95), T7b1 done (`Host::seated`, a variant each seat; ADR-0030
  point 14 amended, #1740), T7b2 done (`h3 ai duel`). **Next T7c**, the measurement
  (`TRAPS.md`, "The duel"): from T7b2's trial run (`E31-log.md` T7b2: the fair variant about
  0.24 generated, 0.22 shipped with no win in 120 games, 112 days) (1) read a few of the fair
  variant's lost games first: is the gap the hidden information's or a fault of the variant's?
  A fault is fixed before the full run. (2) The day limit and the number of maps (the interval
  wanted) from the trial's ends. (3) The full run, both variants' turn costs against point 13
  (Good to Go watched). (4) The checkpoint on the gap, which cuts T7d. Then T7d the guesses
  (AI-STUB-44), T7e the callers' defaults, T7f the closure.

## Inbox

- 2026-12-23 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-chat`; **asked, no hurry**): the original's computer
  also **asks** a human ally for resources (`MCL-STUB-152`; `ai_ally_resource_share` 0x4294FB, a share below 0:
  design-m6 §6.60). Your computer computes the shares it gives alone (CPU-TWN-015). Needed: an event beside
  `ResourceSent`, told to the asked player alone (who asks, each resource with its amount); the client's box is E24's
  "The last task".

- 2026-12-22 (`map-client-sub1`, E24 M6 T9, `map-client/e24-m6-t9-hand`, docs only; **small, no hurry**): E31's traces b
  and c are played and evaluated (`E31-log.md`, T5h and T3g; the catalog's sources), but `experiments/results/` holds
  `E31-trace-a.md` alone: `E31-trace-b.toml` and `-c.toml` look like batches still to be played. Their results files, or
  a line in the specs that says where the results are.

- 2026-12-22 (the map-client lane, `map-client/e24-questions-answered`, docs only; **MCL-Q310 answered by the user: the
  original's**): the Thieves' Guild names each computer's style (Warrior, Builder, Explorer: the original's ai_type,
  `TWN-STUB-18`, E31's); E24 M7 T9 shows it once a computer has one. Also asked of the adventure lane (its inbox), in
  your `h3_game::computer`: MCL-Q43, Q45 and Q46, what a viewer is told of a computer's turn.

- 2026-12-22 (`map-client-sub1`, E24 M6 T6h, `map-client/e24-m6-t6h`, **#1785**; **with the
  adventure lane, whose inbox has the whole entry; nothing changed in your paths**): the original's
  computer heroes build a completed combination artifact at once at every gift
  (`hero_give_artifact` 0x4E3070; design-m6 §6.48); ours never do unless the computer sends
  `Manage::Assemble`. Either the engine's gain builds it for a computer's hero or the computer's
  turn does: to agree with that lane.

- 2026-12-22 (the adventure lane, E12 T47, `adventure/e12-t47`, `cross-lane` with the user's
  consent, E12 decisions 94 and 95; **changed in your paths, for your review; nothing to do**): a computer's
  flight passes over the water a Derelict Ship or a Cartographer is entered from (ADV-MOV-009,
  `ADV-QUIRK-92`, AI-QUIRK-1's flag), as your search plans it (CPU-PTH-005); before, the walk ended
  there (T39's note below). `Walk::stretch` and `passing` take it in the faithful variant alone
  (`MovePoints::is_a_computer_s_alone`); `POLICY_VERSION` 38, the memory's encoding unchanged. So
  it does over a monster on the water beside the shore, which the search goes past from a place.

- 2026-12-22 (the adventure lane, E12 T46, `adventure/e12-t46`, `cross-lane` with the user's
  consent, E12 decision 92; **nothing changed in your paths; for you to know**): `Manage::Upgrade
  { hero, slot, target }` (GAM-MAN-004): Gelu and Dracon upgrade their stacks anywhere, not only in a
  town (`TWN-STUB-32` lifted). It is listed per hero (`legal_management`), as every management
  command, so `legal_commands`, the env's actions and its masks are as they were: a policy of the
  env reaches it only in a town (`TOWN_UPGRADE`). The original's computer has none: no function of
  its reads the specialty table 0x679C80 (survey `E09-hero-buildings.md` §8.5), so `h3_game::computer`
  gives none.

- 2026-12-22 (the adventure lane, E12 T44, `adventure/e12-t44`, `cross-lane` with the user's
  consent, E12 decisions 88 and 89; **changed in your paths, for your review; nothing to do**):
  a map garrison's exchange names its garrison without an object index. `ArmyRef::MapGarrison` is a
  unit (the open exchange's garrison), so `computer/`'s `Bar::MapGarrison`, `Side::Garrison` and
  `Met::Garrison` are units too, read through `GameState::exchange`; `choose_fair` maps nothing
  back (`in_game` and `index_from_world` gone; ADR-0030 point 14's line). `POLICY_VERSION` 37,
  `MEMORY_ENCODING_VERSION` 22 (the errands' garrison without its u32); no choice moves. The world
  tests' stated gap for the index is gone.

- 2026-12-22 (the adventure lane, E12 T40, `adventure/e12-t40`, `cross-lane` under E12 decision 89;
  **for your review**): `AI-STUB-5` is lifted: a hero with a patrol from the map (GAM-HER-007,
  `AdventureState::patrol`) keeps to it in the policy's five places (CPU-TRN-003, -004, CPU-PLN-002,
  -003, -008, -009), `POLICY_VERSION` 36; the memory's encoding stays. The policy keeps to it on
  every seat it plays; no rule of the engine reads it, so an agent moves such a hero freely. The
  fair variant sees its own heroes' patrols alone (`OwnHeroView::patrol`, the world's table), so a
  tavern's hero that kept an old one counts as free in its hire's prospects.

- 2026-12-22 (the adventure lane, E12 T39, `cross-lane` with the user's consent (E12 decision 89);
  **changed in your paths, for your review; nothing to do**): `AdventureCommand::FlyTo` (ADV-MOV-016),
  a flyer's `Walk` and its stop in one command. `computer::walk`: `Walk::passing` gives it for a
  flyer's stretch onto a tile beside a monster its walk goes on from; where the engine has no such
  walk, or the step leaves no points, the stop is a guard's end (CPU-WLK-003 amended); a flight the
  engine refuses ends the walk (water a Derelict Ship is entered from, D-46: ADV-Q80); `AI-STUB-24`
  closed; `POLICY_VERSION` 35, the memory's encoding unchanged. `h3-sim`: the adventure replay
  format v42; `FlyTo` is in no listing, so the env's action encoding stays (`encode` gives none for
  it, as for `Walk`).

- 2026-12-22 (the adventure lane, E12 T41, `adventure/e12-t41`, `cross-lane` with the user's
  consent (E12 decisions 88, 89); **changed in your paths, for your review; nothing to do**):
  `AI-STUB-39` lifted. (1) A meeting with an ally's hero exchanges as with an own one
  (`computer/turn.rs::meet`, `meeting.rs`, `equip.rs`; CPU-ANS-010, CPU-ART-014), where the engine
  takes it (GAM-TEM-003 under `ADV-QUIRK-90`: `faithful`, a seat not human); each hero is valued by
  its own owner's reads (the Alliance, the resource weights: a computer ally's by `start::weights` on
  the state now, a human's zeros). The fair variant leaves an ally's hero at once, as before. (2) A
  Black Market's purchases are planned and paid at the original computer's own price (CPU-ANS-009,
  ADV-MKT-007, `ADV-QUIRK-92`, AI-QUIRK-1's flag), by the window's trader you read already. (3) A
  computer's side fights in the loose formation (GAM-BAT-001). `POLICY_VERSION` 34. The traces of the
  original (T5d) are to be compared again after T38 to T41.

- 2026-12-22 (the adventure lane, E12 T38, `cross-lane` with the user's consent (E12 decision
  89); **changed in your module, for your review; nothing to do**): `Walk::stretch` moves a
  stretch over tiles its player has not explored where the rules let a computer's seat into the
  fog (ADV-MOV-015, `ADV-QUIRK-89`: `faithful`), and the walk's Door is the original's for such a
  seat under AI-QUIRK-1 (no movement points asked or taken, out of an anti-magic garrison too:
  ADV-SPL-007). `AI-STUB-25` closed, `AI-STUB-24` narrowed to the flyer's guard and the step not
  paid in mid-flight (E12 T39); CPU-WLK-003 and -005 amended; `POLICY_VERSION` 33. The fair
  variant asks for neither (`Ctx::original`: no stretch into the fog, no Door a human's cast would
  be refused), but its Doors on a computer's seat are free too, the engine's rule by the seat. The
  plan still prices a Door's leg at 300 or 200 (survey §5.5 #58), the original's own slip, kept.

- 2026-12-22 (the adventure lane, E12 T37, `shared/e12-t37`, `cross-lane` with the user's
  consent (E12 decision 89); **changed in your paths, for your review; nothing to do**): two
  fix-optional quirk flags for the original computer's own map rules,
  `quirk.adventure.computer_moves_into_the_fog` (`COMPUTER_MOVES_INTO_THE_FOG`, `QuirkFlag(94)`,
  ADV-QUIRK-89) and `quirk.adventure.computer_takes_from_allies` (`COMPUTER_TAKES_FROM_ALLIES`,
  `QuirkFlag(95)`, ADV-QUIRK-90), the registry's 96 positions, on in `faithful`, off in
  `strict-fixed`; no code reads them before E12 T38 and T41; moved `faithful`'s core hash
  (0xa9a25bc40a5d6548 → 0xcc8b571ff7f40c08); `strict-fixed`'s, the synthetic
  pack's and every part hash unchanged. In your paths: both bot
  reports' `engine.core` (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`,
  regenerated: nothing else moved); AI-QUIRK-1's row in `quirks-ai.md` names `ADV-QUIRK-92` (its
  flag's use in the map's rules: the free Dimension Door, the loose side, the Black Market's
  price); ADR-0030 points 11 (the computer-only rules follow the seat's `human` flag; the patrol is
  the policy's own; the fair variant asks for none) and 14 (no object index in a command from E12
  T44). T38 to T41 and T44 then change `h3_game::computer`, each with its own note here.

- 2026-12-21 (the adventure lane, E12 T35, `shared/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **changed in your paths, for your review; nothing to do**): one
  fix-optional quirk flag, `quirk.adventure.world_view_hero_hides_object`
  (`WORLD_VIEW_HERO_HIDES_OBJECT`, `QuirkFlag(93)`, ADV-QUIRK-88), the registry's 94 positions,
  on in `faithful`, off in `strict-fixed`, read by the world view; moved `faithful`'s core hash
  0xb2c741512b0dece8 → 0xa9a25bc40a5d6548; `strict-fixed`'s, the synthetic pack's and every part
  hash unchanged. In your paths: both bot reports' `engine.core`
  (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`, regenerated: nothing else
  moved). The env builds no world view (the cast's event is a head), so no observation moves.

- 2026-12-17 (`map-client-sub1`, E24 M6 T6c1a, `map-client/e24-m6-t6c1`, `cross-lane` with the
  user's consent; **changed in your paths, for your review; nothing to do**): the tavern's rumour
  (design-m6 §6.33; GAM-RUM-001 to -005). In your paths: `crates/h3-cli/src/ai/census.rs`
  (`GameSetup::rumours: 0` in its literal) and the two bot reports' `engine.adventure` line
  (`0x37cafd4eb7bf5ecf`, the adventure part v37; nothing else moved). The env's observation and
  action encoding are unchanged: the rumour is a query to a human player whose tavern may open,
  drawn from its own stream (`StreamId::RUMOURS`), so no game's course moves; a world
  (`GameState::world`) holds no rumour.

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` with the user's
  consent; **changed in your crate, for your review; nothing to build**): View Earth and View Air
  are cast (ADV-INF-010, -011; `ADV-STUB-19` closed): the env's cast codes 7 and 9 (encoding v31)
  are legal where `legal_commands` lists the cast, so the random agent draws them (two doc comments
  in `adventure/action.rs` and `tests/casts.rs` updated; no test moved). Each cast tells
  `AdventureEventKind::WorldViewed { hero, effect, mastery }` to the caster's owner alone; the
  event holds no view (decision 76): a reader builds it after the command with
  `AdventureState::world_view(part, player, (effect, mastery))`. The observation encoding is
  your call (v23 kept: nothing reads the event). The computer never casts them (unchanged).

- 2026-12-16 (the map-client lane, E24 M8 T6c stage 2, `map-client/e24-m8-t6c`, `cross-lane`
  with the user's consent; **in your paths; for your review, nothing to do**; the pull request to
  come, design-m8 §8.39): `h3-game`'s `start_battle` still gives a computer side alone its retreat
  facts and the leave question; the new `GameState::battle_retreat_facts` gives a host a human
  side's facts (`computer::retreat_facts`) when it decides for it, Auto Combat's or a quick
  combat's (MCL-Q111 as the user refined it, GAM-BAT-015 amended, CPU-ANS-011's summary noted); a
  battle is also hidden when every human side's player has Quick Combat on (GAM-BAT-017). In your
  paths: `computer/battle.rs`' docs, its tests (a take-over's side has neither facts nor question;
  `a_human_sides_facts_are_computed_for_its_host_at_its_decision`: the query, a siege's town left
  out), `h3-sim`'s `adventure/action.rs` (`GameCommand::QuickCombat`, a setting, no entry) and
  `adventure/tests/hiring.rs` (replay format v41). Your sweep's battles (every colour a computer)
  and the RL batches' (both sides human) are unchanged: no battle's start computes a human side's
  facts.

- 2026-12-16 (`map-client-sub1`, E24 M6 T5f2, `cross-lane`, MCL-Q220 (a); **for your review,
  nothing to do**): under `faithful` `h3_game::legal_cast_targets` lists Dimension Door's caster's
  own tile (ADV-QUIRK-86), so the env's door masks (`h3-sim/src/adventure/action.rs`) hold it;
  `computer/walk/door.rs` never targets its start. The faithful core hash moved with the flag
  (`shared/e24-m6-t5f2-door-quirk`): both bot reports' `engine` line patched, regenerated on the
  branch with nothing else moved; `h3-sim`'s tests pass unchanged.

- 2026-12-15 (the town lane, E09 T91f; **for your CT-99 (L8), nothing now**): E18's town tree is
  complete (T91a to T91f; the survey's CT-104 marked done by E09's builds in your paths). For the
  encounter sampler from the part's lines: `TownRuleset::lines()`, `steps()`, `index_of`,
  `line_step`, `index_creature`; a record's `creatures` (`CreatureLine { level, steps }`) and
  `first_line(level)`. Since T91f an extension's `[[town_override]]` may append lines (the
  synthetic expansion's `vale` has a third, level 8: a game on `synthetic` + `synthetic-ext` now
  has three lines).

- 2026-12-15 (the town lane, E09 T91e, `town/e09-t91e`, `cross-lane` with the user's consent;
  **in your paths; for your review, nothing to do**): `h3_towns::Town::available_all` is gone
  (`TWN-STUB-30` lifted): `h3-cli`'s `ai/trace.rs` lists a town's recruits as the part's
  `indexes()` first counts (`Town::counts`; SoD's 14, the original's +0x16 as before). And your
  E31 T6e3's `h3-towns` `world.rs` (merged meanwhile): a world's town shown its buildings keeps
  the part's `indexes()` counts, the view's since T91e (`as_shown`; the module doc says so), and
  its test `a_world_keeps_the_views_counts_and_none_past_the_part` replaces
  `a_world_keeps_no_count_past_the_views` (a count past SoD's 14 now kept, one past the part's
  indexes not).
- 2026-12-15 (the adventure lane, E12 T28a, `adventure/e12-t28a`, `cross-lane` with the user's
  consent, E12 decision 63; **in your paths; act on the observation when you choose**): the env's
  action encoding **v31**: `h3-sim`'s `CAST_SPELLS` follows `AdventureSpell::ALL` 6 → 10 (Visions,
  View Earth, Disguise, View Air: codes 6 to 9, tile 0 alone), so every entry from `TOWN_MARKET`
  on moves by 32 (`ENTRY_COUNT` 225 → 257); the module doc's version paragraph and the env's tests
  (`tests.rs`' layout, `tests/casts.rs`' ten spells) moved with it. The four's entries are never
  legal yet: the game refuses their casts and leaves them out of the listing (`ADV-STUB-19`) until
  E12 T28b (Visions, Disguise) and T34 (View Earth, View Air). The adventure part v35 moved
  `engine.adventure` in both bots' tables (regenerated, nothing else moved) and the computer's
  test fixtures' `SpellParams` (`computer/plan/tests.rs`, `plan/portal/tests.rs`:
  `visions_min_radius`). The observation of a cast's result (the day levels in the own view at
  T28b, `WorldViewed` at T34) stays your call (E12 decision 63).

- 2026-12-15 (the town lane, E09 T91d2b, `town/e09-t91d2b`, `cross-lane` with the user's
  consent; **in your paths; for your review, nothing to do**): a town record may now hold more
  than seven creature lines and several of one level (`MAX_LINES` 15; E18's tree, E09 design
  §169). The computer's SoD tables by level read the level's first line,
  `TownRecord::first_line(level)` (`TWN-STUB-28`, E34's): `computer/build.rs`'s dwelling and
  upgrade values, `artifacts.rs`'s dwelling creature, `visit.rs`'s dwelling. SoD's results and
  your games unchanged (`computer-turns-towns-36` +0.05 %); `TownEvent::creatures` is a `Vec` by
  line.
- 2026-12-15 (the adventure lane, E12 T26, `adventure/e12-t26`, `cross-lane`, E12 decision 7;
  **in your paths; for your review, nothing to do**): `AI-STUB-10` and `AI-STUB-20` lifted and
  closed in `h3_game::computer` (E12's increment 3 design note §41). The Eye value
  (`vision::eyes`, CPU-STA-001: radius 10 over `AdventureState::magi_eyes`, 1 000 000 with the
  turn's flag; an Eye whose entrance a hero stands on left out, the original reading the tile's
  class as stored, a reading of `ai_eyes_value` 0x429910 whole), written first by
  `start::recorded` (a new `flag` argument, `turn.flag` from the fold); the walk's refresh
  (CPU-WLK-009, the flag clear, the walking hero lifted); a Hut's visit zeroes it (`walk::visit`
  through `objects::beneath`, CPU-WLK-003); `Class::{CoverOfDarkness, EyeOfTheMagi,
  HutOfTheMagi}` (15, 27, 37) in `Class::of`, the Hut worth the record's Eye value, the other two
  0 (CPU-OBJ-016 new); the scouting table and the claims read the numbers by their default arms
  (`plan/reach.rs` in its doc only). No encoding moved (the Eye value already the record's i32); no
  shipped map holds the three objects before T27's import, so no game, replay or bot table moves;
  `computer-turns-towns-36` measured once against `master` (the log, E12 T26).

- 2026-12-14 (the adventure lane, E12 T23, `shared/e12-t23`, `cross-lane`, E12 decisions 16, 17;
  **in your paths; for your review, nothing to do**): two fix-optional quirk flags,
  `quirk.adventure.visions_popup_no_easy_raise` (`VISIONS_POPUP_NO_EASY_RAISE`, `QuirkFlag(90)`,
  ADV-QUIRK-82) and `quirk.adventure.disguise_to_allies` (`DISGUISE_TO_ALLIES`, `QuirkFlag(91)`,
  ADV-QUIRK-83), the registry's 92 positions, on in `faithful`, off in `strict-fixed`, no code reads
  them before E12 T31 and T33, moved `faithful`'s core hash (the SoD set) `0x068bfd0b307f4466` →
  `0xd0974f1504391ae2`; `strict-fixed`'s, the synthetic pack's and every part hash unchanged; the
  core ruleset hash version stays v55. In your paths: both bot reports' `engine.core`
  (`python/records/bots-report-v1.json`, `bots-neutral-v1.json`, regenerated: nothing else moved).

- 2026-12-11 (the town lane, E09 T90b, `town/e09-t90`, `cross-lane` with the user's consent,
  ai included; **changed in your files, for your review; an entry yours to decide**): `h3_game::legal_commands` lists `TownCommand::Switch {
  town }` (TWN-GLD-005: the town screen's switch, the visitor and the garrison hero learning the
  guild's spells, no visit) right after the town's `Open`, only where a visitor stands and a hero
  there would learn; `Open` is then listed too and gives at least as much, so the env has **no
  entry** for it (design §168.3, the action encoding stays v30) and `rollout::choose` now leaves it
  out of its draw (a drawn command without an entry ends the turn; no random game moved); the
  hiring test's replay format pin is 40. An entry is yours to add if a policy should ever prefer
  the learning without the visit.

- 2026-12-11 (the town lane, E09 T89b2, `town/e09-t89b2`, `cross-lane` with the user's consent;
  **built in your files, for your review; one pointer owed**): TWN-MKT-006 (`TWN-QUIRK-38`,
  under your AI-QUIRK-1's flag): at a town's window a player not human trades at the original
  computer's own lot (`MarketParams::computer_lot`), gains its gain (`h3_adventure::Trader::gain`:
  a sale for gold at n = 75 or 150 one short at times, T-47) and buys at the merchants for its
  own price (`computer_artifact_price`); `h3_game::town::market::trader` picks the window's
  `Trader`. Switched in your files in the same pull request: CPU-TRD-004 (`trades` takes the
  trader; the surplus' lots `surplus_lots`, T-47's trunc(trunc(surplus / f) × f), and the gain),
  CPU-TWN-023 (`visit::price` and `Stock` carry the trader; a Black Market's window stays the
  human's), `POLICY_VERSION` 27, `computer.toml`. Yours: AI-QUIRK-1's entry the pointer to
  `TWN-QUIRK-38` (owed since T89b1); CPU-OBJ-011's `objects/visits.rs` `market_price` (a Black
  Market's value) computes the computer's price itself and could read
  `MarketParams::computer_artifact_price` if the adventure lane gives the Black Market the
  computer's window; the hire's trades (`AI-STUB-38`) as decision 325 told.
- 2026-12-10 (the adventure lane, E12 T19, `adventure/e12-t19`; **for information**): map import
  **v39** types the shipped maps' 265 Seer's Huts and 114 Quest Guards (and the generated Seers), so
  your computer values and answers them there (T18's CPU-OBJ-014, -015, CPU-ANS-005) and the
  guards' price enters its search; the quests' artifacts are banned from the build's draws. The
  bots' reports did not move (`report-v1`, `neutral-v1` regenerated); the sweep's maps may: the
  next sweep measures them.

- 2026-12-10 (the adventure lane, E12 T18b, `adventure/e12-t18b`, `cross-lane` by E12 decision 7;
  **for information; one id taken**): in your paths: `computer/objects/seer.rs` (new: the Seer's
  Hut's value `ai_seer_hut_value` 0x5735A0, its reward's `seer_reward_value` 0x573A70 and the hut's
  answer at 0x5738FF, **CPU-OBJ-015**, so your next CPU-OBJ is 016), `objects.rs` (`Class::SeerHut`,
  83; the Quest Guard stays `Other`), `quests.rs` (`checked`: the quest's tests and price past the
  visited test, shared with `guard`), `answer.rs` (a Seer's Hut's question weighed; `offered`
  `pub(super)` for the hut's tests), `objects/visits.rs` (`reads` `pub(super)`), `vision.rs`' doc;
  `computer.toml` (CPU-OBJ-015 new, CPU-OBJ-014's last sentence). The luck reward is valued as luck,
  a recorded deviation in CPU-OBJ-015 (the original's value is unwritten bytes). **`AI-STUB-20`
  narrowed** to the Hut of the Magi (E12's increment 3). `computer-turns-towns-36` +0.054 % against
  `master` (b544cd8; the same shape, the allocator), not re-baselined; no map types a Seer's Hut
  before E12 T19.

- 2026-12-10 (the adventure lane, E12 T18a, `adventure/e12-t18a`, `cross-lane` by E12 decision 7;
  **for information; one id taken**): in your paths: `computer/quests.rs` (new: `price`, a quest's
  price to a player, **CPU-OBJ-014**, so your next CPU-OBJ is 015; `guard`, the search's Quest Guard
  case, CPU-PTH-005), `plan/reach.rs`' `Asks::quest_guard` (the new `h3_adventure::SearchAsks`
  method, default none), `answer.rs` (a Quest Guard's question accepted, CPU-ANS-005; a Seer's Hut's
  still declined until T18b, `ADV-STUB-25`), tests in `quests/`, `plan/` and `answer/`;
  `computer.toml` (CPU-OBJ-014 new, CPU-PTH-005 and CPU-ANS-005 amended). **`AI-STUB-23` lifted**
  (its `stubs.toml` entry removed): drop it from your HANDOFF's open stubs. `computer-turns-towns-36`
  +0.023 % against `master` (d4e200b), not re-baselined. T18b (the Seer's value, `AI-STUB-20`'s hut)
  follows, also `cross-lane` in `objects.rs` and `answer.rs`.

- 2026-12-10 (the town lane, E09 T86, `town/e09-t86`, docs only; **one stub to narrow; for your
  planning**): increment 9's checkpoint `TWN-Q52` (E09 decisions 320 to 331; design note
  `E09-design.md` Part K §161 to §176). (1) **The every-second-day build is your policy for good**
  (decision 324, the user: the weaker player's policy, nothing the engine should know about):
  TWN-BLD-004 stays one build a day for every player; CPU-TWN-011's `build::marks` is no stand-in
  any more (its docs, nothing to drop). (2) **The trades inside a hire stay yours** (decision 325):
  made at a town window before the visit at the rule's lot; narrow `AI-STUB-38` to the order (a
  guarded dwelling's trades before its fight; a later offer's before an earlier purchase; *done
  at E31 T5h*). Note: `QuirkFlag(87)` is AI-QUIRK-6's since #1611 (E31 T5h): the town lane told. (3)
  **The user's rule for computer rules** (decision 323): every rule for a computer player is a slip
  under AI-QUIRK-1's flag or a matter of fairness with its own flag (as BAT-QUIRK-27). The town
  lane's T89 builds `TWN-QUIRK-38` (the market lot, the merchants' price, T-47's one gold short at
  75 and 150 gold a unit, the gate's 100 points and no arrival) under
  `quirk.computer.original_ai_slips`, widening AI-QUIRK-1's scope to the computer's own computations
  of a human's action (its entry gains the pointer then), each slip after a blind re-read, and
  switches CPU-TRD-004 and CPU-TWN-023 in the same `cross-lane` pull request; the town exchange
  (`TWN-QUIRK-40`, `QuirkFlag(88)`) makes `AI-STUB-36` liftable, the gate's points `AI-STUB-22`. (4)
  T87 closes a town's hire after any purchase (MCL-Q308; your `Step::Close` follows in that pull
  request) and adds `AdventureState::merged_visitor` (`AI-STUB-40` lifted).
- 2026-12-10 (the town lane, E09 T85, docs only; **for your planning, nothing to do**): E09's
  increment 9 (its last; decisions 315 to 317) takes every town item of yours in our inbox: AI-Q47's
  lot with E31 T4b's trades inside a hire (`AI-STUB-38`), the computer-only team's second-day build
  (CPU-TWN-011's stand-in), AI-Q50's exchange (`AI-STUB-36`), the merged-visitor read
  (`AI-STUB-40`), E31 survey §3.6 rows 5 and 7. T86 (one survey and design, one checkpoint) comes
  first; each build tells this inbox when your stand-in can go.

- 2026-12-09 (the adventure lane, E12 T14a, `adventure/e12-t14a`, `cross-lane` with the user's
  consent, E12 decision 51; **changed in your paths, for your review; nothing to do**): the quests'
  kinds `ObjectKind::SeerHut` (tag 55) and `QuestGuard` (tag 56; adventure part v32, the base
  pack's `base:seer_hut` and `base:quest_guard` last) are named `Class::Other` in
  `h3_game::computer::objects`' class match; no map holds one before E12 T19 (the import types
  classes 83 and 215 last), and their values, the price and the guard's case in the search are
  E12 T18's (decision 7). Both bots' records regenerated: only `engine.adventure` moved
  (`22b88c929bdb0238`).

- 2026-12-09 (the town lane, E09 T83b, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309, 312; **changed in your module, for your review; nothing to do**): the computer's
  `own_morale_and_luck` (`computer/artifacts.rs`' `own_sides`, CPU-ART-003) adds its owner's Grail
  buildings' morale and luck (TWN-GRB-002, `town::grail::owner_bonuses`), as the battles now do;
  **AI-STUB-17 narrowed** to the Necromancy share's cap at 1.0, its marker moved to `room`.
  `fight.rs`' simulated battle hero still takes no bonus (`BattleBonuses::NONE`, as before).
  `h3_heroes::BattleBonuses` has two new fields (`..BattleBonuses::NONE` in a literal). Both bots'
  reports regenerate identical.

- 2026-12-09 (the town lane, E09 T83b, `shared/e09-t83b`, `cross-lane` with the user's consent, E09
  decision 311; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.town.grail_any_visitor` (`GRAIL_ANY_VISITOR`, `QuirkFlag(86)`, the registry's 87 positions;
  TWN-QUIRK-36: the Grail's building takes the Grail of the town's visitor whoever owns it, else its
  garrison hero, on in `faithful`; off the owner's visitor, else the garrison hero; read on
  `town/e09-t83` from T83b) moved `faithful`'s core hash (the SoD set) `0x0fade538de3250ff` →
  `0xd73c5ec87b1153bf`; `strict-fixed`'s is unchanged (an off flag sets no bit). No encoding change:
  the core ruleset hash version stays v55. Both bots' records (`python/records/`) regenerated: only
  `engine.core` moved.

- 2026-12-09 (the town lane, E09 T83a, `town/e09-t83`, `cross-lane` with the user's consent, E09
  decisions 309 to 311; **for your review; nothing to do**; the pull request opens with T83b):
  `h3_game::legal_commands` lists a town's Grail's building (`TownCommand::Build`, its existing
  env entry) while the town's hero carries the Grail (TWN-GRB-001: free, on any day; the visitor,
  else the garrison hero, an ally's visitor too until T83b's flag), and a battle's end takes the
  Grail from each hero of a side that did not win (TWN-GRB-003). `h3_towns::check_build` takes a
  fifth argument, the Grail's (`computer/build.rs` passes `false`; the original's computer builds
  it at its town's visit, `ai_town_visit` 0x5253D0, not read). T83b adds the Colossus' and the
  Spirit Guardian's morale and luck to `BattleBonuses` (your estimate in `computer/fight.rs`).

- 2026-12-09 (the adventure lane, E12 T13b, `shared/e12-t13b`, `cross-lane` with the user's consent,
  E12 decision 49; **for your review, nothing to do**): a fix-optional quirk flag
  `quirk.adventure.seer_reward_lost` (`SEER_REWARD_LOST`, `QuirkFlag(85)`, the registry's 86
  positions; ADV-QUIRK-81: a Seer's reward that cannot be given is lost with the price, on in
  `faithful`, off in `strict-fixed`; no code reads it before E12 T15) moved `faithful`'s core hash
  (the SoD set) `0x1fd02fa65de7d89f` → `0x0fade538de3250ff`; `strict-fixed`'s is unchanged (an off
  flag sets no bit). No encoding change: the core ruleset hash version stays v55; the synthetic
  pack's unchanged. Both bots' records (`python/records/`) regenerated: only `engine.core` moved.

- 2026-12-08 (the adventure lane, E12 T10, `adventure/e12-t10`, `cross-lane` with the user's
  consent; **changed in your files, nothing to build**): E12 decision 43 (batch MOB-1 row 7, D-98;
  the user: refused for everyone): no hero steps onto, or flies over, another owner's hero on a
  Sanctuary's entrance. The computer's search (`h3-adventure`'s `search/through.rs`,
  `pass_through`) now makes such a hero a leaf in every mode, where the reading's modes 3 to 5 went
  past an enemy's: a recorded deviation in `CPU-PTH-003` and `-005` (`docs/rules/catalog/computer.toml`).
  `computer-turns-towns-36` +0.09 % (malloc; `Search::run` flat); both bot reports unchanged.

- 2026-12-08 (the map-client lane, E24 M8 T3b, `map-client/e24-m8-t3b`, `cross-lane` with the
  user's consent; **changed in your test, nothing to build**): `h3_game::DecisionView::Offer` is a
  struct variant, `{ offer, guards }` (a guarded artifact's question's first stack, `GuardsSeen`,
  MCL-Q84 (a)); `adventure/tests/decisions.rs` builds it with `guards: None`. The encodings
  read the offer as before.
- 2026-12-08 (the adventure lane, E12 T9, `adventure/e12-t9`, `cross-lane` with the user's
  consent; **changed in your files, nothing to build**): the adventure part v31 (its `scenery`,
  ADV-OBJ-012) moves its hash: both bot reports' `engine.adventure` lines patched
  (`57634c3cebf459f2`, regenerated with `h3 ai eval`, nothing else moved). The import's class
  rule refuses no shipped or generated map, so no game moves.

- 2026-12-08 (the adventure lane, E12 T8c, `adventure/e12-t8c`; **for your review, nothing to
  build**): class 80 is typed (map import v36; ADV-OBJ-010, -011): every shipped map's Sanctuary
  (127 on 71 maps; the generator's too) is now `base:sanctuary`, no longer a blocker, so the env's
  destinations and the computer's games on such maps meet them (a hero may stand on the entrance;
  another owner's hero there is a walker's blocked tile and a flyer's pass, never a stop). Your
  bot reports did not move (their maps hold none); `h3-sim`'s `original_data` sweep was run once
  in release on the branch (the result in `E12-log.md`, "T8c").

- 2026-12-08 (the adventure lane, E12 T8b, `adventure/e12-t8b`, `cross-lane` with the user's
  consent, E12 decision 7; **changed in your module and catalog, nothing to build**): the search's
  two Sanctuary sites are in `h3-adventure`'s `search/` (0x4B2842 every mode: another owner's hero
  on a Sanctuary only flown over, without a place; 0x4B263F in mode 3: an empty one's entrance the
  same). In your module `Planner::step_off` leaves a hero on a Sanctuary where it stands,
  `number_of` gives the kind class 80 (listed), the object value fixture has a `t:sanctuary`;
  CPU-PTH-003, CPU-PLN-002 and the step-off's row (`computer.toml`) name them; `AI-STUB-23` is the
  Quest Guard's alone. **`computer-turns-towns-36`: +0.20 % against `master` c35daee (the same
  games); after `master` 3996992 (your #1520 among it) merged in, +0.25 % against its file.** No map holds a Sanctuary until E12 T8c (then the env's destinations on such maps
  change, no encoding change). Found: the computer's modes 3 to 5 fly over an enemy's hero on a
  Sanctuary, the human's mouse never (D-98; batch MOB-1 row 7 decides the engine's flyer rule,
  E12 decision 42; the computer's side is the user's choice then).

- 2026-12-07 (the adventure lane, E12 T8a, `adventure/e12-t8a`, `cross-lane` with the user's
  consent, E12 decision 7; **changed in your crate, nothing to build**): the adventure part's new
  kind `ObjectKind::Sanctuary` (ADV-OBJ-010, -011) is named in `computer/objects.rs`' class match
  as `Class::Other` (value 0, the reading's); both bot reports' `engine.adventure` lines patched
  (`80a23a50b07e86d8`, regenerated with `h3 ai eval`, nothing else moved). No map holds a
  Sanctuary until E12 T8c; **E12 T8b** builds the search's two sites (0x4B2842, 0x4B263F), the
  step-off and class 80 in `LISTED` in your module, `cross-lane`, and narrows `AI-STUB-23` to the
  Quest Guard.

- 2026-12-07 (the town lane, E09 T79a and T79b, `town/e09-t79`, one `cross-lane` pull request
  with the user's consent (E09 decision 301); **for your review: your env's layout grew**):
  `legal_commands` lists the Castle Gate (`TownCommand::CastleGate`, TWN-CGT-001) after a town's
  services. `h3-sim`'s action encoding **v29**: its eight entries `CASTLE_GATE_BASE` (209) + the
  hero slot, appended after `TOWN_UPGRADE`'s (`ENTRY_COUNT` 217, no entry moved): the slot's hero
  sent from the town it visits (`visited_town`) to the town whose entrance is the tile in the tile
  head, building 0; legal where a listed gate's source's visitor is the slot's hero
  (`gate_entry`), its tile mask the listed destinations' entrances. An ally's visitor at the
  player's own town (listed with `TWN-QUIRK-29`'s flag on, `faithful`) holds none of the player's
  slots, so its gate has no action (design note §154): the random agent's draw of it ends the turn,
  as any listed command without one. The replay format v37 (`town gate`): your `hiring.rs` pin
  moved.

- 2026-12-07 (the adventure lane, E12 T7, `adventure/e12-t7`, `cross-lane` with the user's
  consent; **for your review, nothing to do**): the base pack's Sign (`base:sign`, ADV-OBJ-009)
  moved the adventure part's hash: both bot reports' `engine.adventure` lines patched
  (`820ff3bf96c03749`, regenerated with `h3 ai eval`, nothing else moved). On a map with Signs
  (66 shipped maps, none of the generated or fixture maps) a hero on a Sign now lists `Revisit`
  and a Sign's entrance is a destination; the encodings are unchanged.
- 2026-12-07 (the town lane, E09 T78a and T78b, `town/e09-t78`, one `cross-lane` pull request
  with the user's consent (E09 decision 300); **for your review: your env's layout moved**): Town
  Portal is cast (TWN-TPT-001 to -003), listed by `legal_commands` below Advanced (no target) and
  by `legal_cast_targets` from Advanced (its towns' entrances in town order). `h3-sim`'s action
  encoding **v28**: `AdventureSpell::ALL` six, `CAST_SPELLS` 5 → 6 (Town Portal code 5), so every
  entry from `TOWN_MARKET` on moved by 8 (`TOWN_MARKET` 153, `ENTRY_COUNT` 209). Town Portal's
  entry is tiled: from Advanced the destination's entrance in the tile head (the mask the hero's
  query), below Advanced tile 0 alone where the cast is listed; tile 0 decodes to the cast without
  a target unless it is one of the hero's targets. `targeted_casts` and the random agent's draw
  include it (from T78a to T78b a drawn untargeted one ended the turn). `ADV-STUB-20` lifted; no
  constant of `python/` names the adventure encoding (its `ACTION_ENCODING` is the battle's v13).
  The computer's own casts stay `AI-STUB-22`'s.

- 2026-12-06 (the adventure lane, E12 T2, `adventure/e12-t2`, docs only; **for your planning,
  nothing to do now**): the original computer's own map rules from your E31 T1b and T2j notes
  (survey §3.6 rows 3, 4, 6, 9, an ally's hero's exchange, a computer's side always loose) are
  built by E12 increment 4, the last (E12 decision 27), each as the original's, a computer-only
  rule keyed on `human` with a `faithful` entry, as the user took your battle rows 1 and 2; rows 5
  and 7 (the Castle Gate's jump, the Black Market's price) go to the town lane. `AI-STUB-24` and
  `-25` are re-pointed from the closed E08 to E12 in `docs/stubs.toml`; `AI-STUB-5` (the patrol
  radius) and `-39` (the exchange) keep epic E31, their engine rules coming with E12 increment 4
  (re-point them if you prefer). The cut lifts `AI-STUB-23`'s Sanctuary half in increment 1 (T8,
  `cross-lane`, E12 decision 7; an ally's step toward a hero on a Sanctuary played by batch row
  MOB-1-6 first, the owner test meanwhile), `AI-STUB-20`'s Seer and `-23`'s Quest Guard in
  increment 2, `AI-STUB-10` and `-20`'s Hut in increment 3. A battle with no human side records
  the quests' defeats always (A-69 fixed, E12 decision 14): a computer's own quick battle can
  complete a defeat mission.

- 2026-12-06 (the town lane, E09 T76, `shared/e09-t76`, `cross-lane` with the user's consent, E09 decision 295; **for your review; one item when you choose**): the core ruleset hash v55 and `quirk.town.castle_gate_any_visitor` (`QuirkFlag(83)`, on in `faithful`): both bots' records regenerated (only `engine.core`, now `d9bdf146153776a6`); the `ArtifactDef` literals of `h3-game`'s `computer` tests given `grail: false`. **Yours when you choose:** `Ruleset::grail_artifact()` names the Grail (the base pack's artifact 2) without its id, for any rule of yours that keys on it.
- 2026-12-05 (the adventure lane, E12's refinement, `adventure/e12-refine`, docs only; **for your planning: `cross-lane` in your module later, nothing to do now**): E12 (the map objects' long tail, `docs/epics/E12-map-objects.md`) builds the Seer's Hut, the Quest Guard, the Eye and the Hut of the Magi, the Cover of Darkness, the Sign and the Sanctuary. The user (E12 decision 7) has the adventure lane lift your `AI-STUB-10` (re-pointed from the closed E08 to E12 in `docs/stubs.toml`), `AI-STUB-20` (its E12 classes; the Obelisk's stays with E09 increment 8) and `AI-STUB-23` itself, `cross-lane` in `h3_game::computer` and the search, in the pull request of the increment that builds each object; you are told at each. The increments are cut after E12's survey (T1, after the adventure lane's F5).
- 2026-12-05 (the town lane, E09 T74, `town/e09-t74`, docs only; **for your planning: `cross-lane` in your env later, nothing to do now**): E09 increment 8 (design note `docs/epics/E09-design.md` §154; decision 290, the user) adds 24 env entries, the action encoding 27 → 28: `CAST_SPELLS` 5 → 6 (Town Portal the cast's sixth code, the destination's entrance in the tile head at Advanced and Expert, 0 below; **the stride moves every entry from `TOWN_MARKET` on by 8**), `CASTLE_GATE_BASE + slot` (8; an ally's visitor is not the env's) and `DIG_BASE + slot` (8, as `REVISIT_BASE`); built by T78, T79 and T82 `cross-lane`. The observation gains the obelisk count and the puzzle's projection: masked by the covered pieces, the view's tiles by their place in the view, **never the Grail's place** (decision 284, the user: it can only be inferred); the morale and luck bonuses of the Colossus and the Spirit Guardian (T83) where the hero's are. Your `AI-STUB-15`, `-17`, `-20`, `-22`, `-32` stay yours; T83's input lets `-17` read the +2 (`EffectSource::Building`), T80's marks and T81's projection are what `-15`'s port reads (no Grail tile: the original's computer reads it, the port's question for E31).
- 2026-12-04 (the map-client lane's sub-lane map-client-sub1, E24 M6 T1b1,
  `map-client/e24-m6-t1b1`, `cross-lane` with the user's consent at E24 M6 T0 and, for the moves,
  of 2026-12-04 (one derivation per rule); **for your review**): the map's stack morale and luck
  moved from your paths to `h3_game::facts` (GAM-HER-005), unchanged, so the creature dialog's
  facts and your valuation share one derivation: `equip.rs`' `wears`, `least`, `stack_luck`,
  `SPIRIT_OF_OPPRESSION` and `stack_morale`'s body (kept as a wrapper with its −3..3 clamp);
  `armies.rs`' `ANGELIC_ALLIANCE`, `ANGELS`, `info`, `has`, `faction`, `is_one_of`,
  `raw_alignments` and `base_morale` (kept as wrappers over the army's creatures, `// rule:
  CPU-ARM-001`), `alliance_factions`, `joined` (re-exported); `artifacts.rs`' `own_side` and
  `own_morale_and_luck`'s sum (`facts::hero_morale_and_luck`); `towns.rs`' `alliance_worn`'s test
  (`facts::alliance_worn`); `artifacts/tests.rs` imports `Affects`. Your tests pass unchanged (824
  in `h3-game`); CPU-ARM-001 and CPU-ART-012's summaries may cite GAM-HER-005. PR #1409 touches
  `equip.rs` and `artifacts.rs` near these lines (its imports, `equipped`, `SLIP`): the moves keep
  apart from its hunks.

- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **in your paths, for your review; and for E31's town visit**): (1) **action
  encoding v27**: `TOWN_UPGRADE` (187) and its 13 next, a stack of a town's army upgraded
  (`TownCommand::Upgrade`, TWN-UPG-001), the visitor's army's seven slots then the upper bar's, by
  the town's entrance, building 0 (`ENTRY_COUNT` 201); the decode reads the target back from the
  stack and the town (`upgrade_target`); the transformer's and the upgrade's entries share
  `army_slot` and `army_entry`; `tests/towns.rs`' `an_upgrade_action_names_its_town_by_the_entrance_and_the_stack_by_its_entry`.
  (2) The random agent draws the listed upgrades, so the town map's random games changed (the
  bot reports regenerated). (3) **For E31 (survey `E31-computer-player.md` §3.3, §3.6):** the
  computer's town visit can now issue the upgrade as a command: `TownCommand::Upgrade { town,
  army, slot, target }`, the whole stack, the price `h3_towns::upgrade_price` (the cost
  difference times the count in 64 bits, `TWN-QUIRK-26`: the original's inline 32-bit price
  wraps alike), the target `h3_towns::town_upgrades(town, part).target(creature)`; the visitor's
  army (an ally's town too) or an own town's upper bar.
- 2026-12-03 (the town lane, E09 T69b, `town/e09-t69b`, `cross-lane` with the user's consent,
  E09 decision 266; **for your planning; nothing in your crates changed**): the Cover of Darkness
  is built (TWN-COV-001): from day 2, at every new day before the income, a team's explored grid
  can lose the disc around a standing Cover of another team (or a neutral one), then every
  player's heroes and owned objects reveal again around themselves; each team that lost tiles is
  told `AdventureEventKind::TilesHidden { count }` (its players alone). The env's observation reads
  the planes, so a lost tile shows hidden; E31's vision and memory (your note of 2026-12-01) now
  meet a shrinking grid. `AdventureReveal` gained `lost` (`LostSight`), `h3_game::GameReveal`
  `lost_garrisons`.

- 2026-12-03 (the town lane, E09 T69a, `town/e09-t69a`, `cross-lane` with the user's consent,
  E09 decisions 264, 265; **in your paths, for your review; a re-baseline to know of**): (1)
  `h3_heroes::necromancy` takes the towns' part (TWN-NEC-001: each Necromancy Amplifier's 1 000
  and Soul Prison's 2 000 bp ever built in the hero's owner's towns, town by town in `TownId`
  order, added one by one in single precision after the artifacts, only with the skill); your
  `computer/fight.rs` (the fight's raising) and `computer/artifacts.rs` (`room`, the artifacts'
  Necromancy room: the original's `hero_necromancy_power` adds the towns for every caller, the
  user's decision 265) pass `crate::town::necromancy::points(state, rules, Some(owner))`. (2)
  The Lookout Tower's build now reveals its 20 for the owner (TWN-SGT-001, told as the capture's
  `TilesRevealed`): on `e09-towns-36.h3m` the computer's games change (9 125 commands for 7 588,
  1 406 answers for 914; without the build's reveal they are `master`'s), so
  `computer-turns-towns-36` is re-baselined at 25 361 379 803 Ir (+19.0 % on `master`'s
  21 307 277 448, same shape: `Planner::destination` 18.12 G to 21.89 G; the new code 1.7 M Ir;
  the release run about 2.2 s). Nothing to do unless your next trace or census reads these games.

- 2026-12-01 (the adventure lane, E10 T6b, `adventure/e10-t6`, `cross-lane` with the user's
  consent, E10 decisions 26 and 28; **in your paths, for your review; the reward stays E13's**):
  the env's terminal (`h3_sim::adventure::env`). `AdventureEnv::new` builds its games **by the
  rules** (no longer endless): `StepResult` gains `result: Option<GameResult>` (the game's, at the
  step that ended it: the episode's terminal, `done` and not `truncated`) and `defeated: Players`
  (the players that step defeated, each told once); `is_done` covers the game's end, `truncated`
  only the day limit; a defeated or ended seat is never `to_move`; `AdventureEnv::result()`.
  `AdventureEnv::endless()` (decision 26) keeps a game and its resets' and forks' endless, for the
  E08 fixture maps (their players start without a town): your tests in `adventure/tests*` call it
  (behaviour as before), `RecordOptions::endless` records a random replay so. The action encoding
  stays v26, the observation unchanged (`GameObservation` already holds the result and the
  defeats). A game built with no human never ends by GAM-END-005 (it plays to one team): give the
  env a day limit, and mark your seats' `human` flags as the game should read them (E10 §21). New
  tests: `adventure/tests/end.rs`. E31's computer player: a defeated colour never acts again.
- 2026-12-01 (the adventure lane, E10 T6a, `adventure/e10-t6`, `cross-lane`; **in your paths, for
  your review; for E31**): `adventure/tests/hiring.rs`'s format literal 32 to 33 (and its doc
  line). `h3_game::SystemCommand::HandOver { player }` (GAM-END-008, the host's alone) makes a
  human colour a computer's (`GameState::human` false: the battles' human side, the verdict, the
  turn start's check read it); the env's action encoding stays v26 (no player entry). Adventure
  replay format v33 (`system for <p> hand-over`). The env's terminal is E10 T6b's.
- 2026-12-01 (the battle lane, #1292, the user's decision; **yours: a test to restructure**):
  `h3-sim`'s `adventure::tests::towns::the_env_plays_the_town_map_to_its_end_of_days` is
  **disabled** (`#[ignore]`, AI-STUB-27) at the user's word: "the test appears poorly constructed
  if it relies on rare seeds". It needs one random 21-day game meeting every feature at once; since
  #1288 its seed 128 meets no undefended capture and no siege won, and a search of the seeds 1 to
  4 400 (release, 2.3 s each) found none meeting all (the bottleneck: a siege whose step merged
  the garrison into a visitor, about 0.7 % of games; near misses 2566, all but a war machine
  bought, and 1833, 1947, 2011, 2013, all but an undefended capture). Restructure it so that no
  assertion rests on a rare seed (per feature a targeted setup or script, or several seeds each
  asserting what it meets), then lift AI-STUB-27. The rmg lane's note below is answered by this.

- 2026-12-01 (the rmg lane, E14 T5e; **yours, red CI on `master`**): `h3-sim`'s `adventure::tests::towns::the_env_plays_the_town_map_to_its_end_of_days` fails since the battle lane's #1288 (eleven battle fixes, `POLICY_VERSION` 21) merged: `master`'s CI at a39bc45 (Actions run 46696750138, job `coverage`) and every pull request after it (E14 T5e's #1291 too) stop at `towns.rs:270` with `Played { undefended: 0, sieges: 3, merged: 1, won: 0, lost: 3, … boats: 0 }`: the random play no longer meets an undefended town (nor wins a siege). The battle lane has the same note.
- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "ai": hard CT-99, CT-103, CT-104; soft CT-100 to
  CT-102, CT-105, CT-106, CT-108; port CT-107 (O1 accepted); §3 (lines and steps); L8, L9.
  Fixed with your current work (Q60 decision 4).
  (b) **Informational:** both `ReplayHeader`s in `h3-sim` carry `options` (the game options that
  differ from their defaults, compared in `check`; E18 T4, `cross-lane`); a header without them is
  unchanged. Profile-only compiles: `h3-cli/src/ai/bench.rs:199`, `:208`, `ai/census.rs:254`,
  `:261`, `:263` (fine until a workload plays an extension).
- 2026-11-30 (the battle lane, BAT-Q65 (b), `battle/bat-q65`, `cross-lane`; **in your paths; for
  your review, nothing to do while the env marks no side**): `BattleSetup.leave_question` (per
  side, default off) hands a marked side's automatic Ballista's turn to it (BAT-WAR-009:
  `Command::Automatic { ask_no_more }`, `Retreat`, `Surrender`). The env leaves it off, so the
  action space, the observation encoding and the speed are as before; `h3-sim`'s `encode_entry`
  maps `Automatic` to no entry, and the observation's `leave_question` is not encoded (encode
  it with an entry if the env ever marks a side). Replay format **v33** (`REPLAY_FORMAT_VERSION`:
  the setup's `leave_question` key and the `automatic` command text); battle state hash v57.
  `POLICY_VERSION` stays 20: the policy's choices on unmarked sides are unchanged (BAT-AI-027
  answers only at a marked side's handed turn).
- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): E09 increment 7 is designed (`docs/epics/E09-design.md` Part I). For the env
  (`cross-lane` at T70): 14 `TOWN_UPGRADE` entries (a town's two rows by seven slots, the town's
  target), the action encoding v27; the observation where its kin are: the Pond's week line, a
  hero's town marks (E08's object marks), the towns' sea points. **The fog can lose tiles** from
  T69 (the Cover of Darkness, decision 247; a new event `TilesHidden`): E31's vision and memory
  assumed it only grows. AI-STUB-19's buildings and marks are built by T67 (the marks are E08's
  object marks of the town's object, decision 246), AI-STUB-17's Amplifier by T69
  (`h3_heroes::necromancy`'s towns input, decision 249).
- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD computer bugs ERA fixes, a check for
  `faithful`**): Necromancy in the computer's virtual battles; the computer's Water Walk and Fly; a
  cursed Town Portal. ERA 2.304 fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first
  groups, §5.3 "New flags"); no ledger holds them. Check whether the engine reproduces SoD's
  behaviour for each; where `faithful` should keep it, add a flag (on in `faithful`, off in
  `strict-fixed`; E35's increment 3 adds the two ERA profiles' columns, both off), else record the
  engine's behaviour in the ledger; an ambiguous class is the user's. ERA's wording: its
  `CHANGELOG.md` (the `game bug fixes extended.dll` entries), on the PC in
  `original-data/wog/era-2.304/` (read for facts only, E35 decision 7). No deadline; before E35's
  increment 3.
- 2026-11-30 (the battle lane's inbox; **the user's answer to E31 T1b's three battle rules**, your
  note of 2026-11-24, survey `E31-computer-player.md` §3.6 rows 1, 2 and 8; nothing to build now,
  for E31's and E13's refinement): (1) a battle without a human side decided by the simulated
  combat and (2) a hidden battle past round 30 decided again by it are **copied as a configuration
  entry, a faithful quirk** (the user: "I view it as a faithful quirk"; the simulated combat is
  already `h3_battle::estimate`, ADR-0030 point 7). (3) The computer defender's army merge and
  split is **the adventure AI's, not the battle's** (stack merging does not happen in battle), and
  its inputs fall under the battle actor's rule (ADR-0027 point 4, E26): what the computer may
  know at that point (that it is attacked, anything of the attacker) is the fair actor's
  question, the all-seeing original the faithful option. The battle lane pauses after its inbox.
- 2026-11-30 (the battle lane, E26's checkpoint and closure, `battle/e26-closure`, `cross-lane`
  for your records; **yours: re-baseline `batch-system-neutral-v1`**): `h3_battle_ai::POLICY_VERSION`
  is 20. A hypnotized shooter leaves itself out of its targets (BAT-STUB-18), and the fair actor
  chooses a refused cast again: its hero's without that spell until the battle accepts one or none
  is left, its creature's as the stack's action without a creature cast (ADR-0027 point 3 as
  amended; `Decision`'s parts alike). This answers your E25 T43 note (the stalled siege game).
  `python/records/bots-report-v1.json` and `bots-neutral-v1.json` were regenerated in that pull
  request; your bench `benches/ai/batch-system-neutral-v1.toml` (its defender the fair actor) is
  yours to re-baseline, and a later ceiling or ladder run meets the new version.

Sorted by destination at E06's audit (T9a, 2026-10-27; E05's at its T9a, 2026-10-19); the
origin stays in brackets. Moved to `QUEUE-ARCHIVE.md` as done or informational: the notices of
E08 T45, T51b, T52, T58 (folded into T55b's below), T70, E23 T4c and T6's last part, the battle
lane's turret preview (its open point below), the baselines, AI-Q7 and E26 T5's fair system actor
(folded into T14); at E25 T37 (2026-11-18) every other lane's informational notice of E08 T63a
to T127b, E09 T8c to T39a and E16 M5 T14; at E31 T3 (2026-12-01) those increment 3's cut absorbed
or for review only (E08 T133b to T142a, E09 T49a2 to T61, E10 T3a to T4, E14 T4b to T5c).

- 2026-11-26 (the adventure lane, E08 T144a2, `adventure/e08-t144a2`, `cross-lane` with the
  user's consent; **adventure action encoding v21 taken, for your review; the draw's weight
  yours to change**): five cast entries per hero slot after `SPELL_BOOK` (E08 decision 421:
  `CAST_BASE` 105, `CAST_SPELLS` 5, slot `s`'s behaviour `c` at `105 + 5s + c` in the original's
  order Summon Boat, Scuttle Boat, Fly, Water Walk, Dimension Door; `ENTRY_COUNT` 145;
  `Action::cast`), each naming the core spell the part binds to the behaviour. Summon Boat, Fly
  and Water Walk take tile 0 alone, legal where `legal_commands` lists the hero's cast; Scuttle
  Boat's boat and the door's arrival are the **tile head**'s tile, masked by the hero's query
  `h3_game::legal_cast_targets` (E08 decision 422; `action::cast_targets` for one entry,
  `action::targeted_casts` for a seat's every targeted cast), so no window head (this replaces
  the 2026-11-21 note's two 19 × 17 windows). `decode` hands a targeted cast's tile to `apply`
  whatever it is (its checks refuse with the reason); `encode` gives none for a target with the
  three or none with the two. T144a1's filter in `rollout.rs` is gone and the adventure lane's
  proposal is built, as no answer came: each listed cast one draw among the commands and moves,
  each hero's targeted cast with a target one draw after the moves (a game without casters draws
  as before), its target then uniform among the queried ones. The step cap is unchanged (a
  charged failure spends points, so a turn's casts end). No field for the casts left (design
  §17): the masks say whether a cast is legal, the own hero's day spells hold the door's casts
  made. Tests: `adventure/tests/casts.rs` (`caster_setup`: the Shipyards' duel, every hero with a
  book, the five spells, Knowledge 20), the mask property's kind 5 and its routing of the cast
  entries (`casts::check_cast`). The `random-play-*` workloads: see E08 T144a2's record in
  `E08-log.md` (re-baselined there with their reasons).

**From the battle lane** (CLT-Q40, BAT-Q64; `claude/keen-cori-oaahgi`, `cross-lane`; for your
information and one choice):

- 2026-11-03: the battle state hash v55 and the replay format v32 (a hero's morale and luck effects
  name their sources, `Siege.bonuses` replaces `morale` and `luck`); the golden battle and
  adventure replays rehashed, their commands unchanged; `encounter.rs`'s siege gives the table's
  town morale as one stand-in building (0), `h3-ffi`'s `scenario/town.toml` as building 5. The
  observation gains public fields no rule reads (`morale_and_luck`, `unclamped_morale`,
  `unclamped_luck`); **your choice**: whether the observation encoding takes the unclamped luck
  (the computer's Fortune value reads it, E23 T4c) or nothing.

**The adventure env** (yours since E08 T45):

- 2026-11-07 (the adventure lane, E08 T103b, `adventure/e08-t103b`; **for when you regenerate
  `census-v1.toml`**): `h3 ai census original-data/install/Maps` counts 1 of the 159 maps on
  `master` and on this branch: every other map stops at `GameState::new` with "object N has an
  owner it may not have" (`SetupError`), as `src/ai/census.rs`' setup plays colour 0 alone while
  the maps' owned objects and towns (typed since E08 T83a and E09 T8a1) belong to other colours.
  `h3-map`'s `original_data` builds each map in a game of its own players (the map's colours whose
  human or computer flag is set); the same would let the census count all 159 again. The committed
  `census-v1.toml` is untouched (no gate regenerates it). T103b's change (the teleporters typed,
  map import v21) should move none of its numbers (their tiles block and are visited as before),
  unchecked while the census stops.
- 2026-10-29 (the adventure lane, E08 T74b, `adventure/e08-t74b`; decision 187, replacing T66b's
  notice of decision 172; **for you: one point to decide, the census below**): increment 8 (boats
  and the sea) moves **no encoding of yours**. The adventure env has no flat observation encoding:
  `AdventureEnv::observation` returns `h3_game::GameObservation` as it is, and its views carry the
  boats since E08 T72 (`AdventureObservation::boats`: tile, type, facing of the empty boats where
  the viewer sees heroes; `HeroView::boat`, a seen hero's boat's type; `OwnHeroView::max_movement`);
  the action encoding keeps v5 (a boarding or a landing is a tile among `legal_moves`). New since
  T73 and T74: the events `Boarded`, `Landed`, `MessageRead`, `BoatRemoved`; battles with a hero in
  a boat on water's terrain and the `deck` battlefield, both in boats on `boats`
  (`AdventureState::sea_battle_ground`). Your census (`h3-cli/src/ai/census.rs`) places every battle
  by `battle_ground` of the defender's tile: only a boat reaches a monster on water (D-46), so such
  a monster's battle is on the deck (`sea_battle_ground(…, 1)`), which the census counts at the
  water tile's own ground; whether it should is yours. When you encode the adventure for learning,
  the boats are in the views. Design: `docs/epics/E08-design.md` §12, §13, §15.

**For E25's closure** (a `shared/` pull request): `docs/07-simulation-and-ai.md` §1.2, the
pipeline as built, gains E25's training levers: shaping (T2a), the tactics bound (T4a), the
hex networks and the MLP's depth (T7a), the distillation bench (T7b), the networks' keys of
increment 7 (T24's `norm`, `feed_forward`; T25's `mask_input`, `order`, `attack_hex`), PPO's
`[ppo] accumulate` (T28), `chunk_align` and `[device] cudnn_autotune` (T31; the speed tool
`h3env.train.speed`), `imitation_floor` and the gate's `--fixed` head-to-head (T33); the GPU's
memory cap (T28); the two system actors (T14: `system` the fair
one, `system-all-seeing`, C ABI v36).

**For E25's later increments** (the epic's candidates; E06's leftovers, T9a; increment 1's
parts are its tasks above):

- **The levers E06 left** (its increment 7 checkpoint's candidates): `[network] order` (T6g)
  and `preview` (T6e), no gain on the MLP, off by default, worth a second look with a network
  that reads the battle's structure; shaping (T2a) also against the wandering T6e found: the
  tactics phase's placements and moves cost nothing at γ 1; the 60 M run at T7's mix
  (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours; without the faithful system
  actor now, E25 decision 2); the mana-price run `t5-4` (`configs/e06-mana.toml`, about 75
  minutes; T5's experiment, prepared, never run).
- **The search** (E06 T8, ADR-0025 point 12a; its terminal and T8c again were T1a to T1c): a
  world scores a cut at the step limit 0 where the trainer charges `-truncation_penalty`, so the
  tree's losing side stalls (T1c: up to 1.5 % of the true worlds' battles cut); a search that
  trains or plays scores it as the trainer does (`E25-log.md` T1c). AI-STUB-1
  (`docs/stubs.toml`: the hidden obstacles' number, and two of T9b's three gaps of a world: the
  other hero's morale and luck modifiers, a commanded war machine without a guess; the magic
  limits closed 2026-10-28, `E25-log.md`);
  the cast heads at the root unperturbed (design §14's Gumbel heads not built); T8c's optional
  Greedy rows on the user's machine (`uv run --group train python -m h3env.search --report
  --best runs/t7-1/best.pt --device cuda --opponent greedy --simulations 64 --json
  runs/t8c-greedy-64.json`). Evaluation: greedy play (the most likely heads) repeats itself
  against Random until the step limit (up to 17 % of the battles in E05 T8b's sandbox run); the
  sampled policy never. A search agent that plays its most visited action needs a rule for it (a
  tie-break or repetition rule); the 2 000-step limit is only a guard (E05 T8b). The VCMI oracle
  harness was never built (E04 refinement, 2026-10-01): revisit if E25's evaluation needs it.
- **Throughput** (T5's open parts; E05 T9c's table): the batch size and thread count (on the
  user's Ryzen 9 3900X the step scales to 9.9 × at 1 024 envs on 24 threads but only 3.8 × at 64
  envs, `E05-log.md` T9c; E06's runs kept the default 256 envs on every core); the observations written in place (the
  trainer copies each call's observations, 9 MB at 256 envs, into the rollout; the batch could
  write them per call into `H3BatchBuffers.obs`: E06 T5, no ABI change, design §10). Each worth
  a look when a profile of training shows it: the kill preview (AI-Q7 (b), E06 T5) validates
  each legal strike again (a path search each: 29 µs a step, as much as the step), one
  `h3-battle` function previewing every attack over one reach would cut it (the battle lane's);
  the flat observation costs about a third of a step (`observe` ≈ 1 µs, `observe + encode` ≈
  3.5 µs; the buffer is zeroed and mostly rewritten zeros); `state_hash` ≈ 4.3 µs at 6.3 KB,
  too slow for per-node hashing (E04b T11a); an encounter sample costs 50 µs (two heroes
  derived, each artifact through `apply_change`'s checks; a `Vec` per level-up's skill draw), 2 %
  of an episode (T5b2). The battle lane's `full` workload is lopsided (8 attacker victories in
  2 399 agent seeds; E04b T11a): the encounter workload (`batch-random-encounters-v1`) is the
  realistic one.
- **The behaviour analysis** (the battle lane, 2026-10-24, its turret preview): `inspect` may
  count a commanded turret's shots again (it leaves them out of the strikes).

**Encounters v2** (with the adventure's logged encounters, decision 7; E05 T9b):

- A7's "+0.5 a week" in weeks 9 to 16 is rounded down in `encounters-v1.toml` (odd weeks half a
  level low); untested: A4's cap and redraws in weeks 1 to 6, the forts of weeks 2 to 6, A7's
  war-machine chance and class split, A6's upgraded share, the guards' anti-magic share.
- A3 grows a wandering stack by a tenth of its count, VCMI 1.7.5's `CGCreature::newTurn` a tenth
  of its power (a thousand per creature: 5 creatures are 9 after seven weeks, the count's tenth
  leaves them 5); VCMI's growth makes late-week stacks pass A4's cap and be drawn again, so
  decide both together (E05 T9b; meant for E23, which closed 2026-10-24 without it: the
  sampler's, so here, T9a).

**For E13** (the adventure env's ABI): reading both of the adventure env's mask heads doubles
its step; the current state's queries belong in the env (the adventure lane, E08 T9b).

**Any time** (small, no epic):

- **Encodings:** `h3_sim::action::encode` answers without a viewer (the same root as F-sec-2's
  leak, which the sim's `step` closes); it leaks nothing today (E04b T11b, the battle lane).
- **The C ABI** (E05 T9b): `h3env.tools.Env` keeps its handle after `H3_ERR_PANIC` (tests only;
  `h3_batch_create`'s unchecked N closed by E06 T2c).
- **The engine's identity** (E06 T9b, r3): a run's record takes `commit` from the Python tree,
  while the library names only its ABI version, so a stale `target/release` build or an
  `$H3_LIBRARY` at the same ABI is recorded under the wrong code (a build identity read back
  from the library would close it); `test_the_layouts_match_h3_h` compares sizes, not offsets.

- 2026-12-14 (`map-client-sub1`, E24 M6 T5d2b2, `map-client/e24-m6-t5d2b2`, `cross-lane`, MCL-Q218
  (a) and MCL-Q219 (a) answered by the user; **for your Town Portal walk, E31 T6c2b; for your
  review**): the engine's Town Portal now as the original in two points. A caster's own town (or
  an ally's it stands in) is a legal destination: below Advanced a hero in a town of its team lands
  on the same entrance (300 points and the mana spent, a pointless cast; `legal_commands` lists
  it), from Advanced `legal_cast_targets` lists that town. And the traveller learns the guild's
  spells at its next visit (a `Revisit`, the town's opening, a build), not at the landing (the
  garrison hero alone learns there): your walk's cast (CPU-WLK-014) no longer teaches the
  traveller, nearer the original computer's (AI-STUB-43's text amended: the garrison hero alone).
  No bot report moved.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
