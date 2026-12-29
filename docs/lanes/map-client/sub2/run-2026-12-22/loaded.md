# Worker "loaded": a level-up is never answered for its player because another colour changes hands

**The user, 2026-12-29, 09:09** ("Both as recommended") to: "Should the game still choose a skill when a saved network
game is loaded and a colour changes hands? … By your rule the player should be asked, so I recommend changing it. It
touches the server, so it needs your OK as a cross-lane change." So: **build it, `cross-lane` allowed** for what it needs
(`h3-protocol`, `h3-server`, `h3-game`). His rule (2026-12-23): "Players should always get their rightful choice."

Checkout: the git worktree `/home/claude/wt-level`, branch `map-client/e24-loaded-level` (from `origin/master` 5358d3a47).
COMMON.md binds, except: M7's sub-lane has ended (its docs are the lane's, `docs/lanes/map-client/`). `/home/claude/homm3`
is mine: never edit or build there. Two CPUs, 26 GB disk: `CARGO_INCREMENTAL=0`, debug or `fast-test` builds of the
crates you change; `bld` for builds.

**Today:** `h3-protocol`'s `session/game/saving.rs` `loaded` (design-m8 §8.63, "As built") answers a level-up that holds the
game by its default (`SystemCommand::Answer`) before a colour is handed over or taken over, "as the engine lets nobody
else act then"; the test `a_level_up_that_holds_the_game_is_answered_before_a_colour_changes_hands`.
**Wanted:** the save loads with the level-up still open; its player, back in his seat, is asked and answers; the other
colour is the computer's (or the human's) as the lobby said. Where the level-up's *own* player is the one missing, the
computer answers for him (as now).
**Look at every other place with the same shape** (`waiting_for()` with `SystemCommand::Answer`, `git grep`): in a
running game a *third* player leaves for good, his grace runs out, or his turn's time does, while a level-up of a player
who is there holds the game. If his choice is taken there too, it is the same fault: mend it with the same mechanism.
`forsaken` (nobody is there) stays. The level-up's own time limit stays (the user's 60 s).
**Two shapes, settle after reading** (`h3-game`'s `system.rs`, `state/end.rs` `hand_over`/`take_over`): the engine lets the
system hand a colour over or take one while another player's level-up holds the game (its turn's start or end, if that
colour is the one to move, then waits for the hold as anything does); or the session keeps the change waiting and
gives it right after the answer. Prefer the one that keeps the state honest and small; determinism, the journal's
re-run (a journal written before this must still re-run: old journals hold the default's answer as an entry), rejected
commands leave the state untouched, `docs/06-security.md` (what the others are told meanwhile). An ADR-level or
contract change (`h3-contracts`): stop and report. A protocol version bump only if the wire changes (probably not).
A rule changed or added gets its catalog entry and test (GAM-SYS-…, `docs/04-rules-and-sources.md`).

**Prove it:** failing tests first (session: loaded with the level-up open and another colour missing, then answered with
the *second* skill; the running game's cases), one over the real server (`h3-server`'s tests), replays and pinned hashes
unchanged. Gates: fmt, clippy of the changed crates, their whole tests, `cargo check --workspace --all-targets`,
`cargo check` of the clients workspace, coverage of the changed core crates (100 %: see `docs/05-testing.md` for the
command of one crate), `cargo xtask check-arch`, `check-docs`, `check-stubs`, `check-rules`, `check-lane --cross-lane`.
**Docs:** design-m8 §8.63's sentence, a log entry (`E24-log-m8.md`), the rule catalog, `docs/06-security.md` only if needed
(it is a shared path: then tell me, do not edit it), the server lane's `QUEUE.md` inbox: one informational entry on what changed
in their crates. HANDOFF and QUEUE of the map-client lane: leave to me.
Commit, push, no pull request. Notes `/home/claude/briefs/loaded-notes.md`. Report under 30 lines, in plain words what each
player sees.
