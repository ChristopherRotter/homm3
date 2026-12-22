# r6 notes
- plan: (1) h3-game town/upgrade.rs: UpgradeOffer + upgrades(), TownScreenView.upgrades; wire TownScreen.upgrades; client reads (creature.rs upgrade()).
  (2) GameEvent::TownCreaturesAdded{player,town,event,creature,count} per line, before TownChanged; client fired.rs reads; before_start dropped (of needs only names/heroes).
  (3) start: own_heroes().tell after start_group when it told something. (4) gone with before_start.
  protocol v152 (runner renumbers).
- 09:35 code of all parts written (engine, wire, client, tests), docs written (design 7.85/7.86, log with @@RESULTS@@ placeholder to fill, catalog, inboxes town/server/adventure). NOT compiled yet (slots busy). Test script /home/claude/briefs/r6-t1.sh -> /tmp/r6-t1.log
- left: compile/fix, tests, clippy both workspaces, gates (check-arch, stubs, docs, lane --cross-lane), replay castle-upgrade drawn, play game town-dialogs, town-events*, coverage, verify --scope town, commit+push
- 10:07 resumed after a server stop; edits survived; jobs t3 (then t4), c2 (then c3) queued, logs /tmp/r6-*.log
- h3-protocol 319/320, the event count 66->67 fixed (rerun that test); h3-map-view lib 1037 ok; t4 (workspace check, gates) running, then c2's client tests, c3 release build
