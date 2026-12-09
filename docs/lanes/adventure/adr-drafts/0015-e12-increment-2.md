# ADR-0015 amendment draft: the import's quests (E12 increment 2)

Status: **accepted** at E12's increment 2 checkpoint (ADV-Q73, the user, 2026-12-09; E12 decisions
46, 47). Applied by T13 (`shared/e12-t13`), then deleted. Inputs: the design note `docs/epics/E12-design.md` §24, §28; the survey
`docs/rules/surveys/E12-objects.md` §1.2 ("The forms", "The identifiers"), §1.3, §1.6; E12
decisions 13, 25, 40; decision 47.

## Point 4, the import: a new paragraph after "The import's class rule, from E12's increment 1"

   - *The quests, from E12's increment 2* (ADV-QST-009, -010, -012, -013; increment 2's design
     note `E12-design.md` §24, §28). Classes 83 (the Seer's Hut) and 215 (the Quest Guard) are
     typed at subclass 0 and leave the listed blockers (15, 27 and 37 stay, `ADV-STUB-24`). Their
     bodies become the object's contents (`Holds::Quest`, ADR-0016 point 1): RoE's hut an
     artifact byte as an artifacts mission without deadline or texts, AB's and SoD's the type
     byte and its body; a Seer's reward read by its kind with or without a quest, and dropped
     without one. A hero mission names a placed hero by its index among the setup's heroes, a
     monster mission a wandering monster by its object index (as E10's conditions); the game
     keeps the hero's type and the monster's object at the build (ADR-0017). Each artifact an
     artifacts mission names joins the map's banned artifacts (the original bans them at the
     load, every version); a reward's does not. **Refused** (`ImportError::Quest`, the host's,
     before any player): a list with a duplicate, a value past the original's signed reads, the
     Spell Scroll or a war machine in an artifacts mission, a content not the ruleset's, a player
     past the map's players. An identifier that names no placed hero or wandering monster is
     kept, as the original keeps it: a quest nothing meets (E12 decision 47). The
     generated maps' Seers (`h3_map::generated`) are written and read back by the same import.
     Map import v38.
