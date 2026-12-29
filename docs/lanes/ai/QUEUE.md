# AI lane — QUEUE

Pre-refined tasks of the AI lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

**E05** closed 2026-10-20, **E06** closed 2026-10-27 (`t7-1` the battle AI v1 and the baseline); their tasks' history and E06's closing numbers in `QUEUE-ARCHIVE.md`.

**E25** (`docs/epics/E25-battle-ai-v2.md`, AI-Q10; record `E25-log.md`): increments 1
to 10 closed (`E25-archive.md`; increment 10, the ceiling, 2026-11-23: against the fair actor
+0.085 on the side's worlds, +0.115 on the true battle; #2 +0.026, the rollouts +0.059 over it;
`E25-log.md` T42 to T44); **`e25-structure-1` #2 the current best** (AI-Q17, T29: 0.511 and
0.507 against the fair and the all-seeing system actor, the neutral set +0.302). **A long run
stops early** (the user, 2026-11-18, T36): `[gate] futility` at least 1, gates at least every
quarter of the budget, the check named in its rule (`TRAPS.md`, Python). **Paused after
increment 10** (the user at T45, 2026-11-23, AI-Q23): increment 11, expert iteration, when it
resumes (the epic file); its tasks are cut then. It can: E31 is done.

**E31** (the original's computer player) closed 2026-12-23 (`docs/epics/E31-original-computer-player.md`);
its tasks' history in `QUEUE-ARCHIVE.md` and `E31-archive.md`, their records in `E31-log.md`.

**E13** (the adventure agent, `docs/epics/E13-adventure-ai.md`, AI-Q105) is **in progress**: increment 1,
the goals' environment, T1 and T2 done (`E13-log.md`); each task's scope is in the epic file.

- **T3** — the game as an environment in `h3-sim` (ADR-0034 point 5): one game played from question to
  question by `choose_or_ask`, the learner's seats and the computer's (`Variant::Fair` alone), the
  learner's marked human, every battle the fair system actor's, the day limit, the result. Read:
  ADR-0034, `E13-log.md` T2, `h3_sim::computer`'s `Host`, `TRAPS.md` "The computer player (E31)", its
  goal question. Done when: a game of the first row is the host's game command for command, a game forked
  at a question goes on alike, and the questions a game are counted.
- **T4 to T8** in the epic file, in order. Then increment 2, the first training run.
- **E25's increment 11** (expert iteration) stays paused.

- **Left over from E31** (small, no order; each its own small pull request; the stubs handed on
  to E13 are in `docs/stubs.toml`):
  - The computer's map rules of E12's increment 4 (AI-STUB-5, -24, -25, -39 lifted at its T38 to T41):
    a review of each against the original. The engine's side of the three traces was byte-equal before
    and after them (`E12-log.md`, "T45"); the original itself needs the next point first.
  - `clients/capture/h3trace.py`: `sync` writes each hero's fight factor into +0x47A before the
    first computer turn, `h3 ai trace`'s start event gives it (CPU-SIM-014, T7d4). Needed before the
    next trace: without it a guard's or a danger's value differs by up to the factor's range.
  - Survey `E31-computer-player.md` §5.5 #90, a lost selected hero's successor: the blind re-read
    (Q30), then, if it holds, the slip under AI-QUIRK-1's flag and AI-STUB-42 closed.
  - AI-STUB-38: a guarded dwelling's trades come before its fight here, after it in the original;
    the stub names the rest.
  - The fair variant's start without a town (Knee Deep in the Dead, T7c1, T7c3), two small faults:
    in 9 of 40 games its hero stood still all week, shut in by monsters it thought too strong; and
    ground hidden again by a Cover of Darkness counts as new, so it walks to and fro. A remembered
    bit a tile would end the second: `MEMORY_ENCODING_VERSION` up. Neither fix would have moved that
    map's score.
  - Large maps with empty map garrisons nobody owns (Warlords has 16): since T7c3 they look manned
    until the player's first Tavern; none was played. A look at the next sweep.
  - Not measured alone at T7c2: the fair battle AI's seat, the treasuries, the Grail, the merchants'
    stock, unseen land; not tried since T7c1's fixes: a bank guessed at a higher level, Pandora's
    Box, the word's top. Only if a later duel shows a gap.
  - T7c6's levers, only if a game goes over its budget again: the search's read-ahead over the whole
    map (`h3-adventure`'s `search.rs`, needs consent), the fights kept from one command to the next,
    the world's static part kept by the host; glibc's trim and mmap thresholds, a host's setting.
  - `hire.rs`'s `.under(hiring.fog)` (T7d12): no test notices when it is gone.
  - Not covered by T7c4's audit: whether the observation shows more than the original's windows do
    (compared by reading only); a battle's masteries, damage bonuses and defences; XL maps and games
    past day 56.

## Inbox

- 2026-12-29 (`map-client-sub1`, E24 L5, `cross-lane`; **yours to measure**): the fair variant's world now
  holds **which artifact lies on a tile its player sees**, a placed one and a random one's draw (the
  observation names both, `ObjectView::artifact`: the original draws their pictures; ADV-PIK-007,
  MCL-Q3, `MCL-STUB-1` lifted). So each is worth its value to the player, no
  more the least, 10: **`POLICY_VERSION` 45**; the faithful variant is unchanged. In the same version a
  find it knows that another team empties stays not emptied in its world until its next visit (row 36). A guarded one still
  shows no guards until its question (row 9), so a strongly guarded relic looks free. Your T7c
  measurements (0.541, 0.412) and the agents E13 trained on the fair player stand for v43; you tried a
  placed artifact at the mean value once and it gained nothing (`E31-design.md`). Survey rows 32 and 45
  are updated.

- 2026-12-29 (`map-client-sub1`, E24 L5b, `cross-lane`; **the request of 2026-12-23 is built, for you to know**): a
  computer that gives a human ally something also **asks** it for what it is short of itself, in both variants
  (`computer::shares::asked`, CPU-TWN-015 amended, ADV-MKT-009; design-last §9.117): `MarketAnswer::Ask` after the
  gifts' transfers, `GameEvent::ResourceAsked` to the asked player alone. Nothing moves and no choice changes, but the
  policy's commands do, so it goes into the same `POLICY_VERSION` 45; `MEMORY_ENCODING_VERSION` 27 (`Step::Ask`).

- 2026-12-28 (the rmg lane, E30 T7a and T7b, `e30/verdict`; **a finding of about 10 000 fair games, no hurry**;
  `docs/epics/E30-log-verdict.md`): **the fair player (policy version 43) gives a refused command** in three games:
  `MoveHero` with a path of one step, refused `NotNeighbour { step: 0 }` (`base:faithful`, Normal). The smallest, S,
  15 times from day 55, the first `HeroId(1)` to (10, 14, 0):
  `h3 rmg generate --out s1009.h3m --preset sod:default --seed 1009 --size s --levels 2 --water none --humans none
  --players 2 --computers 0`, then `h3 ai sweep s1009.h3m --days 112 --profiles base:faithful --difficulties 1
  --seed 11 --out <folder>`. The game goes on by the system's step. (The first mover's loss that stood here was this
  lane's own error: T7b.)

- 2026-12-28 (the map client lane, E24 M8, MCL-Q189 (a); **for you to know, nothing to do**): `MoveHero` now takes a path
  whose last step alone is not paid and sets the hero's points to 0 (ADV-MOV-006). The computer's play is unchanged:
  `move_points` still names that step (`TooFewPoints`), and CPU-WLK-003 keeps the lost points in its turn's own
  record (`ctx.zero`). The command could now lose them in the state itself, should you want the owner's view of a
  computer's hero (a seat handed over in the middle of its turn) to show 0.
- 2026-12-28 (the adventure lane's inbox sweep, `cross-lane`; **changed in your paths, for you to know**): **AI-STUB-30 and
  AI-STUB-41 are lifted**, `POLICY_VERSION` 44. A computer's reward: from the first stack without room on, every stack
  is the army dialog's group (ADV-RWD-001), so your `Join` answers them one at a time in slot order as it did
  (CPU-ARM-008); a computer's seat whose dialog is answered by the default (AI-STUB-6) loses the later stacks too, those
  with room among them. The Grail target's cells compare `MapObject::class`, the original's class (CPU-STA-009).
- 2026-12-28 (the battle lane, the inbox sweep, `battle/inbox-2026-12-28`; **in your paths, nothing to do**): under the
  Hourglass of the Evil Hour a negative luck is now 0, as the original stores it (BAT-LCK-001), which the computer's
  Fortune value reads: `h3_battle_ai::POLICY_VERSION` 22, your two bot reports regenerated. And a search agent's
  world of a hidden battle fights the guessed hero in its simulation (`world.rs`, BAT-END-004).

- 2026-12-22 (this lane, E31 T7d12; **a small decision, for whoever next touches the towns' values**): under
  `strict-fixed`, and any rules without `TWN-QUIRK-40`'s flag, the **faithful** variant's value of an own
  town still counts the Statue of Legion parts the hero could hand its garrison hero
  (`computer/towns.rs`, `town_value`, CPU-TWN-005), though the engine admits no such exchange there
  (CPU-TWN-026). The fair variant leaves the term out in every profile since AI-Q101. Decide whether the
  fixed side does too; it moves choices, so `POLICY_VERSION`.

- 2026-12-01 (the wog lane, E35 T1f, WOG-Q5; **yours: SoD computer bugs ERA fixes, a check for
  `faithful`**): Necromancy in the computer's virtual battles; the computer's Water Walk and Fly; a
  cursed Town Portal. ERA 2.304 fixes each (survey `docs/rules/surveys/E35-wog.md` §4.3's first
  groups, §5.3 "New flags"); no ledger holds them. Check whether the engine reproduces SoD's
  behaviour for each; where `faithful` should keep it, add a flag (on in `faithful`, off in
  `strict-fixed`; E35's increment 3 adds the two ERA profiles' columns, both off), else record the
  engine's behaviour in the ledger; an ambiguous class is the user's. ERA's wording: its
  `CHANGELOG.md` (the `game bug fixes extended.dll` entries), on the PC in
  `original-data/wog/era-2.304/` (read for facts only, E35 decision 7). No deadline; before E35's
  increment 3.
  *Matched by name only at E31's audit* (ERA's change log was not in the sandbox): Water Walk and Fly is
  survey §5.5 #79 (built behind AI-QUIRK-1), the cursed Town Portal TWN-TPT-004's jump without a ground
  test (the same flag), Necromancy in virtual battles §5.5 #9 (built with the quick battle, GAM-BAT-018,
  AI-QUIRK-7). Left: compare each with ERA's words before E35's increment 3.

- 2026-12-15 (the town lane, E09 T91f; **for your CT-99 (L8), nothing now**): E18's town tree is
  complete (T91a to T91f; the survey's CT-104 marked done by E09's builds in your paths). For the
  encounter sampler from the part's lines: `TownRuleset::lines()`, `steps()`, `index_of`,
  `line_step`, `index_creature`; a record's `creatures` (`CreatureLine { level, steps }`) and
  `first_line(level)`. Since T91f an extension's `[[town_override]]` may append lines (the
  synthetic expansion's `vale` has a third, level 8: a game on `synthetic` + `synthetic-ext` now
  has three lines).

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "ai": hard CT-99, CT-103, CT-104; soft CT-100 to
  CT-102, CT-105, CT-106, CT-108; port CT-107 (O1 accepted); §3 (lines and steps); L8, L9.
  Fixed with your current work (Q60 decision 4).

Sorted by destination at E06's audit (T9a, 2026-10-27; E05's at its T9a, 2026-10-19); the
origin stays in brackets.

**From the battle lane** (CLT-Q40, BAT-Q64; `claude/keen-cori-oaahgi`, `cross-lane`; for your
information and one choice):

- 2026-11-03: the battle state hash v55 and the replay format v32 (a hero's morale and luck effects
  name their sources, `Siege.bonuses` replaces `morale` and `luck`); the golden battle and
  adventure replays rehashed, their commands unchanged; `encounter.rs`'s siege gives the table's
  town morale as one stand-in building (0), `h3-ffi`'s `scenario/town.toml` as building 5. The
  observation gains public fields no rule reads (`morale_and_luck`, `unclamped_morale`,
  `unclamped_luck`); **your choice**: whether the observation encoding takes the unclamped luck
  (the computer's Fortune value reads it, E23 T4c) or nothing.

**The census** (`h3-cli/src/ai/census.rs`; both entries whole in `QUEUE-ARCHIVE.md`, "Moved at E31's
closure"): run anew it counts 1 of the 159 maps, since its setup plays colour 0 alone while the maps'
objects have other owners (E08 T103b: a game of each map's own players would count them all); and it
places a battle with a monster on the water at the tile's ground where the game fights it on the deck
(E08 T74b: whether it should is this lane's).

**For E25's closure** (a `shared/` pull request): `docs/07-simulation-and-ai.md` §1.2, the
pipeline as built, gains E25's training levers: shaping (T2a), the tactics bound (T4a), the
hex networks and the MLP's depth (T7a), the distillation bench (T7b), the networks' keys of
increment 7 (T24's `norm`, `feed_forward`; T25's `mask_input`, `order`, `attack_hex`), PPO's
`[ppo] accumulate` (T28), `chunk_align` and `[device] cudnn_autotune` (T31; the speed tool
`h3env.train.speed`), `imitation_floor` and the gate's `--fixed` head-to-head (T33); the GPU's
memory cap (T28); the two system actors (T14: `system` the fair
one, `system-all-seeing`, C ABI v36).

**For E25's later increments** (the epic's candidates; E06's leftovers, T9a; increment 1's
parts are its tasks above):

- **The levers E06 left** (its increment 7 checkpoint's candidates): `[network] order` (T6g)
  and `preview` (T6e), no gain on the MLP, off by default, worth a second look with a network
  that reads the battle's structure; shaping (T2a) also against the wandering T6e found: the
  tactics phase's placements and moves cost nothing at γ 1; the 60 M run at T7's mix
  (`configs/e06-t7.toml --set samples=60_000_000`, about 4 hours; without the faithful system
  actor now, E25 decision 2); the mana-price run `t5-4` (`configs/e06-mana.toml`, about 75
  minutes; T5's experiment, prepared, never run).
- **The search** (E06 T8, ADR-0025 point 12a; its terminal and T8c again were T1a to T1c): a
  world scores a cut at the step limit 0 where the trainer charges `-truncation_penalty`, so the
  tree's losing side stalls (T1c: up to 1.5 % of the true worlds' battles cut); a search that
  trains or plays scores it as the trainer does (`E25-log.md` T1c). AI-STUB-1
  (`docs/stubs.toml`: the hidden obstacles' number, and two of T9b's three gaps of a world: the
  other hero's morale and luck modifiers, a commanded war machine without a guess; the magic
  limits closed 2026-10-28, `E25-log.md`);
  the cast heads at the root unperturbed (design §14's Gumbel heads not built); T8c's optional
  Greedy rows on the user's machine (`uv run --group train python -m h3env.search --report
  --best runs/t7-1/best.pt --device cuda --opponent greedy --simulations 64 --json
  runs/t8c-greedy-64.json`). Evaluation: greedy play (the most likely heads) repeats itself
  against Random until the step limit (up to 17 % of the battles in E05 T8b's sandbox run); the
  sampled policy never. A search agent that plays its most visited action needs a rule for it (a
  tie-break or repetition rule); the 2 000-step limit is only a guard (E05 T8b). The VCMI oracle
  harness was never built (E04 refinement, 2026-10-01): revisit if E25's evaluation needs it.
- **Throughput** (T5's open parts; E05 T9c's table): the batch size and thread count (on the
  user's Ryzen 9 3900X the step scales to 9.9 × at 1 024 envs on 24 threads but only 3.8 × at 64
  envs, `E05-log.md` T9c; E06's runs kept the default 256 envs on every core); the observations written in place (the
  trainer copies each call's observations, 9 MB at 256 envs, into the rollout; the batch could
  write them per call into `H3BatchBuffers.obs`: E06 T5, no ABI change, design §10). Each worth
  a look when a profile of training shows it: the kill preview (AI-Q7 (b), E06 T5) validates
  each legal strike again (a path search each: 29 µs a step, as much as the step), one
  `h3-battle` function previewing every attack over one reach would cut it (the battle lane's);
  the flat observation costs about a third of a step (`observe` ≈ 1 µs, `observe + encode` ≈
  3.5 µs; the buffer is zeroed and mostly rewritten zeros); `state_hash` ≈ 4.3 µs at 6.3 KB,
  too slow for per-node hashing (E04b T11a); an encounter sample costs 50 µs (two heroes
  derived, each artifact through `apply_change`'s checks; a `Vec` per level-up's skill draw), 2 %
  of an episode (T5b2). The battle lane's `full` workload is lopsided (8 attacker victories in
  2 399 agent seeds; E04b T11a): the encounter workload (`batch-random-encounters-v1`) is the
  realistic one.
- **The behaviour analysis** (the battle lane, 2026-10-24, its turret preview): `inspect` may
  count a commanded turret's shots again (it leaves them out of the strikes).

**Encounters v2** (with the adventure's logged encounters, decision 7; E05 T9b):

- A7's "+0.5 a week" in weeks 9 to 16 is rounded down in `encounters-v1.toml` (odd weeks half a
  level low); untested: A4's cap and redraws in weeks 1 to 6, the forts of weeks 2 to 6, A7's
  war-machine chance and class split, A6's upgraded share, the guards' anti-magic share.
- A3 grows a wandering stack by a tenth of its count, VCMI 1.7.5's `CGCreature::newTurn` a tenth
  of its power (a thousand per creature: 5 creatures are 9 after seven weeks, the count's tenth
  leaves them 5); VCMI's growth makes late-week stacks pass A4's cap and be drawn again, so
  decide both together (E05 T9b; meant for E23, which closed 2026-10-24 without it: the
  sampler's, so here, T9a).

**For E13** (the adventure env's ABI): reading both of the adventure env's mask heads doubles
its step; the current state's queries belong in the env (the adventure lane, E08 T9b).
Also, each entry whole in `QUEUE-ARCHIVE.md` ("Moved at E31's closure"):

- What the observation shows of the information spells is this lane's call: the day levels of Visions and
  Disguise, `WorldViewed`'s view of the world (E12 T28a, T34b).
- The Obelisk count and the puzzle's view belong in it, never the Grail's place (E09 T74, decision 284);
  the fog can lose tiles (`TilesHidden`, E09 T69b).
- The env's terminal, its day limit and its seats' `human` flags (E10 T6b): the reward is E13's.
- No entry of the env: `TownCommand::Switch`, a guild's spells learned without a visit (E09 T90b), and a
  specialist's upgrade away from a town (E12 T46). Add one if a policy should have it.

**Any time** (small, no epic):

- **Encodings:** `h3_sim::action::encode` answers without a viewer (the same root as F-sec-2's
  leak, which the sim's `step` closes); it leaks nothing today (E04b T11b, the battle lane).
- **The C ABI** (E05 T9b): `h3env.tools.Env` keeps its handle after `H3_ERR_PANIC` (tests only;
  `h3_batch_create`'s unchecked N closed by E06 T2c).
- **The engine's identity** (E06 T9b, r3): a run's record takes `commit` from the Python tree,
  while the library names only its ABI version, so a stale `target/release` build or an
  `$H3_LIBRARY` at the same ABI is recorded under the wrong code (a build identity read back
  from the library would close it); `test_the_layouts_match_h3_h` compares sizes, not offsets.

Archive of the lane's finished and informational entries: `QUEUE-ARCHIVE.md` (grep it for an id or a task a doc cites). Keep this file to what is open: a done task leaves it, a notice nobody has to act on goes to the archive at once (`docs/08-work-process.md`, "Keeping the start-of-session reading small").
