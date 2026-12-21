# E24 M8 closure (T9): reviewer brief (2026-12-22, the reviewers run in parallel)

You are one fresh reviewer of **E24 M8, live play against the server** of the Heroes of Might and
Magic III map client (Rust; the `clients/` workspace over the engine's root workspace). Several
reviewers each take one area; yours is named in your prompt. In scope: what is merged, M8 T1 to
T7b2b. T7b3 (the headless client through the setup), T7c to T7e (the shell's network entry) and T8
(drops, leaving, the game's end) are being built now: not in your scope. Earlier milestones'
closures ran the same way and found about 10 to 25 real bugs each.

## Ground rules

- **Read only.** The checkout is `/home/claude/wt/review` (`master` at b86ddf6). Never edit a file
  there or in another checkout, never build or run cargo, Wine or Python harness code (the two CPUs
  are busy), never run a git command that writes, never use `mcp__remote-devices__*` tools. `rg`,
  `grep`, `sed -n`, reading files: fine.
- **Reading discipline:** grep, then read slices. Never read a log, design note or `TRAPS.md` whole.
  The design is `docs/epics/E24-design-m8.md` (`grep -n '^### 8\.'` lists its sections; read only
  those of your area). M8's scope, decisions and exit: `docs/epics/E24-map-client.md`, "### M8".
  Stubs: `docs/stubs.toml` (grep `MCL-STUB-[2-4]`, `SRV-STUB`); open questions:
  `docs/OPEN-QUESTIONS.md` (grep `MCL-Q`); answered ones:
  `docs/lanes/map-client/QUESTIONS-ANSWERED.md`. Traps: `docs/lanes/map-client/TRAPS.md` (grep a
  word). ADR-0018 and ADR-0020 (as amended) and `docs/06-security.md` bind.

## What is true here

- **The server is authoritative.** Every command is validated against the state and the trusted
  actor (the connection's seat); a payload's ownership, slot, colour or price is never trusted; a
  refusal leaves the state untouched; what a seat is told never holds what its player must not know
  (the projection: fog, others' armies, counts, texts, seeds, tokens).
- **The original game is the truth** for what a screen shows and when; a deviation is a bug unless
  the design, an answered question or a stub names it.
- **Determinism:** the seat's record and the journal replay bit-identically; the window's frames are
  a function of the record and the clock's readings.
- **No freeze:** a window never blocks on the network or on loading content.

## What to look for (in this order)

1. **Bugs:** wrong behaviour; a panic, `unwrap`, index or overflow reachable from a message, a
   hostile peer, a map's data or a late or missing answer; a deadlock or an endless wait (a turn, a
   battle, a decision, an upload, a drop at each point); a leak of hidden facts; a bound missing on
   memory, messages or time; the client and the server disagreeing on state after a refusal, a
   run-out, a drop and re-join, another player's message arriving in between; a command sent twice
   or on another's turn; a restart or restore that loses something.
2. **Tests** that do not test what their name says, or a path no test takes where a bug would hide;
   flaky tests (a real clock, a race on delivery); dead code; stale docs or `stub:` markers.
3. **Provisional choices** visible to the player or the server's operator that belong on M8's review
   list for the user.

Not wanted: style, naming, rewording, performance unless pathological, anything already in
`docs/stubs.toml` or `OPEN-QUESTIONS.md`.

## Output

Write `/home/claude/review-m8/R<n>.md` (your number from the prompt): **at most 12 findings**, most
severe first. For each:

```
### R<n>-<k> (bug | security | test | doc | review-list): <one-line title>
- Where: <file>:<line> (and the callers that matter)
- What: 1 to 3 sentences.
- Scenario: the concrete messages/inputs/state that go wrong, and what happens.
- Fix: the smallest fix; the test that would catch it.
- Confidence: confirmed (read end to end) | plausible
```

Confirm each finding by reading the path end to end, callers included; drop what you cannot confirm
rather than guess. Fewer, real findings beat many weak ones. Aim at 60 to 120 tool calls. Your final
reply: your model's exact name, the number of findings and one line per id (at most 25 lines).
