# market notes (E24 M7 T6e3)
- 08:58 docs read (design-m7 7.65-7.72, m6 6.37-6.40, traps); reading exe next.
- read: cases' tails (all three merchants: resource_bar_redraw, the click's end (selection, both bars, Split off), 0x5D4217 no hover; no town_screen_refresh; box GENRLTXT 274 + BLDGSPEC name, OK, centred no picture). Conflux: marketplace has no button 18 (faction test lacks 8). Marketplace click nothing on ally town / other's turn.
- release build started 09:10 log /home/claude/briefs/market-build.log
- 09:15 code written (model sequence/market.rs, map-view market open_at/waiting/open_waiting, h3-ui wait(), town_play/market.rs, town_frames/market.rs, harness merchants=true, 4 situations, 6 sequences); next: compile, record, tests, docs
- coordinator: avoid findings-t6e12.md's defects (portrait selected, split mode, ally heroes, self.mouse, poll_screen, bar timing, fresh-game tests)
- 09:54 release build ok; recording started (log market-rec.log)
- 10:08 resumed after a server stop; merchants-none, guild-none recorded (new, need 2nd run ok); rec.sh loop still running; market-test1.log pending; ours replays in market-ours.log
- 10:36 test fixes; t2.sh (tests h3-ui, map-view, map-client town) queued -> market-test1.log/test2.log; design draft in market-tmp/design.md
- 10:52 replay: merchants-none, guild-none as recorded; cursor-at-opening fix; rel.sh queued (build + ours of all six), t3.sh (map-client town tests), rec.sh still at merchants
