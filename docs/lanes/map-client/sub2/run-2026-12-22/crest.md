# Worker "crest": the last computer's window under a turn's first boxes (E24 M7's review, item 5)

Small. Checkout: the git worktree `/home/claude/wt-crest`, branch `map-client/e24-m7-crest` (from `master` 0bb1f7b22; its
`original-data` hard-linked; own target, `CARGO_INCREMENTAL=0`, debug builds of `h3-map-view` and `h3-map-client` only until
you need the play run). COMMON.md binds, except: M7's sub-lane has ended (its docs are the lane's now,
`docs/lanes/map-client/`); another worker ("choices") works in `/home/claude/homm3` on `window.rs` and `timeline.rs`, the lane's
M8 on walks in `timeline.rs`: keep your diff small. Ids: `MCL-Q339`, `MCL-STUB-224`; design §7.107 (or the next free after §7.106).

**The difference** (known, so built like the original: "Faithful to the original"): in a single game a human's turn that
starts with timed events' or town events' boxes opens them before its redraw, over the screen the computers' turns
left. The original's bottom right panel then shows the last computer's window (its crest, the hourglass; recorded,
`turn-town-visit`, design-m7 §7.48, `timeline::Before::status`). In play `Painter::played_starts` leaves `Before::status`
none, because a computer's turn out of sight is no turn of the record's (§7.49), so the panel keeps the viewer's own hero's
or town's window from before End Turn. Read §7.47 to §7.49 and §5.1/§5.2 of `E24-design.md` by grep.

**Build:** `Before::status` in play as the original's: the last computer colour that played before the viewer in the turn's
order and still in the game (public facts: the seats, who is computer, who is defeated), its sand and glass as its last
step leaves them (`turn::before`, `COMPUTER_VALUE`; a computer with no hero in sight: what the original's
`status_other_turn_create` 0x453250 shows at the turn's start and end; never a number the viewer may not know: MCL-Q43's
answer, `QUESTIONS-ANSWERED.md`); `facing` only if it shows. Mind `before_open`'s `read_under` (it takes `status.is_some()`
as "the facts were read under the first box" and then adds no resources for it: play's boxes must still add theirs).
Also after a computer's turn in sight (`ai_end`), and a hot seat: is the same true under its cover, or not (the cover
hides it)? And while the computers think with nobody in sight, does the original's panel show each computer's crest in
turn and ours not? If so and it is cheap, build it too; else record it with its size (it may belong to E31's computers'
turns, `MCL-STUB-5`).

**Prove it:** unit tests (100 % regions on `h3-map-view`), `turn-town-visit` and the drawn adventure sequences with turns
still exact, the play game `town-events.window.txt` (and `-seat`) read back exact with a shot of the panel under the box:
look at it. Sounds: none expected.
**Docs:** design section, log entry (`E24-log-m7.md`), one line at the archive's review item 5. Leave HANDOFF and QUEUE to
me. `check-lane` must pass without `--cross-lane`.
Notes: `/home/claude/briefs/crest-notes.md`. Report under 25 lines, in plain words what a player sees.
