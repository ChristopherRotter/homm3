# E24 M6 closure (T8): reviewer brief (2026-12-21 night, the reviewers run in parallel)

You are one fresh reviewer of **E24 M6, the hero's screens and the visit windows** of the Heroes of
Might and Magic III map client (Rust, `clients/` workspace). Several reviewers each take one area;
yours is named in your prompt. T6e (Hill Fort), T6f (Altar of Sacrifice), the view of the world
(`MCL-STUB-109`) and the gain's combination question (`MCL-STUB-111`) are being built now: not in
your scope. M5's and M7's closures ran the same way and found about 15 to 25 real bugs each.

## Ground rules

- **Read only.** The checkout is `/home/claude/wt/review` (`master` at 21a3231). Never edit any
  file there or in another checkout, never build or run cargo, Wine or Python harness code (the
  two CPUs are busy), never run a git command that writes, never use `mcp__remote-devices__*`
  tools. `rg`, `grep`, `sed -n`, reading files: fine.
- **Reading discipline:** grep, then read slices. Never read a log, design note or `TRAPS.md`
  whole. The design is `docs/epics/E24-design-m6.md` (§6.1 to §6.40; `grep -n '^## 6\.'` lists
  them; read only the sections your area needs). M6's scope and decisions:
  `docs/epics/E24-map-client.md`, "### M6". Stubs: `docs/stubs.toml` (grep `MCL-STUB-1`, `-7`);
  open questions: `docs/OPEN-QUESTIONS.md` (grep `MCL-Q2`); answered ones:
  `docs/lanes/map-client/QUESTIONS-ANSWERED.md` (grep the id). Traps:
  `docs/lanes/map-client/TRAPS.md` (grep a word).

## What is true here

- **The original game is the truth** for what the screen shows and when: each window was read from
  the executable, recorded under Wine and drawn frame-exact (the design's "Recorded" parts hold
  the facts). A deviation is a bug unless the design, an answered question or a stub names it.
- **The engine is authoritative in play.** Every change is an engine command or a decision's
  answer (`GameCommand`, `AdventureCommand`, `DecisionAnswer`s such as `MarketAnswer`,
  `TavernAnswer`, `UniversityAnswer`), whose refusal leaves the client consistent; facts come from
  the view (`GameObservation`, `DecisionView`), the queries (`GameQuery::Book`, `CastTargets`,
  `Rumour`, `ThievesGuild`) and the engine's ruleset. **No client table for a fact these screens
  show** (M6's exit). The recordings' harness may use the recordings' kept facts; play may not.
- **Play** is a hot seat, a single game, or a client of a server (M8): a window can be open when
  the turn's time ends, when a server's answer comes late, or while another player's messages
  arrive; no command may be sent off the player's turn or twice, and every window must be gated
  and dropped then.
- Decided (not findings): `Bugs::Original` for recordings and the fixed profile in play where an
  answered question says so (MCL-Q217, Q224, Q225, T-20 as MCL-Q217 (b)); `faithful` and
  `strict-fixed` rulesets differ by the quirks ledger.

## What to look for (in this order)

1. **Bugs:** wrong behaviour against the recorded original or the engine; a panic, `unwrap`,
   index or arithmetic overflow reachable from input, a map's data or a server's answer; the
   model and the host disagreeing on state (selection, army, artifacts, treasury, held artifact,
   hero's position and points) after a command, a refusal, a cancel or a late answer; a command
   sent on another's turn or twice; a window left open or an input taken when it should be
   dropped; wrong ordering against the recordings; a sound the original plays at a press, a close
   or a purchase that play does not.
2. **The facts audit:** a fact play reads from a client table, a kept recording or a constant
   where the engine's ruleset or view has it.
3. **Tests** that do not test what their name says, or a branch of play no test takes where a bug
   would hide; dead code; stale `stub:` markers or doc comments naming lifted stubs.
4. **Provisional choices** visible to the player (a deviation, a missing case, a fallback in the
   client's own words) that belong on M6's review list for the user.

Not wanted: style, naming, rewording, performance unless pathological, anything stubbed in
`docs/stubs.toml` or open in `OPEN-QUESTIONS.md`.

## Output

Write `/home/claude/review-m6/R<n>.md` (your number from the prompt): **at most 12 findings**, most
severe first. For each:

```
### R<n>-<k> (bug | audit | test | doc | review-list): <one-line title>
- Where: <file>:<line> (and the callers that matter)
- What: 1 to 3 sentences.
- Scenario: the concrete inputs/state that go wrong, and what happens.
- Fix: the smallest fix; the test that would catch it.
- Confidence: confirmed (read end to end) | plausible
```

Confirm each finding by reading the path end to end, callers included; drop what you cannot confirm
rather than guess. Fewer, real findings beat many weak ones. Aim at 60 to 120 tool calls. Your final
reply: your model's exact name, the number of findings and one line per id (at most 25 lines).
