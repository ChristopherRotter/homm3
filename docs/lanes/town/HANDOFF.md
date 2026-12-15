# Town lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`; for the adventure lane's crates, also the adventure lane's `TRAPS.md` (the group of the area you touch).

## Current state

- **E09** (towns) is **done** (2026-12-15, T92): increments 1 to 9 closed (`E09-archive.md`,
  design notes Parts A to K, every task in `E09-log.md`). T92 audited increment 9's exit
  criteria, built the inbox's leftovers (T92a day 1's start events whole, `GameStartEvents`; T92b
  the guild's best hero by its id where it has its own look; T92c the original computer's Town
  Portal, TWN-TPT-004; T92d Gelu's and Dracon's upgrade specialty, `creature_upgrade`), added
  `h3_pack_towns::compile_setup` and handed E09's open stubs on (decision 335): `TWN-STUB-8` E11;
  `-13`, `-25`, `-32` E12; `-18` E31; `-26` E24; `-28`, `-29` E34. **Next:** none queued; the user
  names the lane's next work. Open for the lane: `TWN-Q53` (a seen hero's id tells its tavern
  history; recommended leave it; blocks nothing).
- **Open pull requests:** T92's `shared/` **#1704** (`shared/e09-t92-close`, docs only:
  ADR-0028 and ADR-0017 amended, `06-security.md`'s two lines, the README's row, `BACKLOG.md`, the
  global HANDOFF; merges first) and T92's own (`town/e09-t92`, the next number, label `cross-lane`: shared, adventure,
  server, map-client, ai, battle; T92d's core `creature_upgrade` its own commit there, not green
  alone). Watch both to their merge.
- **Ownership** (`lanes.toml`, decision 3): `h3-towns`, `h3-pack-towns`, each pack's `towns.toml`,
  the town modules `src/town*` of `h3-adventure` and `h3-game`, `src/import/town*` and
  `src/writer/town*` of `h3-map`, `town.toml`, `quirks-town.md`, E09's epic, surveys and
  experiments. The rest of those crates is the adventure lane's: a change there is `cross-lane`,
  merged in order with its pull requests.
- **Versions:** the lane's own: the town state hash (`TOWN_STATE_HASH_VERSION`, **v6**: T88) and
  the town ruleset part (`TOWN_RULESET_HASH_VERSION`, **v15**: E12 T29b, Visions the adventure
  part's; the goldens' town hash 0xfb958b4a7a88cfd7), both in `h3-towns`; the adventure
  lane's (game state hash **v49**, map import **v40**, adventure part **v35**, adventure state
  hash **v36**), the env's action encoding (**v31**), the protocol's (**v143**, T92a) and the
  replay format (**v40**) are bumped `cross-lane`; the ai lane's `POLICY_VERSION` **30** (T92c).
  Shared: core ruleset hash **v56** and pack format **v56** (T92d), the quirk registry's 92
  positions (`faithful`'s core hash 0xd5626d0974be8038).
- **Ids** (next): questions `TWN-Q54`; decisions 338; quirks `TWN-QUIRK-43` (`-34` unused); stubs
  `TWN-STUB-33`; experiment batch `TWN-10` (TWN-9 numbered, not run); disputes `TD-50`; quirk
  candidates `T-54`. ADR-0028 is the lane's; no drafts open; every TWN-GLD rule `verified` but
  TWN-GLD-007.
- **Working agreement:** a domain lane: a user checkpoint per increment and the cut confirmed at
  each round; the user confirms seams and ADRs; tokens first.

## Standing traps

In `TRAPS.md`.

## Recent sessions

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

### 2026-12-15 (afternoon) — T91e: the view and the wire

Baseline: CI on `master` d89d94b (#1679's merge; the setup's run died with a VM restart). 58
files staged from the PC. The user: T91e whole (a cut at the wire offered), `cross-lane`
consents server, map-client, ai, then adventure (the re-export and two doc comments). Built by
the session itself; `town/e09-t91e`. Checks: the log's T91e entry.
