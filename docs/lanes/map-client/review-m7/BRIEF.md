# E24 M7 closure (T8): reviewer brief

You are one fresh reviewer of **E24 M7, the town screen** of the Heroes of Might and Magic III map
client (Rust, `clients/` workspace), at its closure. Several reviewers each take one area; yours is
named in your prompt. M5's closure ran the same way and found about 25 real bugs in 50 findings.

## Ground rules

- **Read only.** The checkout is `/home/claude/wt-review` (`master` at 0692fda). Never edit any
  file there or in `/home/claude/homm3`, never build or run cargo (the two CPUs are busy), never
  run a git command that writes. `grep`, `sed -n`, `rg`, reading files: fine.
- **Reading discipline:** grep, then read slices. Never read a log, design note or `TRAPS.md`
  whole. The design is `docs/epics/E24-design-m7.md` (§7.1 to §7.60; `grep -n '^### 7\.'` lists
  them; read only the sections your area needs). M7's scope and tasks: `docs/epics/E24-map-client.md`,
  "### M7"; its review list: same file, "**M7's**" under "## Review lists". Stubs: `docs/stubs.toml`
  (grep `MCL-STUB-2`); open questions: `docs/OPEN-QUESTIONS.md` (grep `MCL-Q3`). Traps:
  `docs/lanes/map-client/TRAPS.md` (grep a word, never whole).

## What is true here

- **The original game is the truth** for what the screen shows and when: each screen and window
  was read from the executable, recorded under Wine and drawn frame-exact (the design's
  "recorded" sections hold the facts). A deviation from the recorded behaviour is a bug unless the
  design or the review list names it as a choice.
- **The engine is authoritative in play.** Every change is an engine command (`TownCommand::*`,
  `Recruit`, `BuySpellBook`, ...) whose refusal leaves the client consistent; the static facts
  (costs, requirements, growth, prices, tables) come from the engine's ruleset (`GameRuleset`, the
  packs), the dynamic ones from the view (`GameObservation`), `GameQuery::TownOffer`,
  `GameQuery::TownScreen`, `GameQuery::ThievesGuild` and the events. **No client table for a fact
  these screens show** (M7's exit). The replay host (`town_frames`, the recordings' harness) may
  use the recordings' kept facts; play may not.
- **Play** is a hot seat, a single game, or a server's view (M8): the town screen can be open on
  another player's turn (`Screen::wait`, `town_play::Fixed::waiting`): no command may be sent
  then, and a message the session keeps on such a turn ends the screen with its cancel
  (`town_play::Hosted::cancel`, the model's `Screen::cancel`); every window over the screen must
  be gated and dropped likewise.
- Lifted stubs (their markers and doc lines should be gone): `MCL-STUB-200` to `-203`, `-205`,
  `stub: MCL-Q303`. Still open: `MCL-STUB-7` (the market, Tavern, Shipyard, University and Castle
  Gate notices), `MCL-STUB-8` (the first day's boxes), `-204` if present (check the registry).

## What to look for (in this order)

1. **Bugs:** wrong behaviour against the recorded original or the engine; a panic, `unwrap`,
   index or arithmetic overflow reachable from input, a map's data or a server's answer; the
   model and the host disagreeing on state (selection, treasury, garrison, heroes, the shown
   town) after a command, a refusal, a switch, a cancel or a late answer; a command sent on
   another's turn or twice; a window not dropped at a cancel; an input taken during a load or a
   fade that should be dropped; wrong ordering against the recordings.
2. **The facts audit:** a fact play reads from a client table, a kept recording or a constant
   where the engine's ruleset or view has it.
3. **Tests** that do not test what their name says, or a branch of play no test takes where a
   bug would hide; dead code; stale `stub:` markers or doc comments naming lifted stubs.
4. **Provisional choices** made in code that M7's review list does not name (they must be on it
   for the user's review).

Not wanted: style, naming, rewording, performance unless pathological, anything already on M7's
review list as provisional, stubbed in `docs/stubs.toml`, or open in `OPEN-QUESTIONS.md`.

## Output

Write `/home/claude/review-m7/R<n>.md` (your number from the prompt): **at most 12 findings**,
most severe first. For each:

```
### R<n>-<k> (bug | audit | test | doc | review-list): <one-line title>
- Where: <file>:<line> (and the callers that matter)
- What: 1 to 3 sentences.
- Scenario: the concrete inputs/state that go wrong, and what happens.
- Fix: the smallest fix; the test that would catch it.
- Confidence: confirmed (read end to end) | plausible
```

Confirm each finding by reading the path end to end, callers included; drop what you cannot
confirm rather than guess. Fewer, real findings beat many weak ones. Aim at 60 to 100 tool calls.
Your final reply: only the number of findings and one line per id (at most 25 lines).
