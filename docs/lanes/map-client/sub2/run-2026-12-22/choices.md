# Worker "choices": no choice of a player's is ever made for him (E24 M7's review, item 3)

**The user, 2026-12-23, 22:38:** "Players should always get their rightful choice" (on the review entry "a level-up that
cannot be laid out takes the default skill"). Binding. Checkout `/home/claude/homm3`, branch `map-client/e24-m7-choices`
(from `master` 0bb1f7b22). COMMON.md binds, except: M7's sub-lane has ended (its HANDOFF and QUEUE are the lane's now;
`docs/lanes/map-client/`), and the lane's M8 and sub1 (M6) agents work at the same time on their own branches
(`map-client/e24-m8-look2*` changes walks in `timeline.rs`, `played.rs`, `window.rs`): keep your diff in those files
small and local. Ids: `MCL-Q337`, `Q338`, `MCL-STUB-222`, `-223`; design §7.106 (or the next free number).

**Where the client answers for a player today** (my reading; check it, and look for more: `git grep answer_default`,
`notice::closing`, `close_levels`, `close_unasked`, `unasked`, `close_open`, `level_open`):
1. **`MCL-STUB-21`, `window::close_levels`:** a battle no find tells (another player's garrison, the guard post on the
   map, `MCL-STUB-12`): the winner's level-ups, and another human's (`Session::held_level`), get the engine's default.
   An ordinary game's case. The most important.
2. **`MCL-STUB-20`, `window::close_unasked`:** after a battle against an event's guards (Pandora's Box, an event) the
   reward's army dialog (creatures with no room) is closed by its default. Does M6's screen for it exist now
   (`Decision` with creatures and no room asked at a plain visit)? Then the battle's rest must ask it too.
3. **The town screen:** `close_levels` at its close, where it did not open (three places), and `town_play::level_open`'s
   error arm, which closes the model's window and leaves the level-up to the default; an offer the session refused
   or failed in `level_input` leaves it too.
4. `before::close_open` (`MCL-STUB-93`, a town's own window at a re-opened view): nothing is lost there (the player
   opens the town again), leave it; but its level-up arm (`level && answer_default`): can a level-up get there?

**The goal:** in play a level-up or a reward's question open for a human here is always shown and answered by him, by the
original's dialog where the original shows it (read `adventure_battle` 0x4AD… and `hero_level_up` 0x4DAA… for a garrison's
battle: the box at the map's return, its place among the loser's leave, lists and sounds). A likely shape: M8's T10
already opens a decision the game holds as a find of its own at the view's start (`window/opened.rs`, `engine::OPENED`,
`Replay::open_find`): the same laid out at any `t` serves as the one general fallback for 1, 2 and 3 (after the town
screen's close the level-up opens on the map). Then the default is never given for a human: where even that cannot lay
the box out (a broken installation), play must stop with a clear error or keep the decision open and tell it, never choose.
Settle the shape yourself after reading; prefer one mechanism over three.
Exceptions that stay: the server's own time limit for a level-up in a timed game (the user's, 60 s), a computer's or an
absent player's side, the headless record player (it only replays).

**Prove it:** first a failing case, then the fix. A situation with another player's garrison (the writer can write
garrisons? `h3_map::writer`; else a shipped map's) and a hero one level-up short: a play game under `h3play.py` that wins
the battle and chooses the *second* offered skill, and one for 2 (a guarded Pandora's Box or event with creatures, the
army full). Record the original's garrison battle's return under Wine if the harness can stage it in reasonable time
(the timeline after the battle: the level-up box, what the map shows); if not, build from the code reading, say so, and
keep what is left as a narrowed stub. Quick Combat (hidden) and hot seat (the loser's or the defender's level-up) too, by
tests at least; over a server by a test (`remote::tests`).
Also re-run the drawn adventure and town sequences your change can move and `town-levels`, `town-build-visit`,
`judgement-day` (its hash unchanged) as play games.

**Docs:** design section, log entry (`E24-log-m7.md`), the stubs lifted or narrowed, the archive's review item 3 gets
one line with the user's answer, a TRAPS line if there is one. You may write the lane's docs you need, but leave HANDOFF and
QUEUE to me. Lane-only paths: `check-lane` must pass without `--cross-lane`; if the engine must change (e.g. to tell a
garrison's battle), stop at that part, record what is needed, and report.
Notes: `/home/claude/briefs/choices-notes.md`. Report under 40 lines, in plain words what a player sees in each case.
