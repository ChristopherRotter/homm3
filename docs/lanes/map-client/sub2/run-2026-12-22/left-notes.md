# worker left: notes
- 1 (MCL-STUB-206): read; sequence `hall-bar` being written/recorded; release build log /home/claude/left-build.log
- Item 4 arrived (coordinator, by message): /home/claude/briefs/findings-t6e12.md, T6E-1..11, after items 1-3, same branch,
  one commit per finding or small group; verify each against code+original first, a rejected one gets one line why.
  T6E-1: also services.rs transformer_bar, tests for both. T6E-3: no workaround of the engine's gate: MCL-Q (options, recommendation;
  docs/06-security.md, town lane's decision 119) + stub of my range + correct §7.69 and design-m8 §8.25's row.
  T6E-4: reviewer's fix, provisional. T6E-5: hire_input too. T6E-9: tests test what they say. T6E-10: price from the rules' town params.
  Correct wrong sentences of §7.65, §7.69, §7.71, map.toml, the log line in place; own record in §7.84 and my log entry.
  Keep fixes small and local (market/gate workers touch the same functions); say in the report if a shared helper is the right fix.
- 1: model + compose + play host edited (hall.rs, town_screen.rs, town_play.rs, town_frames.rs), tests and recording still to do.
- 2: plan: heroes.rs stages the garrison hero (setup pos = entrance, Enter, visitor walks in), Ask::Build with --engine gives levels::visiting.
- 3: engine tells the town's owner TownChanged (vortex flag cleared), HeroChanged to the hero's owner alone.
- hall-bar recorded twice (ok), kept in map/town/timelines/hall-bar{.txt,-live.toml}. Items 1+2 code in the tree (uncommitted; /home/claude/left-items12.patch).
- Edits of items 3 and 4 are written in the scratch copy /home/claude/left-src (h3-map-view, h3-map-client), synced into the tree before the build.
- wip commits pushed (coordinator's order: push at every step, red allowed)
- resumed after a server restart 10:07; clippy job (left-chk.sh, log left-chk.log) still waiting for a slot; docs 7.82-7.84, log, TRAPS, README, h3map.py's reason list next
- 12:45 left-run.sh started: clippy, tests, the seed search (log left-run.log, left-test.log, left-search.log); it appends left-search.rs to town_frames.rs and restores it from left-tf.bak: never commit that
- coordinator 14:00+: shipyard-poor and tavern-hire are unexpected in played_town_sequences on master too: find why, fix the replay or add the reason to their engine key
- engine_seed 4155 (both level sequences) found; left-run2.sh runs release build, played (all), drawn (all), clippy, tests (left-run2.log, left-played.log, left-drawn.log, left-test.log)
- played: 9 unexpected found, 8 are exact now (drop `engine` of castle-panel-hover, -panel-right, -split, -exit, castle-visit, castle-swap, hall-build-stables, hero-right); hall-bar 1800 fixed in source (needs release rebuild). castle-space stays (the kept part after a swap lost the visitor: the write's artefact). Look at scholars/dungeon-levels/hero-screen diffs (bbox).
- 14:37 tests+clippy green; left-run3.sh: search again with kept_setup (the first lacked it; engine_seed 4155 wrong), then the release build; then drawn/played hall-bar, scholars, dungeon-levels; play game town-build
- all done 15:15, final report next
