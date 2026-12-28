//! Golden adventure replays (E08 T9b, increment 1's exit criteria): every replay under
//! `fixtures/replays/adventure/` must reproduce its recorded state hashes on this platform and
//! build configuration. `cargo xtask determinism` runs this test in debug, release and release
//! with `-C target-cpu=native`; running it on another OS is the cross-platform check. The random
//! replays play the generated duel map `fixtures/maps/e08-duel-36.h3m` (re-record them with
//! `h3 adventure run … --record` when a rule or an encoding changes on purpose; the commit says
//! why), recorded with `--map fixtures/maps/e08-duel-36.h3m` and the options below. Since E08
//! T20b3b2 the duel holds increment 3's monsters, guarded piles and special grounds, a monster and
//! a guarded pile beside each hero, so random play meets them in every game, and since E08 T31 its
//! heroes' custom experience brings their first battles to a level-up, and since E08 T42 red's
//! surface hero flies (Angel Wings) and its underground hero walks on water (Boots of Levitation),
//! with the three skills and the other artifacts among the four (`fixtures/maps/README.md`); what
//! each replay meets (from the E08 T42 recording; a flight's or a water walk's pass is a step over
//! a tile its hero may only pass, before the path's last; since E08 T85b the seven duel replays of
//! 28 days are recorded again from their seeds, the day advance having changed their games: E08
//! T86a checked their lists again and replaced the four that had lost what they were chosen for,
//! increment 9's design note §19):
//!
//! - `duel-s1-d28` (`--seed 1 --agent-seed 1 --days 28`): a key, a monster's battle won and its
//!   level-up answered with the second offer; flights over tiles objects block and one over water,
//!   a visit at a flight's end (a Keymaster's Tent), water walks.
//! - `duel-s2-d7` (`--seed 2 --agent-seed 3 --days 7`): flights over tiles objects block, a water
//!   walk over water; no battle.
//! - `duel-s5-strict-d7` (`--seed 5 --agent-seed 8 --days 7 --profile base:strict-fixed`): in
//!   strict-fixed (the split, the obstacles and the levels from the streams) a flight pursued and
//!   its battle won, the level-up answered with the first offer; a flight over water and over
//!   blocked tiles.
//! - `duel-s3-easy-d7` (`--seed 3 --agent-seed 4 --days 7 --difficulty 0`): at the easy difficulty
//!   (E08 T14b: the replay's difficulty, which `verify` plays at) a monster's battle won and its
//!   level-up answered with the first offer.
//! - `duel-s3560-d28` (`--seed 3560 --agent-seed 3560 --days 28`; E08 T86a, for T42's
//!   `duel-s692-d28`): a hero battle won by its attacker, blue's surface hero, which captures red's
//!   flyer's two artifacts and flies with its Angel Wings from then on; two Cartographers
//!   declined, a declined join and a group joining, a pursuit, four monsters' battles won, a
//!   guarded pile fought at once and picked up, a key, level-ups answered with both offers;
//!   flights over blocked tiles, a visit at a flight's end (a Cartographer), water walks.
//! - `duel-s4893-d28` (`--seed 4893 --agent-seed 4893 --days 28`): a border guard's passage
//!   accepted with its key (two keys taken), a declined join and a group joining, a declined
//!   flight and a pursuit won, a pile's question accepted and its guards beaten, level-ups answered
//!   with both offers; flights over blocked tiles and six over water, a visit at a flight's end,
//!   water walks, the border guard visited at a water walk's end.
//! - `duel-s4749-d28` (`--seed 4749 --agent-seed 4749 --days 28`; E08 T86a, for T42's
//!   `duel-s2517-d28`): a key, a Cartographer accepted, a declined flight, two monsters' battles
//!   won, a pile's question declined and another's accepted and its guards beaten, a pile fought at
//!   once whose guards beat the visitor (their survivors stay, the hero leaves the map), level-ups
//!   answered with the second offer; flights over blocked tiles and one over water, a visit at a
//!   flight's end, water walks.
//! - `duel-s645-d28` (`--seed 645 --agent-seed 645 --days 28`; E08 T86a, for T42's
//!   `duel-s3127-d28`): a Cartographer declined, a pursuit, two monsters' battles won and one lost,
//!   a pile's question accepted and its guards beaten, a pile fought at once whose guards beat the
//!   visitor (both of blue's heroes leave the map), level-ups answered with both offers; flights
//!   over blocked tiles and one over water, a visit at a flight's end.
//! - `duel-s1308-strict-d28` (`--seed 1308 --agent-seed 1308 --days 28 --profile
//!   base:strict-fixed`): in strict-fixed a key, a Cartographer accepted, a declined join and a
//!   declined flight, a pursuit, monsters' battles won, a pile's question accepted and its guards
//!   beaten, a hero battle lost, the winner capturing two artifacts, level-ups answered with both
//!   offers; flights over blocked tiles and over water, a water walk.
//! - `duel-s5249-d28` (`--seed 5249 --agent-seed 5249 --days 28`; E08 T86a, for T42's
//!   `duel-s2931-d28`): an offer to join for gold accepted and a join accepted (two groups
//!   joining), a declined flight and a pursuit, three monsters' battles won, a pile's question
//!   declined, level-ups answered with the second offer; flights over blocked tiles, a flight
//!   ending in a monster's battle, water walks.
//!
//! In every one red's underground hero gains levels 2 to 4 at load (E08 T31: the duel's custom
//! experience, `fixtures/maps/README.md`; from its level seed in faithful, from the setup stream in
//! strict-fixed). The last six came from a search over seeds (E08 T42, as T31's: `--seed N
//! --agent-seed N --days 28` in each profile, with a scratch probe replaying each game's commands
//! and noting its offers, answers, battles and their ends, its flights and water walks, not
//! committed); E08 T86a searched again after T85b's day advance, N up to 6 000: of the faithful
//! games 85 have a hero battle (46 won by its attacker, 79 with a capture), 24 a guard's passage
//! accepted, 181 a pile's guards beating the visitor, 680 a pile's question declined, 750 a
//! monster's battle lost, two an offer to join for gold accepted (three of the strict ones), 3 287
//! a flight over water, 2 084 a water walk over water and every game but two a flight over blocked
//! tiles. T42's `duel-s692-d28` had lost its hero battle, `duel-s2517-d28` its pile's question
//! declined, `duel-s3127-d28` its monster's battle lost and `duel-s2931-d28` its offer to join for
//! gold: each was replaced by the game closest to its row (`duel-s3560-d28`, `duel-s4749-d28`,
//! `duel-s645-d28`, `duel-s5249-d28`); `duel-s1-d28`, `duel-s4893-d28` and
//! `duel-s1308-strict-d28` kept theirs. Before, T42's six had replaced T31's five
//! (`duel-s767-d28`, `duel-s2626-d28`, `duel-s236-d28`, `duel-s12-d28`, `duel-s929-strict-d28`)
//! and `duel-s3-easy-d7`'s offer to join for gold.
//! History: E08 T16a re-recorded the first four when the duel got increment 2's objects and added
//! two searched ones, E08 T19b1 two with hero battles (format v3); every version bump since (T20a1,
//! T20a2a, T20b1, `shared/e08-t20b2`, E04c T9, T21a, T29, T30) re-recorded them all with their
//! options, their commands unchanged; a change of the duel changes every command: E08 T20b3b2
//! (monsters, guarded piles, grounds), E04c T10b (the original's obstacles, `cross-lane`) and E08
//! T31 (the heroes' experience) re-recorded the first four with their options and replaced the
//! searched ones, which no longer met what they were chosen for. E08 T38b (ADV-MAP-002's count:
//! every tile no object blocks, not the coast) moved red's levels at load in `duel-s1-d28`,
//! `duel-s3-easy-d7` and T31's `duel-s236-d28`: re-recorded with their options, their commands
//! unchanged, only their checkpoints and final hashes moved. E08 T40 (the heroes' day's points,
//! Pathfinding and radius from their details; adventure ruleset part v10) changed every game:
//! all nine re-recorded with their options, their commands new. E08 T42 (the duel's kits) changed
//! every game again: the first four re-recorded with their options, the searched ones replaced and
//! the tenth added. E23 T5b2b (battle state hash v52, `cross-lane`) re-recorded all ten with their
//! options, their commands unchanged: nine moved checkpoint hashes taken inside a battle,
//! `duel-s2-d7` none; so did E23 T6 twice (battle state hash v53: the tactics phase's rounds,
//! then the retreat facts and the attacking hero's own ground). E08 T49a (the worn artifacts by
//! position: game state hash v12, map import v9, the duel regenerated with its heroes' Spell Books
//! on the map's book entry) re-recorded all ten with their options, their commands unchanged:
//! every checkpoint moved. E08 T49b (map import v10: an equipped Titan's Thunder adds a Spell
//! Book, which the duel's heroes do not wear) moved only the header's import version; every hash
//! stayed. E08 T50 (adventure state hash v11: the tactics flag; adventure ruleset part v11: a
//! stack's most creatures) re-recorded all ten with their options, their commands unchanged:
//! every hash moved. CLT-Q4/Q6 (battle state hash v54: the viewers' facts, `cross-lane`)
//! re-recorded all ten with their options, their commands unchanged: nine moved checkpoint hashes
//! taken inside a battle, `duel-s2-d7` none. E08 T51b (game state hash v13: the meetings and the
//! army dialogs) re-recorded all ten with their options, their commands unchanged (no game meets
//! an own hero or a join without room): every hash moved. E08 T54 (the battle seam's facts: game
//! state hash v14, adventure state hash v12, map import v11; the duel's players a human may play
//! count as human, so the bad-morale let-off no longer reaches their sides in faithful, which no
//! game's battle met) re-recorded all twelve with their options, their commands unchanged: every
//! hash moved. E08 T60a (game state hash v15: a hero's battle bonuses, none of which a game here
//! gives) re-recorded all twelve with their options, their commands unchanged: every hash moved.
//! E08 T61a (adventure state hash v13, ruleset part v12, map import v12: increment 7's kinds and
//! what objects hold, none of which either map has) re-recorded all twelve with their options,
//! their commands unchanged: every hash moved. E08 T61b (adventure state hash v14, map import v13:
//! the draws when the game is built, the visits' block, the scenario's bans; neither map has an
//! object that draws, nor bans) re-recorded all twelve with their options, their commands
//! unchanged: every hash moved. E08 T62a (game state hash v16: a gift's price and a find's
//! question among the offer kinds, neither map has one) re-recorded all twelve with their options,
//! their commands unchanged: every hash moved. E08 T62b1 (game state hash v17: Pandora's Box's and
//! the Pyramid's questions among the offer kinds, neither map has one) re-recorded all twelve with
//! their options, their commands unchanged: every hash moved. E08 T62b2 (adventure state hash
//! v15: each player's colour and human flag) re-recorded all twelve with their options, their
//! commands and days unchanged: every hash moved. E08 T63a (adventure replay format
//! v7: the answers typed by the decision's kind, `answer offer accept`, `answer level-up first`,
//! `answer close` for a meeting or an army dialog; game state hash v18: the choices and the
//! Universities among the decisions, neither map has one) re-recorded all twelve with their
//! options (the scripted two from their commands in v7's words), their commands unchanged but for
//! their words: every hash moved. E08 T63b (game state hash v19: the rests, GAM-DEC-007, the
//! guard's wait no longer in a decision; a won guards' battle's pickup after the winner's levels)
//! re-recorded all twelve with their options, their commands unchanged: every hash moved. E08
//! T83a (adventure ruleset part v14, adventure state hash v17, map import v15: increment 9's
//! kinds and parameters, an abandoned mine's set; none of the four maps has an increment 9
//! object) re-recorded all thirty-two with their options (the scripted ones from their commands),
//! their commands and days unchanged: every hash moved. E08 T83b1 (adventure ruleset part v15:
//! the flag radius; adventure state hash v18: owners, weekly contents, an abandoned mine's draws,
//! a Shipyard's boat tile; none of the four maps has an increment 9 object) re-recorded all
//! thirty-two from their commands, the random ones also played again with their options to the
//! same commands: every hash moved. E08 T83b2a, T84a and T85b1 re-recorded them as their records in
//! `E08-log.md` say; T85b1's day advance changed the seven duel games of 28 days, recorded again
//! from their seeds (above). E08 T93a (the part's hash) and T93b (map import v16) re-recorded
//! them all from their commands: T93a moved the hashes, T93b the import version alone. E09 T7b1
//! (game state hash v23: the hero pool) re-recorded them all from their commands: only the
//! hashes moved (their maps have no random hero, pick or start that reads a random faction). E08
//! T94b (adventure state hash v20) re-recorded them all from their commands: every hash moved.
//! E09 T8a1 (adventure state hash v21, adventure ruleset part v17, map import v18: the town as a
//! map object) re-recorded all thirty-nine from their commands: only the hashes and the versions
//! moved. E08 T95b (game state hash v25: the hire dialog; replay format v10: its answers; none of
//! the maps holds a dwelling, a random dwelling or a camp) re-recorded all thirty-nine from their
//! commands: only the hashes and the versions moved. E08 T97b1 (map import v19: a dwelling entered
//! from water imported, a tied random dwelling's checks; none of the maps holds either)
//! re-recorded all forty-seven from their commands: only `import_version` moved. E09 T11 (map
//! import v20: a random dwelling tied to a town typed; none of the maps holds one) moved the
//! fifty-five replays' `import_version` alone, which this test confirms.
//!
//! **The fixtures' switch** (E10 T4, decision 26; replay format v32, game state hash v43): the E08
//! fixture maps start their players without a town or with nothing, so the game's end
//! (GAM-END-001 to -005) stops many of their games before the replay's last command. Such a
//! replay is recorded with `--endless` (`h3 adventure run … --endless --script <replay> --record
//! <replay>`; `endless = true` in its `[replay]`): the game runs every check and keeps the days
//! but defeats nobody and never ends, and `verify` builds it so. E10 T4 re-recorded all 130 from
//! their own commands, each first without the flag and, when the end stopped it ("the game is
//! over"), with it: 44 endless, every random-play replay of the E08 maps and the scripted
//! `bonuses-spring-s1`, `bonuses-stables-s1`, `dwellings-camp-s1` and `economy-windmill-s1`;
//! only `format`, `game_state_hash_version`, the checkpoints, the final hash and the new key
//! moved.
//!
//! **Scripted** (E08 T52, increment 6: the random agent manages nothing), on the generated
//! `fixtures/maps/e08-army-12.h3m` (red's Valeska, hero 0, with a full army and twelve artifacts
//! in her backpack; her mate Caitlin, hero 2, east of her with expert Scholar, advanced Wisdom,
//! six spells and Elixir of Life's parts worn; six compliant goblins west of her), recorded with
//! `h3 adventure run --map fixtures/maps/e08-army-12.h3m --seed 1 --checkpoint-every 5 --script
//! <script> --record <replay>`; a replay file is its own script (`--script <replay>` re-records
//! its commands when a hash moves):
//!
//! - `army-meeting-s1`: Valeska steps onto Caitlin: Scholar teaches her the five spells of level 2
//!   at most she lacks (HER-SPL-007), the meeting opens (GAM-MET-001, GAM-DEC-003); her Wood
//!   Elves go into Caitlin's empty slot, three Archers onto Caitlin's by a split, Caitlin's
//!   Pikemen and her Swordsmen swap, she dismisses her Monks (ADV-ARM-001 to -004); Centaur's
//!   Axe goes from her backpack to Caitlin's right hand, the Ring of Vitality to her ring and
//!   back (HER-ART-005); Caitlin assembles Elixir of Life, takes it apart and assembles it again
//!   (HER-ART-006); a formation and a flag are set (ADV-ARM-006); the meeting closes (`decline`)
//!   and Valeska walks on; both players end their turns.
//! - `army-dialog-s1`: Valeska steps onto the goblins, whose offer to join she accepts with no
//!   room: the army dialog opens with the six (ADV-MON-008, GAM-DEC-004); she dismisses her Wood
//!   Elves, takes four goblins by a split from the group into the freed slot and moves her Monks
//!   into the group; closed, the group's two goblins and the Monks are lost; both players end
//!   their turns.
//!
//! **Rewards** (E08 T64a, increment 7), on `fixtures/maps/e08-rewards-36.h3m` (every object class
//! of increment 7, written by `h3_map::writer`; `fixtures/maps/README.md`): red's Orrin (hero 0,
//! a full army), Adela (hero 1, basic Wisdom alone, a Spell Book, 950 experience) and Mephala
//! (hero 2), blue's two heroes. Random play, recorded with `--map
//! fixtures/maps/e08-rewards-36.h3m --seed N --agent-seed N --days 28`: the three of a search
//! over the seeds 1 to 400 (a scratch probe noting the objects each game's moves end on and the
//! decisions it opens, not committed; one game visits 3 to 9 of the 31 classes, every class in
//! some game) whose union meets the most:
//!
//! - `rewards-s162-d28`: a Learning Stone's level-up, the box east of Orrin accepted without room
//!   (its army dialog closed, the wood elves lost, then its experience and level-up), a Witch Hut,
//!   a chest's gold, a meeting, Marletto Tower, a School of Magic paid, a random major and minor
//!   artifact picked up, a guard's battle won, blue's event with guards (its battle won, then its
//!   artifact).
//! - `rewards-s243-d28`: the event east of Mephala, a Star Axis, a Spell Scroll, a Shrine, the
//!   pursuit of the fleeing gnolls with an artifact declined (they leave), the event for everyone
//!   (morale and luck), a Warrior's Tomb searched (its artifact and −3 morale), a School of War
//!   left, the Pyramid declined.
//! - `rewards-s88-d28`: a Scholar, a guard's battle and days later the event it guarded, Adela on
//!   the guarded Learning Stone (the guard's battle, then the stone's level-up; E08 T103d: its own
//!   commands with the battle's three moved before the level-up's answer, decision 279, the game
//!   unchanged from there: random play from the seed now diverges at the stone and meets less), a
//!   School of Magic paid, the University's four purchases, a chest's experience and its level-up,
//!   a Witch Hut.
//!
//! **Scripted** (E08 T64a: the order-dependent paths of increment 7's design note §16), on the same
//! map, recorded with `h3 adventure run --map fixtures/maps/e08-rewards-36.h3m --seed 1
//! --checkpoint-every 5 --script <script> --record <replay>` (the battles' commands from a scratch
//! driver that attacks or shoots when it can, else defends; not committed); each ends with both
//! players' turns:
//!
//! - `rewards-box-dialog-s1`: Orrin opens the box east of him (ADV-PIK-013) with no room: the army
//!   dialog opens with the ten wood elves (GAM-DEC-004); he dismisses his cavaliers and takes the
//!   elves; only once it is closed does the box's experience come, with its level-up (ADV-RWD-001,
//!   GAM-DEC-007, D-39).
//! - `rewards-event-stop-s1`: Mephala's move east stops on red's event (ADV-MOV-011, ADV-OBJ-007),
//!   which fires (500 gold) and is removed; her next move crosses its tile.
//! - `rewards-university-s1`: Mephala reaches the University in two moves (the second past her
//!   first reveal), buys two of its four skills and leaves; the next day she enters again and only
//!   the other two are offered; she buys one (ADV-TCH-007, GAM-DEC-006).
//! - `rewards-guarded-box-s1`: Adela opens the box on (31, 4); its ten pikemen fight at once, she
//!   wins, and her level-up (advanced Wisdom first) comes before the box's spells: Bless and
//!   Prayer, a level-4 spell her Wisdom now allows (GAM-DEC-007, HER-SPL-005).
//! - `rewards-event-guard-s1`: Orrin steps onto the event on (6, 8): the gnolls guarding it fight
//!   first, then the event fires for him (five crystals; `ADV-QUIRK-29`).
//! - `rewards-stone-guard-s1`: Orrin enters the Learning Stone on (3, 8): the gnolls guarding it
//!   fight first; once he wins, its 1 000 experience and level-up (ADV-MON-006, GAM-DEC-007; E08
//!   T103d, decision 279: before it the stone's came first and the gnolls fought once he
//!   answered).
//!
//! **Sea** (E08 T75a, increment 8), on `fixtures/maps/e08-sea-36.h3m` (a strait between two
//! shores, written by `h3_map::writer`; `fixtures/maps/README.md`): red's Sylvia (hero 0, the
//! Admiral's Hat, twenty archangels), Orrin (hero 1), Mephala (hero 2, Angel Wings) and Tyris
//! (hero 3, Boots of Levitation, five angels) on the west; blue's Voy (hero 4, the Necklace, a full
//! backpack) and Fiona (hero 5, the Sea Captain's Hat) on the east and Astral (hero 6, one pikeman)
//! on red's shore; each beside an empty boat but Mephala and Tyris. Random play, recorded with
//! `--map fixtures/maps/e08-sea-36.h3m --seed N --agent-seed N --days 28`: the three of a search
//! over the seeds 1 to 3 000 (a scratch probe noting each game's boardings, landings, pickups,
//! events on water, the battles by their battlefield and a boat leaving; not committed) whose
//! union meets the most:
//!
//! - `sea-s103-d28`: two boardings, a Flotsam and a bottle taken, both events on water (the
//!   guarded one's battle on the deck), a hero battle on land.
//! - `sea-s1503-d28`: a boarding, the Shipwreck Survivor taken, a hero battle on the shore, a
//!   monster's battle on land.
//! - `sea-s2611-d28`: five boardings and three landings, Favorable Winds sailed, a Sea Chest taken,
//!   a battle on the two boats whose beaten hero leaves with its boat, a monster's battle on land.
//!
//! **Scripted** (E08 T75a: increment 8's design note §15's paths), on the same map, recorded with
//! `h3 adventure run --map fixtures/maps/e08-sea-36.h3m --seed 1 --checkpoint-every 5 --script
//! <script> --record <replay>` (the moves from a scratch probe walking each hero to its tile
//! through the explored reachable ones, the battles' commands from the original's battle AI for
//! both sides, E23's `h3_battle_ai::choose`; not committed); each ends with both players' turns:
//!
//! - `sea-board-hat-s1`: Sylvia boards her boat with the Admiral's Hat: her points after the step
//!   become the share of the sea's maximum (1 700 of 2 000 to 3 251 of 3 825), she sails east and
//!   lands on (24, 9), the share back to the land's (ADV-SEA-002, -003; D-41).
//! - `sea-board-s1`: Orrin boards his boat without the Hat: his points become 0; the next day he
//!   sails the strait and lands on (24, 10), his points 0 again (ADV-SEA-002 to -004).
//! - `sea-deck-shore-s1`: Astral boards his boat on red's shore; the next day Tyris attacks him
//!   from the coast: the battle on the deck (GAM-BAT-001, ADV-SEA-006); Astral beaten, his boat
//!   leaves the map with him (`BoatRemoved` after `HeroRemoved`; GAM-BAT-003).
//! - `sea-deck-monster-s1`: Sylvia sails onto the water the pikemen on (16, 4) guard: they attack
//!   her at once, the battle on the deck at their tile (ADV-SEA-005, ADV-MON-005).
//! - `sea-two-boats-s1`: Sylvia sails toward Voy; he boards his boat; the next day she attacks
//!   him from the next water tile: the battle on the two boats; Voy leaves with his boat, she
//!   stays in hers (GAM-BAT-001, -003; ADV-SEA-006).
//! - `sea-landing-guards-s1`: Sylvia sails over Favorable Winds and lands on (24, 16), which the
//!   gnolls on (25, 16) guard: after the landing they fight her on land, at their tile (ADV-SEA-003;
//!   E8-15).
//! - `sea-event-s1`: Sylvia sails onto the event on (14, 7), which fires and ends the move, then
//!   onto the one on (17, 7), whose pikemen fight her on the deck before it fires (ADV-OBJ-007,
//!   ADV-MOV-011).
//! - `sea-flyer-s1`: Mephala flies over the plain water beside the Flotsam on (12, 16) and lands
//!   beside it; no flight ends on or passes its tile (D-46, ADV-PIK-018): a refusal a replay
//!   cannot hold, so `h3-map`'s `sea_map.rs` checks it on the same map.
//!
//! **Economy** (E08 T86a, increment 9), on `fixtures/maps/e08-economy-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`): red's Lord Haart (hero 0, Estates, the Endless
//! Sack of Gold, two Crystal Dragons, ten archangels and twenty pikemen), Rissa (hero 1,
//! Mysticism, a mercury specialist, the Charm of Mana) and Orrin (hero 2) below the Shipyard;
//! blue's Sephinroth (hero 3, a crystal specialist, the Mystic Orb of Mana) and Caitlin (hero 4, a
//! gold specialist, the Endless Purse of Gold); the seven mines (blue's Crystal Cavern owned at
//! load, two guarded by a monster beside their entrance), an abandoned mine, two Lighthouses and a
//! Shipyard on the sea's coast, two of each weekly object, growing and fixed monsters, three timed
//! events. Random play, recorded with `--map fixtures/maps/e08-economy-36.h3m --seed N
//! --agent-seed N --days 60` (two month starts): the three of a search over the seeds 1 to 3 000
//! (a scratch probe noting each game's months, flags, battles by what they were fought for, Leave
//! Guards, boats, weekly visits and the taxes; not committed: 1 916 games have a creature month,
//! 1 252 fight a monster it added, 313 the abandoned mine and 65 win it, 145 build a boat by
//! `BuildBoat`, 59 visit a weekly object emptied that week; none leaves guards in a mine or
//! fights an owned mine's guards, which the scripted ones hold) whose union meets all 28 features
//! counted:
//!
//! - `economy-s792-d60`: a creature month whose added monsters are fought, the Shipyard flagged and
//!   a boat bought at its visit, a later visit refused its offer (`ShipyardBlocked`), a hero
//!   battle, three weekly objects marked, a level-up, a tax floored at 0.
//! - `economy-s935-d60`: a creature month, the abandoned mine fought and won, Leave Guards opened
//!   (closed with nothing left), a weekly object visited again in its week, an added monster
//!   fought.
//! - `economy-s1451-d60`: a Plague month, three mines flagged and one taken from its owner, a
//!   Lighthouse flagged, the Shipyard flagged and boats built by `BuildBoat`, a boarding and a
//!   landing.
//!
//! In each the timed events fire and a mine's guarding monster is fought; the weekly growth moves
//! the monsters.
//!
//! **Scripted** (E08 T86a: increment 9's design note §15's paths), on the same map, recorded with
//! `h3 adventure run --map fixtures/maps/e08-economy-36.h3m --seed 1 --checkpoint-every 5 --script
//! <script> --record <replay>` (the moves and the battles' commands from the sea's scratch probe;
//! not committed); each ends with both players' turns:
//!
//! - `economy-guards-s1`: Haart fights the six gnolls on his way and the next day flags the
//!   neutral sawmill (ADV-OWN-001), steps off and onto it again: Leave Guards opens (ADV-MIN-002,
//!   GAM-DEC-004); he moves his twenty pikemen into its group and closes it, the pikemen the mine's
//!   guards (`GuardsChanged`), and walks away. Blue's Sephinroth visits the mine: its guards are
//!   asked, then fought, red playing them as their owner's side without a hero (GAM-BAT-001);
//!   Sephinroth wins and flags the mine for blue, whose next day's income has its wood; day 3's tax.
//! - `economy-abandoned-s1`: Haart reaches the abandoned mine on day 2 (crystal drawn, 197
//!   troglodytes); asked, he fights them, wins and answers his level-up, and only then is the mine
//!   flagged for red (ADV-MIN-002); day 3's income has its crystal.
//! - `economy-shipyard-s1`: Orrin visits the Shipyard: it is flagged for red and offers a boat
//!   (ADV-SHY-002); accepted, 1 000 gold and 10 wood paid, the boat on its tile (30, 20); Orrin
//!   boards it, the next day sails off, and red builds a second boat by `BuildBoat` without a visit
//!   (ADV-SHY-003); day 3's tax finds no wood left, floored at 0 (GAM-CAL-004).
//! - `economy-windmill-s1`: Rissa visits the Windmill on (9, 6) (three crystals, marked), steps off
//!   and onto it again that day and the next (`ObjectEmpty`), and again on day 8 after the week's
//!   reset (three gems; ADV-WEK-001, ADV-VIS-006); the week's start also pays the Crystal Dragons'
//!   three crystals (GAM-RES-005).
//!
//! **Dwellings** (E08 T96a, increment 10), on `fixtures/maps/e08-dwellings-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`): red's Orrin (hero 0, ten archangels), Valeska
//! (hero 1, five halberdiers) and Thorgrim (hero 2, seven stacks: D-52's full army), blue's Adela
//! (hero 3) and Rion (hero 4); a neutral Guardhouse and Barracks, the Dragon Cliffs (three Green
//! Dragons guard it), red's Golem Factory and blue's Elemental Conflux (class 20, guarded, owned
//! at load); the random dwellings 216 (neutral, the Angel Portal among its outcomes), 217 (red's)
//! and 218 (blue's); two Refugee Camps. Random play, recorded with `--map
//! fixtures/maps/e08-dwellings-36.h3m --seed N --agent-seed N --days 22` (three week starts): the
//! three of a search over the seeds 1 to 3 000 (a scratch probe noting each game's guards'
//! questions and battles, flags, hire questions, free creatures, hire dialogs and purchases by
//! source, camp visits by week, the random dwellings' draws and visits, hero battles and
//! level-ups; not committed: 396 games ask a dwelling's guards, 202 fight them, 52 win and flag
//! the dwelling after, 153 lose with survivors kept; 709 flag an unguarded dwelling; 154 have free
//! creatures join, 57 refused for room; 185 buy at a one-creature dwelling, 180 at a class 20, 112
//! at a camp; 147 draw the Angel Portal and 16 visit it; 119 have a hero battle, one a level-up
//! (1 087); 8 visit a camp again in its week, 15 visit a dwelling refilled after a purchase; none
//! finds a camp deserted) whose union meets 19 of the 22 features counted (free creatures joining,
//! a camp visited again in its week and a refill visited are not in it: the scripted ones hold
//! them):
//!
//! - `dwellings-s765-d22`: Valeska accepts the hire question at red's Golem Factory and buys the
//!   most of its Gold Golems, then of its Iron Golems, the dialog of four creatures open after each
//!   purchase (GAM-DEC-008), then closes it; Thorgrim accepts the Dragon Cliffs' guards' question
//!   and loses to the three Green Dragons, the survivors its guards; the next week Orrin fights
//!   them and wins: the Cliffs flagged for red after the win, their hire question declined.
//! - `dwellings-s2192-d22`: the 216 drawn as the Angel Portal (three Angels guard it), at whose
//!   moved entrance (18, 27) Rion is asked its guards' question and declines; Thorgrim flags the
//!   Guardhouse and accepts its question: its free pikemen find no room in his full army
//!   (`JoinRefused`, D-52); he accepts the Refugee Camp's on (9, 12) and closes its dialog; Orrin
//!   flags the Barracks and buys the most of its swordsmen, the one-creature dialog closing on the
//!   purchase.
//! - `dwellings-s1087-d22`: Valeska flags the Barracks and closes its dialog; Adela buys the most
//!   of the camp's on (14, 31) two Efreet Sultans, the dialog closing on the purchase; Thorgrim
//!   attacks Adela, wins and answers his level-up with the first offer (a hero battle, the only
//!   level-up of the search); the 217 drawn as a Golem Factory.
//!
//! **Scripted** (E08 T96a: increment 10's design note §14's paths), on the same map, recorded with
//! `h3 adventure run --map fixtures/maps/e08-dwellings-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (the moves and the battles' commands from a scratch probe,
//! E23's `h3_battle_ai::choose` for both sides; not committed); each ends with both players'
//! turns. A refusal is a command the game rejects, the state unchanged, so no replay holds one: it
//! shows as the legal set without that `Buy` (the most bounded by the room and the treasury,
//! GAM-DEC-008), the dialog then closed.
//!
//! - `dwellings-guards-s1`: Valeska steps onto the neutral Dragon Cliffs (8, 4): the guards'
//!   question (ADV-DWL-004); accepted, the three Green Dragons fight unowned, played by the system
//!   actor (GAM-BAT-001), and win: Valeska leaves the map (GAM-BAT-003), the three stay its guards
//!   and the Cliffs neutral. Orrin asks the same day and wins with his ten archangels: the Cliffs
//!   flagged for red (ADV-OWN-001; its radius-3 reveal finds nothing new), then the hire question;
//!   accepted, the dialog of one Green Dragon lists no `Buy` (its crystal: red's went to day 1's
//!   event, `CannotPay`) and is closed.
//! - `dwellings-free-s1`: Thorgrim flags the neutral Guardhouse (13, 4) for red (ADV-OWN-001);
//!   accepted, its fourteen pikemen (level 1, the free level) find no room among his seven stacks:
//!   `JoinRefused`, the count kept (ADV-HIR-001, D-52: all of it or none; ADV-ARM-007), and no
//!   dialog (no creature above the free level). He steps off; Valeska visits the red Guardhouse:
//!   no flag, the question, the fourteen join free in her free slot (`CreaturesJoined`, the count
//!   0); Orrin's visit after her finds none (`NoneToRecruit`).
//! - `dwellings-dialog-s1`: Thorgrim at red's Golem Factory (18, 6) (class 20, four creatures, none
//!   free): the dialog lists no `Buy` (no room, `NoRoom`; ADV-HIR-002) and is closed; he steps off.
//!   Orrin's dialog there: the most of the Diamond Golems (two, 1 500 gold; ADV-HIR-002,
//!   GAM-DEC-008), then four of the six Iron Golems, less than the most, the dialog of several open
//!   until he closes it. Valeska flags the neutral Barracks (13, 9) (ADV-OWN-001, ADV-DWL-004): its
//!   dialog of one creature closes after her purchase of two of its four Swordsmen
//!   (`DecisionClosed`).
//! - `dwellings-camp-s1`: Orrin visits the Refugee Camp on (9, 12) (ADV-RFG-001): its question
//!   names its three Gold Golems; he buys two, the dialog of one creature closing; off and on again
//!   the same day he buys the one left; the next day the camp is deserted (`ObjectEmpty`, no
//!   question). Day 8's week step draws its new creature (ADV-RFG-001, ADV-DWL-003: six Ice
//!   Elementals), bought at the most.
//! - `dwellings-random-s1`: blue's Rion reaches the neutral random dwelling 216, built as a
//!   Homestead (ADV-DWL-005), at its drawn entrance (17, 27) left of its anchor (18, 27): flagged
//!   for blue (ADV-OWN-001), the question, its seven Wood Elves bought at the most (ADV-HIR-002).
//!   The next day Orrin visits red's random 217 on (20, 11), built as a second Golem Factory owned
//!   at load: no flag, the dialog, its six Stone Golems bought, the dialog closed.
//!
//! **Towns** (E09 T9a, the town lane's increment 1), on `fixtures/maps/e09-towns-36.h3m` (written
//! by `h3_map::writer`; `fixtures/maps/README.md`): red (Castle) and blue (Stronghold); red's Orrin
//! (hero 0, ten archangels), Valeska (hero 1, five halberdiers), Sorsha (hero 2, eight Rogues), a
//! random hero (hero 3) and the hero its main town generates (hero 6); blue's Yog (hero 4, fifteen
//! Gorgons, moved onto the Tower's entrance: its visitor) and Gurnisson (hero 5); eight towns by
//! `TownId`: red's main Castle with a Capitol, red's random town (random stacks), a neutral Inferno
//! (garrison drawn) and Necropolis (empty), neutral random towns aligned to blue and drawn, blue's
//! Tower (a garrison and Yog) and blue's main Stronghold (a Capitol, empty). Random play, recorded
//! with `--map fixtures/maps/e09-towns-36.h3m --seed N --agent-seed N --days 21`: the three of a
//! search over the seeds 1 to 5 000 (a scratch probe noting each game's captures with and without a
//! battle by each player, sieges against a garrison alone and against a visitor with the merge, won
//! and lost, the Capitol's limit, a hero entering its own town, hero battles, and heroes 3 and 6
//! taking part; not committed: 858 games have red capture a town undefended, 158 blue; 845 win a
//! siege against a garrison alone, 479 lose one; 5 win a siege against a visitor with the merge, 46
//! lose one; 94 limit a Capitol; 1 687 enter an own town; 214 capture the other player's town; 958
//! have a hero battle) whose union meets all twelve features counted:
//!
//! - `towns-s173-d21`: on day 2 Sorsha attacks blue's Tower, Yog defending with the garrison merged
//!   into his army, and loses; on day 12 Valeska enters red's random town; on day 16 Yog besieges
//!   the neutral town aligned to blue, its garrison alone, wins and captures it for blue (E09
//!   T47a2: that siege's battle played again by `h3_battle_ai::choose` for both sides, 11
//!   commands for the 67 recorded, the rest of the commands kept: the guilds' draws at the build
//!   moved the towns' stream, so the garrison's weeks grew it otherwise and it acts first).
//! - `towns-s1702-d21`: on day 7 hero 6 besieges the Tower, its garrison alone after Yog left, and
//!   loses; on day 12 the random hero takes blue's main Stronghold undefended, its Capitol limited
//!   to a City Hall (`TownChanged`: red keeps Haven's); hero battles on days 16 (Gurnisson against
//!   Orrin) and 20 (Yog against Orrin), each won by the defender.
//! - `towns-s3435-d21`: on day 2 Orrin besieges the Tower held by Yog with the garrison merged and
//!   wins: the Tower is red's; on day 11 Gurnisson retakes it undefended; on day 21 he enters
//!   blue's main Stronghold.
//!
//! **Scripted** (E09 T9a: design note `docs/epics/E09-design.md` §18's), on the same map, recorded
//! with `h3 adventure run --map fixtures/maps/e09-towns-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (the moves and the battles' commands from a scratch probe,
//! E23's `h3_battle_ai::choose` for both sides; not committed); each ends with both players'
//! turns. A move stops where the explored area ends, so a day's walk may take several.
//!
//! - `towns-capture-s1`: Valeska walks onto the neutral Necropolis' entrance (12, 18) and captures
//!   it undefended (TWN-CAP-001: `TownCaptured`, the reveal; no battle). Red's next day's gold is
//!   10 000 (`towns-income-s1`'s 9 500 and the Necropolis' Village Hall: a town captured in a day
//!   pays its new owner from the next, TWN-INC-001); she steps off and enters it again, her own.
//! - `towns-siege-s1`: Orrin besieges the neutral Inferno (18, 5), its drawn garrison alone (five
//!   Hell Hounds; TWN-SIE-001): his archangels win before the garrison acts, the town is captured
//!   for red after the battle (TWN-CAP-003), Orrin stays on (17, 6) and enters it the same day.
//! - `towns-visitor-s1`: Sorsha attacks blue's Tower from (28, 11): the garrison merges into Yog's
//!   army before the battle (TWN-SIE-002: `StackChanged` on the garrison's slots and his, the ten
//!   Stone Gargoyles into his slot 1, the thirty Gremlins into his first free slot 2), blue plays
//!   its side and wins; Sorsha leaves the map, the Tower stays blue's.
//! - `towns-capitol-s1`: Sorsha walks south, away from Yog, and captures blue's main Stronghold
//!   (29, 22), its garrison empty, while red holds Haven's Capitol: `TownChanged`, its Capitol
//!   limited to the City Hall (TWN-CAP-002); red's next day's gold 11 500 (the City Hall's 2 000,
//!   not a Capitol's 4 000), blue's 500.
//! - `towns-income-s1`: both players end their turns to day 8: each of the seven day starts pays
//!   red 9 500 gold (Haven's Capitol 4 000 and Grail 5 000, the random town's Village Hall 500),
//!   1 wood and 1 ore (Haven's Resource Silo, the Castle's; TWN-INC-001, -002), blue 4 500 (its
//!   Stronghold's Capitol, its Tower's Village Hall).
//! - `towns-handover-s1` (E10 T6a, GAM-END-008; replay format v33): the host's hand-over in a hot
//!   seat. Red ends its turn; the host hands red over in blue's turn (`system for 0 hand-over`:
//!   `PlayerHandedOver`, the game goes on, blue human); blue ends its turn, red's turn on day 2
//!   (a computer's now: no check at its start) is ended by the host (`system for 0 end-turn`); in
//!   blue's turn the host hands blue over, the last human: the check ends the game for want of a
//!   human (`GameOver`, `NoHumanLeft`, no winner: two teams left), so it does not end with both
//!   players' turns; a further command is refused (`GameOver`).
//! - `towns-takeover-s1` (E12 T9b, GAM-END-009; replay format v38): the host's take-over, the
//!   hand-over's reverse, on Easy with blue a computer. Red ends its turn; in blue's own turn the
//!   host takes blue over (`system for 1 take-over`: `PlayerTakenOver` alone, blue's turn goes on,
//!   its 5 000 gold of a computer's start kept); blue ends its own turn, and days 2 and 3 pay it a
//!   human's 4 500 gold each (its Stronghold's Capitol and Tower's Village Hall: 9 500, then 14 000),
//!   not an Easy computer's 3 375 (GAM-DIF-002).
//!
//! **Teleporters** (E08 T106a, increment 11), on `fixtures/maps/e08-teleporters-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`), on two levels (an underground tile given with its
//! level): red's Orrin (hero 0, ten archangels, 900 experience), Sylvia (hero 1, the Sea Captain's
//! Hat), Sorsha (hero 2, three angels and two stacks of ten pikemen), Edric (hero 3), Lord Haart
//! (hero 4) and Christian (hero 5), blue's Rion (hero 6), Adela (hero 7, five angels) and Cuthbert
//! (hero 8, one pikeman) on the surface, red's Valeska (hero 9) and Tyris (hero 10) and blue's
//! Ingham (hero 11) underground; channel 0's one-way entrance (10, 4) and its exits (16, 18),
//! (12, 30) and (4, 14, 1), channel 1's entrance (20, 5) and its lone exit (5, 28), channel 0's
//! two-way monoliths (10, 9), (16, 12) (four savage gnolls on (17, 12) guard it) and (20, 20, 1),
//! the gates' pairs by their entries, (13, 6) and (7, 21) on both levels, and the unpaired
//! (21, 6, 1), three Whirlpools in the sea (columns 28 to 30 of rows 4 and 5, 16 and 17, 28 and 29)
//! with empty boats on (24, 7), (24, 11) and (24, 27), a neutral Guardhouse (9, 15) and a Windmill
//! visited on (12, 16). Random play, recorded with `--map fixtures/maps/e08-teleporters-36.h3m
//! --seed N --agent-seed N --days 28`: the three of a search over the seeds 1 to 3 000 (a scratch
//! probe noting each game's jumps by channel and kind, the `LeadsNowhere`, the draws without a
//! candidate, the meetings and battles at an exit, the Whirlpools' losses, the guarded monolith's
//! battles and the revisits; not committed: 650 games jump through channel 0's one-way, 562 through
//! channel 1's, 1 347 through a two-way monolith, 1 573 through a gate; 1 885 are told
//! `LeadsNowhere` at a one-way exit, 172 at the unpaired gate; 5 find no candidate; 21 meet at a
//! gate; 8 win an exit's battle and 5 lose one, 2 with the level-up then the jump; 4 fight at a
//! gate's pair; 80 have a Whirlpool's loss past the first slot, 65 a loss of 0, 30 the Hat's jump,
//! none a battle at a Whirlpool's exit; 284 fight the gnolls from the guarded monolith, 275 with
//! the held jump; 846 revisit at 0 points) whose union meets 20 of the 25 features counted (the
//! scripted ones hold the rest):
//!
//! - `teleporters-s1711-d28`: Orrin beats the gnolls beside (16, 12) and jumps to (10, 9), and
//!   back by a revisit; Adela is told `LeadsNowhere` on channel 1's exit (5, 28); Orrin attacks her
//!   there from (20, 5), wins, gains his levels (900 experience) and makes the held jump; revisits
//!   at 0 points of the exits (Orrin on (5, 28), Valeska on (4, 14, 1)), the Guardhouse and the
//!   Windmill.
//! - `teleporters-s2002-d28`: Lord Haart through channel 1, told `LeadsNowhere` on its exit; Sylvia
//!   jumps from (10, 9) to (20, 20, 1) and by a revisit to (16, 12); Lord Haart through the gate
//!   (7, 21) to (7, 21, 1); Adela beats Edric on (10, 19), then from (7, 21) fights Lord Haart on
//!   the gate's pair, wins, gains a level and makes the held jump; Christian through channel 0 to
//!   (4, 14, 1); Adela revisits the Guardhouse.
//! - `teleporters-s2647-d28`: Edric in a boat through four Whirlpools with losses (slot 1 of his
//!   two stacks, then slot 0) and Whirlpools revisited; Cuthbert through a gate; Edric fights the
//!   gnolls from (16, 12), wins and makes the held jump to (10, 9); Valeska fights Cuthbert
//!   underground at (12, 24, 1); Ingham is told `LeadsNowhere` at the unpaired gate (21, 6, 1) and
//!   revisits it.
//!
//! **Scripted** (E08 T106a: increment 11's design note §14's paths), on the same map, recorded with
//! `h3 adventure run --map fixtures/maps/e08-teleporters-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (the moves and the battles' commands from a scratch probe,
//! E23's `h3_battle_ai::choose` for both sides; not committed); each ends with both players' turns.
//! A move stops where the explored area ends, so a walk may take several; a hero meant to arrive at
//! 0 points first steps back and forth to spend them (ADV-MOV-006). Each draw comes from the
//! mover's player's stream, seeded by the game's seed (ADV-TEL-003): on seed 1 red's first
//! Whirlpool draw lands on Cuthbert's tile, as A-37's case needs.
//!
//! - `teleporters-monoliths-s1`: Edric steps onto channel 0's entrance (10, 4): one draw among its
//!   three exits (ADV-TEL-003, ADV-TEL-004), the jump to (12, 30) (ADV-TEL-007); his revisit there
//!   is told `LeadsNowhere`, a one-way exit (ADV-TEL-008). Lord Haart onto the two-way (10, 9): one
//!   draw between the other two, to (20, 20, 1); his revisit draws again, back to (10, 9).
//! - `teleporters-gates-s1`: Valeska onto the gate's entry (13, 6, 1) jumps to its pair (13, 6)
//!   (ADV-TEL-005); Tyris onto (13, 6, 1) meets her on the pair and stays (GAM-MET-001), the
//!   meeting closed; he walks to the unpaired (21, 6, 1), arriving at 0 points: `LeadsNowhere`, and
//!   again by his revisit at 0 points (ADV-TEL-008). Valeska's revisit of (13, 6) takes her back to
//!   the free (13, 6, 1).
//! - `teleporters-exit-battle-s1`: red ends day 1; Rion onto channel 1's lone exit (5, 28):
//!   `LeadsNowhere` (ADV-TEL-004). On day 2 Orrin onto its entrance (20, 5): the one candidate, no
//!   draw, holds Rion, so the battle at the exit, Orrin staying on the entrance (GAM-BAT-004); he
//!   wins, his 670 experience bring level 2, answered with the first offer (GAM-DEC-002), then the
//!   held jump onto (5, 28) (GAM-DEC-007, ADV-TEL-007). Sylvia onto (20, 5): no candidate (Orrin,
//!   her team, on the exit), nothing done or told (ADV-TEL-003), nor by her revisit.
//! - `teleporters-exit-lost-s1`: red ends day 1; Adela onto (5, 28): `LeadsNowhere`. On day 2
//!   Sylvia onto (20, 5): the battle at the exit (GAM-BAT-004), lost to the five angels; Sylvia
//!   leaves the map from the entrance (GAM-BAT-003), Adela takes her Hat and stays on the exit.
//! - `teleporters-guard-s1`: Lord Haart onto the two-way (16, 12), which the four gnolls on
//!   (17, 12) guard: they fight first (ADV-MON-006, decision 279), played by the system actor; he
//!   wins, the gnolls are removed, then the held jump to (20, 20, 1) (GAM-DEC-007, ADV-TEL-004).
//! - `teleporters-whirlpools-s1`: Sorsha and Sylvia board on day 1, Cuthbert too. On day 2 Sorsha
//!   sails onto the Whirlpool's (28, 16), arriving at 0 points: the loss in slot 1, tied with slot
//!   2 by fight value × count (five of its ten pikemen; ADV-TEL-006), then the jump to (30, 5), the
//!   points kept (ADV-TEL-007); her revisit at 0 points: slot 1 again, now the weakest of three
//!   (three of its five), and a new draw, to (28, 29) (ADV-TEL-008). Sylvia onto (28, 5): no loss
//!   (the Sea Captain's Hat), the jump to (29, 16). Cuthbert onto (28, 28): his lone pikeman kept,
//!   a `WhirlpoolLoss` of 0, the jump to (30, 5).
//! - `teleporters-whirlpool-battle-s1`: A-37's case (`ADV-QUIRK-39`): on day 2 Cuthbert jumps from
//!   (28, 28) to (30, 5) and stays there in his boat; on day 3 Sorsha onto (28, 16): her loss, then
//!   red's draw lands on Cuthbert's tile (an enemy's is a candidate, ADV-TEL-003): the battle at
//!   sea, won (GAM-BAT-004); Cuthbert leaves the map with his boat (ADV-SEA-006) and Sorsha arrives
//!   on (30, 5) in hers (GAM-DEC-007).
//! - `teleporters-revisits-s1`: Christian visits the Windmill from (12, 16) (six ore; ADV-WEK-001)
//!   and revisits it: `ObjectEmpty` (ADV-TEL-008, ADV-VIS-006). He reaches the neutral Guardhouse
//!   (9, 15) at 0 points: flagged for red (ADV-OWN-001), its question accepted, its fourteen
//!   pikemen join free (level 1: ADV-HIR-001, no hire dialog); his revisit at 0 points asks the
//!   question again, no flag (ADV-DWL-004), accepted: `NoneToRecruit`.
//!
//! **Garrisons** (E08 T116a, increment 12), on `fixtures/maps/e08-garrisons-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`): SoD, 36 × 36 of grass cut into four quarters by
//! a row of rock (row 17) and a column of it (column 18), every way between two quarters a map
//! garrison, each given by its entrance and its index among the map's objects (a replay's
//! management line names the open exchange's, `m:<slot>`, since format v43): red's (5, 17), m0, with ten pikemen and five archers; blue's
//! (13, 17), m1, with four griffins; a neutral anti-magic one (21, 17), m2, with twenty pikemen
//! and four swordsmen; a neutral empty one (29, 17), m3; red's non-removable vertical one (18, 8),
//! m4, with three griffins; blue's non-removable anti-magic vertical one (18, 26), m5, with three
//! monks and six archers. Red's Orrin (hero 0; eight pikemen, four archers, two griffins) on
//! (5, 16), Ingham (hero 1; ten archangels, 900 experience) on (21, 16), Edric (hero 2; one
//! pikeman) on (13, 16), Sylvia (hero 3; three swordsmen) on (17, 8); blue's Rion (hero 4; five
//! angels, 900 experience) on (5, 18), Adela (hero 5) on (13, 18), Cuthbert (hero 6) on (29, 18),
//! Adelaide (hero 7) on (19, 26). Random play, recorded with `--map
//! fixtures/maps/e08-garrisons-36.h3m --seed N --agent-seed N --days 28`: the three of a search
//! over the seeds 1 to 1 500 (a scratch probe noting each game's battles at the six entrances and
//! their results, the flags, the level-ups and the exchanges after a battle, the exchanges by a
//! revisit and the passages; not committed: 197 games fight at red's garrison, 269 at blue's, 252
//! at the neutral anti-magic one, 31 at red's vertical one, 35 at blue's; the empty one is
//! captured in 212, passed through after its capture in 149, fought at with a hero standing in it
//! in 1; 226 level up after a garrison's battle; random play closes every exchange) whose union
//! meets 27 of the 34 features counted:
//!
//! - `garrisons-s1205-d28`: Adelaide wins red's garrison (5, 17) on day 6, flagged for blue; Ingham
//!   wins the neutral anti-magic one (21, 17) on day 7, level 2, then the flag and the exchange;
//!   Edric loses at blue's (13, 17) on day 25 and leaves the map, the garrison keeping its army;
//!   Rion wins red's vertical one (18, 8) on day 26; exchanges by a revisit; passages through
//!   (5, 17), (13, 17), (18, 8) and (18, 26).
//! - `garrisons-s1468-d28`: Ingham wins blue's garrison (13, 17) on day 10, level 2, and blue's
//!   anti-magic vertical one (18, 26) on day 19; Cuthbert loses at the neutral anti-magic one
//!   (21, 17) on day 14; blue takes the empty one (29, 17) on day 23 and passes through it.
//! - `garrisons-s169-d28`: blue takes the empty garrison (29, 17) on day 10; on day 11 Sylvia
//!   attacks Cuthbert standing in it and wins (GAM-BAT-004); red takes it on day 17, its army
//!   still empty.
//!
//! **Scripted** (E08 T116a: increment 12's design note §16's paths), on the same map, recorded with
//! `h3 adventure run --map fixtures/maps/e08-garrisons-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (the moves from a scratch probe walking each hero with
//! `legal_moves`' paths, the battles' commands from E23's `h3_battle_ai::choose` for both sides;
//! not committed); each ends with both players' turns. A refused exchange command cannot stand in
//! a replay (`Replay::record_commands` stops at it): the one owner rule's refusals are
//! `h3-adventure`'s and `h3-game`'s garrison tests.
//!
//! - `garrisons-exchange-s1`: Orrin onto red's garrison (5, 17): the exchange (ADV-GAR-002,
//!   GAM-DEC-009); his griffins into its empty slot, four of its pikemen split onto his empty slot,
//!   its archers onto his (merged), his pikemen onto its (merged), its griffins back, its pikemen
//!   dismissed (ADV-GAR-003, GAM-MAN-001); closed. Sylvia onto red's non-removable (18, 8): two of
//!   her three swordsmen split into its empty slot, all the one owner rule leaves there (D-61);
//!   closed; her revisit opens the exchange again (ADV-TEL-008).
//! - `garrisons-won-s1`: Ingham onto the neutral anti-magic garrison (21, 17): the battle at once,
//!   no question, against unowned guards, without casts (ADV-GAR-002, ADV-GAR-005); won, level 2
//!   answered with the first offer, then the flag for red and the exchange (GAM-DEC-007): three
//!   archangels into it. Rion onto red's garrison (5, 17): its army defends as red's side, which
//!   red plays outside its turn; won, level 2, the flag for blue (`GarrisonChanged` to both,
//!   ADV-GAR-006), the exchange.
//! - `garrisons-lost-s1`: Edric with one pikeman onto blue's garrison (13, 17): the battle lost to
//!   its four griffins; Edric leaves the map, the garrison keeps its army and its owner.
//! - `garrisons-passage-s1`: Orrin through red's garrison (5, 17) in one move to (5, 20), no visit
//!   (ADV-GAR-004); Cuthbert onto the neutral empty garrison (29, 17): flagged for blue without a
//!   battle, the exchange, one of his creatures into it; Adela through blue's (13, 17) to (13, 14).
//!
//! **Bonuses** (E08 T116a, increment 12), on `fixtures/maps/e08-bonuses-36.h3m` (written by
//! `h3_map::writer`): SoD, 36 × 36 of grass with a strait on columns 24 to 29; in red's half the
//! Stables (8, 4), a Magic Spring (its entrances (4, 10) and (5, 10)), a Fountain of Fortune
//! (14, 3), the Idol of Fortune (17, 6), the Temple (visited on (11, 9)), the Swan Pond (on
//! (17, 12)), the Faerie Ring (on (9, 14)) and the Oasis (on (20, 15), (21, 15)); in blue's half a
//! Magic Spring ((4, 26), (5, 26)), a Fountain of Fortune (14, 32), the Fountain of Youth
//! (10, 22), the Magic Well (17, 24), the Rally Flag (12, 28) and the Watering Hole (on its four
//! tiles (18, 31) to (21, 31)); on the strait the Buoy (27, 3), the Sirens and the Mermaids
//! (visited on (26, 9) and (26, 22) from beside or below), six savage pikemen on the water
//! (27, 14); empty boats on (24, 6) and (24, 28). Red's Orrin (hero 0; twenty pikemen, ten
//! archers, five swordsmen) on (23, 6) by red's boat, Valeska (hero 1) on (8, 5) below the
//! Stables, Edric (hero 2; five Cavaliers, ten pikemen) on (9, 5), Sorsha (hero 3) on (6, 11) and
//! Christian (hero 4) on (3, 11) by the first Spring; blue's Rion (hero 5) on (23, 28) by blue's
//! boat, Adela (hero 6) on (6, 27), Cuthbert (hero 7) on (16, 25). Random play, recorded with
//! `--map fixtures/maps/e08-bonuses-36.h3m --seed N --agent-seed N --days 28`: the three of a
//! search over the seeds 1 to 2 000 (a scratch probe noting each game's kind marks, once-marks by
//! mark and amount and their clears, timed marks, `NothingGained` by type and reason, the Sirens'
//! losses, the Stables' upgrades and the battles at sea; not committed: of the first 600 games 2
//! visit the Mermaids, 3 the Buoy, 6 the Sirens, 34 upgrade at the Stables, 2 fill a hero at a
//! Well)
//! whose union meets every class but the Mermaids (the scripted ones hold the Sirens' paths):
//!
//! - `bonuses-s501-d28`: Christian's Fountain of Youth (day 19), Valeska's Idol (luck, day 15) and
//!   a Fountain of Fortune's −1 (day 16), Rion's Oasis (day 13) and Watering Hole (day 28), Adela's
//!   Temple (day 22), Cuthbert's Swan Pond (day 27); a Spring's fill and an emptied entrance; the
//!   Well at a full hero.
//! - `bonuses-s61-d28`: Rion's Rally Flag (day 10) and Watering Hole (day 17); Edric's Cavaliers
//!   upgraded at the Stables (day 23), the week mark set and dropped; Sorsha at sea: the Buoy (day
//!   22), the Sirens' losses (day 26), then the pikemen at sea won (day 27), both marks cleared.
//! - `bonuses-s348-d28`: on day 4 Orrin's Faerie Ring, Sorsha's Temple and Christian's Idol
//!   (morale on an even day); Cuthbert's Rally Flag (day 7), Valeska's Temple on a week's seventh
//!   day (morale 2, day 14), Edric's Fountain of Fortune's +3 (day 26); marks cleared by battles.
//!
//! **Scripted** (E08 T116a), on the same map, recorded as the garrisons' (`--profile
//! base:strict-fixed` for the strict replay):
//!
//! - `bonuses-sirens-s1`: Orrin boards on day 1; on day 2 he visits the Sirens from (25, 10): each
//!   stack above one creature keeps trunc(count × 0.7), 20, 10 and 5 to 14, 7 and 3 (ADV-BON-008),
//!   the losses' 160 hit points as experience, the mark; again: `NothingGained`, visited. He fights
//!   the pikemen from (26, 13) and wins: the battle's end clears the mark (`ADV-QUIRK-46` on,
//!   GAM-BAT-014), so his visit from (26, 10) loses again, to 9, 4 and 2.
//! - `bonuses-sirens-strict-s1` (`base:strict-fixed`): the same commands; the battle keeps the
//!   mark (`ADV-QUIRK-46` off), so the last visit gives nothing.
//! - `bonuses-spring-s1`: Sorsha onto the first Spring's (5, 10): her spell points to twice her
//!   maximum, 20, the entrance emptied (ADV-BON-007), the kind mark (ADV-BON-009); onto (4, 10):
//!   nothing, full; Christian onto (5, 10): nothing, emptied; onto (4, 10): 20; both players end
//!   their turns to day 8, whose week's step refills both entrances: Edric onto (5, 10): 20.
//! - `bonuses-stables-s1`: Valeska onto the Stables (8, 4): 400 to her points and her maximum, the
//!   week mark (ADV-BON-005, HER-ADV-003), nothing to upgrade; she meets Edric and takes his five
//!   Cavaliers; her revisit upgrades them to Champions, no points (D-63); again: nothing; day 2's
//!   maximum 400 more (the week mark); on day 8 the mark gone, her revisit gives the 400 again.
//!
//! **Banks** (E08 T125b1, increment 13), on `fixtures/maps/e08-banks-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`): SoD, 36 × 36 of grass, dirt on columns 0 to 12,
//! the sea on columns 27 to 35 with an island on columns 29 to 31, rows 13 to 17; the eleven kinds
//! by their entrances: on dirt the Griffin Conservatory (8, 8), the Cyclops Stockpile (3, 14), the
//! Medusa Stores (9, 14) and the Dwarven Treasury (5, 20); on grass the Imp Cache (14, 8), the Naga
//! Bank (15, 14), two Crypts (24, 10) and (24, 20) and the Dragon Fly Hive (20, 15); Dragon Utopia
//! (13, 22) across both; on the water the Shipwreck (27, 15), visited from the coast's (26, 14) to
//! (26, 16) or from the water, and the Derelict Ship (30, 25); an empty boat on (27, 27). Red's
//! Orrin (hero 0; a full army of seven Castle stacks, no Angels, 900 experience) on (8, 9), Valeska
//! (hero 1) on (20, 17), Edric (hero 2; ten swordsmen) on (14, 9), Sylvia (hero 3; ten archangels)
//! on (15, 9), Sorsha (hero 4; twenty-five archangels) on (24, 15), Christian (hero 5; fifteen
//! archangels) on (26, 27), Tyris (hero 6; Angel Wings) on (26, 15); blue's Rion (hero 7) on
//! (19, 20), Adela (hero 8; ten archangels) on (6, 28), Cuthbert (hero 9) on (14, 28). Random play,
//! recorded with `--map fixtures/maps/e08-banks-36.h3m --seed N --agent-seed N --days 28`: the
//! three of a search over the seeds 1 to 1 500 (a scratch probe noting each game's questions and
//! answers by kind, the bank battles and their results, the survivors fought again, the rewards'
//! creatures, army dialogs and artifacts, the looted visits, the once-marks set and cleared, the
//! hints by viewer, the Shipwreck fought from the coast or a boat, the Derelict Ship from a boat, a
//! hero met on an entrance and the steps over the Shipwreck's tiles; not committed: 1 398 games
//! tell a hint, 1 308 fight a bank, 76 its survivors again, 743 tell a level-up after a bank's win,
//! 47 an army dialog, 173 fight the Shipwreck from the coast and 2 from a boat, 3 the Derelict
//! Ship, 128 a Crypt's once-mark and 11 the Shipwreck's, 17 a mark cleared by a battle, 7 a hero
//! battle on an entrance):
//!
//! - `banks-s545-d28`: Edric wins the Imp Cache (day 5), Christian the Cyclops Stockpile (day 7,
//!   two level-ups); Edric wins the first Crypt and searches it again, looted: −1 morale under
//!   mark 15 (day 7; HER-ADV-008); Sylvia wins the Shipwreck from the coast (day 18); Sorsha
//!   searches it looted, −1 under mark 14 (day 22), and her Medusa Stores' battle (day 25, a
//!   level-up) clears it; declined Crypts, the Cyclops Stockpile and the Dragon Fly Hive; looted
//!   attack banks told.
//! - `banks-s161-d28`: Tyris flies over the Shipwreck's two tiles (day 1, no visit); Cuthbert loses
//!   at the Naga Bank and leaves the map (day 2), Sorsha wins its survivors (day 27); Orrin wins
//!   the Medusa Stores (day 3), the Griffin Conservatory (day 10: the level-up, then the army
//!   dialog for its Angel) and Dragon Utopia (day 27: four level-ups, then its four artifacts);
//!   Edric wins the Imp Cache (day 11); the hint to both teams after a battle's end.
//! - `banks-s804-d28`: Sorsha wins the Dragon Fly Hive on day 1, its four Wyverns joining; Cuthbert
//!   attacks her on its entrance, an ordinary battle (ADV-BNK-004, GAM-BAT-001), and leaves the
//!   map; Rion loses at Dragon Utopia (day 7), Valeska at the Dwarven Treasury after three declined
//!   questions there (days 16 and 17).
//!
//! **Scripted** (E08 T125b1: increment 13's design note §17's paths), on the same map, recorded
//! with `h3 adventure run --map fixtures/maps/e08-banks-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (the moves from a scratch probe walking each hero with
//! `legal_moves`' paths, the battles' commands from E23's `h3_battle_ai::choose` for both sides;
//! not committed); each ends with both players' turns. Seed 1 draws the Griffin Conservatory's
//! level 1 (fifty griffins, one stack of them upgraded), the Imp Cache's level 3 (200, one stack
//! Familiars), the Shipwreck's and the Dragon Fly Hive's level 3, the Derelict Ship's level 3.
//!
//! - `banks-declined-s1`: Valeska onto the Dragon Fly Hive (20, 15): red's mark and hint at once
//!   (`ObjectMarked`, `GuardsChanged` to red), its question declined; onto the second Crypt
//!   (24, 20): its question first, declined, no mark (ADV-BNK-003; D-66); off its entrance. Rion
//!   onto the Fly Hive: blue's own mark and hint, declined; onto the Crypt: declined (ADV-BNK-006).
//! - `banks-griffins-s1`: Orrin onto the Griffin Conservatory (8, 8), accepted: the battle at once
//!   against its guards as drawn, unowned, at the bank positions (ADV-BNK-004, BAT-SET-001); won,
//!   the levels 2 and 3 answered first, then the reward: its Angel finds no room, so the army
//!   dialog (ADV-BNK-005, GAM-DEC-007; D-67 corrected); his halberdiers dismissed, the Angel into
//!   their slot, closed.
//! - `banks-lost-s1`: Edric with ten swordsmen onto the Imp Cache (14, 8), accepted: lost, he
//!   leaves the map and the survivors stay (3, 40 and 14 Imps of the five stacks of 40: the
//!   Familiars and a stack of Imps gone), the hint's creature and word changed; Sylvia onto it:
//!   asked again, the battle against the three at the layout's first three positions by their order
//!   (BAT-SET-001, ADV-BNK-005), won, its mercury and gold.
//! - `banks-looted-s1`: Sorsha searches and wins both Crypts (day 1, a level-up), the Shipwreck
//!   from the coast on its deck (day 2: gold and a treasure); the second Crypt looted: −1 morale
//!   under mark 15 (day 2); the first looted: nothing more (day 3); the Shipwreck looted: −1 more
//!   under mark 14 (day 3, −2 in all); the Dragon Fly Hive won (day 4): both marks cleared at the
//!   battle's end, its Wyverns after the level-up; the second Crypt again: −1 (HER-ADV-008).
//! - `banks-sea-s1`: Christian boards the boat (day 1); on day 2 he sails onto the Derelict Ship's
//!   entrance (30, 25), searches it and wins on the deck (ADV-BNK-004): a level-up, then its gold
//!   and treasure.
//! - `banks-flight-s1`: Tyris flies from (26, 15) to the island (29, 15) over the Shipwreck's
//!   entrance and anchor, and back to (26, 16): no visit (ADV-MOV-009, ADV-SEA-002).
//!
//! **Trades** (E08 T135b1, increment 14), on `fixtures/maps/e08-trades-36.h3m` (written by
//! `h3_map::writer`; `fixtures/maps/README.md`): SoD, 36 × 36 of grass, dirt on columns 0 to 11,
//! rough on columns 24 to 35 of rows 0 to 8, snow on columns 24 to 35 of rows 21 to 35; every class
//! of increment 14 twice, by its entrance: in the north the Trading Post (4, 4), the Freelancer's
//! Guild (10, 4), the Altar of Sacrifice (16, 4), the Black Market (22, 4), the rough Trading Post
//! (30, 4), the Hill Fort (4, 10) and the War Machine Factory (16, 10); in the south the Altar
//! (16, 24), the factory (22, 24), the snow Trading Posts (30, 24) and (30, 30), the guild
//! (10, 30), the Hill Fort (16, 30) and the Black Market (22, 30); batch E14-3's bans (seventeen
//! artifacts left to the markets' draw). Red's Orrin (hero 0) on (4, 5), Valeska (hero 1) on
//! (10, 5), Edric (hero 2; 900 experience, the Helm of Chaos and a Spell Book worn, a Skull Helmet
//! carried) on (16, 5), Sylvia (hero 3) on (22, 5), Christian (hero 4; a relic in every position
//! the seventeen take, 64 Clovers of Fortune carried: no room) on (23, 5), Sorsha (hero 5; twenty
//! Pikemen, ten Archers, five Griffins, four Swordsmen, two Cavaliers) on (4, 11), Tyris (hero 6)
//! on (16, 11); blue's Straker (hero 7, a Death Knight; twenty Skeletons, ten Walking Dead, five
//! Wights) on (16, 25), Yog (hero 8, a Barbarian; a Badge of Courage carried) on (17, 25),
//! Gurnisson (hero 9) on (30, 25), Adela (hero 10) on (19, 28); the others their types' own.
//! Random play, recorded with `--map fixtures/maps/e08-trades-36.h3m --seed N --agent-seed N --days
//! 28`: three of a search over the seeds 1 to 1 500 (a scratch probe counting each game's answers
//! by kind, not committed: 549 games trade, 27 304 trades in all, 348 sell, 384 buy, 147 sacrifice
//! artifacts and 135 creatures, 288 upgrade a row and 237 all at a Hill Fort, 354 buy a war
//! machine; 463 steps a game on average, 1 533 at most), together every answer kind in under 460
//! steps each:
//!
//! - `trades-s208-d28`: Edric upgrades a row at the north's Hill Fort, then all (day 4); Orrin sells
//!   four lots at the south's guild and Straker buys three entries at the south's Black Market
//!   (day 15); Edric buys the Ammo Cart at the factory (day 16), declines its question twice, then
//!   buys the Ballista and the First Aid Tent (day 17); Christian sacrifices the Altar's all at the
//!   south's Altar (day 28): 23 places (ten worn, a war machine he starts with among them for 0,
//!   ADV-QUIRK-49; thirteen carried) for 67 000 experience, a level-up after another (decision
//!   390).
//! - `trades-s1257-d28`: 124 trades at the Trading Posts, the rough and the snow ones among them;
//!   Edric sells at the north's guild; Straker upgrades a row at the south's Hill Fort, then all;
//!   Yog sacrifices his Badge of Courage (a level-up, the Altar again), then creatures for 300.
//! - `trades-s1390-d28`: Yog buys four entries at the south's Black Market; Gurnisson sells at the
//!   south's guild; Adela upgrades a row at the south's Hill Fort, then all at a later visit; Sorsha
//!   buys the Ammo Cart at the north's factory; 33 trades.
//!
//! **Scripted** (E08 T135b1: increment 14's design note §18's paths), on the same map, recorded
//! with `h3 adventure run --map fixtures/maps/e08-trades-36.h3m --seed 1 --checkpoint-every 5
//! --script <script> --record <replay>` (each hero one step onto its entrance); each ends with both
//! players' turns. A replay holds no refused command, so the full hero's refused purchase is
//! `h3-map`'s test `the_full_hero_s_purchase_on_the_trades_map_is_refused_changing_nothing`.
//!
//! - `trades-market-s1`: Orrin at the Trading Post (ADV-MKT-003, -004): a lot of wood for 75 gold,
//!   three lots of ore for 225, 1 667 gold for a lot of gems, 2 500 gold to blue (1 : 1); Valeska at
//!   the guild (ADV-MKT-005): one Archer of each of two stacks for 70 gold each; Gurnisson at the
//!   snow Trading Post (class 221, typed as the Trading Post): 833 gold for a lot of wood.
//! - `trades-black-market-s1`: Sylvia at the Black Market buys its first entry, the Bird of
//!   Perception, for 2 500 gold (ADV-MKT-007: paid, given, the entry sold) and steps off; Christian
//!   onto it: its window opens, he has room for none of the entries, he leaves (A-46 fixed: the
//!   refusal is the map's test).
//! - `trades-altar-s1`: Edric (good: the artifacts' screen) sacrifices his Skull Helmet: 1 000
//!   experience, level 2: the Altar closes before the level-up and returns after its answer
//!   (GAM-DEC-012, GAM-DEC-007's `Rest::Visit`); then his Helm of Chaos: 1 500, levels 3 and 4, the
//!   Altar again; he leaves (his Spell Book kept). Straker (evil: the creatures' screen) five
//!   Skeletons, three Walking Dead and a Wight for 85 (ADV-ALT-003); off; Yog (neutral: both) his
//!   Badge of Courage (1 000, level 2, the Altar again), then five Goblins for 25.
//! - `trades-services-s1`: Sorsha at the Hill Fort (ADV-HFT-001, -002): the Archers' row for 125
//!   gold, then all: the Pikemen free (level 1), the Griffins 100, the Swordsmen 300, the Cavaliers
//!   400; Tyris at the factory (ADV-WMF-001): its question accepted, the Ballista (2 500), the First
//!   Aid Tent (750) and the Ammo Cart (1 000) bought, closed.
//!
//! **Spells** (E08 T144b, increment 15: the design note `docs/epics/E08-design.md` §17), on
//! `fixtures/maps/e08-spells-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`):
//! SoD, 36 × 36 of grass, the sea on columns 14 to 27 (in the south, rows 29 to 35, on columns 14
//! to 17 only), an island on rows 9 to 13 (grass on columns 17 to 19, rock on 20 and 21); four
//! empty boats (16, 2), (18, 5), (22, 4) and (25, 26); 3 × 3 Lucid Pools under (13, 5), Magic
//! Clouds under (13, 11), Magic Plains under (13, 33), Cursed Ground on the coast at (11, 20) to
//! (13, 22); two Prisons (entrances (32, 20) and (32, 24); the first's prisoner a Death Knight with
//! 5 000 experience and twelve Pikemen) and the Market of Time (32, 28). Red's six heroes, each
//! with five Angels, a Spell Book, the five adventure spells and knowledge 8: the boatwright (hero
//! 0) on (13, 5), the novice (hero 1) on (13, 18), the flyer (hero 2) on (13, 11), the door's
//! caster (hero 3, Advanced Air Magic) on (8, 26), the water walker (hero 4) on (13, 33), the
//! watcher (hero 5) on (30, 11); blue's seven with ten Pikemen each: below the Prisons (heroes 6
//! and 7) and the Market of Time (hero 8), and four on the east shore. Red sees the island's west
//! two columns, not its third nor the rock.
//!
//! Random play, recorded with `--map fixtures/maps/e08-spells-36.h3m --seed N --agent-seed N
//! --days 28` (`--profile base:strict-fixed` for the strict one): three of a search over the seeds
//! 1 to 500 in each profile (a scratch probe counting each game's casts by spell and outcome, the
//! boats' events and the prisons', not committed: every game casts each of the five spells; under
//! `faithful` 36 games find a Prison full, 57 make a boat, 181 summon with no boat left; under
//! `strict-fixed` 43, 0 and 0, its hidden scuttles failing):
//!
//! - `spells-s415-d28`: 45 casts (17 Water Walks, 10 doors, 3 of them failing on a wrong kind),
//!   a summon with no boat left (ADV-SPL-003), a boarding, a prisoner freed and the other Prison
//!   full, two battles.
//! - `spells-s439-d28`: a boat made at Expert after every empty one was sunk, a summon with no boat
//!   left, a prisoner freed and the other Prison full.
//! - `spells-s188-strict-d28` (`strict-fixed`): 16 Scuttle Boats, 14 failing on a hidden tile
//!   without a boat (§11.3), three boardings, a prisoner freed and the other Prison full.
//!
//! **Scripted** (E08 T144b: §17's paths), on the same map, recorded with `h3 adventure run --map
//! fixtures/maps/e08-spells-36.h3m --seed 1 --checkpoint-every 5 --script <script> --record
//! <replay>` (`--seed 2` for the chance's, `--profile base:strict-fixed` for the strict ones). A
//! replay holds no refused command: the refusals are `h3-map`'s tests on the map
//! (`spells_map.rs`).
//!
//! - `spells-boats-s1`: the boatwright on the Lucid Pools (water at Expert: the chances 100) summons
//!   the boat (18, 5) to (14, 4) (`ADV-QUIRK-53` on: the least |dx| + |dy|), sinks the hidden boat
//!   (22, 4) (a hidden empty boat a target, §11.3) and the summoned one, summons (16, 2) and sinks
//!   it, summons the far (25, 26) and sinks it, then makes a boat (none left; ADV-SPL-003, -004),
//!   boards it and casts Water Walk in it (A-49, `ADV-QUIRK-57`: accepted at sea, off the pools at
//!   None); the novice's summon fails on its chance.
//! - `spells-boats-strict-s1` (`strict-fixed`): the boatwright summons (16, 2) (`ADV-QUIRK-53` off:
//!   the least dx² + dy²), sinks the boat on the hidden (22, 4) and fails, charged, on the hidden
//!   (21, 8) without one (§11.3: every hidden tile of the window a target, revealed).
//! - `spells-chance-s2`: the novice at None (the chances 50): a summon fails, the next brings the
//!   boat (18, 5) to (14, 17); two scuttles of it fail, the third sinks it; on the Cursed Ground at
//!   (13, 21) a summon (level 1) brings (25, 26) to (14, 20).
//! - `spells-fly-s1`: the flyer on the Magic Clouds (air at Expert: Fly 3) flies to the east shore
//!   (28, 11) around the hidden rock (`ADV-QUIRK-15` on: the reach reads the hidden truth); the new
//!   day clears Fly (ADV-SPL-002).
//! - `spells-fly-strict-s1` (`strict-fixed`): the same flight planned straight over the hidden rock
//!   (assumed flyable) stops on the island's (18, 11), charged five steps (§11.1, decision 407);
//!   flown again around the rock it revealed; the new day clears Fly.
//! - `spells-door-s1`: the door's caster (Advanced: three casts, 300 points each) aims at the
//!   explored water (14, 28): the wrong kind fails, charged (`ADV-QUIRK-55` on); then the hidden
//!   free (0, 20) (§11.2: the hidden truth) and the explored (4, 23).
//! - `spells-door-strict-s1` (`strict-fixed`): the hidden water (17, 29) fails, charged and revealed;
//!   then the hidden (0, 20) and the explored (4, 23).
//! - `spells-water-walk-s1`: the water walker on the Magic Plains (every school at Expert: Water
//!   Walk 3) crosses the south's strait to (18, 33).
//! - `spells-prison-s1`: blue's hero 6 frees the first Prison's prisoner on its entrance (blue's
//!   eighth on the map; ADV-PRI-002), hero 7 finds the second full (nothing changes), hero 8 steps
//!   onto the Market of Time (ADV-OBJ-008: a step's price, nothing more).
//!
//! **Builds** (E09 T19a, the town lane's increment 2: design note `docs/epics/E09-design.md`
//! §32's), on `fixtures/maps/e09-builds-36.h3m` (written by `h3_map::writer`;
//! `fixtures/maps/README.md`): red (Castle) and blue (Conflux); red's Orrin (hero 0, ten pikemen) on
//! (4, 20) and blue's Yog (hero 1, five Gorgons) on (14, 14); four towns by `TownId`: red's main Castle "Harbour" by the
//! sea (its boat tile water; a Fort and a Tavern; red's events: a day-1 build of the Marketplace
//! and the Blacksmith, 3 wood, 3 ore and 1 000 gold every day, 5 000 gold every week, creatures on
//! day 3), red's Castle "Keep" inland (the Capitol's requirements, an upgraded dwelling, an empty
//! garrison; red's day-1 event of the Shipyard, skipped for want of water, and the Resource Silo;
//! blue's every-day 500 gold), blue's main Conflux "Nexus" (a Capitol, the Altar of Water
//! forbidden) and blue's Tower "Spire" (the Capitol's requirements; blue's day-2 event of the
//! Capitol); since E09 T29a (increment 3's gates) red's Dungeon "Pit" (a Fort, the Warren and its
//! horde, the Portal of Summoning, the Grail's Guardian of Earth), the neutral Rampart "Grove" (a
//! Fort, two dwellings, six Centaurs), red's Valeska (hero 2, four pikemen) on (3, 10) and red's
//! Guardhouse owned at the start (the Portal's Pikemen); the six replays below re-recorded then
//! from their commands (only hash lines moved). Scripted, recorded with `h3 adventure run --map
//! fixtures/maps/e09-builds-36.h3m --seed 1 --checkpoint-every N --script <script> --record
//! <replay>` (N 3, 1 and 2 in the order below: a checkpoint a day, a command, a day; T29a's three
//! 2, 1 and 2); a replay holds no refused command, so each refusal of a build is `h3-map`'s test
//! `each_refused_build_on_the_builds_map_changes_nothing` (the Capitol refused while another
//! stands among them):
//!
//! - `builds-week-s1`: one build a day in the Harbour for a week (TWN-BLD-001, the mark
//!   TWN-BLD-004): the Shipyard (its water; the day-1 event's Marketplace and Blacksmith left the
//!   day's build free, TWN-EVT-003), the Lighthouse (the Shipyard's), the Resource Silo (the
//!   event's Marketplace), the Mage Guild's first level, the Town Hall (the Tavern), the City Hall
//!   (the Town Hall, the Blacksmith, the guild and the Marketplace), the Citadel (the Fort); each
//!   day's every-day gift, the weekly one again on day 8.
//! - `builds-capture-s1`: red builds the Keep's Capitol on day 1 (red holds none); Yog walks to
//!   (9, 13), where blue's explored area ends, then onto the Keep's entrance (8, 12) and takes it
//!   undefended (TWN-CAP-001): its mark kept (both players human, TWN-BLD-004), its Capitol limited
//!   to the City Hall (blue holds the Nexus', TWN-CAP-002). On day 2 the Keep's event of blue's
//!   fires for its new owner (TWN-EVT-001) and blue builds the Mage Guild's second level there.
//! - `builds-events-s1`: both players end their turns to day 8: red's day-1 events fire as the
//!   game is built (the Harbour's Marketplace and Blacksmith, the Keep's Resource Silo without the
//!   Shipyard; 3 wood, 3 ore and 6 000 gold), the every-day gift each day, the creatures on day 3
//!   (no dwelling stands, so they are lost, TWN-EVT-004), the weekly gift on day 8;
//!   the Spire's Capitol on day 2 beside the Nexus' (T-8, TWN-EVT-003), so that blue's halls pay
//!   8 000 gold a day from day 3; the Keep's event of blue's never fires (red's town).
//! - `builds-month-s1` (E09 T29a; design note §47's growth through a month): red builds the
//!   Keep's horde (the Upg. Griffin Bastion, no first creatures, TWN-GRO-005) on day 1, then both
//!   players end their turns to day 29: four weeks of growth (TWN-GRO-001, -003: the Keep's Castle
//!   and its horde, red's Guardhouse counting at the Pikemen, the Pit's horde and Grail: its
//!   Troglodytes 14, 45, 76, 107), week 3 a creature's (not one of the towns'), the Grove's
//!   garrison week (TWN-GRO-006: Dwarves in week 2, Centaurs in week 3, Dwarves again in week 5,
//!   each taken from its level's count) and its halved growth, the Pit's Portal drawn each week
//!   (TWN-GRO-007), and month 2 a Plague (TWN-GRO-004: each count less its growth, halved; the
//!   Grove's less its full growth, `TWN-QUIRK-9`).
//! - `builds-rows-s1` (E09 T29a; design note §55's recruitment and rows): on day 1 Orrin visits
//!   the Keep and red buys three Royal Griffins and four Griffins from the Upg. Griffin Tower's one
//!   count into the town's garrison (TWN-REC-001), Orrin enters it, absorbing them (TWN-ROW-002),
//!   red buys the Pit's Portal's fourteen Pikemen (TWN-REC-002) and Valeska walks near; a week in
//!   the garrison (TWN-ROW-005); on day 8 Orrin leaves with his full points and walks off
//!   (TWN-ROW-003), Valeska visits and enters, Orrin comes back and the two swap (TWN-ROW-004).
//! - `builds-siege-s1` (E09 T29a; design note §54): Orrin enters the Keep's garrison and Valeska
//!   stands on its entrance; on blue's day 1 Yog attacks her there, beside the garrison hero a
//!   battle outside the town (row 1, GAM-BAT-001: no walls), wins and she leaves the map; then he
//!   besieges Orrin alone (row 3, TWN-SIE-001: the walls), wins, answers his level-up, and the
//!   Keep is captured (TWN-CAP-003). Each battle's commands are `h3_sim::bots::aggressor`'s for
//!   the side to act (a scratch generator, not committed).
//!
//! Random play with builds (E09 T19c1, the env's action encoding v9: the random agent draws each
//! listed build), recorded with `--map fixtures/maps/e09-builds-36.h3m --seed N --agent-seed N
//! --days 14 --checkpoint-every 10`: three of a search over the seeds 1 to 399 (a scratch probe
//! counting each game's builds by command and by event, Capitols, town events fired, captures,
//! boats and sieges; not committed: every game builds in all four towns, 25 to 34 times, the
//! Spire's day-2 Capitol by its event; 7 capture a town, none builds a boat or opens a siege),
//! each with red's Keep's Capitol by command and blue's capture of the Keep undefended
//! (TWN-CAP-001, its Capitol limited, TWN-CAP-002), every town building on most days (one build a
//! town a day, TWN-BLD-004), the town events' gifts each day:
//!
//! - `builds-s262-d14` (32 builds): the Harbour's Shipyard on day 2 and its Lighthouse on day 5;
//!   the Keep's Capitol on day 2; on day 5 red builds in the Keep and blue takes it the same day (a
//!   town built in today, its mark kept), then builds there from day 6; red, holding no Capitol
//!   then, builds the Harbour's on day 10.
//! - `builds-s271-d14` (26 builds): the Keep's Capitol on day 3; on day 9 red builds in the Keep
//!   and blue takes it the same day; blue builds there on day 14; the Harbour's Shipyard on day 7.
//! - `builds-s290-d14` (29 builds): the Keep's Capitol on day 6, blue takes the Keep on day 10, the
//!   Harbour's Shipyard on day 11 and red's second Capitol, the Harbour's, on day 13.
//!
//! The taverns map (E09 T40b, decision 159; the town epic's design note §78), `fixtures/maps/
//! e09-taverns-36.h3m`: red (Castle) and blue (Rampart), red's main Castle "Bastion" with its
//! Tavern and the Brotherhood of the Sword, blue's main Rampart "Glade" with its Tavern, a map
//! Tavern, a Den of Thieves, forty Stone Golems, red's five heroes with five Royal Griffins each
//! (Orrin 0 beside the golems, Valeska 2 below the map Tavern's tile with the Charm of Mana,
//! Sorsha 3 and Cuthbert 4 either side of blue's Mephala 1, Edric 6 beside blue's Ufretin 5),
//! blue's Ryland 7 below the Den; the map allows six hero types besides the placed ones, so the
//! taverns' four slots leave two free at the start. Scripted, each with `h3-map`'s test of its
//! name in `taverns_map.rs` that plays its commands and checks what it shows, recorded with `h3
//! adventure run --map fixtures/maps/e09-taverns-36.h3m --seed 1 --checkpoint-every N --script
//! <script> --record <replay>` (N 4 for the weeks, 2 for the dismissal, else 1):
//!
//! - `taverns-weeks-s1`: 28 days of turn ends: the start's fill and four weeks' (TWN-TAV-001,
//!   -002), slot 0 of the player's faction's classes, none twice.
//! - `taverns-hires-s1`: the Bastion's hire of slot 0 and its replacement (TWN-TAV-003, -004);
//!   Valeska's visit of the map Tavern, its hire of slot 1 onto the Tavern's tile and the slot's
//!   replacement (GAM-DEC-010); blue's hire, its slot left empty (no type free); on day 2 the hired
//!   hero walks off the Tavern's tile and Valeska's second visit is closed.
//! - `taverns-retreats-s1`: Orrin's retreat from the golems in red's turn, back into red's tavern
//!   at once with one creature (TWN-TAV-006, TD-19), the mark cleared at the turn's end; Sorsha's
//!   retreat from Mephala in blue's day-6 turn, Cuthbert's in blue's day-7 turn, kept through day
//!   8's release (TD-18).
//! - `taverns-surrenders-s1`: Edric's surrender to Ufretin in red's turn, Sorsha's to Mephala in
//!   blue's, each paying 600 gold and back with its army (BAT-FLE-002, TWN-TAV-006); on day 2 the
//!   Bastion hires Sorsha back with her Royal Griffins.
//! - `taverns-dismiss-s1`: Valeska dismissed on day 1 (GAM-MAN-003), her type drawn again into
//!   red's tavern by week 2's fill and hired back on day 8 with the Charm (T-14).
//! - `taverns-den-s1`: Ryland enters the Den of Thieves: the Thieves' Guild at everything
//!   (TWN-TAV-009, `ThievesGuildSeen` and its parts).
//!
//! The guild map (E09 T50, the town epic's design note §97), `fixtures/maps/e09-guild-36.h3m`:
//! red's main Tower "Athenaeum" (Mage Guild 4, a Tavern; it requires Bless, Town Portal and
//! Shield and bans Shield and Magic Arrow) generating red's starting hero 5, red's Dungeon "Abyss"
//! (Mage Guild 1, the Mana Vortex) with the Warlock Geon 0 on its entrance and the Overlord Lorelei
//! 1 beside it, red's Conflux "Prism" (Mage Guild 1, the Aurora Borealis; it bans Magic Arrow and
//! Lightning Bolt) with the Wizard Serena 2 and the Knight Valeska 3 (no spell book) beside it,
//! blue's main Necropolis "Crypt" (Mage Guild 1) generating blue's starting hero 6, blue's Sorsha 4
//! with one Pikeman beside the Abyss; the scenario bans Haste. Scripted, each with `h3-map`'s test
//! of its name in `guild_map.rs` that plays its commands and checks what it shows, recorded as the
//! taverns' (N 2 for the Vortex, else 1):
//!
//! - `guild-start-s1`: the starting heroes learned their main towns' guild spells at the build
//!   (TD-10, TWN-GLD-005), Geon on the Abyss' entrance nothing; day 2's start teaches nothing.
//! - `guild-visit-s1`: Serena's step into the Prism teaches her the Aurora set at levels 1 to 3,
//!   Haste among them (TWN-GLD-004, TWN-QUIRK-14).
//! - `guild-builds-s1`: the Athenaeum's Library built with red's starting hero visiting (the
//!   spares shown and learned, TWN-GLD-003); the Abyss' Mage Guild 2 with Geon visiting (levels 1
//!   and 2 learned, then the Vortex's points, TWN-GLD-009).
//! - `guild-hire-s1`: red's starting hero steps off; the Athenaeum's hire of slot 0 learns the
//!   guild's spells after the hire's events.
//! - `guild-book-s1`: Valeska steps into the Prism (nothing learned) and is bought a spell book,
//!   then learns the Aurora set's levels 1 and 2 (TWN-GLD-007).
//! - `guild-vortex-s1`: Geon enters the Abyss' garrison; its opening gives him the Vortex
//!   (TWN-GLD-006) and its spells; Lorelei's visit after it nothing; the nights to day 8 keep
//!   Geon's points (TWN-GLD-008); day 8's flag, the opening passes over Geon to Lorelei, a second
//!   opening changes nothing.
//! - `guild-siege-s1`: Sorsha attacks the Abyss; Geon casts Magic Arrow and wins: the siege's end
//!   teaches him its spells, the Vortex kept; the night refills his points (TWN-GLD-008).
//!
//! The town trades map (E09 T60c, decision 232; the town epic's design note §117), `fixtures/maps/
//! e09-trades-36.h3m`: red's Tower "Emporium" 0 (the Marketplace, the Artifact Merchants) with
//! the Alchemist 0 on its entrance and the Wizard 1 beside it (every body position worn, the
//! fifth misc position's Crest of Valor among them, the Ballista, the spell book, a full
//! backpack), red's Stronghold "Warcamp" 1 (the Blacksmith, the Marketplace, the Freelancer's
//! Guild, the Ballista Yard) with the Barbarian 2 (Goblins, Wolf Riders), red's Necropolis
//! "Ossuary" 2 (a Shipyard, the Cursed Temple, the Skeleton Transformer; twelve Zombies) with the
//! Necromancer 3 (Green Dragons, an Azure Dragon, Pikemen, Bone Dragons, Skeletons) and the
//! Knight 4 on the coast beside its boat spot, red's Conflux "Lyceum" 3 (the Marketplace, Mage
//! Guild 1, the Magic University) with the Planeswalker 5; blue's Dungeon "Bazaar" 4 (the
//! Marketplace, the merchants) with the Warlock 6 and blue's Castle "Mart" 5 (a Marketplace): red
//! trades at three Marketplaces, blue at two. Scripted, each with `h3-map`'s test of its name in
//! `town_trades_map.rs` that plays its commands and checks what it shows, recorded with `h3
//! adventure run --map fixtures/maps/e09-trades-36.h3m --seed 1 --checkpoint-every N --script
//! <script> --record <replay>` (N 4 for the month, else 1):
//!
//! - `town-trades-market-s1`: the Emporium's window at red's three (five wood traded, 1 000 gold
//!   transferred to blue), the Warcamp's (ten Goblins sold to the Freelancer's Guild), blue's at
//!   the Bazaar at its two (D-70: two ore for 74 gold) (TWN-MKT-001 to -003).
//! - `town-trades-sale-s1`: the Wizard onto the Emporium's entrance; the Crest of Valor sold from
//!   the fifth misc position (T-22 fixed), a backpack artifact sold for a gem, then the stock's
//!   first entry bought into the room freed (TWN-MKT-005, TWN-MKT-004).
//! - `town-trades-stock-s1`: red buys entry 0, blue's window shows it empty and blue buys entry 1;
//!   red's window on day 2 shows both empty (TWN-MKT-004).
//! - `town-trades-month-s1`: entry 0 bought on day 1 stays empty to day 28; day 29 draws the seven
//!   anew and red buys entry 0 again (TWN-STK-002).
//! - `town-trades-smith-s1`: the Warcamp's Ammo Cart and Ballista bought (TWN-SMT-001).
//! - `town-trades-boat-s1`: the Ossuary's boat launched, the Knight boards it; on day 2 he sails
//!   off and a second boat is launched on the spot (TWN-SHY-001, `TWN-QUIRK-19`).
//! - `town-trades-university-s1`: the Lyceum's University teaches Fire and Air Magic in one visit
//!   (TWN-UNI-001).
//! - `town-trades-transformer-s1`: the Necromancer's dragons to Bone Dragons, his Pikemen and Bone
//!   Dragons to Skeletons, the garrison's Zombies to Skeletons (TWN-TRF-001).
//!
//! The hero buildings map (E09 T71c, decisions 268, 269; the town epic's design note §136),
//! `fixtures/maps/e09-heroes-36.h3m`: red's Tower "Athenaeum" 0 (the Wall of Knowledge) with the
//! Alchemist 0 beside its entrance, Stronghold "Valhalla" 1 (the Hall of Valhalla) with the
//! Barbarian 1, Inferno "Pyre" 2 (Mage Guild 1) with the Demoniac 2, Dungeon "Scholarium" 3 (a
//! Tavern, the Battle Scholar Academy), Castle "Paddock" 4 (the Stables) with the Knight 3 beside
//! it, Rampart "Vault" 5 (the Treasury, the Mystic Pond, the upgraded Centaur Stables; Centaurs and
//! Dwarves) with the Ranger 4 (Centaurs, Pikemen), Necropolis "Gloom" 8 and Castle "Harbour" 9 (a
//! Shipyard) with the Knight 5 on the lake's coast beside a boat; the neutral Rampart "Spring" 6
//! (a Pond); blue's Fortress "Warren" 7 (the Cage of Warlords) with the Beastmaster 6, the Witch 7
//! south-east of Gloom and the Beastmaster 8 on the coast beside a boat. Scripted, each with
//! `h3-map`'s test in `town_heroes_map.rs` that plays its commands and checks what it shows,
//! recorded with `h3 adventure run --map fixtures/maps/e09-heroes-36.h3m --seed 1
//! --checkpoint-every 1 --script <script> --record <replay>`:
//!
//! - `town-heroes-gains-s1`: the buildings visited once at each trigger: the Wall of Knowledge at
//!   the visit's end, once (a second visit finds the mark), the Hall of Valhalla at the opening,
//!   the Order of Fire at its build, the Academy at a hire (its level-up answered), blue's Cage of
//!   Warlords at its opening (TWN-ONC-001).
//! - `town-heroes-week-s1`: the Paddock's Stables at the visit's end, once a week, raising each
//!   turn's start to day 7; day 8 the Vault's Treasury (a tenth of the gold before the income) and
//!   both Ponds drawn, the Vault's paid to red (TWN-STB-001, TWN-TRS-001, TWN-PND-001).
//! - `town-heroes-lighthouse-s1`: the Harbour's Lighthouse built with red's Knight already at sea;
//!   blue's Beastmaster boards with it counted (`faithful`, `TWN-QUIRK-24`); both start day 2's
//!   turns at sea with it (TWN-LHT-001).
//! - `town-heroes-cover-s1`: Gloom's Cover of Darkness built on day 1; the Witch walks ten tiles
//!   east; day 2 hides from blue the disc's tiles of its first sight (`TilesHidden`, the reveal's
//!   lost parts), day 3 nothing more (TWN-COV-001).
//! - `town-heroes-upgrade-s1`: the Vault's Centaurs upgraded to Centaur Captains in its garrison and
//!   in the Ranger's army (TWN-UPG-001).
//!
//! **Travel and the Grail** (E09 T84; the town epic's design note §156, increment 8), on
//! `fixtures/maps/e09-travel-36.h3m`: red's Castle "Keep" 0 and Rampart "Grove" 1 (the Spirit
//! Guardian) at the same distance from the Wizard 0 (Town Portal, Basic Earth Magic), red's
//! Infernos "Pyre" 2 and "Ember" 3 with the Castle Gate (Ember with Mage Guild 1, the Demoniac 2
//! Pyre's visitor), blue's Fortress "Warren" 4; red's Wizard 1 (Town Portal, Expert Earth Magic),
//! the Rangers 3 and 4 either side of the first of three Obelisks and blue's Beastmaster 7 below
//! it, red's Knight 5 below the Grail (its object's tile, radius 0), red's Barbarian 6 carrying a
//! Grail beside thirty Gnolls. Scripted, each with `h3-map`'s test in `travel_map.rs` that plays
//! its commands and checks what it shows, recorded with `h3 adventure run --map
//! fixtures/maps/e09-travel-36.h3m --seed 1 --checkpoint-every 1 --script <script> --record
//! <replay>`:
//!
//! - `travel-portal-s1`: the Wizard 0's Town Portal without a target to Keep, the first in town
//!   order of its two nearest towns, for 300 points (a next cast there refused: occupied); the
//!   Wizard 1's at Expert to Grove, not its nearest town, for 200 (TWN-TPT-001 to -003).
//! - `travel-gate-s1`: Pyre's visitor through the Castle Gate to Ember, free, learning the guild's
//!   first level, and back (TWN-CGT-001).
//! - `travel-obelisks-s1`: the Ranger 3's first visit of the first Obelisk, the Ranger 4's repeat
//!   and its first visit of the second, red's count 2 of 3; blue's first visit of the first, its
//!   count 1 (TWN-OBL-001, TWN-VEW-007).
//! - `travel-grail-s1`: the Knight onto the Grail's tile on day 1, its dig on day 2 finds it (red
//!   the finder), on day 3 into Keep, whose hall builds the Colossus (building 21) with it: +2
//!   morale in every red hero's facts beside Grove's +2 luck (TWN-DIG-001, TWN-GRB-001, -002).
//! - `travel-grail-lost-s1`: the Barbarian attacks the Gnolls and retreats: its Grail leaves the
//!   game (TWN-GRB-003).
//!
//! **Teams** (E10 T6b; increment 1's design note `E10-design.md` §17), on
//! `fixtures/maps/e10-teams-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`): Red
//! and Blue allied humans holding a town each, Tan the computer's with a hero and no town.
//!
//! - `teams-conquest-s1`: Red's Orrin steps toward Blue's Adela and meets her (GAM-TEM-003), gives
//!   her his Halberdiers into her empty slot 1, closes the meeting and walks south over tiles
//!   neither had explored, which Blue's view gains too (GAM-TEM-002); then every player ends its
//!   turns to day 8: Tan's days set at Red's first End Turn, run out at its seventh, and Red's
//!   day-8 turn start (a human's check) defeats it (`DaysOut`), which leaves one team with its
//!   humans: the conquest (`GameOver`, `Conquest`, the winner team 0; GAM-END-002, -004). The
//!   end's no-human case is `towns-handover-s1`'s (the host's hand-over of the last human) and the
//!   shipped maps' below (the last human's defeat).
//!
//! **Goals** (E10 T10b1a, T10b1b, T10b2; increment 2's design note `E10-design.md` §26 to §31,
//! §35), on the goal maps `fixtures/maps/e10-goal-*-36.h3m` and `e10-loss-*-36.h3m` (one map written by
//! `h3_map::writer` with a scenario condition each; `fixtures/maps/README.md`): Red human with a
//! Castle and Orrin, Blue the computer's with a Rampart and Adela. Each replay ends by its
//! condition (`GameOver` the last event, the winner Red's team for a goal, none for a loss):
//!
//! - `goal-artifact-s1`: Orrin carries the Centaur's Axe; Red's first End Turn meets the goal
//!   (GAM-VIC-004, the turn's end's test).
//! - `goal-creatures-s1`: Orrin's ten Archangels and the Castle's five garrison ones make the
//!   fifteen at Red's first End Turn (GAM-VIC-005).
//! - `goal-resources-s1`: 20 001 gold, one more than the start; Red's and Blue's End Turns, Red's
//!   day-2 turn start after its income meets it (GAM-VIC-006, a human's turn start's test).
//! - `goal-upgrade-s1`: Red builds its Castle's Town Hall beside its Fort: the build meets the
//!   goal (GAM-VIC-007; since E10 T10b1b at the build, T10b1a's replay ended at the End Turn
//!   after it).
//! - `goal-grail-s1`: Red's Castle stands with the Grail's building; Red's first End Turn
//!   (GAM-VIC-008, any town of its team).
//! - `loss-time-s1`: one day; Red's day-2 turn start is past it: `TimeOut`, no winner
//!   (GAM-LOS-003).
//! - Since E10 T10b1b the moments inside play, each Orrin's one step north-east onto (8, 9) on
//!   day 1: `goal-dwellings-s1` flags a neutral Guardhouse beside Red's own far off (GAM-VIC-012,
//!   a dwelling's flag), `goal-mines-s1` a neutral Sawmill beside Red's own (GAM-VIC-013, a
//!   mine's flag), `goal-pickup-s1` picks up 500 gold, 20 500 the goal (GAM-VIC-006, the visit's
//!   end).
//! - Since E10 T10b2 the goals and losses of an event, on day 1: `goal-hero-s1` Orrin attacks
//!   Adela (one Pikeman) on (8, 9), Red defends and Blue retreats: Adela defeated by Red
//!   (GAM-VIC-009); `goal-capture-s1` Orrin enters Blue's undefended Rampart (moved to (10, 9))
//!   (GAM-VIC-010); `goal-monster-s1` five Gnolls on (8, 9) offer to flee and Red lets them go
//!   (GAM-VIC-011); `goal-transport-s1` Orrin carries the Centaur's Axe five steps north into
//!   Red's Castle (GAM-VIC-014); `loss-town-s1` Red's End Turn, then Adela (below it) enters Red's
//!   undefended Castle: `Lost` the town (GAM-LOS-001); `loss-hero-s1` Orrin attacks Adela on
//!   (8, 9) and retreats: `Lost` the hero (GAM-LOS-002).
//!
//! **The start** (E10 T15c; increment 3's design note `E10-design.md` §50), on
//! `fixtures/maps/e10-start-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`): Red
//! human with a Castle, a Sawmill, an Ore Pit, Valeska placed before Orrin (its list's first by
//! type); Blue human, any faction (a Random choice), a random town and no hero; Tan the
//! computer's with a Tower, a Sawmill, an Ore Pit and a Crystal Cavern and no hero. Each replay's
//! `[[players]]` choose the bonus and the handicap (format v35), which `h3 adventure run --script
//! <replay>` keeps when it re-records (`ScriptOptions::players`); every player ends its turns:
//!
//! - `start-bonuses-s6` (one day): Red's Artifact a treasure on Valeska, the first placed
//!   (GAM-BON-004); Blue's Resource 5 crystal, its faction (Rampart) drawn at the build
//!   (GAM-BON-003, design note §43); Tan's Random drawn Gold without a hero (GAM-BON-001, -002).
//! - `start-random-s3` (one day): Red's Random drawn the Artifact (a first hero); Blue's drawn a
//!   resource without one; Tan's Artifact gives nothing without a hero (`ADV-QUIRK-70`).
//! - `start-handicaps-s1` (a week): Red Gold and Mild, Blue Resource and Severe: the bonus, then the
//!   cut of the start, then each day's income cut (GAM-HCP-001, -002; `ADV-QUIRK-69`).
//! - `start-computer-easy-s1`, `-expert-s1`, `-impossible-s1` (a week, `--difficulty 0`, 3, 4):
//!   Tan's row, its gold 375, 625 and 750 a day, its wood, ore and crystal raised on Expert and
//!   Impossible over the week's days (GAM-RES-002, GAM-DIF-001, -002; `start_map.rs`' test pins
//!   the week).
//!
//! **Sanctuaries** (E12 T8c; E12's increment 1 design note `E12-design.md` §13), on
//! `fixtures/maps/e12-sanctuaries-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`):
//! SoD, 36 × 36 of grass, Red and Blue human without towns; a Sign (10, 10) and two Sanctuaries,
//! (14, 10) and (22, 10), each blocking the tile west of its entrance; Red's Orrin (8, 10) and
//! Tyris (19, 10) wearing Angel Wings, Blue's Adela (25, 10). Recorded with `h3 adventure run
//! --map fixtures/maps/e12-sanctuaries-36.h3m --seed 1 --script <commands>`; the refusals a script
//! cannot hold (a walker's step onto Adela, a flight ending on her or over her) are
//! `sanctuaries_map.rs`' test:
//!
//! - `sanctuaries-visit-s1`: Orrin reads the Sign, then the first Sanctuary from below its west
//!   tile, and again at a revisit, his owner alone told (`MessageRead`; ADV-OBJ-009, -010).
//! - `sanctuaries-flight-s1`: Adela steps onto the second Sanctuary from beside it and reads it;
//!   on day 2 Tyris flies over its blocked tile and around her to the tile beyond, meeting
//!   nobody (ADV-OBJ-011's flyer half: since E12 decision 43, batch MOB-1's row 7, no flight
//!   over her).
//!
//! **Moves** (E12 T39; E12's increment 4 design note `E12-design.md` §56, §68), on
//! `fixtures/maps/e12-moves-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`): SoD,
//! 36 × 36 of grass, Red human and Blue the computer's alone, without towns; Red's Tyris (3, 4)
//! and Blue's Adela (28, 20) wearing Angel Wings, savage Gnolls beside the way of each, a treasure
//! chest beyond Blue's. Recorded with `h3 adventure run --map
//! fixtures/maps/e12-moves-36.h3m --seed 1 --script <commands>`; Blue's commands are those the
//! original's computer player gives there where Adela drew a high fight factor (CPU-SIM-014;
//! `moves_map.rs`' test plays them):
//!
//! - `moves-flight-s1`: Tyris stops his flight beside his Gnolls (`FlyTo`), unattacked, and flies on
//!   past them (ADV-MOV-016, `ADV-QUIRK-72`); Adela flies past hers to the chest, three stops
//!   beside them, and takes it (CPU-WLK-003).
//!
//! **Patrols** (E12 T40; E12's increment 4 design note `E12-design.md` §61, §68), on
//! `fixtures/maps/e12-patrols-36.h3m` (`patrols_map.rs`; `fixtures/maps/README.md`): SoD, 36 × 36
//! of grass, Red human and Blue the computer's alone, without towns; Red's Orrin (4, 4) beside a
//! Prison (8, 4) whose Valeska has a patrol of radius 2; Blue's Adela (24, 6) of radius 3, Ufretin
//! (24, 20) of radius 0 and Arlach (24, 30) with none, each in a part of its own with a pile it
//! wants. Recorded with `h3 adventure run --map fixtures/maps/e12-patrols-36.h3m --seed 1 --script
//! <commands>`; Blue's commands are those the original's computer player gives there
//! (`patrols_map.rs`' test plays them):
//!
//! - `patrols-turns-s1` (two days): Orrin frees Valeska, who walks out of her patrol the next day,
//!   as a human's hero may; Blue's Arlach plays first, Adela takes the wood inside her patrol and
//!   leaves the gold one step outside it, Ufretin never moves (GAM-HER-007).
//!
//! **A specialist away from a town** (E12 T46; GAM-MAN-004, HER-ADV-010), on
//! `fixtures/maps/e12-specialist-36.h3m` (`specialist_map.rs`; `fixtures/maps/README.md`): SoD,
//! 36 × 36 of grass without towns, Red's Gelu (4, 4) with Archers, Wood Elves and Pikemen beside
//! Red's Orrin (6, 4) with Marksmen, a garrison of Red's (entrance (5, 8)) with Grand Elves. The
//! golden's commands are its test's. Recorded with `h3 adventure run --map
//! fixtures/maps/e12-specialist-36.h3m --seed 1 --script <commands>`:
//!
//! - `specialist-upgrades-s1` (a day): Gelu's Archers and Wood Elves become Sharpshooters where he
//!   stands, Orrin's Marksmen in their meeting once they are Gelu's and then his again, the
//!   garrison's Grand Elves in its exchange once taken: 6 100 gold in all, the count of each stack
//!   kept (`0 upgrade <hero> <slot> <creature>`, format v44).
//!
//! **Quests** (E12 T19; E12's increment 2 design note `E12-design.md` §31), on
//! `fixtures/maps/e12-quests-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`):
//! SoD, 36 × 36 of grass, a wall of rock down column 20 but for its Quest Guard on (20, 20), Red
//! and Blue human without towns; Red's Orrin (8, 10) and Valeska (16, 20), Blue's Adela (30, 30);
//! eleven Seer's Huts holding every mission and reward kind, the Centaur's Axe and a Gnoll.
//! Recorded with `h3 adventure run --map fixtures/maps/e12-quests-36.h3m --seed 1 --script
//! <commands>`; `quests_map.rs`' test plays the first and the last:
//!
//! - `quests-hut-s1`: Orrin's first visit of the hut asking for the Centaur's Axe tells its
//!   proposal; with the axe picked up the next visit asks at once, declined; a revisit asks
//!   again, accepted: the completion, the axe taken, 1 000 experience and a level-up
//!   (ADV-QST-002 to -005).
//! - `quests-monster-s1`: Orrin sees the proposal of the hut asking for the Gnoll's defeat,
//!   beats the Gnoll in battle (the record, ADV-QST-008), and back at the hut is asked and
//!   completes it: 2 000 gold.
//! - `quests-guard-s1`: Valeska, of Red's, is asked at the Quest Guard on the only road, accepts,
//!   and walks on through its gap (ADV-QST-007).
//!
//! **The magi** (E12 T27b, T34c; E12's increment 3 design note `E12-design.md` §37 to §49), on
//! `fixtures/maps/e12-magi-36.h3m` (written by `h3_map::writer`; `fixtures/maps/README.md`): SoD,
//! 36 × 36 of grass over subterranean ground, Red and Blue (allied), Tan and Green, all human
//! without towns; Red's Orrin (4, 4), Blue's Adela (14, 12; Disguise, Expert Air Magic), Tan's
//! Rashka (18, 12; Visions, Expert Earth Magic, Power 2), Green's Alamar (30, 24; View Earth and
//! View Air, Expert in both), each caster with a Spell Book; a Hut of the Magi entered on (7, 4), a
//! Cover of Darkness entered on (7, 2), Eyes of the Magi on (4, 8) and (30, 30) and underground on
//! (20, 8); 20 savage Gnolls on (21, 16), gold piles on (12, 28) and (28, 22), Blue's sawmill
//! entered on (23, 4), the Centaur's Axe on (16, 30), a Spell Scroll on (18, 30), the Magic Plains
//! on (8, 32) and a wood pile underground on (10, 20). Recorded with `h3 adventure run --map
//! fixtures/maps/e12-magi-36.h3m --seed 1 --script <commands>`; `magi_map.rs`' tests play each:
//!
//! - `magi-eye-s1`: Orrin steps onto the Eye from the west and ends there, his owner alone told
//!   (`MessageRead`), and again at a revisit (ADV-INF-001).
//! - `magi-hut-s1`: Orrin enters the Hut: the disk of 10 around each of the three Eyes, both
//!   levels, explored for Red's team, Blue's too, one `TilesRevealed` to Red; a revisit tells 0
//!   (ADV-INF-002).
//! - `magi-cover-s1`: on day 1 Rashka walks east out of sight of Adela; on day 2 Orrin enters the
//!   Cover: Tan loses the disk of 20 but around Rashka, told to Tan alone (`TilesHidden`), and
//!   with it Adela from its view; Red's team and Green lose nothing (ADV-INF-003).
//! - `magi-visions-s1`: Rashka casts Visions at Expert: his level told to Tan alone
//!   (`DaySpellsChanged`), Adela shown to Tan at the top (`HeroGlanced`), the Gnolls' count whole
//!   (the monster query) (ADV-INF-004 to -007).
//! - `magi-disguise-s1`: Adela casts Disguise at Expert: her army shown as one creature, her
//!   owner's faction's best, to Tan at level 1 and, under `ADV-QUIRK-83`, to Red at the top
//!   without her army by slot; then Rashka's Visions shows her to Tan at the top, still disguised,
//!   every count 0 (ADV-INF-008).
//! - `magi-world-s1`: Alamar casts View Earth and View Air at Expert, each a `WorldViewed` to
//!   Green alone: the sawmill and the piles Green has not explored (not the one in its sight), the
//!   ground of every unexplored tile and the Magic Plains; the three heroes and the axe, never the
//!   scroll (ADV-INF-010, -011).
//!
//! **The shipped maps' end** (E10 T6b; increment 1's exit criterion 4, design note `E10-design.md`
//! §17): `fixtures/replays/adventure/original/` holds the golden replays of the three shipped maps
//! that start Red without a town, recorded with `--difficulty 0` (Easy, as batch GAM-1) from a
//! script of `End Turn`s alone, the map's own players (Red the only human, the others computers
//! whose turns the replay ends by their own `end-turn`): `adventures-of-jared-haret-s1`
//! (`Adventures of Jared Haret.h3m`, three players), `knee-deep-in-the-dead-s1` (`Knee Deep in the
//! Dead.h3m`, two) and `pirates-s1` (`Pirates.h3m`, five). The maps are the original's
//! (`original-data/install/Maps`, never committed: ADR-0009), so the replays name them by their
//! path and content hash and [`the_shipped_maps_replays_end_with_reds_seven_days`] verifies them
//! only when the original data are staged (the check against the original data's convention: it
//! says which it skipped). Each plays GAM-END-002's timeline as batch GAM-1's row GAM-1-1 showed
//! it in the original (survey `E10-teams.md` §10.1): `LastTownLost` at Red's first End Turn and
//! none at the game's first turn start (A-57), `DaysLeft` 6 to 2 then 1 at Red's day-2 to day-7
//! starts, its days 0 at its seventh End Turn; the next check, the next colour's End Turn (a
//! computer's turn start runs none, GAM-END-006: in GAM-1-1's hot seat Blue was human and its turn
//! start's check came first), defeats Red (`DaysOut`, told to every player, its heroes gone) and,
//! Red being the only human, ends the game for want of one (GAM-END-005: `NoHumanLeft`, the winner
//! Knee Deep's Blue, the one team left; none on the other two maps). Re-record them as the others
//! (`h3 adventure run --map "original-data/install/Maps/<file>" --difficulty 0 --script <replay>
//! --checkpoint-every 10 --record <replay>`), with the original data staged.
//!
//! The battle lane's D-5 (2026-12-01, `cross-lane`: a usual obstacle keeps off an earlier one's
//! anchor, BAT-GEO-004) moved some battles' obstacles. `economy-s935-d60`, `garrisons-s1205-d28`,
//! `garrisons-s1468-d28`, `taverns-retreats-s1` and `trades-s1390-d28` were re-recorded from
//! their commands (checkpoints only). Where a recorded battle move went to a hex the new obstacles
//! block, it was replaced: by the nearest reachable hex in `banks-s804-d28` (one command),
//! `duel-s1308-strict-d28` (four), `duel-s4749-d28` (one) and `economy-s1451-d60` (four); in
//! `economy-s792-d60` its two such battles were played again by the random agent (agent seed 1;
//! 1 124 commands, was 1 034). Every map command is unchanged and accepted: each game keeps its
//! days, moves and answers.
//!
//! The original's obstacles for the tile (2026-12-28, the battle lane's MCL-Q49, `cross-lane`:
//! ADV-QUIRK-5, BAT-GEO-004) moved the obstacles of every `faithful` battle on open ground.
//! `economy-guards-s1`, `garrisons-won-s1`, `guild-siege-s1`, `rewards-event-guard-s1`,
//! `sea-deck-monster-s1`, `sea-deck-shore-s1`, `sea-landing-guards-s1`, `taverns-retreats-s1`,
//! `taverns-surrenders-s1`, `teleporters-exit-lost-s1`, `teleporters-guard-s1`, `trades-s1390-d28`
//! and `travel-grail-lost-s1` were re-recorded from their commands: checkpoints inside a battle
//! only, every final hash as before.
//! In 32 a recorded battle move went to a hex an obstacle blocks now; they were mended as D-5's:
//! - by the legal move nearest to the recorded one alone (an attack keeps its target):
//!   `banks-s804-d28`, `bonuses-s61-d28`, `bonuses-sirens-s1`, `builds-siege-s1`,
//!   `dwellings-guards-s1`, `garrisons-lost-s1`, `garrisons-s1205-d28`, `garrisons-s169-d28`,
//!   `rewards-s162-d28`, `rewards-s88-d28`, `sea-s103-d28`, `sea-s1503-d28`, `sea-s2611-d28`,
//!   `spells-s415-d28`, `teleporters-s1711-d28`, `teleporters-s2002-d28`;
//! - so, and where a battle then fell out of step with its commands, its rest played at random:
//!   `bonuses-s348-d28`, `duel-s3-easy-d7`, `duel-s5249-d28`, `duel-s645-d28`,
//!   `dwellings-s1087-d22`, `dwellings-s765-d22`, `economy-s1451-d60`, `economy-s792-d60`,
//!   `economy-s935-d60`, `garrisons-s1468-d28`, `teleporters-s2647-d28`, `towns-s1702-d21`;
//! - in `duel-s1-d28`, `duel-s3560-d28`, `duel-s4749-d28` and `duel-s4893-d28` that ended a battle
//!   otherwise, so that a later map command was refused: one battle of each was played again whole.
//!
//! Every map command of the 32 is unchanged and accepted: each game keeps its days, moves and
//! answers. (The three original maps' games replay from their own commands.)

use std::path::{Path, PathBuf};

use h3_contracts::PlayerId;
use h3_game::{
    Actor, DefeatReason, EndReason, GameCommand, GameEvent, GameState, Viewer, apply, project,
};

#[test]
fn golden_adventure_replays_reproduce_their_hashes() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("fixtures/replays/adventure");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert!(
        files.len() >= 86,
        "expected the E08 and E09 replay fixtures in {}",
        dir.display()
    );
    for file in &files {
        let verified = h3_cli::adventure::verify_file(file, &root.join("packs"), &root);
        assert!(
            verified.is_ok(),
            "{}: {}",
            file.display(),
            verified.unwrap_err()
        );
    }
}

/// The golden replays of the shipped maps that start Red without a town (E10 T6b; the module's
/// "The shipped maps' end"): each verifies against its map when the original data are staged
/// (skipped, and said so, when not), and plays GAM-END-002's seven days to Red's defeat and the
/// game's end for want of a human, checked command by command.
#[test]
fn the_shipped_maps_replays_end_with_reds_seven_days() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("fixtures/replays/adventure/original");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 3, "the three shipped maps' replays");
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        let replay = h3_cli::adventure::parse_replay(&text).unwrap();
        if !root.join(&replay.map.path).is_file() {
            println!(
                "{}: skipped ({} is not staged)",
                file.display(),
                replay.map.path
            );
            continue;
        }
        let verified = h3_cli::adventure::verify_file(file, &root.join("packs"), &root);
        assert!(verified.is_ok(), "{}: {:?}", file.display(), verified);
        reds_seven_days(&root, file, &replay);
    }
}

/// GAM-1-1's timeline on a shipped map's replay (the module's "The shipped maps' end").
fn reds_seven_days(root: &Path, file: &Path, replay: &h3_sim::adventure::replay::Replay) {
    let name = file.display();
    let ids: Vec<String> = (replay.header.packs.iter())
        .map(|(id, _)| id.clone())
        .collect();
    let rules =
        h3_cli::adventure::load_rules(&root.join("packs"), &ids, &replay.header.profile).unwrap();
    let (_, import) = h3_cli::adventure::load_map(root, &replay.map.path, &rules).unwrap();
    let setup = replay.setup(&import).unwrap();
    let mut state = replay.new_game(&rules, &setup).unwrap();
    let red = PlayerId::new(0);
    let players: Vec<PlayerId> = (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .collect();
    // Red, without a town, is the map's only human (a single scenario's).
    let humans: Vec<PlayerId> = (players.iter().copied())
        .filter(|&p| state.human(p) == Some(true))
        .collect();
    assert_eq!(humans, [red], "{name}");
    let red_heroes = |state: &GameState| {
        (state.adventure().heroes().iter()).any(|hero| hero.owner == red)
            || (state.adventure().town_heroes().iter()).any(|(_, hero)| hero.owner == red)
    };
    assert!(red_heroes(&state), "{name}");
    let (mut days_left, mut red_ends, mut day) = (Vec::new(), 0, 1);
    let last = replay.commands.len() - 1;
    for (i, (actor, command)) in replay.commands.iter().enumerate() {
        let mut events = Vec::new();
        apply(&mut state, &rules, *actor, command.clone(), &mut events).unwrap();
        let reds_end = *actor == Actor::Player(red) && *command == GameCommand::EndTurn;
        red_ends += u32::from(reds_end);
        let lost = events.contains(&GameEvent::LastTownLost { player: red });
        // Its days set at its first End Turn's check (A-57: none at the first turn's start).
        assert_eq!(lost, i == 0, "{name}: command {i}");
        assert!(i != 0 || reds_end, "{name}: Red's first End Turn first");
        for event in &events {
            match *event {
                GameEvent::DayStarted { day: started, .. } => day = started,
                GameEvent::DaysLeft { player, days } if player == red => {
                    days_left.push((day, days));
                }
                _ => {}
            }
        }
        let defeated = events.contains(&GameEvent::PlayerDefeated {
            player: red,
            why: DefeatReason::DaysOut,
        });
        assert_eq!(defeated, i == last, "{name}: command {i}");
        if red_ends == 7 && reds_end {
            // Its seventh End Turn brings its days to 0; the next check defeats it.
            assert_eq!(state.days_without_town(red), Some(0), "{name}");
            assert_eq!((state.defeated(red), day), (None, 7), "{name}");
            assert_eq!(i + 1, last, "{name}: the next colour's End Turn last");
        }
        if i == last {
            let told = (events.iter()).find(|e| matches!(e, GameEvent::PlayerDefeated { .. }));
            for &viewer in &players {
                assert!(project(told.unwrap(), Viewer::Player(viewer)).is_some());
            }
            assert!(!red_heroes(&state), "{name}: Red's heroes gone");
            let result = state.result().unwrap();
            assert_eq!(result.why, EndReason::NoHumanLeft, "{name}");
            assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
        }
    }
    assert_eq!(red_ends, 7, "{name}");
    assert_eq!(
        days_left,
        [(2, 6), (3, 5), (4, 4), (5, 3), (6, 2), (7, 1)],
        "{name}"
    );
    assert_eq!(state.defeated(red).map(|d| d.day), Some(7), "{name}");
}
