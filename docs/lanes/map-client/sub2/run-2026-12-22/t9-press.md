# Worker "t9-press": T9's items 2, 3, 4, 5, 6, 8 (the town screen's buttons, boxes, portraits, show)

Checkout `/home/claude/wt-gate`, branch `map-client/e24-m7-t9-press`. Design-m7 §7.89 to §7.92, log "M7
T9: the press", ids MCL-Q327 to Q329, MCL-STUB-216 to -218.
2. Buttons held by the mouse on the town screen (Exit, Split, the arrows; the hall's, the fort's, the
   guild's, the Blacksmith's, the Transformer's): down under the mouse, up as it leaves, the sample
   again on coming back. Record one sequence with a held button left and re-entered.
3. An OK box over the town screen closes by its OK button or keys alone (`town_play::input_of`).
4. The bars' hero portraits: the hero's own, a map's repainted one too (`town/played.rs`).
5. A build's show waits for `buildtwn`'s end (at most 4 s) before the restore; the Tavern's hire and
   the ship's show the same. The recordings ran silent: settle it by the code
   (`wait_for_sample`), and keep the recordings exact (a silent sample's wait is 0).
6. The Transformer's sound is cut when its window closes.
8. The split mode after a switch: MCL-Q321 (a) (answered 2026-12-22) ends the mode at a change of
   town, so check whether this item still exists at all; if not, say so and close it.
The press sample's volume (1) and the terrain's music (7) wait for another session's branch
(`origin/map-client/e24-m8-hand-sound`): leave `audio.rs`' volumes alone.
