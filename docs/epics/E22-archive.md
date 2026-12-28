# E22 — archive: closed milestones

Moved out of `E22-packaging-hosting.md` verbatim when a milestone closes, so that the epic file holds
what is open and the decisions that apply to the whole epic. Each task's full record is in
`E22-log.md` (grep its heading).

## M2 — closed 2026-12-22 (the checkpoint, SRV-Q46: as built)

Decision 6 (an upgrade that changes the rules ends the games, with a warning before) stays in the epic.
The user took the review list as it is.

### M2 — Backup, restore, upgrade (built; its checkpoint open)

Scope: one operator's data directory, kept, brought back and carried to the next release (`backup.rs`,
`backup/`, `logs.rs`); no client, no wire change. Everything runs on synthetic packs.

- **T1 — `backup <config> <directory>`**: done 2026-12-22 (a plain directory with a manifest, of a running
  or a stopped server; each game in it once, whenever it ends).
- **T2 — `restore <config> <directory>`**: done 2026-12-22 (every hash first, into an empty data directory,
  the key last; ends with `check`'s look).
- **T3 — The logs' format**: done 2026-12-22 (`PLAYER_LOG_FORMAT_VERSION`, `LADDER_LOG_FORMAT_VERSION`; a
  newer build reads every older form, an older one stops at a newer log).
- **T4 — The upgrade**: done 2026-12-22 (the README's page; the end-to-end tests; the fixture
  `src/tests/release-0.1.0/`).

The fresh review's findings are fixed (M1 T6): a start that fails changes no game and no log, a stop waits for
the game's last frame, a game a newer version wrote is copied and named.

Exit: `cargo test -p h3-server backup` green; CI upgrades the committed data directory of the build before
and restores backups taken while battles run: ratings, accounts, key, archive and open games the same
(done; "the last release's" begins with the first release).

After each release a data directory of its own becomes the next fixture (`docs/08-work-process.md`,
"Releases", step 6).

**Review list for the checkpoint** (SRV-Q46):

1. The backup's form: a plain directory, neither packed nor encrypted; the configuration and what it names
   outside the packs in it, the packs not.
2. `restore` into an empty directory only; one cut short leaves a directory no build starts on.
3. Back to an older version only by the backup: the logs' format line stops an older build.
4. The manifest's SHA-256 is `sha2`'s, a direct dependency since `master`'s E24 M8 T9: settled there.
5. Windows: `backup` and `restore` compiled, linted, never run there; a backup has the rights of the folder it
   is put in.
