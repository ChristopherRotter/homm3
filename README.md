# HoMMage — an unofficial rules engine for Heroes III

HoMMage is an unofficial rules engine for **Heroes of Might and Magic III** (Restoration of Erathia,
Armageddon's Blade, Shadow of Death): headless, deterministic, high-performance, written in Rust. It
is built as the simulation backend for **reinforcement-learning self-play**: millions of battles and
adventure-map games, reproducible bit for bit, with a state-of-the-art AI trained on top. Playable
clients, a game server and a training pipeline are being built around the engine, outside the core.

Licensed **GPL-2.0-or-later** ([LICENSE](LICENSE), [ADR-0009](docs/adr/0009-license-and-reference-material.md)).
The programs, once released, are passed on under GPL version 3, which a library in them needs.
The name is HoMM and *homage*; the repository, the crates (`h3-…`) and the `h3` tool keep their
shorter ones for now.

> **Not affiliated with or endorsed by** Ubisoft or any other owner of the *Heroes of Might and
> Magic* trademarks and copyrights. The repository contains no game assets, graphics, sound, maps or
> flavour text. **To play you need your own legitimate copy of the game**, Heroes of Might and Magic
> III Complete, which the client only reads. The harvester and the code-reading tools work on it
> too; it stays outside the repository (`original-data/` is git-ignored and guarded by a gate). The
> committed `packs/` hold gameplay data (numbers and names) harvested from the game's tables and
> labelled public sources; the tests use invented, synthetic content.

## Why this engine is different

- **Faithful to the original.** Every game rule has a rule ID, a labelled source (original data, a
  reading of the executable, the wiki, VCMI, an observation of the original game) and a test.
  Known bugs of the original are tracked in a quirks ledger and selectable as profiles
  (`faithful`, `strict-fixed`); exploits and state-corrupting bugs are always fixed.
- **Deterministic.** Same ruleset, initial state, seed and command sequence give bit-identical
  state and events on every platform. No `HashMap`, no clocks, no threads, no ad-hoc floating point
  in the logic crates; golden replays are checked in debug, release and native builds.
- **Fast and cheap to fork.** The logic core is allocation-light and built for training loops: the
  first walking skeleton measured about 245 000 random battle steps per second per core; current
  instruction-count baselines are gated in [`benches/`](benches/README.md).
- **Server-authoritative and validated.** Every command is checked against the state and the
  trusted actor; observations are per-viewer projections that hide what a player must not see.
- **Data-driven.** Creatures, heroes, spells, artifacts and rules parameters come from content
  packs (`base`, `ab`, `sod`), which toggle like the original's expansions.
- **Mechanically enforced architecture.** Bounded contexts (battle, adventure map, game
  orchestration, …), pure logic crates and adapters are checked by `cargo xtask check-arch`;
  100 % line and region coverage on the logic crates; property tests and determinism replays.

## Status

The project is developed incrementally, in parallel work lanes ([docs/BACKLOG.md](docs/BACKLOG.md)
has every epic in order, each lane's state is in `docs/lanes/<lane>/HANDOFF.md`). As of 2026-12-29.

Progress is the share of an epic's refined increments (**I**) or milestones (**M**) that are closed;
epics whose later increments are still sketches grow as those get refined, so their bar can step back.

| Epic | What | Lane | Progress | State |
|---|---|---|---|---|
| [E01](docs/epics/E01-walking-skeleton.md) | Walking skeleton: minimal battle end to end | battle | `██████████` done | 2026-09-30 |
| [E02](docs/epics/E02-content-pipeline.md) | Content pipeline: packs `base`/`ab`/`sod` harvested from the game's tables | battle | `██████████` done | 2026-10-01 |
| [E03](docs/epics/E03-battle-core.md) | Battle core (RoE rules) | battle | `██████████` done | 2026-10-01 |
| [E04a](docs/epics/E04a-heroes-in-battle.md) | Heroes in battle: classes, skills, artifacts, specialties, war machines, retreat and surrender | battle | `██████████` done | 2026-10-05 |
| [E04b](docs/epics/E04b-battle-magic.md) | Battle magic: spells, casting, timed effects, summons, resistance, spellcasting creatures | battle | `██████████` done | 2026-10-12 |
| [R01](docs/epics/R01-content-split.md) | Content split: the core content and the battle's parts in their own crates | shared | `██████████` done | 2026-10-13 |
| [E04c](docs/epics/E04c-sieges-and-battlefields.md) | Sieges and special battlefields: walls, towers, Catapult, magic terrains, ship battles | battle | `██████████` done | 2026-10-16 |
| [E05](docs/epics/E05-battle-env.md) | Battle environment for RL: batch API, C ABI, Python binding (`h3env`) | ai | `██████████` done | 2026-10-20 |
| [E23](docs/epics/E23-original-battle-ai.md) | The original's battle AI, read from the executable | battle | `██████████` done | 2026-10-24 |
| [E06](docs/epics/E06-battle-ai.md) | Battle AI v1: PPO self-play, league, evaluation gate, ladders | ai | `██████████` done | 2026-10-27 |
| [E17](docs/epics/E17-clients.md) | Battle client (SDL 3, assets from your copy, frame-exact against the original) | client | `██████████` done (M0–M7) | 2026-11-12 |
| [E08](docs/epics/E08-adventure-map.md) | Adventure map core on real `.h3m` maps: movement, fog, objects, monsters, heroes, garrisons, creature banks, trades and services, the Prison and the adventure spells | adventure | `██████████` done (I1–I15) | 2026-11-27 |
| [E26](docs/epics/E26-fair-system-actor.md) | Fair system actor: the original's AI on what its side may know | battle | `██████████` done (1 I; the guess left as a sketch) | 2026-11-30 |
| [E14](docs/epics/E14-original-map-generator.md) | The original's random map generator: the same map per seed | rmg | `██████████` done (I1–I7) | 2026-12-03 (the same `.h3m` as the original on the oracle's 32 cases, a game on a generated map, `h3 rmg generate`; the shell's Begin and the server's offer in those lanes' inboxes; E30 next) |
| [E16](docs/epics/E16-server.md) | Server: protocol, lobbies, accounts, ranked ladders, whole games, spectators | server | `██████████` done (M0–M7) | 2026-12-04 |
| [E24](docs/epics/E24-map-client.md) | Adventure map client | map-client | `█████████░` 8/8 M | M1–M8 closed (stills, map moving, adventure screen, the engine's games shown with their battles, hot seat on the adventure map, the hero's screens, the town screen, live play against the server) and the last task's L1 to L12 built (2026-12-30: computers playing between the humans' turns, what follows a battle, quests in play, scenario information, sounds); left: L13, M8's eight stubs |
| [E09](docs/epics/E09-towns.md) | Towns and economy | town | `██████████` done (I1–I9) | 2026-12-15 |
| [E10](docs/epics/E10-game-orchestration.md) | Game orchestration: teams, the game's end, special victory and loss conditions, the score, the starting bonus and handicap | adventure | `██████████` done (I1–I3) | 2026-12-05 |
| [E27](docs/epics/E27-game-shell.md) | Game shell: menus, scenario setup, load/save, options, start clips, the screens around play | client | `██████████` done (M0–M5) | 2026-12-04 |
| [E25](docs/epics/E25-battle-ai-v2.md) | Battle AI v2: beat the faithful system actor | ai | `▓▓▓▓▓▓▓▓▓▓` 10 I done, open-ended | I10 closed (the ceiling: +0.085 possible against the fair actor, #2 holds +0.026); paused for E31 (done 2026-12-23); I11 (expert iteration) when it resumes |
| [E11](docs/epics/E11-historical-rules.md) | Historical rules of RoE and AB | battle | `░░░░░░░░░░` planned | waits for the original media of the older editions |
| [E31](docs/epics/E31-original-computer-player.md) | The original's computer player: the adventure AI read from the executable, faithful then fair | ai | `██████████` done (I1–I7) | 2026-12-23 (the adventure turns of `Heroes3.exe` ported as a policy, `h3_game::computer`: three traces equal to the original's on days 1 to 7; the fair variant, which knows only what its player may know, the default; fair against faithful 0.541 ± 0.038 on generated maps, where 0.5 is parity, 0.412 ± 0.049 on the six shipped 1v1 maps; both inside the turn budget on every shipped map) |
| [E30](docs/epics/E30-custom-map-generator.md) | Custom map generator: maps made to configurable objectives (layout, then obstacles and objects, then games as the verdict) | rmg | `██████████` done (I1–I7) | I1 closed (2026-12-21: eleven objectives a layout is scored by, the baseline of the original's layouts, the float lab whose best search halves the original's cost, ADR-0032); I2 closed (2026-12-22: the objective layout in the engine and in `h3 rmg`, its cost 5.8 % for the original's 15.2 % over 4 736 cases); I3 closed (2026-12-22: the zones' sizes repaired, a better search, the sea drawn first, 3.3 %), the layout phase with it; I4 closed (2026-12-23: every finished map's balance and look judged, a failed one made again); I6 closed (2026-12-23: the fairest of several maps kept: by our own balance measure 13 % unfair for the original's 23 % with two players, 6 % by `sod:fair`); I5 closed (2026-12-29: nobody walks round a guard between zones except where the map leaves no other way, obstacles near guards moved where that is fairer); I7 closed (2026-12-29: 12 000 games between computer players on S and M, both presets meet all six goals; on M `sod:fair` plays more evenly than the original's maps by the rule fixed beforehand, but custom M maps leave more games undecided (22 to 23 % for 12 %), and over the decided games alone the lead is within chance) |
| [E12](docs/epics/E12-map-objects.md) | The map objects' long tail: quests, information objects, the Sign, the Sanctuary, everything left on the map, the original computer's own map rules | adventure | `██████████` done (I1–I4) | 2026-12-22 |
| [E13](docs/epics/E13-adventure-ai.md) | Adventure AI (hierarchical): a learned policy chooses goals, the fair computer player carries them out | ai | `░░░░░░░░░░` 0/1 I | I1 in progress (the goals' environment; the later increments are sketches) |
| [E29](docs/epics/E29-hd-mod.md) | The HD mod's content: HD's layouts, interface extras and fix toggles, plain HD the reference | client, map-client | `███░░░░░░░` 1/4 M | M1 closed 2026-12-29 (80 features of HD 5.8 surveyed, plain HD in the capture harness); M2 (the layouts at HD's sizes) refined, after E24's last task; M3, M4 sketched |
| [E33](docs/epics/E33-simultaneous-turns.md) | Simultaneous turns without races, HD's timers and tournament rules, as choices of a network game | adventure, server, map-client, client | `░░░░░░░░░░` 0/6 M | in progress 2026-12-29 (M1: HD's simultaneous turns, timers and tournament rules surveyed; next what two players can both write, and the measured waiting) |
| [E28](docs/epics/E28-ranked-play.md) | Ranked play in the native client: login, ladders, matches, server browser | client | `░░░░░░░░░░` 0/4 M | refined 2026-12-21 (M1: the account and the ladders in the window, its T1 done with E22; M2–M4 sketched) |
| [E32](docs/epics/E32-graphics-options.md) | Graphics options: per effect the original's look or a modern one (shadows, colour depth, text) | client, map-client | `░░░░░░░░░░` 0/6 M | refined 2026-12-21 (M1: the modern shadow in battle; M2–M6 sketched) |
| [E21](docs/epics/E21-web-portal.md) | Web portal: a server's ladders, games and replays on the web, then ranked matches and the operator's page | web | `░░░░░░░░░░` 0/3 M | refined 2026-12-21 (M1: the open portal; M2, M3 sketched) |
| [E22](docs/epics/E22-packaging-hosting.md) | Packaging and hosting: server archives, backup and upgrade, image, releases, later the clients | server, client | `███░░░░░░░` 1/4 M | M2 closed (backup, restore, upgrade); M1 (the server's archives, its checkpoint passed) and M4 (the player's package) built and waiting for the user's Windows machine, M3 (the image, the release workflow) for the first release, which waits for the user's hand test of the client on a server (built: TCP/IP); all tried on GitHub's machines, nothing is published |
| [E18](docs/epics/E18-extensions.md) | HotA and WoG playable together: the extension shape (ranking, game options, switches, counts) | shared, then the owning lanes | `██████████` done | 2026-12-01 (ADR-0031; the counts' fixes in the lanes' inboxes) |
| [E35](docs/epics/E35-wog.md) | WoG's content: In the Wake of Gods as a `wog` pack set, its scripts ported natively | wog, then the domain lanes | `█████░░░░░` 1/2 I | I1 closed (the catalogue, the diff, the survey, the oracle ERA 2.304, the ADR draft; the cut, WOG-Q5); I2 (the `wog` pack and the options) refined, 3–14 cut (ERA's layer, the core, the options, the computer player, the clients, the generator, WoG with HotA); E18's shape folded in; I2 started with T2a, the lane's paths and the readers (WOG-Q6), the rest after the base game |
| [E34](docs/epics/E34-hota.md) | HotA's content: Horn of the Abyss 1.8.1 as its own edition | hota, then the domain lanes | `███░░░░░░░` 2/7 M | M1 and M2 closed (the reading, the survey, the harness under HotA; the `hota` pack, 2026-12-29); M3–M7 (maps, rules, clients, computer player, generator) released at once, a batch per lane; as of 2026-12-29 |

Not started yet (sketches in the backlog): campaigns (E20), save import (E19).

## Quick start

Requirements: Rust (the pinned toolchain in `rust-toolchain.toml` installs itself via `rustup`), a C
compiler, and for the full gate `cargo install cargo-deny cargo-llvm-cov --locked`,
`rustup component add llvm-tools-preview` and valgrind (Linux). No game files are needed for the
default build and tests.

```sh
cargo xtask verify                 # all gates (docs/05-testing.md); --quick for the inner loop
cargo xtask verify --scope battle --summary   # one lane's loop, one line per gate
cargo run -p h3-cli -- run --scenario packs/synthetic/scenarios/skirmish.toml --seed 7 --record /tmp/r.toml
cargo run -p h3-cli -- verify /tmp/r.toml fixtures/replays/*.toml
cargo run --release -p h3-cli -- bench
```

The Python side (training, evaluation) is a [`uv`](https://docs.astral.sh/uv/) project in
[`python/`](python/README.md); the clients are a separate Cargo workspace in
[`clients/`](clients/README.md). Steps that need the original game (harvesting packs,
`cargo xtask verify --with-original-data`, the code-reading tool `scripts/exe.py`, the clients and
the capture harness) read your installation from a copy in `original-data/`
([docs/formats/installation.md](docs/formats/installation.md), [docs/exe/README.md](docs/exe/README.md)).

## Layout

| Path | What |
|---|---|
| `crates/h3-kernel` | ids/handles, fixed-capacity storage, PRNG streams, canonical hashing, `kernel::num` |
| `crates/h3-content`, `h3-content-battle` | content definitions and the pure `Ruleset` compiler: the core, and the battle's part |
| `crates/h3-contracts` | seam types between contexts (`BattleSetup`, `BattleOutcome`, …) |
| `crates/h3-battle`, `h3-battle-ai` | the battle context; the original's battle AI as a policy |
| `crates/h3-heroes` | the hero model beneath the contexts (levels, skills, artifacts, derived battle heroes) |
| `crates/h3-adventure`, `h3-game` | the adventure map context; game orchestration (players, turn groups, pending decisions, battles on the map) |
| `crates/h3-towns` | the town context: every town's record, the store of towns, the town part (E09; a skeleton so far) |
| `crates/h3-rmg` | the map generation context: the original's random map generator, the same map per seed (E14); the custom generator builds on it (E30) |
| `crates/h3-map`, `h3-pack`, `h3-pack-battle`, `h3-pack-adventure`, `h3-pack-towns`, `h3-pack-rmg` | the `.h3m` reader, writer and import; pack adapters |
| `crates/h3-sim`, `h3-ffi` | RL environments, action/observation encodings, replays; the C ABI (`include/h3.h`) |
| `crates/h3-protocol`, `h3-server` | the wire protocol (sans-I/O core) and the WebSocket game server |
| `crates/h3-formats`, `h3-harvest`, `h3-experiment` | readers for the original's files; the pack harvester; experiment compiler (staged battles to confirm rules in the original) |
| `crates/h3-files` | the files on disk: packs, scenarios, maps, the replay files and their verification |
| `crates/h3-cli` | the `h3` command-line tool (runs, replays, benchmarks, evaluation) |
| `xtask` | `cargo xtask verify` and the individual gates (`check-arch`, `check-rules`, `check-lane`, …) |
| `lanes.toml` | which paths each work lane owns ([docs/08-work-process.md](docs/08-work-process.md), "Lanes") |
| `python/` | `h3env`: the batch environment from Python and the training pipeline |
| `clients/` | playable clients, a separate workspace outside the core |
| `packaging/` | the server's archives, image and release, the player's package (E22; nothing published yet) |
| `packs/`, `fixtures/`, `benches/`, `experiments/` | content packs, golden replays and maps, benchmark baselines, experiment specs and results |
| `scripts/` | cloud-sandbox setup and verification helpers; `exe.py`, the code-reading tool for `Heroes3.exe` |
| `docs/` | vision, architecture, ADRs, rule catalog, backlog; [`docs/README.md`](docs/README.md) is the index |

## Documentation

Start with [docs/01-vision.md](docs/01-vision.md) (goals and non-goals),
[docs/02-architecture.md](docs/02-architecture.md) and [docs/03-domain.md](docs/03-domain.md)
(bounded contexts and the ubiquitous language). Decisions are recorded as
[ADRs](docs/adr/README.md); rules and their sources in [docs/rules/](docs/rules/) and
[docs/04-rules-and-sources.md](docs/04-rules-and-sources.md); the testing gates in
[docs/05-testing.md](docs/05-testing.md).

## How the project is developed

Most of the code is written by AI coding agents working in parallel *lanes* (battle, adventure,
AI, server, client, map-client) under a human maintainer who confirms seams, ADRs and rule
decisions. The agents' entry point is [AGENTS.md](AGENTS.md); the process is described in
[docs/08-work-process.md](docs/08-work-process.md). Human contributors are welcome too: see
**[CONTRIBUTING.md](CONTRIBUTING.md)**; security issues are reported privately
([SECURITY.md](SECURITY.md)).

## Acknowledgements

[VCMI](https://github.com/vcmi/vcmi) (GPL-2.0-or-later) is read as a reference and may be ported
with an origin comment; the HoMM3 wiki and other community documentation are used as labelled sources. Determinism follows the discipline described in Factorio's
[FFF-52](https://factorio.com/blog/post/fff-52).
