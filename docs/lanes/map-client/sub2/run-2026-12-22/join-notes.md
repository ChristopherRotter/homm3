# join notes
- 12-28 20:05 started; read briefs
- crest and master (f15a8b79a) merged, conflicts resolved, building (join-c1.log)
- clippy of the merged tree ok; reviewing (step 2)
- review: fits #1828 (its start question is the client's own, `Before::events`; ours the engine's open decision): two things, not one. Fixes under way:
  F1 `before::close_open` closed a visit's decision when `waits` (now only what has no visitor); F2 `level_open`/`levels_after` told two heroes' same level apart by hero; F3 test: a network save with a level-up open, loaded (Loopback::loaded);
  F4 to register (server lane inbox): `GameSession::loaded` answers a held human's level-up by default when another colour changes hands. F5 to register: a server's run-out of the last level after a guards' battle does not lay the rest (reward) out (`resting`), window.rs run-out branch.
- F1..F3 + the start question's window (paint::start_asked, `lasts`) done, tested, committed, pushed.
- runner's message (12-28): build MCL-STUB-222 (hidden battle's question at a view's re-open asked), build F5 (run-out lays the battle's rest out), F4 as branch `server/loaded-held-level` from origin/master (or quote the decision). Then gates.
- F4: documented decision of M8 (design-m8 §8.63 "as built", line ~5761: "a level-up that holds the game when a colour changes hands is answered by its default first, as the engine lets nobody else act then"; protocol test a_level_up_that_holds_the_game_is_answered_before_a_colour_changes_hands): left, quote in the report.
- now: MCL-STUB-222 (started 12-28 ~21:00, one hour at most)
- unseen.rs (STUB-222) written, compiling; test still to write (play/tests/opened.rs or rejoin.rs)
- STUB-222 built (window/unseen.rs, before::Before::Asks, hidden::asked/ended, test in play/tests/opened.rs ok); its window check: `AGAIN=1 clients/map/games/quick.online.window.sh` (new variant) running, log join-q1.log. Then: F5, stub/doc edits, step 3.
- 222 window-checked (AGAIN=1 ok, all exact). F5 built (window::rested), its game choice.online.window.sh to run (join-ch.log) once release (join-rel2.log) is done; docs for 222/F5 pending
- F5 + 222 committed, pushed. join-r.sh running (choice.online.window.sh -> join-ch.log; then all 32 town games -> join-r.log, join-logs/, shots out/join-<game>). h3play.py already has `expect` (a file with one also fails on AMISS lines): plan: add `expect (N commands, day D, ` to every town game.
- town games stopped, origin/master (8c19b3980) being merged
- merged origin/master again (32c9ffa2e, T11): clippy ok; join-t3.sh running (client tests, view lib, release build)
- merged tree: client tests all ok, view lib ok but my sequence test's order (fixed). join-t4.sh running (log join-t4.log): clippy, release, choice online, all town games. MCL-STUB-223 registered (another human's turn's line and name). QUEUE, archive, stubs edited; TODO: expect lines in town games, TRAPS, log entry, HANDOFF session, then drawn, played, check.sh, docs checks.
- run-out fix in engine/played.rs (a default's LevelGained batch is the battle's rest; test in tests/engine.rs): release must be rebuilt, choice.online rerun (keys: Return closes the joins box first), then all games again with expect lines
- expects written into all town games (join-exp.py); town-list-three repaired (Tavern's Escape); release rebuilding (join-rel4.log); then rerun: choice.online, choice-event, choice-garrison, all town games, judgement-day
- docs written (TRAPS, README capture, log entry with RESULTS placeholder, HANDOFF session). waiting: join-g.log (games rerun + judgement-day), join-d.log (drawn). then: choice-garrison + choice.online + town-list-three rerun, commit, check.sh (moves original-data aside), docs checks, exe checks, fetch, push, report
- master moved again (7cd58af44, #1834 #1835): merging; games to rerun on the merged release; drawn (before this merge) nearly done
- merged 7cd58af44 (a78f7c0f3) + spoils/assembly at a run-out and before a view (window::spoiled), clippy ok. join-t5.sh: client tests, release, view tests; then join-g.sh (all games) and drawn whole again on the final tree (first drawn whole: all same but 23 new entries of master's drawn by the old binary); then check.sh.
- 22:55 session resumed: view tests ok; choice.online ok, choice-event ok on the final release; committed, pushed. Restarted join-g.sh (garrison, town games, judgement-day) and drawn (join-d3.sh -> join-d.log, join-drawn.log)
- FOUND: view hung for ever (Ways::known: two stands asking in one ms) after the garrison's exchange closed with the mouse over a far tile (M8's #1827); fixed in reach/ways.rs + test. The release must be rebuilt again (after drawn: debug bin in use by drawn), choice-garrison rerun
- drawn whole on the final tree: exit 0, 0 not the same. Building release with the ways fix (join-rel6.log)
- ways fix in the release (23:38). judgement-day running (join-g.log). rerun choice-garrison, town-dialogs on :79 by join-p2.py
- merged master again (#1836-#1840). judgement-day still on the binary before it. Next: join-t7.sh: clippy, client+view tests with data; then check.sh with original-data aside (join-chk.sh), docs checks, push, report
- all games + judgement-day ok (exit by the refused walk, now expected); client+view tests with data ok on ee4c30cc3. check.sh running: join-chk.sh (original-data moved ASIDE to /home/claude/original-data.aside: move back after a restart), log join-check.log
- check.sh all gates passed (100 %). merged #1841. final release build + few games: join-f.sh -> join-f.log; then log RESULTS, push, report
