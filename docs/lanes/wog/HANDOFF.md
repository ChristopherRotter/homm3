# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content), **increment 2 (the pack) in progress**; the oracle is ERA 2.304 + WoG 3.9.20 (decision 8). Done: T2a the readers, T2b the pack's frame, **T2c its content** (2026-12-29): `packs/wog/` on `sod`, harvested by `h3-harvest --wog`, the edition pinned by hashes; 25 creatures without the abilities of WoG's code (`WOG-STUB-1`) and 18 artifacts without their effects (`WOG-STUB-2`), both in the regular random draws (decisions 24 and 27, a difference from ERA); the map's 21 dwellings, 10 banks and 30 objects as SoD's code would play them (`WOG-STUB-5`, `-6`); `wog.toml` with the Commanders (`-3`), the stack experience (`-4`) and what is WoG's alone on the map, read by nothing yet (decisions 25, 26). A game with `wog` loads, plays and replays; no rule of WoG's is built.
- **Next: T2d, T2e or T2f** (all ready, in any order; T2e, the options' table, needs no original data beyond ERA's copy), then increment 2's checkpoint (decisions 23 to 26, WOG-Q10, the switch for ERA's regeneration; the ADR draft `adr-drafts/wog-extension.md` is Proposed until then, decision 21).
- **Open pull requests:** `wog/e35-creature-draws`' (decision 27: #1883). Watch it until it merges. #1882 (T2c5) merged 2026-12-29.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`), `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/` (made at increment 4, `arch.toml` then), `docs/rules/quirks-wog.md`, `docs/rules/catalog/wog.toml` (context `wog`, `WOG-<AREA>-<NNN>`).
- **Versions:** the pack's is the edition, `era-2.304`; no format of its own.
- **Ids:** questions `WOG-Q<n>` (next 11), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 8), decisions next 28.
- **Waiting on:** nothing for increment 2; increment 12 for E24's last task.
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-29 — E35 T2c5, WoG's dwellings, banks and map objects (`wog/e35-t2c5`)

The user: "continue work on E35". In a cloud sandbox with ERA's copy staged. Read what WoG's code does with its dwellings, banks, chests and the two specialties (survey §5.8) and harvested them; `adventure.toml` is generated now. A script of its own compared 598 values with the tables, the executable and the guide. Found: a town has no dwelling of the 8th level (the plan for increment 6 corrected), WoG changes SoD's Naga Bank. After the merge the user settled WOG-Q10's first half (decision 27): WoG's creatures joined the random monsters and the Refugee Camps, the pack's `not_random_monsters` is gone.

### 2026-12-29 — E35 T2c3 and T2c4, the Commanders and the stack experience (`wog/e35-t2c3`)

The user: "continue work on E35"; asked, they took both tasks in one pull request and allowed `h3-harvest`'s `main.rs` and `packs/README.md` cross-lane. In a cloud sandbox with ERA's copy staged. Read the Commanders' numbers and the bonus letters in ERA's code (survey §5.6, §5.7) and harvested them into `packs/wog/wog.toml`; a script of its own compared 1 105 values. Found: ERA changes SoD's regeneration (a 15th switch, §5.2), and a detail of BAT-TRN-005 for the battle lane's inbox.

### 2026-12-29 — E35 T2c2, WoG's artifacts (`wog/e35-t2c2`)

The user: "continue work on E35". In a cloud sandbox with ERA's copy staged. Read how ERA hands out WoG's artifacts (its draw never does, WoGify swaps them in: survey §5.5) and asked how to keep them out of the engine's draws; the user's answer is to mix them in (decision 24, WOG-Q9). Harvested 18 artifacts; every value checked a second time by a script of its own. No other lane's file changed. Open for the checkpoint: WOG-Q10 (the creatures and WoGify's option 143 by the same principle).
