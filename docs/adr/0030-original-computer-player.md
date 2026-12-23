# ADR-0030: The original's computer player: a policy module of the game

- Status: Accepted (the user, 2026-11-25, AI-Q32, at E31 increment 2's start; drafted at E31 T1b,
  the checkpoint AI-Q31: point 1 a module for now, points 5, 7 and 10 as proposed); point 13's
  budget amended at increment 5's checkpoint (the user, 2026-12-10, AI-Q76); point 14's world
  amended at increment 6's T6d (the user, 2026-12-15, AI-Q82); point 14's hosts amended at
  increment 7's T7b1 (the user, 2026-12-21, AI-Q94, AI-Q95: a variant per seat); points 11 and 14
  amended for E12's increment 4 (the user, 2026-12-21, ADV-Q76; E12 T37, as built T45)
- Date: 2026-11-24
- Deciders: the user; drafted by the ai lane's agent (E31 T1b)

<!-- Working detail: docs/epics/E31-design.md; the reading: docs/rules/surveys/E31-computer-player.md. -->

## Context

E31 ports the adventure turns of the original's computer player (`Heroes3.exe`, SoD) as a policy
outside the game state, as ADR-0027 did for battle. The reading is complete: 255 functions in three
ranges, each in a phase (survey §4.3), the draws (§4.4), 1 097 x87 instructions (§4.5), what
persists (§4.6), every `ai_*` call sorted into a choice or a rule (§3.6, a ninth rule in §5.3),
the hidden reads and the engine's gaps (§5). The refinement fixed reading first, the computer's rules built by their lanes,
faithful then fair, the memory decided after the reading, port now and stub the gaps (AI-Q22).
The policy reads the whole game (`h3-game`, application layer); `arch.toml` lets a crate depend
only on strictly lower layers, so a crate beside `h3-battle-ai` could not depend on `h3-game`.

## Decision

1. **A module of `h3-game` for now** (the user, AI-Q31): `h3_game::computer` in
   `crates/h3-game/src/computer/`, owned by the ai lane by path (`lanes.toml`), under `h3-game`'s
   purity scan and coverage gate. It uses only `h3-game`'s public surface and the crates below it,
   so that its **later refactor into a crate of its own** (a `policy` layer above application was
   the draft's proposal) moves files and changes no choice. The path is registered with
   `docs/rules/catalog/computer.toml` and `docs/rules/quirks-ai.md` (this ADR's `shared/` pull
   request, before increment 2's code); the ai lane's scoped verify runs the adventure lane's
   crates too.
2. **The function**: `h3_game::computer::choose(&GameState, &GameRuleset, PlayerId, &mut Memory,
   &mut Rng) -> Option<GameCommand>`: the next command of a computer player when the game asks
   something of it on the map (its turn, an open decision in any player's turn), `None` otherwise.
   One call, one command; the host applies it and calls again; a turn ends with `EndTurn`. Its
   battle side is played by the host's battle seat with `h3_battle_ai::choose` (faithful) or
   `choose_fair` (fair), as its player's `GameCommand::Battle` (the module cannot call
   `h3-battle-ai`: one layer). Hosts: the env's computer seat (`h3-sim`), the server's computer
   players and the shell's, each through its lane's inbox.
3. **Always legal**: every command is one `h3_game::apply` accepts for that player (ADR-0004).
   Where the original's step is illegal under the engine's rules, or its rule is missing (a gap),
   the step is dropped (the hero is done for the turn; an answer is `default_answer`'s) and the
   gap is an `AI-STUB-n` naming its epic. Property tests on random and shipped maps, every
   difficulty: no command refused, no fallback where the port is complete, a turn ends within a
   bound of commands, the same command for the same state, memory and stream.
4. **It reads the whole state and writes nothing.** What the original writes and undoes inside a
   value (the hire tried in `ai_town_hero_prospects`, a skill level set and reset, the walk's boat
   marks in the map's tiles, survey §3.6) the port computes on its own values; the pathfinder
   takes the marks as an overlay of the query (the adventure lane's API, its inbox). *Note
   (E31 T2i0, AI-Q41):* that query is `h3_adventure::search`, the original's computer pathfinder
   whole beside the human reach, built by the ai lane `cross-lane`; the marks and the fog are the
   caller's.
5. **The memory is the policy's, outside the state** (decision 5): `h3_game::computer::Memory`, one per
   computer player: carried between its turns only each hero's destination and its points beyond
   (+0x35, +0x41); within a turn the phase, the heroes done, the must-go, the records and weights,
   the danger map and the threats, rebuilt at its turn start (§4.6). A plain value with a canonical
   encoding and a hash; the host keeps it beside the journal and saves it with a saved game; a
   replay rebuilds it by running the policy at the journal's computer commands, checked command by
   command. **No field moves into the state**: no engine rule reads one today; a rule that needs
   the computer's numbers (a default answer, a quick battle) computes them from the state it sees
   (point 6). A record starts empty at the player's first turn start in a game (the original's
   survive from an earlier game, §4.6: a quirk candidate, not reproduced). *Note (E31 T7c1, T7d1,
   T7d4; AI-STUB-8):* the memory also carries the heroes' fight factors for the whole game
   (CPU-SIM-014: two draws a hero type at its first turn's start, from the policy's stream). The
   original keeps the value in the hero record; no engine rule reads it, so it stays the policy's.
   The fair variant's memory, whose world has no history, also carries what its player last saw left
   of the Artifact Merchants' and each Black Market's stock (CPU-OBJ-017), for the whole game, and
   what its own visits emptied (CPU-TRN-007), until the week turns.
6. **One implementation of the computer's numbers.** The policy's values live in
   `h3_game::computer`; a rule of `h3-game` that reads one (the level-up's default answer,
   HER-LVL-006, since T7f5) calls it there. A rule of a lower crate (the quick battle, §3.6 row 1; the
   defender's split, row 8) gets the value moved to a public `computer` module of that crate (owned
   by the ai lane by path, as ADR-0027 point 6's `aim.rs`), and both call it. *Note (E31 T2c,
   T2e; AI-Q34, AI-Q36):* the simulated combat and the spell values went further, at the user's
   word: a public `h3_battle::estimate` on contract inputs, built by the ai lane `cross-lane` and
   the battle lane's afterwards; the fight estimate, Necromancy and the policy's callers stay in
   `h3_game::computer`, and the battle AI's odds call the same spell values.
7. **Battles.** A battle the game fights is played on the computer's side by the host's seat
   (point 2). The original fights no battle without a human side (`ai_quick_battle`, §2.2): since
   E31 T7d6 (AI-Q96) that is a rule of the game, GAM-BAT-018 behind AI-QUIRK-7: under `faithful`
   such a battle is decided at its start by the simulated combat and no seat plays it, under
   `strict-fixed` every battle is fought, the neutral side by the system actor's seat. The policy
   does not depend on which.
8. **Its draws come from the caller's stream** (ADR-0017 point 4, ADR-0027 point 5): the
   destination's noise, 76 to 100 for each candidate scored (§1.9), in the original's order;
   not draw-exact with its `rand()`. The turn start's reseed through the Grail target (§4.4),
   confirmed by its experiment (E31 T5h), is recorded and not reproduced (AI-Q71).
9. **The original's arithmetic**: every value through `h3_kernel::arith::X87` with the original's
   widths, order and truncations (`crt_ftol` toward zero, the f32 stores of f64 results). `X87`
   is nonnegative below 2^64; the computer's values are signed: `h3_kernel::arith::SignedX87`
   (sign and magnitude, `_ftol`'s truncation and its callers' low 32 bits; audited against IEEE
   doubles, ADR-0003's revision of 2026-11-25), joined with this ADR.
10. **The original's slips behind one fix-optional flag**: where a value reads a wrong record,
    artifact, argument or test, or computes a slip (a 32-bit wrap, a wrong constant) and changes
    only the computer's choices (§5's `slip` rows), AI-QUIRK-1 `quirk.computer.original_ai_slips`
    keeps it in `faithful` and values as the rule in `strict-fixed`; each is confirmed by a blind
    re-read before it is built (Q30) and its rule tests both. A candidate that changes the game's
    state is its own entry in its lane's ledger; orders, ties and draws are ported as read.
11. **The difficulty and `human`**: it reads `GameSetup`'s difficulty (all five) and the players'
    `human` flags where the original does (the danger map, the allies' shares), and plays a
    player as the computer whatever its `human` says.
    The rules the original gives its computer alone on the map (E12's increment 4, ADR-0016 points 3
    and 4, ADR-0017 points 1, 6 and 11: a move into the fog, the free Dimension Door, an ally's
    hero's army, the Black Market's price, the loose side) are the engine's and follow the seat's
    `human` flag, not who plays it: the policy playing a seat marked human plays by a human's rules.
    The patrol is the policy's own: it keeps to it on any seat it plays. The fair variant
    plays its seat by a human's rules wherever it can choose (AI-Q101): it does not move into the fog,
    takes no ally's hero's army, pays for its Dimension Door out of its own account of the hero's points
    where the engine takes none, casts Town Portal only where a human's cast would be taken and lead to
    the same town, and moves no artifact between a town's two heroes. What the engine does to the seat
    without asking it stays: the merchants' and the Black Market's price, at most one unit lower
    (TWN-MKT-006, ADV-MKT-007), the bad morale let off (BAT-MOR-004), the defending hero's split army
    (CPU-ANS-012). A battle with no human side decided at its start (GAM-BAT-018, AI-QUIRK-7) favours
    neither variant.
12. **Rule ids `CPU-<area>-nnn`** in `docs/rules/catalog/computer.toml`, one per routine of the
    reading (the frame, the planning, the walk, the values by family, the simulated combat, the
    towns, the hires, the answers), each with its code reading's source (`original-data`, the survey's §) and its trace.
13. **Cost and version**: a gated benchmark counts instructions per computer turn from increment
    2 (`benches/ai/`), each change's regression guard. **The budget** (amended at increment 5's
    checkpoint, the user, 2026-12-10, AI-Q76; until then 50 ms a turn): the wall time of a computer
    turn as `h3 ai sweep` measures it (release, two games at once on the sandbox's two CPUs,
    nothing else running), by the map's size: each game's mean turn at most 50 ms on S (36),
    160 ms on M (72), 200 ms on L (108) and 300 ms on XL (144), and no single turn over 1 s, on
    every shipped map to day 28 at any difficulty in either profile. Increment 5's sweep held it
    (the slowest games' means 37, 138, 179 and 256 ms, the worst turn 831 ms; E31 log T5i); the
    sweep checks it again at each later increment's close, and an optimisation is due only where a
    game is over. Increment 6's held it for both variants (E31 log T6g, AI-Q93: 1 600 games each;
    the fair one's slowest 40, 154, 111 and 280 ms, the worst turn 722 ms; the faithful one's 48,
    113, 150 and 232 ms, the worst 701 ms; Good to Go, S, between 48 and 51 ms from run to run,
    watched). Increment 7's first sweep found the fair variant over it in 20 games of 1 600, with 5
    turns over 1 s; its turns were made two to four times faster (E31 log T7c6, T7c9), and the last sweep held it
    for both variants in all 3 200 games (E31 log T7c9: the fair one's slowest 36, 81, 88 and 114 ms, the
    worst turn 361 ms; the faithful one's 32, 132, 131 and 180 ms, the worst 526 ms). The wall clock of a
    shared machine reads the same games up to 40 % apart: compare builds by instructions. An
    optimisation never changes a choice. `h3_game::computer::POLICY_VERSION` is bumped with
    every change of a choice and joins the lane's engine identity.
14. **The fair variant** (increment 6; its world amended at T6d, AI-Q82): `choose_fair`, with
    `choose`'s signature, runs this port on its player's world, unchanged but for its searches'
    fog (`SearchFog::Human`: the fair one plans as a human, AI-Q41). The world,
    `GameState::world(rules, viewer, seed)`, is a copy of the game with everything the player may
    not know (the projection, `docs/06-security.md`) replaced by the projection's fact or a plain
    guess from public facts, its first version's guesses plain; it is assembled from one part per
    context, each beside its `observe` (as `BattleState::determinized` for battle), built by the ai
    lane `cross-lane` and then owned by each part's lane. The survey's §5.2 (40 hidden reads) is
    its checklist, `docs/epics/E31-design.md` §5 each read's replacement. It keeps every id the
    projection shows (players, heroes, tiles, an object's type and anchor, the `TownId`s up to the
    highest seen, an unseen town below it a placeholder with no place) and numbers its objects
    anew; its streams come from a seed the policy draws from its stream. Properties: the viewer's
    observation of its world is its observation of the game; two games with one projection give
    one world, so one command; the world of a world is that world. `choose` stays the faithful
    original. **Its hosts** (E31 T6f2, AI-Q90; a variant per seat since T7b1, AI-Q94 and
    AI-Q95) play each seat in a variant fixed for the host's life (`h3_game::computer::Variant`):
    a player's commands and its battle sides by its own variant (its battle seat, point 7), so no
    memory passes from one variant to the other; a battle's unowned side (a wandering monster's,
    a bank's guards) by the variant of the hosted player whose side it fights, else (an outside
    seat's or nobody's) by the neutral seat's own, so that each variant meets the neutrals as in
    its own games. A real game's hosts (the env, the server, the sweep) give every seat one
    variant, the head to head (E31 increment 7) one each player; the server's handed-over colours
    in the variant its offer's computer names (`Fair` the fair one, `AllSeeing` the faithful). A game's
    host plays the fair variant unless the game's option names the faithful one (`Variant`'s default, E31
    T7e; AI-Q22, decision 3; AI-Q100). **Between the world and the game**
    (E31 T6g, AI-Q91): the world's objects are numbered anew, but a command names no object by its
    index (since E12 T44, E12 decision 88), so a fair command is the game's as chosen; a structure a
    rule computes from the whole map keeps the game's result restricted to what the world keeps,
    never the rule run anew on the kept part (a kept Subterranean Gate leads where the game's does,
    else nowhere). *Note (E31 T7f3, AI-Q98):* one answer comes from the game itself: whether its
    player's listing gives a dig its world accepts (an event on the tile refuses it), the bit that
    player is shown at that moment; the memory keeps the refused tile until the week turns.

## Consequences

- `h3-game` holds a second lane's module, as it holds the town lane's: its build, coverage and
  `check-lane` cover both; the hosts (`h3-sim`, `h3-server`, the shell's adapter) call it with
  their battle seat beside it.
- The memory is not hashed state: a replay or a saved game carries it or rebuilds it (point 5); a
  host that loses it changes only the computer's destinations of one turn.
- The nine rule rows (§3.6, §5.3) are the lanes' (their inboxes, E31 T1b); the policy planned as a
  human until each lane decided, and a decided rule changes the policy's plan only where the rule is
  the original's. The map's rows are all decided: the town lane's by E09's increment 9, the
  adventure lane's by E12's increment 4 (point 11; row 3, a boat from afar, no asymmetry).
- The slips' flag changes the faithful ruleset hashes when it is registered (increment 2 or
  later), `cross-lane` for the replays' headers, as BAT-QUIRK-25's did.

## Alternatives considered

- **A crate `h3-game-ai` in a new `policy` layer** (the draft's proposal): the clean boundary, but
  a layer change before any code; the user chose the module now and the crate later (AI-Q31).
- **An adapter crate** (`h3-sim`'s layer): adapters are not logic crates (no purity scan, no
  coverage gate).
- **The policy on domain crates only** (no `h3-game`): its answers and commands are `h3-game`'s
  types, and it must see the whole game.
- **The memory in the game state**: hashed and saved for free, but every computer's private plan
  in every player's state and its encodings; the original keeps none of it in a save but the
  destination.
- **The quick battle decided here**: it is a rule of the battle's outcome, the lanes' (decision 2).
- **A flag per slip, or the battle's flag reused**: as BAT-Q55 decided for battle, one flag; the
  computer player's own, so each AI's original can be chosen alone.
