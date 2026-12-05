# ADR-0013 amendments for E09 increment 8 (draft)

- Status: Draft, written by T74 (2026-12-05); for `TWN-Q45`; applied by T76 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part J (§141 to §160); E09 decisions 276 to
  287 (`TWN-Q43`, `TWN-Q44`; T74's calls for `TWN-Q45`).
- Points touched: 2 (the towns' morale and luck input), 14.6 added (the Grail never captured;
  point 14, artifact moves, is HER-ART-004's point with point 1's capture order), 17.4 added (Town
  Portal on the map; point 17's mastery and cost).

## Point 2 (amended: a sentence after "…No seam changes (`BattleOutcome` as today).")

**From E09 increment 8** (TWN-GRB-002; E09 decisions 277, 287 call 11; CLT-Q40; TD-47) the hero
model's morale and luck take a derived input as the Necromancy's towns part does: **each player's
town bonuses**, `h3-game`'s largest `morale` and largest `luck` amount over the ever-built sets of
the player's towns (ADR-0028 point 2: the Colossus' 2 morale, the Spirit Guardian's 2 luck; once
however many towns, TD-47; a neutral town gives nobody, an ally's nothing), for every hero of the
player, anywhere: in battle through `BattleBonuses` (point 15.1's input), each a morale or luck
effect labelled `EffectSource::Building { faction, index }` of the first such town in `TownId`
order (point 3's source), and in the views (`facts::hero_morale_and_luck`); the original's
earlier exits (the Hourglass of the Evil Hour, a no-luck flag) as the hero model's. The input is
plain: the crate knows no town, and nothing is an effect on the owner's heroes (as decision 249).
Built at T83 (`cross-lane`); batch TWN-8's TWN-8-8 checks TD-47. No seam changes
(`EffectSource::Building` exists, CLT-Q40).
*Why:* §141 call 11, §150 (decisions 277, 287).

## Point 14.6 (added)

6. **The Grail never captured** (E09 increment 8; HER-ART-004 amended; TD-48, E09 decision 277;
   design note §151): `h3_heroes::next_capture` skips an artifact with the core's `grail` flag
   (ADR-0028 point 5's core, call 4: the base pack's artifact 2) as it skips the slots not
   carried, so a battle's winner never takes it and the loser keeps it; the loser's record keeps
   it too (`town::leave`), so **a re-hire returns it** with the hero, by whichever player hires it
   (`TWN-QUIRK-34`, T-40 `faithful`, decision 286; batch TWN-8's TWN-8-6 confirms, else the build
   follows the row). Elsewhere it is any backpack artifact (14.1: only between backpacks; a
   meeting; the Merchants' sale at 1 unit and the Altar's sacrifice, `TWN-QUIRK-30`, T-36
   `faithful`, decision 280); a map's hero may start with it. Built at T83 (`cross-lane`).
   *Why:* §151 (decisions 277, 280, 286).

## Point 17.4 (added)

4. **Town Portal on the map** (E09 increment 8; TWN-TPT-001, -003; TD-38, E09 decisions 277, 287
   call 1; design note §144; `ADV-STUB-20` lifted at T78): its mastery is 17.1's on the hero's
   ground (`spell_masteries_on` with the ground's raise; TD-38 the original's), its mana 17.2's
   `map_spell_cost` at that mastery (no armies' ±2; spent by `SetSpellPoints`), who may cast
   17.3's. **Its movement points** are the adventure part's binding of spell 9 per mastery (None,
   Basic, Advanced, Expert: 300, 300, 300, 200; required and spent, the points less them at least
   0, the day's maximum untouched; ADR-0016), read at the mastery this point derives: no
   derivation of `h3-heroes`. The cast's gates, refusals, destination and arrival are the
   adventure's and the game's (GAM-SPL-001's sixth behaviour; ADR-0016, ADR-0017).
   *Why:* §144 (decisions 277, 287).
