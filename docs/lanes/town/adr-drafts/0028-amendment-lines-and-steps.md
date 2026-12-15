# ADR-0028 amendment (draft): a town's creatures by line and step, as built

- Status: Proposed (E09 T91f, 2026-12-15), for the user's acceptance; folded into ADR-0028 by the
  session's `shared/` pull request once accepted (T92 at the latest, E09's closing audit).
- Amends: ADR-0028 point 2 (increment 3's available creatures, growth and recruitment, written
  by SoD's levels; increment 9's tree bullet) and point 5 (increment 9's `TownPatch` appends).
  The decision is ADR-0031 point 7's (accepted, Q61) and E09 decision 330's; this draft only
  writes ADR-0028's text as T91b to T91f built it. Lane: the town lane's.

## Context

ADR-0028 point 2 still states increment 3's rules over SoD's fourteen indexes ("0 to 6 the
levels' creatures, 7 to 13 their upgrades") and by level and upgraded flag; T87's amendment
(`shared/` #1608) added increment 9's bullet "The dwellings by line and step" as designed. E09
T91a to T91f built the tree (design note `E09-design.md` §169 and its "As built" paragraphs;
`E09-log.md` T91a to T91f): every rule now reads a line and a step, the counts are indexed by the
part, the engine's capacities bound them, and an extension appends lines and buildings to a
record through `TownPatch`. SoD's records are the two-step case: no rule's result, hash or golden
moved.

## Decision (the text to fold in)

**Point 2, increment 3's first sentence** (replacing "a count by the faction's **index** (0 to 6
the levels' creatures, 7 to 13 their upgrades; ...)"):

> adds to the town's record **the available creatures**, a count by the part's **creature index**
> (a record's creatures are **lines and steps**, ADR-0031 point 7: a line a creature and its
> upgrades in order from step 0, its level its base's, several lines a level; the index of (line,
> step) is `line − 1 + lines × step`, `lines` the part's most lines a record has; SoD's seven
> lines of two steps: 0 to 6 the levels' creatures, 7 to 13 their upgrades; the original's i16
> counts +0x16; at most `MAX_CREATURE_INDEXES`, 32, an engine capacity), each at most 32 767 ...

**Point 2, increment 3's rules** (each bullet's level wording; the rest of each bullet stays):

- *A dwelling's growth:* "none without the index's dwelling (its line and step) ever built, none
  where a higher step's dwelling of its line is ever built (the line grows at its highest
  ever-built step; SoD: none at a base index whose upgraded dwelling is ever built) ... and the
  Legion's amount at the line's level (`TOWN_GROWTH_LEVELS`, 8, an engine capacity) ... plus the
  first ever-built horde of the index's line and step".
- *The month:* "with its flag off, any index of the line holding it (SoD: both indexes of the
  level)".
- *A dwelling's first creatures:* "a base dwelling built sets its index's count to its creature's
  growth; a dwelling of a higher step built takes its line's lower steps' counts, summed, and
  zeroes them (SoD: the upgraded dwelling moves the base index's count to its own)".
- *A town event's creatures:* "each line's count (the map's slot n line n) to the index of the
  line's highest step whose dwelling is ever built, else none (SoD: the upgraded dwelling's, else
  the dwelling's)".
- *A neutral town's garrison week:* "the creature (the base of the drawn level's first line, the
  record's lowest place of that level; its step 1 when the garrison holds it) ... the town's
  counts at that line's base and step-1 indexes lowered by it"; a level without a line grows
  nothing. `TWN-STUB-28` (a level of several lines read by its first) and `TWN-STUB-29` (a line's
  steps past the first upgrade a chain) mark the readings E34 decides.

**Point 2, increment 3's recruitment:** "the source ... `dwelling` or `horde` (the index of its
line and step) ... a typed refusal, as is an index whose line has a higher step's dwelling ever
built; **the stock** of a source: the index's step's creature, then its line's lower steps' down
to the base, **all with the index's one count** (SoD: an upgraded index its upgrade then its base
creature)".

**Point 2, increment 9's bullet "The dwellings by line and step"** (replacing it, as built):

> - **The dwellings by line and step** (§169, decisions 316, 330; ADR-0031 point 7; built T91a to
>   T91f): a town's creatures, growth, hordes, `week_of` (a line) and the hire's and the
>   upgrade's indexes by a line and a step, the counts indexed from the part (`line − 1 + lines ×
>   step`); the engine's capacities 32 indexes, 15 lines (`MAX_LINES`: the upgrade listing's
>   nibble), 4 steps (`MAX_STEPS`: the core's three upgrades and the base) and 8 growth levels
>   (`TOWN_GROWTH_LEVELS`), a record or part past one refused by the compile
>   (`TownCompileError::Capacity`); the level-keyed inputs (the garrison week's level, a map's
>   random garrison stack, the neutral garrison's rows) by the level's first line; the views
>   (`h3_towns::Counts`) and the wire's lists by the part's indexes (protocol v141). For SoD's
>   records every hash keeps its bytes (the town part, the town state, the game state); no golden
>   moved.

**Point 5, increment 9's `TownPatch` sentence** (replacing "`TownPatch` gains line and building
appends;"):

> `TownPatch` gains line and building appends (E18's CT-75; built T91f): lines after the record's
> (the levels still non-decreasing, `MAX_LINES` in all) and buildings after its buildings (keys
> new to the record, so the record's ids stay), their references checked in the appending pack's
> closure, then the record's lines and buildings compiled again over the closures of the packs
> that wrote them (two extensions appending to one record need not depend on each other) and the
> roles checked again over the whole record; proven by the synthetic expansion appending a
> level-8 line and its dwelling to `vale`;

**Revision history** (the line to add):

> - 2026-12-xx (E09 T91f/T92 `shared/`; decisions 316, 330; ADR-0031 point 7): points 2 and 5
>   written as the tree was built (T91a to T91f): increment 3's rules and recruitment by line and
>   step, increment 9's tree bullet and `TownPatch`'s appends as built. Drafted in
>   `docs/lanes/town/adr-drafts/0028-amendment-lines-and-steps.md`.

## Alternatives considered

- **Leave point 2's increment-3 text on SoD's levels** with only increment 9's bullet saying
  "read by line and step": shorter, but the ADR would then state two models of one count side by
  side; rejected (an ADR binds by its text).
- **Fold it without a draft** in this session's `shared/` pull request: the user confirms ADRs
  (the lane's working agreement), so the draft comes first.
