# E12 — the log of done tasks

The record of each E12 task, newest last (`docs/08-work-process.md`, "Keeping the start-of-session
reading small": grep the task's id, never read whole). The epic file keeps one line per task.

## Before the increments

### T1, the survey of every family, whole (2026-12-06, `adventure/e12-t1`)

**The cut** (the user at T1's start, asked whether to split it given its size: quests alone; the
three reading families; quests and information objects; or none): **whole, as decision 5**.

**Setup.** `master` 951a1d8 (F5's #1473 merged; CI's run on it green, the setup's duplicate
baseline stopped). Staged at the start from the user's repo folder: the four LODs, `Heroes3.exe`
(SHA-256 equal), `h3maped.exe`, the five DLLs, `maps.tar`, `extracted.tar`. VCMI 1.7.5 cloned. A
throwaway census project outside the repo (`h3-map` as a path dependency) shared by the families.

**How** (decision 5; AGENTS.md, "Token efficiency"): one general-purpose sub-agent per family, one
after another, each from a common brief (the rules of code reading and sources, the tools, the
section's shape, a report of at most 30 lines) plus a family brief of about ten points; each wrote
its own section and its `docs/exe/map.toml` and `structs.toml` entries, `check-exe-map` passing; the
runner committed each section, then wrote §6 and §7 from the sections' "For the cut".

| Family | Section | Size | Ids | Sub-agent tokens |
|---|---|---|---|---|
| (a) the quests | §1 | 24 KB | D-95, A-68, A-69, MOB-1-1, -2 | 357 k |
| (b) the information objects and the four spells | §2 | 18 KB | D-96, D-97, A-70, A-71, MOB-1-3 to -5 | 323 k |
| (c) the Sign, the Sanctuary, every class left | §3 | 13 KB | none | 232 k |
| (d) the inbox sorted | §4 | 12 KB | none (45 notes) | 203 k |
| (e) the performance notes | §5 | 7 KB | none | 252 k |

**Measurements** (family (e), on `master`'s code): `cargo xtask bench-check` of
`build-gates-xl-144`, `month-start-xl-144`, `reach-xl-144`, `reach-lifted-xl-144`,
`reach-sea-xl-144`, `random-play-duel-36`, `random-play-sea-36` (each within +1.01 % of its
baseline), per function with `callgrind_annotate`; CI's coverage job's logs of runs 47635795526
and 47443452385. Numbers: survey §5.

**Findings worth keeping beside the survey:** CT-60 is mis-described (an untyped class is kept as
a blocker, not dropped; §3); the scenery rule is the original's decoration flag 0x63A854; WoG's
class-63 objects would import as Pyramids today (§3, E35's); `h3_map`'s tests left CI's coverage
job with #1430 (§5); `cover_of_darkness_hide` 0x4C7BA0 is the Necropolis building's, the object's
visit is `visit_hide_area` 0x4A14B0 (§2).

**Ids:** disputes D-95 to D-97 (next 98), quirk candidates A-68 to A-71 (next 72), batch MOB-1's
rows 1 to 5 (next 6), ADV-Q70 (T2's questions, next 71). No code; no version moved.

### T2, the cut (2026-12-06, `adventure/e12-t2`)

**The cut of T2 itself:** none (docs only, one session; the runner's call, told to the user at the
start). **Setup.** `master` 9cfd33e (#1481, T1, merged); the originals staged at the start (the
four LODs, `Heroes3.exe` SHA-256 equal, `h3maped.exe`, the five DLLs, `maps.tar`, `extracted.tar`)
for the increment's later tasks; the PC left during the session. No code, no verify beyond the
docs checks.

**The questions** (ADV-Q70, `AskUserQuestion`, five rounds of four, the survey's §6.4 in its
order, each self-contained with the recommendation first): 16 as recommended; A-69 always fixed
(against `fix-optional`); three answers of the user's own: D-97 a `fix-optional` quirk if
MOB-1-4 confirms the reading; Visions' monster view a query naming the selected hero; the
Sanctuary's ally a batch row (MOB-1-6, the owner test meanwhile). Decisions 10 to 29; decision 30
the agent's calls.

**The epic:** the four increments' table; increment 1's scope and tasks T3 to T11 (the small
fixes and the ledger task first, needing no design; then the design note and drafts at ADV-Q71,
the `shared/` task, three build tasks, batch MOB-1 with its six rows, the audit); increments 2 to
4 sketched. Batch MOB-1 gains row 6 (next row 7).

**The inbox** (48 notes: the survey's 47 and the map-client sub-lane 1's E24 M6 T3a note of
2026-12-06, informational: game state hash v47, map import v33): every note left the queue,
verbatim to `QUEUE-ARCHIVE.md` ("Inbox notes placed by E12 T2"), each with its place (the survey's
§4 table and decision 30). Handed on: the town lane (E09 T74's question answered; the two coverage
modules), the ai lane (decision 27; `AI-STUB-24`, `-25` re-pointed), the map-client lane
(MCL-Q203's answer; decision 28's list of ids). The queue from 46.5 KB to about 9 KB.

## Increment 1

### T3, the small fixes (2026-12-06, `adventure/e12-t3`, `cross-lane`)

**Setup.** `master` 9890e4c (#1490, the town lane's E09 T77b; #1485 and #1486, T2, merged; CI's
run on it green, the setup's baseline only the light gates). The originals staged at the start
(the four LODs, `Heroes3.exe`, `h3maped.exe`, the DLLs, both `.snd`, the videos, `maps.tar`,
`extracted.tar`, the 40 MP3s, ERA's `CHANGELOG.md` for T4).

**The coverage regions** (`cargo xtask verify --scope adventure --only coverage`, 74 s): the 20
violations at the lines the trap named (none had moved); the lane's 13 regions each got a unit
test in its own crate, leaving the town lane's 7 (`town/capture.rs` 61, `town/hire.rs` 464):

| Region | What never ran in the lane's tests | The test |
|---|---|---|
| `h3-adventure` `state/flags.rs` 59 | a kind mark joining a type another player marked already | `a_kind_mark_is_its_teams_and_shows_in_its_observation_alone`: blue marks red's idol, told to blue alone |
| `h3-adventure` `state/rewards.rs` 652 | the Wagon's artifact received (its drawn resources not given beside it) | `a_find_gives_its_contents_once_and_turns_an_artifact_the_hero_cannot_receive` |
| `h3-game` `state/cast.rs` 161 | the casters' sort (two casters of one player) | `the_casts_are_listed_last_or_queried_by_their_targets`: two of red's heroes knowing Fly, in the list's order |
| `h3-heroes` `spells.rs` 325, 339 | `map_spells` with a granting artifact | `the_map_spells_are_the_castable_ones_with_their_masteries_and_costs`: a fourth hero with the tome and the crown |

**The client's points** (E27 M4 T6, `QUEUE-ARCHIVE.md`): (1) `Replay::play(rules, setup)` returns
the game after the last command with `verify`'s checks in its order (the checkpoints' count, each
checkpoint, the final hash, the final day); `verify` checks the header, the map, the count and the
players' choices, then plays (its order unchanged). The model's own tests are inline in
`replay.rs` (the adventure lane's; `tests.rs` beside it is the ai lane's), with their own small
game on the duel map. (2) `ReplayError::Incompatible`'s wording: `map.hash` and
`map.import_version` print "replay map mismatch: …", `players` "replay choices mismatch: players
(…)" (the client's save test reads "mismatch: players": CI's first run caught a sentence without it); the header's
fields keep "replay header mismatch". The server's `record` test expected the old text for the map
twice: updated with the user's consent (`cross-lane`), the server lane told. (3) `h3-files`' two
"format v4" doc comments now name no version (the module's docs hold the history). The client
lane told (its `save::load` may call `play`; point (4) waits for T5's checkpoint).

### T4a, the ledger rows (2026-12-06, `adventure/e12-t4`, stacked on T3)

**The cut** (the user, asked once T4's WOG-Q5 part showed five readings and a likely `shared/`
flag pull request): T4a now, the rows needing no reading; T4b next, the five SoD bugs ERA fixes,
with ERA's changelog facts copied into its `QUEUE.md` entry (the PC needed no more).

**Done:** `ADV-QUIRK-73` (T-33: the Kingdom Overview's Dismiss of a visitor's last stack, observed
by batch TWN-7's row TWN-7-9; `exploit-fix`, a hero without an army breaking the engine's invariant,
fixed by construction by ADV-ARM-004's `LastStack`); `ADV-QUIRK-74` (MCL-Q203, decision 26: the
original refuses a War Machine Factory's machine to a hero with 64 artifacts in its backpack;
harmless, not reproduced; a regression test in `factory.rs`); GAM-BAT-003 and ADV-VIS-008
`verified` with batch TWN-4's rows (TWN-4-3, -4; TWN-4-7) as observation sources; the rules list
their quirks. E18's counts line was already in `TRAPS.md` (T2). The inbox's E09 T77b note
(informational) went to `QUEUE-ARCHIVE.md` with T3's commit; MCL-Q204 stays for the user.

### T4b, ERA's five SoD adventure fixes (2026-12-06, `adventure/e12-t4b`)

**Start:** `master` 4f93858 (#1494, T3 and T4a, merged; CI green on it). The user's computer
connected at the start (the four LODs, both executables, the DLLs, both `.snd`, the videos,
`maps.tar`, `extracted.tar` and ERA's `CHANGELOG.md` staged; `Heroes3.exe` SHA-256 equal); the
user's own `master` was behind GitHub's. The setup's baseline died with a VM restart; CI's run on
`master` stands for it. The user asked twice (`AskUserQuestion`): the three classes, then T4c's
seam (decisions 31 to 34).

**The readings** (ERA's changelog for facts only, E35 decision 7; the engine checked for each):
(a) the cursor's days (0x40E98F to 0x40E9AF) divide by the hero's `+0x49`, the day maximum written
at the turn's start, by the objects' gains and the Hat's boarding or landing and otherwise only
when the hero screen closes (0x4E1A33): stale after an army, artifact or skill change in the day;
the search's new days use the maxima as they stand. A stale maximum never reaches a new day's
points (`hero_max_movement` at the turn's start, survey `E08-hero-movement.md` §1.4). The engine
copies both (`RouteStep::day` over `max_movement`; the search's `land` and `sea` anew). Its other
readers: the movement bar, the Admiral's Hat's conversion, the dig's full-day test (0x40ECE7).
(b) the same count with the Stables' points past the week's end (`new_day_week_events` clears the
mark). (c) `visit_object`'s case 104 sets the team's kind mark only after a human's dialog
(0x4AA5BC); a computer's visit calls `ai_university` alone; the engine marks every visit.
(d) both of SoD's camp draws are `random_creature_by_level(0, 6)`, read whole: an allowed-id set
and a uniform index, no fallback to creature 0; the engine draws uniformly too. (e) the base
pack's Uland: Wisdom 2, Ballistics 1, the executable's.

**Built:** `DayMaxima` in `search/route.rs`: with `ADV-QUIRK-71` on the kept maximum every day
(the original's count, unchanged); off, `day_maximum_of` to the week's end (the calendar's days
after today's `Weekday`) and `day_maximum` without the week marks after it.
`AdventureState::route` takes the `Weekday` (`h3_game::legal_route` passes the game's); a test
setter for the kept maximum. Tests: the count both ways and on the week's last day; `DayMaxima`'s
week's end; the University's kind mark at its visit. No hash, version or replay moves (a query;
the faithful count unchanged).

**Docs:** `ADV-QUIRK-71` amended (the count's two slips, ERA's and HotA's fixes, what stays
outside the flag); `ADV-QUIRK-75` (c); `ADV-QUIRK-76` (e) recorded with its planned flag;
ADV-MOV-012's summary and a source; `random_creature_by_level`'s callers and draw in
`docs/exe/map.toml`. The wog lane's inbox: WOG-Q5 (2)'s answers; the town lane's: the dig reads
the kept maximum. T4c queued (decision 34).

### T4c, Uland's content flag (2026-12-07, `shared/e12-t4c`, `cross-lane`)

**Start:** `master` 4f93858 (CI green on it; the setup's baseline the light gates, exit 0);
stacked on T4b's `adventure/e12-t4b` for `ADV-QUIRK-76`'s row, rebased onto `master` once
#1497 merged (6618762; its tree equal to T4b's head, the local verify stands). The user's computer connected at the start: the four LODs, both
executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar`,
`extracted.tar` and the 40 non-campaign MP3s staged (`Heroes3.exe` SHA-256 equal). The user's
consent: decision 34. No seam (a split would re-hash twice).

**Built:** (1) the core's registry: `quirk.content.uland_advanced_wisdom`, `QuirkFlag(84)`
(`ULAND_ADVANCED_WISDOM`; 85 positions), on in `faithful`, off in `strict-fixed`, every
expansion. (2) `HeroPatch::skills` (`h3-content`), parsed from `[[hero_override]]`'s `skills`
(`h3-pack`, pack format v55, `packs/README.md`), resolved in every profile and applied with the
specialty where the gate lets it (`HeroContent::add_overrides`), recorded as the field `skills`
(`overlap.rs`), validated with the hero; ADR-0007's point 4 names it. (3) The harvester's gap-fill
kind `data_quirks.hero_skills` (`HeroSkillsFix`: flag, quirk, hero, the whole fixed list by skill
name, sources; an unknown hero or skill refused), its entry (Uland: Wisdom 1, Ballistics 1;
source `wiki-uland-wisdom`), the profiles' text; `packs/base/core.toml` re-harvested (the gated
override after Uland, the two profiles). (4) The re-hash (no encoding change, the core hash
version stays v55): base `faithful` `0xd9bdf146153776a6` → `0x6c66e4e8aa86d276`, `strict-fixed`
`0x7f7d965069b0299b` → `0x0975aad5f0879eda`, the synthetic pack's `0x11dd7ffa181ca408`
unchanged (its profiles name no new flag; the ten battle replays untouched). The 169 adventure
replays' `ruleset_hash` patched; `spells-s188-strict-d28` re-recorded from its own commands (its
strict game meets Uland: checkpoints 7 to 19 and the final hash moved, all 488 commands kept, the
replay's listed features with them); `h3 adventure verify` passes all 169. Both bots' records:
only `engine.core`. `h3-server`'s record pin. (5) Tests: `h3-content`'s
`a_gated_skills_override_applies_only_where_the_profile_fixes_the_quirk` and
`skills_overrides_are_checked_in_every_profile`, the registry's tests (85); `h3-pack`'s
`the_hero_override_skills_parse` and `ulands_wisdom_is_fixed_in_strict_fixed` (covers
ADV-QUIRK-76); `h3-harvest`'s `harvests_data_quirk_fixes` and `data_quirk_fixes_are_checked`.

**Corrected on the way:** T4b's ledger row said every other hero with two starting skills has
both at Basic; the packs say otherwise (Deemer: Basic Wisdom, Advanced Scouting; Adrienne: Expert
Fire Magic). The row, the flag's comment and the gap-fill's source now rest the fix on ERA's and
HotA's reading of Uland alone.

**Docs:** `ADV-QUIRK-76`'s flag, test and decided lines current; ADR-0007's point 4 and its
revision line; `packs/README.md`. The battle, town, ai and server lanes told (their inboxes).
Versions: pack format v55, the quirk registry 85 positions; no lane version.

**CI:** the pull request's first run failed only at `deny` (gates) and the clients' `check.sh`:
RUSTSEC-2026-0649 and -0650, published that day against `serde_json` 1.0.151, every branch's.
Both lockfiles took `serde_json` 1.0.157 (`cargo update -p serde_json`, nothing else moved);
`cargo deny check advisories` ok in both, the bots' records and `h3-protocol`'s and
`h3-server`'s tests unchanged.

### T5, increment 1's design note and drafts (2026-12-07, `adventure/e12-t5`, docs only)

Baseline: `master` 72af389 (#1498, T4c, merged; CI green; the setup's baseline the light gates).
The user's computer connected at the start: both executables, the two text LODs and the two
sprite LODs, `maps.tar`, `extracted.tar` staged. One task, at the user's checkpoint ADV-Q71.

**Read again for the note** (`scripts/exe.py`): `object_classes_decoration` 0x63A854 (95 classes,
the runs 114 to 161 and 165 to 211); the lists 0x63AA58 and 0x63AB00 (80, 91 entered, not from
above; 15, 27, 37, 83 entered too, 215 not entered and from above); `pathfinder_expand`'s two
sites (0x4B263F: class 80 with the entrance bit in mode 3; 0x4B2842 with 0x4B28D2 to 0x4B28E8: the
hero record's +0x10, +0xC = 80, +0x22 against the searching hero's +0x22); for the checkpoint's
fourth answer `adventure_mouse_move` 0x40E360 at 0x40E924 to 0x40E989 (the mouse's node is the
stop slot: none over another owner's hero on a Sanctuary, the plain arrow). AB's and SoD's
`Objects.txt` give templates for 38 of the 95 decoration classes, the shipped maps' 38.

**Written:** `docs/epics/E12-design.md` §1 to §17 (Parts A to D); the drafts
`adr-drafts/0015-`, `0016-`, `0029-e12-increment-1.md`; ADV-Q71 (four questions). **Found on the
way:** decision 23 is moot (E09 T77b merged first: 57 typed, 36 the setup's Grail), so no E09 stub
and the listed blockers are E12's five; the Sanctuary needs a kind of its own (the passage reads
it), the Sign the Bottle's kind; the epic's T7/T8 seam would have put Sanctuaries on the map
without their passage, hence the re-cut.

**The checkpoint** (ADV-Q71, one round; decisions 36 to 40): the note, the drafts and the re-cut as
written; `SystemCommand::TakeOver` as T9b; the scenery data by hand and checked; the refusal with no
error of its own (the user's criterion, the original's arrow). The queue holds T6 to T11; the
client and map-client lanes told; MCL-Q204's note archived (answered, the sub-lane's T3b3).

### T6, the drafts applied (2026-12-07, `shared/e12-t6`, `cross-lane`, docs only)

Baseline: `master` 22e7163 (#1501; #1500, T5, merged; CI's last finished run on code green at
8ff3010). The user's computer connected at the start: the four LODs, both executables, the DLLs,
both `.snd`, the videos, `maps.tar`, `extracted.tar` and the 40 MP3s staged for T7.

**Applied as accepted** (decision 36): ADR-0015 point 4's sub-point "The import's class rule, from
E12's increment 1" (after E09's import); ADR-0016 point 4's opening paragraph (the `scenery` list,
an unknown class refused), its "Visits" line (a hero on a Sanctuary met by no other owner's hero)
and the entry "E12's increment 1" (the Sign, the kind `Sanctuary`) after E09's diggable test;
ADR-0029's consequence on E12's objects; a history line each and the index's status and
Read-when cells. **The glossary:** Sign, Sanctuary, scenery. **`docs/06-security.md`:** the
section "The class rule, the Sign and the Sanctuary (E12 increment 1)" (design note §14). The
drafts deleted (the lane's paths, hence `cross-lane` as E10 T2); the design note names them as
applied. The epic's exit criterion 1 line was already T5's. The rmg lane told (ADR-0029 is its
decision; nothing to do before T9's census). **Verify:** docs only: `check-docs`.

### T7, the Sign and the landing's points (2026-12-07, `adventure/e12-t7`, `cross-lane`)

Stacked on T6 (`shared/e12-t6`, #1502), rebased onto `master` once it merged. **The Sign** (ADV-OBJ-009, design note §1): `base:sign`
(`message = { leaves = false }`, entered, not from above) appended last to `packs/base/adventure.toml`
(after the Obelisk, the others keep their handles); class 91 at subclass 0 in `import/codes.rs`
(a subclass past 0 `ImportError::Subclass`); map import v35. No engine code: the kind `Message`
(E08 T72) already reads at every visit and stays when `leaves` is false, and an entered message is
revisitable. Tests: `h3-adventure`'s `state/tests/signs.rs` (the test pack's `t:sign` now entered
and not from above, as the base pack's: read by the owner alone, no path past it, a revisit at no
points, refused from the three tiles above, from a boat on water, a computer's hero),
`h3-pack-adventure`'s base type (the last, the Bottle the other message), `h3-map`'s
`tests/signs.rs` (the writer's Sign reads back with its text in SoD and RoE, imports typed holding
nothing, a subclass 1 refused; a game: read from beside and below, refused from above, a
revisit), the typed-classes case. **The census** (`original_data`, checked): 132, 120, 76 Signs by
version on 21, 26, 19 maps, 58 underground, 4 without a text, one on water (Pandora's Box, (134,
104, 0)): the survey's §3.3 exactly; all 160 maps import and validate.

**Decision 29 (a)** (design note §11): `Search::landed` derives the land's day points once a
boat's search. First cut a `OnceCell` field of `Search`: `reach-sea-xl-144` −6.85 % against
`master`, but `reach-xl-144` +2.19 % (+3.22 % against its baseline; `Reach::search` alone +10 M
Ir, everything else equal: the walking loop's code moved). Settled: the cell a local of
`search_sail`, passed to `expand_sail` with the search; `Search` unchanged. Against `master` in
the same sandbox: `reach-sea-xl-144` 4 953 666 411 (−7.28 %, re-set down), `random-play-sea-36`
2 943 825 611 (−1.04 %), `reach-xl-144` 449 343 597 (+0.002 %). The trap in `TRAPS.md`.

**Replays and reports** (`homm3-rerecord-replays`): the 169 adventure replays (166 fixtures, the
three shipped maps') re-recorded from their own commands: only `adventure_ruleset_hash`,
`import_version` and, where AB's and SoD's type ids moved after the new base type, the checkpoints
and 50 final hashes changed. The bot reports' `engine.adventure` lines (`820ff3bf96c03749`,
`cross-lane` with the user's consent; the ai lane told). `h3-server`'s record test reads the import
version symbolically and `army-dialog-s1`'s hashes did not move: untouched. The map-client lane
told (`MessageRead` for 91, the text by type and anchor). A replay visiting a Sign and a Sanctuary
comes with T8 (one walk for both, design note §13).


### T8a, the Sanctuary's kind, visit and passage (2026-12-07, `adventure/e12-t8a`, `cross-lane`)

T8 cut in three by the user at its start (E12 decision 41): class 80 typed last (T8c), after the
computer's search (T8b), so that no map holds a Sanctuary before its whole rule is in (design
note §15's hazard). **The kind** (ADV-OBJ-010, §2): `ObjectKind::Sanctuary` (tag 54, no
parameter; adventure part v30), its type required entered and not from above (one refusal
reason), `Effect::Sanctuary`, whose visit shares the message's arm (`MessageRead` to the visitor's
owner, nothing taken); `base:sanctuary` (`sanctuary = {}`) last in `packs/base/adventure.toml`;
the pack adapter's key; `StaticMap::any_sanctuary`, set in `list_economy`. **The passage**
(ADV-OBJ-011, §3, §4): `state/sanctuaries.rs`, `AdventureState::sanctuary_at` (the tile's object,
as `visit_at` reads it, of the kind) and `refuge` (out of line, the map's flag first, then the
owner test); `check_step` refuses after the test from above and before the siege's (`Blocked`,
`StandError::Blocked`; decision 39); `passage`'s land branch makes the hero no meeting for a
refuge (a flight's pass, a water walk's `NoStop`). The computer's class match (`h3_game`'s
`computer/objects.rs`, `cross-lane`) names the kind `Class::Other` (its value 0, §5); the
search, the step-off and class 80 in `LISTED` are T8b's.

**The walking reach, measured** (`homm3-bench-regression`, `master` 9b8d539 in `target/wt-master`,
the same sandbox). The note's three-valued `occupied` was not tried: first cut a `#[cold]` pass
before the loop closing the tiles (their points set to the most there are, so that no step
improves them) and reopening them after: `reach-xl-144` 453 547 364 Ir against `master`'s
449 304 266 (+0.94 %; +1.96 % against its baseline), `Reach::search` alone +4.18 M, everything
else equal. Reopening in the callers (no `Vec` past the loop) and lending the search `&` with the
points taken out: the same +4.18 M; the build without the pass: `master`'s to the instruction.
Settled: `Reach::search` unchanged; the walk meets the tile as any other hero's (a visit: a
destination, never queued, so never a passage) and the callers `AdventureState::reach` and
`reach_with` clear it after the search (`Reach::without_refuges`, gated by the flag, its loop
`#[cold]`; `via` reset too). As built: `reach-xl-144` 449 348 132 (+0.01 % against `master`,
`Reach::search` 259 670 181 both), `reach-lifted-xl-144` 1 144 577 744 (−0.14 %; `passage`
−0.4 %), `random-play-duel-36` 1 387 846 911 (−0.10 %). The trap in `TRAPS.md`.

**Tests:** `state/tests/sanctuaries.rs` (the visit from beside and below, refused from the three
tiles above, its blocked tile, a revisit, leaving any way but up; a walker refused from beside
and below and through, `FromAbove` first from above, an ally refused (the owner test), an own
hero met, a hero off it fought; a flight passing over and refused at its end, a water walk
refused, an own hero met from a stop; the reach: no destination for a walker or a flyer, a
flyer's path over it, an own hero and an empty Sanctuary destinations, the query repeatable,
`refuge` by owner), `ruleset/tests/sanctuaries.rs` (the kind, its effect, the three refused
settings, the hash), `h3-pack-adventure`'s base type (last; the Obelisk's and the Sign's places
moved one), the type count; the reach's property places a Sanctuary under each of some heroes on
plain land (the mover's, red's others', blue's; 2 000 cases).

**Replays and reports:** the 169 adventure replays re-recorded from their own commands (a scratch
script, as T7's): `adventure_ruleset_hash` in all, and where AB's and SoD's type ids moved after
the new base type the checkpoints of 41 and 48 final hashes; all verify. The bot reports'
`engine.adventure` lines (`80a23a50b07e86d8`, `cross-lane`); nothing else moved. The ai lane told
(its inbox: its crate's match arm, the reports); the map-client lane is told at T8c, when a
Sanctuary can stand on a map.

### T8b, the Sanctuary in the computer's search (2026-12-08, `adventure/e12-t8b`, `cross-lane`)

The search's two sites (design note §5; `AI-STUB-23`'s Sanctuary half, `cross-lane` in the ai
lane's `h3_game::computer` and catalog, decision 7). **0x4B2842, every mode:** the occupants are
listed once a search; another hero is `Occupant::Refuge` when `AdventureState::refuge` holds (on a
Sanctuary's entrance, of another owner than the searching hero's; asked only on a map with a
Sanctuary), its spot class 34 with `refuge` (`Class::Hero { owner, refuge }`, the agent's call for
the note's `Class::Refuge`: every reader of class 34, the water branch, the weigh, the teleporters'
exits and `pass_through`, keeps reading it as 34); `expand` makes it a flight only, without a
place, after the water and landing branches and before the weigh (the original's order: the
weigh from mode 4 still runs). **0x4B263F, mode 3:** `entrance_of` maps `Effect::Sanctuary` to
`Class::Sanctuary` (80; `pass_through`'s default, an entered class), and the threat loop alone
(`THREAT`) makes an empty entrance a flight only, without a place. **The step-off:** a computer's
hero on a Sanctuary (`objects::beneath`, the kind) does not step off it. **Class 80:** `number_of`
gives the kind 80 (listed, so the claims apply to it without AI-QUIRK-1).

**Found, asked (ADV-Q72, decision 42):** read through to `pass_through`, the refuge's stop (class
34, no place) gets no flying copy (0x4B2D3D needs bit 10), so it is a leaf in the human's mouse
search (mode 0) and the computer's modes 1 and 2, gone past from mode 3 for an enemy's, never for
an ally's: the original's human has no flight over such a hero (D-46's mechanics; the survey's
§3.2 said so), where T8a's rule (design note §3) lets a flight pass for every player. The user
chose a batch row first: MOB-1 row 7, T8a's rule kept until it plays (D-98, survey §6.2). The
route (F4) follows the search as read: no route over it.

**Measured** (`homm3-bench-regression`; `master` c35daee in `target/wt-master`, the same sandbox):
`computer-turns-towns-36` 25 852 387 387 Ir against `master`'s 25 800 596 407 (+0.20 %; +1.94 %
against its baseline, `master` itself +1.73 %), the same games (`insert`, `is_explored` to the
instruction): the read-ahead's tile closure +32.7 M (+1.7 %, its code: the class match), `malloc`
+22.6 M (the heap's paths, no allocation of the search changed: `Spot`, `Entrance`, `Class`,
`Occupant` sizes as `master`'s, `-Zprint-type-sizes`), the computer's loop −22.2 M. Neither the
occupant as a variant nor `Class::Sanctuary` placed last moved a count. Not re-baselined. After
`master` 3996992 (#1517 to #1520, their games) merged in: 25 426 019 671 Ir (+0.25 % against the
baseline).

**Tests:** `search/tests.rs` (another owner's hero on a Sanctuary in each mode: a walker neither
stops nor passes, a flyer's stop without a place a leaf below mode 3 and gone past from it, no
route onto it nor over it; an ally's a leaf in mode 3; an own hero a place and a stop in each
mode; an empty Sanctuary in mode 3 only flown over, a stop elsewhere, mode 0's a leaf), `h3-game`'s
`plan/tests.rs` (the step-off on a Sanctuary none; class 80) with a `t:sanctuary` in the object
value fixture. No map holds a Sanctuary until T8c: no replay, report or game moved.

### T8c, class 80 typed (2026-12-08, `adventure/e12-t8c`, `cross-lane`)

The last of T8 (decision 41): with the visit, the passage (T8a) and the computer's search (T8b)
in, the import types class 80 at subclass 0 as `base:sanctuary` (`import/codes.rs`; a subclass
past 0 `ImportError::Subclass`), **map import v36**; until now a Sanctuary was a blocker. The
writer places one as a `Plain` object (80 in `PLAIN_OBJECTS`, `SANCTUARY_OBJECT`, a subclass past
0 refused). **The census** (`original_data`, checked): 39, 50, 38 Sanctuaries by version on 20,
28, 23 maps (1 to 4 on a map: 41, 10, 14, 6), 18 underground, each typed and entered at its
anchor alone, no placed hero on one: the survey's §3.3 exactly; all 160 maps import and validate.

**The map and the replays** (design note §13): `fixtures/maps/e12-sanctuaries-36.h3m`
(`sanctuaries_map.rs`, written by `h3_map::writer`): Red's Orrin beside a Sign and a Sanctuary,
Red's Tyris with Angel Wings west of a second one, Blue's Adela east of it. `sanctuaries-visit-s1`
(Orrin reads the Sign, the Sanctuary, a revisit) and `sanctuaries-flight-s1` (Adela onto the
second; day 2 Tyris flies over its blocked tile and her to the tile beyond). The refusals a script
cannot hold are the map's test: a walker's step onto her `Blocked` (state untouched), a flight
ending on her `NoStop`. The flight over her is T8a's rule until batch MOB-1's row 7 (decision 42):
if the row shows no human flight over her, the second replay's flight is rewritten (the user,
asked at the start: the flight as queued). The server lane's exact golden counts (`h3-protocol`'s
`game_fold`, `game_session`, `h3-server`'s `record`: 166 → 168), `cross-lane` with the user's
consent.

**Replays and reports:** every golden (168 fixtures, the three shipped maps') patched to
`import_version = 36`; all verify unchanged (the fixture maps hold no Sanctuary; the shipped maps'
replays end at Red's seven days without meeting one). The bot reports regenerated: no line moved
(their games hold none). The ai lane's sweep over the shipped maps (`h3-sim`'s `original_data`,
the computer now meeting the 127 Sanctuaries) run once in release: 800 games of 160 maps, 28 350
turns, 1 187 727 commands, no refusal and no stall.

**Checks:** the scoped verify with original data green but `check-lane` (`--cross-lane` ok),
`coverage` (the four regions of `h3-game`'s `setup.rs` 953, `master`'s, E24 M6 T3b3) and
`bench-check` (`day-start-builds-36` +3.5 %, `legal-heroes-36` −26 %: `master`'s own since the
merges of #1523, #1524, #1526, re-baselined by the map-client sub-lane's #1527); fmt and clippy
fixed after it; `h3-protocol`'s and `h3-server`'s golden tests, the workspace's check.


### T9, the import's class rule (2026-12-08, `adventure/e12-t9`, `cross-lane`)

ADV-OBJ-012 (design note §7 to §10), **map import v37**: a class `codes::object_type` does not
type is a blocker only when the adventure part names it scenery or it is one of E12's five listed
classes (`h3_map::import::LISTED_BLOCKERS`: 15, 27, 37, 83, 215; `ADV-STUB-24`, new); any other is
refused, `ImportError::Class(index)` (`import::untyped`, after the typed test, so the hole stays
typed). **The data** (adventure part v31): a top-level `scenery` of class ranges, inclusive, in
each pack's `adventure.toml`; base's `[[114, 161], [165, 211]]`; the part keeps the union as
merged ranges (one form per set), a range running backwards or a class named twice in the
enabled packs `AdventureCompileError::Scenery`; hashed last; `AdventureRuleset::scenery(class)`
and `scenery_ranges()`. *Agent's call:* a range in the file is parsed strictly (`ClassRange`, from
a `Vec<u32>` of two): a `[u32; 2]` field takes a longer TOML array's first two silently
(`TRAPS.md`). **The checks:** `h3-pack-adventure`'s `original_data` (check 9): base's 95 classes
are `object_classes_decoration` 0x63A854's, each once there. `h3-map`'s `original_data`: every
object by outcome, checked against the survey's census (§0, §3.3, moved by the classes typed
since): typed 99 128 objects of 122 classes, scenery 278 559 of 37, listed 763 of 5 (105, 173,
106, 265, 114), heroes 284 of 2, boats 118, the Grail 21, nothing else; all 160 maps import. The
rmg lane's `census` (`--per 20` in each format, both profiles): every generated map imports, no
`ImportError::Class`.

**Replays and reports:** every golden (168 fixtures, the three shipped maps') patched to
`import_version = 37` and the part hash `0x57634c3cebf459f2`; all 171 verify unchanged. The bot
reports regenerated: the `engine.adventure` lines alone (`cross-lane`, the user's consent). The
server's record test reads the import version from its constant (no change there). No sweep: no
shipped or generated map imports otherwise. CT-60's line in E18's survey marked done (a shared
path: its own pull request, `shared/e12-t9-ct60`, #1535). **Checks:** the scoped verify with
original data green but `check-lane` (`--cross-lane` ok) and `coverage` (`h3-game`'s `setup.rs`
953, `master`'s); `bench-check` green; `h3-protocol`'s and `h3-server`'s golden tests, the
workspace's check.

### T9b, the host's take-over (2026-12-08, `adventure/e12-t9b`, `cross-lane`)

GAM-END-009 (design note §12 (a), decision 37), the hand-over's reverse:
`SystemCommand::TakeOver { player }` (`system.rs`; `GameState::take_over`, `state/end.rs`) sets a
computer's `human` flag and tells `PlayerTakenOver { player }` to every player (public, as the
hand-over's); refused after the end, under another player's level-up, for a defeated player, a
stranger and, new, a human (`GameCommandError::Human`, *agent's call*: the name mirrors
`NotHuman`). `human_at_build` stays as built. **Why the end's check does not move:** once the
game's first check has run, every latch is consumed by the check before and the conquest's
(`human || !human_at_build`) and the missing human's tests give the same verdict with one more
human; `h3-map`'s end property now mixes take-overs into random play and asserts
`PlayerTakenOver` as the command's only event after the first accepted command. CI's first run
found the exception (its seed kept in `proptest-regressions/tests/end.txt`): a take-over as the
game's first command runs the game's first check (`LastTownLost` for the plan's townless players,
a one-team game's conquest), as any first command does; 600 local cases green after. **The next
day's reads follow the flag:** `income.rs`' test (an Easy computer's 375 gold, 500 once taken
over). **Replay format v38** (`system for <player> take-over`; the 171 goldens' `format` line
patched, all verify unchanged) and the new golden `towns-takeover-s1` (e09-towns-36 on Easy, blue
a computer taken over in its own turn: 4 500 gold a day from day 2, an Easy computer's 3 375
without; checked by a throwaway test, deleted). **Protocol v124** (`cross-lane`, the server
lane's crate): `wire::game::SystemCommand::TakeOver`, `GameReject::Human`,
`GameEvent::PlayerTakenOver` (folded into `Player::human`, both branches tested), mapped both
ways; no session issues it yet (the server and client lanes' to wire into a load, their inboxes
told). The golden count 168 → 169 in `h3-protocol`'s `game_fold` and `game_session` and
`h3-server`'s `record` (`cross-lane`). ADR-0017 and `docs/06-security.md` as built at T11.

### T10, batch MOB-1 (2026-12-08, `adventure/e12-t10`, `cross-lane`)

The whole task in one session (the user, asked for a seam: "entire task, use subagents for
parts"; the `cross-lane` change in `h3-experiment` with it). **Run in the sandbox, not on the PC:**
the harness's files staged at the start (the four LODs, the executables, the DLLs, both `.snd`,
`H3ab_ahd.vid`, `battle-videos.vid`), `clients/capture/setup.sh` and the harness's own check green
(23 steps). Four sub-agents, one after another: rows 6 and 7, `h3-experiment`'s growth, the
rule change, rows 1 to 3, rows 4 and 5.

**The compiler** (`h3-experiment`, the battle lane's crate): `[[map.seer]]` (class 83, the
pictures `AVXseer0`, `AVXseey0`, `AVXseeb0`; an artifacts or a creatures mission, reward nothing,
written through the writer's `Extras`; an RoE map refused); classes 27 and 37 among
`h3_map::writer::PLAIN_OBJECTS` (no body), so `[[map.object]]` takes `AVXeyem0` and `AVXhutm0`.

**The batch** (`experiments/results/E12-batch-MOB-1a.md` to `-1e.md`; hot seat, Complete 4.0
under Wine without HD): every row the reading's. Row 6 (part a, `88ec4a5a`): Red's hero below
Blue's ally on a Sanctuary's entrance gets the plain arrow, no mark, no meeting (the owner test
stays); the owner's own hero and an ally on grass meet. Row 7 (part b, `6a7078f2`): an Angel
Wings flyer gets no path over an enemy on the entrance to the tile beyond, nor onto it; a walker
none; the same pocket with a tree in the hero's place is flown (141 a diagonal step). Rows 1 to
3 (part c, `a1dac5ad`, SoD): the picked-up Admiral's Hat (worn, the neck locked) meets a Seer
asking for the Sea Captain's Hat with the progress text, nothing taken (D-95; a loose hat
completes); a Seer asking for the whole army takes it (A-68): the armyless hero moves, has 2000
land points the next day, and is defeated at once by a Peasant (GENRLTXT 309, no battle); the Eye
of the Magi is entered (D-96, ADVEVENT 48). Rows 4 and 5 (parts d `3739e764`, e `1dcff47c`):
Advanced Disguise shows the ally three Angels with counts 0 (D-97), its owner too (**A-72**, new:
the survey's ADV-FOG-006 keeps the owner's view true, the original does not); an enemy sees size
words, the true army the next day. Visions on Easy with Basic Diplomacy: 20 Pikemen "flee" by the
popup, "join for gold" at the visit; 20 Goblins "for 800 gold" by the popup, "join" at the visit
(A-70: Diplomacy counted, Easy's +1 not). **The harness**: a Seer's texts by their `SEERHUT.TXT`
column (`seer_record`), a quick view's army (`popup:army`); the check's growth (§4 #36) not
needed. A meeting costs its step's price (141 diagonal), as GAM-MET-001 has it.

**Decision 43** (row 7; the user: refused for everyone, not the reading's computer): `passage`'s
new out-of-line `hero_entry` refuses another owner's hero on a Sanctuary's entrance as `Blocked`
for every movement and node; the reach follows `passage` unchanged; the computer's
`pass_through` makes such a hero a leaf in every mode (the reading's modes 3 to 5 went past an
enemy's: a recorded deviation, `CPU-PTH-003`, `-005` amended, `cross-lane`). ADV-OBJ-011
rewritten and `verified` (the batch's observation source). Tests: the state's (flyer, water
walker, ally refused, a flight around), the reach property (no path enters an explored refuge),
the search's every mode (`another_owner_s_hero_on_a_sanctuary_is_gone_past_in_no_mode`), the
map's (Tyris refused over and onto Adela, then around). The golden `sanctuaries-flight-s1`: Tyris
flies around Adela to the same tile (hash lines only); the other 171 verify unchanged; the bot
reports unchanged. **Bench** against the branch's base (`master` had moved): `reach-xl-144` 0.00 %,
`reach-lifted-xl-144` +0.12 %, `reach-sea-xl-144` −0.15 %, `reach-towns-36` 0.00 %,
`computer-turns-towns-36` +0.09 % (malloc; `Search::run` flat; a `continue` in `expand` cost
+0.77 % and was dropped). **Left as is:** in `faithful` a flight over an unexplored tile reads no
hero there (ADV-QUIRK-15's reading, as for any hidden hero), so it may cross a hidden refuge; a
Dimension Door's leg over the rock beside one still lands beyond (the engine's lands on free tiles
only).

### T11, the audit of increment 1 (2026-12-08, `adventure/e12-t11`, `shared/e12-t11`, docs only)

Whole (decision 44, the user at the start). Baseline: `master` f0ceba1 (#1555 merged; CI green).
The original data staged from the PC at the start (the four LODs, the executables, the DLLs, both
`.snd`, the videos, `maps.tar` `fb1dd29c…`, `extracted.tar`, the 40 MP3s); `h3-map`'s and
`h3-pack-adventure`'s `original_data` run on `master` as the audit's evidence. **The seven
criteria of the design note's §16, each holds:**

1. The Signs and Sanctuaries: `original_data` today: 328 Signs (132, 120, 76 by version on 21,
   26, 19 maps; 58 underground, 4 without a text, one on water), each `base:sign`; 127
   Sanctuaries (39, 50, 38 on 20, 28, 23 maps; 18 underground), each `base:sanctuary`, entered at
   its anchor, no placed hero on one. ADV-OBJ-009, -010 `implemented` with their tests and the
   goldens `sanctuaries-visit-s1`, `-flight-s1`.
2. The passage: ADV-OBJ-011 `verified` (MOB-1 rows 6 and 7); as amended by decision 43 (no
   flight over it, the computer's search a leaf in every mode); the reach's property, the
   search's every mode, the step-off, the map's walker and flyer tests; `AI-STUB-23` holds the
   Quest Guard alone.
3. The class rule: `original_data` today: typed 99 128 objects of 122 classes, scenery 278 559 of
   37, listed 763 of 5 (15: 105, 27: 173, 37: 106, 83: 265, 215: 114, under `ADV-STUB-24`),
   heroes 284, boats 118, the Grail 21, any other 0; the 160 maps imported and valid;
   `h3-pack-adventure`: the scenery classes (114 to 161, 165 to 211) the executable's
   decorations. The generated maps: the rmg census at T9 (the rule unchanged since).
4. `reach-sea-xl-144` re-set down at T7 (−7.28 %, 4 953 666 411); every workload inside its
   gate on `master` (T10's bench flat).
5. Batch MOB-1 run whole at T10, every row the reading's; rows 6 and 7 placed in increment 1
   (the owner test kept; decision 43), rows 1 and 2 in increment 2's design note (D-95 the part
   loose; A-68 the original's side of decision 12's fix), rows 3 to 5 and A-72 in increment 3's.
6. `SystemCommand::TakeOver` (GAM-END-009, T9b; replay format v38, protocol v124).
7. The gates: the rule ids with sources and tests (ADV-OBJ-009 to -012, GAM-END-009), the 172
   goldens (169 and `original/`'s 3) and the bot reports as T10 left them, CI's full verify green on #1555 (coverage
   included); ADR-0016 point 4 (decision 43, row 6), ADR-0017 points 2 and 9 (the take-over,
   the versions), `docs/06-security.md` (the passage with flights, a Sign's text with
   `MessageRead` since the map-client lane's protocol v126, the take-over), the glossary
   (Sanctuary, Take-over) and the README's row (1/4) as built in `shared/e12-t11`; ADR-0015 and
   -0029 were already as built (T6).

No gap, no engine change. **The epic's criteria at increment 1's close:** 1 waits for
increments 2 and 3 (the five listed classes); 4 has `AI-STUB-23`'s Sanctuary half; 5 the inbox
notes of T1's time all placed at T2 and increment 1's built (T3, T4a to T4c, T9b); the ai lane's
note of 2026-12-07 (the computer's kind and movement bonus) and `h3-map`'s latent seed came
after T1 and stay in the inbox. Increment 1 moved to `E12-archive.md` (decisions 31 to 44, T3 to
T11); increment 2's T12 (its design note, ADV-Q73) queued with the map-client lane's quest-texts
note folded into its inputs.

## Increment 2

### T12, increment 2's design note and drafts (2026-12-09, `adventure/e12-t12`, docs only)

Whole (decision 45: the user, against two halves). Baseline: `master` 1995a52 (#1557, #1558
merged). Read in slices: the survey §1.2 to §1.6, §4 #23, §6.2; E31's survey §3.5 (the Seer's
value, the quests' price, the loader's table) and its quirk candidates (a), (d), (g); the engine
today (`h3_map`'s `SeerTask`, `Quest`, `Mission`, `Reward`; `Holds`; `give_record`; the offers;
`end_battle`; the monsters' `Moments::monster`, GAM-VIC-011; `banned_artifacts`; `AI-STUB-20`'s and
`-23`'s sites); the class tables in `docs/exe/map.toml` (0x63AA58 and 0x63AB00 hold 215, not 83:
the hut entered, the guard from beside and above). **Written:** `E12-design.md` Part E, §18 to §35
(the record, the nine checks, the takes with A-68, the visits' order, the reward as a one-part
record, the defeat records at `end_battle` and the monsters' sites with the draw that goal 7 leaves
out, the identifiers, the texts and events, the computer's guard case and values, the import, the
log, the versions, the security lines, the cut, the exit criteria, the risks); the drafts
`adr-drafts/0015-`, `0016-`, `0017-e12-increment-2.md`. **Agent's calls in the note:** the
monster's record matched by object, not the original's tile; the hero records at `h3-game`'s
`end_battle`; the computer's luck reward valued as luck (the original's is load-order garbage);
the Seer's name and the texts' draws the client's (so a 49th hut loads, `ADV-QUIRK-79`); E31's
#60 cannot arise (`ADV-QUIRK-80`); the log carries the facts the first visit told.

**The checkpoint** (ADV-Q73, two rounds; `QUESTIONS-ANSWERED.md`): decisions 46 to 50. The note
and the drafts as written (46); the unshipped forms refused, an unknown identifier kept as the
original's (47); a reward that cannot be given `fix-optional`, `ADV-QUIRK-81` (48: the user,
against the original in every profile); its registry flag a task of its own, T13b, as T4c (49);
the wire mapped by T15 and T17, `cross-lane` (50). The note and the drafts amended with the
answers; the drafts marked accepted. Queued: T13, T13b, T14; the map-client lane's inbox told the
quests' texts and events (its note of 2026-12-08).

### T13, the drafts applied (2026-12-09, `shared/e12-t13`, `cross-lane`, docs only)

Baseline: `master` 2c22653 (#1564, T12, merged). The user's computer connected at the start: the
four LODs, both executables, the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`,
`maps.tar` (`fb1dd29c…`), `extracted.tar` and the 40 non-campaign MP3s staged (for T13b and T14).

**Applied as accepted** (decision 46): ADR-0015 point 4's sub-point "The quests, from E12's
increment 2" (after the class rule); ADR-0016 point 1's block (placed after E10's increment 1, the
list's last, where the draft said after increment 7's: the list runs by epic), point 4's entry
"E12's increment 2" (after increment 1's) and point 6's paragraph (in the point's paragraph style,
not a bullet); ADR-0017 point 6's item after F5's, points 10's and 11's items at their ends; the
design note's citations written `E12-design.md` §n as the ADRs' others; a history line each (the
0015 draft had none: written) and the index's status and Read-when cells. **The glossary:** quest,
mission, Seer's Hut, Quest Guard, quest log. **`docs/06-security.md`:** the section "The quests
(E12 increment 2)" (design note §32), "to be built by T14 to T19". The drafts deleted (the lane's
paths, hence `cross-lane` as T6); the design note names them as applied. **Verify:** docs only:
`check-docs`.

### T13b, the lost reward's flag (2026-12-09, `shared/e12-t13b`, `cross-lane`)

Stacked on T13's `shared/e12-t13` (#1566). The user's consent: decision 49. Baseline: CI green on
`master` (c9ef7df's code, 2c22653 docs only; the setup's local baseline stopped in its coverage
step to free the CPUs, its earlier gates green). No original data needed.

**Built:** (1) the core's registry: `quirk.adventure.seer_reward_lost`, `QuirkFlag(85)`
(`SEER_REWARD_LOST`; 86 positions), on in `faithful`, off in `strict-fixed`, every expansion
(`h3-harvest`'s profile text and `packs/base/core.toml`'s two profiles, their comments naming
`ADV-QUIRK-81`); no code reads it before T15. (2) The re-hash (no encoding change, the core hash
version stays v55): `faithful` (the SoD set, the goldens') `0x1fd02fa65de7d89f` →
`0x0fade538de3250ff` (RoE alone `0xeaa4bd2e52a9296d` → `0x5f297d4b583ef5cd`, AB
`0xe21e0c455af6ae6d` → `0x973c781e558b898d`); **`strict-fixed` unchanged**
(`0x7b729c1a534c272b`): an off flag sets no bit of the profile's set, so its seven strict
replays keep their header (the design note §31 said both: corrected). The 165 `faithful`
adventure replays' `ruleset_hash` patched (no other lane's goldens hold the core hash: the battle
replays compile the synthetic pack); `h3 adventure verify` passes all 172. Both bots' records:
only `engine.core`. `h3-server`'s record pin. (3) Tests: the registry's
`registry_lookup_and_bitset` and the retired positions' test (86). (4) `ADV-QUIRK-81`'s ledger row
(`fix-optional`, decision 48; its regression tests T15's).

**Docs:** the battle, town, ai and server lanes told (their inboxes). Versions: the quirk registry
86 positions; no lane version.

### T14a, the quests' data (2026-12-09, `adventure/e12-t14a`, `cross-lane`)

T14 cut in two by the user at its start (E12 decision 51): the data now, so that every version and
replay moves once; the rules (the identifiers, the nine checks) in T14b. The user's consent to the
`cross-lane` paths at the start. Baseline: CI green on `master` 385baa8 (the setup's local baseline,
on 027eb06, stopped in its tests to free the CPUs). Staged at the start: the four LODs, both
executables, the DLLs, both `.snd`, the videos, `maps.tar` (`fb1dd29c…`), `extracted.tar`, the 40
MP3s.

**Built:** (1) The kinds (ADV-QST-001; design note §18): `ObjectKind::SeerHut` (tag 55), entered
and not from above, and `QuestGuard` (tag 56), a neighbour's and from above, each refused with
another footprint (one reason each); no effect yet, so a step onto one's entrance is refused as an
unbuilt visit's until T15; `base:seer_hut` and `base:quest_guard` the last of base's types (the
others keep their handles), the adapter's keys `seer_hut = {}` and `quest_guard = {}`; adventure
part v32. The computer's class match (`h3_game::computer::objects`, `cross-lane`) names both
`Class::Other` until T18. (2) The static part: `Holds::Quest(Box<QuestSetup>)` (`mission`,
`deadline: Option<u32>`, `reward: Option<RewardRecord>`), `Mission`'s nine shapes (a defeat
mission's identifier `Option<HeroId>` or `Option<u32>`, as the scenario's goals 5 and 7; mission
8's a `HeroTypeId`), `RewardRecord::parts`; `holds.rs`' `check_quest` and `check_mission`
(decision 47's refusals: past `i32::MAX`, a primary skill past 127, a duplicate, an artifact a hero
may not hold without a spell (the Spell Scroll) or a war machine's, a war machine creature, a count
or amount of 0, resources out of the core's order, an unknown type; a hut's reward exactly one
valid part, a guard's none); a player past the game's players in `AdventureState::new` (both
`SetupError::Holds`, no new error); the identifiers' checks left to T14b. `Holds`' hash tag 12.
*Agent's calls (change freely):* an empty list kept (the format's count allows it; the original's
artifacts and creatures checks then never pass, 0x56F800 and 0x570760, a resources check always
does); a reward of nothing is none (a record of no part refused); any deadline (0 has expired on
day 1). (3) The dynamic part (`state/quests.rs`): `StaticMap::quests` (every hut and guard in
object order, with a quest or none) and `quest_index`; the block `quests: Option<Arc<[QuestState]>>`
(none for a map without one), `QuestState { held, visited, record }`, `QuestRecord::{Nothing,
Heroes(u8), Monster(Option<PlayerId>)}` by the mission; `AdventureState::quest`; hashed last
(`hash_quests`): adventure state hash v34.

**Tests:** `ruleset/tests/quests.rs` (the footprints and their refusals, the hash),
`state/tests/quests.rs` (every mission valid at its bounds, the refusals by kind and by mission, the
reward's parts, the block's entries and records, the forks' sharing, the hash's static and dynamic
parts), `h3-pack-adventure`'s base types (the Obelisk's, the Sign's and the Sanctuary's places moved
two), `h3-map`'s typed classes' test leaves the two out (their classes typed by T19).

**Replays and reports:** the 172 adventure replays re-recorded from their own commands (a scratch
script, as T7's): `adventure_ruleset_hash`, `adventure_state_hash_version`, the checkpoints and the
final hashes, nothing else; all verify (the three shipped maps' with the original data). Both bots'
records: only `engine.adventure` (`22b88c929bdb0238`). `h3-server`'s `tests::record` pins of
`army-dialog-s1` (`cross-lane`). The scoped verify with the original data: every gate passes but
`check-lane` (`--cross-lane` ok) and coverage, whose 118 regions are `master`'s (`h3-game`'s
`facts.rs` and `setup.rs`, executed only by `h3-protocol`'s tests: the lane's inbox, `TRAPS.md`);
`bench-check` within its gate (one more `Option<Arc>` a fork copies, none on every map).

**Docs:** ADV-QST-001 in the catalog; decision 51 in the epic; the ai and server lanes told (their
inboxes).

### T14b, the quests' rules (2026-12-09, `adventure/e12-t14b`)

The user: continue E12, small tasks or one bigger one (T14b alone). Baseline: CI green on `master`
b820fc7 (the setup's light gates on its code). Staged at the start: the four LODs, both
executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 39 MP3s. No version,
hash or replay moves.

**Built:** (1) The identifiers (ADV-QST-009; design note §24): `state/quests.rs`' `targets_found`,
called by `AdventureState::new` for every quest (it took over T14a's player check): a defeat-a-hero
mission's `HeroId` one of the setup's placed heroes (ADR-0015 point 4; a prisoner refused: its
identifier is in `h3_map`'s `HeroBody` too and `quest_hero_resolve` 0x56E6F0 seeks every hero
record, so whether the original resolves it is T19's reading, noted on T19's line; no shipped
defeat-a-hero mission), a defeat-a-monster mission's object a wandering monster of the static map
(`monster.is_some()`, E10's goal 7 test), a be-a-player mission's player one of the game's; else
`SetupError::Holds` (no new error). The type a defeat matches is the hero record's, read through the
`HeroId` by T16: nothing is stored. (2) The check (ADV-QST-002; §19): `QuestSetup::met(core, state,
visitor)`, `AdventureState::quest_met(core, index, visitor)` (false for an object without a quest)
and `QuestVisitor { owner, details, army, resources }` (`on_map` from a `HeroOnMap`); `MapObject::quest`.
Level from `HeroDetails::level`; primary skills from `h3_heroes::primary_skills` (HER-ADV-001: worn
artifacts, the ruleset's bounds); defeat records by the owner's bit (`command::bit`) and the
monster's first player, never met when the identifier was none; artifacts worn (`worn.flatten()`) or
in the backpack, a non-empty list (a worn combination is one instance: its parts unseen, D-95);
creatures summed per exact type, a non-empty list, and the army's total above the listed total unless
the reward holds creatures (A-68, u64 sums); resources against the row, a kind past it unmet; the
type and the player. Neither the deadline nor `held` is read (the callers' first tests, §21, §26,
§27). *Agent's call:* the player's resources come in as a row the caller reads from the game's
treasury (`QuestVisitor::resources`): the computer reads it in `h3-game`; how the visit (T15) gets
it, given ADR-0017 point 10 ("the context never sees a treasury"), is T15's first point (its queue
entry).

**Tests** (`state/tests/quests.rs`; the rules gain hero parameters, a helm of +5 Attack and −3
Knowledge, the crown a combination of the ring and the charm on two fingers, a Prison; `valid()`
gains a wandering monster, object 15, and the hash test names it and hero 1 where T14a named
objects and heroes the build now refuses): `a_defeat_mission_names_a_hero_or_a_monster_on_the_map_or_nothing`,
`the_nine_checks_read_the_visiting_hero_its_army_and_its_player_s_resources` (24 cases at the
bounds, the guard's extra creature, the worn helm and its clamp, 127 against 99, the lookups),
`a_defeat_mission_is_met_by_the_players_its_record_holds_once_its_target_was_found`. Catalog:
ADV-QST-002 and ADV-QST-009 added, ADV-QST-001 amended (the check's place).

### T15a, the Seer's Hut's visit (2026-12-09, `adventure/e12-t15a`; `shared/e12-t15a`)

The user: continue E12, small tasks or one bigger one. At T15's checkpoint (ADV-Q74): a resources
mission's amounts the question's price (decision 52: the context never sees a treasury) and T15 cut
in two (decision 53: T15a the hut and the shared visit, T15b the guard). Baseline: CI green on
`master` cd9a30f (the VM restarted during the setup's baseline: CI's run replaces it). Staged at the
start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`,
`extracted.tar`, 39 MP3s. `shared/e12-t15a`: ADR-0017 points 6 and 10 amended (docs only).

**Built:** (1) The visit (ADV-QST-004, -006; design note §21): `ObjectKind::SeerHut` → `Effect::Quest`
(the guard's stays unbuilt, T15b); `state/quests.rs`' `visit_quest`: no quest, completed or expired →
the player's bit and `QuestShown { Empty }`; else the proposal when the bit is clear, the progress
text when the check fails, the bit, then the question `OfferKind::Quest { reward, price }` when it
passes. The check is `QuestSetup::met` with an empty resources row and a resources mission counted
met (its amounts are the price, `QuestSetup::price`). (2) The priced question (decision 52):
such a visit tells nothing and sets no bit; `h3_game`'s `open` asks `AdventureState::quest_priced
(player, offer, paid)` for the text and the bit (the proposal at a first visit, else the progress
text when unpaid) and opens the question only when paid; unpaid, no `OfferRefused`. (3) The
acceptance (ADV-QST-003, -005; §20, §22): `complete_quest`: `QuestCompleted`, the artifacts taken
as `RemoveArtifact` changes computed on a copy of the details (`take_artifacts`: the backpack's
first, then the body's, the indices after the earlier removals), the creatures from the hero's army
(`take_creatures`: by slot order, emptied while the count covers, else lowered), the reward by
`give_record_to` against the details the take leaves (`give_record` split), the take's changes
first in the outcome's hero gains, then `held` cleared; `offer_stands` needs `held`. (4)
`ADV-QUIRK-81`'s fixed side (`SEER_REWARD_LOST` off): `reward_lost` (a spell, a secondary skill or an
artifact reward whose `grant` gives no change on the details after the take) fails the check. (5)
The deadline (ADV-QST-006): `Weekday` carries the game's day number (`Weekday::day`; `new(d)` the
first week's day d, `CalendarParams::weekday(day)` both), so no call site changed. (6) `h3-game`:
the decision's hash tag 13 (the price, then the reward's presence and record; no version: no older
state holds one); the computer declines the question until T18 (`ADV-STUB-25`, `computer/answer.rs`).
(7) `h3-protocol` (`cross-lane`, decision 50; protocol v134: v133 was taken by #1592 meanwhile): `OfferKind::Quest` with a wire
`Reward`, `AdventureEvent::QuestShown` (a wire `QuestText`) and `QuestCompleted`, folded as
`MessageRead`; every new branch in its tests. *Agent's calls:* `QuestShown` carries no quest facts
(`AdventureEventKind` is `Copy`; the facts are the log's, T17: in the observation after the visit
that set the bit; design note §25 amended); the day's number rides in `Weekday` rather than a new
input (no call site moves; ADR-0017 point 6 names it); a priced completion's `ResourcePaid` comes
before `QuestCompleted` (decision 52's consequence).

**Tests:** `state/tests/quest_visits.rs` (six: the order and the texts, the empty and the deadline,
the artifacts' take and the reward after it, the creatures' take, the price's text by the treasury's
answer, `ADV-QUIRK-81` both ways and the take's room, the edges without details or quest);
`h3-game`'s `tests/quests.rs` (the price paid before the completion; unpaid, no question and no
refusal, the progress text at the revisit; the test pack gains `t:seer`); T14a's ruleset test
updated (the hut's effect); `h3-map`'s view property and `observe`'s projection test name the two
events. Catalog ADV-QST-003 to -006 added; the ledger's `ADV-QUIRK-77` row (A-68) and
`ADV-QUIRK-81`'s test and reading; `ADV-STUB-25` registered. No replay, bot report or state hash
moved (no map types a hut before T19).

**Verify** (scoped, with the original data): fmt, clippy, the checks, test, determinism, doc-drift,
original-data pass; check-lane `--cross-lane` ok (`h3-protocol`, the computer's answer arm); coverage
at `master`'s 51 (`h3-game`'s regions only `h3-protocol`'s tests execute) once three gaps of mine got
tests (the take without reward, the computer's decline, the open question's hash) and `quest_mut`
lost its unreachable `?`s; bench-check: `legal-towns-36` +2.08 %, `master` cd9a30f measured +1.94 %
in the same sandbox (earlier merges), the branch +0.13 % on it with the same shape (inlining among
`h3_game::town`'s functions): re-baselined, the reason in its description. Two take addresses
first cited wrong (the survey's 0x56F860 and 0x571800; `check-exe-map` caught them).

### T15b, the Quest Guard's visit (2026-12-10, `adventure/e12-t15b`)

The user: continue E12, small tasks or one bigger one; T15b whole (already the second half of
decision 53's cut). Baseline: CI green on `master` e0c2b49 (#1590 and #1596 merged; the setup's
local baseline stopped once CI was known). Staged at the start: the four LODs, both executables,
the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s. Built in a worktree while
the baseline ran, then moved over.

**Built:** (1) `ObjectKind::QuestGuard` → `Effect::Quest`, the hut's effect: the visit tells them
apart by the object's kind (`quests.rs`' `is_guard`), so no `Effect` match elsewhere changed and the
computer's search reads the guard's entrance as `Class::Other` until T18 (§26). (2) `visit_quest`
(ADV-QST-004, -006; §21 step 1, 2): a guard without a quest does nothing (no event, no bit); an
expired one tells `QuestText::Expired` and returns, no bit, no removal; otherwise the hut's order
(proposal, progress, bit, check, question; a resources mission's price as T15a's). (3)
`complete_quest` (ADV-QST-007; §21 step 5): after `QuestCompleted` and the take, a guard leaves the
map by `take_object` (`ObjectRemoved` to those who see its tile, its tiles freed), then `held` is
cleared; the hero stays where it stood. (4) The passage needed no code: the guard's type is a
neighbour's and from above (T14a), so the walking reach and `MoveHero` end a route at its visit and
refuse a path past it (`PastVisit`), as the border guard's. *Agent's calls:* `Effect::Quest` shared
rather than an effect of the guard's own (the design note allowed either; T18 may split it when the
search needs the class); the removal before `held` is cleared, as §21 orders it.

**Tests:** `state/tests/quest_guards.rs` (three: a corridor between rock, the reach ending at the
guard and nothing beyond it, a path past refused, blue's visit (proposal, no question), red's
(question), the completion's two events and removal, the tile open to red's reach and blue's walk;
from above with an artifacts mission, the take in the outcome before the removal's event; without
a quest nothing, the deadline's day 3 asking and days 4 and 5 `Expired` with no bit, held, not
removed); `h3-game`'s `tests/quests.rs` (a guard's price paid, then `QuestCompleted`, then
`ObjectRemoved`, the hero beside it, its tile walked onto; the test pack gains `t:quest_guard`);
T14a's ruleset test (the guard's effect). Catalog ADV-QST-007 added; ADV-QST-001, -004, -006 gain
the guard's halves; `ADV-STUB-25`'s reason names the guard. No replay, bot report, state hash or
version moved (no map types class 215 before T19).

**Verify** (scoped, with the original data): fmt, clippy, the checks, test, determinism, doc-drift,
original-data pass; coverage at `master`'s 51 (`h3-game`'s `facts.rs` and `setup.rs`, only
`h3-protocol`'s tests execute them; none of T15b's); bench-check passes, every workload within
−0.91 % and +1.68 % (the reach workloads +0.02 % to +0.16 %, `legal-towns-36` +0.00 %).

### T16, the defeat records (2026-12-10, `adventure/e12-t16`)

The user: continue E12, small tasks or one bigger one; T16 taken whole (the seam offered, the hero
records then the monster records, not needed). Baseline: CI on `master` cancelled by newer merges
(525ab27, 6d110dd) while the setup's full baseline ran; stopped, the branch cut from 6d110dd.
Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos,
`maps.tar`, `extracted.tar`, 40 MP3s. Built in a worktree while the baseline ran, then moved over.

**Built:** (1) `h3-adventure` (`quests.rs`): `AdventureState::hero_defeated(store, type, by)`
(`quests_hero_defeated` 0x505D20: `by`'s bit in each held quest whose target's type, read in the
game's store, is the type), `monster_defeated_at(part, tile, by)` (the monster object at the
battle's tile, through `tile_object`, so an added one too) and `monster_defeated(index, by)` (the
first player only, 0x56ED40), all through one `record` that copies the shared block only when a
record changes. (2) The join (free or for gold, with or without room) and the let-go (a declined
pursuit) call `monster_defeated` for the deciding player, the hero's owner (`monsters.rs`). (3)
`h3-game`'s `end_battle` calls `record_defeats` right after `BattleEnded`, before the adventure's
end moves the losers off the map and the monster off its tile: 0x4AE45A's order with
`result.winner()` (unless the attacker won, the attacking hero's type for `owners[1]`; unless the
defender won, the defending hero's type, or with none the tile's monster, for `owners[0]`), the
types read from the store first. *Agent's calls:* only a quest still held records (the original's
list after a completion was not read; a completed quest's record is read by nothing); the battle's
record at the game (its owners, heroes and result at hand) and the join's and let-go's in the
adventure (the player at hand there), as the original's callers sit; a monster matched by the
object (§23). A-69 fixed (`ADV-QUIRK-78`, `exploit-fix`): the engine's one battle end serves every
side, so no code beyond the row and its test.

**Tests:** `h3-adventure`'s `state/tests/quest_records.rs` (three: by the type, two players' bits,
a fork's copy and a no-change call's shared block, a quest no longer held, a map without quests;
the monster's first player, a tile without one, a newcomer on a gone target's tile; the joins and
the let-go); `h3-game`'s `tests/quest_records.rs` (three: the five results between two heroes,
humans and computers alike; the monster battle won, drawn, lost, retreated; a hero-less defender's
win and loss; an end-to-end fight against the monster, then the hut's question accepted and
completed). Catalog ADV-QST-008 added; `ADV-QUIRK-78`'s row in `quirks-adventure.md`. No replay,
bot report, state hash or version moved (no map types classes 83 and 215 before T19).

**Verify** (scoped, with the original data): fmt, clippy (after one test's `then_some`), the checks,
test, determinism, doc-drift, original-data pass; coverage at `master`'s 51 (`h3-game`'s
`facts.rs` 47 and `setup.rs` 4; none of T16's); bench-check passes, every workload within −0.91 %
and +1.68 % (as T15b's: `master`'s drift; the battle workloads `random-play-*` −0.19 % to +0.15 %).

### T17, the quest log and the views (2026-12-10, `adventure/e12-t17`, `cross-lane`)

The user: continue E12, small tasks or one bigger one; asked for T17's seam (the engine then the
wire, at `h3_game::GameObservation`'s field, which breaks `h3-protocol`'s exhaustive destructuring
until mapped), took **T17 whole**, and chose how a client keeps the log between snapshots: **the
session tells it** after a command whenever it changed (as `GameDecision`), not a stub. Baseline:
CI green on `master` 9b4f5a6 (#1606; c08b95c, #1607, docs only); the setup's full baseline
stopped. Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the videos,
`maps.tar`, `extracted.tar`, 40 MP3s.

**Built:** (1) `h3-adventure` (`state/quest_log.rs`): `AdventureState::quest_log(part, store,
player)`, `QuestLogEntry` (type, anchor, `MissionView`, deadline, a hut's reward) and `MissionView`
(the nine missions; a hero target by its type in the game's store, a monster's by the static map's
creature and anchor, none for an identifier that named nothing): every quest object still held
whose visited bit the player set, the huts first then the guards (one pass, partitioned, so object
order without a sort), no deadline test; `is_guard` shared with `quests.rs`. (2) `h3-game`:
`GameObservation::quests` from the adventure and `GameState::heroes`. (3) `h3-protocol` (by one
sub-agent, as T15a's; v136): `wire::game::QuestLogEntry`, `QuestMission` (struct variants),
`QuestMonster`, `CreatureCount`, the hut's reward the v134 `Reward`; `map::game::quests` (the log
from the adventure alone); `ServerMessage::GameQuests { n, quests }` after a command's
`GameDetails`, before a battle's opening snapshot and the turns, to each player whose log is not
what it was last told (the session's `Viewer::quests`, set by every snapshot); the fold's
`quests_told`; every consumer of the messages in its tests and `h3-server`'s `tests/record.rs`.
The record format is not bumped (a new message kind, as `GameDecision` to `GameDetails`). (4)
`clients/crates/h3-view`'s test literal of `GameObservation` (the client lane's, one line, its inbox
told). *Agent's calls:* `MissionView` in place of `Mission` (no hero id or object index in a view,
§29); the log not in `AdventureObservation` (§29: `GameObservation`'s); `GameQuests` computed from
the adventure alone per viewer and command (empty and cheap on every map before T19).

**Tests:** `h3-adventure`'s `state/tests/quest_log.rs` (three and a property: the order, the
filters, an expired quest kept, a completed one and one without a quest left out, a player out of
the game and past the bits; each mission's view; a hut's and a guard's object view unchanged by
visits and records; the property that red's observation and log are the same whatever the other
players' bits and every record); `h3-game`'s `tests/quest_log.rs` (one: red's visit logs it for red
alone, blue's declined question logs it for blue, blue's completion empties both logs);
`h3-protocol`'s mapping of every mission (both defeat targets), the wire round-trips, the fold's
`quests_told`, the session's `GameQuests` told once on a change and not again (`duel-s3560-d28` with
a hut put on red's hero's tile). Catalog ADV-QST-011 added. No replay, bot report, state hash or
engine version moved; protocol v134 → v136 (E24 M6 T5b took v135 meanwhile).

### T18a, the search's Quest Guard case and the quests' price (2026-12-10, `adventure/e12-t18a`, `cross-lane`)

The user: continue E12, small tasks or one bigger one; offered T18's seam (the search first, or the
values and answers first, or whole) and chose **the search first** (decision 54). Baseline: CI
green on `master` d4e200b (#1615); the setup's full baseline stopped once it was known. Staged at
the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`,
`extracted.tar`, 40 MP3s.

**Read again** (`scripts/exe.py fn 0x56AB40`): `pathfinder_quest_guard_case` 0x56ABD3 as the map
says, and two details the code needed: the price is `sub`tracted from the node's `+0x10` (the key,
0x56AC50: a higher price lowers the key, so the node scores worse), and the node is
`pathfinder_run`'s local copy (`lea eax, [ebp-0x4c]` at 0x56BB8A), so only the nodes past the guard
carry the lowered key, the guard's own cell keeps its own; `quest_deadline_passed` 0x56CCB0 tests
the deadline below the day number (a negative deadline none), as `visit_quest` did.

**Built:** (1) `h3-adventure`: `Class::QuestGuard(index)` (a quest's visit of a type whose kind is
`QuestGuard`; a Seer's Hut stays `Other`), `SearchAsks::quest_guard(index) -> Option<i32>` (default
none: no guard passes), and `pass_through`'s case 215: from mode 4 the ask, its price taken from the
node's key in 32 bits (`AI-STUB-23` lifted); `QuestSetup::expired(day)` (ADV-QST-006, the visit's
test now) and `QuestState::visited_by(player)`. (2) `h3_game::computer::quests` (new): `price`
(CPU-OBJ-014: the artifacts' values to the player, CPU-ART-011; the creatures' AI value times count;
the resources' weighted cost, CPU-ARM-005; the other six 0; wrapping) and `guard` (none for no quest
held or expired on the game's day; 0 unvisited by the hero's owner; else `QuestSetup::met` on the
hero with the asked reads' treasury, a negative amount 0, and then the price), asked by the reach's
`Asks` (`plan/reach.rs`), so by the hero's own searches (modes 4 and 5) and a hire's prospects'.
(3) `computer/answer.rs`: a Quest Guard's question accepted, priced or not (CPU-ANS-005, the
computer's branch completes at once at 0x572D2A); a Seer's still declined (`ADV-STUB-25`, narrowed
to the hut). *Agent's calls:* the guard's tests in the computer (the search has no date and no
treasury) through one ask, the rule's adventure halves (`expired`, `visited_by`, `met`) public in
`h3-adventure`; the guard's answer here (decision 54).

**Tests:** `h3-adventure`'s `search/tests.rs` (one: below mode 4 and in mode 0 the guard stops
whatever the answer; from mode 4 none stops, a price lowers the keys past the guard and not the
guard's own, `i32::MIN` in 32 bits, `NoAsks` passes none); `h3-game`'s `computer/quests/tests.rs`
(two: each mission's price with the fixture's AI values and weights, the creatures' product
wrapping; no quest, expired, today's deadline, unvisited for nothing whatever the mission, visited by
the check, a resources mission's gold checked and its weighted cost the price);
`computer/plan/tests.rs` (one: the hero's `Asks` answers by the guard's quest and red's visit);
`computer/answer/tests.rs` (the guard's question accepted, the hut's declined). Catalog:
CPU-OBJ-014 new (the ai lane's next CPU-OBJ id, its inbox told), CPU-PTH-005 and CPU-ANS-005
amended, ADV-QST-007's computer sentence.

**Measured** (`computer-turns-towns-36`, `target/wt-master` at d4e200b): `master` 23 455 297 294
Ir (+0.14 % on the file's), the branch 23 460 648 874 (+0.023 % on `master`, +0.16 % on the file's):
the same shape, `Search<Asks>::run` and the search's other loops identical to the instruction, the
rest in the allocator; not re-baselined. The map has no Quest Guard (none is typed before T19).

**Observed, not changed:** a price that wraps below 0 (a creatures mission of tens of thousands of
the costliest creatures, or a resources mission past the weighted cost's 32 bits; no shipped quest)
raises the key past the guard, so the search re-expands through the guard about 1 300 times on the
test's corridor before it settles (the node's 16-bit cost wraps); the original's arithmetic, ported
as read. No replay, bot report, state hash or engine version moved.

**Scoped verify** (adventure, with the original data): every step passes but `check-lane` (by
design: `--cross-lane` passes), coverage at `master`'s 51 (`h3-game`'s `facts.rs`, `setup.rs`; the
first run's three in `quests.rs`, two unreachable `?` and an `if let`'s else, closed by a combinator
chain and two more cases) and `test`: `h3-map`'s property `every_step_keeps_the_commands_invariants`
failed with a seed that fails identically on `master` d4e200b (a hero's jump the oracle does not
know; the lane's inbox, beside `views_move_as_the_events_say`'s seed).

### T18b, the Seer's Hut's value and answer (2026-12-10, `adventure/e12-t18b`, `cross-lane`)

The user: continue E12, a couple of small tasks or one bigger one, a seam confirmed if big; T18b
taken whole (the second half of decision 54's cut, no further seam). Baseline: #1619 (T18a) merged;
CI on `master` b544cd8 (#1621) running at the start, the setup's full baseline stopped. Staged at
the start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`,
`extracted.tar`, 39 MP3s.

**Read again** (`scripts/exe.py fn`): `ai_seer_hut_value` 0x5735A0 as the map says: the reward's
value first, the visited bit (0x5735C1) then the at-least-20 by a signed compare (0x5735C8) whether
or not a quest is still held; visited, the quest pointer, the deadline (the absolute day in 16 bits,
`setl`, as `quest_deadline_passed`), the check (+8) and the price (+4) of the owner. Its copy in
`seer_hut_visit`'s computer branch (0x573859 to 0x573903): the same, the bit just set, then
completed when the difference is above 0 (`jle`, 0x573903). `seer_reward_value` 0x573A70 case by
case: experience `fild`/`fstp f32`/`fmul f32 +0x109`; spell points `imul` by +0x486 then the
magic division by 20 (toward 0); morale and luck the byte sign-extended; the resource case
`fild b`/`fstp f64`/`fmul f64 weight[a]`; the primary table 0x573C70 (Attack and Defense
`f32(b) × +0x109` kept on the x87 stack, times `f32(experience_to_next_level)`; Spell Power `b ×
+0x47E`, Knowledge `b × +0x486`, `b` the byte sign-extended); the skill `ai_seer_skill_value`
0x524630 (its level `movsx` against the reward's; a new one: eight known, then
`ai_takes_new_secondary_skill` with 1; then `ai_secondary_skill_value` with 1); the artifact
`hero_backpack_count(1)` against 64 then `ai_artifact_value_to_player` with no scroll spell; the
spell `ai_seer_spell_value`; the creatures `+0x40 × (b << 16 >> 16)`.

**Built** (`h3-game`'s `computer`, `cross-lane` by decision 7): `objects/seer.rs` (new): `value`
(CPU-OBJ-015), `reward` (the record's one part in the original's kind order: experience, spell
points, morale, luck, the first resource, the first primary skill above 0, the first skill,
artifact, spell, stack; none 0), `skill`, `accepts` (the hut's answer); `Class::SeerHut` (83) from
`ObjectKind::SeerHut` and its dispatch in the object value (the Quest Guard stays `Other`: 215 is
past the switch); `quests::checked` (the quest held, not expired, its check with the asked reads'
treasury, then the price), with `guard` sharing its `live` and `passes`; `answer.rs`: a Seer's Hut's
question by `seer_accepts` on the object the offer names (`ADV-STUB-25` lifted). *Agent's calls:*
the luck reward valued as luck (§27, already planned; recorded in CPU-OBJ-015); the answer read from
the hut's quest, not the offer's copy of the reward. **The design note's "never for a hut with no
reward"** is the consequence, not a test: the original has none (r = 0 less a price that is never
below 0 but by wrapping), so the engine completes a reward-less hut only for a wrapped price, as the
original (no shipped quest).

**Tests:** `objects/seer/tests.rs` (four: each kind's value with the fixture's weights and gains,
the signed experience, the creatures' low 16 bits, the full backpack; the skill and the spell as the
hero would learn them; the hut unseen at least 20 whatever its quest, seen 0 when failing, empty,
expired or completed, the reward less a resources mission's price, another player's view after a
completion; the answer: a level quest accepted, no reward, a failing check, an expired one and an
absent quest declined, a resources mission's reward of twice its gold accepted and of as much not);
`objects/tests.rs`' class table (the hut 83, the guard `Other`); `answer/tests.rs`' guard test
(renamed; a hut the game does not hold declined). Catalog: CPU-OBJ-015 new (the ai lane's next
CPU-OBJ id, its inbox told), CPU-OBJ-014's last sentence, ADV-QST-004's computer sentence.

**Measured** (`computer-turns-towns-36`, `target/wt-master` at b544cd8): `master` 23 460 813 778
Ir (+0.16 % on the file's), the branch 23 473 529 624 (+0.054 % on `master`, +0.21 % on the
file's): the same shape, the search's loops and `Planner::candidates` identical to the instruction,
a few of the computer's functions within 0.1 M either way, the 12.7 M in the allocator
(`_int_malloc` +7.4 M, `malloc_consolidate` +2.4 M, `memcpy` +1.2 M); not re-baselined. No map types a Seer's Hut before T19. No replay, bot report, state hash or engine
version moved.

**Scoped verify** (adventure, with the original data): every step passes but `check-lane` (by
design: `--cross-lane` passes), coverage at `master`'s 51 (`h3-game`'s `facts.rs`, `setup.rs`; the
new `seer.rs` whole) and `test`: `h3-map`'s property `every_step_keeps_the_commands_invariants`
failed with a fourth seed that fails identically on `master` b544cd8 (a step's events past its
allowed shapes; the lane's inbox, beside the other three); `h3-pack-adventure` run alone passes.

### T19, the import (2026-12-10, `adventure/e12-t19`, `cross-lane`)

**Cut** (decisions 55 to 57): whole at the user's choice (two parts recommended); the prisoner's
identifier as the original's (decision 56, the reading below); the server lane's three golden-count
pins bumped here (decision 57).

**Reading** (the prisoner, none shipped): `load_hero_body` 0x5021C0 reads the identifier (AB on;
RoE 0) and stores it in its type's setup record at +8 (0x502396) for a hero's, a random hero's and
a prisoner's body alike; `placed_hero_setup` 0x4D8B30 copies the record's +8 into the hero record's
+0x1E (0x4D8B41) for each of the 156 types (`placed_heroes_setup` 0x4CAE10 runs it for every record,
a prisoner's included), so `quest_hero_resolve` 0x56E6F0 finds the prisoner's type.

**Built:** the reader takes a hut's reward by its kind with or without a quest (dropped without
one; equal on the shipped maps). `codes::object_type`: 83 at subclasses 0 to 2 (`AVXseer0`,
`AVXseey0`, `AVXseeb0`: the design note's "subclass 0" corrected; the first census run refused 62
maps for it) and 215 at 0. `import/quest.rs`: `Quests::seer_hut`, `quest_guard` (the bodies as
`Holds::Quest`: the missions, the deadline, the reward as a one-part record), `Monsters` (the
static layer's wandering monsters by identifier), `Heroes` and `resolve_heroes` (after the build's
inputs: a placed hero's `HeroId`, a prisoner's by `GameSetup::prisoner_hero`, new in `h3-game`, the
build's own numbering through `generated_heroes`), `ban_quest_artifacts` (after the map's set, each
once). `ImportError::Quest`. `LISTED_BLOCKERS` three; `h3-adventure`'s `targets_found` accepts a
prisoner. Map import v39. *Agent's calls* beside decision 47's list, refused: a reward or a
creature count that gives nothing (an amount of 0: the setup holds none, and the original's
behaviour there is no rule the engine can hold), a reward's creature count above `i16::MAX` (the
original's `army_add_stack`), a primary skill reward at or below 0 (the record adds only above 0),
a secondary skill level outside 1 to 3, a creature ability as a spell reward, and an identifier two
heroes or two monsters share (the original's searches pick one by an order the engine does not
keep). A reward's Spell Scroll or war machine is given, as a Pandora's Box's.

**The census** (`examples/original_data.rs`, `E12Quests`, checked): the survey's §1.3 exactly:
22, 115, 128 Seer's Huts by version on 9, 27, 30 maps (3 without a quest), 0, 72, 42 Quest Guards
on 0, 14, 17 maps; the missions and the rewards by code as §0; 38 defeat-a-monster targets found,
24 random; no deadline; 159 quest artifacts asked, each banned; the class rule's census moved
(typed 124 classes, 99 507 objects; listed 3, 384); every prisoner's hero is
`GameSetup::prisoner_hero`'s; all 160 maps import and validate. The rmg lane's census (`--per 20`,
each format and profile): every generated map imports and sets up.

**The map and the goldens:** `fixtures/maps/e12-quests-36.h3m` (`quests_map.rs`: eleven huts with
every mission and reward kind, the guard in the one gap of a wall of rock, the axe, a Gnoll), its
three goldens recorded from scripts (`quests-hut-s1`: proposed, declined, completed with a level-up;
`quests-monster-s1`: the proposal, the battle, the completion; `quests-guard-s1`: the guard passed).
The scripts' paths and the battle's two commands found with a throwaway test (deleted).

**Replays and reports:** every golden's `import_version` 38 → 39 (177), all verify unchanged (the
three shipped maps' too); `h3-protocol`'s and `h3-server`'s count pins 177 (`cross-lane`); the
bots' reports regenerated: nothing moved. CI's Clients workflow then failed on the map-client
lane's `h3-map-view` test `the_hover_s_facts_of_what_the_player_learnt`, which pinned a Seer's Hut
out of the view: flipped (the user's consent, `cross-lane`; its inbox told); the clients' crates
without SDL pass locally (SDL does not build in the sandbox).

**Tests:** `tests/quests.rs` (nine: the types and subclasses, every mission and reward, the
refusals, the identifiers with a prisoner and the shared ones, the bans, the 49th hut, the
generated Seer in RoE, AB and SoD), `tests/quests_map.rs` (two), `tests/mod.rs` (the reward without
a quest), `tests/import.rs` (the listed classes).

### T20, the audit of increment 2 (2026-12-11, `adventure/e12-t20`, `shared/e12-t20`)

The user: small tasks or one bigger one; at the audit's gap, the property inside T20 (decision 58,
recommended). Baseline: `master` c4da3de (#1637; CI running at the start, #1635's CI green); the
setup's full baseline stopped (code of 0b6d6e3). Staged at the start: the four LODs, both
executables, the DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, the editions' map
tars, the `sod-install` texts, the saves, the 40 MP3s. **The six criteria of the design note's
§34:**

1. The import: `original_data` on the branch (`master` c4da3de's code beside a test): 22, 115, 128
   Seer's Huts by version on 9, 27, 30 maps (3 without a quest), 0, 72, 42 Quest Guards on 0, 14,
   17 maps, each typed; 38 defeat-a-monster targets found (24 random), no deadline, 159 quest
   artifacts asked, each banned; the class rule: typed 99 507 objects of 124 classes, listed 384
   of 3 (15: 105, 27: 173, 37: 106), any other 0; the 160 maps imported and valid. The generated
   Seers: ADV-QST-013's test in each format and T19's rmg census. The refused forms:
   `tests/quests.rs`' refusals (ADV-QST-012). Holds.
2. The missions, takes, reward, deadline, visits and texts: ADV-QST-001 to -007 `implemented`, each
   with its tests (`h3-adventure`'s `state/tests/quests.rs`, `quest_visits.rs`, `quest_guards.rs`;
   `h3-game`'s `tests/quests.rs`; `h3-map`'s `quests_map.rs`), D-95 the original's, A-68 fixed
   (`ADV-QUIRK-77`), `ADV-QUIRK-81` both ways; the goldens `quests-hut-s1`, `-guard-s1`. Holds.
3. The defeat records (ADV-QST-008, `ADV-QUIRK-78`; `quest_records.rs` in both crates, the golden
   `quests-monster-s1`) and the identifiers (ADV-QST-009, a prisoner by decision 56). Holds.
4. The log and the views: ADV-QST-011, T17's property (no view tells another player's bits or
   records), `h3-protocol`'s `GameQuests`. Holds.
5. `AI-STUB-20` narrowed to the Hut of the Magi, `AI-STUB-23` lifted (`docs/stubs.toml`), the
   search's guard case measured at T18a (+0.023 %). Holds.
6. The gates: rule ids with sources and tests (ADV-QST-001 to -013, CPU-OBJ-014, -015, CPU-ANS-005),
   the quirk rows 77 to 81 with their regression tests, the 177 goldens and the bots' reports as
   T19 left them, CI's full verify green on #1635 (coverage included). **The property over random
   visits was missing** (T17's views property was the only one; `h3-map`'s random-play plans place
   no quest object): built (below). The ADRs and the security doc checked against the build and
   amended where it went further (`shared/e12-t20`): ADR-0015 point 4 (the hut's three subclasses,
   a prisoner as a target, the agent's two refusals, `ADV-QUIRK-79` and `-80`, map import v39),
   ADR-0016 points 1, 4 and 6 (the bit at an expired guard and a priced question, only held quests
   recording, a resources mission as the price, the take's order, a monster matched by its object,
   `QuestShown` without facts and the log's views), ADR-0017 points 2, 6, 9 and 11 (the log in
   `GameObservation`, the question's hash and the computer's answers, the versions, the records'
   place in `end_battle`), ADR-0029's consequence (the generated Seers typed), `docs/06-security.md`
   (the facts' channels, the price, the refusals); the README's row (2/4). Holds with the property.

**The property** (`h3-game`'s `tests/quests.rs`,
`random_visits_complete_each_quest_once_and_take_nothing_else`, 256 cases): a Seer's Hut at (1, 0)
and a Quest Guard at (1, 2) on the tests' 4 × 4 map, red's and blue's heroes, random missions
(level, gold paid or not, red's Imps, a player), a random reward (none, gold, Imps), random
deadlines, up to 120 steps (one-tile moves that never step onto the other hero, `Revisit`, accept,
decline, close, End Turn). After every accepted command: a quest completed at most once, by an
accepted question, told to its player alone, its hero that player's, its held flag never back; the
guard removed with its completion only; the price paid equal to the completed missions' amounts;
only the actor's visited bit set, none cleared; no army emptied; the treasuries moved only by a
completion's price and a hut's gold; with no completion (and not a close or an End Turn) the
heroes' details and armies unchanged. A throwaway count over one run of 256 cases: 87 completed the hut's
quest, 99 the guard's, blue 62 of the 186, with declines and failing checks between. No engine
change.

**The queue:** 19 informational inbox notes ("nothing to do", "for information") moved to
`QUEUE-ARCHIVE.md` (27.7 KB → 13.9 KB, within its aim); the coverage note narrowed to the
Catapult wear's 4 regions. Increment 2 moved to `E12-archive.md` (decisions 45 to 58, T12 to T20);
T21 (increment 3's design note and drafts, ADV-Q75) queued.

**Verify** (scoped, with the original data): all pass but coverage, 4 regions of `master`
(`h3-game`'s `setup.rs` 968, the Catapult wear: no catapult in the tests' pack; the inbox note);
check-lane passes (no other lane's path); bench-check inside its gates (a test-only change).

## Increment 3

### T21, increment 3's design note and drafts (2026-12-11, `adventure/e12-t21`, docs only)

Whole (the user: no cut, sub-agents to keep the runner's context lean: three wrote the note's
objects half §36 to §41, its spells half §42 to §48 and the shared sections, the drafts and
ADV-Q75 §49 to §53; a fourth applied the answers). Baseline: `master` 0a067cef8 (#1641). Read in
slices: the survey §2 (the reading §2.2, the census §2.3, VCMI and the wiki §2.4, the engine §2.5,
the cut §2.6) and §6.2 (batch MOB-1's rows 3 to 5 and A-72 as played at T10,
`experiments/results/E12-batch-MOB-1a.md` to `-1e.md`); E31's survey §1.5 and §2.1 (the Eye
value, the Hut's value); `Objects.txt` (15, 27, 37); the executable re-read where the survey had
not (the Hut's case 0x4A923A to 0x4A940B, `visit_hide_area` 0x4A14B0, `view_world_run`
0x5FBF90 and `view_world_symbol` 0x5F80E0 whole); the engine today (`fog::reveal`,
`hide_covered`, `town::view::visions`, `garrisons.rs`, `TeamArmies` and `HeroStackSeen`,
`DaySpells`, `h3-sim`'s `CAST_SPELLS`). **Written:** `E12-design.md` Part F, §36 to §53 (the three
kinds and the import, the Eye's, the Hut's and the Cover's visits, the fog and the views, the
computer's values; the day levels and the four casts, Visions' reach and its data, the monster
query, the quick view, Disguise on it, the top level and its reach told, the world view; the
versions, the security lines, the cut T22 to T35, the exit criteria, the risks); the drafts
`adr-drafts/0015-`, `0016-`, `0017-e12-increment-3.md`; ADV-Q75. **Agent's calls in the note:**
the radii pack data and the kinds named by their objects, no rmg census (§36); a computer's Eye
visit told as a human's (§37); the Eyes found by a scan at the visit, no list kept (§38); the
Cover's outcome field, not every town's reveal in each step (§39); the computer's Eye radius its
own 10, its rows the ai lane's (no `ADV-INF-013`, §41); the four spells appended as codes 6 to 9
(§42); the monster query at any time, its answer before the visit's room and treasury tests
(§44); the garrisons' stack shape for the quick view, the fringe's viewers too (§45); Expert
Disguise without a faction as Advanced, a tie the first in slot order (§46); the reach's flips
only (§47); the world view's unexplored tiles only (§48).

**The checkpoint** (ADV-Q75, two rounds of four; `QUESTIONS-ANSWERED.md`): decisions 59 to 66.
The Cover's hide shared, `cross-lane` in T25 (59); one `TilesRevealed` per Hut visit, the client
touring the Eyes of its view (60: the user's answer "if the client's faithfulness relies on the
event-per-eye approach, take it"; it does not, every Eye being explored after the reveal); the
hero, town and garrison popups by any own hero in reach, decision 18's query faithful (the
original's selected hero) and kept (61); A-72 `ADV-QUIRK-85`, harmless, not reproduced (62); the
env's ten casts, action encoding v31 at T28, `cross-lane` ai (63: the user, against the six);
decision 20's way one `cross-lane` task, T29 (64); `HeroGlanced` for `HeroStackSeen` (65); the
import last, the rest as written (66). B6 not asked: T34 reads 0x5F82E0's six drawers first and
builds what they show (the agent's call by the user's faithfulness principle). The note, the
drafts and the epic file amended with the answers; the drafts marked accepted. Queued: T22 (the
drafts applied) and T23 (the quirk flags) in `QUEUE.md`, T24 to T35 in the epic's list; no inbox
note now (§51: each lane is told by the task that changes its part).

### T22, the drafts applied (2026-12-14, `shared/e12-t22`, `cross-lane`, docs only)

Baseline: CI green on `master` 1a3b0f1 (#1649; the setup's verify-once: that code verified, the
light gates only). The user's computer connected at the start: the four LODs, both executables,
the five DLLs, both `.snd`, `H3ab_ahd.vid`, `battle-videos.vid`, `maps.tar`, `extracted.tar` and
the 40 non-campaign MP3s staged (for T23 and after). The user: a couple of small tasks per
session, a big one cut at a seam and confirmed first; T22 and T23 taken.

**Applied as accepted** (decisions 59 to 66): ADR-0015 point 4's sub-point "The information
objects, from E12's increment 3" (after the quests'; the draft's second item, the quests'
version v38 → v39, was already written by T20: nothing to correct); ADR-0016 point 3's day
levels (after the day spells' paragraph), point 4's class rule sentence and its entry "E12's
increment 3" (after increment 2's), point 5's first sentence and its paragraph (at the point's
end), point 6's block (after the quests'); ADR-0017 point 2's block (after E12's increment 1),
point 8's paragraph (the point's end, after E09's increment 9: the point runs by epic), point
10's paragraph (after the quests'); a history line each, naming the tasks that build it and the
audit (T35) that rewrites it as built; the index's status (ADV-Q75) and Read-when cells. **The
glossary:** Eye of the Magi, Hut of the Magi, Cover of Darkness (the object), Visions (its
reach, the seers), Disguise, View Earth and View Air (the world view), quick view; Day spells and
Scenery amended. **`docs/06-security.md`:** the section "The information objects and the four
spells (E12 increment 3)" (§50), "to be built by T24 to T34". The drafts deleted (the lane's
paths, hence `cross-lane` as T13); the design note's Part F names them as applied. **Verify:**
docs only: `check-docs`, `doc-drift`.

### T23, the two quirk flags (2026-12-14, `shared/e12-t23`, `cross-lane`)

Stacked on T22's `shared/e12-t22` (#1650), in the same session; the user's consent: the cut's
`cross-lane` (§51, as T13b). Baseline: CI green on `master` 1a3b0f1.

**Built:** (1) the core's registry: `quirk.adventure.visions_popup_no_easy_raise`,
`QuirkFlag(90)` (`VISIONS_POPUP_NO_EASY_RAISE`, `ADV-QUIRK-82`, A-70, decision 17) and
`quirk.adventure.disguise_to_allies`, `QuirkFlag(91)` (`DISGUISE_TO_ALLIES`, `ADV-QUIRK-83`, D-97,
decision 16); 92 positions; on in `faithful`, off in `strict-fixed` (`h3-harvest`'s profile text
and `packs/base/core.toml`'s two profiles, their comments `ADV-QUIRK-81 to ADV-QUIRK-83`); no code
reads them before T31 and T33. (2) The re-hash (no encoding change, v55 kept): `faithful` (the SoD
set) `0x068bfd0b307f4466` → `0xd0974f1504391ae2`, read from a recorded header (`h3 adventure run
--record`; `verify` names no value); `strict-fixed` (`0x7b729c1a534c272b`), the synthetic pack's,
the adventure part's and the town part's unchanged. The 173 `faithful` adventure replays'
`ruleset_hash` patched; `h3 adventure verify` passes all 180 (the three shipped maps' with the
original data). Both bots' records regenerated (`h3 ai eval`, report-v1 and neutral-v1): only
`engine.core` moved. `h3-server`'s record pin. (3) Tests: the registry's
`registry_lookup_and_bitset` and the retired positions' test (92). (4) The ledger rows
`ADV-QUIRK-82` and `-83` (`fix-optional`; their regression tests T31's and T33's).

**Docs:** the battle, ai and server lanes told (their inboxes: their paths changed), the town
lane (its HANDOFF quotes the old hash). Versions: the quirk registry 92 positions; no lane
version. **Verify:** scoped, with original data: every step passes but `check-lane` (by design;
`check-lane --cross-lane` passes) and coverage (`master`'s 4 regions, `setup.rs` line 968, the inbox
note); `cargo check --workspace --all-targets`, and `h3-content`'s, `h3-harvest`'s and `h3-server`'s
tests pass.

### T24a, the information objects' kinds (2026-12-14, `adventure/e12-t24a`, `cross-lane`)

T24 cut in two by the user at its start (E12 decision 67): the kinds now, so that every replay
and report moves once; the Eye's and the Hut's visits in T24b. The user's consent to the
`cross-lane` path (the ai lane's class match). Baseline: CI green on `master` 367edcb (#1655; the
setup's local baseline stopped). Staged at the start: the four LODs, both executables, the DLLs,
both `.snd`, the videos, `maps.tar`, `extracted.tar`, the 40 MP3s.

**Built** (ADV-INF-012; design note §36): `ObjectKind::EyeOfTheMagi` (tag 57, no parameter),
`HutOfTheMagi { radius }` (58) and `CoverOfDarkness { radius }` (59), each required entered and
not from above (one refusal reason for the three), a radius of 0 refused (`radius_of`, shared with
the observatory's `RevealArea`); no effect yet, so a step onto one is refused as an unbuilt
visit's until T24b (the Eye, the Hut) and T25 (the Cover); no map holds one before T27. The pack
adapter's keys `eye_of_the_magi = {}`, `hut_of_the_magi = { radius }`, `cover_of_darkness = {
radius }`; `base:eye_of_the_magi`, `base:hut_of_the_magi` (10), `base:cover_of_darkness` (20) the
last three of base's types (the others keep their handles). Adventure part v34; the content hash
`0x348bb4f3651f282d` → `0x510d7f6f3f3e720c`. The computer's class match (`h3_game::computer::
objects`, `cross-lane`) names the three `Class::Other` until T26.

**Tests:** `ruleset/tests/information.rs` (the kinds, no effect, the three refused footprints, a
radius of 0 refused and 255 kept, the hash by kind and radius), `h3-pack-adventure`'s base types
(the three; the Obelisk's, the Sign's, the Sanctuary's and the quests' places moved three; the type
count).

**Replays and reports** (`homm3-rerecord-replays`): the 180 adventure replays re-recorded from
their own commands (a scratch script, as T14a's): `adventure_ruleset_hash` in all, and where AB's
and SoD's type ids moved after the new base types the checkpoints and final hashes of 48; nothing
else; all verify (the three shipped maps' with the original data). Both bots' records: only
`engine.adventure`. No other pin of a moved hash (the server's tests read the files).

`h3-map`'s typed classes' test leaves the three out until T27 (its count of base types without a
class 82 + 2 + 2 + 3).

**Docs:** ADV-INF-012 in the catalog; decision 67 in the epic; the ai lane told (its inbox: the
match arm, the reports). **Verify:** scoped, with original data: every step passes but `check-lane`
(by design; `check-lane --cross-lane` passes) and coverage (`master`'s 4 regions, `setup.rs` line
968); `bench-check` within its gate (no hot path touched); `cargo check --workspace --all-targets`.

### T24b, the Eye's and the Hut's visits (2026-12-14, `adventure/e12-t24b`, stacked on T24a)

The second half of T24 (decision 67), in the same session; written in a worktree while T24a's
verify ran, then moved onto T24a's branch. No version, no replay moves: no map holds either kind
before T27.

**Built:** (1) The Eye of the Magi (ADV-INF-001, design note §37): its kind's effect the Sign's,
`Effect::Message(false)`: every visit, a revisit too, `MessageRead` with the Eye's type to the
visitor's owner alone, nothing else; entered, so a step onto it ends the move; a computer's hero
told as a human's. Status `verified` (the reading and batch MOB-1's row 3). (2) The Hut of the
Magi (ADV-INF-002, §38): `Effect::RevealEyes(radius)` and `state/information.rs`:
`AdventureState::magi_eyes` (public: the static map's Eyes still on the map by their entrances, in
object order, found by a scan at each call, no list kept) and `visit_hut_of_the_magi`: each Eye's
disk (ADV-FOG-002) into the visitor's team's layer, then one `TilesRevealed` of the Hut's type to
the visitor's owner alone with the tiles the team had not explored (0 with no Eye or nothing new,
the event still told; decision 60). The step's own scouting comes before the visit, so the count
leaves out what the step revealed.

**Tests:** `state/tests/information.rs` (a two-level map of three players, red and blue one team:
the layer gains exactly the disks against an oracle of the disk test, the step's scouting taken
from a twin map without an Eye; the count; the ally's layer the same, the enemy's unchanged and
told nothing; a revisit's 0; a Hut without an Eye; a computer's visit as a human's; `magi_eyes` in
object order and without a removed Eye; the Eye's step, route, event to the owner alone, a
revisit, a computer's visit); `ruleset/tests/information.rs`'s kinds test with the effects.

**Docs:** ADV-INF-001, -002 in the catalog; the map-client lane told the Hut's tour (its inbox,
decision 60). **Verify:** scoped, with original data: every step passes but `check-lane` (T24a's
`cross-lane` path; `--cross-lane` passes) and coverage (`master`'s 4 regions); `bench-check`
within its gate.

### T25, the Cover's visit (2026-12-14, `adventure/e12-t25`, `cross-lane` town)

Decision 59's shape, the user's consent for the town lane's files given at ADV-Q75. No version, no
replay moves: no map holds a Cover before T27.

**Built:** (1) The visit (ADV-INF-003, design note §39): the kind's effect `Effect::Hide(radius)`,
in the Sign's arm of `AdventureState::visit`: `MessageRead` with the Cover's type to the visitor's
owner alone (ADVEVENT 31 by the type), then the new `AdventureOutcome::cover: Option<(Pos, u8)>`
(the visited tile, the radius); entered, so a step onto it ends the move; every visit, a revisit and
a computer's alike. (2) The game's hide: `settle_outcome` (a held visit's after its guard's battle
too, `Rest::Visit`) calls the new public `AdventureState::hide_visited((core, part), heroes,
(player, at, radius), reveals, sink)` with every town's sight from `town::cover::reveals` (split out
of `covers`, which keeps its `None`). (3) One body (decision 59): `hide_around`, moved out of
`hide_covered` into `state/information.rs`: each disk hidden from every team but its keeper's,
`reveal_all_owned` once, `TilesHidden` to each losing team in team order; `hide_covered` hands it
its towns' disks (its early return kept), `hide_visited` one disk kept by the visitor's team.
`explored_layers` went (no other caller). (4) §40's docs: `TilesHidden`, `AdventureReveal::lost`,
`LostSight`, `GameReveal::lost_garrisons` name the visit beside the day's; ADR-0016 point 5 was
T22's.

**Tests:** `h3-adventure`'s `state/tests/information.rs` (the step, the route, the message to the
owner alone, the outcome's disk, a revisit, a computer's visit; `hide_visited` on three players:
the enemy's disk lost but its hero's re-reveal, nothing underground, the visitor's team untouched
and untold, a second visit nothing, the ally pair told once; the property over random visits,
§52: random heroes' places, team layouts, explored tiles, disk and visitor, 64 cases); `h3-game`'s `tests/information.rs` (a guarded
Cover hides after the guard's battle, told to the losing team alone after the battle's end and the
message; the Hut's reveal names the Eye's disk and its objects to the visitor's ally, §40) on a
24 × 4 map, the test pack's three types (radius 2); `town/tests/cover.rs` (`cross-lane`: a visited
Cover with the Lookout Tower's 20 through the game, red's lost hero, objects and map garrison in the
reveal, blue untouched). `ruleset/tests/information.rs`' kinds test: the Cover's effect.

**Docs:** ADV-INF-003 in the catalog (`implemented`), TWN-COV-001's note; the town lane's inbox
(its files) and the map-client lane's (ADVEVENT 31, `TilesHidden` inside a move); T26 and T27
queued, T27 with T25's hazard (the plans' oracles and a move that hides). **Verify:** scoped, with
original data: every step passes but `check-lane` (`--cross-lane` passes) and coverage (`master`'s 4
regions, `setup.rs` 968); clippy's `type_complexity` on `hide_around`'s disks met by the alias
`Disk`; `bench-check` within its gate (the workloads read, `random-play-banks-36`, `-bonuses-36`,
`-duel-36`, within ±0.2 %);
`cargo check --workspace --all-targets` clean (the outcome's new field). The setup's baseline:
its test step passed, stopped in coverage (`master`'s CI on 9933b18 red only from `h3-server`'s
flaky `host_map_kept`, the server lane told).


### T26, the computer's values (2026-12-15, `adventure/e12-t26`, `cross-lane` ai)

Decision 7's `cross-lane` in the ai lane's `h3_game::computer`; design note §41. No version, no
replay or bot table moves: no shipped map holds the three objects before T27's import, and the
Eye value was already the record's i32 in the memory's encoding.

**Built:** (1) The Eye value (CPU-STA-001): `vision::eyes(state, rules, player, flag, lifted)`,
the scouting value of radius 10 (CPU-OBJ-012) summed in 32 bits wrapping over
`AdventureState::magi_eyes`, with the flag and a sum above 0, 1 000 000. `start::recorded` takes
the turn's flag (`turn.flag` from the fold; the tests' `record` and the defence tests pass it
clear) and writes `record.eyes` first. *Reading (refines §41):* `ai_eyes_value` 0x429910, read
whole, compares the tile's class as stored (0x4299C8) with 27, so an Eye whose entrance a hero
stands on (the class 34 there; `hero_hide` 0x4D76E0 restores the one under it) is left out; at the
turn start no hero is lifted, at the refresh the walking hero is (CPU-PLN-006: lifted through its
planning and walk), so `lifted` names it. (2) The refresh (CPU-WLK-009, `Walk::reveal`): the value
with the flag clear and the walk's hero lifted. (3) The Hut's visit (CPU-WLK-003, `walk::visit`):
after the visit's bookkeeping and the Obelisk refresh, a class 37 under the hero
(`objects::beneath`, as `tile_object_class` 0x4FCBD0 with `tile_entrance_test` 0x4FCC80 at
0x42FE88..0x42FEA9) zeroes `record.eyes`. (4) `Class::CoverOfDarkness` (15), `EyeOfTheMagi`
(27), `HutOfTheMagi` (37) in `Class::of`; `visits::hut` the record's Eye value (CPU-OBJ-016 new,
0x528F38), the other two the switch's default 0; the scouting table (15 → 1, 37 → 200, 27 none)
and the claims' `number_of` (15 and 27 below 37, claimed under AI-QUIRK-1's slip; 37 listed) read
them by their default arms (`plan/reach.rs` in its doc only). `AI-STUB-10` and `AI-STUB-20`
lifted and closed (their markers and registry entries gone).

**Tests:** `objects/tests.rs` (the classes and their numbers; the Eye value with two Eyes, one
circle partly explored, a Hut or a Cover in both circles counted by its class, 200 − 1 each; the
flag's 1 000 000, 0 without an Eye flag or not; a standing hero hides its Eye unless lifted; the
start's record with and without the flag; the Hut's value the record's, the Eye's and the Cover's
0); `plan/tests.rs` (the three numbers and their claims both ways); `walk/tests.rs` (the refresh
with an Eye: its circle's sum, not 1 000 000; a Hut's visit zeroes, another keeps).

**Docs:** CPU-OBJ-016 new; CPU-STA-001, CPU-WLK-003, CPU-WLK-009, CPU-OBJ-012 amended (rows and
refs); `docs/exe/map.toml`'s `ai_eyes_value` (the stored class, the flag's test); §41's "as
built" line; the ai lane's inbox. **Measured** (`computer-turns-towns-36`, once, after the first
build): `master` e55ab16 23 608 220 792 Ir, the branch 23 616 459 148 (+0.035 %; both +0.8 % on
the file's baseline, `master`'s own drift since T5g, not this task's to re-baseline):
`vision::eyes` 49 258 Ir in all, `walk::visit` +104 100, the rest inlining.
**Verify:** scoped, with original data (re-run after a VM restart: bench-check, doc-drift and
original-data alone): every step passes but `check-lane` (by design; `--cross-lane` passes) and
coverage (`master`'s 4 regions, `setup.rs` 968); `bench-check` within its gate on every adventure
workload; `cargo check --workspace --all-targets` clean.

### T27a, the import (2026-12-15, `adventure/e12-t27a`)

T27 cut in two by the user (decision 68): T27a the oracles, the import and the reports; T27b the
map `e12-magi-36` and its goldens. No part or state version moves; map import **v40**.

**T25's hazard first:** `h3-map`'s plans now meet the Cover (the writer's plain objects and the
shipped maps hold it typed), whose visit hides tiles from every team but the visitor's inside a
move or a held visit (`TilesHidden`). `play.rs`' `check_isolation`: another player's explored
tiles may shrink by the count it is told when a `TilesHidden` reaches it (the same check as the
day's Cover, `lost == hidden`). `view.rs`' property: its two same-day arms (nothing told; a held
reveal) now require `hidden == 0`, so a move's hide takes the third arm (`grown || hidden > 0`);
the exact count of lost tiles against `TilesHidden` was already checked for every command.

**Built:** `codes::object_type`: 15 → `base:cover_of_darkness`, 27 → `base:eye_of_the_magi`,
37 → `base:hut_of_the_magi`, each `by_subclass` at subclass 0 alone (a subclass past 0 is
`ImportError::Subclass`; none shipped, no quirk), no body (`// rule: ADV-INF-012`).
`LISTED_BLOCKERS` and its test outcome gone; `untyped` keeps the scenery and refuses the rest
(`ADV-STUB-24` closed). `MAP_IMPORT_VERSION` 40. The writer's `PLAIN_OBJECTS` takes 15 (63
classes; 27 and 37 since T10). The census (`h3-map`'s `original_data`): the outcome "listed" gone
(six outcomes: typed 127 classes and 99 891 objects, scenery 37 and 278 559, heroes 2 and 284,
boats 1 and 118, the Grail 1 and 21, any other 0); the three classes typed, with the maps holding
each, exactly the survey's §2.3: 105 Covers on 50 maps, 173 Eyes on 46, 106 Huts on 44.

**Tests:** `import.rs`' typed classes (three more cases; the excluded kinds' count 82 + 2 + 2),
the subclass 1 refused for 15, 27, 37, the class rule's outcome 5 (the three typed, none
scenery). All `h3-map` tests pass with the Cover reachable in the plans.

**Replays and reports:** every golden's `import_version` 39 → 40 (180 files). Two shipped maps'
goldens moved their hashes because the maps hold the objects, now typed (the object types are in
the state hash): `original/pirates-s1` and `original/knee-deep-in-the-dead-s1`, re-recorded from
their own commands (only checkpoints and the final hash moved; `judgement-day-s1` holds none).
§49's "a shipped map's replay moves only if a hero stepped onto one" missed this. The bots'
reports (`report-v1`, `neutral-v1`) regenerated: no change (battle games only, no map, the part
unchanged), against §49's "the bots' reports move at T27". All 180 goldens verify.

**Verify:** scoped, with original data: every step passes but coverage (`master`'s 4 regions,
`setup.rs` 968); the first test step met a sixth latent seed of `master` in `end.rs`' property (a
take-over after the first check ran a check; fails identically on 65b99d5, the plans hold none
of T27a's classes: the lane's inbox), its re-run with fresh seeds passed both crates;
`bench-check` within its gate. `h3-cli`, `h3-files` and `h3-sim`'s tests pass.

### T27b, the map `e12-magi-36` and its goldens (2026-12-15, `adventure/e12-t27b`, `cross-lane` server)

The user took T27b whole with `cross-lane` server (the golden counts). Baseline: `master` 1b4ca9e
(CI green on 0919a50, T27a's merge; 1b4ca9e only the map client's, its Clients green); the setup's
full baseline stopped. No version moves.

**The map** (`h3-map`'s `tests/magi_map.rs`, `fixtures/maps/e12-magi-36.h3m`, design note §49):
SoD, 36 × 36 of grass over subterranean ground; three teams (Red and Blue, Tan, Green; all human,
no towns); Red's Orrin (4, 4), Blue's Adela (14, 12), Tan's Rashka (18, 12, four tiles east of
Adela: each team sees the other's hero at the start), Green's Alamar (30, 24); none of the four
types has Scouting (radius 5). The Hut of the Magi on (8, 4) and the Cover of Darkness on (8, 2),
each entered on its anchor's west neighbour (the mask blocks it; the hero stands on it, as the
Seer's Hut's); Eyes on (4, 8) (inside Orrin's start disk) and (30, 30), and underground on
(20, 8). The original's three templates from `Objects.txt` (`AVXeyem0`, `AVXhutm0`, `AVXcovr0`).
An Eye is refused from above (`FromAbove`, the template's entry mask): the replay enters it from
the west.

**The goldens** (recorded with `h3 adventure run --map fixtures/maps/e12-magi-36.h3m --seed 1
--script`; `magi_map.rs`' three play tests replay each command list with its events):
`magi-eye-s1` (Orrin onto the Eye, `MessageRead` to Red alone, again at a revisit, the revisit
changing nothing), `magi-hut-s1` (Orrin onto the Hut: Red's team, Blue's too, gains exactly the
three disks of 10 beyond what the walk revealed, one `TilesRevealed` with that count to Red alone;
Tan and Green unchanged; a revisit tells 0), `magi-cover-s1` (day 1 Rashka walks east to (27, 12)
in two legs; day 2 Orrin onto the Cover: Tan's explored tiles lose the disk of 20 around (7, 2) but
Rashka's own disk, one `TilesHidden` with that count to Tan alone; Red's team and Green lose
nothing; `h3_game::reveal` names Adela in Tan's `lost.heroes`, nothing in Blue's). Each ends with
Red's End Turn.

**Counts** (`cross-lane` server, the user's consent; its inbox told): `h3-protocol`'s
`tests/game_fold.rs` `golden` and `tests/game_session.rs` `restores`, `h3-server`'s
`tests/record.rs`: 177 → 180.

*For T34:* the spells' goldens need casters with the four spells (and targets: an enemy hero to
glance at, a monster, piles and artifacts for the world views); T34 adds them by rewriting the
map, which moves the map's hash: re-record these three goldens from their commands then.

### T28a, the four bindings and the env's ten casts (2026-12-15, `adventure/e12-t28a`, `cross-lane` ai, town)

T28 cut in two by the user (decision 69); T28a with `cross-lane` ai (`h3-sim`'s encoding,
decision 63; the computer's test fixtures; the bots' tables) and, asked during the task, town
(one line: `town/tests/travel.rs`' `SpellParams` literal gains `visions_min_radius`). Baseline: `master` d89d94b (CI green
on 60c9b42, running on d89d94b; the setup's full baseline lost to a VM restart). Versions:
adventure part v34 → **v35**, the env's action encoding v30 → **v31**; the part's content hash
`0x510d7f6f3f3e720c` → `0x809c12f5d665748d`.

**The bindings** (§42): `AdventureSpell` gains `Visions`, `ViewEarth`, `Disguise`, `ViewAir`
(keys `visions`, `view_earth`, `disguise`, `view_air`; codes 6 to 9, declared and in `ALL` after
`TownPortal`, so the first six keep theirs); none targets (`targets_at` false, `untargeted` true);
Visions alone reads `[params.spells]`. The base pack binds the core's `visions`, `view_earth`,
`disguise`, `view_air`; the part lists them in the core's spell order (2 to 5, between Scuttle
Boat and Fly).

**The data** (§43, decision 20): `SpellParams::visions_min_radius` (required in the block, as its
other fields; the base pack's 3), `AdventurePack::visions` from the packs' `[adventure_visions]
creatures` (AB's `rogue`), compiled into `AdventureRuleset::visions_creatures` in handle order
(`compile_visions`: each a creature of the pack's closure, named once in the part, else
`InvalidParams("a Visions creature is named twice")`); `check_spells` refuses creatures without a
Visions binding (`AdventureCompileError::VisionsUnbound`). Hashed in `hash_spells`: the radius
after the most boats, then the creatures (their number, then each). The town part's Visions
fields stay until T29 (decision 64).

**The refusal** (`ADV-STUB-19`, narrowed by T28b, closed by T34): `AdventureSpell::cast_on_map`
(false for the four) keeps them out of the part's `cast_sources` and `target_sources` and makes
`GameState::check_cast` refuse them `NotOnMap` after the hero's own tests (the spell known), so
`legal_commands` and the listing's hot path are unchanged. The adventure's own `check_cast`
accepts the four on land and afloat at any mastery (the final rule, §42); its `apply_cast` changes
nothing for them yet (Visions' and Disguise's levels: T28b; the views are the game's, §48).

**The env** (decision 63): `CAST_SPELLS` follows `ALL` 6 → 10, every entry from `TOWN_MARKET` on
moves by 32 (`ENTRY_COUNT` 225 → 257); the module doc's version 31 paragraph; the casts test's
heroes know the ten (the four's entries never legal: the game does not list them). `cargo test -p
h3-sim` passes (164).

**Tests:** `ruleset/tests/spells.rs` (the ten keys, codes and targets; `cast_on_map`; the four
bound, out of both sources; the creatures in handle order; named twice in one pack and across
two, unbound, unknown, outside the closure; Visions without the block; the hash by radius,
creatures and the three other codes), `state/tests/boat_spells.rs` (the four accepted on land and
afloat at every mastery, nothing changed or drawn or told), `h3-game`'s
`the_information_spells_are_bound_but_refused_and_not_listed`, `h3-pack-adventure`'s base and AB
packs (the ten bindings, the Rogue, the syntax).

**Replays and reports:** every golden's `adventure_ruleset_hash` line patched (183 files, the
three shipped maps' included), all verified with no checkpoint or final hash moved (the part's
hash is not in the state hash); the bots' two tables regenerated, only `engine.adventure` moved.
`random-play-spells-36` once: 5 375 612 523 Ir against `master`'s 5 374 163 388 in
`target/wt-master` (+0.03 %; both about +0.8 % over the stored baseline, `master`'s own drift
since #1628): the four are never listed, so the hot path keeps its work.

*For T29:* §43's `pub struct Reach` needs another name: `h3_adventure::Reach` is the pathfinding's
(`reach.rs`), re-exported at the crate's root.

### T28b, the day levels (2026-12-15, `adventure/e12-t28b`, `cross-lane` server)

T28's second half (decision 69), taken whole (the engine's struct change already touches the
protocol's mapping, so no seam saved the `cross-lane`). Baseline: `master` 0dcbeaa (CI green on
it; the sandbox's full baseline stopped in its test step). Versions: adventure state hash v35 →
**v36**, `h3-protocol` v141 → **v142** (the town lane's #1687 took v141 during the session).

**The state** (§42): `DaySpells` gains `visions` and `disguise` (`Option<u8>`, after `doors`),
hashed after the door's casts as Fly's level (0, or 1 and the level); `NONE` with both none. The
block keeps its shape: `clear_day_spells` drops it at the new day, `board_day_spells` clears Fly
and Water Walk only (`..spells` keeps the rest). `OwnHeroes::tell`'s diff tells a change as
`DaySpellsChanged` with no change of its own.

**The casts:** `apply_cast` sets `spells.visions` or `spells.disguise` to the mastery, then
`set_day_spells`; View Earth and View Air change nothing (`// stub: ADV-STUB-19`). The adventure's
`check_cast` unchanged (the four accepted on land and afloat; no recast refused).
`AdventureSpell::cast_on_map` false for View Earth and View Air alone: the game's `check_cast`
refuses those two `NotOnMap`, and the part's `cast_sources` take Visions and Disguise (the listing
names their casts without a target; `target_sources` unchanged). `ADV-STUB-19` narrowed in
`docs/stubs.toml` (closed by T34).

**The wire:** `wire::game::DaySpells::visions`, `disguise`; `map/game/event.rs`' `day_spells`
maps both; the fold is the struct's. `PROTOCOL_VERSION` 142 with its paragraph. No literal of the
old number elsewhere (grep of `clients/`, `h3-server`, `h3-cli`, `python/`).

**Tests:** `state/tests/spells.rs`'s
`visions_and_disguise_set_their_levels_at_the_mastery_and_a_recast_overwrites` (each level at its
mastery apart from the other's and Fly's, lower recasts taken, the event to the owner alone, the
own view, six hashes apart, the new day); the boarding test keeps both levels; `boat_spells.rs`
(the four on land and afloat: Visions and Disguise set their levels, a lower recast overwriting,
the views nothing, no draw, no event); `ruleset/tests/spells.rs` (`cast_on_map`, the listing's
sources); `h3-game`'s `visions_and_disguise_are_cast_and_listed_and_the_views_refused` (listed, a
target refused, the level and the cost, the event last to the owner; the views refused and
unlisted); `h3-protocol`'s `game_event.rs`, `game.rs` (both levels mapped), `game_fold.rs`
(folded). `cargo test -p h3-protocol --lib` (283), `-p
h3-server --lib -- tests::record`, `-p h3-sim` (164) pass.

**Bench** (the listing, against `master` 0dcbeaa in the same tree before the branch):
`legal-heroes-36` 87 861 833 Ir against 87 658 869 (+0.23 %: one `Vec<SpellId>` collect +209 444,
the two more cast sources; no other function moved), `random-play-spells-36` 5 375 767 417 against
5 375 505 050 (+0.005 %). Both inside the gate; not re-baselined. The scoped verify's
bench-check then failed two random workloads whose games now draw the two casts (the TRAPS entry on
a newly listed command): `day-start-guild-36` +10.63 % on `master`'s 1 323 705 (its day starts now
run the Necropolis Cover's hide, `hide_around`, `fog::reveal`, `BitGrid::set_run`, which `master`'s
did not reach) and `random-play-trades-36` −5.08 % on 4 736 354 821 (fewer reach searches), both
measured in `target/wt-master` and compared per function: the games' course, not the code.
Re-baselined at 1 464 350 and 4 495 958 127 with the reason in their descriptions.

**Replays and reports:** the 183 goldens re-recorded from their own commands (the scratch script,
`h3 adventure run --script` with each header's map, profile, difficulty, seed, checkpoint period
and `endless`): only `adventure_state_hash_version`, the final hashes and, in 150, the checkpoints
moved; all verify (the three shipped maps' with the original data). `h3-server`'s `tests/record.rs`
pins of `army-dialog-s1` re-pinned. The bots' two tables unchanged. After `master`'s #1688 (merged
in) the Clients workflow failed on the map-client lane's new pin of its town game's final hash
(`h3-map-client`'s `script/tests.rs`): re-pinned at `0x4cca_9feb_9f31_1c8d`, and Judgement Day's
game (run only with the installation, so CI never sees it) at `0xc41d_50f5_3810_521c`, both from
the scripts' replays, counts unchanged (`cross-lane` map-client, its inbox told; the trap in
`TRAPS.md`). `cargo test --manifest-path clients/Cargo.toml -p h3-map-client --lib` passes (162).

*For the map-client lane:* GENRLTXT 66 at Visions' and Disguise's casts (its inbox).

### T29a, Visions' reach: the model (2026-12-15, `adventure/e12-t29a`)

T29 cut in two by the user at its start (decision 70): the model now, the switch and the leave
(`cross-lane` town) as T29b. Baseline: `master` 8f35677 (#1692, T28b, merged before the session;
CI's run on it stood for the sandbox's full baseline, stopped at once). No version, no golden,
no bot table moved; not `cross-lane`.

**The adventure** (§43): `h3-adventure/src/visions.rs`, a module of its own (*agent's call*: a
method of `AdventureState` lands in the `state` codegen unit beside the reach loops, the lane's
trap). **`VisionsReach { pos, level, square }`** (§43's `Reach` renamed: `h3_adventure::Reach` is
the pathfinding's), re-exported at the crate root; **`VisionsReach::level_of(state, part, hero)`**
(the day's level, `DaySpells::visions`, raised to Expert by a stack of
`AdventureRuleset::visions_creatures`: `Option::max`, `None` below every level);
**`VisionsReach::of((core, part), state, heroes, hero)`** (none without a level; the effect of the
core spell bound to `AdventureSpell::Visions` at the level, times `h3_heroes::power` of the store's
details, 0 without them, at least `[params.spells]`' `visions_min_radius`; the chain of
combinators leaves no unreachable region: a part that gives a level binds Visions and gives the
parameters); **`VisionsReach::holds(at)`** (on the hero's map level, dx² + dy² strictly below the
square). The design's `AdventureState::visions_level` and `visions_reach` (`state/information.rs`)
are these; ADR-0017 still names the designed ones (T35 rewrites it as built).

**The game:** `h3-game/src/visions.rs`, **`pub mod visions`** (*agent's call*: nothing in the crate
reads it before T29b, and the lints refuse dead code): **`seers(state, rules, viewer)`** (the
viewer's own heroes on the map with a reach, in the heroes' order, from the game's store) and
**`best(seers, at)`** (the highest level among the reaches that hold `at`). `town::view::visions`
and `in_visions` stay the popups' until T29b.

**Tests:** `h3-adventure`'s `visions/tests.rs` (the level by the cast, 0 included, and by the
wolf as the Rogue with or without a cast; the radius at each level for Power 2 and 5, a larger
least radius, a hero without details; the tiles held strictly, either side, the other level, a
square of 0); `h3-game`'s `tests/visions.rs` (red's seers after a cast at None equal the
adventure's reach, blue's none; `best` over three overlapping reaches, the other level, none).
`casts.rs`' `cast_rules_with`, `game` and `cast` made `pub(super)` for it. ADV-INF-005 in the
catalog (`implemented`).

**Checks:** the scoped verify with original data: all pass (bench-check included: the new module
leaves the reach loops' workloads inside the gate) but coverage, `master`'s 4 regions
(`h3-game`'s `setup.rs` line 968); none in the new code. CI green on `master` 8f35677.

### T29b, Visions' reach: the switch and the leave (2026-12-15, `adventure/e12-t29b`)

Decisions 20, 64 and 70; increment 3's design note §43 (the town part's leave) and §47 (the
levels). `cross-lane` town (decision 64) and battle (`h3-harvest`, asked at the start: the
user's consent, "same pull request"): the base and AB `towns.toml` are the harvester's, and the
local original-data step re-harvests and compares.

**The switch:** `h3_game::visions::top(seers, at)` (`pub(crate)`, beside `best`: `best == Some(3)`,
the level named once); `town::view`'s and `garrisons.rs`' `Seer` keep `Option<Vec<VisionsReach>>`
from `visions::seers` (computed once per viewer, only when a view needs it, as before) and ask
`top` from the entrance. `town::view::visions` and `in_visions` gone. An Expert cast now reaches
towns and map garrisons; a Basic or Advanced one holds tiles but shows nothing more; the Rogue's
reach is unchanged in the original packs (Visions' effect at Expert 3 × Power, at least 3, as the
town part's factor and least radius were).

**The leave:** `TownParams::visions_factor`, `visions_min_radius`, `visions_creatures`,
`TownParamsDef`'s two, `TownPack::visions`, the compile's loop and its "named twice" refusal,
`MissingParams` for Visions creatures alone; the hash (town part **v15**,
`TOWN_RULESET_HASH_VERSION`; its pins in `ruleset/tests.rs` re-pinned); `h3-pack-towns`' reader
(`[town_visions]` and the two params now refused as unknown); `packs/base`, `ab`, `synthetic`,
`synthetic-ext` `towns.toml`. `h3-harvest`: `Towns::visions` and `TownVisions`, the gap-fill's
`[towns.visions]` and its source `exe-town-visions` (an unused source is refused), `towns.rs`'
`visions` and the AB pack's description line; a re-harvest from the installation matches the
committed `towns.toml` byte for byte. The synthetic packs' factor 2 and least 4 were not moved to
their adventure part: no test needs them (the queue's "where a test needs them"; their adventure
packs bind no spell). The goldens' `town_ruleset_hash` 0xed238c762afb4af9 → **0xfb958b4a7a88cfd7**
(183 headers; `h3 adventure verify` passes every one, no checkpoint moved).

**Tests:** `town/tests/view.rs`' `visions_rules(expert, least)` binds Visions on the adventure part
(a core spell `t:sight` of effects 1, 1, 2, `expert`; `[params.spells]`' `visions_min_radius`; the
gog as `pack.visions`): the five Visions cases' outcomes unchanged; the `in_visions` case gone
(`VisionsReach::holds`, T29a's tests). `tests/visions.rs`: `top` over levels 0 to 3, a mix, out of
reach, the other level, none; a real cast beside blue's map garrison (`t:summon` bound to Visions;
`casts.rs`' `ground` made `pub(super)`): at None its reach holds the entrance and the view stays at
0, on Magic Plains at Expert the top level with the counts, never the army by slot nor the flag.
`h3-map`'s property oracle of the town views (`check_town_views`) rewritten on the adventure part
(the bound spell's Expert effect, `visions_min_radius`, `visions_creatures`, the day's level 3).
`h3-towns`' and `h3-pack-towns`' Visions cases gone or moved to the Transformer's dragons (the
parameters' need); the harvester's. TWN-VEW-003 and ADV-GAR-006 amended, ADV-INF-005's "no reader".

### T30, Visions' reach told (2026-12-15, `adventure/e12-t30`)

Decision 64's model; increment 3's design note §47, "The reach told". Taken whole by the user (a
cut engine-then-server was offered); `cross-lane` town (`town/view.rs`, its tests, its trap, its
inbox note done) and server (the fold gate, the fold's comments). Baseline: `master` 2dc8704 (the
town lane's #1705; CI and Clients green on it, the setup's baseline stopped).

**The engine:** `h3_game::visions::Moved` (every hero's reach with its owner, one pass over the
heroes, `seers` now its filter) taken before `apply`'s step and again after it, in `told`, for a
sink that keeps events only. `Moved::tell`: nothing more when the two passes agree (the common
case: both empty); else, for each viewer whose reaches changed, in player order, each town (in
`TownId` order) and then each map garrison (in object order) not of its team whose top level
(`top` from the entrance) flipped: its view now, told as `Told` tells it
(`town::view::tell_views`, `garrisons::tell_views`; an unexplored one left out). **The step's own
tells kept out** (the user's choice between a watch and allowing a repeat): the step runs on
`command::Watch`, a sink that passes every event and battle on and notes each `TownChanged` and
`GarrisonChanged` with whether its level was the top one (`visions::Shown`); a flip whose last told
view has the level it has now is not told again (*agent's call*: the level, not the view). The
step's sink type is `Watch<S>` (the lane's trap). `garrisons::garrisons` renamed `indices`
(`pub(crate)`). `TWN-STUB-13` lifted: its lines in `command.rs` (`TownChanged`'s and
`GarrisonChanged`'s docs), `town/view.rs` and `garrisons.rs`; its registry entry; TWN-VEW-001's and
ADV-GAR-006's catalog lines.

**The server:** `h3-protocol`'s fold gate drops `VISIONS` from "garrisons" and "town owner facts":
it passes over the golden replays' 50 539 viewer-commands without it (the 3 viewer-commands the
stub covered are told now). `wire/game/fold.rs`' module doc and two comments. No wire type,
version or pin moved; `h3-protocol` 283 and `h3-server` 206 tests pass.

**Tests:** `town/tests/view/visions.rs` (new, a child of the town view tests: their
`visions_rules`, `seer`, `map_garrison`): a step within a gog's reach tells nothing, out of it the
town's and the garrison's lower views (the whole `TownChanged`), back the top ones (the counts, the
income); a seer lost to blue's attack (the battle played out) tells red's lower views in the
battle's last command; the dedupe as a unit test of `Moved::tell` with a noted view (at the new
level nothing more, at the old one again; another viewer's or town's note does not count; no
command both builds and moves a reach); an ally's town and garrison never (a third team keeps the
game going); a sink that keeps nothing (`RECORDS` false) is told nothing. `tests/visions.rs`: an
Expert cast tells blue's garrison's top view after the cast's events, a cast at None nothing; the
new day's clear tells the lower view in blue's end of day 1. `h3-map`'s `check_told` lost both
Visions exemptions (a view not told must equal the one before).

**Checks:** bench against `master` 2dc8704 (`target/wt-master`, `bench-check --lane adventure`):
the five `day-start-*` +0.013 to +0.045 %, the twelve `random-play-*` within ±0.006 %, every
other workload within ±0.13 % (`legal-trades-36` −0.13 %): the env's games use `NoopSink`, so
`Moved` and the watch's notes compile away. Scoped verify with original data: all pass but
`check-lane` (`--cross-lane` ok), coverage (`master`'s 4 and `garrisons::tell_views`' `if let`,
made a chain) and clippy (a test's `clone` of a `Copy` setup), both fixed and re-run.
`docs/06-security.md`'s "Visions' reach is not told yet" line is a `shared/` path: T35 rewrites it.

### T31, the monster query (2026-12-16, `adventure/e12-t31`, `cross-lane` server)

Decisions 17, 18 and 61; increment 3's design note §44; A-70, batch MOB-1's row 5. Taken whole
(the seam engine-then-wire named to the user, not needed: the server forwards queries untouched).
Baseline: `master` 8213ccd (#1709, T30; CI and Clients green on it; the setup verified it, light
gates only).

**The engine:** `h3_adventure::AdventureState::monster_glance((core, part, heroes), viewer, (hero,
at))` in `state/monsters.rs` beside the visit's `answer_to`: the hero `viewer`'s on the map; the
object a step onto `at` meets (`tile_index`) a monster (`wanderer`: its count as it stands); seen
as the observation shows a monster (a tile of it explored or on the fringe, `fog::on_fringe`: E08
decision 40, so a fringe monster is shown in either profile); `VisionsReach::of(..).holds(at)`;
then the visit's `Temper::new(..).first()` mapped (`Pursue` → `Flee`), the price `join_price`'s
amount (0 when the creature costs none of the price resource). `Temper::new` takes the Easy raise
as a flag (`easy_raise`; the visit passes `difficulty == 0`, the query that and not
`VISIONS_POPUP_NO_EASY_RAISE`): the quirk read where the other adventure quirks are, in the
adventure (*agent's call*). The types `MonsterGlance { count, answer }` and `GlanceAnswer { Fight,
Flee, Join, JoinForGold { price } }` live in `h3_adventure` beside it and `h3_game` re-exports them
(the design note's `h3_game::` names hold; *agent's call*). `h3_game::monster_glance(state, rules,
actor, (hero, at))` in `legal.rs` beside `legal_route`: a player actor, else none; no turn or
decision check (a look). The test pack's `faithful` lists `ADV-QUIRK-82`'s flag (`testing.rs`).

**The wire** (`cross-lane` server): `GameQuery::Monster { hero, at }` answered by
`GameAnswer::Monster { hero, at, glance: Option<MonsterGlance> }` (`wire::game::MonsterGlance`,
`GlanceAnswer`; `map::game::glance`); protocol **v144**. Not recorded (queries are not), so no fold
or golden moved.

**Tests:** `h3-adventure`'s `state/tests/glance.rs` (new; `answers.rs`' fixtures `pub(super)`, its
core edit now `priced`): each level 0 to 3 by a cast and the wolf as the Rogue without one, none
without; radius 3 strictly, either side, and the other level (explored by hand); a monster unseen
(Power 10, radius 30), on the fringe, explored; another viewer, a hero not on the map, no monster,
off the map; each answer against the visit's offer on Normal (fight, join, flee, never flees,
insulted, for 200 gold); the count and price as a battle left it (4 pikemen, 80 gold) and a
gnoll's price 0; Easy both ways (MOB-1-5's case: the popup's fight where the visit joins, for gold
where it joins). `h3-game`'s `tests/visions.rs`: through a cast of `t:summon` bound to Visions, the
four gogs (no AI value: St 11) would flee; none before the cast, for the system, blue by red's hero
and blue's own hero; the state's hash unchanged; still answered in blue's turn. `h3-protocol`'s
`tests/game_query.rs`: the mapping of each answer; at the start of the 180 golden replays every
hero's owner and another player ask about every monster by it, the wire's answer the engine's;
`tests/wire.rs`: the query and three answers (for gold, fight, none) round-trip.

**Not measured** (*agent's call*): no hot path changed (the visit's temper gets the same
comparison from its caller; the query runs on no step, legal list or observation).

### T32, the hero quick view (2026-12-16, `adventure/e12-t32`, `cross-lane` server, town, map-client)

Decisions 21, 65 and 71; increment 3's design note §45; GAM-TEM-004 amended. Taken whole by the
user (decision 71; three cuts offered). Baseline: `master` dddaeaf (#1714; the setup found its code
verified, light gates only).

**The engine** (`h3-game/src/glance.rs`, new): `HeroQuickView { level, stacks, facts, army }` and
`QuickFacts { primary, mana, morale, luck }`, public with `QUICK_TOP` (2). `quick_view` per hero
and viewer: level 0 on a tile the viewer has not explored, else 2 for the owner's team or a best
Visions level of 2 or more among the viewer's own heroes holding the tile (`visions::best`), else
1; from level 1 the stacks packed in slot order, each with its word (the monsters' words), at 2
its count too (the word kept, *agent's call*: a town garrison's top level keeps it) and the facts
(`hero_facts_of`'s primary, morale and luck, the hero's spell points; derived once per hero for
its viewers); the army by slot for the team. `HeroInfo::army` replaced by `HeroInfo::quick` (none
for the owner and a garrison hero; the meeting's ally's hero's army is its quick view's,
GAM-TEM-003 holding since the met hero is always an ally's). `observe` and `reveal` build it
through `hero_infos` (the viewer's seers once, lazily). **Told:** `GameEvent::HeroGlanced
{ player, hero, level, facts, slots }` and one `HeroStackGlanced { player, hero, stack, slot }`
per stack (*agent's call:* the design's one event as a head and its stacks, `GameEvent` being
`Copy`; a town's view's shape). `Glances::of` before a command and `tell` after (`command::told`,
`TeamArmies`' place, for a recording sink only): every viewer's views by hero id then player
(`visions::every`: every viewer's seers in one pass; `AdventureState::viewers_of`, replacing the
unused `allies_seeing`), a view told when changed, newly made or its hero told coming into the
viewer's sight during the command (`glance::Sighted`, noted by the step's `Watch` beside
`visions::Shown`: the fold remakes such a hero's info without its view). `team.rs` and
`HeroStackSeen` gone (decision 65).

**The fringe (the design's agent's call, settled by the slice at the build):** `tile_click_path`
0x40A6A8 sets its branch flag from the viewer's bit of `tile_vision_word` 0x4F79B0 (1 <<
`viewing_player`), and an unexplored tile, the fringe included, goes to `object_popup_text`
0x4137C0 before the class switch reaches `hero_popup` at 0x40A7B6: a hero drawn on the fringe under
`ADV-QUIRK-1` shows no quick view. Built as the view's level 0 (no stacks, facts or army), so a
hero passing between the fringe and an explored tile is told as any change.

**The player's world** (E31's, `state/world.rs` both crates; its rule that a change of what a
viewer may know changes it in the same change): `WorldShown::army` now gives the army the game
shows (`Option<Vec<ArmyStack>>`), from the quick view: the team's by slot as it stands, else the
stacks packed from slot 0 at their counts (level 2) or their words' least (level 1, as a map
garrison's), a fringe hero's none; the guess from the type only where the game shows nothing.
Property 1's new gap: another player's hero's facts at level 2 (derived from details the world
guesses); `tests/world.rs`' `comparable` clears them. The ai lane's inbox told.

**The wire** (`cross-lane` server): `wire::game::HeroQuickView`, `QuickFacts`; `HeroInfo::quick`
replacing `army`; `GameEvent::HeroGlanced` and `HeroStackGlanced` replacing `HeroStackSeen`; the
fold (a hero the view does not hold yet skipped: a newly explored one's view comes with its
reveal; the meeting's head and stacks and a gift's `StackChanged` into the quick view's army);
protocol **v146**. The clients' four reads of an ally's army (`h3-map-client`'s `army.rs`,
`h3-map-view`'s `hero.rs`, `creature.rs`, `town/played.rs`) moved to the quick view
(`cross-lane` map-client).

**Tests:** `h3-game`'s `tests/glance.rs` (new): level 1 packed past the empty slots with the words
at 4 and 5, 999 and 1000, none to the owner, the world's army from the view; level 2 to the team
with the counts, facts and army; the Visions levels 0 to 3 by synthetic reaches and one that
misses, the facts derived once; an Expert cast's view told after its events and the new day's
clear at level 1, a cast at None (level 0 reach) telling nothing; a step into blue's sight told
after `HeroSighted`, red's newly explored view of blue's hero told; the fringe's level 0 and its
tell once explored (a test profile with `ADV-QUIRK-1`); a sink that keeps nothing. `allies.rs`'
GAM-TEM-004 tests rewritten to the view (`run_glanced`). The shared helpers `play` and `run` drop
the glances (`unglanced`, beside `undated`: the fixture's two heroes see each other), and the
prison and four town tests (hire, learn, transform, upgrade; `cross-lane` town) likewise or with
the glance expected (`siege/ally.rs`, `upgrade/ally.rs`, `hire.rs`). `tests/observe.rs`' seed test
clears the views' stacks (a starting army's draw now shows). `h3-map`: `check_told` builds each
told view and checks every hero's view after a command (changed only as told, a newly shown one
told); the hygiene property leaves the views' stacks and facts and the glances out of its
comparison (`without_glances`, `unglanced`: the varied armies show by design); the plans' oracles
read a command's own events (`play.rs`' `unglance` after each `apply` of the loops and probes).
`h3-protocol`: the mapping both ways, the fold (head then stacks, an enemy's view replacing the
team's, an unseen hero and an own hero skipped, the engine's events projected), the meeting's
army in the quick view, every event kind (65).

**Measured** (the design's "the bench once"): `random-play-duel-36`, the branch 1 302 103 366 Ir
against `master`'s worktree 1 302 100 672 (+0.0002 %): the gated workloads step the env with a sink
that keeps nothing, so no glance is built, and none calls `observe` (the `--observe 1` variant is
wall time only); the server's recording sink builds `Glances` twice a command (every hero's
viewers, a view each), off the reach and search loops.

**Verify:** scoped with original data: all pass but `check-lane` (`--cross-lane` ok: adventure 30,
map-client 5, server 9, town 7, common 5) and coverage, whose first run found three new gaps
(fixed: a re-sighted hero's tell, now tested by a step out of blue's sight and back; `visions::
every` without an unreachable branch; the world's type guess for a fringe hero's level 0, which
also keeps a hero there from going armyless), re-run: `master`'s 4. `h3-protocol` 286, `h3-server`
206, `h3-map` (the nine plan and view tests the change first broke), the clients' `h3-map-client`
177 and `h3-map-view`'s `town_played` 17 pass; `cargo check --workspace --all-targets` and the
clients' workspace clean. CI's first run on the pull request: Clients green, its full coverage one
region in `h3-protocol`'s fold (the meeting head's `if let` on the ally's quick view, whose else no
test reaches; the lane's trap: a combinator), fixed.

### T33, Disguise on the quick view (2026-12-16, `adventure/e12-t33`, not `cross-lane`)

Decisions 16 and 62; increment 3's design note §46 (amended: the two readings, the two agent's
calls); ADV-INF-008 new, ADV-INF-007 and GAM-TEM-004 amended. Taken whole (the queue's one
session; the user told the plan and the two calls below at the start). Baseline: `master` 3cb54e8
(#1717 merged before the session; CI and Clients green; the setup found its code verified, light
gates only).

**The reading** (0x52EF5C to 0x52F140, `scripts/exe.py`; `docs/exe/map.toml`'s entry amended): the
tie below Expert is the first slot's (the first slot's type starts the best, `jle` at 0x52EFC5
keeps it on equal value): the design's call confirmed. Expert compares each creature's faction
(creature +0x0, 112 to 115 forced to −1 when map_kind is 0) with game +0x1F6B0 of the hero's owner
(+0x22, −1 for an owner below 0), ids from 144 (117) down, the first on a tie: so an owner of
faction −1 gets the most valuable **factionless** creature, not the army's best (the design's call
amended); nothing matched keeps the true types (0x52F0C4). The count part: +0x10E against 2
(0x52F12A), off being −1.

**The engine** (`h3-game/src/glance.rs`): `shown_stacks((core, part), (army, disguise, faction),
level)` (public, for a client that draws its own hero's view as the original, A-72): none at level
0 or for an empty army; below Expert every stack the army's best by `ai_value` (`reduce` with a
strict comparison: the first in slot order); at Expert the best creature of the faction but the
war machines, from the highest id down, the highest id on a tie (the engine's ids keep the
original's order apart from the three war machines, which sit between RoE's 117 and AB's
creatures); from Advanced the count 0 (its word the first). `disguise_to` (crate): the hero's
`DaySpells::disguise` for a viewer of another team, for an ally under `ADV-QUIRK-83`
(`DISGUISE_TO_ALLIES`) but while the viewer's open meeting holds the hero
(`GameState::meeting_ally_of`); `quick_view` takes the stacks from `shown_stacks`, keeps the level
and the facts, withholds the army by slot while disguised, reads the owner's faction
(`player_tavern(owner).faction`) only at Expert. No new event: a cast, a recast and the new day's
clear change the views, which T32's `Glances` tells.

**Agent's calls** (provisional, told to the user at the start; T35's review): (1) **an ally in an
open meeting sees the disguised hero true** (stacks and army): the wire's `HeroStackGlanced`
pairs each stack with the army's slot and the fold rebuilds the army by slot from the stacks'
creatures and counts, so a disguised view keeping the met army would fold a false army (the
queue's "keep the army while met" alone breaks the fold gate); the original opens no popup over
its exchange screen, so nothing faithful is lost, and no protocol change. Not chosen: a wire
field for the met army apart from the view (protocol v147, `cross-lane` server). (2) **The
player's world** (`state/world.rs`): a view showing a count of 0 (only Disguise from Advanced, at
the top level) gives `WorldShown::army` none, the type's guess; decided from the view alone, so
two games the viewer cannot tell apart give one world (a test of the hero's true Disguise would
break that); every other disguised view is taken as shown (deceived as a human). Property 1's new
gap: the stacks and army by slot of a hero disguised to the viewer, since the world keeps no other
player's day spells (`tests/world.rs`' `comparable` takes the list, `disguised_to`).

**`ADV-QUIRK-84`** (preserve) and **`ADV-QUIRK-85`** (harmless, not reproduced) in the ledger;
83's regression tests named. Inboxes: the ai lane (the world's rule, the gap), the map-client
lane (the disguised views, A-72 with `shown_stacks`).

**Tests:** `h3-game`'s `tests/disguise.rs` (new, 5): each Disguise level at view levels 1 and 2
(off, 0, 1, 2, 3 with a faction and without, the cart a war machine left out, level 0, an empty
army, the tie both ways); an enemy's view after a cast at None told, the owner's views true, the
world's army as shown, the new day's clear told; Expert on Magic Plains for a factionless owner
(the casts' rules have no town record, so no faction choice: the faction's best is the first
test's) with the counts 0 and a lower recast told; an ally under the flag (disguised, the army
withheld, the facts the hero's) and without it (true); an open meeting's true view told after the
meeting's parts and its close's disguised view. `casts.rs`' fixture takes a core edit
(`cast_core_with`, `cast_rules_on`). `h3-map`'s `tests/disguise.rs` (new, 2): every non-war-machine
creature of the RoE and SoD rulesets worth more than 12 (SoD's least the Peasant's 15); Expert's
creature there (Castle the Archangel, Conflux the Phoenix, none the Azure Dragon in SoD, RoE's
factionless best (the Diamond Golem) and Castle's).

**Measured:** not benched: `quick_view` runs only in `observe` and a recording sink's `Glances`,
which no gated workload builds (T32's measurement: +0.0002 % with the same paths); CI's bench gate
stands for it.

**Verify:** scoped with original data: all pass but `fmt` (fixed, re-checked) and coverage
(`master`'s 4, `setup.rs:968`'s Catapult wear); `bench-check` passed (898 s), determinism and
the original-data step too. `h3-protocol` 286 and `h3-server` 206 pass (the fold gate with the
meeting's true view); `cargo check --workspace --all-targets` clean. `check-lane` passes (the
lane's paths, the ai and map-client inboxes, `docs/exe/map.toml`): not `cross-lane`.

### T34a, the world view's reading and model (2026-12-16 and -17, `adventure/e12-t34a`, `cross-lane` ai)

Decisions 19, 72 to 75; increment 3's design note §48 (amended: the reading, the model as built,
the event's shape left to T34b); ADV-INF-010 and -011 new; `ADV-QUIRK-87`; A-73, D-99 in the
survey's §6.2. T34 cut in three by the user (decision 72). Baseline: `master` 033b30f (#1718
merged before the session; the setup found its code verified by CI, light gates only).

**The reading** (`scripts/exe.py`; seven entries in `docs/exe/map.toml`): `view_world_draw`
0x5FC4C0 (read whole) fills the area black and runs its passes over every cell in turn: terrain
0x5FA1E0, river 0x5F9220, road 0x5F95B0, flat templates 0x5F9ED0, shadows 0x5F8BE0, bodies
0x5F82E0 (renamed `view_world_objects_pass`), the fog's edges 0x5F9940 only while
`view_world_terrain` is clear, then the symbols. Each pass tests the viewer's explored bit, then
the Expert flag: terrain, river, road and every flat template of any class draw on an unexplored
cell; the bodies and shadows only of a decoration class (`object_settings` +0xC); heroes, boats
and the lifted hero only on an explored cell. The symbols read the tile's class and subclass
(+0x1E, +0x22), not `tile_object_class`: a hero or a boat on an entrance stands for the tile
(D-99, the reading against VCMI's object list), and an abandoned mine's subclass 7 + 5 is
`VWsymbol.def`'s frame 12, the wood pile's (A-73; the DEF's 171 frames read from `H3sprite.lod`).
SoD's `Objects.txt`: the flat templates of typed classes are 21, 46, 53.2, 53.5, 111, 124 (7 of
8; its class a decoration) and 222 to 231, every template of each.

**Asked at the start** (two questions, then one): Expert Earth's ground: the user chose the ground
and the flat typed objects (decision 73, against the ground alone); flatness per type in the packs
(decision 74, recommended, after the agent told the per-template cost it had not named at first:
state hash v37 and every golden); an abandoned mine a kind of its own (decision 75, recommended).

**The engine:** `h3_adventure::AdventureState::world_view(part, player, (effect, mastery)) ->
WorldView` (`state/world_view.rs`, new): `sights` (`WorldSight { pos, kind, owner }`, at most one
a tile in tile order: the heroes on the map, then each object of a shown kind on its entrance when
it is the tile's object (`tile_index`) and no hero stands there; `SightKind::{Pile, Mine,
AbandonedMine, Artifact, Hero, Town}`), at Expert Earth `ground` (`WorldGround { pos, terrain,
road, river }` for every tile the team has not explored) and `flat` (`FlatObject { object_type,
anchor, blocked, visitable, drawn }` for each object still on the map of a flat type with an
unexplored tile, in map order). An empty boat needs no test: the setup refuses one on an entrance
and no move leaves one there. The part's `[adventure_flat] types` (`AdventurePack::flat`,
`AdventureRuleset::is_flat`; refused unknown, outside the closure or named twice): base the six,
sod the ten; **adventure part v36**, content hash `0x4a1e0dd1a4355b3c` (was `0x809c12f5d665748d`).
No reader: the cast stays refused (`ADV-STUB-19`, its text narrowed to T34b). The design's
`AdventureEventKind::WorldViewed { view }` cannot hold the view (`Copy`): T34b's shape.

**Replays and bots:** the 183 goldens' `adventure_ruleset_hash` patched, all verified with
`h3 adventure verify` (no checkpoint moved); the bots tables' `engine.adventure` patched
(`python/records/bots-report-v1.json`, `bots-neutral-v1.json`; `cross-lane` ai with the user's
consent), both regenerated in release and equal.

**Tests:** `h3-adventure`'s `state/tests/world_view.rs` (new, 5: each mastery of both spells, the
owners, a hero on blue's mine's entrance, the abandoned mine, Expert's ground with a road, a river
and the underground's terrain, a flat object half explored, another effect and blue's own view)
and `ruleset/tests/information.rs` (2: the flat types compiled and hashed, the refusals);
`h3-pack-adventure`'s `the_base_and_sod_packs_name_the_flat_types` and its original-data example's
check 10 (passes on the staged data: "the 16 flat types are SoD's flat templates outside the
decorations").

**Verify:** scoped with original data on 1d6fa5b's code: all pass (test, determinism,
`bench-check` (745 s), `doc-drift`, the original-data step with check 10) but `check-lane`
(`--cross-lane` passes: ai 2, common 2) and coverage (`master`'s 4, `setup.rs:968`); a first run
failed `check-arch` (a plain sort; `sort_by_unique_key` since) and died in its test step with a VM
restart. `cargo check --workspace --all-targets` clean. Not benched apart: no gated workload casts
the two spells (they stay refused). `master` ff823d0 (#1719, #1720) merged in cleanly; the exe
map's check, `h3-heroes`' tests and the 183 goldens verified again on it.

### T34b, View Earth's and View Air's cast and world view (2026-12-17, `adventure/e12-t34b`, `cross-lane` server and ai)

Decisions 76, 77; increment 3's design note §48 ("Built at T34b"); ADV-INF-010, -011 amended;
`ADV-STUB-19` closed. Baseline: `master` 4e7a136 (#1721, T34a, merged before the session; the
setup's full baseline stopped in its test step: CI's run on 4e7a136 stands for it). Staged at the
start: the four LODs, both executables, the DLLs, both `.snd`, the videos, `maps.tar`,
`extracted.tar`, 40 MP3s, the three manuals.

**Asked at the start** (two questions): the event's shape (decision 76, recommended: the head
alone, the view built where it is told) and the scope (decision 77: T34b whole, against the
recommendation of the session's pictures as a T34b2).

**The engine:** `AdventureSpell::cast_on_map` gone (all ten cast; the part's `cast_sources` list
View Earth and View Air, not hashed). `apply_cast`'s two arms emit
`AdventureEventKind::WorldViewed { hero, effect, mastery }` to the caster's owner alone (seen by
`Viewers::NONE.with(player)`), between the game's `SpellCast` and its cost's `HeroChanged`; no
state changed. `h3-game`'s `spell_known` lost its filter; `MapCastError::NotOnMap` now only for an
unbound spell.

**The wire (protocol v147):** `wire::game::world` (new): `WorldSpell`, `WorldView { sights,
grounds, ground, flat, pictures }`, `WorldSight`, `SightKind`, `WorldGround`, `FlatObject`,
`WorldPictures { palette, tiles, templates, objects }`, `WorldObject` (`[x, y, level, template]`);
`AdventureEvent::WorldViewed { hero, spell, mastery, view }`. `map::game::world_view` packs the
engine's view (the ground over the map's tiles in tile order with `pack_pictures`, now generic).
`session::game::told_events` takes the rules and calls `viewed`: each `WorldViewed` the viewer is
told gets `AdventureState::world_view` of the viewer, the effect and the mastery after the command
and, with the host's pictures, `Painter::world` (each shown tile's record whole, the decoration
with a tile shown as the snapshot's scenery reads its tiles, `TWN-STUB-26`, and each flat object of
the file found as a view's typed object is; in the map's order with their templates; kept by
nobody, as the puzzle's). The fold changes nothing.

**A latent test gap met:** `h3-map`'s `every_step_keeps_the_commands_invariants` failed on a new
course (seed `b02a66a3…`, committed with the fix): a move, then the command's check defeated
player 0 (`DaysOut`, seven days without a town), whose objects were freed; `landing`'s invariant
took the frees as the move's (only a capture's were allowed). The move's kinds now stop at the
command's `PlayerDefeated`.

**Bench** (`master` 4e7a136 in `target/wt-master`, the same sandbox; per function the same shape):

| Workload | `master` | branch | code alone |
|---|---|---|---|
| reach-banks-xl-144 | 1 559 241 737 | 2 101 560 571 (+34.78 %) | 1 559 229 312 (−0.00 %) |
| reach-garrisons-xl-144 | 1 039 236 378 | 1 138 017 272 (+9.51 %) | 1 039 236 044 (−0.00 %) |
| reach-towns-36 | 858 151 798 | 874 466 389 (+1.90 %) | 858 152 035 (+0.00 %) |
| random-play-trades-36 | 4 536 263 112 | 4 862 400 321 (+7.19 %) | 4 537 464 658 (+0.03 %) |
| day-start-guild-36 | 1 465 484 | 1 435 010 (−2.08 %) | 1 465 484 (0) |
| legal-towns-36 | 39 626 616 | 45 774 114 (+15.51 %) | 41 167 820 (+3.89 %) |
| legal-travel-36 | 50 706 463 | 52 044 243 (+2.64 %) | 52 870 724 (+4.27 %) |
| legal-heroes-36 | 88 544 712 | 90 536 541 (+2.25 %) | 90 187 523 (+1.86 %) |

"Code alone": the two casts listed but left out of the random agent's draw (a throwaway filter in
`h3_sim`'s `rollout::choose`). The random games draw the casts, so they changed course; the
listing's own cost (`h3_heroes::map_spells` and its `castable` vector for each hero who knows
one of the two) is the rule's, as E08 T144a1's and E09 T82a's. The eight re-baselined with the
reason in their descriptions; the other workloads within the gate. CI's runner then counted
`day-start-guild-36` at 1 466 849 (+2.22 % on the sandbox's count, red on #1725's first run) and
`day-start-towns-36` at +1.99 %: the runner's heap on these small malloc-heavy steps (`master`
4e7a136 is red on CI the same way, 1 495 527 where the sandbox counts 1 465 484). Both set at the
midpoint of the sandbox's and CI's counts on the same code (1 450 930 and 3 360 530): both within
1.1 % either way.

**Tests:** `h3-adventure` `boat_spells.rs` (the four on land and afloat: the views' event and its
projection), `ruleset/tests/spells.rs` (the sources list all four); `h3-game` `casts.rs`
(`the_four_information_spells_are_cast_and_listed`: listed, refused with a target, the event
between `SpellCast` and `HeroChanged`, again at a second cast, projected to the owner alone);
`h3-protocol` `tests/game_world.rs` (new: the duel with casters at Expert and a Magic Plains of the
file out of sight; the view equals the engine's packed, the ground exactly Red's unexplored tiles
with their terrain, the pictures the map's records, the decoration and the flat objects in the
map's order with the map's templates; View Air twice with no ground; Blue told nothing; a session
without pictures; and every sight kind and owner mapped, which CI's coverage asked for on #1725's
first run: the duel's unexplored tiles hold no mine, artifact or town) and `game_event.rs`' round
trip; `h3-map` `view.rs`' told checks take the event.

### T34c, the four spells' goldens (2026-12-21, `adventure/e12-t34c`, `cross-lane` server)

T34's third part (decision 72), taken whole: the map's rewrite moves its hash, so one rewrite and
one re-record. Baseline: `master` 13a850a (CI and Clients green on it; the setup's full baseline
stopped). Staged at the start: the four LODs, both executables, the DLLs, both `.snd`, the
videos, `maps.tar`, `extracted.tar`, 40 MP3s, the three manuals. No version moves.

**The map** (`h3-map`'s `tests/magi_map.rs`, `fixtures/maps/e12-magi-36.h3m`, design note §49):
three casters, each wearing the Spell Book with its spells and Expert in their school as its only
skill (none gains Scouting, so every T27b disk stands): Blue's Adela Disguise by Air Magic, Tan's
Rashka Visions by Earth Magic with Power 2 (his type's 1: Expert's reach 3 × Power, dx² + dy²
below 36, holds Adela four tiles west and the Gnolls (3, 4) away), Green's Alamar View Earth and
View Air by both schools; Orrin as his type has him. The targets (*agent's calls*: places off every
replay's path, guarded tiles too): 20 savage Gnolls that never flee on (21, 16), inside Rashka's
start disk; gold piles on (12, 28) and (28, 22) (the second in Alamar's start disk), Blue's
sawmill on (24, 4) (entered on (23, 4)), the Centaur's Axe on (16, 30), a Spell Scroll on
(18, 30), SoD's Magic Plains on (8, 32) (`sod:magic_plains`, flat), a wood pile underground on
(10, 20); the original's templates from `Objects.txt`.

**The goldens** (`h3 adventure run --map fixtures/maps/e12-magi-36.h3m --seed 1 --script`):
`magi-eye-s1`, `magi-hut-s1`, `magi-cover-s1` re-recorded from their own commands (the map's hash
and the final hash alone moved; their tests unchanged and passing). New, each played with its
events and views by a `magi_map.rs` test:
- `magi-visions-s1`: Red and Blue end; Rashka casts Visions at Expert: `DaySpellsChanged` to Tan
  alone (Visions 3, Disguise none); Tan's view of Adela from level 1 to the top (her stacks'
  counts and facts), one `HeroGlanced` to Tan; the monster query: none before the cast, the
  Gnolls' 20 and `Fight` after (ADV-INF-004 to -007).
- `magi-disguise-s1`: Red ends; Adela casts Disguise at Expert: `DaySpellsChanged` to Blue alone;
  every stack shows one creature, not hers (`shown_stacks` at Expert with Blue's chosen faction),
  to Tan at level 1 and, under `ADV-QUIRK-83`, to Red at the top with every count 0 and her army
  by slot withheld; `HeroGlanced` to Red, then Tan; Blue told no view (`ADV-QUIRK-85`). Blue ends;
  Rashka's Visions shows her to Tan at the top, still disguised, every count 0 (ADV-INF-008).
- `magi-world-s1`: Red, Blue and Tan end; Alamar casts View Earth and View Air at Expert, each one
  `WorldViewed` to Green alone, Green's explored tiles unchanged. View Earth: the sawmill on its
  entrance with Blue, the gold pile and the wood pile underground in tile order, not the pile in
  Alamar's sight; the ground of every tile Green has not explored (grass above, subterranean
  below, no road); the Magic Plains flat. View Air: Orrin, Adela and Rashka with their owners and
  the axe, never the scroll; no ground (ADV-INF-010, -011).

**Counts** (`cross-lane` server, decision 72; its inbox told): `h3-protocol`'s
`tests/game_fold.rs` `golden` and `tests/game_session.rs` `restores`, `h3-server`'s
`tests/record.rs`: 180 → 183. `game_session.rs`' golden run then failed on `magi-world-s1`: its
expected events projected the engine's `WorldViewed` with an empty view, where the session builds
it (`session::game::viewed`, T34b); no golden had cast View Earth or View Air before. Its new
`world_viewed` builds each view from the engine as the session does without pictures (the
engine's `world_view` packed by `map::game::world_view`). `cargo test -p h3-protocol --lib --
tests::game_fold tests::game_session tests::game_world`, `-p h3-server --lib -- tests::record`
and `-p h3-cli --test adventure_replays` pass.

### T35, the audit of increment 3 (2026-12-21, `adventure/e12-t35`, `shared/e12-t35`, `cross-lane`)

The user: no cut, sub-agents used efficiently (decision 78; offered two parts, recommended, three,
or whole). Baseline: `master` 714bbaa (#1737, T34c, merged before the session; CI green on it; the
setup found its code verified, light gates only). Staged at the start: the four LODs, both
executables, the five DLLs, both `.snd`, the videos, `maps.tar`, `extracted.tar`, 40 MP3s, the
three manuals. Three workers, one after another where they built: the property (`h3-game`), the
shared documents as built (no build, beside it), D-99's quirk; the lead the review, the close,
the verify and the pull requests.

**The review** (two questions to the user): D-99 a `fix-optional` quirk, `ADV-QUIRK-88` (decision
79, against the recommendation of the reading alone); T33's two calls (an open meeting's true
view, the world's guess for a count of 0) and T34c's places of the targets confirmed (decision 80).

**The six criteria of the design note's §52:**

1. The import: 173 Eyes, 106 Huts, 105 Covers typed (T27a's census; the verify's original-data
   step on the branch), a subclass past 0 refused, `LISTED_BLOCKERS` gone (no reference left),
   `ADV-STUB-24` closed (`docs/stubs.toml`). Holds.
2. The three visits: ADV-INF-001 (`verified`, MOB-1 row 3), -002 and -003 (`implemented`) with
   their tests (`h3-adventure`'s `state/tests/information.rs`, `h3-game`'s `tests/information.rs`),
   the Cover's hide in one body with TWN-COV-001 (decision 59), the views as §40; the goldens
   `magi-eye-s1`, `magi-hut-s1`, `magi-cover-s1`. Holds.
3. The computer's Eye value and refresh, the Hut's value and the walk's zeroing (CPU-STA-001,
   CPU-WLK-003, -009, CPU-OBJ-016; T26), `AI-STUB-10` and `-20` closed, measured at T26
   (`computer-turns-towns-36` +0.035 %). Holds.
4. The four spells with their day levels (ADV-INF-004), the env's ten casts (action encoding v31),
   Visions' reach from the adventure part's data (ADV-INF-005, the town part's fields gone), the
   monster query (ADV-INF-006, `ADV-QUIRK-82`), the quick view (ADV-INF-007, GAM-TEM-004),
   Disguise (ADV-INF-008, `ADV-QUIRK-83` to `-85`), the top level and its reach told (T30, written
   into TWN-VEW-003 and ADV-GAR-006: the survey's proposed ADV-INF-009 became those rows and the
   computer's CPU rows), View Earth and View Air (ADV-INF-010, -011); `ADV-STUB-19` and
   `TWN-STUB-13` closed; the goldens `magi-visions-s1`, `magi-disguise-s1`, `magi-world-s1`.
   Holds; D-99 is now `ADV-QUIRK-88` (below).
5. No view tells more than §50, per viewer: T30's fold gate without its Visions exemption, T32's
   `check_told` over every quick view in `h3-map`'s random games, T33's unit tests (the owner, an
   ally with the flag and without, an enemy, an open meeting), T34b's world view to the caster's
   owner alone, and the new property (below). Holds.
6. The gates: rule ids with sources and tests (ADV-INF-001 to -008, -010 to -012), the quirk rows
   82 to 88, the 183 goldens and both bots' reports, coverage, the bench at T26 and T32 (and
   T34b's re-baselines), ADR-0015, -0016, -0017 and the security doc as built, the README's row
   (3/4). Of the two properties, random Cover visits stood (T25, `state/tests/information.rs`);
   **random armies, Disguise and Visions levels and viewers was missing** (T33 shipped unit
   tests only): built. Holds with it.

**The property** (`h3-game`'s `src/tests/disguise.rs`,
`a_disguised_hero_s_views_hide_its_army_from_the_viewers_it_is_disguised_to_alone`, 64 cases,
about 0.03 s): a random army of 1 to 7 stacks in seven slots (empty slots between), of three
creatures with random AI values (15, 50, 200: ties common), counts 1 to 12 or 1 to 1 500, and a
second random army for Expert's test; Disguise off or cast at 0 to 3 (Air Magic), the enemy's
Visions none or cast at 0 to 3; `ADV-QUIRK-83` on or off (two profiles); three players, red the
owner, green its ally, blue the enemy, every view from `observe`. After the casts: (1) the owner's
map view holds the true army and it has no quick view of its own hero; (2) disguised to the
viewer, every stack one type T: below Expert the first slot's type among those worth the most; at
Expert the second army gives the same T (the most valuable factionless creature but the war
machines, the higher id on a tie); counts 0 from Advanced, the army by slot withheld, the facts
the hero's; (3) not disguised to the viewer, the true types in slot order, the counts true at
level 2 and their words (computed from the original's thresholds, not the engine's function) at
level 1, the ally's army by slot exact; (4) at level 1 no count, no facts, no army by slot (level
2 for the ally or a Visions cast from Advanced). A throwaway count over one run: Disguise off 11,
at 0 15, 1 9, 2 16, 3 13; the enemy disguised at level 1 26 and level 2 27, true 7 and 4; the ally
disguised 26, true 38. Moving the count's 0 to Expert in the test failed it at once (reverted).
Left to T33's unit tests: an owner with a faction (the casts' rules have no town record), an open
meeting. `casts.rs`' fixture: `cast_rules_edited` (the property needs seven slots and the
original's eight count words). No engine change.

**D-99's quirk** (decision 79; a worker): **`ADV-QUIRK-88`**, `quirk.adventure.world_view_hero_hides_object`
at `QuirkFlag(93)` (94 positions), on in `faithful`, off in `strict-fixed` (`packs/base/core.toml`,
`h3-harvest`'s profile text: `shared/e12-t35`, `cross-lane` battle). `faithful`'s core hash
`0xb2c741512b0dece8` → `0xa9a25bc40a5d6548` (read from a recorded header); `strict-fixed`'s and
`synthetic:faithful`'s unchanged. The 179 `faithful` goldens' `ruleset_hash` patched, `h3 adventure
verify` passes all 186 adventure replays; both bots' records regenerated (only `engine.core` moved);
`h3-server`'s record pin (`cross-lane` ai, server). The engine (`adventure/e12-t35`):
`AdventureState::world_view((core, part), player, (effect, mastery))` reads the flag, as
`monster_glance` reads `ADV-QUIRK-82`'s; off, a hero's tile keeps its object's sight when its kind
shows, before the hero's (the sort key the tile, then the object). The callers in `h3-protocol`'s
session and tests and `h3-map`'s `magi_map.rs`; the wire's doc (two sights a tile under
`strict-fixed`; the shape unchanged, no protocol bump: nothing on the wire or in the pictures keys
by tile; `cross-lane` server); the tests' `faithful` profile (`testing.rs`). Tests in
`state/tests/world_view.rs`, each under both profiles:
`a_hero_on_a_mine_s_entrance_hides_it_under_adv_quirk_88_or_leaves_it_shown_without_it`,
`a_hero_on_a_town_s_entrance_stands_for_it_under_adv_quirk_88_or_follows_it_without_it`. The
ledger's row; ADV-INF-010 and -011 amended. Not benched: the engine's cast tells a `Copy` head and
only the session builds the view (no gated workload calls `world_view`). Inboxes: battle, ai,
server, the map-client's sub-lane 1 (`MCL-STUB-109`'s `Notice::World`). ADR-0016 point 6 names the
signature as built.

**The shared documents as built** (`shared/e12-t35`; a worker, docs only): ADR-0015 point 4 (the
import as T27a built it, the census, the writer's Cover, map import v40, the two shipped maps'
goldens moved); ADR-0016 points 3 (`DaySpells`' levels, `DaySpellsChanged`, `VisionsReach`), 4
(the three kinds' effects, `magi_eyes`, the Cover's outcome, `hide_visited` and `hide_around`), 5
(the fog losing tiles inside a move) and 6 (the quick view's level 0, Disguise as read, the open
meeting, the world view, `ADV-QUIRK-87`, `-88`), E10's `HeroStackSeen` line; ADR-0017 points 2
(`VisionsReach` for the designed `visions_reach`, `visions::top`, `Moved`, `Shown`,
`command::Watch`, `HeroQuickView`, `HeroGlanced` and `HeroStackGlanced`, `monster_glance` (v144),
`WorldViewed` a head whose view the session builds with its pictures (v147)), 8 (the env's
entries and each cast's listing), 9 (increment 3's versions, new) and 10 (the Cover's outcome);
each point's T22 history line "rewritten as built by E12 T35" and a T35 line; `docs/06-security.md`'s
section as built (the world view to the caster's owner alone, decision 73's ground, `ADV-QUIRK-88`,
`ADV-STUB-19` closed) and three stale lines elsewhere (Visions' reach told since T30, a town's top
level by Visions' reach, `HeroStackSeen`); the glossary (Day spells, the Hut, the Cover, Visions,
Disguise, View Earth and View Air, quick view); the ADR index's Read-when; the README's row (3/4).
Left as written: ADR-0017 point 8's "the AI lane's call" on what the env's observation shows of a
cast; ADR-0015's "the generator writes none of the three" (no generator use found).

**The close:** increment 3 to `E12-archive.md` (decisions 59 to 80, T21 to T35); the queue's 21
read notes to `QUEUE-ARCHIVE.md` (34 KB → 12 KB; E31 T6e1's, T6e2's and T6e4a's traps into
`TRAPS.md`, T6e4a's observation on `DecisionView::Exchange`'s index kept as a short note; the
E24 M8 T3b note's duplicate dropped, archived on 2026-12-08); T36 (increment 4's design note and
drafts) queued; ADV-INF-008's catalog text and §46 name decision 80; the survey's D-99 row and §48
decision 79.

**Verify** (scoped, with the original data, on the adventure branch over the shared one): every step
passes but `check-lane` (by design; `check-lane --cross-lane` passes), coverage (`master`'s 4
regions, `setup.rs:972`, the Catapult wear) and bench-check: `day-start-xl-144` +2.30 % on its
committed count. Measured against `master` 714bbaa in `target/wt-master`: `master` +1.90 % in the
same sandbox (CI's `master` +1.82 % on three recent runs), the branch +0.39 % on it with every
counted engine function the same Ir, the rise all in malloc (`_int_malloc` +4 797, `unlink_chunk`
+966): the heap the setup leaves with the registry's new position. Re-baselined at 1 537 040 in
the shared pull request (its description says so). Determinism, the original-data step (the
census) and doc-drift pass; `h3 adventure verify` passes all 186 adventure replays.

### T36a, increment 4's design note: the movement rules (2026-12-21, `adventure/e12-t36a`, docs only)

T36 cut in two by the user (decision 81). Baseline: `master` a01932e (#1745, T35, merged before the
session). Staged at the start and checked against the PC's SHA-256 sums: the engine set and the
three manuals.

**Read** (the executable, each entry amended in `docs/exe/map.toml`): `ai_hero_step` 0x42FC50,
`hero_step_allowed` 0x481BE0, `ai_boat_create` 0x430F80 and `hero_relocate` 0x41D930 whole;
`after_step_guard_check` 0x480090 with what `hero_move_step` hands it; the head and the end of
`ai_walk_dimension_door` 0x430AB0; the walk's loop 0x430180 to 0x4303C4; the fog test 0x4B25D4;
`set_shipyard_owner` 0x4C6A30. **Found:** no step tests the fog; a flyer's guard also attacks where
the points run out or an event stops it; the Door asks for no points at all and passes an
anti-magic garrison; the boat from afar is bought at an own Shipyard only, so E31's row 3 is no
asymmetry; a hero stranded over water walks ashore if land is beside it.

**Measured** (a throwaway print in a worktree, never committed; `h3 ai sweep`, `base:faithful`,
difficulty 3, 160 maps: 40 for 28 days, 120 for 56): no problem in 36 820 turns; 1 254 012
stretches, 1 209 flights. Refused for the fog: 56 flights (53 at their end, 3 only crossing) and 16
walks. Flights guarded where the original flies on: 13. Flights not paid: 5 (walks not paid: 7 376,
the original's own refusal). A last step in mid-flight: 0. Doors: 76, all accepted, 6 onto a hidden
tile, 7 with fewer than 300 points.

**Written:** `E12-design.md` Part G §54 to §60, with a recommendation per rule and none decided;
A-74 to A-77. T36b queued with §60's list.

### T36b, increment 4's design note: the rest, the drafts, the checkpoint (2026-12-21, `adventure/e12-t36b`, docs only; `adventure/e12-hygiene-walk`, #1755)

Taken whole by the user, after the CI case that might have been a leak (offered cut in two).
Baseline: `master` 26e30ee (#1748, T36a, merged at the session's start; its code verified by CI on
69c6c8a). Staged at the start and checked against the PC's SHA-256 sums: the engine set, the videos,
`maps-installs/`, the three manuals.

**Two random failures of CI classified** (#1755, tests and GAM-END-009's text; no engine change):
- the hygiene property (`cc d20612ef…`, CI on a01932e): another player's boat out of a Whirlpool the
  viewer never saw stood at (6, 10) in one twin game and at (6, 11) in the other (its owner's
  draw); the viewer's flight under `strict-fixed` passes a hero there and is cut short by the bare
  Whirlpool's cell (D-46, E08 decision 407). Both games accepted the command alike: no leak. The
  property ends where the viewer comes upon such a hero (`strayed`), the steps told compared as far
  as both walks go; 2 000 cases pass.
- the end's property (`cc 498df3e0…`, `cc e8535873…`): a take-over as the first command after the
  turn's end that ran a townless player's days out; its check defeats that player (GAM-END-006).
  The invariant allows that defeat alone; 1 500 cases pass.

**Read again** (the executable): `placed_hero_setup` 0x4D8B30 at the patrol, `hero_patrol_allows`
0x4E56E0, `ai_next_hero` 0x526A90, `ai_hero_turn` 0x5261F0 and `ai_hero_search_and_walk` 0x5267B0 at
theirs, every access to the hero's +0x44 to +0x46 in the image; `ai_meeting` 0x525DC0 and
`visit_hero` 0x4A2800; `battle_war_machine_stacks` 0x463600 at the formation; the callers of
`ai_artifact_market_price` 0x524550. **Found:** nothing but a new game clears a patrol (A-78); the
patrol bounds destinations, never the path; the computer's meeting asks for no owner but the team.
VCMI 1.7.5: the patrol bounds the path (`initializePatrol`), the formation is read whoever owns the
hero, its AI leaves an ally's hero by choice. The wiki has none of the five.

**Measured** (a throwaway print in a worktree, never committed; `h3 ai sweep`, `base:faithful`,
difficulty 3, 160 maps for 56 days): no problem in 41 664 turns; 1 meeting with an ally's hero; 2 of
17 029 battle sides tight; 805 choices at a Black Market: 406 the same purchase one unit cheaper
at the computer's price, 19 another, 114 a purchase the human's price did not allow, 266 none. The
maps' 371 placed, random and imprisoned heroes: 16 owned ones with a patrol on 9 maps (radius 0 five
times), all on computer-only colours, and one prisoner; one tight hero.

**Corrected in T36a's half:** an agent's seat keeps its setup's `human` flag; `h3-sim`'s env clears
only a hosted computer's. So an agent plays by the computer's rules on a computer-only colour alone.

**The checkpoint** (ADV-Q76, two rounds of four): decisions 82 to 89, seven as recommended; the
exchange's garrison index removed against the recommendation (T44). Decision 90 the agent's calls.

### T43, the small fixes: the latent seeds and the Catapult's regions (2026-12-22, `adventure/e12-t43`)

Baseline: `master` dfd2e55. Tests only, no engine change: no golden, hash, version or rule moved.

**The latent seeds** (the inbox's note of 2026-12-07; each run alone at `--profile fast-test`):
- **"shows untold"** (`cc aac79f7c…`, `views_move_as_the_events_say`): **no leak**. It passes on
  `master` (the draws moved); on 9b8d539, the note's own commit, it fails as written. The step: red's
  `EndTurn` starts blue's turn on the same day, blue's town event builds its Lookout Tower
  (TWN-EVT-003), whose reveal explores 60 tiles for blue, told to blue as `TilesRevealed` (TWN-SGT-001),
  and red's hero stands on one of them. The oracle let a hero or an empty boat come into view only by
  the viewer's own command, a new day, a capture or a jump. It takes a told reveal now, on a tile not
  seen before, and in such a command no more tiles may be explored than told, also where a Cover hides
  others (new: the count was an equality only without one). Built again as a fixed test on a map of its
  own, `a_town_event_s_lookout_shows_a_hero_by_the_reveal_it_tells`, which also refuses the same views
  with the reveal left out of the told events. The seed line is not committed (its case is gone); 3 000
  random cases pass.
- **"timed marks joined on a new day"** (`cc 642435f4…`, `cc fdeb5789…`,
  `every_step_keeps_the_commands_invariants`): an oracle's gap. Both fail on `master`. A town event's
  build at a new day's first turn start visits the town's buildings for its visitor, as every build does
  (`town_build_effects` 0x5BEDE0 with "visit"), so a hero standing in a Castle with Stables gets their
  week mark after the week's step (TWN-STB-001). `check_bonuses` takes that mark alone, for the visitor
  of a town whose event built and where a Stables stands, and now asks for it there. Both seeds committed.
- **"past its allowed shapes: three `ObjectFreed`"** (`cc f04b866f…`): closed by T34b before this
  task. It fails on b544cd8 and passes on `master`. `ObjectFreed` has one source, a player's defeat
  (`free_owned`), always after its `PlayerDefeated`, where `landing` stops reading since T34b (`cc
  b02a66a3…`, committed there). Dropped.

**The four regions of `setup.rs`** (the Catapult worn beside a map's own artifacts, run only by other
crates' tests): `h3-game`'s `tests/heroes.rs`, `catapult_rules` (the tests' pack with `t:catapult`, a
war machine with the `catapult` flag, its battle row and its artifact in a slot of its own) and
`every_hero_wears_the_catapult_the_maps_own_artifacts_or_not`.

**Checked** (scoped, before `origin/master` b500055 was merged in, which touches none of the lane's
five crates): coverage passes without a miss; fmt, clippy, the `check-*` gates and `test` pass. Not
run here: determinism, bench-check and the original-data step (tests and docs only; CI's full verify
runs the first two).
### T37, the drafts applied and the two flags (2026-12-22, `shared/e12-t37`, `cross-lane`)

The bottom of increment 4's stack: the session builds T37 to T44 in parallel (the user's
instruction), each on its own branch. Baseline: `master` dfd2e55 (#1760, T36b, docs only over a
verified state).

**The flags, first** (a commit of their own, for T38 and T41 to stand on):
`quirk.adventure.computer_moves_into_the_fog`, `QuirkFlag(94)` (`COMPUTER_MOVES_INTO_THE_FOG`,
`ADV-QUIRK-89`, A-74, decision 82) and `quirk.adventure.computer_takes_from_allies`,
`QuirkFlag(95)` (`COMPUTER_TAKES_FROM_ALLIES`, `ADV-QUIRK-90`, A-79, decision 85); 96 positions; on
in `faithful`, off in `strict-fixed` (`h3-harvest`'s profile text and `packs/base/core.toml`'s two
profiles, their comments `ADV-QUIRK-88 to ADV-QUIRK-90`). No code reads them before T38 and T41.
`h3-adventure`'s test profile (`testing.rs`) names both already, so that the two tasks do not meet
in its list (T23 left that to the reading task). Tests: the registry's
`registry_lookup_and_bitset` and the retired positions' test (96).

**The re-hash** (no encoding change, core v56 kept): `faithful` (the SoD set)
`0xa9a25bc40a5d6548` → `0xcc8b571ff7f40c08`, read from a recorded header (`h3 adventure run
--record`); `strict-fixed`'s, the synthetic pack's and every part hash unchanged. The 179 `faithful` adventure
replays' `ruleset_hash` patched, `h3 adventure verify` passes all 186 (the three shipped maps' with
the original data); both bots' records regenerated (`h3 ai eval`, report-v1 and neutral-v1): only
`engine.core` moved; `h3-server`'s record pin.

**Applied as accepted** (decisions 81 to 90): ADR-0016 points 1 (the patrols), 3 (a computer's
exchange with an ally's hero after the one owner rule; the map garrison's reference), 4 (a
computer's moves after the flight over the unexplored) and 6; ADR-0017 points 1 (`FlyTo`, the
computer's Dimension Door, at the point's end: the point runs by epic), 6 (the ally's hero, the
Black Market's trader, the exchange without an index, after E12's increment 2), 11 (the loose side)
and 13 item 4 (`FlyTo`); ADR-0030 points 11 and 14 and its status; a history line each, each rule
naming the task that builds it and the audit (T45) that rewrites it as built; the index's status
(ADV-Q76) and Read-when cells. **Changed from the drafts' words:** the history line of ADR-0017
names the exchange without an index and T44 (the draft's text had the paragraph, its line did
not). **`docs/06-security.md`:** the section "The original computer's own map rules (E12
increment 4)" (§69 but its last line, T44's). **The glossary:** Patrol, Flight stop. The drafts
deleted; the design note's Part G names them as applied.

**The ledger:** `ADV-QUIRK-89` to `-93` entered (89 and 90 `fix-optional` with their flags, 91
`exploit-fix`, 92 under AI-QUIRK-1's flag, 93 `preserve` without a flag), their regression tests
named as T38's to T41's, which replace the names as they build; `ADV-QUIRK-8`'s open point closed
(A-80, T41 under `ADV-QUIRK-92`); `ADV-QUIRK-72` told of A-75 (`FlyTo`, T39); AI-QUIRK-1's row
names `ADV-QUIRK-92`. A-74 to A-80 closed in the survey's §6.2 (no table listed them).

**Docs:** the battle, ai and server lanes told (their inboxes). Versions: the quirk registry 96
positions; no lane version. **Verify:** scoped, with the original data: every step passes but
`check-lane` (by design; `check-lane --cross-lane` passes) and coverage (`master`'s 4 regions,
`setup.rs:972`, the Catapult wear: T43); `cargo check --workspace --all-targets` and `h3-content`'s,
`h3-harvest`'s and `h3-server`'s tests pass.

### T38, the computer's moves into the fog and its free Dimension Door (2026-12-22, `adventure/e12-t38`, `cross-lane` ai)

Decisions 82, 84; design note §55, §58 ("Built at T38"); ADV-MOV-015 new, ADV-MOV-008, ADV-SPL-007,
GAM-SPL-001, CPU-WLK-003 and -005 amended; `ADV-QUIRK-89` and the Door's part of `-92` built;
`AI-STUB-25` closed, `-24` narrowed to T39's two parts; `POLICY_VERSION` 33. Baseline: T37's head
(909c2e6c1, `master` b500055c5 merged); the measures against `master` dfd2e55.

**The move** (`h3-adventure`): `plan_move` plans on what the player has explored as before
(`plan_by`), then, for a move it refuses, `plan_into_the_fog` (`#[cold]`): for a computer's seat
with the flag on (`AdventureState::computer_moves_into_the_fog`) the same check for
`Side::revealed`, a side that asks no explored layer, in `passage` and `check_step`; refused there
too, the first reason is given. So `Walk` and `move_points` have it, no query. `Fog::Revealed` went
into the side: a water walk and a boat carry no `Fog`, and §55 means every way to move.
**Changed from the design's words:** the explored rule first, not the check "as if explored" alone.
The first cut had it alone, and the plans' garrison test found a listed flight refused: the reach
passes a flight over hidden tiles by `ADV-QUIRK-15`, down onto a hidden object not visited from
above too, which the rule for an explored tile refuses. A listed move is now the move as listed; an
event on a hidden tile a flight only crosses does not fire (the original's would; 3 of 56 flights).

**The Door:** `AdventureState::computer_door` (the seat and AI-QUIRK-1's flag), the one test for the
points asked and taken (`door_ready`, `dimension_door`) and for the game's anti-magic garrison
(`cast_frame`): `check_cast`, `check_cast_ready` and `cast_targets` alike.

**The walk** (`h3_game::computer`): `Walk::stretch` moves a stretch over hidden tiles
(`Ctx::enters_the_fog`) unless what lies there refuses the hero; the fair variant neither (its world
holds a guess of a hidden tile) nor casts a Door a human's cast would be refused (`Ctx::original`).
The review found an older gap the fog opens: an event that ends a flight one tile before its
stretch's end left the walk a node ahead of the hero, and its next move not a neighbour's; `moved`
goes on from the node the hero stands on, as the original's.

**Tests:** `computer_fog.rs` (new: a walk, a water walk, a flight and a boat, each for a
computer's seat and a human's in both profiles, the reach unmoved; boarding, landing, a pickup, a
guard, an event, a hero in the fog; the seat's change; a listed flight as listed in both settings of
`ADV-QUIRK-15`), `door.rs`, `casts.rs`, the walk's tests (the fog and the Door four ways and in the
fair variant; the event's flight; a take-over and a hand-over through the game). The plans' oracles
take both rules (`play.rs`' `into_the_fog`: a computer's move no query lists; the hygiene
property's comparison ends at one of the viewer's).

**Bench** (`master` dfd2e55, the same sandbox, per function the same shape and calls; no
re-baseline):

| Workload | `master` | branch |
|---|---|---|
| computer-turns-towns-36 | 23 571 213 300 | 23 614 580 332 (+0.18 %: the allocator's shape alone) |
| reach-lifted-xl-144 | 1 031 364 285 | 1 033 318 621 (+0.19 %: `passage` +0.4 %, about 1 Ir a call) |
| random-play-sea-36 | 2 949 641 398 | 2 955 011 345 (+0.18 %) |
| random-play-duel-36 | 1 302 532 794 | 1 304 381 311 (+0.14 %) |

**The sweep** (a throwaway print in `stretch`, `door` and the walk's end after a Door, never
committed; `h3 ai sweep`, difficulty 3): 12 of the XL maps for 56 days in `faithful`, 3 584 turns,
no problem: 7 stretches with a hidden tile (6 of 669 flights, 1 walk), every one moved, none cut by
the fog; 15 Doors, each with the same points before and after, one with fewer than 300 left, one
onto a hidden tile. Four L and XL maps for 28 days in `strict-fixed`: 2 such flights, both ended as
before (`NoStop`), and in the fair variant: none, no problem in either (672 turns each). The whole
160 maps again at T45 (the lead's call: the stack is swept once).

**Replays:** all 186 adventure goldens pass unchanged: they hold commands, and a move the explored
rule took is the same move; no golden's computer casts a Door. The bots' records do not move
(battles). **Verify** (phase A): the lib tests of `h3-adventure`, `h3-game`, `h3-map`, `h3-sim`,
`h3-protocol` and `h3-server`, clippy on the touched crates, `cargo check --workspace
--all-targets`, `check-docs`.
### T41, the ally's hero, the loose side, the Black Market's price (2026-12-22, `adventure/e12-t41`, `cross-lane` ai)

Decisions 85, 87, 90; design note §62 to §64, §66; `ADV-QUIRK-90`, `ADV-QUIRK-92`; `AI-STUB-39`
closed. On T37's branch (0ef57d1c4), beside the other builders of increment 4.

**The exchange with an ally's hero** (GAM-TEM-003, ADV-GAR-003, GAM-MAN-001, -002 amended). In a
meeting whose visitor's owner is not human (`GameState::human`), with
`quirk.adventure.computer_takes_from_allies` on, the ally's hero counts as the visitor's owner's
own for the army commands and the artifacts' moves; its settings, its dismissal and its stacks'
stay `AllyHero`.
- `h3-adventure`: the group argument of `manage_army`, `army_commands` and `split_range` became
  `Beside<G>` (`Nothing`, `Group(G)`, `Ally(HeroId)`): what the player's one open decision puts
  beside its own armies, named by the game with each command (T44 adds the exchange's garrison).
  The ally's hero named so is `Held::Taken`: its bar the acting player's, its last stack kept
  (ADV-ARM-002), no stack of it dismissed (`NotOwn`). It is found by the cold lookups after
  `held` refused it, so a hero's own lookup and `check_bar_owners` are as before.
- `h3-game`: `GameState::takes_from_allies` (the seat and the flag, read at each command, listing
  and split range, never kept: a take-over ends it, a hand-over starts it), `GameState::beside`;
  `check_gift` takes both sides, and the listing of a meeting with an ally keeps what that check
  takes (its own copy of the gifts' test, `gifts_only`, gone); `legal_management` of the ally's hero
  lists its moves. Each change is told as a gift's: to the ally's owner as its own, to the
  visitor's.
- **A leak closed** (found by T44's review; on `master` since E24 M6 T4b3b): the merge onto an
  ally's stack was tested on whatever slot the command named before the decision's own check, so
  a move from an enemy's slot onto the ally's imps answered `DecisionOpen` when it held imps and
  `AllyHero` when not. The merge is now the player's own hero's alone.
- **The policy** (CPU-ANS-010, CPU-ART-014; `POLICY_VERSION` 34): `Meeting::start` without its ally
  branch; `turn::meet` closes the meeting at once (`Meeting::left`) where the engine takes gifts
  alone and always in the fair variant (ADR-0030 points 11 and 14), told by its fog. Read again in
  the executable: the plan's Alliance flag is the taker's own player's (0x525DEA, 0x525E1F), and an
  artifact's resource value and the Alliance of a hero's value read that hero's owner (0x433CB8,
  0x432D20). So each hero is valued by its owner's reads: a computer ally's weights computed on the
  state now (`start::weights`, as CPU-TWN-015's gifts), a human's zeros (its record is never
  written, survey §5.5 #62).

**A computer's side always loose** (GAM-BAT-001, A-80): `GameState::start_battle` sets the loose
formation for every side whose `human` is false, after the siege's setup. *Agent's call:* so also
the garrison without a hero of a computer's or a neutral town whose map byte is tight (3 shipped
towns are tight): the rule's words, and the original's (no hero: loose, 0x463671). A human's
tight town still defends tight, the town lane's call (told in its inbox).

**The Black Market's price** (ADV-MKT-002, -007): `GameState::market_window` gives a window with
the buy screen `town::market::trader`; the view, the listing, the answer and the policy read the
window's. A Trading Post's stays the human's.

**GAM-TEM-003's split** (decision 90): a split into an ally's empty slot stays a gift; the rule
says why (a human reaches the same in two moves the original takes).

**Tests:** `h3-adventure` `state/tests/teams.rs`; `h3-game` `tests/allies.rs` (the flag on and off,
the visitor's seat and the ally's each a computer's and a human's: every management command of
both heroes against the refusals and the listing; the events; a take-over and a hand-over in the
open meeting; a hero not met; the leak), `tests/battles.rs`, `town/tests/siege.rs`,
`tests/markets.rs`; the policy's in `computer/meeting`, `equip` and `shop`. The game's test battle
part had one table for both formations, so no test could tell a tight side: the tight one now
starts a row lower.

**Bench** (against `master` dfd2e55 built in the same VM; per function the same shape):

| Workload | `master` | branch |
|---|---|---|
| computer-turns-towns-36 | 23 571 213 300 | 23 616 842 743 (+0.19 %) |
| manage-army-12 | 415 495 621 | 418 147 645 (+0.64 %) |

Of the first's +45.6 M, `_int_malloc` is +26.8 M, `malloc_consolidate` +7.1 M, `plan_army` +1.5 M;
nothing re-baselined.

**The sweep** (a throwaway print, never committed; `h3 ai sweep`, `base:faithful`, difficulty 3, 56
days): the 51 shipped maps with teams of more than one player and Unholy Quest, 15 008 computer
turns, no problem, no errand dropped.

| | §60, §64 (160 games) | T41 (52 games) |
|---|---|---|
| Meetings with an ally's hero | 1, left at once | 3, each played: Caught in the Middle (day 56, 13 army commands, no artifact), Crimson and CloverA (day 18, equal sums: 3 artifact moves), Tovar's Fortress (Allies) (day 37, 7 army commands, 3 artifact moves, one given back) |
| Tight sides of a computer | 2 of 17 029 | 2 of 10 954, both Unholy Quest's hero, now loose; no tight town's garrison met |
| Choices at a Black Market's stock | 805: 406 the same one unit cheaper, 19 another, 114 only at the computer's price, 266 none | 250 on 30 maps: 143, 5, 7, 95 |

The third kind fell from 14 % to 3 %: a purchase the human's price withheld was asked, and counted,
again at every later visit; now it is made at the first.

**Replays:** no golden moves: `h3 adventure verify` passes all 186, so none meets one of the
three rules.

**On the stack** (after T38, before T39): rebased, `POLICY_VERSION` 34. **Verify:** CI's full verify
dispatched on the branch (9e76777b6) passes, coverage and `bench-check` included; `h3 adventure
verify` passes all 186 again; both bots' records regenerated and the same (`h3 ai eval`, report-v1
and neutral-v1). The bench and the sweep above were measured before T38's rules. The scoped verify
with the original data runs once at the stack's tip.
**Verify (phase A):** `h3-adventure`'s, `h3-game`'s, `h3-map`'s, `h3-protocol`'s and `h3-files`'
tests, clippy of the two crates (`-D warnings`, all targets), `cargo check --workspace
--all-targets`, `check-docs`, `check-lane --cross-lane`. Not yet: the scoped verify with coverage
and the original data, the bots' records (phase B, on the stack).
### T39, `FlyTo`: a flight with its stop in one command (2026-12-22, `adventure/e12-t39`, `cross-lane` ai, server and map-client)

Decision 83, design note §56 and §57 (A-75, A-76); **ADV-MOV-016** new, ADV-MON-006 and CPU-WLK-003
amended; `AI-STUB-24` closed; **ADV-Q78** (the command's form, confirmed by the user, decision 91). Built beside
T37, T38, T40, T41, T43 and T44 (the user's consent for this session) from `master` dfd2e55b7, then put on T41 (9e76777b6, itself
on T38 and T37).

**The command.** Built first as §56 writes it, `FlyTo { hero, path }` with the path's last tile the
stop. The independent review found that a human then gets what no `Walk` and `Stop` give: a stop
beside a monster, unattacked, with too few points for any step off it (250 points, one step at Fly's
140 on snow or desert: 110 left; or an islet), where `MoveHero` meets the guard and the original's
path, bounded by the day's points (0x407D9E), makes that tile the destination. So `AdventureCommand::FlyTo
{ hero, path, stop }` **is** `Walk` along `path`, the host's steps up to `stop` and `Stop`:
`AdventureState::fly_to` calls `walk`, `walk_step`, `walk_on`, `walk_stopped` or `walk_end`, and has two
checks of its own, both on what the player knows (`NotFlying`; a `stop` short of the path's end,
`NoStop`). A pass node is no refusal (the walk goes on to the next stop), nor is a walk that ends by
the stop (an event, the compromise's cut, a visit from that tile): a refusal there would tell of it.
`plan_move` and `passage` are untouched.

**The wire, the files.** Protocol v153 (`FlyTo`, `AdventureReject::NotFlying`), the adventure replay
format v42 (`<player> fly-to <hero> <stop> <x>,<y>,<level> …`), `h3-map-view`'s two match arms (a walk
as far as its stop). `h3-sim`'s encoding gives no action for it, as for `Walk`; `legal_commands` never
lists it.

**The computer's walk** (`POLICY_VERSION` 35). `Walk::stretch` stays a `MoveHero` but where a flyer goes
on from a tile a monster guards: `Walk::passing` (cold, out of line) names the walk's next stretch as
the rest of the path and stops between the two. Where that walk would end on the tile itself (the
next stretch a treasure visited from there) or is none (a jump), a step to the first tile around that
the engine takes stands for it. Where the engine has no such walk, the move, its guard's fight and a
guard's end (the plan dropped). A flight that leaves no points is a guard's end too (0x481198). An
unguarded stop stays a `MoveHero`: the two leave the same there.

**What the original does where the engine still fights** (its flyer meets no guard at a place that is
neither its destination nor its last step): (a) the hero's points do not pay the next stretch although
the search says so: it steps on and stays over the tile it cannot leave with no points (A-76's
neighbour, `ADV-QUIRK-91`); (b) an event for the computer on the tile: read again, `ai_hero_step`
passes `hero_move_step` 1 as its fifth argument (0x42FDF6), which skips the last-step flag at 0x4811B8,
so an event exposes a human's flyer alone (§56, `docs/exe/map.toml` and `ADV-QUIRK-72`'s row
corrected; not copied); (c) a jump out of a pocket no tile around opens. Counted in the sweep below.

**§57** (`ADV-QUIRK-91`, behaviour as built): `no_hero_is_ever_left_in_mid_flight` (every point count, both
settings of `ADV-QUIRK-72`, both kinds of seat; no command ends over water or an obstacle).

**Tests.** `testing::flies_as_it_walks_and_stops`: for every stop of every accepted move of the flight,
sea, event, walk and command tests, `FlyTo` against `Walk`, its steps and its stop, one command at a
time (state, events, outcome), or refused; the plans' random games the same at the game's level (322
of 891 held walks flown); the review's two cases refused; the day's Fly spell; the compromise's cut; an
event before, on and past the stop; the walk over a monster's three tiles four ways; the treasure, the
pocket, the event, the unpaid next stretch. The map `e12-moves-36.h3m` (`moves_map.rs`; room left for
T40's patrolling hero) and the golden `moves-flight-s1`.

**On the stack.** T38's second check of a refused move (`plan_into_the_fog`) serves a computer's
`FlyTo` too, since it runs `Walk`: its stop may be a hidden tile, a human's never, but **only where
the explored rule refuses the whole path**. Where the path leads on to an explored tile the whole is a
flight over what the player knows (`ADV-QUIRK-15`), the hidden stop only flown over, and the stop
comes at the next tile the hero may stand on.

**After the second review** (2026-12-22, on the open pull request). The policy had not known that
last sentence: beside a monster on a hidden tile its `FlyTo` flew past its stop, and its next command
was refused (reproduced by the review twice; 56 flights into the fog in 160 games, a monster beside
few). The engine's read of a move asked, `move_points`, gives a `MovePoints` now: each step's points,
whether its walk may be stopped there (`stops_after`), and whether an event ends it (`cut_short`).
`Walk::passing` takes a path only if its walk stops on the very tile; for a hidden one a step to a
hidden tile around makes it so. A walk that may not enter the fog (the fair variant, a human's seat)
names no hidden tile. In a pocket beside a treasure one move visits it from the tile, no guard met,
in place of the fight. Where an event ends a stretch on its way, its end is the event's tile: no
visit and no guard of the stretch's end is booked (T38's edge).

**A flight over a Derelict Ship's water** (T45's sweep: *Search for the Grail*, day 32, the one
refused command in 41 664 turns; older than this increment). The ported search goes past every
object entered from its own tile (0x56AF27) and the original's step lets a flyer through (0x481C44,
read again: no test of the seat); the engine closes such a tile on water to every flight (D-46, read
and tested of a human's path; `E08-sea.md` §16 left the computer's untested). `Walk::stretch` issued
the move all the same. Now any refusal of a flight ends the walk with the points 0, as T38 has it in
the fog. **What it costs:** 1 flight in the sweep's 2 082, one hero one day, its next search having
another path. That is not so by rule: in a strait with the ship on the straight way the hero stands
**every** day while its destination stays (a probe with the whole policy, six days; without the ship
it crosses on the first). With the search's node there a leaf (T45's trial patch) the same hero
flies around the ship on the first day, and in a channel one tile wide plans nothing beyond. ADV-Q80
asks which.

**Replays.** 187 goldens verify: the 186 older ones by their `format` line alone (41 to 42; no
checkpoint, no final hash), and `moves-flight-s1`. The count pins 183 to 184 (`h3-protocol`'s
`game_fold.rs` and `game_session.rs`, `h3-server`'s `record.rs`).

**The command's size.** `stop` was a `usize` at first: it made `AdventureCommand`, so every listed
`GameCommand`, 8 bytes longer, and CI's bench had each `legal-*` workload up by 0.8 to 1.1 %
(`legal-trades-36` past its gate, +2.34 % with what was there before). As a `u32`, the wire's, it fits
beside the hero.

**Bench** (`computer-turns-towns-36`, once, on the stack): 23 615 965 880 instructions against
`master`'s 23 571 213 300 (dfd2e55), +0.19 % (T38 alone +0.18 %); no re-baseline.

**The sweep** is T45's, over the 160 maps on the whole stack. To count, in `Walk::stretch` and
`Walk::passing` (a throwaway print, never committed): flights that end on a guarded tile, those by
`FlyTo`, and the stops where the engine still fights, by (a) to (c) above.

### T40, the patrol (2026-12-22, `adventure/e12-t40`, `cross-lane` ai and server)

Decision 86; design note §61; GAM-HER-007 (new); `AI-STUB-5` closed; `ADV-QUIRK-93`'s row is T37's.
From `master` dfd2e55 (#1760), beside T38, T39 and T41 (the user lifted "one agent at a time" for
increment 4). No question asked.

**Read again** (the executable): the five readers (`ai_next_hero` 0x526A90 at 0x526B42 and the second
pass's copy at 0x5260A2; `ai_hero_turn` 0x5261F0 at 0x526267: the return at 0x526281 comes before
the selection, the search and the garrison step; `ai_hero_search_and_walk` 0x5267B0 at 0x526812;
`hero_patrol_allows` 0x4E56E0's three calls 0x42EF57, 0x42F488, 0x42F8D5), `placed_hero_setup`
0x4D8B30 (the byte's sign), `placed_heroes_setup` 0x4CAE10 (the shift onto a town's entrance first,
not a prisoner's), `load_hero_body` 0x5021C0 (a prisoner's tile its Prison's entrance). The review
found the patrol's other writers: a campaign's `carried_hero_setup` 0x486590 (none, or radius 10 for
hero type 155 in campaign 7's scenarios 6 and 7: E20's), a load and the record copies; none in
play, so A-78 stands.

**Built:**
- *The setup:* `h3_adventure::Patrol { centre, radius }` with `distance` (columns plus rows) and
  `allows(level, pos)` (the hero's level of the moment; the centre's own is not read);
  `HeroSetup::patrol`, `PrisonerSetup::patrol` and `h3_game`'s two. Map import v42 (a placed, a
  random and an imprisoned hero; none with the byte's top bit set); the model's comment and
  `h3m.md` corrected.
- *The state:* none. The static map keeps the table by `HeroId`, sorted (`state/patrols.rs`), last in
  its content hash and only when not empty; `AdventureState::patrol(hero)`. A defeat, a hire, a
  freeing, a hand-over and a take-over change nothing.
- *The view:* `OwnHeroView::patrol`, the owner's alone; a player's world keeps its own heroes' alone.
  Protocol v154: `OwnMapHero::patrol`, and for a hero that joins its owner in the game (a hire, a
  freed prisoner) `HiredPart::Patrol`, the last part, told only when it has one: the fold makes such
  a hero's own view from the events, so the field alone would have left it out until the next
  snapshot.
- *The policy* (`POLICY_VERSION` 36): the five places as §61 numbers them, on every seat it plays.
  Radius 0 zeroes the points in the turn's overlay (CPU-WLK-011), so the hero is picked in neither
  pass; the hire's prospects (CPU-TWN-014) keep to an offer's old patrol by the same candidates.

**Calls of my own:** `Patrol::centre` keeps the level it started on, unread (the design's "the
hero's tile as built"); the patrol told as a hired hero's part, not a field of `HeroHired` (public)
or of the tavern's view (nobody's hero yet); a tavern's hero in a fair player's world has none, so its
prospects count it free there (the player is not told).

**Tests:** `h3-adventure` `state/tests/patrols.rs` (the bound and the level; the table, its hash and
its absence; owner, enemy and ally; the world; no reach moved) and `prisons.rs`; `h3-game`
`computer/plan/tests/patrol.rs` (the candidates on both seats and in both profiles, the unexplored
tiles, the path outside, the level through a monolith, the Grail, the claims, the bound, whole turns
at radius 0 and 3), `computer/tests/patrol.rs` (the order, radius 0 on a town, no command refused or
unlisted, a hand-over and a take-over, the fair variant), `computer/hire/tests.rs` (a beaten hero's
prospects), `town/tests/hire.rs` (A-78: beaten and hired by another player), `state/prison/tests.rs`;
`h3-protocol`'s mapping, fold and event tests; `h3-map` `tests/towns.rs` (the import in the three
formats). `h3-map`'s property plans give their heroes a patrol by type without a draw
(`play.rs`' `patrolled`, outside `lay_out`: no seed, no fixture moves), so the views' oracles meet
one. `original_data` counts the shipped maps' (17 on 10 maps, 6 of radius 0, one prisoner) and
compares each built one with its body.

**Bench:** `computer-turns-towns-36` 23 570 685 224 Ir against `master`'s 23 571 213 300 (−0.00 %;
its map has no patrol). The first cut filtered the claims' nodes by an iterator adapter: +0.83 %,
the walk of the reached nodes gone out of line (`ComputerSearch::reached`'s map +278 M, `candidates`
−85 M); the test in the loop is flat.
CI's whole set then found the build: `build-banks-xl-144` +2.4 % over T39's, 5 instructions a tile,
only because the loop over the map's tiles, inlined with everything else the build does, lost its
registers to the new table's inputs. The loop is now a function of its own that checks, then
collects (`static_tiles`): 8 063 621 Ir, −7.1 % under the baseline (`build-trades-xl-144` 14 644 448,
−9.1 %); both re-baselined.

**The sweep:** the shipped maps with a patrolling hero (17 heroes, 10 maps: §60's census left
`Tutorial.tut` out), 56 days, `base:faithful`, difficulty 3, a throwaway print of the policy's trace
(never committed): no problem in 2 240 computer turns; 989 turns of patrolling heroes, 1 397
searches, no candidate and no chosen destination outside a patrol; the 6 heroes of radius 0 never
searched and never moved; 484 moves of the others, 7 of them a stretch that ends outside on the way
to a destination inside. The two maps of `Tovar's Fortress` (radius 1) hold theirs in place.

**Replays:** the `import_version` line alone in 186 of the 187 adventure goldens;
`original/adventures-of-jared-haret-s1` re-recorded from its own commands, end-turns alone: its two
checkpoints and its final hash moved (the map's content hash). New: `patrols-turns-s1` on
`fixtures/maps/e12-patrols-36.h3m` (`h3-map`'s `patrols_map.rs`, whose tests play it with the
patrols and without): a freed hero of a human walks out of its patrol, a computer's three heroes
with radius 3, radius 0 and none. All 188 verify. The writer writes no patrol: that map's bytes are
set in the model read back and written by the tests' encoder, as `taverns_map.rs` does.

**Traps:** a fact of a hero its owner's view shows has three ways to a client: the observation, a
reveal, and the events of a hero that joins it (`HiredPart`, or the fold lacks it); in `TRAPS.md`.
### T44, the exchange without an object index (2026-12-22, `adventure/e12-t44`, `cross-lane` ai, server, map-client)

Decision 88; design note §66 (its *As built*) and §69's last line; exit criterion 4. Built beside
T37 to T43 by the user's instruction, from `master` dfd2e55; T41 (the ally's bar) meets it in
`h3-adventure`'s `state/manage.rs` and shares the shape below.

**The adventure:** `ArmyRef::MapGarrison` is a unit, the garrison of the player's open exchange.
What an open decision puts beside the player's own armies is the last parameter of `manage_army`,
`army_commands` and `split_range`: `Beside<G> { Nothing, Group(G), Garrison(usize) }` (it replaces
the group's `Option`; one decision is open at a time, so one of them is given). `held` answers
`NoGroup` or `NoGarrison` when the command names what was not given; an index that is no garrison
stays `NoGarrison`. **The game:** `Together::Exchange { hero, garrison: u32 }`; `GameState::beside`
builds the `Beside` for `legal_management` and `split_range`, `manage_army` its own with the
group's copy; `stack_at` and `garrison_told` read the open exchange. `Decision::Exchange` keeps the
index and its hash (kind 8): no state hash moves. `ExchangeOpened` and `DecisionView::Exchange` lose
the field. **The refusals:** the garrison named without an exchange is `NotTogether` outside a
decision and `DecisionOpen` in any other, as before; "another map garrison" (`DecisionOpen`)
cannot be named any more. One answer moved for a command nothing sends: in a meeting with an ally's
hero, a move from a map garrison onto the ally's stack of the garrison's creature was `DecisionOpen`
and is `AllyHero`, as for every other stack (the old answer told the garrison's creature).

**The computer** (`cross-lane`): `Bar::MapGarrison`, `Side::Garrison`, `Met::Garrison` units, read
through `GameState::exchange`; `choose_fair` gives the world's command as it stands (`in_game`,
`GameState::index_from_world` gone). `POLICY_VERSION` 37 (no choice moves), `MEMORY_ENCODING_VERSION`
22 (the garrison's u32 gone from a step's slot, an exchange's side, a meeting's met). **The wire:**
protocol v155, `ArmyRef::MapGarrison {}`, `Decision::Exchange` and `ExchangeOpened` without
`garrison`, the fold by the open decision. **Replays:** format v43, `m:<slot>`; v13's `m<index>:` is
a bad command. **The map client:** `Whose::MapGarrison` a unit, `army::Garrison` its owner alone.

**Exit criterion 4, the search** for other indices in views, events, errors and commands: none of
an object of the static map. The other decisions that keep one (a mine's guards, a Hill Fort, an
Altar, a market, a hire's source, a Prison) are shown by type and anchor (`HireSeen`, `MarketSeen`,
the views' `object_type` and `anchor`), the goal's monster by nothing (`GoalView`). Named by an order,
each by its own decision and none an object's index: a town by its `TownId` (its place among the
map's towns: ADR-0028 point 3, `06-security.md`'s own line), a hero by its `HeroId`, a map's or a
town's timed event and a map's rumour by the message's place in the map's list. `SetupError` and
`ImportError` name an object by its index to the host that builds the map, no player.

**Tests:** `h3-adventure`: the garrison handed in is the one that changes, none, the group, a
blocker or an index past the objects refused with nothing changed; the exchange's tests as they
were. `h3-game`: the garrison refused in a meeting and in an army dialog, alone before and after
its exchange, the group with it `NoGroup`; an ally's garrison's exchange closed by the computer; the
fair variant's whole exchange on a world whose garrison has another index, each command the same
from the world's own twin and applied to the game (E31 T6g's case); two exchanges open at once in one
turn group, each command, range and listing its own player's garrison's; the worlds' comparison lost its
gap for the index (`h3-game`, `h3-sim`). `h3-map`: the exchange plan's malformed eighth names the
group for the garrison (it named another index); the hygiene property compares an exchange whose
garrison has another index in the twin game like any other, where it ended before. The wire's round
trips, the fold and the replay text amended.

**Replays:** a conversion of every golden (`format = 43`; `m<index>:` to `m:` on nine lines of
`garrisons-exchange-s1`, `-won-s1` and `-passage-s1`): all 186 of `fixtures/replays/adventure` and
`original` verify with every hash as recorded. **Measured** (callgrind, against `master` dfd2e55
measured in the same sandbox): `manage-army-12` 411 800 344 Ir for 415 495 621 (−0.89 %: `held`,
`plan_army` and `split_range` on the smaller slot; −1.15 % on its baseline),
`computer-turns-towns-36` 23 570 983 792 for 23 571 213 300 (−0.001 %). Clippy, the workspace's
check and the tests of the eight crates pass, `h3-map-view`'s too; the crates on SDL do not build
in this sandbox (its build packages are missing), CI's clients run builds and tests them.

**On the stack** (after T37, T38, T41, T39, T40): the index is `Beside`'s fourth variant, next to
T41's `Ally`; `turn::meet` builds its `Meeting` with the index-free `Met`. The goldens converted
from format 42, the same nine lines, T39's and T40's new ones with them. CI's full verify and the
clients' run green on the branch at T41's head (24278b740), coverage whole.

**The review** (a second agent, by reading): the security doc's old sentence on "the one exception"
gone, the two open exchanges' test, the texts that still named the index. An older leak met there
(`check_gift`'s merge test read the stack of any army named before the armies are admitted) went to
T41, which closed it.

### T42, the layered step's tuning (2026-12-22, `adventure/e12-t42`)

Decision 29 (b), in the cut by decision 89; design note §67 ("Built at T42"); no rule, version, stub or
question. Base: T38's head (f025ebb21); the measures against `master` dfd2e55.

**The profile first** (a throwaway counter in `expand_layered`, never committed): what the steps that
asked `AdventureState::passage` met.

| Share of the passage's calls | reach-lifted-xl-144 | random-play-duel-36 | random-play-sea-36 |
|---|---|---|---|
| calls | 3 736 400 | 1 580 683 | 2 951 024 |
| a free land tile | 49.5 % | 51.2 % | 63.5 % |
| a hidden tile | 30.9 % | 35.1 % | 12.7 % |
| plain water | 7.6 % | 3.6 % | 22.4 % |
| an object's blocked tile | 7.0 % | 5.7 % | — |
| explored rock | 0.7 % | 0.8 % | — |
| met: a visited object, a hero, a boat | 4.3 % | 3.5 % | 1.4 % |
| **of all: could improve nothing** (the tile's one node has at least the points less the price) | 71.6 % | 74.1 % | 79.1 % |

**Built** (`h3-adventure`, `reach.rs`; one design): `Ground`, what a tile is to the search, found by
`Search::ground` when it first meets the tile (the explored grid, the live tile, `occupied`, the
terrain) and kept for the query, one byte a slot of the window: `Free` a stop alone, `Over` a pass
alone, `Closed` neither, `Hidden` at most a pass, `Met` anything. `expand_layered` prices its eight
steps at once (`Search::prices`: a step reads of its target only whether it has a road), so that it
knows the most points each can leave; a step whose target's only node has as many is passed over
before the tile is read, and `passage` is asked for `Hidden` (so `Fog` stays there), `Met` and a
water walk's steps up off an object's tile (ADV-OBJ-004). A `Met` tile is never cut: a boarding's
conversion can leave more than the step does. The order of the steps, the ties and the queue are as
before.

**The rounds** (against `master`, the same sandbox):

| Round | What | reach-lifted-xl-144 | duel-36 | sea-36 | reach-xl-144 |
|---|---|---|---|---|---|
| T38 (the base) | — | +0.19 % | +0.14 % | +0.18 % | +0.02 % on the baseline (CI) |
| 1 | the design whole | −56.41 % | −39.61 % | −37.53 % | +0.99 % |
| 2 | `search_layered` out of line | | | | −0.00 % |
| 3 | as 2, the comments final | −56.36 % | −39.82 % | −37.73 % | −0.00 % |

Round 1's walker: `Reach::search` +1.8 %, the walking loop's code moved by the one new `Vec` of
`search_layered`, which was inlined there; `#[inline(never)]` on it gave `master`'s code back.
`passage` is called at 10.6, 9.3 and 4.6 % of the steps it was. **The computer:** its searches
(`search.rs`, the ai lane's port) ask `Pricing`, never `passage` or `Ground`, so they neither gain
nor lose: `computer-turns-towns-36` 23 614 608 930, T38's 23 614 580 332 to the noise (+0.18 % on
`master`, T38's own).

**Re-baselined** (CI's bench job on 97f4f258b, against T38's run on the same machines; no other
gated workload moved by more than 0.05 % but random-play-trades-36, −0.96 %): reach-lifted-xl-144
−56.44 %, reach-banks-xl-144 −34.74 %, random-play-duel-36 −39.90 %, random-play-end-duel-36
−38.14 %, random-play-sea-36 −37.85 %, random-play-banks-36 −18.47 %, random-play-spells-36
−11.77 %.

**Tests:** `by_passage` (`reach/tests.rs`), the search with every step asked of the passage and
priced by itself, is the oracle: `the_query_and_move_hero_agree` compares each flight's and water
walk's reach with it on its random maps (both settings of `ADV-QUIRK-15`, hidden tiles, boats,
heroes, towns, Sanctuaries, objects taken, obstacles on the water; the hero's points and fewer), to
the node: points, ways, passes; a fixed twin meets every ground, and a boarding that leaves more
than its step (free boarding) keeps the `Met` tiles from the cut. The review's own comparison with
the former search: 71 285 queries on 20 000 random maps, no difference. The random games of the three workloads are `master`'s (the
same steps and queries). **Replays:** all 186 adventure goldens verify, none moved.

### T46, a specialist's upgrade away from a town (2026-12-22, `adventure/e12-t46`, `cross-lane` server, ai, town, map-client)

The one stub E12 still held, `TWN-STUB-32`, found by the audit and built on the user's answer
(ADV-Q79 (a), decision 92): Gelu and Dracon upgrade their stacks wherever the original's creature
dialog opens with the hero, not only in a town.

**The reading, a second look** (survey `E09-hero-buildings.md` §8.5; the address map): the four callers
that pass the hero and no town (0x4DDA3F the hero screen, 0x5AF459 the meeting, 0x51F02A the Kingdom
Overview's heroes page, 0x5D4D21 the garrison dialogs) pass the hero in whose army the clicked stack
stands. So in a meeting each hero's specialty meets its own stacks alone; an army dialog's group and
a Garrison object's army have no hero and are offered nothing; a garrison hero has it from the hero
screen its town opens (0x5D4F23), not from the Overview, whose list is the heroes on the map
(0x51EA30). `creature_dialog` reads no tile, boat, day or movement point, and the button is the
acting human's alone (0x5F47F0), never open in a battle. VCMI 1.7.5 is the same rule (a hero's army
anywhere, the owner's alone); the wiki has the prices and is silent on the place. **The computer** has
none: `docs/exe/map.toml` names its upgrades at the Hill Fort (`ai_hill_fort_visit`) and in a town
(`ai_town_upgrades`) alone, no hero army's, and none of the 30 functions that read the specialty table
0x679C80 is the computer's; nothing built for it.

**Built** (GAM-MAN-004): `Manage::Upgrade { hero, slot, target }`, a management command, so given
exactly when the hero's army may be managed (`check_managing`, `Together::admits_heroes`: the turn, or
a meeting, a dialog or an exchange that holds the hero) and listed per hero (`legal_management`, before
the dismissal). Checked in `state/specialty.rs`: the hero the actor's, on the map or in a town's
garrison, the slot and its stack (the army commands' refusals), the target its specialty's
(`ManageError::NoUpgrade`), the price held (`CannotPay`). The price, the payment, the write and what is
told are the town's own: `town::upgrade::pay_and_turn`, which both commands call; a hero's stack is
written by `h3_adventure`'s new `turn_stack` (`transform_stack` calls it). `manage_checked` gives the
game's error now (`From<ManageError>`), as this is the one management command with a price. Protocol
**v156**, the adventure replay format **v44** (`<player> upgrade <hero> <slot> <creature>`). No event,
no hash and no policy version is new. The env has no management command, so none for this one: its
policies reach a specialty's target in a town alone, as before. The clients never match a `Manage`
whole: nothing changed there, and the button is the map client's to draw (its inbox).

**A call of its own** (A-87): in a hot seat the original's exchange selects a team-mate's stack too
(0x5AF31F to 0x5AF364), so the acting player may dismiss it or upgrade an ally's specialist's at its own
price; in every other game type the owner must be the viewer. Refused always (`AllyHero`), also to the
computer that takes from an ally (`ADV-QUIRK-90`): one rule for every ally, as decision 90.

**Tests:** `h3-game`'s `tests/specialty.rs`: alone, at sea, without a point, the last stack, the whole
treasury as the price; the meeting (each its own, a stack lent and given back), the exchange, the army
dialog, an open offer; an ally's specialist four ways (the flag, the seat), its owner told red's
hero's view; every listing equal to what `apply` accepts of 24 slots and targets; and a visitor and a
garrison hero, event for event the town command's. `h3-map`: the oracles of the random games
(`check_specialist`, the price in `check_conservation`), an arbitrary upgrade in 4 of 256 commands,
the specialist's map. The wire's round trips, the replay text and its bad lines.

**Replays:** the new map `e12-specialist-36.h3m` and its golden `specialist-upgrades-s1` (four upgrades
alone, in a meeting and in an exchange, 6 100 gold); every other golden's header at format 44, one
line each; all 189 of `fixtures/replays/adventure` and `original` verify, no hash moved, no random game
either (`legal_commands` is as it was). **Measured** (CI's bench on this branch against its run on T44's
head): `manage-army-12` 417 482 681 Ir for 417 434 931 (+0.01 %, one lookup of the specialty a
listing), `legal-trades-36` 88 348 853 for 88 346 117 (0.00 %).

**The review** (a fresh agent, by reading and in the executable): the rule right; the files and texts
then still missing, the refusal's text, the equality of listing and check, the ally's view and the hot
seat's clause added on it.

### T45, the audit of increment 4 and of E12 (2026-12-22, `adventure/e12-t45`)

Written on T44's head, beside the last fixes of T39 to T44 and T42, finished on the integration
branch `adventure/e12-increment-4` (decision 93). By reading, file and test for each criterion; the
engine's traces and the sweep are the two things run. Docs only, no engine change.

**Increment 4's criteria** (design note §71):

| # | Holds | By |
|---|---|---|
| 1 decision 27's rows | yes | the table below; `AI-STUB-5`, `-24`, `-25`, `-39` gone from `docs/stubs.toml`, no marker left in the code |
| 2 the seat's own mark, four ways | yes | the second table; no human's command, listing or price moved: of the 186 goldens before the increment only the header's lines moved (`ruleset_hash`, `import_version`, `format`), nine command lines written anew (`m:<slot>`) and `adventures-of-jared-haret-s1`'s hashes (its map's patrols are in the map's content hash). Two refusals of a human's give another reason, both leaks closed in a meeting with an ally's hero: a move from an enemy's army (T41) and from a map garrison (T44) onto its stack |
| 3 the sweep | yes, since T39's last fix | below |
| 4 the views, no index | yes | the patrol to its owner alone (`patrols.rs`, `its_owner_alone_sees_a_heros_patrol_not_an_enemy_nor_an_ally`), the ally told its hero's changes alone (`allies.rs`, `what_a_computer_takes_from_an_ally_s_hero_is_told_to_its_owner_as_its_own`), the fog's moves offered by no query (`computer_fog.rs`), `FlyTo` telling nothing past its stop (`flight.rs`, `a_flight_stopped_before_the_unexplored_tells_nothing_of_it`); the index: T44's search, its review's and T45's agree, every index field of `h3-adventure`'s outcomes and visits stops at the game (`HireSeen`, `MarketSeen` and the views' type and anchor), the wire has none; two exchanges at once (`garrisons.rs`, `each_of_two_open_exchanges_names_its_own_player_s_garrison`) |
| 5 the tuning | yes, inside its aim | T42: `reach-lifted-xl-144` −56 % (aim −20), `random-play-duel-36` −40 % (−15), `random-play-sea-36` −38 % (−12), `reach-xl-144` −0.00 % |
| 6 the gates | yes | ADV-MOV-015, -016 and GAM-HER-007 with their sources, `rule:` and `covers:`; the amended rules' rows; the ledger's 89 to 93 each name tests that exist; CI's full verify and the clients' run green on the integration branch (e2baa8088, `master` with E22 merged in); the reviews (below); the ADRs and the security doc as built |

| Decision 27's row | Closed by | Rule, quirk |
|---|---|---|
| 9, the fog | T38, copied, a flag of its own | ADV-MOV-015, `ADV-QUIRK-89` |
| a flyer's guard at a stop | T39, `FlyTo`, for every player | ADV-MOV-016, `ADV-QUIRK-72` |
| a step not paid in mid-flight | not copied, fixed | `ADV-QUIRK-91` |
| 4, the free Dimension Door | T38, copied | ADV-SPL-007, `ADV-QUIRK-92` |
| 3, a boat from afar | §59: no asymmetry, nothing to build | ADV-SHY-003 |
| 6, the patrol | T40, copied, the map's data | GAM-HER-007, `ADV-QUIRK-93` |
| an ally's hero met | T41, copied, a flag of its own | GAM-TEM-003, ADV-GAR-003, `ADV-QUIRK-90` |
| a side always loose | T41, copied | GAM-BAT-001, `ADV-QUIRK-92` |
| an explorer's 50 points | §65: built by E31 T5h | ADV-MOV-014 |
| 5, the Castle Gate's jump | the town lane, E09 T89b1 | TWN-CGT-002, `TWN-QUIRK-38` |
| 7, the artifacts' price | the merchants the town lane's, the Black Market T41 | ADV-MKT-007, `TWN-QUIRK-38`, `ADV-QUIRK-92` |

| Rule | The mark it reads | Tested for a computer's and a human's seat, with the flag on and off |
|---|---|---|
| the fog | `Seat::human` (`computer_alone`) | `computer_fog.rs`, `a_computer_s_hero_moves_into_the_fog_and_a_human_s_does_not`; the walk's `the_original_s_computer_alone_walks_into_the_fog` |
| the Door | the same | `door.rs`, `the_original_computer_s_door_asks_for_no_points_and_takes_none`; `casts.rs`, `the_original_computer_s_door_leaves_an_anti_magic_garrison_and_spends_no_movement` |
| the ally's hero | `GameState::human` (`takes_from_allies`) | `allies.rs`, `adv_quirk_90_a_computer_s_meeting_takes_from_an_ally_s_hero_a_human_s_gives_alone`; the policy's `an_allys_hero_is_met_as_an_own_one_by_a_computers_seat_with_the_flag` |
| the loose side | the side's `human` flag | `battles.rs`, `adv_quirk_92_a_computer_s_side_stands_loose_whatever_its_hero_s_formation`; `siege.rs`, `adv_quirk_92_a_computer_s_or_a_neutral_town_s_garrison_stands_loose` |
| the Black Market's price | `GameState::human` (`trader`) | `markets.rs`, `adv_quirk_92_a_computer_buys_at_a_black_market_at_its_own_price_and_trades_as_a_human` |
| `FlyTo` | none: every player's | the walk's `a_flight_with_its_stop_is_any_player_s_never_listed_and_leaves_what_the_walk_s_stop_leaves`, `no_hero_is_ever_left_in_mid_flight` |
| the patrol | none: the policy's own, on any seat | `plan/tests/patrol.rs`, `a_patrolling_hero_s_candidates_lie_inside_its_patrol_on_any_seat`; `tests/patrol.rs`, `no_command_is_refused_or_left_out_for_a_patrol` |

A take-over ends the rules and a hand-over starts them:
`a_take_over_ends_the_computer_s_rules_and_a_hand_over_starts_them` (the fog, the Door), `allies.rs`'
`a_computer_takes_from_an_ally_s_hero_only_while_its_meeting_is_open_and_the_seat_its_own`.

**The sweep** (criterion 3; a second agent's, a throwaway print, never committed; `h3 ai sweep`,
`base:faithful`, difficulty 3, 160 maps, 56 days, 41 664 computer turns; §54 played 40 of its maps for
28 days only):

| | §54, §60 | T45 |
|---|---|---|
| Problems (refused, stalled, hung, panicked) | none | 1 refused command, none since T39's last fix |
| Stretches, flights among them | 1 254 012, 1 209 | 1 427 321, 2 082 on 18 maps |
| With a hidden tile | 72, each cut short by the fog | 32 on 16 maps, each moved: **0 cut short** |
| Flights stopped beside a monster and going on | 13, each fought | 28 by `FlyTo` on 6 maps: **0 fought**, no `MoveHero` in its place |
| Flights not paid | 5 | 16, each at its first step: **none in mid-flight** |
| Dimension Doors | 76, each paid for | 130 on 19 maps: **0 paid for**, 12 with fewer than 300 points left |
| Patrolling heroes (17 on 10 maps) | not kept | 1 424 searches: **0 destinations outside**; the 6 of radius 0 never moved |
| Meetings with an ally's hero | 1, left at once | 2, both exchanged |
| A computer's or neutral sides tight by the map | 2, tight | 3: **0 stood tight** |
| Choices at a Black Market | 805: 406 the same one unit cheaper, 19 another, 114 only at the computer's price | 745: 402, 19, 22 (T41's reason: bought at the first visit) |

- **The refused command** (*Search for the Grail*, day 32): a flight over the water a Derelict Ship is
  entered from (T39's entry; ADV-Q80). By reading, `master` dfd2e55 has the same lines, so it is older
  than the increment. No refusal with af23860cc, the same final hash.
- **Which code:** the 160 maps ran on T40's head (dcba6f4a6); the 22 maps with a
  flight, a hidden stretch or the refusal again on the finished branch, without the print: no problem,
  each on the same final hash.
- **The rules off** (24 maps, 28 days): `strict-fixed` ends every flight into the fog, fights at every
  stop, pays each Door, leaves the ally and keeps the human's price; no problem. The fair variant: no
  problem, but it met only the patrol, so it shows nothing of the other rules (the fixed tests do).

**The original's traces** (§72: to be compared again after T38 to T41, E31 T5d's): the original's
three runs are not in the repository, so the engine's side was compared with the engine they were
equal to. `h3 ai trace` over T-A, T-B and T-C (compiled from `experiments/specs/E31-trace-*.toml`;
seven days, their difficulties 1, 3, 2) by `master` dfd2e55 (`POLICY_VERSION` 32) and by the stack
(37): byte-equal, once on T44's head and again on the finished branch (45e8fa021), so days 1 to 7
stand as E31 T3g, T4e2 and T5h left them. All 189 adventure goldens verify on the same build.

**E12's own criteria** (`E12-map-objects.md`):

| # | Holds | By |
|---|---|---|
| 1 every class typed, scenery or refused | yes | `original_data` as T40 ran it (the import and the packs unchanged since): the 160 maps imported and valid; typed 99 891 objects of 127 classes, scenery 278 559 of 37, heroes 284, boats 118, the Grail 21, any other 0; an unknown class refused (ADV-OBJ-012); the generated maps by the same rule (the rmg census at T9 and T19) |
| 2 the quests | yes, as T20 closed it | ADV-QST-001 to -013, `quests.rs`, `quest_visits.rs`, `quest_guards.rs`, `quest_records.rs`, `quest_log.rs`, the property `random_visits_complete_each_quest_once_and_take_nothing_else`, the goldens `quests-hut-s1`, `-guard-s1`, `-monster-s1` |
| 3 the information objects and the four spells | yes, as T35 closed it | ADV-INF-001 to -008, -010 to -012, `information.rs`, `glance.rs`, `disguise.rs` with its property, `world_view.rs`, `visions.rs`, the six `magi-*` goldens |
| 4 the stubs | yes, since T46 | `ADV-STUB-19`, `-24`, `AI-STUB-10`, `-20`, `-23` closed; E09's inheritance: `TWN-STUB-13` closed (T30), `-25` closed (E24 M6 T6c1a), **`-32` found open without a task**, closed by T46 (decision 92) |
| 5 the inbox | yes | T1's notes placed at T2 (`QUEUE-ARCHIVE.md`), the last, the latent seeds, by T43; `QUEUE.md` under 5 KB |
| 6 the performance notes (survey §5) | yes | the gates' pairing, the month's walk and `h3_map`'s tests in CI closed with §5's numbers (T2); the landing's points once a query T7 (`reach-sea-xl-144` −7.28 %); the layered step T42 |
| 7 the gates of the four increments | yes | the audits T11, T20, T35 and this one |

**Found and mended:**
- the catalog named the quirk of few of E12's rules: `quirks` links for `ADV-QUIRK-72`, `-75` to `-85`,
  `-87` to `-89`, `-91` to `-93` on the rule each belongs to;
- ADR-0017 point 9 had no line on increment 4's versions, ADR-0030 still said that the policy plans as
  a human until each lane decides, the security section still "to be built";
- the lane HANDOFF named `ADV-STUB-23`, lifted by E09's Dig, as open; T39's entry here ended in a
  placeholder.

**The independent reviews** (fresh agents, by reading, two with probes): T38 to T44 and T46, each
once, T39 twice. T42: 71 285 queries on 20 000 random maps, the former search against the new one, 0
differences; two test gaps (water an object blocks, a free boarding), closed with a hidden column. T43: nits
alone, on the integration branch since #1767 merged before them (a town event's Stables give their
points once, a dead arm of an oracle gone, three comments). T46: the rule right, its gaps closed. T39's second: a must-fix in the policy, not the engine: beside a monster on a hidden tile the
walk's `FlyTo` flew past its stop, and the next command was refused. Fixed (T39's entry, "After the
second review"): the walk takes a path only if the engine's may be stopped on that very tile, and the
fair variant names no hidden one; both of the review's cases are played to the walk's end.

**The user's answers** (2026-12-22): `FlyTo` as built (decision 91, ADV-Q78); `TWN-STUB-32` built here
as T46 (92, ADV-Q79); one combined pull request for T39, T40, T44, T42, T46 and T45 (93).
**Open for the user at the close:** ADV-Q80, from the sweep: a computer's flight over the water a
Derelict Ship is entered from, which the engine refuses (D-46) and the original's computer makes.
Built so that no command is refused: the walk ends for the day. Answered the same day (decision 94):
T47, below.

**T46 against the criteria:** the rule reads no seat's mark, being every player's as the original's
dialog is every human's; it is tested for a computer's and a human's seat where the two could differ,
at an ally's specialist (`an_ally_s_specialist_met_is_never_named_not_by_a_computer_that_takes_from_it_either`).
The hero is the trusted actor's, the target is compared with the specialty's, the price is the core's,
and each check precedes the first write. The listing is held to what the command accepts, over every
slot and target. The payment and the slot are told to the actor alone, and no index is in it.
GAM-MAN-004 has its reading, VCMI, the wiki and its tests; its golden is `specialist-upgrades-s1`;
`TWN-STUB-32` is gone from the registry and the code, so no stub names E12.

**The close:** increment 4 to `E12-archive.md` (decisions 81 to 93, T36 to T46), the epic done, the
queue's task list emptied (its entries as queued: `QUEUE-ARCHIVE.md`), the HANDOFF rewritten; ADR-0016,
-0017 and -0030, `docs/06-security.md`, the README's row (4/4), the backlog, the global HANDOFF and
`docs/08-work-process.md` with them (decision 93).

### T47, a computer's flight over the water an object is entered from (2026-12-22, `adventure/e12-t47`, `cross-lane` ai; after the close)

The user's answer to ADV-Q80 (decision 94): (3), as the original, under AI-QUIRK-1's flag
(`ADV-QUIRK-92`, with the free Dimension Door). D-46 closes a water tile an object is visited from to
every flight; the original has it so for a human's mouse path, while its computer's search goes past
any object entered from its own tile (0x56AF27) and the step asks no seat (0x481C44).

**The engine.** `plan_move`'s second look at a move every player's rules refuse, T38's
`plan_into_the_fog`, is `plan_of_a_computer` now, for either of a computer's two rules: into the fog
(`ADV-QUIRK-89`) and over such water (`computer_flies_over_entrances`: a seat not human, AI-QUIRK-1's
flag), both on one path where both flags are on. `plan_by` asks `over_entrance` (`#[cold]`) for a
step `passage` refused as blocked: a flight, onto water, a visitable tile whose object the search goes
past (`search::goes_past`, by the search's own classes, so the two agree: a Derelict Ship's, a
Cartographer's; from a stop node a monster's, decision 95 below; no pickup's or Whirlpool's): a pass,
never a stop. `passage`, the reach, the
route, the listings and a human's moves are untouched, and a refusal keeps the first look's reason.
`MovePoints::is_a_computer_s_alone` tells a caller that only the second look took the move.

**The policy** (`POLICY_VERSION` 38). `Walk::stretch` and `passing` needed no new step: the engine takes
the stretch they planned. The fair variant refuses itself what a human would be refused: its walk ends
before the tile, and `passing` names no next stretch over it. T39's end of the walk stays for the flag
off and a human's seat.

**Tests.** `computer_fog.rs`: four ways (the seat, the flag) by `MoveHero`, `Walk` and `FlyTo` at every
stop; the points as over plain water; a stop on the tile, a water walker, a pickup's water and a monster's
amid open water refused; the reachable tiles the same for both seats; with the fog's flag the four combinations on
one path, the ship's own tile hidden too; a Whirlpool's water and a hero in refuge on a Sanctuary
refused as before. The policy: the strait four ways (across on the first day; else the walk ends, on by
another path or standing), the fair variant beside a monster and in the open.

**The independent review** (no must-fix) found the same standing hero before **a monster on the water
beside the shore**. The search enters it from a tile the hero may stand on (0x4B2CE5) and from mode 4
goes on past it (`pathfinder_pass_through`'s case 54, 0x56ACF2), and the original's step lets the flyer
through; the engine refused it, decision 94 being for entered objects. Amid open water the search does
not enter it, which is all my own probe had shown (the monster on the second water tile), so this entry
first said that no such case was left: wrong. Rare: 4 monsters beside land in the shipped maps
(`E08-sea.md` §7.2), none met in T45's sweep. **The user's answer to ADV-Q81 (decision 95): as the
original**, so `goes_past` takes the monster from a stop node, as the search does; `over_entrance` is told
the node the step starts from. No guard is met on the way, and the flight's end is guarded as over plain
water (a monster on the water guards water alone, ADV-MON-005). Tests: `computer_fog.rs`, four ways, the
end beside a monster on land fought as over plain water; the policy, the review's strait, across on the
first day, else on the shore each day. The review's nits, in the comments: `passing` tries the tiles
around where the next stretch crosses such water unpaid (the first look's reason is the one told), and
with `ADV-QUIRK-15` off a hidden entrance cuts the flight as a human's (no shipped profile has the two flags
so).

**Replays.** All 189 adventure goldens verify, none moved. *Search for the Grail* again (faithful,
Expert, 56 days): no refused command, final hash `0xe538873125ae1d46`
(before, whether the command was refused or the walk ended there: `0x1b8cdda42f6cc572`). Both once more
with the monster's water: the same.
