# HANDOFF

Read first, then your lane's HANDOFF: the lane index and the few traps that cross lanes (a lane's state and traps: its own HANDOFF and `TRAPS.md`). Rules: `docs/08-work-process.md` ("Lanes", "Keeping the start-of-session reading small"); under 6 000 bytes (`check-docs`; aim for 3 000); changed by `shared/` PRs.

## Lanes

| Lane | Owns (`lanes.toml`) | State, traps, tasks |
|---|---|---|
| battle | `h3-battle`, `h3-content-battle`, `h3-pack-battle`, `h3-cli`, `h3-files`, formats/tools crates, packs, fixtures, experiments | [HANDOFF](lanes/battle/HANDOFF.md), [QUEUE](lanes/battle/QUEUE.md) |
| adventure | `h3-adventure`, `h3-game`, `h3-map`, `h3-pack-adventure`, `h3-heroes`; `src/adventure/` in `h3-cli` and `h3-files`, its `replay.rs` in `h3-sim`, its replays, `h3m.md`; E08, E10 and E12 done (2026-12-22), next work the user's | [HANDOFF](lanes/adventure/HANDOFF.md), [QUEUE](lanes/adventure/QUEUE.md) |
| town | `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`; the town modules of `h3-adventure`, `h3-game` and `h3-map` (`src/town*`, `import/town*`, `writer/town*`); E09 done (2026-12-15), next work the user's | [HANDOFF](lanes/town/HANDOFF.md), [QUEUE](lanes/town/QUEUE.md) |
| rmg | `h3-rmg`, `h3-pack-rmg`, the packs' `rmg.toml`, `rmg-presets.toml`; E14 (the original's random map generator, done), E30 (the custom generator, ADR-0032: increment 3 next) | [HANDOFF](lanes/rmg/HANDOFF.md), [QUEUE](lanes/rmg/QUEUE.md) |
| hota | E34 (HotA's content): its epic, survey and the reading of `HotA.dll`; `packs/hota/` and `h3-harvest`'s `hota` module and examples (M2); HotA's rules by the domain lanes | [HANDOFF](lanes/hota/HANDOFF.md), [QUEUE](lanes/hota/QUEUE.md) |
| wog | E35 (WoG's content): its epic and survey; `packs/wog/`, `h3-harvest`'s `wog` module, `h3-wog`, the WoG ledger and catalog (from T2a1) | [HANDOFF](lanes/wog/HANDOFF.md), [QUEUE](lanes/wog/QUEUE.md) |
| ai | `h3-sim`, `h3-ffi`, `python/` | [HANDOFF](lanes/ai/HANDOFF.md), [QUEUE](lanes/ai/QUEUE.md) |
| server | `h3-protocol`, `h3-server`, `packaging/`; E22 (packaging) built, M2 closed; the user's part open (two Windows starts, the name, the release) | [HANDOFF](lanes/server/HANDOFF.md), [QUEUE](lanes/server/QUEUE.md) |
| client | `clients/` (own Cargo workspace): the battle client (E17), the game shell (E27), done; next E28 M1, E32 M1 | [HANDOFF](lanes/client/HANDOFF.md), [QUEUE](lanes/client/QUEUE.md) |
| map-client | adventure map client: `clients/crates/h3-map…`, `clients/map/`; sub-lanes `map-client-sub1` (E24 M6) and `-sub2` (M7) beside it | [HANDOFF](lanes/map-client/HANDOFF.md), [QUEUE](lanes/map-client/QUEUE.md); sub-lanes in `lanes/map-client/sub1/`, `sub2/` |
| web | `web/` (from E21 M1 T1): the web portal, E21 | [HANDOFF](lanes/web/HANDOFF.md), [QUEUE](lanes/web/QUEUE.md) |

**E18** (the extension shape, shared) is **done** (2026-12-01): ADR-0031 accepted (Q61), ADR-0006 and ADR-0007 amended; `h3-content` has the setup's ranking (`RulesetSetup`), game options (`options.toml`) and switches (`[[switch]]`, per-context registries); the follow-ups (the counts' fixes, the parts' registries, the profile-only compiles, the protocol) are in the lanes' inboxes.

Shared (own PR, merged first): `h3-kernel`, `h3-contracts`, the core `h3-content`, `h3-pack` (R01), workspace and gate files (`Cargo.toml`, `arch.toml`, `lanes.toml`, `xtask`, CI), ADRs, process docs, `BACKLOG.md`, this file. Common: `OPEN-QUESTIONS.md`, `docs/stubs.toml` (a block per lane), both `Cargo.lock`s, `docs/exe/map.toml`, `structs.toml` (a line per entry), the sound ledger `docs/exe/sounds.toml` (a client task sets its rows: `08-work-process.md` "Sounds"), the client foundation and harness, each lane's `QUEUE.md` inbox.

- **GitHub and CI:** `ChristopherRotter/homm3`, public since 2026-10-26 (Actions run free): CI's full verify is the record, agents run only the scoped verify (with `--with-original-data` when staged; user, `05-testing.md` "CI"). `ci.yml` runs `check-lane` and the full verify for pull requests and `master` (once per code, not for docs only), weekly `cargo deny check advisories`. Changes reach `master` by pull request only, **opened when its branch is ready to merge**; each push to an open one runs CI: merge `master` into it after `master`'s latest run finished; one that changes `.github/workflows/` or `packaging/` waits for the user's approval (SRV-Q44). **Public** (Q59, `adr/answered-questions.md`): its "after the switch" docs are done; the repository settings it lists are the user's, and this line points there until they are done.

## Traps for every lane

- **Engine types on the wire** (ADR-0018 point 5): a new `Command`, `EventKind`, `CommandError`, `CastTarget`, `DamageRoll` or `ObstacleKind` variant, or a field of `Observation`'s structs, breaks `h3-protocol`'s build until mapped (same PR, `cross-lane`, or server lane first). From E16 M5 T2 on the same holds for the whole game's: `h3-game`'s, `h3-adventure`'s and `h3-towns`' commands, answers, events and errors, and the fields of `GameObservation`'s structs (SRV-Q25).
- **Hero-level properties** (a hero's available spells, a spell's mastery) are derived once in `h3-heroes` (ADR-0013 point 2, BAT-Q19): the adventure map calls them, never a copy.

**Where the other traps live** (open the one your task meets, not all):

| Topic | Read |
|---|---|
| Cloud sandbox, sync, staging original data, disk, background verify, pull requests by REST, killing jobs | `docs/08-work-process.md`, "Cloud sandbox" (steps 1–6) |
| Coverage, clippy, fmt, serde, layers | `docs/05-testing.md`, "Traps in the gates" |
| Wiki, VCMI, experiments, code reading of `Heroes3.exe` | `docs/04-rules-and-sources.md` §7, `docs/exe/README.md` |
| A lane's own area | `docs/lanes/<lane>/TRAPS.md` |

A trap goes where it is used, once: the topic doc above, or the lane's `TRAPS.md`. Never copy it into a HANDOFF or a session entry; this file holds only what breaks a lane other than the one that made the change.
