# E24 log, M8: done tasks in full

The full record of E24 M8's tasks (live play against the server; the lane's own, beside
[`E24-log.md`](E24-log.md), which keeps M1 to M5 and M5's follow-ups). **Not start-of-session
reading:** the epic file's M8 section keeps one line per done task; read the matching section
here when a task builds on an earlier one or a decision is questioned.

## Done

### M8 T0 — M8 refined with the user (2026-12-05)

Read first (the queue's entry): the server lane's state (E16 M0 to M7 closed; the whole-game
wire: `Games` with its map offers and games, `CreateMapGame`, `GameJoin`, the clock, spectators,
leaving seats; no computer players on the map), the client lane's (E27 done, E28 not refined:
`CLT-STUB-6` waits for it), `h3-battle-client`'s live play (`net`, `connect`, `online`: E17 M5's
pattern, a headless client first, then the window's), and `h3_map_client::hot_seat`'s reads of
the engine's whole state in-process (the decision views under `SRV-STUB-5`, a hero's facts under
`MCL-STUB-100`, `waiting_for`, the host's duties).

**The user's answers**, in the order asked:

1. **The session's plan:** T0 first, then MCL-Q97 (b) built as M5's follow-up in its own pull
   request (the user's directive at the session's start: another human's moves shown at a hot
   seat's hand-over, always; the original's slip not kept).
2. **MCL-Q97's design** (as proposed): after the viewer's cover, its box and the wait (never
   before, so the next player's map does not show early), the view starts where this player left
   it, the other humans' walks in its sight play in order as a computer's turn (Enemy speed, the
   other-turn panel with the mover's crest), then the turn's own start (timed events, the week's
   box, the hero centred) and only then the turn's clock; in play for every profile, the recorded
   sequence `seat-walk-in-sight` (the viewer of recordings) keeps the original's.
3. **The entry** (asked: a command line now and the shell's entry E28's; a plain lobby of M8's;
   E28 refined first): the user asked for a quick survey of the original's TCP/IP option and
   dialogs as a stopgap. The survey (design §8.1): stage 2, Search and Join fit the server's
   lobby; Host's network scenario screen fits badly while the server offers fixed maps. **The
   user:** the scenario screen re-applied from the single and hot-seat one; the scenarios' source
   the game's host, its map (a file or a random map by its local configuration, E14's or E30's
   generator) transferred to the server at the start, saved there and distributed: the only way
   custom scenarios play through a server.
4. **The map's pictures:** from the server first (asked against the player's own file found by
   the offer's identity): T2's ADR before play over the wire.
5. **The wire's gaps:** this lane, in `cross-lane` pull requests (asked against the server lane's
   inbox and a deferral).
6. **The exit:** as proposed (Judgement Day by two clients on one local server to day 8,
   headless and by hand; accounts and ranked play E28's).
7. **The task cut:** as proposed (T1 the seam, T2 the map and its pictures, T3 the gaps, T4 the
   headless client, T5 the window's live play, T6 the battles, T7 the entry, T8 drops, leaving and
   the end, T9 the closure), each task's cut confirmed at its start.

**Written:** the epic's M8 section; the design's §8.1 (`E24-design-m8.md`); the queue's T1 and
T2 in full; notes in the server, adventure and client lanes' inboxes; MCL-Q97's answer changed to
(b) in `QUESTIONS-ANSWERED.md`; the README's E24 row (a `shared/` pull request).
