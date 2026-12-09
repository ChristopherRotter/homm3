# ADR-0017 amendment draft: the quest's question, take and reward, the battles' records (E12 increment 2)

Status: **accepted** at E12's increment 2 checkpoint (ADV-Q73, the user, 2026-12-09; E12 decision
46). Applied by T13 (`shared/e12-t13`), then deleted. Inputs: the design note `docs/epics/E12-design.md` §20 to §23, §27;
E12 decisions 7, 12, 14, 46, 48, 50.

## Point 6, pending decisions: an item after F5's

   **E12's increment 2** (design note §21): a quest's question is an offer,
   `OfferKind::Quest { reward }` (a hut's reward, none for a guard), the visitor's owner's
   pending decision as every offer's; the original asks a human (yes completes, no leaves all but
   the visited bit) and its computer completes a hut's quest when the reward's value less the
   quest's price is above 0, a guard's whenever the check holds (`h3_game::computer`, E31's port).
   A hut's creatures without room open the army dialog (GAM-DEC-004).

## Point 10, gains and costs by outcome: an item after the existing ones

   **E12's increment 2** (design note §20, §22): a completed quest's take crosses by outcome: the
   resources as the outcome's losses (the check holds them, so never below 0), the artifacts and
   creatures from the hero by the adventure; then the hut's reward record as any record's
   (ADV-RWD-001), its hero half through `h3_heroes::grant`.

## Point 11, battles through the game: an item after the existing ones

   **E12's increment 2** (design note §23): `end_battle` gives the adventure the battle's
   result, the sides' owners and the heroes' types, which set the hero quests' records (a side's
   win or a draw, every battle: A-69 fixed); a monster's removal by a hero (won or drawn, let
   flee, joined) sets a monster quest's first player.

## History line

- 2026-12-xx (E12 T13 `shared/`; E12 decisions 7, 12, 14, 46, 48, 50; ADV-Q73): points 6,
  10 and 11 for E12's increment 2, the quests. Drafted in E12 T12 (design note `E12-design.md`
  §18 to §35), accepted at ADV-Q73.
