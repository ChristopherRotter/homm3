# Worker "answers": the user's five answers of 2026-12-23, 17:10 ("All as recommended")

Checkout `/home/claude/homm3`, branch `map-client/e24-m7-answers`, from `origin/master` 199881ae3. You are the only
worker; the machine has just restarted. COMMON.md's rules hold but: you may run the gates below, and the
sub-lane's HANDOFF, QUEUE and the epic's review list are yours this time. Design-m7 §7.105, log "M7: the
user's answers of 2026-12-23", ids from MCL-Q336, MCL-STUB-222, MCL-QUIRK-200 (check the ledger's last).

1. **MCL-Q301 (b), to build:** in the client's own profile the Dungeon's Mana Vortex with the fifth guild
   starts its counter at 10 (its loop's first frame), at the town's opening and at every load of a town;
   the original's profile keeps 0 for the comparisons (`h3_render::Bugs`, as MCL-Q314 and Q320 did it:
   find how those reach the town's view). `h3_map_view::town`'s `piece_step`; look at
   `sequence/hall.rs`'s `VORTEX_STEP` (a guild built while the Vortex stands adds 10 to the counter): in
   the client's profile it must not go wrong with a start at 10. Tests of both profiles; every drawn town
   sequence with a Dungeon stays exact (they draw the original's); one Dungeon play game's checks still
   hold (its frames are read back from play itself: find which games open a Dungeon with the fifth guild).
2. **MCL-Q330 (a), as built:** an exploit's exception. `MCL-STUB-221` goes (marker and block) and the
   exception is registered where the rule says ("Faithful to the original" in `docs/08-work-process.md`: the
   quirks ledger with the user's answer).
3. **MCL-Q331 (b), to build with the quest log** (`MCL-STUB-103`, nobody's yet): `MCL-STUB-220` stays, its
   reason names the answer; one inbox line for the lane that will build the quest log, if none says it.
4. **MCL-Q334 (a)** and 5. **MCL-Q335 (a), as built:** hidden information; registered as the rule says.
All five move to the top of `docs/lanes/map-client/QUESTIONS-ANSWERED.md` in the file's own shape (the user,
2026-12-23, 17:10, as recommended). The design lines that call them open, the epic's review list, sub2's
HANDOFF (open questions, stubs, next ids, one line in the session entry) and QUEUE (the closure's bullet no
longer asks them) follow. sub2's QUEUE inbox: its two entries of 2026-12-22 ask you to look once at
something in the town screen: look, note the result, archive them.

Gates: fmt; clippy and tests of `h3-map-view` and `h3-map-client` (with the data); the drawn town sequences;
`clients/scripts/check.sh` whole **with `original-data` moved aside** (CI's way; move it back); `check-docs`,
`check-stubs`, `check-rules`, `check-lane`. #1820 (M6) is open: before the push fetch `origin/master` and merge
it if it landed. Commit, push the branch, open no pull request. Report under 15 lines.
