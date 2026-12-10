# ADR-0017 amendment draft: increment 9 (E09 T86)

- Status: **accepted** at `TWN-Q52` (the user, 2026-12-10; E09 decision 331), with
  `0028-increment-9.md`. T87's `shared/` pull request moves it into
  `docs/adr/0017-game-orchestration.md` and deletes this file.

<!-- Decisions only. -->

## Point 1 (the entry point: commands and queries)

- `TownCommand::Switch { town }` (the town lane's command; the actor's own town, or an ally's whose
  visitor is the actor's; it teaches the town's visitor and garrison hero the guild's spells, no
  buildings' visit, nothing else).
- `GameQuery::TownScreen { town }` answered for the town's owner (an ally's visit as the window
  allows): the ship on the boat spot (the Shipyard standing and a boat or a hero on its spot) and
  the growth's map parts by index (the Statue of Legion's share, the heroes' Legion pieces, the
  owner's dwellings). Nothing is told by events; a client asks at each load of its town screen and
  after each command sent from it.

## Point 4 (the setup stream)

- The towns' names are the setup stream's **last draws**, after the Grail's place: each unnamed
  town in `TownId` order (a faction's names not given yet, uniform; past its list, another faction
  with names left, uniform); no earlier draw of the build moves.

## Point 6 (pending decisions)

- **A town's hire closes after any purchase** (GAM-DEC-008 amended; MCL-Q308): the original's
  recruit dialog of a town's dwelling and VCMI's; a map dwelling's hire as before.

## Point 8 (the env) and the hosts

- No entry and no encoding move: a seat whose setup says `human = false` meets the original
  computer's rules (ADR-0028 point 6) through the existing entries; `Switch` is listed, not encoded.

## Point 9 (versions)

- Game state hash **v49** (T88: the town's name); protocol +1 at T88, T90 and the tree's T91e;
  replay format **v40** (T90: `town switch <town>`).
