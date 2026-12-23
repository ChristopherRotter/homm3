# answers: notes
- 2026-12-23 17:12 started; read COMMON, answers, sub2 HANDOFF/QUEUE.
- Q301 (b) built in town.rs (View::enter_vortex_loop), sequence.rs (Opening::vortex_looped at open, switch_begun, swap_in), hall.rs (begin_show); tests in town/tests.rs, sequence/hall/tests.rs. Not committed yet.
- Decision: no MCL ledger exists; docs/rules/quirks-map-client.md has no owner in lanes.toml (shared) -> ledger in docs/lanes/map-client/QUIRKS.md, MCL-QUIRK-200 (Q330), -201 (Q334), -202 (Q335); move at the closure's shared PR.
- 17:23 docs moved: OPEN-QUESTIONS (Q180 to the lane's block), QUESTIONS-ANSWERED, stubs (-221 gone), QUIRKS.md, design lines, epic list, lane inbox (Q331). To do: design 7.105, log, sub2 HANDOFF/QUEUE, inbox archive.
- inbox 2 (hire's deadline under a window): built small: Screen::hire_covered, Recruit::covered. Chain ans-g1.sh running (release, tests, drawn, played); then play games town-portal, town-build-visit, town-levels, town-hire, town-ally-garrison; then check.sh with original-data aside.
- gates done: release, tests (with data), drawn (99 exact), played, 6 play games + a look; xtask checks ok. Now ans-check.sh (moves original-data to /home/claude/original-data.aside and back: CHECK after a restart). Then log entry, push.
- 18:12 all gates passed, pushed; only the report left.
