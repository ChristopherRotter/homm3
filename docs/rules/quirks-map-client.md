# Quirks ledger: map client lane

Known differences between the original's screens and ours that the user's word keeps (`docs/08-work-process.md`, "Faithful to the original": a bug or slip of the original, an exploit, hidden information), where no rule of an engine lane's ledger holds them. Classes are in `docs/04-rules-and-sources.md` §4, the entry template in `docs/rules/quirks-ledger.md`. Ids are `MCL-QUIRK-<n>`: 1 to 99 this lane's, 100 to 199 `map-client-sub1`'s, 200 to 299 E24 M7's (closed 2026-12-23, no new number). A drawing slip alone (`h3_render::Bugs`: the client's profile and the recordings') is in `QUESTIONS-ANSWERED.md`, not here.

## Entries

### MCL-QUIRK-100 — A new game's combination question over the loading screen
- Class: fix, no flag in play (the user, 2026-12-23, MCL-Q265 amended: "this seems to be a bug in the original; the question should only appear inside the game, at the start of the player's turn"); the recordings' comparison (`h3map.py start`) draws the original's
- Context / rules affected: game, GAM-BON-004 (who is told of a starting bonus's artifact); the map client's start (design-m6 §6.48, §6.70)
- Original behavior: the starting bonus Artifact is given while the game is built (`new_game_heroes` 0x4C03AC, `hero_give_artifact` 0x4E3070 with its question's flag), so a treasure that completes a combination asks for its assembly before the map shows, over the loading screen with its bar half full; the machine's own player alone is asked (a hot seat's first human, a network game's host), every other human's combination sets its bit unasked.
- Intended/expected behavior: the question is the first thing of the player's own first turn, on the map, before the day's other boxes (a hot seat's after "<name>'s turn" and its sound); every human whose own bonus completed a combination is asked, in a network game in his own window.
- Impact: cosmetic and a missing question: a second human assembled by the hero screen's right press alone.
- Community status: not documented.
- Sources: code reading and recordings (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.48; `clients/map/start/`).
- Flag: none in play (`Bugs::Original` draws the recordings')
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `clients/crates/h3-map-client/src/play/tests/start.rs` (single, hot seat), `clients/crates/h3-map-client/src/remote/tests/setups/link/seat.rs`, `each_player_of_a_begun_game_is_asked_of_its_bonus_s_combination_in_its_own_first_turn`
- Decided by / date: the user, 2026-12-23

### MCL-QUIRK-116 — Sleep's button lit with a town chosen after a hero is lost
- Class: display slip, fixed in play (the user, 2026-12-29, MCL-Q524 (b)); `Bugs::Original` draws the recordings'
- Context / rules affected: the map client's adventure screen (design-last §9.40); no rule of an engine lane
- Original behavior: the visit in which the selected hero is lost ends by drawing sleep's button for that hero (`visit_and_update` 0x4AAB3F: any hero given), after the next choice was made. With no hero left a town is chosen, and the button stays lit until the next choice; pressing it does nothing. Cast a spell's (0x403BF0) also asks for the hero's owner, which it no longer has, and stays as it was.
- Intended/expected behavior: disabled with no hero selected, as the choice of a town draws it.
- Impact: cosmetic: a lit button that does nothing.
- Community status: not documented.
- Sources: code reading and recordings (E24 L4; `after-lost`, `after-draw`).
- Flag: none (the client's profile: `h3_map_view::live::Buttons::sleep`)
- Defaults: faithful = fixed, strict-fixed = fixed; the recordings' comparison the original's
- Regression test: `a_draw_takes_the_selected_hero_then_the_defending_one` (`clients/crates/h3-map-view/src/timeline/tests/aftermath.rs`)
- Decided by / date: the user, 2026-12-29 (MCL-Q524 (b), as recommended)

### MCL-QUIRK-126 — The day's turns in one colour order, computers among the humans
- Class: known difference, kept, no flag (the user, 2026-12-29, on the review's R-l2-1: "Retain strict color order; known difference")
- Context / rules affected: game, GAM-TRN-001 (the day's groups)
- Original behavior: every human first, then every computer, each in colour order: a game begins with the first human colour (`current_player_first` 0x4C0630), the next player is looked for among those with the same human flag (`next_player_turn` 0x4C717D to 0x4C71FF), the other kind follows at the colours' end, and the new day comes after the computers (0x4C71CC). VCMI 1.7.5's `TurnOrderProcessor` alike.
- Intended/expected behavior: all players in one colour order: a computer of an earlier colour plays before a human each day, day 1 too, and between two humans of a hot seat, on the view of the one before it.
- Impact: gameplay-altering, small: who moves first of a human and a computer of an earlier colour; no human waits for a computer in the original's order. None where the humans hold the first colours.
- Community status: not documented.
- Sources: code reading (E08 T6b; again E24 L2's review, 2026-12-29); VCMI 1.7.5, `server/processors/TurnOrderProcessor.cpp` (`mustActBefore`).
- Flag: none
- Defaults: colour order in every profile
- Regression test: `quick_combat_at_the_start_comes_before_a_computer_that_plays_first` (`clients/crates/h3-map-client/src/hot_seat/tests/computers.rs`: Red's computer before the humans Blue and Tan)
- Decided by / date: the user, 2026-12-29

### MCL-QUIRK-136 — An object the player sees nothing of decides which of two others lies on top
- Class: known difference, kept, no flag (hidden information, `docs/06-security.md`, as `Q-0002`; the user, 2026-12-29, MCL-Q558 (a), as recommended)
- Context / rules affected: the map's drawing (`h3_map_view::objects`), in the regular view and the puzzle map; no rule of an engine lane (its views tell no such object)
- Original behavior: an object's entry stands on every tile of its picture's rectangle, also where the picture is empty (`place_object_tiles` 0x505B20), and a new object is compared at an equal layer with the one it walks past alone (`tile_draw_insert` 0x505230), so an object between two others can decide their order on a tile where it draws nothing itself, its own cells all in the fog.
- Intended/expected behavior: the two ordered as the viewer was told them, without the third; the original's order once a cell the third draws is explored.
- Impact: cosmetic: which of two pictures lies on top on a tile. On the 159 shipped maps 587 places, 570 where both draw a pixel, of 230,989 entries that draw nothing on a tile with two others or more; seen only while nothing of the third object is.
- Community status: not documented.
- Sources: code reading and the real-asset gate's count (E24 L8b, `docs/epics/E24-design-last.md` §9.85; `h3-map-view check-assets`, `orders_by_unseen`).
- Flag: none
- Defaults: as told, in every profile
- Regression test: `a_fallen_object_leaves_the_others_in_the_order_it_gave_them` (`clients/crates/h3-map-view/src/objects/tests.rs`: the lists with the third object and without it, the two in the other order)
- Decided by / date: the user, 2026-12-29

### MCL-QUIRK-137 — The scenario information's popups are framed in blue before a game's first message box
- Class: display slip, fixed in play (the user, 2026-12-29, MCL-Q560 (a), as recommended)
- Context / rules affected: the client's scenario information during a game (`docs/epics/E24-design-last.md` §9.86); no rule of an engine lane
- Original behavior: the popups of a town, a hero and a bonus and the teams' dialog give their frame no colour. Play keeps `dialgbox.def` loaded to its end (`adventure_manager_start` 0x4071C8, its table 0x65F4C4) and every message box gives that one copy the viewing player's colours (`message_box_build` 0x4F6B49), so these popups come in the colours of the last box's player, and in the file's blue before the first box of a game.
- Intended/expected behavior: the viewing player's colours always, as every other box of a game.
- Impact: cosmetic: the frame's colour, on a map without a message on its first day, until any box.
- Community status: not documented.
- Sources: code reading; the frame after a box recorded (E24 L8b, `clients/capture/shell/information.toml`, `info-pair`: red for Red), the blue one read alone.
- Flag: none
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `it_takes_nothing_but_back_and_the_right_presses` (`clients/crates/h3-view/src/shell/scenario/tests/informing.rs`)
- Decided by / date: the user, 2026-12-29

### MCL-QUIRK-141 — A quest for primary skills counts the days to a deadline it does not have
- Class: fix, no flag in play (the user, 2026-12-29, MCL-Q566 (b), as recommended); the recordings' comparison keeps the original's
- Context / rules affected: adventure, ADV-QST-004 and ADV-QST-006 (a visit's texts and the deadline: the engine tells the text's kind alone, the words are the client's); the map client's quest visits (`docs/epics/E24-design-last.md` §9.96)
- Original behavior: the default progress text of a primary skills quest is given the days left without a test of the deadline (0x56DC82), so a quest without one ends with the days to day -1, a negative number; the map's own text and every other type's test it first (0x56D240, 0x56D310).
- Intended/expected behavior: the days with a deadline alone, as every other text of the visits.
- Impact: cosmetic: a sentence with a number that means nothing.
- Community status: not documented.
- Sources: code reading and a recording, exact twice (E24 L9b, `clients/map/timelines/quest-skills.txt`).
- Flag: none in play (`Bugs::Original` words the recordings')
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `the_primary_skills_default_progress_counts_the_days_without_a_deadline_too` (`clients/crates/h3-map-view/src/quest_visit/tests.rs`: both sides)
- Decided by / date: the user, 2026-12-29

### MCL-QUIRK-146 — The Kingdom Overview shows a dwelling of four creatures as one of one creature
- Class: display slip, fixed in play (the user, 2026-12-29, MCL-Q578 (b)); `Bugs::Original` draws the recordings'
- Context / rules affected: the map client's Kingdom Overview (design-last §9.101); no rule of an engine lane
- Original behavior: as the window counts the flagged objects it writes 17 into the class byte of each owned dwelling's record where it was to compare it with 17 (`kingdom_overview_create` 0x5208E0: `if (class = 17)`), so a dwelling of four creatures counts as the one of one creature with its subclass: an Elemental Conflux (class 20, subclass 0) as a Basilisk Pit, a Golem Factory (1) as a Behemoth Crag, with their pictures, one count with the real ones and their creatures' names. The two pictures and the two names meant for them (`FlagPort.def` 80 and 81, "Elementals" 0x681850, "Golems" 0x681848) never show. The byte written is read by nothing after the map's load (`dwelling_record_init` 0x4B8897 alone): no other effect.
- Intended/expected behavior: each under its own picture and name.
- Impact: cosmetic, and wrong: a player owning an Elemental Conflux reads "Basilisks".
- Community status: not documented.
- Sources: code reading and a recording (E24 L10; `clients/map/overview/`, every shot of the situation `overview-full`, which holds one of each).
- Flag: none (the client's profile: `h3_map_view::overview::Sources::bugs`)
- Defaults: faithful = fixed, strict-fixed = fixed; the recordings' comparison the original's
- Regression test: `the_mines_count_by_resource_and_the_other_flags_by_kind_in_the_original_s_order` (`clients/crates/h3-map-view/tests/overview.rs`), `play_shows_the_kingdom_without_the_original_s_slips` (`clients/crates/h3-map-client/src/play/tests/overview.rs`)
- Decided by / date: the user, 2026-12-29 (MCL-Q578 (b), as recommended)

### MCL-QUIRK-200 — An ally's garrison hero managed from its hero screen at a visit
- Class: exploit-fix, no flag (another player's army dismissed and its artifacts rearranged at will; the user, 2026-12-23, MCL-Q330 (a), as recommended)
- Context / rules affected: town and game, TWN-VEW-009 (what an ally's garrison hero's screen shows), GAM-TEM-003 and GAM-MAN-001 (whose hero a player manages)
- Original behavior: at a visit of an ally's town the upper portrait opens the hero screen of the ally's garrison hero (`town_screen_hover` 0x5C797E, `hero_screen_show` 0x4E1800), which tests the current player alone (`player_is_human_both`: a pick-up 0x4DDEDA, 0x4DE162, the buttons 0x4E2107): the visitor's owner may move, split, merge and dismiss the ally's stacks, rearrange its artifacts and set its formation, a computer's or another human's alike. The meeting guards the same hero (gifts alone: `swap_army_click` 0x5AF2B0).
- Intended/expected behavior: the screen shows everything and changes nothing: its items disabled as the original's own on another player's turn (0x4E2107), each command refused by the engine (`NotYourHero`); the views, boxes and the Spell Book open.
- Impact: exploit, between allies.
- Community status: not documented.
- Sources: code reading and a recording (E24 M7 T9, `docs/epics/E24-design-m7.md` §7.93; `ally-garrison`, whose replay draws the original's enabled buttons).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `another_team_s_hero_is_never_told_and_an_ally_s_never_managed` (`crates/h3-game/src/town/tests/screen/ally.rs`); play's `an_ally_s_garrison_hero_s_portrait_opens_its_hero_screen_which_changes_nothing` and `an_ally_s_hero_is_not_managed_from_a_town_s_screen` (`clients/crates/h3-map-client/src/play/tests/town/ally.rs`)
- Decided by / date: the user, 2026-12-23 (MCL-Q330)

### MCL-QUIRK-201 — A new game's start with no hero shows the game's first town, whoever owns it
- Class: exploit-fix, no flag (hidden information, `docs/06-security.md`, as `Q-0002`; the user, 2026-12-23, MCL-Q334 (a), as recommended)
- Context / rules affected: the map's first day's selection (no rule of the engine's; its views tell no such town)
- Original behavior: a new game's reset sets the selected town to 0, an index of the game's own town list (`player_record_reset` 0x4B9E34), and the start selects a hero alone (0x40778C); with none the first day's view (0x4199C4) and status window (0x45232D) show that town, another player's in the shroud with its name, buildings and garrison, until the first choice.
- Intended/expected behavior: the player's own first town, as every later turn's start (`player_turn_start` 0x4CCAC7).
- Impact: small: a glance at one enemy town at the start; which shipped maps start so was not counted.
- Community status: not documented.
- Sources: code reading (E24 M7 T9, `docs/epics/E24-design-m7.md` §7.97).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `a_town_s_window_selected_or_nothing_selected` (`clients/crates/h3-map-view/tests/engine.rs`: a viewer's start without a hero selects the first town of its own view)
- Decided by / date: the user, 2026-12-23 (MCL-Q334)

### MCL-QUIRK-202 — The Upgrade's price weighed on the current player's treasury
- Class: exploit-fix, no flag (hidden information, `docs/06-security.md`, as `Q-0002`; the user, 2026-12-23, MCL-Q335 (a), as recommended)
- Context / rules affected: town, TWN-UPG-001 and TWN-VEW-008 (the Upgrade's offer and what the town screen's facts tell of it)
- Original behavior: the creature dialog's Upgrade is disabled where the current player's treasury lacks its price (0x5F41B8), on another player's turn too: a player looking at its own stack meanwhile sees, for the moment after the close (the disabled button left until the town's next frame step), whether that player could pay it.
- Intended/expected behavior: the asker's own treasury weighed, on any turn; the button is disabled on another's in both.
- Impact: small: one bit of another player's treasury for a moment.
- Community status: not documented.
- Sources: code reading (E24 M7 T9, `docs/epics/E24-design-m7.md` §7.85, §7.97).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `a_screen_offers_each_bar_s_upgrades_with_their_price_payable_or_not` (`crates/h3-game/src/town/tests/upgrade/offered.rs`: on another player's turn too)
- Decided by / date: the user, 2026-12-23 (MCL-Q335)

### MCL-QUIRK-203 — The panel's crest leaves out a computer without a hero
- Class: exploit-fix, no flag (hidden information, `docs/06-security.md`, as `Q-0002`; the user, 2026-12-29, MCL-Q339 (a), as recommended)
- Context / rules affected: the map's bottom right panel under the boxes a turn starts with (no rule of the engine's; its views tell no such fact)
- Original behavior: the crest changes at a computer's hero's turn (`status_other_turn_step` 0x4536F0 from 0x5262A6 and the planning), so the crest of a computer without a hero never shows and the one before it stays: a player sees which computers have none left.
- Intended/expected behavior: the crest of the last computer that played, with a hero or without.
- Impact: small: a crest under a box, one hidden fact.
- Community status: not documented.
- Sources: code reading (E24 M7, `docs/epics/E24-design-m7.md` §7.107).
- Flag: none (always fixed)
- Defaults: fixed in every profile
- Regression test: `the_last_computer_s_window_stands_under_a_start_s_boxes_in_play` (`clients/crates/h3-map-view/src/timeline/tests/turns.rs`: the window shown is the last player's whose turn began, no hero asked for)
- Decided by / date: the user, 2026-12-29 (MCL-Q339)
