# ADR-0009 and ADR-0020 amendment (draft): the player's own copy of the game's files

- Status: Draft. The user asked for the copy on 2026-12-28 (E22 M4 T8); goes into the two ADRs through a
  `shared/` pull request at the next checkpoint.
- Amends: ADR-0009 point 4 (no original assets in the repo or a package), with a clarification;
  ADR-0020, "Alternatives considered" (a second copy of the assets).
- Detail: `clients/README.md`, "The player's program, its folders and its package".

## Context

ADR-0009 keeps the original's files out of the repository and out of every package. ADR-0020 rejected
converting the assets once into files of our own, among other reasons for the second copy it makes. The
user wants the client to offer a copy, so that nothing done later can change or delete the player's
installation.

## Decision

- **The player's own program may copy the original's files verbatim, from the player's installation into
  the program's folder on the player's machine, when the player says so.** Nothing of it is committed,
  packed or passed on: the package holds none of these files, and none of its lists may name their folder.
- The copy is unchanged and read by the same code as the installation: nothing is converted, so ADR-0020's
  reasons against conversion do not apply. It is offered, never needed: "Read in place" stays.
- The installation is only read, during the copy too (`h3_battle_client::writes`).

## Consequences

- An install's folder can now hold original files. **Who passes an install on passes them on too:** the
  download is what to pass on, not a folder that was used. `README.txt` says so.
- About 1 GB more on the player's disk, if they choose the copy.
