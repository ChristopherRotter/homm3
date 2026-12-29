# Town lane — standing traps

Grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc).

## Working in the adventure lane's crates

- **A queued task may be under way on its branch already** (E09 T83b): a sub-task pushed to
  `town/<task>` without a pull request is in that branch's HANDOFF only, while `master`'s still
  says the task is next (T83a was redone by a second session until the push was refused). Before
  planning, `git ls-remote origin 'refs/heads/town/*'`; if the task's branch exists, read its
  HANDOFF and queue (its commits win).

- **Never build `xtask` of another worktree into the main clone's target dir** (E09 T26a1): the
  binary keeps its worktree's root, so a later `cargo xtask` in the clone runs every step
  (verify, bench-check, check-docs) on the other tree without a word. Run a worktree's `xtask`
  with its own target dir; if it happened, `cargo clean -p xtask` in the clone.

- **Never build `master`'s `h3` into the main clone's target dir either** (E09 T87):
  `CARGO_TARGET_DIR=<clone>/target cargo rustc --release -p h3-cli` run from `target/wt-master`
  writes the same `deps/h3-*` file and fingerprint as the clone's build (its dep-info then names
  the worktree's sources), so the clone's next `bench-check` finds `h3` fresh and measures
  `master`'s binary (its `--update` recorded `master`'s counts). Build the master worktree into its
  own target dir, or `rm -rf target/release` before measuring the branch.

- **A failing verify step does not stop the run** (E09 T87): after a failed `coverage` the scoped
  verify goes on to `determinism`, `bench-check` and `original-data` (about 25 minutes). Before
  starting another run, stop the first (its `xtask verify` and its `verify-step` child), or both
  build and measure in the clone at once.

- **Never run `cargo xtask …` while a verify runs in the same clone** (E09 T71c), not even
  `check-lane` or `check-docs`: it rebuilds the tool, and the running verify then stops with
  "could not start verify-step …". Run such checks before or after, or from another clone; resume a
  stopped verify with `--only <the steps left>` (after coverage: determinism, bench-check,
  doc-drift, original-data, plus any failed step).

- **A worktree's `original-data` link gets committed** (E09 T32): `.gitignore`'s `/original-data/`
  matches a directory, not the symlink a worktree uses to share the main clone's staged files, so
  `git add -A` adds the link. Put `original-data` (no slash) into `.git/info/exclude` (shared by
  every worktree) before linking, and check `git ls-files original-data` before a push.

- **Ownership is by the longest match** (`lanes.toml`): only files whose path starts with `crates/h3-adventure/src/town`, `crates/h3-game/src/town`, `crates/h3-map/src/import/town` or `crates/h3-map/src/writer/town` are this lane's. A `mod town;` line in a `lib.rs`, a field in a state struct, a hash, a version constant, a replay or a bot report is the adventure lane's: such a pull request is `cross-lane` (the label at once), and `cargo xtask check-lane --cross-lane` is its local check.
- **Merge in order:** before a task starts and before a pull request opens, look at the adventure lane's open pull requests (its HANDOFF). When both lanes bump the same version, the second rebases and bumps again, and re-records the replays a second time (skill `homm3-rerecord-replays`).
- **The `original-data` step needs all four LODs** (E09 T60a): `h3-harvest`'s `--check` reads
  `H3sprite.lod` and `H3ab_spr.lod` beside `docs/08-work-process.md`'s two, so staging only the
  census's files fails the step after its build. Stage the `homm3-sandbox-session` skill's list
  (each LOD in its own call); the step takes about 32 minutes, `h3-sim`'s computer games the most.
  A LOD still landing when `sandbox-setup.sh` copies is left out (E09 T70: both sprite LODs): check
  `ls original-data/install/Data` before the step, `cp -rn` the staged folder again if one lacks.
- **The adventure lane's traps apply** to its crates (forks without deep copies, server-only RNG seeds, template masks, staging the shipped maps): its `TRAPS.md`.
- **The scoped verify** `cargo xtask verify --scope town --summary` also runs the adventure lane's crates, replays and benchmark workloads (`verify_with`); its `check-lane` step fails by design on a `cross-lane` branch. It does not run the other lanes' tests (`h3-cli`'s ai census, E09 T8a1's CI failure): a change to the setup's checks or the static map also runs `cargo test --workspace --exclude xtask --all-targets`.
- **A new game command, answer or event variant breaks matches in other lanes' crates** (E09
  T18b1): `h3-map`'s property tests (`play.rs`' `as_move`, `view.rs`' told views), `h3-sim`'s
  action entries, `h3-files`' replay words; the scoped verify builds `h3-map`'s tests only in its
  clippy and coverage steps. Run `cargo check --workspace --all-targets` right after adding one.
- **A new field of `AdventureState` costs every fork** (E09 T68c): even an empty
  `Option<Arc<…>>` cost `fork-dwellings-xl-144` +0.54 % (21 Ir a fork: the larger state's
  `memcpy`, its drop and the env's fork), over the +2 % gate with `master` already at +1.64 %
  (the fork workloads stood at +1.5 to +1.9 % on `master`, 2026-12-03). Keep new per-game
  adventure state in the town lane's always-present block (`town/merchants.rs`' `Merchants`, as
  the towns' sea points) or measure every `fork-*` workload against `master` first.
- **A generic collection in a `StaticMap` or `AdventureState` method moves the reach's codegen
  unit** (E09 T80a): the Obelisks' numbering collected into a `BTreeSet<(u8, u16, u16, usize)>`
  inside `StaticMap::number_obelisks` (a method: `state`'s unit, whatever its file) added about
  200 mono items (the set, its sort, its nodes); the 16-unit merge then put `movement` beside
  `Reach::search` (`walking_step` `[Internal]` there) and `Reach::search` cost +10.4 % on the same
  games (`reach-xl-144` +7 %, nine `random-play-*` +4 to +7 %, every other function the same). A
  selection over a small `Vec` (the next key above the last, no sort) restored `master`'s units.
  Check the partition in minutes with the adventure lane's `-Zprint-mono-items` recipe before a
  bench run.
- **New code in `h3-adventure`'s `state::draws` slows the reach loops** (E09 T57, as E08
  T124b1's banks; the adventure lane's `TRAPS.md`, the codegen units): the pool's marks and
  restart there cost `Reach::search` +10 % on the same games (`reach-xl-144` +6.6 %, every
  random-play and reach workload +3 to +9 %); the same code in `state/pool.rs` measured flat.
  Put new adventure code in a module of its own first, then run a reach workload against
  `master`'s worktree.
- **A new field of a town part type meets another lane's new literal** (E09 T56's #1189 and E31
  T2d's #1190, each green alone: `master` 6035ed8 did not compile `h3-game`'s tests): `BuildingDef`,
  `TownParamsDef` and the other `h3-towns` definitions are built by literals in the AI lane's
  `h3-game/src/computer/` tests too. When another lane's pull request merges after your CI run,
  merge `master` again and run `cargo check --workspace --all-targets` before yours merges.
- **A new command on the wire takes its replay word in the same pull request** (E09 T38a1):
  `h3-server` journals every command the wire accepts in the replay text
  (`h3_files::adventure::format_command`, `journal/whole.rs`), so the word (`h3-files`) and the
  adventure replay format's bump (`h3-sim`'s `REPLAY_FORMAT_VERSION`, the goldens' `format` line,
  `h3-cli`'s and `h3-sim`'s literals) go with the command's variant, whether or not it is listed.
- **The town scope's coverage does not gate `h3-protocol`** (E09 T38a1's CI: two regions of a
  new fold, an `if let`'s untaken path and an `if` that never failed): after mapping or folding a
  new wire type, run `target/debug/xtask verify-step coverage --scope server` (after `source
  scripts/llvm-tools.sh && llvm_tools_env`; about 10 minutes) before the pull request.
- **A new town command in the legal set changes every random game with an owned town** (E09
  T19c1, T27): the env's agent draws it, so `h3-sim`'s town-map tests (`tests/towns.rs`: the
  play's seed, the fork's siege seed) and the `*-towns-36` workloads move. Search seeds with a
  throwaway `#[ignore]` test in release, its `CARGO_TARGET_DIR` outside the worktree: only
  `/target` is ignored, and `git add -A` took a `target-rel/` (E09 T27). Since the hires (E09
  T38a2, encoding v12) every game hires 10 to 16 heroes and spends its gold on them: a siege
  against a visitor with the garrison merged met 8 games of 399; search a few thousand seeds
  (400 games of 21 days about 50 s in release, without the masks' checks).
- **A command listed without an env entry shifts every random game** (E09 T82a): the rollout's
  `choose` draws uniformly over `legal_commands` and ends the turn on one it cannot encode, so a
  command listed for most heroes (the dig) moves every game, workload and bot report. Leave it out
  of the draw (`commands.retain`) until its entries land, as decision 56 did for the builds.
- **An added object that random play adds in numbers must stay out of the searches' walk** (E09
  T82b): the dug Holes were marked in `Added::tiles`, so every search and visit lookup on a Hole's
  tile walked every added object (`added_live`, `added_visited`); once the random agent dug,
  random play cost up to +57 % (29 % in `added_live`). The Holes' own grid (`Added::holes`) and
  `Added::covers` for the searches restored it; a second bit test in `live` cost the month's walk
  +7.9 % (`month-start-xl-144`), so `live` keeps its one test. To tell code from changed games,
  measure with the new command left out of the draw (a `retain` in `choose`, not committed).
- **A listed command refused on a hidden event's tile breaks the events property** (E09 T82a):
  `h3-game`'s `a_hidden_event_changes_nothing_a_player_sees_until_it_fires` compares the listings
  of two games that differ by an event; the dig's refusal there (`TWN-QUIRK-35`) is its one
  exemption. A new command that reads the tile's events asks the user (ADV-FOG-007) first.
- **A new listed town command needs the plans' oracle in the same pull request** (E09 T70):
  `h3-map`'s `play.rs` lists what `apply` accepts of `town_builds`' candidates (add the command
  there, in the listing's order), checks each listed one (`check_town_builds`' dispatch fails on
  an unknown one) and every payment (`ResourcePaid ... without an offer`). The scoped verify runs
  those properties only in its coverage step (about 40 minutes): run `cargo test --release -p
  h3-map --lib tests::` with a `CARGO_TARGET_DIR` of its own (about 2 minutes) once the listing
  works.
- **A new golden adventure replay moves three counts in the server lane's tests** (E09 T29a's
  CI): `h3-protocol`'s `tests/game_fold.rs` (`golden`) and `tests/game_session.rs` (the
  restores), `h3-server`'s `tests/record.rs`; their fold, query and session gates also play every
  replay. The scoped verify runs neither crate: after adding a replay run `cargo test
  --no-fail-fast -p h3-protocol -p h3-server` (CI's test run stops at the first failing binary).
  A rehash too (E09 T68b): `h3-server`'s `tests/record.rs` pins `army-dialog-s1`'s checkpoint and
  final hash in its broken-replay cases and its record line.
- **`h3-towns`' ruleset test core feeds the pinned part hash** (E09 T91b): a creature added to
  `ruleset/tests.rs`' `core()`, even appended, moves `the_hash_is_pinned_and_follows_the_content`'s
  value with no encoding change; a test that needs more core builds its own (`core_with(true)`).
- **A change of the town part's hash moves only the goldens' `town_ruleset_hash` line** (E09
  T77a): patch that header line in `fixtures/replays/adventure/` (174 files, one value) and run
  `target/release/h3 adventure verify --root . fixtures/replays/adventure/*.toml
  fixtures/replays/adventure/original/*.toml` (seconds; every checkpoint and final hash checked).
  A re-record with `h3 adventure run`'s seed, profile and difficulty flags alone ends the games
  early ("the game is over"): the headers' players and `endless` are not among those flags. The
  bots' records hold no town hash. The new value: a throwaway test printing
  `compile(&ORIGINAL_PACKS, "base:faithful")`'s `content_hash()` in `h3-pack-towns`.
- **A new type in the base adventure pack, or an import version, moves every golden** (E09
  T77b): the header's `adventure_ruleset_hash` and `[map]`'s `import_version` in all 169, and
  the checkpoints and final hash of each game holding an AB or SoD type (their ids move by one;
  48 files). Put the new type last in `packs/base`, then re-record from each file's own header: a
  throwaway `#[ignore]` test in `h3-files`' `adventure` module (`parse_replay`,
  `load_rules_setup` with the header's ranking and options, `read_map`, `import_map`,
  `Replay::setup`, `Replay::record_commands` or `record_endless_commands`, the file's `players`
  and map path kept, `replay_to_toml`; about 7 s in `fast-test`), with `original-data` a real
  copy (`cp -al`), not a link (the map path "leads outside" the root); `git diff` must show hash
  and version lines only. The bots' records' engine line moves with the part's hash.
- **The scoped verify's clippy skips `h3-sim`** (E09 T27's CI: a one-element `for` in a town-map
  test): after a change there run `cargo clippy --workspace --all-targets -- -D warnings`.
- **A hire dialog's creatures for the env come from `GameState::hire_stock`** (E09 T27): a new
  source served elsewhere leaves its `Buy`s without an entry, and the random agent falls back on
  `EndTurn`, which the game refuses (`DecisionOpen`).
- **A listing is folded, not collected** (E09 T38a2): `legal_commands` pushes its chain into a
  list sized 16 with `for_each`, which runs each part's own fold; `collect()` went through the
  nested `Chain`'s `next` and the list's regrowths, which the hires' longer lists made cost
  `legal-towns-36` +17 % on the same games (+4.6 % folded; a size of 8 was worse). A test that
  does not depend on the town (the price, the room on the map) runs once a listing
  (`town::hire::hire_slots`), the town's own (the entrance, the Tavern) after it.
- **A town's entrance from its template is dear in a listing** (E09 T28a): `MapObject::entrance`
  walks the visitable mask's offsets; three checks a town a listing cost `legal-towns-36` +56 %.
  Read `StaticMap::town_entrance` (cached at the build) and find a visitor by comparing the
  player's heroes' tiles with it; `StaticMap::town_at` for every hero costs too (+26 %).
- **A walk over the towns' armies at the day's start is dear** (E09 T28b1): the week's
  resources over the upper bars' stacks as a `Chain` of `Flatten`s into a `BTreeSet` cost
  `day-start-builds-36` +7.9 % and `day-start-towns-36` +5 %; noting only the creature types
  with an ability in a short `Vec` (most stacks pass over with one lookup) left +0.2 %.
- **A hero's maximum spell points are dear at the day's start** (E09 T49a1): the night's refill
  as its own pass after `regain_mana` (`max_mana` again for every refilled hero) cost
  `day-start-builds-36` +5.4 %; the regain now takes the refilled heroes
  (`town::guild::refilled`) and computes their points once. A new day-start rule on a hero's
  points goes into that walk too.
- **A listing's test of a town's guild is dear** (E09 T49a2, the opening): asked of every owned
  town a hero stands in at every listing, `vortex` or `teaches` hero by hero cost
  `legal-towns-36` +49 % on `master`'s games (no opening listed): `guild_level` walked the
  standing set once a level, `can_learn_spell` built and dropped a `BTreeSet` of the hero's
  effects per spell, `vortex` derived the standing set in every town (the week's flag is set in
  every town). `h3_towns::opening_gives` answers the listing alone: the part's derived
  `GuildRoles` per record (unhashed, as the Portals: the roles' sets and the buildings that can
  supersede a guild or a Vortex, the only ones walked), the shown spells as one `SpellSet`, each
  hero's known spells taken first, its book and Wisdom read once (`h3_heroes::spell_learner`);
  and `legal_builds` finds the hero on a town's entrance once for the hires, the opening and the
  moves (`AdventureState::town_entrance_hero`). Left: +5.3 %, the rule's own cost (about 470 Ir a
  listing). A new listed town command shares that lookup and reads derived roles.
- **A listing's chain carries what it lists** (E09 T49b, the spell book): a
  `then_some(GameCommand)` in `legal_builds`' per-town chain is part of the chain's state, copied
  with it and growing the closure past inlining (`legal_builds` outlined, `memcpy` up): carry a
  `TownCommand` and map once (`open.into_iter().chain(book).map(GameCommand::Town)`). A test the
  same for every town (the book's price) is not always cheaper once a listing: asked after the
  town's own tests (a hero there, a guild) it ran for one town in six. A hero's own book
  (`h3_heroes::wears_spell_book`) walks all its effects (about 170 Ir): ask it last. The
  opening's and the book's questions read the town's derived roles once (`h3_towns::guild_offers`).
  First build +5.5 % on `master`'s games, +1.6 % after the pass. A walk the listing makes only
  sometimes (E09 T79a, the Castle Gate's destinations) as a closure iterator carried in the chain
  cost `legal-towns-36` +1.39 % (`memcpy` +326 k); an iterator of its own with a `fold` that ends at
  once, its state 24 bytes (`town::gate::Gates`), +0.68 %.

- **A listing's lot is integer, its record by index** (E09 T58a2, the market window): asked of
  every owned town with a market at every listing, `resource_lot` pair by pair (the market's
  float arithmetic, `X87`) and the trader's count cost `legal-towns-36` +21.9 % on `master`'s
  games; `MarketParams::cheapest_lot` and `cheapest_at_every_count` (derived at the part's build,
  not hashed) answer the trades with a compare, the count only where the worst count's lot is not
  paid, the window's hero only where the merchants or the guild stand: +3.6 %. The rest was the
  record's binary search per town (about 50 Ir): `TownRuleset::town` and the derived roles read
  the record at the faction's index first (`record_index`), +0.02 % with the market listed. A new
  listed town command reads integers derived at the build and the record once. The view's trades
  likewise (E09 T89b2): 42 pair-by-pair `trader_lot` calls a view cost `legal-trades-36` +1.3 %;
  the count's row read once (`MarketParams::trader_lots`) −0.6 % against `master`.

- **A listed service asked of every owned town is dear** (E09 T59a, the war machines and the
  boat): `legal-towns-36` on `master`'s games measured +2.79 % at the first build, each test
  reading the town's record and its standing set; one question to the town part for both
  (`h3_towns::service_offers`), asked only where a hero stands or the town has a boat spot (a town
  without one stands no Shipyard, TWN-SET-011), and the town's services as one small iterator in
  its chain (two `Chain` levels cost +0.25 %) left +1.98 %. Measure a new listed town command on
  `master`'s games (the rollout's `choose` made to skip it, a scratch edit) against `master` built
  in the same sandbox, whose counts drift from the committed baselines (+0.73 % here).

- **CI's `bench` job stops at 60 minutes** (CI phase 1, 2026-11-25: the verify runs as the
  parallel jobs `gates`, `coverage`, `replays` and `bench`, each capped at 60 minutes and never
  raised again; `docs/05-testing.md`, "CI"): `bench-check` alone runs in `bench`, so a workload
  whose random games grow (E09 T38a2: the hires tripled `reach-towns-36`'s queries, 107 s under
  callgrind for 17 s) adds to that job in every pull request's run: time a re-baselined workload against `master`'s and shorten its games in the same task when it
  grew by more than a few seconds.
- **A workload already near the gate on `master` fails on noise** (E09 T70: `week-start-taverns-36`
  at +1.96 % on `master` in the sandbox, +0.11 % of inlining noise, failed `master`'s CI after the
  merge at +2.05 %): when the lane's bench shows a workload above about +1.8 % on `master` built in
  the same sandbox, re-baseline it in the task's pull request with that reason (CI counts as the
  sandbox does, within a few hundred Ir).
- **The adventure benchmarks follow the heap:** a change that only adds a few small allocations
  at the build (the town part's content) moved `day-start-xl-144` by +1.6 % through glibc's
  `_int_malloc` alone (E09 T8c2). Compare per function with `master` built in the same sandbox
  first (skill `homm3-bench-regression`); with every counted function the same, re-baseline the
  workload with the reason in its description.
- **A list of towns past 1 KiB meets the heap's large-request path** (E09 T91d1): the week's
  `rewrite` collected the changed towns into a `Vec<(TownId, Town)>`; once a town grew from 96 to
  128 bytes (the 32 counts), eight of them crossed glibc's 1 024-byte large request and every week
  ran `malloc_consolidate` (`month-start-builds-36` +3.8 % with the week's per-index clone).
  Write each town as it is computed, and walk a town's growing indexes into one copy
  (`TownGrowth::growing`, `Town::set_available`): −1.1 % against `master`.

## The property plans (`h3-map` `src/tests/play.rs`, `view.rs`; the adventure lane's files)

- **The fog shrinks at a Cover** (E09 T69b, TWN-COV-001): from day 2 a standing Cover takes a
  disc from every other team's explored grid at the new day, so a grid, a view's tiles, heroes,
  boats, objects, towns and map garrisons may leave the view at a day change. `view.rs`'
  `check_told` and `play.rs`' other-players check let them go only with a `TilesHidden` told to
  the viewer, and require the tiles lost to be exactly its count. A new oracle that assumes the
  explored tiles only grow reads `TilesHidden` the same way; the hygiene property's "never seen"
  is the tiles explored at any point of its game, not at its end (E09 T71b: a tile seen on day 1
  and hidden later let `vary` change what the viewer had seen).

- **A town's counts and Portal are its owner's view** (E09 T26a1, T26b): `check_towns` lets the
  counts change only with a week's start, a build or a town event of the town, the Portal only
  with a week's start, a build, a capture or a dwelling's flag for its owner, requires the
  owner's `TownChanged` for either, and compares the rest of the record as before. A new writer
  of them (T27's hire) is told and taught there.

- **A town record's field the oracle over every command does not know** (E09 T49b's CI):
  `check_towns` compares a town's record before and after every command, the counts and the
  Portal set aside; T49a1's hire Vortex cleared the week flag, which only the hire's own check
  knew, and `master`'s games never met a Vortex hire until the books changed their course. The
  flag is now set aside there too, allowed to clear with a `SetSpellPoints` told for the town's
  hero and to be set at a week's start, told to the owner. A new field of `Town` is taught to
  `check_towns`, not only to its command's check.

- **A new part of the day's income meets `check_income`** (E09 T68b): the plans' income oracle
  sums each player's day independently from the state before it (mines, towns, heroes, weekly
  creatures); T68a's Treasury passed its CI by chance, T68b's Pond failed the play property at
  once. A new income part is added there in the same task; a part drawn during the day (the Pond's
  week) is read from the state after it, its draw checked by `check_towns`.

- **A silent write of a hero's details meets two oracles** (E09 T49a1, the night's refill and a
  hire's Mana Vortex): `play.rs`' conservation (`check_conservation`) folds each hero's details
  from its told changes, with the day's regain and the towns' night modelled at `DayStarted`
  (`night_refill`, read from the state before the command), and `view.rs`' hire fold
  (`check_hired`) builds a hired hero from its slot's view and parts; a hire's check
  (`check_town_hire`) compares the town's record whole. A new silent writer is modelled there.

- **A gain at a town's visit reaches heroes of other players and turn starts** (E09 T67a, the
  buildings a hero visits): the visit runs at the visit's end, `Open`, every build (a town
  event's too, inside a turn start) and a hire, for the visitor and the garrison hero of any
  player. Three oracles met it in the scoped verify: `check_isolation` (another player's hero's
  Stables points, `stabled`, and its level-up opened by the Academy's experience), `check_timed`
  (a town event's build's gains modelled after its learning, the levels left out) and `view.rs`'
  `check_hired` (the hired hero's gains and levels folded). A new visit gain is taught to all three,
  and (E09 T71b, the hero towns' visitors) to the listed opening's two: `accepted_builds` (an
  opening whose change is the adventure's alone, the Stables' points and mark, is listed) and
  `check_town_open` (each hero's Stables and building visited once in the visit's order).
  One command can open **two level-ups of one player** (a build's garrison hero's, then its
  visitor's; E09 T67c, found by CI by chance): the engine queues the second (GAM-DEC-002) and shows
  the first, so `check_told` keeps each viewer's waiting ones across commands (`later`) and
  `check_progression` passes a pending level behind the shown one.

- **A plan's town has no `KINDS` entry** (E09 T9b1): `towns_laid_out` lays the plan's towns
  (`TownPlan`) out after every other object but the boats, each with a template appended after
  the objects'. Code that reads a plan object's kind from its template (`(template - 1) /
  BLOCKERS.len()`: the cover tests' `kinds`) skips `Body::Town` first, or it indexes past `KINDS`
  or misreads a kind; `view.rs` has `kind` and `footprint` (E09 T9b2b), which do.
- **The thin cover tests move with the steps:** a new run kind in `steps()` changes every
  property's and cover test's games. `Step::Town` on a map without towns plays as `Step::Hire`
  (before its own settling, which declines every question), so that the dwellings' cover test
  keeps its counts; raise a cover test's cases, not its draw (the adventure lane's `TRAPS.md`).
  Either lane's new plan field or step kind moves the other's cover tests too: after merging the
  adventure lane's plans, run all of `h3-map`'s tests again (E09 T19b's merge of #830 raised its
  teleporters' cover test to 512 cases).

- **The turn start is compared whole** (`check_timed`, E09 T19b): every event after a command's
  first `TurnStarted` must be what the map's timed events and then the owned towns' events give,
  in order (a town event's views after its `TownBuilt` or its `TownEventFired` are left out,
  the told-views property's; E08 T115a and E09 T27 met an event's creatures told without a
  building). A new event at a turn start (increment 3's creatures, a week's growth told) is
  taught there, or every property fails at the first such turn. A town event's Tavern re-tells
  the map garrisons' views at its owner's new level (`garrisons::Told`), left out there with the
  towns' (E09 T60b: a gap of `master`'s met once the service towns' custom sets stood no Tavern).

- **A public draw under the hygiene property** (E09 T9b2a's cut; T9b2b's `hygienic`): the
  hygiene property (`a_viewer_learns_nothing_it_cannot_see`) builds its other game with another
  seed, so a setup draw a viewer sees (a random town's faction, a neutral garrison, a random
  dwelling's type, since E09 T18b2a an owned town's buildings: a standard set with a Fort draws
  its level-2 dwelling) must have one outcome in its plans; and the towns' draws come first in the
  setup stream (design §14), so an unseen town's change (owner, garrison, removal) moves every
  later draw. A new plan field that draws at the build goes through `hygienic_town`. The guilds'
  draws (the towns' stream, at the build) show wherever a guild stands: since E09 T68c the hygiene
  test's map has none (`guildless`: the five levels forbidden, a standard set as its custom
  equal, no event's guild); a new seeded draw a viewer sees after a build goes the same way. Since
  E09 T88 an unnamed town's name is such a draw (the setup stream's last, TWN-NAM-001): the test's
  map names every town (`named`, which `guildless` calls). The told
  views (`views_move_as_the_events_say`) vary nothing and play the plans' towns as drawn.
- **What the build picks from an object's surroundings shows later** (E09 T9b2b, a gap of
  `master`'s): `vary` keeps the inputs of such a pick, a Shipyard's boat tile (ADV-SHY-001: its
  offsets' terrain and objects) and a random dwelling's resolved footprint (`object_reach`); a
  seen town's `TownId` counts the towns before it, so a town is removed only after every seen one
  and added after every other.

- **A guard's battle comes before the town's visit** (E08 T103d, decision 279): a step onto an
  undefended town's entrance that a guard watches leaves the hero on the entrance while that
  battle is open, or the guard's question (a monster's offer to join); the capture follows the
  answer. A check over a town's visitor (the hero on its entrance, TWN-VIS-002) exempts a hero
  whose player has an open decision (`GameState::has_decision`), as `check_invariants` does
  (the battle since the server lane's CI, 2026-11-09; the question since E09 T19c1's CI).

- **A garrison hero is off the map but still a hero** (E09 T28a): every oracle over the heroes on
  the map (`check_isolation`, `armies` for conservation, `check_invariants`) counts
  `AdventureState::town_heroes()` too, or a hero entering or leaving its garrison reads as a hero
  lost or made; the town's moves are probed among the town commands (`town_builds`). Since T29b
  the plans' `Step::Town` enters garrisons, so the battle's oracles meet one that defends and
  wins (it stays in the garrison, its army even empty), raises and levels up: `hero_anywhere`
  reads a battle's hero from either (`check_battle_end`, `check_heroes_after_battle`,
  `check_progression`, `check_conservation`'s levels), and `check_isolation` lets the battle's
  garrison hero change. E09 T60b: a town's University opens for its garrison hero too
  (`check_town_university`, `check_decisions`' `UniversityOpened` read `hero_anywhere`).
- **A new plan step meets oracles no game reached before** (E09 T29b: the hero moves met three):
  after changing what a step plays, run the properties of `play.rs` and `view.rs` at five times
  their cases once, `every_step_keeps_the_commands_invariants` at ten (raise the two blocks'
  `cases`, then put 48 back): 240 cases missed two that CI's seeds met.
- **A command listed for every hero outside a decision floods the plans** (E09 T38b2): `pick`
  draws a kind uniformly, so a dismissal in `managing` would be played in about one
  `Step::Manage` of five and empty the maps of heroes. `managing` leaves the dismissals out and
  `dismissal` plays one in one step of sixteen; a new command of that kind goes the same way,
  and `check_isolation`, `check_conservation` and `check_management` learn what it takes away.
- **A tavern hero shown ends the hygiene's comparison** (E09 T38a2): the slots' heroes are draws
  of the taverns' stream, which the other game's seed and types move (`without_tavern` hides the
  viewer's slots), so a hire the viewer is told (its own, or another player's on a tile it sees)
  ends it, as a battle does. A new way a tavern hero reaches the map (T38b's returns, T39a's
  map Tavern) ends it too.
- **The hygiene's other game keeps every ownable object's entrance land** (`view.rs`' `vary`,
  its `entrances`): the import refuses one entered from water (`OwnedOnWater`). A new ownable
  body (E08 T116b1's map garrisons, missed until T29b) joins that list.
- **The hygiene varies armies a viewer may still see** (E09 T50, the inbox's seed of 2026-11-21):
  `vary` changes every other player's hero army (ADV-FOG-006 shows none on the map), but a
  garrison hero's army is its town's garrison, told at the viewer's level (TWN-VEW-002): a
  town told whose upper bar differs between the two games ends the comparison, the events the
  same but `TownStackSeen`. A new view of a hero's army (increment 6's trades: the Freelancer's
  Guild, the Skeleton Transformer?) does the same.

- **A decision kind is known to four oracles** (E09 T40b, the plans' map Tavern): `check_legal`
  (its listing's branch and its probe, else it falls to the turn's listing), `check_decisions`
  (its part of the open set, opened and closed as told), `managed` (no army while it is open) and
  `check_conservation` (a price it pays); `settle` and `hiring` name it too. A new decision kind
  (increment 5's services, E08's markets) teaches all of them, as `check_map_hire` does.
- **A plan's service town** (E09 T60b, `play/services.rs`): `TownPlan::service` (a kind of
  `SERVICE_TOWNS`: a faction, a custom set, a Shipyard, a visitor, its artifacts; since E09 T71b
  the hero towns after `TRADE_KINDS`, each with a stack to upgrade) is drawn apart from `plan()`
  (`service_plan()` for the properties; each cover test draws its own kinds, so a kind appended
  moves only the properties' draws, never the trades' cover test's), so a
  `TownPlan` literal names it (`None`). Its custom set replaces `TOWN_BUILDINGS`; a Shipyard's
  kind makes water at the town's boat offsets in `towns_laid_out` (marking the coast), which the
  hygiene's `vary` keeps for every town (`harbour`, as a Shipyard's offsets). A visited town's
  tiles meet the objects the plans lay out around the heroes: about one service town of eleven is
  laid out in `plan()`'s maps, so the cover test clears those layers (two of five then).
- **The hygiene property's arguments are near a debug test thread's stack** (E09 T60b, the
  coverage gate): proptest builds a strategy's value tree inline, and the hygiene property's
  (`hygienic()` over the plan layers, `unseen()`, five more) needed 1.75 to 1.875 MiB of the
  2 MiB in a debug build on `master`; one more inline layer (`service_plan()`) overflowed it in
  the instrumented build. A new layer over the plans boxes the one below (`spell_plan().boxed()`:
  1.5 to 1.625 MiB since); measure with `RUST_MIN_STACK` on the debug test.
- **A draw added to `plan()` shifts every deterministic cover test's cases** (E09 T40b): the
  cover tests draw their cases from one runner in sequence, so a value appended to `plan()`
  changes every case after the first. Map Taverns drawn there failed three cover tests, then
  three others at another frequency (thin counts gone, two oracle gaps met). Draw a new object
  apart, as `tavern_plan()` (`plan()`'s, then the taverns) for the properties and the object's
  own cover test: every other cover test keeps its cases.

- **A command listed for most heroes dilutes the plans' coverage** (E09 T82a): every step's
  `n`-th pick shifts, and `the_plans_visit_every_kind_and_answer_every_decision` missed a gift's
  decline once the digs were listed. `resolve` picks among the options but the digs and plays one
  in a `Legal` step of sixteen; the listing's own oracle (`diggers`, `check_digs`) still probes
  every listed dig. Do the same for the next such command.

- **The plans play computer seats in `faithful`** (E09 T89b1): a rule with a computer's form
  (TWN-CGT-002's gate; T89b2's lot and price) reaches the oracles through a plan's seat whose
  `PlayerSetup::human` is false with AI-QUIRK-1's flag on (`the_plans_travel_and_find_the_grail`
  failed on `check_town_gate`'s "free"). Each oracle of such a command reads the form itself
  (`GameState::human`, the visitor's owner, `ORIGINAL_COMPUTER_SLIPS`), `cross-lane`.
- **The plans' players are each a team of their own** (E09 T84): a team-wide rule (an Obelisk's
  marks, an ally's town for Town Portal or the Castle Gate) is met only for the visitor's own
  player; a mutation marking only the visitor's player passes the plans. Its team part is
  `h3-adventure`'s unit tests'; adding alliances to the plans changes every oracle's assumptions.
- **The Grail's paths in the oracles** (E09 T84): the Grail's building reads no day's mark
  (`check_towns`), and one Grail of each hero on a side that did not win leaves the game
  (`check_heroes_after_battle`, which receives the result). A new path of the Grail goes there.
- **The hygiene's `vary` keeps what is public** (E09 T84): a Necropolis keeps its owner and
  buildings and none is added (its Cover's fog is told, TWN-COV-001), the Obelisks stay (the
  numbered count is public) and the Grail's object stays (without it the place is drawn).
  Something new whose presence any player learns belongs in that list.

## The views (`h3-game` `src/town/view.rs`)

- **Every change of a viewer's town view is told** (E09 T18b2a, SRV-Q26): a new write of a town's
  record, garrison or owner, or of what a viewer's level counts (its Taverns), takes
  `Told::before` of the touched towns (and of every town by the players whose Taverns it may
  count) before the write and `Told::tell` after it; the plans' told-views property folds the
  views strictly and fails on an untold change (since E12 T30 Visions' reach too: `h3_game::apply`
  tells a view whose top level a command's change of the reach flipped, `visions::Moved`).
  `Told` reads nothing for a sink that keeps nothing: test a hook with a `Vec` sink. Since E09
  T28b2 a town's garrison view is its upper bar: a write of a garrison hero's army (an army
  command naming it, its battle's end, its Necromancy) is a write of its town's view
  (`state/manage.rs`' `town_told`, `state/battle.rs`' `bar_told`), and the plans' fold takes a
  told view's garrison by slot whole (`views_move_as_the_events_say`, found by a stress of 300).
  A town a viewer comes to see by exploring is told by `h3_game::reveal` through
  `town::view::views_of` (SRV-Q26 (a), the adventure lane, 2026-11-11): keep it in step with
  `town_views` when the views change.
  E09 T58b: a market's creature sale by a garrison hero (T58a1's, `state/market.rs`) missed it
  until the plans' drawn answers moved (fixed: `town::Told` around the sale); the Skeleton
  Transformer's change of a garrison hero's army (T59b) takes the same.

- **The view's size is every event's** (E09 T91e): `GameEvent` is `Copy` and `TownChanged` holds a
  whole `Option<TownBuildingsView>` inline, so a field added to the view grows every event (T91e's
  32-count `Counts`: the largest variant past 141 bytes; clippy's `result_large_err` then fires
  on a test returning `Err(GameEvent)`: return a reference). Measured flat at T91e; measure
  `random-play-*` and `legal-*` against `master` before growing it again.

## The fair player's world (E31's `world`: `h3-towns` `src/world.rs`, `h3-game` `src/town/pool.rs`, `h3-adventure` `town/merchants.rs`)

- **What a viewer is shown of a town has a second reader** (the ai lane, E31 T6e2, T6e3, T6e4a,
  built in the lane's files): `Towns::world(part, shown)` (`TownShown`, its module documentation
  the list) guesses every town a player sees from what the views show (a town shown: its
  buildings as the view shows them; every other: its faction's standard set with the chains of
  the facts shown, from `setup.rs`' `first` and `tavern`); `Merchants::world((open, viewer), …)`
  keeps the stock only while the window is open, the viewer's own sea points and its own list of
  towns (TWN-LST-001; another's by id); `HeroPool::world(viewer,
  known)` keeps the viewer's tavern and frees every other record. A change of the views
  (TWN-VEW-001 to -004), a new field of `Town`, `TownStatic`, the merchants' block or the pool, or
  of what a tavern view shows, changes the matching `world` in the same change; a new role read by
  `fort_level`, `hall_level` or `daily_income` changes the guess's chains.
- **The world's Grail reads the puzzle** (E31 T6e4b2): `Merchants::world`
  takes the world's Grail presence from `h3-game`'s `state/world/grail.rs`, a guess from the
  viewer's puzzle (`town/puzzle.rs`) and what it is shown; a change of what `puzzle` shows moves
  the world's Grail with it.

## The part's compile (`h3-towns` `src/ruleset/compile.rs`)

- **The battle client compiles the part too** (E17 M6 T3c3, 2026-11-04): its binary calls
  `h3_pack_towns::compile` and reads `TownRuleset::town`, `TownRecord::building` and `buildings`,
  `Building::key` and `slot` and `BuildingId::from_index` (a siege's buildings and a Grail building
  by key in the stats dialog, the original's map by slot; design E17 §12.11). CI's clients job
  watches `h3-towns` and `h3-pack-towns` (#704): a change of their public API runs
  `clients/scripts/check.sh`, locally `scripts/verify-once.sh clients --base origin/master`; a
  dependency change updates `clients/Cargo.lock`.

- **An override's appends compile the record again** (E09 T91f, CT-75): `append` checks the
  appended references (lines' creatures, buildings' costs and war machines) in the appending
  pack's closure, then compiles the record's lines and buildings again over the union of the
  writing packs' closures (`Entry::closure`). A new building or line field that `Scope` resolves
  (a key of the core) needs its check in `append`'s pre-pass too, or the union lets an appending
  pack name a key outside its dependencies; a new `TownDef` field that a record's compile reads
  needs its definition kept in `Entry` beside `line_defs` and `building_defs`.

- **The town part has no switch registry yet** (E18 T6's item (c), ADR-0031 point 4): only the
  core's (empty `CORE_SWITCHES`) exists, and a part checks its context's `[[switch]]` rows only
  when it maps them (`ResolvedSwitches::for_registry` at its compile), which the town part does
  not do: a pack's `town.*` row is resolved by the core and read by nothing. The first town switch
  brings the part's registry and that mapping at `TownRuleset::compile` (an unknown row then
  refused). `compile_setup` already passes a game's options and toggles.

## The import (`h3-map` `src/import/town.rs`)

- **A town's entrance is blocked and visitable** in the shipped maps' templates: a test "does a town block this tile" also hits the entrance, where a moved hero (TWN-SET-010) and a town's visitor stand. Use `town::in_town` (a blocked tile that is not an entrance), not `blocks` (E09 T7a1, found by the census).
- **Every struct literal of `GameSetup`, `PlayerSetup` and `GameHeroSetup`** lives in other lanes' crates too (`h3-cli`'s `src/ai/census.rs`, the ai lane's; `h3-map`'s examples): a new field is a `cross-lane` change there.

## Experiments and the original's records (`experiments/`, the capture harness)

- **The original's sets hold bits the engine never has** (E09 T14c, survey `E09-construction.md`
  §13; towns survey §16.3): the hall companions (Rampart, Necropolis, Conflux: 23, 27 to 29 with
  the halls) and the town screen's display pieces (Castle 23, Stronghold 27, Fortress 23, Conflux
  22), the pieces in the standing set from the first time a town screen opens and in the
  every-built set after the town's next build. Drop them before comparing a record with the
  engine's sets or predicting a set; a prediction from the reading names them.
- **A spec's hordes are by dwelling level, and a batch that plays weeks needs every player a town**
  (E09 T23): `h3-experiment`'s "horde n" is the horde of the level-n dwelling (the Castle's Griffin
  Bastion 18 is "horde 3"; "horde 1" builds nothing there): read a town's every-built set on day 1.
  A player without a town is out of the game after seven days of play, and the game ends when no
  enemy is left. The week's and the month's kinds cannot be written before they start (the draw
  writes them): force the draws (`clients/capture/README.md`, "Forced rolls").

## The game's setup (`h3-game` `src/town*`, `setup.rs`)

- **A setup that allows hero types builds tavern heroes** (E09 T37a): the start's fill offers up to
  two types per player and makes their records after the setup's heroes, so a test reading
  `heroes().len()` or a type's `Free` status after `GameState::new` meets them (`Offered`); count
  `adventure().heroes()` instead. `crate::tests::setup()` allows none (no fill); `towns_setup`
  allows every type.

- **A customised type still free has its record from the build** (E09 T37b,
  `GameSetup::custom_types`): its id after the build's heroes, before any tavern record, so a test
  counting `heroes()` meets it. The fixture maps built from `h3-map`'s `tests::sample`
  (`fixtures.rs`) carry its map-wide entry for type 3 (a skill, a backpack artifact): a fixture map
  that does not place type 3 (`e08-army-12`, `e08-xl-144`) gets that record, its default
  experience moving the setup stream's later draws, and a new fixture map does too.

- **A setup's towns match its map's** (E09 T8a1, `GameSetupError::TownCount`): a `GameSetup` whose static map has objects of the type `town` needs one `TownSetup` per such object, in object order; a test or tool that builds a game from a static layer alone gives each a neutral town record (`h3-map`'s census example and `h3-cli`'s `src/ai/census.rs` do).
- **An `AdventureSetup` with towns gives one garrison and one faction per town** (`SetupError::Garrisons`, since E09 T11 `TownFactions`, checked first): a test that builds the adventure alone with towns sets both (`state/tests/towns.rs`' `town_setup`, `reach/tests.rs`); the game gives step 2's factions.
- **The game's town tests give the part's dwellings and forts no map slot** (`town/tests.rs`'
  `town_pack`; E09 T26a1): a `BuildingsSetup::Custom` cannot build them; build them after
  `GameState::new` with `towns_mut().build(town, building, part, core, false)` (the first
  creatures come with it). An adventure object type a test needs (a dwelling, the months) goes
  through `rules_with_adventure`'s edit.
- **The game's town test rules give only some creatures a battle row** (E09 T91d2b,
  `town/tests.rs`' `rules_edited`): the imp, the gog, the cart and `t:elf`, and the ent when the
  core has one (the 3-step line's step 2); a creature added to the test core needs its own
  `BattleCreatureDef` there, cloned from a neighbour's as the ent's is.

## The taverns (`h3-game` `src/town/tavern.rs`, `pool.rs`)

- **A write of a tavern hero's record or away army** (a fill; from T38 a return, a hire's
  replacement) sets `Away::stale` and clears `Away::full` unless its spell points end at their
  maximum: the turn start derives only stale points and the day's regain skips full records (E09
  T37a: both cost the week-start benches tens of per cent). A placement on the map (T38a) hands
  the away record to the adventure: drop it, or the regain skips a hero on the map.
- **The week's fill is the week-start benches' largest part** (E09 T37a, re-baselined:
  `day-start-builds-36` +99 % on `master`, the XL day starts +13 to +17 %): the draws' counting
  pass, about 4 Ir a type per draw (an `Entry` without the records changed no count: callgrind
  counts instructions, not cache misses), the first week's new records (`setup::hero_details`)
  and the new tavern heroes' first points. A design change there: compare per function with
  `master` (`homm3-bench-regression`).
- **Every status write of the pool is checked after every command** (E09 T40a: `h3-map`'s
  `check_pool` in the plans' `check_invariants`, the census's `pool_holds` after every `EndTurn`
  of the 160 maps): a type offered exactly when one slot holds it, taken by a colour exactly when
  one hero of it stands on the map or in a garrison of that colour and is its record, every other
  status neither. A new path that puts a hero on the map or takes one off (E10's defeated
  players, a prison's hero; the map Tavern's hire does, T40b's plans) writes the type's status in
  the same command, or both fail; the census's fills assume `EndTurn` alone (no hire, no return: every slot drawn by
  the fill).
