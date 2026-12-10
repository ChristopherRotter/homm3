# ADR-0015 amendment draft: increment 9 (E09 T86)

- Status: **accepted** at `TWN-Q52` (the user, 2026-12-10; E09 decision 331), with
  `0028-increment-9.md`. T87's `shared/` pull request moves it into
  `docs/adr/0015-adventure-and-game-crates.md` and deletes this file.

<!-- Decisions only. -->

## Point 4 (the import boundary)

- **Players:** "an RoE-format map's player whose eight are all allowed also Conflux when the ruleset
  has it" stays (E09 decision 14's trigger; TD-49 recorded: the original adds Conflux's bit for the
  map's random-town flag in every format, which no shipped or generated map sets apart from a full
  set). Gains: **an RoE-format map's player none of whose eight is allowed and whose main town is a
  Conflux town has Conflux alone** (the original random map generator's map from that colour's
  Conflux choice, RMG-QUIRK-32; decision 326), where E14 T7e's addition gave Conflux to any such
  player. Map import **v38** (T87).
- **The town tables by edition** (decision 330, the tree): the import's and the writer's dwelling,
  horde and building tables per edition (`TownFormat`), RoE, AB and SoD each 7 lines of 2 steps; an
  edition with more reads its own table; no import version moves for the tree.
