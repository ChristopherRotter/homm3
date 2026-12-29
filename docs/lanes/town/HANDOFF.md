# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns) is **done** (2026-12-15, T92): increments 1 to 9 closed (`E09-archive.md`,
  design notes Parts A to K, every task in `E09-log.md`). T92 audited increment 9's exit
  criteria, built the inbox's leftovers (T92a day 1's start events whole, `GameStartEvents`; T92b
  the guild's best hero by its id where it has its own look; T92c the original computer's Town
  Portal, TWN-TPT-004; T92d Gelu's and Dracon's upgrade specialty, `creature_upgrade`), added
  `h3_pack_towns::compile_setup` and handed E09's open stubs on (decision 335): `TWN-STUB-8` E11;
  `-13`, `-25`, `-32` E12; `-18` E31; `-26` E24; `-28`, `-29` E34. The **inbox** was
  worked off on 2026-12-28 (below). **Next: E34's batch T**, HotA in towns (`docs/epics/E34-hota.md`),
  released 2026-12-29 (E34 decision 13; the inbox's entry). Open for the lane: `TWN-Q53` (a seen hero's id tells its tavern
  history; recommended leave it; blocks nothing).
- **Open pull requests:** none of the lane's own (T92's #1704 and #1705 merged 2026-12-15); the inbox
  sweep's combined one, branch `adventure/inbox-sweep-2026-12-28` (`cross-lane`), holds
  `town/inbox-2026-12-28`.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions** (from the code, 2026-12-28): the lane's own, both in `h3-towns`: the town state hash
  (`TOWN_STATE_HASH_VERSION`, **v6**) and the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v15**;
  the goldens' town hash 0xfb958b4a7a88cfd7). Bumped `cross-lane`: the adventure state hash **v37** (the
  sweep's), the protocol **v169** (the sweep's), the game state hash **v51**, the map import **v44**, the
  adventure part **v38**, the adventure replay format **v46**, the env's action encoding **v31**, the ai
  lane's `POLICY_VERSION` **44**; shared: the core ruleset hash **v56**.
- **Ids** (next): questions `TWN-Q54`; decisions 338; quirks `TWN-QUIRK-43` (`-34` unused); stubs
  `TWN-STUB-33`; experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk
  candidates `T-54`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

### 2026-12-28 — the inbox sweep (one of six parallel sessions; branch `town/inbox-2026-12-28`)

- Built: each player's town list in the original's order (TWN-LST-001: the state, the owner's view, the
  wire, the client's `viewer_towns`; `MCL-STUB-216` lifted); a town's garrison without a hero always
  loose (TWN-SIE-001, GAM-BAT-001). The base horde beside its
  dwelling: `TWN-QUIRK-5` confirmed by a reading, nothing built. `E09-trades.md` corrected. The review entries
  looked at as merged, no fault; the inbox archived, the client lane's standing note in `TRAPS.md`.
- No original files at hand: the three replays in `fixtures/replays/adventure/original/` still carry the
  old adventure state hash (v36) and need a re-record with the maps staged.

### 2026-12-15 (evening) — T92: the audit, the leftovers, E09 closed

- The user took T92 whole (decision 333): sub-agents for the audit and the four builds, the
  session for the closure; ADR-0028's amendment accepted (332); the Portal copied (334); the stubs
  handed on (335); TWN-STUB-23 built (336). `master` f138751 merged in (inbox conflicts, both kept).
- Workers' calls (337): the start events in a message of their own (told, not folded); the guild's
  id only with a look of its own (the leak, `TWN-Q53`); the computer's Portal keeps the book's and
  the boat's tests; the specialty whatever the town's faction. `legal-travel-36` re-baselined.
- Slip at the start: `git log`/`git status` ran in the user's repo folder again (no new lock).

### 2026-12-15 (late afternoon) — T91f: the appends, the proof, the docs

Baseline: `master` 0dcbeaa (#1687's merge; the setup's `verify-once` found it verified). 57 files
staged from the PC. The user: T91f whole (a cut at the docs offered), `cross-lane` consent for
battle (`synthetic-ext`'s core and battle files). Built by the session itself; `town/e09-t91f`,
the survey's marks on `shared/e09-t91f-e18-rows`. Checks: the log's T91f entry.
