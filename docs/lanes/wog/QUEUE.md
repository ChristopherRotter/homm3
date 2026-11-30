# WoG lane — QUEUE

Pre-refined tasks of the wog lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E35-wog.md` (increment 1 refined 2026-11-30, WOG-Q1). Each task's scope in full is in the epic's "Increment 1".

- **T1a — The catalogue of the installed ERA build.** Scope: `D:\Heroes3\HoMM 3 WoG` copied (the WoG and WoG Scripts mods, `h3era.exe`, `era.dll`, the plugins, the AfterWoG patches, the debug maps) into `original-data/wog/era-2.304/`; the survey's §1: every file with size and SHA-256, the archives' layouts, the text tables that differ from SoD's and the new ones with their columns, the scripts with their WoGify option numbers (`zsetup00.txt`), the plugins and which are on. Acceptance: every WoG archive's entries listed locally; each new table's columns named; the identity lines for `installation.md` in the battle lane's inbox. Status: `ready` (next).
- **T1b — Sourcing WoG 3.58f** (with the user; the WoG source's licence asked before it is read). Status: `ready`.
- **T1c — The diff** (3.58f against ERA 2.304: tables, scripts, code). Depends on: T1a, T1b. Status: `ready`.
- **T1d — The survey** `docs/rules/surveys/E35-wog.md` and its checkpoint (the oracle, the mod set, the fixes' classes, what is built). Depends on: T1c. Status: `ready`.
- **T1e — The ADR draft** in `adr-drafts/`, WoG's requirements for E18, the checkpoint. Depends on: T1d. Status: `ready`.
- **T1f — The cut** of increments 2 onwards. Depends on: T1e. Status: `ready`.

## Inbox

(empty)
