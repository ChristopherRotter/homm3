# Adventure sub-lane 2 (`adventure-sub2`, E34's rules on the map) — HANDOFF

Read after `docs/HANDOFF.md`, in place of the lane's (`../HANDOFF.md`), whose ownership and versions bind here: read those two there once. A temporary sub-lane beside the lane, which runs E33 (`docs/08-work-process.md`, "Sub-lanes"): the lane's paths, checks (`--scope adventure`, `check-lane --lane adventure`) and consents, one agent at a time. Tasks: `QUEUE.md` here. Traps: `../TRAPS.md`, by area; for reading `HotA.dll` `docs/lanes/hota/TRAPS.md`. Budget: the lane HANDOFF's.

## Current state

- **Position:** opened 2026-12-29 by E34's decision 13 (HTA-Q5) for **batch A2** of `docs/epics/E34-hota.md`. Nothing of it is begun.
- **Next:** **A2.1**, the adventure's switch registry with the two rules read already (survey `E34-hota.md` §3, "Read at M2 T2e").
- **Scope:** `h3-adventure`, `h3-game`, `h3-heroes`: HotA's rules on the map and its objects' visits. How a map file says it is sub-lane 1's.
- **Consents** (decision 13): `cross-lane` where a fixed size or bound refuses HotA's data, and for what a new command or event needs to compile (`h3-protocol`, `h3-sim`); every SoD hash and replay stays. **One checkpoint with the user, at the batch's end.**
- **To start:** `scripts/sandbox-setup.sh --lane adventure`, HotA's staging set (`docs/rules/surveys/E34-installation.md` §7), `cargo xtask verify --scope adventure --summary`.
- **Branches:** `adventure/e34-a2-<task>`, from `master`. Merge `master` in before each push: sub-lane 1 and the lane move the same crates. Version numbers are taken last.
- **Ids:** questions `ADV-Q300` to `-Q399`, quirks `ADV-QUIRK-300` to `-399`, stubs `ADV-STUB-200` to `-299`. The log: `docs/epics/E34-log-a2.md`.
- **Merge early:** A2.5 (the map-client lane's ships).
- **Waits:** A2.5's battles on ships for the battle lane's B7, A2.7 for the hota lane's H1; everything before them for nothing.
- **Open pull requests:** none.

## Recent sessions

(none yet)
