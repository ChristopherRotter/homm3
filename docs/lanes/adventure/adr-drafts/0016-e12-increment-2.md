# ADR-0016 amendment draft: the quests' record, two kinds, the log (E12 increment 2)

Status: **accepted** at E12's increment 2 checkpoint (ADV-Q73, the user, 2026-12-09; E12 decisions
46 to 48). Applied by T13 (`shared/e12-t13`), then deleted. Inputs: the design note `docs/epics/E12-design.md` §18 to §23, §25,
§29; the survey `docs/rules/surveys/E12-objects.md` §1; E12 decisions 12 to 14, 46 to 48.

## Point 1, storage: after "Increment 7's block"

   - **E12's increment 2, the quests** (ADV-QST-001; design note §18): a quest object's static
     contents are `Holds::Quest` (the mission, the deadline as the last valid day or none, a
     Seer's reward as a one-part reward record or none). Its dynamic part is one block indexed
     by the quest objects' places, `quests` (copy on write as the other blocks): **held** (the
     quest not yet completed; cleared for everyone at completion), **visited** (one bit per
     player, set at each of its heroes' visits before the check; per player, not per team), and
     a defeat mission's **record** (a hero mission's players, one bit each; a monster mission's
     first player). The adventure state hash v34.

## Point 4, kinds: a new item after "E12's increment 1"

   - **E12's increment 2** (ADV-QST-002 to -008; design note §19 to §23):
     - **The kind `SeerHut`** (class 83; tag 55): entered, not from above, no owner. **The kind
       `QuestGuard`** (class 215; tag 56): visited from a neighbouring tile and from above,
       blocking until removed (as the border guard). Adventure part v32.
     - **The visit**, every visit (a hut's `Revisit` too), in the original's order: no quest
       (none, or completed): a hut tells the empty message and sets the bit, a guard does
       nothing; the deadline passed (the calendar's day above it): a hut as with no quest, a guard
       tells its expired text and nothing more, blocking for ever; else the proposal text while
       the visitor's player has not visited, the progress text when the check fails, the bit
       set, the check on the visiting hero (nine missions: level, primary skills as shown,
       defeat a hero by the player's record, defeat a monster by the record, artifacts worn or in
       the backpack and never a part inside an assembled combination, creatures of the exact
       type, the owner's resources, the hero's type, the hero's owner); passing, the question (an
       offer, ADR-0017 point 6); accepted: the take (artifacts from the backpack first, creatures
       slot by slot, the owner's resources), then a hut's reward record or a guard's removal for
       everyone, then the quest no longer held. **A creatures mission never leaves a hero
       without a creature** (A-68 fixed, `ADV-QUIRK-77`): its check fails when the take would
       empty the army, unless a hut's reward is creatures. The take comes first: a reward that
       cannot be given is lost with the price, a `fix-optional` quirk (`ADV-QUIRK-81`,
       `quirk.adventure.seer_reward_lost`, E12 decision 48): off, a hut whose reward its record
       would give nothing of (a spell, a secondary skill, an artifact) asks no question.
     - **The defeat records** (ADV-QST-008): after every battle (A-69 fixed, `ADV-QUIRK-78`: a
       battle with no human side too), a side's win or a draw sets the owner's bit in each hero
       quest of the other side's hero's type; a monster mission records the first player whose
       hero won or drew its battle, let it flee or took it into its army.
     - **The computer's search** passes a Quest Guard in its modes from 4 only: none or expired
       stops it, one its player has not visited passes with no check and no cost (as read), a
       visited one passes when the check holds, its price added (ADV-QST-007; `AI-STUB-23`
       lifted).

## Point 6, information hiding: after "E12's increment 1" (or the point's last item)

   - **The quests** (ADV-QST-011; design note §25, §29): a quest's facts (the mission, the
     deadline, a hut's reward) and the shown text reach the visitor's owner alone with its
     visit (`QuestShown`, `QuestCompleted`, the question); the viewer's **quest log** lists the
     held quests its player has visited, by type and anchor, with their facts (expired ones
     kept, completed ones gone). The visited bits, the defeat records and other players' quests
     are in no view. The texts (the map's, the defaults, the hut's empty message, the Seer's
     name) are the client's.

## History line

- 2026-12-xx (E12 T13 `shared/`; E12 decisions 12 to 14, 46 to 48; ADV-Q73): points 1,
  4 and 6 for E12's increment 2, the quests. Drafted in E12 T12 (design note `E12-design.md` §18
  to §35), accepted at ADV-Q73.
