# ADR-0027: The original's battle AI: a policy crate beside the battle

- Status: Accepted (E23 T1b, BAT-Q55; point 9 the user's own: one flag for all the slips); point 14
  added 2026-10-23 (the user, BAT-Q61 and BAT-Q56; E23 T6); point 4's fair variant announced
  2026-10-27 (the user, AI-Q10) and designed 2026-11-02 (the user, BAT-Q63; E26)
- Date: 2026-10-20
- Deciders: the user; drafted by the battle lane's agent (E23 T1b)

## Context

E23 ports the original's computer as the policy of a battle side (the epic's goal; ADR-0017 point
4, ADR-0025 point 5). Its reading is complete for a side without a hero (`installation.md` §7.34 to
§7.46; the survey `docs/rules/surveys/E23-battle-ai.md`); the hero's cast choice and retreat test
follow (T1a6). The refinement decided a crate of its own and that `h3-battle` keeps the
computer's numbers its rules use (BAT-Q52). Layers forbid a domain crate to depend on another.

## Decision

1. **The crate `h3-battle-ai`**: a logic crate (pure, `no_std`, the coverage gate) in the
   **application** layer, depending on `h3-kernel`, `h3-content`, `h3-content-battle`,
   `h3-contracts` and `h3-battle`. The battle lane owns it. Its registration (the workspace,
   `arch.toml`, `lanes.toml`) is a `shared/` pull request before T2.
2. **The function**: `h3_battle_ai::choose(&BattleState, &BattleRuleset, BattleSide, &mut Rng) ->
   Command` for the side to act. One call gives one command. The hero's cast and the stack's
   action of an activation are two calls. Once the hero has cast this round, the state says so and
   the hero's part is skipped, so the draws come in the original's order.
3. **Always legal, always the same**: it validates its choice (`h3_battle::validate`). If the
   original's choice is illegal under the engine's rules, it falls back to Defend and records the
   difference as a stub. A property test asserts that no fallback fires and that the command is the
   same for the same state and stream: random battles, both sides, every difficulty, special
   battlefields and sieges (exit criterion 1).
   **Amended 2026-11-30** (the user, E26's checkpoint): **the fair actor (point 4) chooses a
   refused cast again.** Its world guesses the other hero's spell defences, so the battle may
   refuse a cast the world allows; a Defend there repeats at every turn (the AI lane found a
   battle stalled for about 110 rounds). Its hero's cast is chosen again without that spell
   until the battle accepts one or none is left, then the stack acts; its creature's refused
   cast gives the stack's action without a creature cast. This reads only whether the engine
   accepts the side's own command, which the side may know (its legal commands are its client's
   and the RL environment's). `h3_battle_ai::Decision`'s parts choose again alike. Any other
   refusal still falls back to Defend, and the property tests assert none fires.
4. **It reads the whole state, never an observation, and writes nothing** (ADR-0017 point 4: the
   trusted host). It predicts with the original's estimates, never by applying commands to a copy.
   **A fair variant is to follow** (the user, 2026-10-27, AI-Q10, at E25's refinement): an actor
   that decides only on what its side may know; then fair by default everywhere, this all-seeing
   one kept as a game's option. Until then, and in E25, this one is the battle agent's target and
   trains no agent (ADR-0026 point 8). What it reads that a player may not (found at the
   refinement, not exhaustive): the enemy hero's spell book, masteries, spell bonuses and cost
   changes (the area threat, BAT-AI-007; the protection, BAT-AI-016; the odds' hero value,
   BAT-AI-008), the enemy hero's damage skills and its stacks' magic resistance in the
   estimates, the enemy side's hidden pits in its reach maps (BAT-AI-007).
   **Amended 2026-11-02** (the user, BAT-Q63; E26): **the fair actor is this port, unchanged,
   on its side's world.** `h3_battle_ai::choose_fair` runs `unchecked` on
   `BattleState::determinized` for its side (ADR-0025 point 12a: a copy of the battle with
   everything the side may not know replaced) and validates the choice on the battle. It reads
   nothing hidden because the world does not, and a change of what a side may not know changes
   both the search agent's worlds and this actor. Its first version assumes nothing of the other
   side's hero's private part (a hero of its type with the public part the battle shows); a
   prior sampled per decision and updated by what the side has seen (the spells cast) follows
   in E26's increment 2. The world's seed is drawn from a copy of the caller's stream, so the
   policy's own draws keep the original's order; where the side may know everything, the fair
   choice is the all-seeing one's. `choose` stays the all-seeing original; each caller's lane
   switches its default.
5. **Its draws come from the caller's stream**, never the battle's (ADR-0003 streams). They keep
   the original's order and distributions (`random(a, b)` as `range_inclusive`), but are not
   draw-exact with its `rand()` (a non-goal).
6. **One implementation of the computer's numbers.** `h3-battle` exposes a public module
   `computer` with the numbers its rules already use. That is `aim.rs`: the battle context, worth,
   kill value, the damage estimate, the shot value, the turns, the threat records. It also exposes
   the pathfinder's `Search` (0x4B3400). The rules and the policy call the same functions.
   Anything else the policy needs from private state is added there by the battle lane. Everything
   else lives in `h3-battle-ai`: the turn, the shooter's and the walker's choices, the walk, the
   predictions, the spell context and the evaluators. All its arithmetic goes through
   `h3_kernel::arith::X87` (ADR-0003), as `aim.rs` does.
7. **A move carries only a destination.** The engine walks the original's path (BAT-MOV-003, E23
   T1c). The original's walk ends on its own path to the target, which is the search tree's path,
   so the destination alone gives the original's steps.
8. **The difficulty and `human`**: the policy reads `BattleSetup.difficulty`. It plays its side as
   the computer's whatever `human` says (AI-Q3), and reads the other side's `human` where the
   original reads the acting side's player (the predictions' retaliations on Easy).
9. **The original's slips behind one fix-optional flag** (the user, BAT-Q55): where its estimate
   reads a wrong record, argument, spell, side, mastery or test compared with the rule it
   estimates (survey §4), BAT-QUIRK-25 `quirk.battle.original_ai_slips` keeps the slip in
   `faithful` and estimates as the rule in `strict-fixed`; a later slip joins the same flag. Each
   slip's rule names both variants and its tests cover both. Not slips, ported as read in every
   profile: its orders and ties (the library sort of the order of action above 16 stacks, §7.37;
   the later record, the first of equal hexes) and its draws. The flag is registered (`h3-content`,
   `shared/`) right before the battle pull request that builds the first slip.
10. **Rule ids `BAT-AI-nnn`** in `docs/rules/catalog/battle.toml`, one per routine of the reading:
    the dispatch, the shooter, the hex scores, the walker's choice, the walk, the fallbacks, each
    cast kind, the context, the evaluators by family, and later the hero's cast and the retreat
    test. Each has the source `code` (its §7.x) and its batch rows (survey §3) once played. The
    automatic machines keep BAT-WAR-008 and BAT-SIE-020 to 023.
11. **The cost budget is measured, then set.** From T2 on, a gated benchmark (`benches/ai/`, with
    the AI lane: a batch with `System` neutral seats) counts instructions per decision. T2's
    checkpoint sets the budget from that count; until then the ceiling is 1 ms per decision on the
    sandbox. An optimisation never changes a choice (for example, caching the threat records'
    searches within one decision).
12. **A behaviour version**: `h3_battle_ai::POLICY_VERSION`, bumped with every change of a choice.
    The AI lane's engine identity includes it, so a training record names its opponent. Replays
    store commands and do not change.
13. **The data it needs**: the creatures' Fight and AI values are in the packs. The spells' AI
    values (`SPTRAITS.TXT`, four per mastery: the hero's value in the odds, §7.39) join the battle
    pack before T3, because the neutral side reads them for the enemy hero.

14. **The adventure's facts** (amendment, E23 T6; the user, BAT-Q61 option a, BAT-Q56 option b):
    the retreat test (0x41E570) and the odds' hero value (0x420A80) read facts of the adventure
    that no battle rule needs. The setup carries them derived, as ADR-0023 carries a town's:
    `BattleSetup.retreat: [RetreatFacts; 2]` (the hero's experience, its artifacts' worth by the
    computer's count, a Tavern town to be hired again from, whether the scenario wants the hero
    defeated; private to the side) and `BattleSetup.attacker_ground` (the special battlefield of
    the attacking hero's own tile; public). The battle keeps them as hashed state; no rule reads
    them, so they stay out of the observation (ADR-0014 point 8 covers what rules read). The
    defaults are a hero of whom nothing is known: it never retreats (no Tavern), and the attacker
    stands on an ordinary ground. The game orchestrator derives them (the adventure lane);
    scenarios and replays name them. The viewers' setup fields (CLT-Q4, CLT-Q6) come when a
    full game's viewer needs them.

15. **The automatic Ballista's turn** (amendment, 2026-11-30; the user, BAT-Q65 option (b);
    ADR-0013 point 7 as amended): at the turn the battle hands to a marked side
    (`BattleSetup.leave_question`) the policy asks the retreat test as at any stack's action
    (BAT-AI-024, 0x477EE0's 0x41E570) and answers `Retreat` on a yes (the computer never
    surrenders), else `Automatic { ask_no_more: false }`: the machine acts as the engine's
    automatic Ballista, whose target is the computer's shooter's (BAT-WAR-008). No hero's cast
    there (0x422DA0 leaves a war machine). A choice the battle refuses there falls back to
    `Automatic`, never Defend. `Decision` gives a human's client the same parts (the test
    without its gate, `Decision::human`; the leaving); the client asks GENRLTXT 414 on the
    test's yes while the side's bit is set, and its Cancel is `Automatic { ask_no_more: true }`.
    The policy's choices on unmarked sides are unchanged, so `POLICY_VERSION` stays.

## Consequences

- Callers: `h3-sim`'s `Policy::System`, and the adventure's neutral seat (`AdventureEnv`, the
  server's unowned sides at M5). Both lanes get the function in their inboxes once the neutral side
  is complete (T4).
- `aim.rs` and `pathfinder.rs` turn public through `computer`: their signatures become a surface
  that the battle lane changes together with `h3-battle-ai`.
- A change to a rule the computer estimates moves the shared numbers once. A choice drifts only if
  the policy's own code changes.
- New pack data (the spells' AI values) bumps the pack format and the core ruleset hash; the new
  quirk flag changes the faithful ruleset hashes (the golden and the adventure lane's faithful
  replays' headers, `cross-lane`).
- In `strict-fixed` the `System` seat is not the original's computer but its corrected estimate:
  a training run that wants the original's opponent uses `faithful`.
- The fair actor (point 4's amendment) costs a copy of the battle per call; `world.rs` and
  `observe_as` decide its choices too, so a change there bumps `POLICY_VERSION`.

## Alternatives considered

- **A module of `h3-battle`**: rejected by the user at the refinement (BAT-Q52).
- **A domain-layer crate**: domain crates never depend on each other (ADR-0005).
- **The policy on observations**: the original reads everything. An observation-only policy would
  not be the original's.
- **The fair actor's reads rewritten one by one** (point 4's amendment, BAT-Q63): many touch
  points in `h3-battle-ai` and `computer`, a fair branch in functions the rules share, and only
  as fair as the list of reads. The world is fair by construction.
- **Predicting by applying commands to a forked state**: costlier, and not what the original does.
  Its estimates are not the rules' outcomes, slips included (point 9).
- **The slips ported as read without a flag** (the draft's first proposal), **a flag per slip**, or
  **fixed in every profile**: the user chose one flag for all (BAT-Q55).
- **The battle's stream for the policy's draws**: it would couple a seat's choices to the battle's
  rolls. ADR-0017 point 4 keeps agents' choices off the game's streams.
