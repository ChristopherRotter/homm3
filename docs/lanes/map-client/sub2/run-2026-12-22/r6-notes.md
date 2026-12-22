# r6 notes
- plan: (1) h3-game town/upgrade.rs: UpgradeOffer + upgrades(), TownScreenView.upgrades; wire TownScreen.upgrades; client reads (creature.rs upgrade()).
  (2) GameEvent::TownCreaturesAdded{player,town,event,creature,count} per line, before TownChanged; client fired.rs reads; before_start dropped (of needs only names/heroes).
  (3) start: own_heroes().tell after start_group when it told something. (4) gone with before_start.
  protocol v152 (runner renumbers).
- 09:35 code of all parts written (engine, wire, client, tests), docs written (design 7.85/7.86, log with @@RESULTS@@ placeholder to fill, catalog, inboxes town/server/adventure). NOT compiled yet (slots busy). Test script /home/claude/briefs/r6-t1.sh -> /tmp/r6-t1.log
- left: compile/fix, tests, clippy both workspaces, gates (check-arch, stubs, docs, lane --cross-lane), replay castle-upgrade drawn, play game town-dialogs, town-events*, coverage, verify --scope town, commit+push
- 10:07 resumed after a server stop; edits survived; jobs t3 (then t4), c2 (then c3) queued, logs /tmp/r6-*.log
- h3-protocol 319/320, the event count 66->67 fixed (rerun that test); h3-map-view lib 1037 ok; t4 (workspace check, gates) running, then c2's client tests, c3 release build
- 11:20 master 22eb535ee merged, protocol v153 (briefs/r6-renumber.py renumbers), pushed. Running /home/claude/briefs/r6-f1.sh (root tests) and r6-f2.sh (clients tests, release), logs /tmp/r6-f1.log f2.log
- 11:55 F1(h3-server/h3-sim tests still running)/F2 pass on v153; play town-dialogs 43/43+52/52, town-events 65/65+72/72, town-events-seat 32/32+34/34 exact; drawn/played running (/tmp/r6-p1.log), then verify: briefs/r6-v1.sh -> /tmp/r6-v1.log
- 13:05 verify --scope town: only check-lane (branch read as town) and h3-map's latent seed failed; docs filled, committed. Running briefs/r6-m1.sh (seed on master's crates, then h3-map on mine) -> /tmp/r6-m1.log. If interrupted: git checkout HEAD -- crates
- DONE: all committed and pushed; targets deleted; report given
- merged master e17d9bbdd, v157, pushed; final runs briefs/r6-g1.sh -> /tmp/r6-g1.log, g2
- DONE at v157, pushed; targets deleted
