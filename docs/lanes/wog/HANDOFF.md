# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): refined 2026-11-30 (WOG-Q1; `docs/epics/E35-wog.md`, decisions 1 to 6). **Next: increment 1's T1a** (the catalogue of the installed ERA build; `QUEUE.md`).
- **Open pull requests:** none of the lane's (the refinement's `shared/e35-refined`).
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`). WoG's code and packs are built after the base game's epics and E18, split between this lane and the owning lanes by T1e's ADR draft (decision 4).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 2), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 7.
- **Waiting on the user:** T1b (WoG 3.58f's installer; the WoG source's licence), T1d (the oracle, the mod set, the fixes' classes), T1e (the ADR draft).
- **Working agreement:** a checkpoint with the user per increment and inside increment 1 at T1b, T1d, T1e; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-11-30 — E35 refined (`shared/e35-refined`)

A first look at the user's `D:\Heroes3\HoMM 3 WoG` (ERA 2.304 with the WoG core mod 3.9.20, its `Heroes3.exe` and `H3bitmap.lod` identical to Complete's, `hmm35wog.pac`, 92 `.erm` scripts, the plugins), then four questions to the user (WOG-Q1). The epic was written and the lane opened. Drafted first as "E32" in the user's working copy (untracked `docs/epics/E32-wake-of-gods.md`, superseded by E35; E32 to E34 were taken by the HD split the same day).
