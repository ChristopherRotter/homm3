# Worker "join": the two review fixes merged and gated (E24 M7, 2026-12-24)

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-choices` (worker "choices" is done with it). COMMON.md binds, except
that YOU run the whole gates. Reports of the two workers: `/home/claude/briefs/choices-notes.md`, `crest-notes.md`, their
design sections §7.106 and §7.107, their log entries at the end of `E24-log-m7.md`.
1. Merge `origin/map-client/e24-m7-crest`, then `origin/master` (fetch; the lane's M8 `look2` or M6 may have landed:
   walks in `timeline.rs`, `played.rs`, `window.rs`; keep both sides' behaviour). `git grep '<<<<<<<'` empty.
2. A short fresh review of the merged diff against `master` with this question: can a level-up or a reward's question
   of a human here still be answered without him (every caller of `answer_default`, `notice::closing`), can one be asked twice, or
   hold the game for ever (a refused answer, a dialog that does not open, a connection dropped, Quit)? Fix what is found.
3. **Play games that stop early:** worker "crest" found `town-events-seat` had stopped on day 1 and still told "every frame
   exact" (an Enter missing after a later milestone's box). Check every `clients/map/games/town-*.window.txt`: does its last
   `shot` show what its comment says (the replay's day and command count, or look at the shot)? Run them on the release
   build (one at a time, `bld play`; each needs its situation's map: its header says which; `/home/claude/briefs/m-play.sh`
   shows how). Repair the ones out of step (the script, or the fault if it is ours) and list them. If `h3play.py` can cheaply tell it
   (a command that found no window, a final expectation), add that with a test.
4. Gates: fmt; clippy; both crates' tests with the data; `h3map.py drawn` whole (town and adventure); the played facts of
   the town; the play games of 3 and `judgement-day`; then `clients/scripts/check.sh` whole **with `original-data` moved
   aside** (as `/home/claude/briefs/ans-check.sh`: moves it to `/home/claude/original-data.aside` and back; after a
   restart look whether it must be moved back; coverage 100 % of regions without the data); `check-docs`, `check-stubs`,
   `check-rules`, `check-lane` (no `--cross-lane`), `exe.py` map and sound checks. Disk: about 34 GB free;
   `h3-map-view`'s test binaries are 0.5 GB each, delete `incremental` and `llvm-cov-target` as needed.
5. Docs: the lane's `QUEUE.md` "E24 M7's rest": drop the "six entries" bullet down to what is still unread by the user (his
   answers of 2026-12-23: item 3 and 5 built, item 4 explained and nothing to do; items 1, 2 and 6 not objected to), add
   crest's finding (another human's turn in a server's game: no line of text and no name around the crest) and its stub;
   move `QUIRKS.md` to `docs/rules/quirks-map-client.md` as that queue's bullet says (the path is in `lanes.toml` on
   `master` now), the bullet out. The lane's HANDOFF: one short session entry (three at most: the oldest out). Nothing else there.
Push; open no pull request. Notes `/home/claude/briefs/join-notes.md`. Report under 35 lines: what was fixed in 2 and 3, every
gate's result, what was not checked.

**Added 2026-12-28:** `master` moved by 71 commits (M8's second look, saved network games, protocol v168); a trial merge conflicts in
`h3-map-client/src/play.rs` and `h3-map-view/src/sequence/tests.rs`. Two pull requests are open and may land while you
work: #1830 (`map-client/e24-m8-t11-merged`: `timeline.rs`, `paint/running.rs`, `window.rs`) and #1828
(`map-client/e24-m6-start-question`: a start's question asked at the player's first turn: `paint.rs`, `window.rs`, `timeline.rs`;
near `window/opened.rs`' subject). Look at #1828's diff before step 2: does its way of asking an open question fit ours, or are there
two mechanisms for one thing? Fetch again before the long gates and once more at the end. The new network saves of M8: a
saved game with an open level-up question, loaded, must ask it (a test if the way is new).
Any agent of this repo must be Opus 5.6; start none yourself.
