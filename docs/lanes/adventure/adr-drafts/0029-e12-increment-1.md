# ADR-0029 amendment draft: the generated maps' E12 objects (E12 increment 1)

Status: **accepted at the checkpoint** (E12 T5, 2026-12-07, the user, ADV-Q71: decision 36). Applied by T6
(`shared/e12-t6`) as accepted, amended as built by T11. ADR-0029 is the rmg lane's decision; the
change is one consequence line, the rmg lane told in its inbox.
Inputs: increment 1's design note §2, §7, §10 (`docs/epics/E12-design.md`), survey
`docs/rules/surveys/E12-objects.md` §3.3 (the generator's three untyped classes: 57, 80, 83).

## "Consequences", the line on E12's objects

Today: "A game on a generated map plays E12's objects (Seer's Huts, Obelisks, Sanctuaries) as
blockers until E12; Dragons' neutral main town is refused until the town lane answers
(RMG-QUIRK-23)."

> - A game on a generated map plays the Sanctuaries from E12's increment 1 (visited, and a hero on
>   one met by no hero of another owner; ADR-0016 point 4), the Obelisks from E09's increment 8
>   (typed since its T77b, visited from its T80), and the Seer's Huts as blockers until E12's
>   increment 2 (a listed blocker of the import's class rule, ADR-0015 point 4). Every class the
>   generator writes is typed, scenery or listed: the rmg lane's census imports every map it
>   writes (checked once by E12 T9). Dragons' neutral main town is refused until the town lane
>   answers (RMG-QUIRK-23).

## Revision history line

> - 2026-12-xx: E12 increment 1 (T6, ADV-Q71): the consequence on E12's objects (the
>   Sanctuaries played, the Seer's Huts listed blockers until increment 2, the Obelisks E09's).
