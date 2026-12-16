//! The adventure's action encoding (ADR-0017 point 8, E08 T9a), factorized as the battle's casts
//! are (ADR-0014 point 9), in two phases (encoding v3, E08 T19b1): a player in a battle acts in
//! the **battle phase**, everyone else in the **map phase** ([`Phase`], [`phase`]).
//!
//! In the map phase an action is an *entry*, and for a move a destination tile in the *tile
//! head* ([`MapAction`]). Entries (independent of the map and the ruleset, so agents see a fixed
//! number):
//!
//! | entry | action |
//! |---|---|
//! | 0 | End the turn |
//! | 1 + s, s < 8 | Move the player's hero in slot `s` to the tile in the tile head |
//! | 9 | Accept the player's open offer (E08 T14b: a Cartographer's offer) |
//! | 10 | Decline it, or close or leave the player's open decision (E08 T63a) |
//! | 11 | The open decision's first answer (E08 T30: a level-up's left offer; T63a) |
//! | 12 | Its second answer (E08 T30: a level-up's right offer; T63a) |
//! | 13 + s, s < 4 | Buy the skill in slot `s` of the player's open University (E08 T63a) |
//! | 17 | Build a boat at the player's or an ally's Shipyard anchored on the tile in the tile head (E08 T85b2b) |
//! | 18 + c, c < 4 | Buy the most of the creature in place `c` of the player's open hire dialog (E08 T95b) |
//! | 22 + s, s < 8 | The hero in slot `s` revisits the entered object it stands on (E08 T105b2) |
//! | 30 | Build the building in the building head in the town whose entrance is the tile in the tile head (E09 T19c1) |
//! | 31 | Open the hire dialog of the building in the building head in the town whose entrance is the tile in the tile head (E09 T27) |
//! | 32 + m, m < 3 | Move a hero between the two bars of the town whose entrance is the tile in the tile head: `m` 0 the visitor into the garrison, 1 the garrison hero out, 2 the two swapped (E09 T28a) |
//! | 35 + s, s < 2 | Hire the hero in slot `s` of the player's tavern at the town whose entrance is the tile in the tile head (E09 T38a2) |
//! | 37 + p, p < 42 | Trade one lot of the pair `p` at the player's open market: given `p / 6`, wanted the `p % 6`-th of the others, in the core's order (E08 T135a) |
//! | 79 + s, s < 7 | Sell one lot of the stack in army slot `s` for the market parameters' cost resource (the original's gold) at the player's open market (E08 T135a) |
//! | 86 + e, e < 7 | Buy the entry `e` of the player's open Black Market, paid in the cost resource (E08 T135a) |
//! | 93 | Sacrifice the artifacts' all at the player's open Altar (E08 T135a) |
//! | 94 | Sacrifice the creatures' all at the player's open Altar (E08 T135a) |
//! | 95 + s, s < 7 | Upgrade the stack in army slot `s` at the player's open Hill Fort (E08 T135a) |
//! | 102 | Upgrade every stack that upgrades at the player's open Hill Fort (E08 T135a) |
//! | 103 | Open the town screen of the town whose entrance is the tile in the tile head: its Mana Vortex, its guild's spells (E09 T49a2) |
//! | 104 | Buy a spell book at the Mage Guild of the town whose entrance is the tile in the tile head (E09 T49b) |
//! | 105 + 6s + c, s < 8, c < 6 | The hero in slot `s` casts the adventure spell of behaviour `c` (0 Summon Boat, 1 Scuttle Boat, 2 Fly, 3 Water Walk, 4 Dimension Door, 5 Town Portal): Scuttle Boat's boat, the door's arrival and Town Portal's town's entrance from Advanced the tile in the tile head, the others and Town Portal below Advanced tile 0 (E08 T144a2, E09 T78b) |
//! | 153 | Open the market window of the town whose entrance is the tile in the tile head: its Marketplace's trades and transfer, its Artifact Merchants' or Freelancer's Guild's with a hero (E09 T58a2) |
//! | 154 + p, p < 22 | Sell the artifact at place `p` of the hero of the player's open town market window for the cost resource: worn positions 0 to 13, then backpack indices 0 to 7 (E09 T58b) |
//! | 176 + k, k < 2 | Buy the war machine of the `k`-th building selling one, in the record's order, of the town whose entrance is the tile in the tile head, for its hero (E09 T59a) |
//! | 178 | Build a boat at the Shipyard of the town whose entrance is the tile in the tile head, on its spot (E09 T59a) |
//! | 179 + k, k < 2 | Open the Magic University of the town whose entrance is the tile in the tile head for its visitor (`k` 0) or its garrison hero (1) (E09 T59b1) |
//! | 181 + 7a + s, a < 2, s < 7 | Transform the stack in slot `s` of the town's army `a` (0 the visitor's, 1 the upper bar's) at the Skeleton Transformer of the town whose entrance is the tile in the tile head (E09 T59b2) |
//! | 195 + 7a + s, a < 2, s < 7 | Upgrade the stack in slot `s` of the town's army `a` into the town's upgrade of its creature, at the town whose entrance is the tile in the tile head (E09 T70) |
//! | 209 + s, s < 8 | The hero in slot `s` goes through the Castle Gate of the town it visits to the town whose entrance is the tile in the tile head (E09 T79b) |
//! | 217 + s, s < 8 | The hero in slot `s` digs on its tile (E09 T82b) |
//!
//! A player's hero slots are its list of heroes' first [`HERO_SLOTS`] (since version 20, E08
//! T141a: its heroes on the map in the order they joined it, GAM-HER-003; before, in the order of
//! their ids; the original allows a player eight heroes on the map); a hero's slot changes when a
//! hero before it in the list leaves it (a battle's loser leaves the map), and a hero that joins
//! takes the slot after the last. The
//! tile head is a tile of the map, `(level × height + row) × width + column`, the observation's
//! order; its size is the map's tile count ([`crate::adventure::AdventureEnv::tile_count`]). After
//! an entry that takes no tile (`EndTurn`, the answers, the hire dialog's purchases, a revisit, a
//! dig) the tile head allows exactly 0, as the
//! battle's heads after a non-cast entry (a policy that always samples the head never meets an
//! empty mask on a legal entry); so does a cast of a spell without a target (E08 T144a2). The *building head* (E09 T19c1) is an index of a town's faction's
//! record of buildings, [`BUILDING_COUNT`] (`h3_towns::MAX_BUILDINGS`, 64) wide: after [`BUILD`]
//! and a town's entrance it allows the buildings of the builds [`legal_commands`] lists for that
//! town ([`building_mask`]: the hall's offer the owner's treasury pays, one build a town a day,
//! TWN-BLD-001 to -004), after [`RECRUIT`] those of its recruitments (E09 T27: a standing
//! dwelling, horde, or Portal holding a creature, TWN-REC-001, -002), after another entry and a
//! tile its masks allow exactly 0, and a building other than 0 decodes to no command with any
//! other entry. After [`BUILD_BOAT`] it allows the anchors of the Shipyards
//! whose `BuildBoat` [`legal_commands`] lists (ADV-SHY-003: the player's or an ally's, its boat
//! tile free, the price in the treasury; the Shipyard as the observation names it, by its
//! anchor; the setup refuses two typed objects of one type on one anchor, and the original's
//! packs have one Shipyard type). After [`BUILD`] it allows the entrances of the towns of the
//! listed builds (E09 T19c1: the player's own towns, the entrance its hero enters by, TWN-VIS-001;
//! one town an entrance), after [`RECRUIT`] those of the listed recruitments (E09 T27), after a
//! [`TOWN_HEROES`] entry those of the listed hero moves of its kind (E09 T28a), after a
//! [`TAVERN_HIRE`] entry those of the listed hires of its slot (E09 T38a2), after [`TOWN_OPEN`]
//! those of the listed openings (E09 T49a2), after a cast entry of Scuttle Boat or Dimension Door
//! the targets of its hero's query (E08 T144a2, [`cast_targets`]), after one of Town Portal those
//! from Advanced and 0 alone below (E09 T78b), after a [`CASTLE_GATE_BASE`] entry the entrances of
//! the destinations of its hero's listed gates (E09 T79b). A move's destination is a tile the hero's reachable-tiles query
//! lists, not its own; a tile another player's hero stands on is one (the visit is a battle,
//! GAM-BAT-004). The action carries no path: the command takes the path the query chose
//! (`h3_game::legal_moves`). A client may send any other path the hero can pay (`apply` checks
//! each step); an agent of this encoding moves along the query's paths only. The heads' masks are
//! conditioned on the entry ([`legal_mask`], [`tile_mask`]); an illegal entry's tile mask is
//! empty. While the player has an open decision its answers are its only legal entries
//! (GAM-DEC-001: `h3_game::legal_commands` lists them alone and `h3_game::legal_moves` gives
//! nothing), each with tile 0 alone. The game's answers are typed by the decision's kind
//! (`h3_game::Answer`, E08 T63a); an entry names the open decision's answer of its role
//! ([`answer_entry`]): an offer's `Accept` and `Decline`, a level-up's two offers (GAM-DEC-002), a
//! meeting's or an army dialog's `Close` (GAM-DEC-003, GAM-DEC-004), a chest's, the Arena's and a
//! School's two answers and a School's leaving (GAM-DEC-005), a University's purchases of the
//! first [`UNIVERSITY_SLOTS`] slots and its leaving (GAM-DEC-006), a hire dialog's purchase of the
//! most of each of the first [`HIRE_SLOTS`] creatures in its source's order (the `Buy`
//! `legal_commands` lists for it, so an entry is legal when that creature's most is 1 or more) and
//! its `Close` (GAM-DEC-008), a map Tavern's hires of the two slots and its `Close` (GAM-DEC-010,
//! version 13), a market's `Leave` (GAM-DEC-011, version 14), an Altar's `Leave` (GAM-DEC-012,
//! version 15), a Hill Fort's `Leave` (GAM-DEC-013, version 16); since version 17 (E08 T135a) a
//! market's trades of one lot by their pairs, its sales of one lot for the cost resource by their
//! slots and its purchases in it by their entries, an Altar's two alls, a Hill Fort's upgrades by
//! their slots and its `All`; since version 23 (E09 T58b) a town's artifact sales for the cost
//! resource by their places; each the answer `legal_commands` lists for it. With no open decision
//! of that role the entry decodes to the offer's or the level-up's answer, or the purchase (a hire
//! entry's: a `Buy` of 0, [`hire_answer`]), or the trade's, sale's, purchase's or upgrade's
//! answer its entry names, or an Altar's empty sacrifice ([`answer_of`]), which `apply` rejects.
//!
//! In the battle phase an action is one of the battle lane's encoding (`crate::action`, its own
//! version: entries and the spell and target heads), for the side the player owns; its masks
//! ([`battle_mask`], [`spell_mask`], [`target_mask`], [`second_mask`]) are that encoding's for
//! the player's side, empty while the other side is to act, and every map entry is masked (ADR-0017
//! point 8). Each phase's masks are empty in the other phase.
//!
//! Who acts is a [`Seat`]: a player, or the **neutral seat** (E08 T20b3a), which plays a battle's
//! unowned side (a wandering monster's) as the system actor (`h3_game::Actor::System`). It acts in
//! the battle phase only, with the same encoding for the side to act of the first battle whose
//! side to act no player owns (`h3_game::GameState::unowned_battle`); its map masks are empty. The
//! seat is not part of an action: the layout above is unchanged (still version 3).
//!
//! Version 2 (E08 T14b) appended the answers. Version 3 (E08 T19b1) added the battle phase: since
//! E08 T19a a move onto another player's hero starts a battle, which version 2 could not play, so
//! it left such tiles out of the masks and the decoder (`ADV-STUB-4`, closed). Version 4 (E08
//! T30) appended a level-up's two answers. Version 5 (E08 T63a, the adventure lane's `cross-lane`
//! change with the user's consent) moved the answers onto the typed ones by role and appended a
//! University's purchases. Version 6 (E08 T85b2b, the adventure lane's `cross-lane` change with
//! the user's consent, decision 203; ADR-0017 point 8) appended `BuildBoat` (ADV-SHY-003), whose
//! tile head names the Shipyard by its anchor's tile: one action per Shipyard the player may use.
//! Version 7 (E08 T95b, the adventure lane's `cross-lane` change with the user's consent, decision
//! 243) appended the hire dialog's four purchases: the most only; an amount head is the AI lane's.
//! Version 8 (E08 T105b2, the adventure lane's `cross-lane` change with the user's consent,
//! decision 268; increment 11's design note §14) appended a `Revisit` per hero slot (ADV-TEL-008:
//! the entered object under the hero visited again, legal where [`legal_commands`] lists it, at 0
//! points too, so a turn may revisit without end: an env's rollout needs a step cap, the AI
//! lane's call, design note §18). A jump needs no entry: a teleporter is a destination among the
//! reachable tiles (ADR-0017 point 8). Version 9 (E09 T19c1, the town lane's `cross-lane` change
//! with the user's consent, E09 decisions 7, 58, 62; the town epic's design note §32; ADR-0017
//! point 8) appended [`BUILD`] and the building head ([`MapAction::building`]): a town's build
//! (`TownCommand::Build`, TWN-BLD-001) by its town's entrance and its building's index in the
//! town's record, one action per listed build; no hero, no visit, as the command. Version 10 (E09
//! T27, the town lane's `cross-lane` change with the user's consent, E09 decision 92; the town
//! epic's design note §55) appended [`RECRUIT`]: a town's recruitment (`TownCommand::Recruit`,
//! TWN-REC-001, -002) by its town's entrance and its building's index, with the two heads of
//! [`BUILD`]; the dialog it opens is the hire dialog's, whose purchases are its four entries.
//! Version 11 (E09 T28a, the town lane's `cross-lane` change with the user's consent, E09 decision
//! 93; the town epic's design note §55) appended the three [`TOWN_HEROES`] entries: a hero's move
//! between a town's two bars (`TownCommand::Heroes`, TWN-ROW-002 to -004) by its town's entrance
//! in the tile head, the building head 0. A garrison hero is off the map: it holds no hero slot.
//! The army commands between the bars have no entry, as every management command (decision 99).
//! Version 12 (E09 T38a2, the town lane's `cross-lane` change with the user's consent, E09
//! decision 143; the town epic's design note §76; ADR-0017 point 8) appended the two
//! [`TAVERN_HIRE`] entries (the design note's `HIRE + s`): a town's hire of the hero in the
//! player's tavern slot `s` (`TownCommand::Hire`, TWN-TAV-003) by its town's entrance in the tile
//! head, the building head 0; one action per listed `Hire`. A hero hired takes the player's next
//! hero slot by its id. Version 13 (E09 T39a, the town lane's `cross-lane` change with the user's
//! consent, E09 decision 149; the town epic's design note §76) maps the map Tavern's decision
//! (GAM-DEC-010) onto the answers by role, no new entry: the hire of slot 0 its first, of slot 1
//! its second, its `Close` the closing role. Version 14 (E08 T133b, the adventure lane's
//! `cross-lane` change with the user's consent; increment 14's design note §18) maps a market's
//! decision (GAM-DEC-011) onto the closing role, no new entry: its `Leave`; its trades, sales and
//! purchases have none until E08 T135a appends them. Version 15 (E08 T134a, the same) maps an
//! Altar of Sacrifice's decision (GAM-DEC-012) onto the closing role, no new entry: its `Leave`;
//! its sacrifices have none until T135a appends its two alls. Version 16 (E08 T134b1, the same)
//! maps a Hill Fort's decision (GAM-DEC-013) onto the closing role, no new entry: its `Leave`;
//! its upgrades have none until T135a appends them. Version 17 (E08 T135a, the same; decision 372,
//! increment 14's design note §18) appends 66 entries for the answers `legal_commands` lists for
//! the trades and services, each with tile 0 alone, legal where it lists the answer: a market's
//! [`MARKET_TRADE`] (one lot of each pair of the first [`MARKET_RESOURCES`] resources, the given
//! then the wanted in the core's order), [`MARKET_SELL`] (one lot of a slot's stack for the market
//! parameters' cost resource) and [`MARKET_BUY`] (an entry of the stock, paid in it); an Altar's
//! [`ALTAR_ARTIFACTS`] and [`ALTAR_CREATURES`] (its two alls, `h3_game`'s listing: every artifact
//! it takes up to its places, every creature but one of the lowest occupied slot); a Hill Fort's
//! [`HILL_FORT_UPGRADE`] (a slot's stack) and [`HILL_FORT_ALL`]. A market's transfer, another
//! lot, resource or set has no entry (an amount head stays the AI lane's, as the hire dialog's);
//! the closing role stays each kind's `Leave`. The factory needs none: its offer's and its hire
//! dialog's entries. Version 18 (E09 T49a2, the town lane's `cross-lane` change with the user's
//! consent, E09 decision 193; the town epic's design note §95) appends [`TOWN_OPEN`]: a town
//! screen's opening (`TownCommand::Open`, TWN-GLD-006) by its town's entrance in the tile head, the
//! building head 0; one action per listed `Open`, which `legal_commands` lists only where it
//! would change something (the Mana Vortex taken or a spell learned). Appended after the trades'
//! and services' entries rather than beside the taverns' (the design note's place, written
//! before version 17), so that no entry moves. Version 19 (E09 T49b, the same, E09 decision 194)
//! appends [`SPELL_BOOK`]: a spell book's purchase at a town's Mage Guild
//! (`TownCommand::BuySpellBook`, TWN-GLD-007) by its town's entrance in the tile head, the
//! building head 0; one action per listed purchase, which `legal_commands` lists where it would
//! be accepted (a standing guild, a hero there without a book, the price in the treasury).
//! Version 20 (E08 T141a, the adventure lane's
//! `cross-lane` change with the user's consent, E08 decision 413) orders the hero slots by the
//! player's list of heroes (GAM-HER-003: the original's start list by hero type, then each hero
//! that joins the map last) in place of the heroes' ids; no entry moves. Version 21 (E08 T144a2,
//! the adventure lane's `cross-lane` change with the user's consent, E08 decisions 421, 422;
//! increment 15's design note §17) appends the casts on the map (`GameCommand::Cast`,
//! GAM-SPL-001): [`CAST_SPELLS`] entries per hero slot from [`CAST_BASE`], one per behaviour of
//! `h3_adventure::AdventureSpell` in the original's spell order, each naming the core spell the
//! adventure part binds to it (ADV-SPL-001: each behaviour bound once; an entry of a behaviour the
//! part does not bind decodes to nothing). Summon Boat, Fly and Water Walk take no tile and are
//! legal where `legal_commands` lists the hero's cast; Scuttle Boat's boat and Dimension Door's
//! arrival are the tile in the tile head (not design §17's windows around the hero: the encoding
//! has no slot head), their masks the hero's per-hero query (`h3_game::legal_cast_targets`, as
//! the moves are `legal_moves`'), the entry legal when the query is not empty. A decoded target
//! is any tile of the map: `apply` checks it ([`decode`]). Version 22 (E09 T58a2, the town lane's
//! `cross-lane` change with the user's consent, E09 decision 225; the town epic's design note
//! §115) appends [`TOWN_MARKET`]: a town's market window opened (`TownCommand::Market`,
//! TWN-MKT-002) by its town's entrance in the tile head, the building head 0; one action per
//! listed window, which `legal_commands` lists where the window opens and offers a legal answer.
//! Inside it the answers are the market's entries above (E08's, no transfer), its `Leave` the
//! closing role. Appended after the casts, so that no entry moves. Version 23 (E09 T58b, the
//! same, E09 decision 226; the town epic's design note §115) appends the 22 entries of a town's
//! artifact sale ([`MARKET_SELL_ARTIFACT`]: `MarketAnswer::SellArtifact`, TWN-MKT-005) for the
//! market parameters' cost resource by the window's hero's place, with tile 0 alone: the worn
//! positions 0 to [`SALE_WORN`] − 1 (SoD's head to its fifth misc position; the war machines and
//! the book never sell), then the backpack's indices 0 to [`SALE_BACKPACK`] − 1; one action per
//! listed sale (a place past them has none). Version 24 (E09 T59a, the same, E09 decision 227; the
//! town epic's design note §115) appends the services' three: [`WAR_MACHINE`] and its next, a war
//! machine bought at a town (`TownCommand::BuyWarMachine`, TWN-SMT-001) of the first or the second
//! of its record's buildings that sell one, in the record's order (a Stronghold's Blacksmith, then
//! its Ballista Yard; every other faction's Blacksmith first), and [`TOWN_BOAT`], a boat built at
//! its Shipyard (`TownCommand::BuildBoat`, TWN-SHY-001); each by its town's entrance in the tile
//! head, the building head 0; one action per listed command (a third building selling a machine
//! has none). Version 25 (E09 T59b1, the town lane's, `cross-lane` with the user's consent, E09
//! decision 228; the town epic's design note §115) appends the University's two: [`TOWN_UNIVERSITY`]
//! and its next, a town's Magic University opened (`TownCommand::University`, TWN-UNI-001) for its
//! visitor or for its garrison hero, by the town's entrance in the tile head, the building head 0;
//! one action per listed opening (the University's purchases are E08's [`UNIVERSITY_SLOTS`]).
//! Version 26 (E09 T59b2, the same, E09 decision 229; the town epic's design note §115) appends
//! the Transformer's fourteen: [`TOWN_TRANSFORM`] and its next, a stack of a town's army
//! transformed at its Skeleton Transformer (`TownCommand::Transform`, TWN-TRF-001), the visitor's
//! army's slots 0 to [`ARMY_SLOTS`] − 1, then the upper bar's, by the town's entrance in the tile
//! head, the building head 0; one action per listed transformation (a slot past them has none).
//! Version 27 (E09 T70, the same, E09 decisions 253, 267; the town epic's design note §134)
//! appends the upgrades' fourteen: [`TOWN_UPGRADE`] and its next, a stack of a town's army
//! upgraded into the town's upgrade of its creature (`TownCommand::Upgrade`, TWN-UPG-001), the
//! visitor's army's slots, then the upper bar's, as the Transformer's; the target is the town's
//! (the decode reads the stack and the town's upgraded dwellings); one action per listed upgrade.
//! Since E09 T92d (no new entry) the army's hero's specialty's where its price is held (Gelu's,
//! Dracon's: HER-ADV-010), else the town's: one action a stack.
//! Version 28 (E09 T78b, the town lane's, `cross-lane` with the user's consent, E09 decision 300;
//! the town epic's design note §154) gives Town Portal (TWN-TPT-001 to -003) the sixth cast code:
//! [`CAST_SPELLS`] 5 → 6, so every entry from [`TOWN_MARKET`] on moves by 8. Its tile depends on
//! the caster's mastery on its ground (TWN-TPT-002): from Advanced the destination's entrance in
//! the tile head, the mask the hero's query (`h3_game::legal_cast_targets`, the team's free towns'
//! entrances in town order); below Advanced the nearest town, no target, so tile 0 alone where
//! `legal_commands` lists the cast. The entry is tiled: its tile 0 decodes to the cast without a
//! target unless tile 0 is one of the hero's targets, any other tile to the cast at it ([`decode`];
//! `apply` checks the target against the mastery).
//! Version 29 (E09 T79b, the town lane's, `cross-lane` with the user's consent, E09 decision 301;
//! the town epic's design note §154) appends the Castle Gate's eight (TWN-CGT-001):
//! [`CASTLE_GATE_BASE`] plus a hero slot, the slot's hero sent through the gate of the town it
//! visits (the source: the town whose entrance it stands on as its visitor, its own or an ally's)
//! to the town whose entrance is the tile in the tile head (`TownCommand::CastleGate`), the
//! building head 0; one action per listed gate. An ally's visitor at the player's own town, which
//! `legal_commands` lists with `TWN-QUIRK-29`'s flag on, holds none of the player's slots: its
//! gate is the command's, not the env's (design note §154). Appended after the upgrades', so that
//! no entry moves.
//! Version 30 (E09 T82b, the town lane's, `cross-lane` with the user's consent, E09 decision 307;
//! the town epic's design note §154) appends the dig's eight (TWN-DIG-001): [`DIG_BASE`] plus a
//! hero slot, the slot's hero digging on its tile (`AdventureCommand::Dig`), with tile 0 alone, as
//! a revisit; one action per listed dig (`legal_commands` lists it for a hero with all its day's
//! points on a tile that can be dug, out of a boat, its backpack not full). Appended after the
//! Castle Gate's, so that no entry moves.
//! Version 31 (E12 T28a, the adventure lane's, `cross-lane` with the user's consent, E12 decision
//! 63; E12's increment 3 design note §42) gives the four information spells (Visions, View Earth,
//! Disguise, View Air: `h3_adventure::AdventureSpell`'s codes 6 to 9, bound since the adventure
//! part v35) their cast codes: [`CAST_SPELLS`] 6 → 10, so every entry from [`TOWN_MARKET`] on moves
//! by 32. None takes a tile (tile 0 alone, as Fly's); each is legal where `legal_commands` lists
//! the hero's cast, which it does not while the game refuses the four (`ADV-STUB-19`: Visions'
//! and Disguise's casts from E12 T28b, View Earth's and View Air's from T34).

use h3_adventure::{
    ALTAR_SLOTS, AdventureCommand, AdventureSpell, AltarPlaces, MarketParams, Pos, Reach,
};
use h3_battle::{BattleState, LegalCommands};
use h3_content::{CreatureTypeId, ResourceId, SpellId};
use h3_contracts::TownId;
use h3_contracts::{BattleSide, HeroId, PlayerId};
use h3_game::{
    Actor, AltarAnswer, Answer, ArenaChoice, ArtifactPlace, ChestChoice, Consent, GameCommand,
    GameRuleset, GameState, HillFortAnswer, HireAnswer, MarketAnswer, Position, SchoolChoice,
    SkillOffer, TavernAnswer, UniversityAnswer, legal_cast_targets, legal_commands, legal_moves,
};
use h3_towns::{BuildingId, MAX_BUILDINGS, TownArmy, TownCommand, TownHeroChange};

use crate::action as battle;

/// Version of this encoding; bump on any change of the layout above.
pub const ACTION_ENCODING_VERSION: u32 = 31;

/// Hero slots per player: the most heroes the original allows a player on the map.
pub const HERO_SLOTS: usize = 8;

/// The entry that ends the turn.
pub const END_TURN: usize = 0;

/// The entry of the hero in slot 0's move; slot `s` is `MOVE_BASE + s`.
pub const MOVE_BASE: usize = 1;

/// The entry that accepts the player's open offer.
pub const ACCEPT: usize = MOVE_BASE + HERO_SLOTS;

/// The entry that declines the player's open offer, closes its meeting, army dialog (E08 T63a) or
/// hire dialog (E08 T95b), or leaves its School or University (E08 T63a).
pub const DECLINE: usize = ACCEPT + 1;

/// The entry of the first answer of the player's open two-way decision: a level-up's first offer
/// (E08 T30), a chest's gold, the Arena's first skill, a School's first skill (E08 T63a).
pub const FIRST: usize = DECLINE + 1;

/// The entry of the second answer of the player's open two-way decision: a level-up's second
/// offer (E08 T30), a chest's experience, the Arena's second skill, a School's second (E08 T63a).
pub const SECOND: usize = FIRST + 1;

/// The University's slots the entries buy (E08 T63a): the original's dialog's four (a pack's
/// University with more offers sells the rest to no agent of this encoding).
pub const UNIVERSITY_SLOTS: usize = 4;

/// The entry that buys the skill in slot 0 of the player's open University; slot `s` is
/// `BUY_BASE + s` (E08 T63a).
pub const BUY_BASE: usize = SECOND + 1;

/// The entry that builds a boat at the player's or an ally's Shipyard anchored on the tile in the
/// tile head (E08 T85b2b; ADV-SHY-003).
pub const BUILD_BOAT: usize = BUY_BASE + UNIVERSITY_SLOTS;

/// The hire dialog's creatures the entries buy (E08 T95b): the original's dialog's four (a pack's
/// dwelling with more creatures sells the rest to no agent of this encoding).
pub const HIRE_SLOTS: usize = 4;

/// The entry that buys the most of the creature in place 0 of the player's open hire dialog, in
/// its source's order; place `c` is `HIRE_BASE + c` (E08 T95b).
pub const HIRE_BASE: usize = BUILD_BOAT + 1;

/// The entry of the hero in slot 0's revisit of the entered object it stands on; slot `s` is
/// `REVISIT_BASE + s` (E08 T105b2; ADV-TEL-008).
pub const REVISIT_BASE: usize = HIRE_BASE + HIRE_SLOTS;

/// The entry that builds the building in the building head in the town whose entrance is the
/// tile in the tile head (E09 T19c1; TWN-BLD-001).
pub const BUILD: usize = REVISIT_BASE + HERO_SLOTS;

/// The entry that opens the hire dialog of the building in the building head in the town whose
/// entrance is the tile in the tile head (E09 T27; TWN-REC-001, -002).
pub const RECRUIT: usize = BUILD + 1;

/// The entry of the first hero move between the two bars of the town whose entrance is the tile
/// in the tile head (E09 T28a; TWN-ROW-002 to -004): `TOWN_HEROES` the visitor into the garrison,
/// `+ 1` the garrison hero out, `+ 2` the two swapped ([`TOWN_HERO_MOVES`]).
pub const TOWN_HEROES: usize = RECRUIT + 1;

/// The hero moves between a town's bars, in their entries' order from [`TOWN_HEROES`] (E09 T28a).
pub const TOWN_HERO_MOVES: [TownHeroChange; 3] = [
    TownHeroChange::Enter,
    TownHeroChange::Leave,
    TownHeroChange::Swap,
];

/// A player's tavern slots the entries hire from (E09 T38a2; TWN-SET-005: the original's two).
pub const TAVERN_SLOTS: usize = 2;

/// The entry that hires the hero in slot 0 of the player's tavern at the town whose entrance is
/// the tile in the tile head; slot `s` is `TAVERN_HIRE + s` (E09 T38a2; TWN-TAV-003; the design
/// note's `HIRE + s`).
pub const TAVERN_HIRE: usize = TOWN_HEROES + TOWN_HERO_MOVES.len();

/// The resources whose pairs [`MARKET_TRADE`]'s entries trade (E08 T135a): the original's seven,
/// the first in the core's order (a pack's further resources trade with no agent of this
/// encoding).
pub const MARKET_RESOURCES: usize = 7;

/// The pairs of two of the first [`MARKET_RESOURCES`] resources (E08 T135a): 42.
pub const MARKET_PAIRS: usize = MARKET_RESOURCES * (MARKET_RESOURCES - 1);

/// The army slots the entries of a sale and of an upgrade name (E08 T135a): the original's seven.
pub const ARMY_SLOTS: usize = 7;

/// The Black Market's entries the purchases name (E08 T135a): the original's seven.
pub const MARKET_STOCK: usize = 7;

/// The entry that trades one lot of the pair 0 at the player's open market; pair `p` is
/// `MARKET_TRADE + p`, given the `p / 6`-th resource for the `p % 6`-th of the others, in the
/// core's order ([`market_pair`]; E08 T135a, ADV-MKT-003).
pub const MARKET_TRADE: usize = TAVERN_HIRE + TAVERN_SLOTS;

/// The entry that sells one lot of the stack in army slot 0 for the market parameters' cost
/// resource at the player's open market; slot `s` is `MARKET_SELL + s` (E08 T135a, ADV-MKT-005).
pub const MARKET_SELL: usize = MARKET_TRADE + MARKET_PAIRS;

/// The entry that buys the entry 0 of the player's open Black Market, paid in the market
/// parameters' cost resource; entry `e` is `MARKET_BUY + e` (E08 T135a, ADV-MKT-007).
pub const MARKET_BUY: usize = MARKET_SELL + ARMY_SLOTS;

/// The entry that sacrifices the artifacts' all at the player's open Altar (E08 T135a,
/// ADV-ALT-002): the sacrifice `legal_commands` lists.
pub const ALTAR_ARTIFACTS: usize = MARKET_BUY + MARKET_STOCK;

/// The entry that sacrifices the creatures' all at the player's open Altar (E08 T135a,
/// ADV-ALT-003): the sacrifice `legal_commands` lists.
pub const ALTAR_CREATURES: usize = ALTAR_ARTIFACTS + 1;

/// The entry that upgrades the stack in army slot 0 at the player's open Hill Fort; slot `s` is
/// `HILL_FORT_UPGRADE + s` (E08 T135a, ADV-HFT-002).
pub const HILL_FORT_UPGRADE: usize = ALTAR_CREATURES + 1;

/// The entry that upgrades every stack that upgrades at the player's open Hill Fort (E08 T135a,
/// ADV-HFT-002).
pub const HILL_FORT_ALL: usize = HILL_FORT_UPGRADE + ARMY_SLOTS;

/// The entry that opens the town screen of the town whose entrance is the tile in the tile head
/// (E09 T49a2; TWN-GLD-006): its Mana Vortex to its garrison hero, then its visitor, then both
/// learning its guild's spells.
pub const TOWN_OPEN: usize = HILL_FORT_ALL + 1;

/// The entry that buys a spell book at the Mage Guild of the town whose entrance is the tile in
/// the tile head, for its visitor, else its garrison hero (E09 T49b; TWN-GLD-007).
pub const SPELL_BOOK: usize = TOWN_OPEN + 1;

/// The cast entries of a hero slot (E08 T144a2): one per behaviour of the adventure spells
/// (`h3_adventure::AdventureSpell::ALL`, by code: Summon Boat, Scuttle Boat, Fly, Water Walk,
/// Dimension Door, since encoding v28 Town Portal, E09 T78b, since v31 Visions, View Earth,
/// Disguise and View Air, E12 T28a).
pub const CAST_SPELLS: usize = AdventureSpell::ALL.len();

/// The entry of the hero in slot 0's cast of Summon Boat (E08 T144a2; GAM-SPL-001): slot `s`'s
/// cast of the behaviour of code `c` is `CAST_BASE + s × CAST_SPELLS + c` ([`Action::cast`]).
pub const CAST_BASE: usize = SPELL_BOOK + 1;

/// The entry that opens the market window of the town whose entrance is the tile in the tile head
/// (E09 T58a2; TWN-MKT-002): E08's market decision with the town as its place, its hero the town's
/// (none possible at a Marketplace), answered by the market's entries.
pub const TOWN_MARKET: usize = CAST_BASE + HERO_SLOTS * CAST_SPELLS;

/// The worn positions the artifact sale's entries name (E09 T58b): SoD's 0 to 13, head to the
/// fifth misc position (`h3_heroes::Position`'s order; the war machines and the book after them
/// never sell, HER-ART-002).
pub const SALE_WORN: usize = 14;

/// The backpack's indices the artifact sale's entries name (E09 T58b): 0 to 7.
pub const SALE_BACKPACK: usize = 8;

/// The entry that sells the artifact worn at position 0 by the hero of the player's open town
/// market window, for the market parameters' cost resource (E09 T58b; TWN-MKT-005): worn position
/// `p` is `MARKET_SELL_ARTIFACT + p`, backpack index `i` is `MARKET_SELL_ARTIFACT + SALE_WORN + i`
/// ([`sale_place`]).
pub const MARKET_SELL_ARTIFACT: usize = TOWN_MARKET + 1;

/// The buildings selling a war machine a town's entries name (E09 T59a): its record's first two
/// (the original's Stronghold has two, every other faction one).
pub const WAR_MACHINES: usize = 2;

/// The entry that buys the war machine of the first building selling one, in the record's order,
/// of the town whose entrance is the tile in the tile head, for its hero (E09 T59a; TWN-SMT-001):
/// the `k`-th is `WAR_MACHINE + k` ([`Action::war_machine`]).
pub const WAR_MACHINE: usize = MARKET_SELL_ARTIFACT + SALE_WORN + SALE_BACKPACK;

/// The entry that builds a boat at the Shipyard of the town whose entrance is the tile in the tile
/// head, on its spot (E09 T59a; TWN-SHY-001).
pub const TOWN_BOAT: usize = WAR_MACHINE + WAR_MACHINES;

/// The students a town's University entries name (E09 T59b1): its visitor, then its garrison hero.
pub const TOWN_STUDENTS: usize = 2;

/// The entry that opens the Magic University of the town whose entrance is the tile in the tile
/// head for its visitor (E09 T59b1; TWN-UNI-001); the next for its garrison hero
/// ([`Action::town_university`]).
pub const TOWN_UNIVERSITY: usize = TOWN_BOAT + 1;

/// The armies of a town a transformation's entries name (E09 T59b2): its visitor's, then its
/// upper bar's (`h3_towns::TownArmy`).
pub const TOWN_ARMIES: usize = 2;

/// The entry that transforms the stack in slot 0 of the visitor's army of the town whose entrance
/// is the tile in the tile head at its Skeleton Transformer (E09 T59b2; TWN-TRF-001): army `a`'s
/// slot `s` is `TOWN_TRANSFORM + a * ARMY_SLOTS + s` ([`Action::town_transform`]).
pub const TOWN_TRANSFORM: usize = TOWN_UNIVERSITY + TOWN_STUDENTS;

/// The entry that upgrades the stack in slot 0 of the visitor's army of the town whose entrance
/// is the tile in the tile head into the town's upgrade of its creature (E09 T70; TWN-UPG-001):
/// army `a`'s slot `s` is `TOWN_UPGRADE + a * ARMY_SLOTS + s` ([`Action::town_upgrade`]).
pub const TOWN_UPGRADE: usize = TOWN_TRANSFORM + TOWN_ARMIES * ARMY_SLOTS;

/// The first of the Castle Gate's entries (E09 T79b; TWN-CGT-001): the hero in slot `s` goes
/// through the gate of the town it visits to the town whose entrance is the tile in the tile head:
/// `CASTLE_GATE_BASE + s` ([`Action::castle_gate`]).
pub const CASTLE_GATE_BASE: usize = TOWN_UPGRADE + TOWN_ARMIES * ARMY_SLOTS;

/// The first of the dig's entries (E09 T82b; TWN-DIG-001): the hero in slot `s` digs on its
/// tile: `DIG_BASE + s` ([`Action::dig`]), with tile 0 alone.
pub const DIG_BASE: usize = CASTLE_GATE_BASE + HERO_SLOTS;

/// Number of entries.
pub const ENTRY_COUNT: usize = DIG_BASE + HERO_SLOTS;

/// The building head's size (E09 T19c1): the most buildings of a town's record
/// (`h3_towns::MAX_BUILDINGS`), each named by its index there.
pub const BUILDING_COUNT: usize = MAX_BUILDINGS;

/// Which entries are legal.
pub type EntryMask = [bool; ENTRY_COUNT];

/// Which buildings of the building head are legal (E09 T19c1).
pub type BuildingMask = [bool; BUILDING_COUNT];

/// Who acts (ADR-0017 point 8): a player, or the neutral seat, which plays a battle's unowned side
/// (a wandering monster's) as the system actor (E08 T20b3a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Seat {
    /// A player: its turn's actions on the map, or its side's in its battle.
    Player(PlayerId),
    /// The neutral seat: the unowned side's actions in the first battle whose side to act no
    /// player owns ([`GameState::unowned_battle`]).
    Neutral,
}

impl Seat {
    /// The actor the seat's commands are issued as: the player, or the system actor.
    pub const fn actor(self) -> Actor {
        match self {
            Self::Player(player) => Actor::Player(player),
            Self::Neutral => Actor::System,
        }
    }

    /// The player of the seat; none for the neutral seat.
    pub const fn player(self) -> Option<PlayerId> {
        match self {
            Self::Player(player) => Some(player),
            Self::Neutral => None,
        }
    }
}

impl From<PlayerId> for Seat {
    fn from(player: PlayerId) -> Self {
        Self::Player(player)
    }
}

/// The phase a seat acts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// On the map: [`MapAction`]s.
    Adventure,
    /// In its battle: the battle's actions for the side it owns.
    Battle,
}

/// An action of the map phase: an entry, its tile head (0 for an entry that takes no tile) and
/// its building head (0 but for [`BUILD`], E09 T19c1, and [`RECRUIT`], E09 T27).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MapAction {
    /// The entry.
    pub entry: usize,
    /// The destination tile of a move, `(level × height + row) × width + column`, a Shipyard's
    /// anchor, a town's entrance or a cast's target (E08 T144a2); 0 otherwise.
    pub tile: u32,
    /// The building of a build or a recruitment: its index in the town's faction's record; 0
    /// otherwise.
    pub building: u8,
}

/// An action of either phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// An action of the map phase.
    Adventure(MapAction),
    /// An action of the battle phase: the battle lane's encoding (`crate::action`).
    Battle(battle::Action),
}

impl Action {
    /// Ends the turn.
    pub const fn end_turn() -> Self {
        Self::map(END_TURN, 0)
    }

    /// Moves the hero in `slot` to `tile`.
    pub const fn move_to(slot: usize, tile: u32) -> Self {
        Self::map(MOVE_BASE + slot, tile)
    }

    /// Accepts the open decision.
    pub const fn accept() -> Self {
        Self::map(ACCEPT, 0)
    }

    /// Declines the open decision.
    pub const fn decline() -> Self {
        Self::map(DECLINE, 0)
    }

    /// Takes the open two-way decision's first answer (E08 T30, T63a).
    pub const fn first() -> Self {
        Self::map(FIRST, 0)
    }

    /// Takes the open two-way decision's second answer (E08 T30, T63a).
    pub const fn second() -> Self {
        Self::map(SECOND, 0)
    }

    /// Buys the skill in `slot` of the open University (E08 T63a).
    pub const fn buy(slot: usize) -> Self {
        Self::map(BUY_BASE + slot, 0)
    }

    /// Builds a boat at the Shipyard anchored on `tile` (E08 T85b2b).
    pub const fn build_boat(tile: u32) -> Self {
        Self::map(BUILD_BOAT, tile)
    }

    /// Buys the most of the creature in `place` of the open hire dialog (E08 T95b).
    pub const fn hire(place: usize) -> Self {
        Self::map(HIRE_BASE + place, 0)
    }

    /// The hero in `slot` revisits the entered object it stands on (E08 T105b2).
    pub const fn revisit(slot: usize) -> Self {
        Self::map(REVISIT_BASE + slot, 0)
    }

    /// Builds the building at `building` of the town's record in the town whose entrance is
    /// `tile` (E09 T19c1).
    pub const fn build(tile: u32, building: u8) -> Self {
        Self::Adventure(MapAction {
            entry: BUILD,
            tile,
            building,
        })
    }

    /// Opens the hire dialog of the building at `building` of the town's record in the town whose
    /// entrance is the tile at `tile` (E09 T27).
    pub const fn recruit(tile: u32, building: u8) -> Self {
        Self::Adventure(MapAction {
            entry: RECRUIT,
            tile,
            building,
        })
    }

    /// Moves a hero between the two bars of the town whose entrance is the tile at `tile`
    /// (E09 T28a): `change`'s entry from [`TOWN_HEROES`].
    pub fn town_heroes(tile: u32, change: TownHeroChange) -> Self {
        Self::map(TOWN_HEROES + town_hero_index(change), tile)
    }

    /// Hires the hero in `slot` of the player's tavern at the town whose entrance is the tile at
    /// `tile` (E09 T38a2): [`TAVERN_HIRE`] plus the slot.
    pub const fn tavern_hire(tile: u32, slot: usize) -> Self {
        Self::map(TAVERN_HIRE + slot, tile)
    }

    /// Opens the town screen of the town whose entrance is the tile at `tile` (E09 T49a2):
    /// [`TOWN_OPEN`].
    pub const fn town_open(tile: u32) -> Self {
        Self::map(TOWN_OPEN, tile)
    }

    /// Buys a spell book at the Mage Guild of the town whose entrance is the tile at `tile` (E09
    /// T49b): [`SPELL_BOOK`].
    pub const fn spell_book(tile: u32) -> Self {
        Self::map(SPELL_BOOK, tile)
    }

    /// Opens the market window of the town whose entrance is the tile at `tile` (E09 T58a2):
    /// [`TOWN_MARKET`].
    pub const fn town_market(tile: u32) -> Self {
        Self::map(TOWN_MARKET, tile)
    }

    /// Buys the war machine of the `k`-th building selling one of the town whose entrance is the
    /// tile at `tile` (E09 T59a): [`WAR_MACHINE`] plus `k`.
    pub const fn war_machine(tile: u32, k: usize) -> Self {
        Self::map(WAR_MACHINE + k, tile)
    }

    /// Builds a boat at the Shipyard of the town whose entrance is the tile at `tile` (E09 T59a):
    /// [`TOWN_BOAT`].
    pub const fn town_boat(tile: u32) -> Self {
        Self::map(TOWN_BOAT, tile)
    }

    /// Opens the Magic University of the town whose entrance is the tile at `tile` for its
    /// visitor (`k` 0) or its garrison hero (`k` 1) (E09 T59b1): [`TOWN_UNIVERSITY`] plus `k`.
    pub const fn town_university(tile: u32, k: usize) -> Self {
        Self::map(TOWN_UNIVERSITY + k, tile)
    }

    /// Transforms the stack in `slot` of army `a` (0 the visitor's, 1 the upper bar's) of the town
    /// whose entrance is the tile at `tile` (E09 T59b2): [`TOWN_TRANSFORM`] plus `a` times
    /// [`ARMY_SLOTS`] plus `slot`.
    pub const fn town_transform(tile: u32, a: usize, slot: usize) -> Self {
        Self::map(TOWN_TRANSFORM + a * ARMY_SLOTS + slot, tile)
    }

    /// Upgrades the stack in `slot` of army `a` (0 the visitor's, 1 the upper bar's) of the town
    /// whose entrance is the tile at `tile` into the town's upgrade of its creature (E09 T70):
    /// [`TOWN_UPGRADE`] plus `a` times [`ARMY_SLOTS`] plus `slot`.
    pub const fn town_upgrade(tile: u32, a: usize, slot: usize) -> Self {
        Self::map(TOWN_UPGRADE + a * ARMY_SLOTS + slot, tile)
    }

    /// The hero in `slot` goes through the Castle Gate of the town it visits to the town whose
    /// entrance is `tile` (E09 T79b): [`CASTLE_GATE_BASE`] plus `slot`.
    pub const fn castle_gate(slot: usize, tile: u32) -> Self {
        Self::map(CASTLE_GATE_BASE + slot, tile)
    }

    /// The hero in `slot` digs on its tile (E09 T82b): [`DIG_BASE`] plus `slot`, tile 0.
    pub const fn dig(slot: usize) -> Self {
        Self::map(DIG_BASE + slot, 0)
    }

    /// The hero in `slot` casts the adventure spell of behaviour `spell` at `tile` (E08 T144a2): its
    /// [`CAST_BASE`] entry; `tile` the target of Scuttle Boat or Dimension Door and Town Portal's
    /// from Advanced (E09 T78b), 0 for the others and Town Portal below Advanced.
    pub fn cast(slot: usize, spell: AdventureSpell, tile: u32) -> Self {
        Self::map(cast_entry(slot, spell), tile)
    }

    /// The map phase's action of `entry` with `tile` (building 0).
    pub const fn map(entry: usize, tile: u32) -> Self {
        Self::Adventure(MapAction {
            entry,
            tile,
            building: 0,
        })
    }
}

/// The map's number of tiles: the size of the tile head.
pub fn tile_count(state: &GameState) -> usize {
    let map = state.adventure().map();
    usize::from(map.width()) * usize::from(map.height()) * usize::from(map.levels())
}

/// The tile head's index of `pos`, if it is on the map.
pub fn tile_index(state: &GameState, pos: Pos) -> Option<u32> {
    let map = state.adventure().map();
    let (width, height) = (u32::from(map.width()), u32::from(map.height()));
    (pos.x < map.width() && pos.y < map.height() && pos.level < map.levels())
        .then(|| (u32::from(pos.level) * height + u32::from(pos.y)) * width + u32::from(pos.x))
}

/// The tile at the tile head's `index`, if it is on the map.
pub fn tile_pos(state: &GameState, index: u32) -> Option<Pos> {
    let map = state.adventure().map();
    let (width, height) = (u32::from(map.width()), u32::from(map.height()));
    let level = u8::try_from(index / (width * height)).ok()?;
    let rest = index % (width * height);
    let x = u16::try_from(rest % width).ok()?;
    let y = u16::try_from(rest / width).ok()?;
    (level < map.levels()).then(|| Pos::new(x, y, level))
}

/// The tile head's index of `town`'s entrance (E09 T19c1): the first tile its object is visited
/// from, where its visitor stands (TWN-VIS-001); none for a town the map does not have.
pub fn town_tile(state: &GameState, town: TownId) -> Option<u32> {
    let map = state.adventure().map();
    map.town_object(town)
        .and_then(|index| map.objects()[index].entrance(map))
        .and_then(|pos| tile_index(state, pos))
}

/// The town whose entrance is the tile at the tile head's `index` (E09 T19c1), if one's is.
fn town_of_tile(state: &GameState, index: u32) -> Option<TownId> {
    state.adventure().map().town_at(tile_pos(state, index)?)
}

/// The hero in `slot` of `player`: since version 20 its list of heroes' (GAM-HER-003,
/// `h3_adventure::AdventureState::listed_hero`), before it its heroes in the order of their ids.
pub fn hero_in_slot(state: &GameState, player: PlayerId, slot: usize) -> Option<HeroId> {
    (slot < HERO_SLOTS)
        .then(|| state.adventure().listed_hero(player, slot))
        .flatten()
}

/// The phase `seat` acts in: for a player the battle phase while it is in an open battle
/// (GAM-BAT-001; its first open decision is the battle), else the map phase; the battle phase for
/// the neutral seat, which has no other.
pub fn phase(state: &GameState, seat: impl Into<Seat>) -> Phase {
    match seat.into() {
        Seat::Player(player) if state.battle(player).is_none() => Phase::Adventure,
        _ => Phase::Battle,
    }
}

/// The open battle of `seat` and its side there: a player's battle and the side it owns, if it is
/// in one; for the neutral seat the first battle whose side to act no player owns, and that side.
pub fn battle_of(state: &GameState, seat: impl Into<Seat>) -> Option<(&BattleState, BattleSide)> {
    match seat.into() {
        Seat::Player(player) => {
            let battle = state.battle(player)?;
            Some((battle.state(), battle.side_of(player)?))
        }
        Seat::Neutral => {
            let battle = state.unowned_battle()?.state();
            Some((battle, battle.side_to_act()?))
        }
    }
}

/// The legal moves of the hero in `slot` of `seat`'s player ([`legal_moves`]), if any tile is
/// reachable but its own; none for the neutral seat.
pub fn moves(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    slot: usize,
) -> Option<Reach> {
    let player = seat.into().player()?;
    let hero = hero_in_slot(state, player, slot)?;
    legal_moves(state, rules, Actor::Player(player), hero).filter(|r| r.tiles().next().is_some())
}

/// The targets at which the hero in `slot` of `seat`'s player may cast the adventure spell of
/// behaviour `spell` now, in row order (E08 T144a2): the query [`legal_cast_targets`] of the core
/// spell the adventure part binds to it, so Scuttle Boat's and Dimension Door's alone; none for
/// the neutral seat, an empty slot or a behaviour the part does not bind.
pub fn cast_targets(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    (slot, spell): (usize, AdventureSpell),
) -> Vec<Pos> {
    let player = seat.into().player();
    let hero = player.and_then(|player| hero_in_slot(state, player, slot).map(|h| (player, h)));
    match (hero, bound_spell(rules, spell)) {
        (Some((player, hero)), Some(spell)) => {
            legal_cast_targets(state, rules, Actor::Player(player), (hero, spell))
        }
        _ => Vec::new(),
    }
}

/// Each cast of Scuttle Boat, Dimension Door or, from Advanced, Town Portal (E09 T78b) that
/// `seat`'s heroes have a target for now (E08 T144a2): the hero's slot, the behaviour and its
/// targets in the query's order ([`legal_cast_targets`]: row order, Town Portal's town order),
/// by slot, then in the adventure part's order; none for the neutral seat. Built on every step of
/// a random game, so it asks only the slots that hold a hero (a list's places are dense) and the
/// behaviours the part binds.
pub fn targeted_casts(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
) -> Vec<(usize, AdventureSpell, Vec<Pos>)> {
    let mut casts = Vec::new();
    let Some(player) = seat.into().player() else {
        return casts;
    };
    let actor = Actor::Player(player);
    let heroes =
        (0..HERO_SLOTS).map_while(|slot| hero_in_slot(state, player, slot).map(|h| (slot, h)));
    for (slot, hero) in heroes {
        for &(spell, effect) in rules.adventure().spells() {
            if effect.targets() {
                let targets = legal_cast_targets(state, rules, actor, (hero, spell));
                if !targets.is_empty() {
                    casts.push((slot, effect, targets));
                }
            }
        }
    }
    casts
}

/// The core spell the adventure part binds to the behaviour `spell` (ADV-SPL-001: each behaviour
/// bound once), if it binds one.
fn bound_spell(rules: &GameRuleset, spell: AdventureSpell) -> Option<SpellId> {
    rules
        .adventure()
        .spells()
        .iter()
        .find(|&&(_, effect)| effect == spell)
        .map(|&(id, _)| id)
}

/// Fills `mask` with the legal map entries of `seat`: the commands [`legal_commands`] lists
/// (`EndTurn` while its turn runs, and [`BUILD_BOAT`] when it lists a `BuildBoat`, E08 T85b2b; a
/// hero's revisit entry when it lists the hero's `Revisit`, E08 T105b2; [`BUILD`] when it lists a
/// town's build, E09 T19c1, [`RECRUIT`] a town's recruitment, E09 T27, a [`TOWN_HEROES`] entry
/// a hero move of its kind, E09 T28a, a [`TAVERN_HIRE`] entry a hire of its slot, E09 T38a2,
/// [`TOWN_OPEN`] a town's opening, E09 T49a2, [`SPELL_BOOK`] a spell book's purchase, E09 T49b,
/// [`TOWN_MARKET`] a town's market window, E09 T58a2, a [`WAR_MACHINE`] entry a war machine's
/// purchase of its building, [`TOWN_BOAT`] a boat, E09 T59a, a [`TOWN_UNIVERSITY`] entry a
/// University's opening for its student, E09 T59b1, a [`TOWN_TRANSFORM`] entry a transformation of
/// its army's slot, E09 T59b2, a [`TOWN_UPGRADE`] entry an upgrade of its army's slot, E09 T70, a
/// [`CASTLE_GATE_BASE`] entry a gate of the town its slot's hero visits, E09 T79b (none for an
/// ally's visitor), a hero's [`DIG_BASE`] entry its dig, E09 T82b, a
/// hero's cast entry of Summon Boat, Fly or Water Walk its cast, E08 T144a2, and of Town Portal
/// below Advanced, E09 T78b; or with an open
/// decision its answers alone: `Decline`, and `Accept` while the offer stands,
/// E08 T15a; a level-up's `First` and `Second`, E08 T30; a hire dialog's purchases by their
/// creatures' places, E08 T95b), each hero slot with a tile to move to ([`legal_moves`]: none
/// with a decision open), and each hero's cast entry of Scuttle Boat, Dimension Door or, from
/// Advanced, Town Portal with a target ([`targeted_casts`], E08 T144a2, E09 T78b: none with a
/// decision open); none in the battle phase, where the listed commands are the battle's
/// and no hero moves, so none for the neutral seat.
pub fn legal_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    mask: &mut EntryMask,
) {
    let seat = seat.into();
    mask.fill(false);
    let listed = legal_commands(state, rules, seat.actor());
    let hire = listed_hire(state, rules, seat, &listed);
    for command in &listed {
        if let Some(entry) = command_entry(state, rules, seat, command, &hire) {
            mask[entry] = true;
        }
    }
    for slot in 0..HERO_SLOTS {
        mask[MOVE_BASE + slot] = moves(state, rules, seat, slot).is_some();
    }
    for (slot, spell, _) in targeted_casts(state, rules, seat) {
        mask[cast_entry(slot, spell)] = true;
    }
}

/// Fills `mask` (resized to the tile count) with the legal tiles of `seat` after choosing
/// `entry`: 0 alone after a legal entry that takes no tile (`EndTurn`, an answer, a revisit, a dig,
/// E09 T82b), the
/// reachable tiles of a hero's legal move but its own, the anchors of the Shipyards of the listed
/// `BuildBoat`s after [`BUILD_BOAT`] (E08 T85b2b), the entrances of the towns of the listed builds
/// after [`BUILD`] (E09 T19c1, [`town_tile`]) and of the listed recruitments after [`RECRUIT`]
/// (E09 T27), of the listed hero moves of a [`TOWN_HEROES`] entry's kind after it (E09 T28a), and
/// of the listed hires of a [`TAVERN_HIRE`] entry's slot after it (E09 T38a2), and of the listed
/// openings after [`TOWN_OPEN`] (E09 T49a2), and of the listed spell books' purchases after
/// [`SPELL_BOOK`] (E09 T49b), and of the listed market windows after [`TOWN_MARKET`] (E09 T58a2),
/// and of the listed purchases of a [`WAR_MACHINE`] entry's building and of the listed boats after
/// [`TOWN_BOAT`] (E09 T59a), and of the listed Universities' openings for a [`TOWN_UNIVERSITY`]
/// entry's student after it (E09 T59b1), and of the listed transformations of a
/// [`TOWN_TRANSFORM`] entry's army and slot after it (E09 T59b2), and of the listed upgrades of a
/// [`TOWN_UPGRADE`] entry's army and slot after it (E09 T70), and of the destinations of the
/// listed gates of a [`CASTLE_GATE_BASE`] entry's hero after it (E09 T79b), the targets of its hero's query after a cast entry of
/// Scuttle Boat
/// or Dimension Door ([`cast_targets`], E08 T144a2; 0 alone after a legal cast entry of another
/// spell), after one of Town Portal its targets from Advanced and 0 alone below where its cast
/// without a target is listed (E09 T78b); none after an illegal entry or in the battle phase (none
/// for the neutral seat).
pub fn tile_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    entry: usize,
    mask: &mut Vec<bool>,
) {
    let seat = seat.into();
    mask.clear();
    mask.resize(tile_count(state), false);
    if tileless(entry) {
        let listed = legal_commands(state, rules, seat.actor());
        let hire = listed_hire(state, rules, seat, &listed);
        mask[0] = listed
            .iter()
            .any(|command| command_entry(state, rules, seat, command, &hire) == Some(entry));
    } else if entry == BUILD_BOAT {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Adventure(AdventureCommand::BuildBoat { anchor, .. }) = command
                && let Some(index) = tile_index(state, anchor)
            {
                mask[index as usize] = true;
            }
        }
    } else if entry == BUILD || entry == RECRUIT {
        for command in legal_commands(state, rules, seat.actor()) {
            if let Some((town, _)) = town_command(entry, &command)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if let Some(change) = town_hero_move(entry) {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::Heroes {
                town,
                change: listed,
            }) = command
                && listed == change
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if let Some(slot) = tavern_slot(entry) {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::Hire { town, slot: listed }) = command
                && listed == slot
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if entry == TOWN_OPEN
        || entry == SPELL_BOOK
        || entry == TOWN_MARKET
        || entry == TOWN_BOAT
    {
        for command in legal_commands(state, rules, seat.actor()) {
            if let Some(town) = guild_command(entry, &command)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if machine_slot(entry).is_some() {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::BuyWarMachine { town, building }) = command
                && machine_entry(state, rules, town, building) == Some(entry)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if student_slot(entry).is_some() {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::University { town, hero }) = command
                && student_entry(state, town, hero) == Some(entry)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if transform_slot(entry).is_some() {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::Transform { town, army, slot }) = command
                && transform_entry(army, slot) == Some(entry)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if upgrade_slot(entry).is_some() {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::Upgrade {
                town, army, slot, ..
            }) = command
                && upgrade_entry(army, slot) == Some(entry)
                && let Some(index) = town_tile(state, town)
            {
                mask[index as usize] = true;
            }
        }
    } else if let Some(player) = gate_slot(entry).and(seat.player()) {
        for command in legal_commands(state, rules, seat.actor()) {
            if let GameCommand::Town(TownCommand::CastleGate { town, target }) = command
                && gate_entry(state, player, town) == Some(entry)
                && let Some(index) = town_tile(state, target)
            {
                mask[index as usize] = true;
            }
        }
    } else if let Some(cast) = cast_of(entry) {
        let targets = cast_targets(state, rules, seat, cast).into_iter();
        for index in targets.filter_map(|pos| tile_index(state, pos)) {
            mask[index as usize] = true;
        }
        // E09 T78b: Town Portal below Advanced (a tiled entry whose cast may go without a
        // target, TWN-TPT-002): 0 alone where its cast without a target is listed.
        if cast.1.untargeted() {
            mask[0] |= legal_commands(state, rules, seat.actor())
                .iter()
                .any(|command| {
                    matches!(command, GameCommand::Cast { target: None, .. })
                        && command_entry(state, rules, seat, command, &[]) == Some(entry)
                });
        }
    } else if let Some(reach) = entry
        .checked_sub(MOVE_BASE)
        .and_then(|slot| moves(state, rules, seat, slot))
    {
        for (pos, _) in reach.tiles() {
            if let Some(index) = tile_index(state, pos) {
                mask[index as usize] = true;
            }
        }
    }
}

/// Fills `mask` with the legal buildings of `seat` after choosing `entry` and `tile` (E09 T19c1):
/// after [`BUILD`] the buildings of the builds [`legal_commands`] lists for the town whose
/// entrance is `tile`, by their indices in its record (none for a tile with no such town), after
/// [`RECRUIT`] those of its recruitments (E09 T27); after another entry 0 alone when `tile` is in its tile mask ([`tile_mask`]); none otherwise, in the
/// battle phase or for the neutral seat.
pub fn building_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    entry: usize,
    tile: u32,
    mask: &mut BuildingMask,
) {
    let seat = seat.into();
    mask.fill(false);
    if entry == BUILD || entry == RECRUIT {
        let Some(at) = town_of_tile(state, tile) else {
            return;
        };
        for command in legal_commands(state, rules, seat.actor()) {
            if let Some((town, building)) = town_command(entry, &command)
                && town == at
            {
                mask[building.index()] = true;
            }
        }
    } else {
        let mut tiles = Vec::new();
        tile_mask(state, rules, seat, entry, &mut tiles);
        mask[0] = tiles.get(tile as usize).copied().unwrap_or(false);
    }
}

/// The town of `command` when it is the town command of `entry`: [`TOWN_OPEN`]'s opening (E09
/// T49a2), [`SPELL_BOOK`]'s purchase (E09 T49b), [`TOWN_MARKET`]'s window (E09 T58a2),
/// [`TOWN_BOAT`]'s boat (E09 T59a).
fn guild_command(entry: usize, command: &GameCommand) -> Option<TownId> {
    match *command {
        GameCommand::Town(TownCommand::Open { town }) if entry == TOWN_OPEN => Some(town),
        GameCommand::Town(TownCommand::BuySpellBook { town }) if entry == SPELL_BOOK => Some(town),
        GameCommand::Town(TownCommand::Market { town }) if entry == TOWN_MARKET => Some(town),
        GameCommand::Town(TownCommand::BuildBoat { town }) if entry == TOWN_BOAT => Some(town),
        _ => None,
    }
}

/// The place of a [`WAR_MACHINE`] entry among the buildings selling a war machine (E09 T59a); none
/// for another entry.
fn machine_slot(entry: usize) -> Option<usize> {
    entry.checked_sub(WAR_MACHINE).filter(|&k| k < WAR_MACHINES)
}

/// The buildings of `town`'s record that sell a war machine, in the record's order (E09 T59a;
/// TWN-SMT-001: a building with a `war_machine`, standing or not); none for a town the store
/// lacks.
fn machine_buildings<'a>(
    state: &'a GameState,
    rules: &'a GameRuleset,
    town: TownId,
) -> impl Iterator<Item = BuildingId> + 'a {
    let record = state
        .towns()
        .get(town)
        .and_then(|town| rules.towns().town(town.faction()));
    record.into_iter().flat_map(|record| {
        (0..)
            .map_while(BuildingId::from_index)
            .zip(&record.buildings)
            .filter(|(_, building)| building.war_machine.is_some())
            .map(|(id, _)| id)
    })
}

/// The [`WAR_MACHINE`] entry of a purchase at `building` of `town` (E09 T59a): its place among the
/// record's buildings selling a war machine, none past [`WAR_MACHINES`] or for a building that
/// sells none.
fn machine_entry(
    state: &GameState,
    rules: &GameRuleset,
    town: TownId,
    building: BuildingId,
) -> Option<usize> {
    machine_buildings(state, rules, town)
        .position(|id| id == building)
        .filter(|&k| k < WAR_MACHINES)
        .map(|k| WAR_MACHINE + k)
}

/// The place of a [`TOWN_UNIVERSITY`] entry among a town's students (E09 T59b1): 0 the visitor, 1
/// the garrison hero; none for another entry.
fn student_slot(entry: usize) -> Option<usize> {
    entry
        .checked_sub(TOWN_UNIVERSITY)
        .filter(|&k| k < TOWN_STUDENTS)
}

/// `town`'s students (E09 T59b1): its visitor and its garrison hero, any player's.
fn students(state: &GameState, town: TownId) -> [Option<HeroId>; TOWN_STUDENTS] {
    let adventure = state.adventure();
    [
        adventure.town_visitor(town),
        adventure.town_hero(town).map(|hero| hero.id),
    ]
}

/// The [`TOWN_UNIVERSITY`] entry of `town`'s University opened for `hero` (E09 T59b1): its place
/// among the town's [`students`], none for a hero that is neither.
fn student_entry(state: &GameState, town: TownId, hero: HeroId) -> Option<usize> {
    students(state, town)
        .iter()
        .position(|&student| student == Some(hero))
        .map(|k| TOWN_UNIVERSITY + k)
}

/// The army and slot of a [`TOWN_TRANSFORM`] entry (E09 T59b2); none for another entry.
fn transform_slot(entry: usize) -> Option<(TownArmy, u8)> {
    army_slot(entry, TOWN_TRANSFORM)
}

/// The [`TOWN_TRANSFORM`] entry of a transformation of `slot` of `army` (E09 T59b2); none for a
/// slot past [`ARMY_SLOTS`].
fn transform_entry(army: TownArmy, slot: u8) -> Option<usize> {
    army_entry(army, slot, TOWN_TRANSFORM)
}

/// The army and slot of a [`TOWN_UPGRADE`] entry (E09 T70); none for another entry.
fn upgrade_slot(entry: usize) -> Option<(TownArmy, u8)> {
    army_slot(entry, TOWN_UPGRADE)
}

/// The [`TOWN_UPGRADE`] entry of an upgrade of `slot` of `army` (E09 T70); none for a slot past
/// [`ARMY_SLOTS`].
fn upgrade_entry(army: TownArmy, slot: u8) -> Option<usize> {
    army_entry(army, slot, TOWN_UPGRADE)
}

/// The army and slot of an entry among the fourteen from `base` ([`TOWN_TRANSFORM`]'s,
/// [`TOWN_UPGRADE`]'s): the visitor's army's slots, then the upper bar's; none for another entry.
fn army_slot(entry: usize, base: usize) -> Option<(TownArmy, u8)> {
    let k = entry
        .checked_sub(base)
        .filter(|&k| k < TOWN_ARMIES * ARMY_SLOTS)?;
    let army = if k < ARMY_SLOTS {
        TownArmy::Visitor
    } else {
        TownArmy::Garrison
    };
    u8::try_from(k % ARMY_SLOTS).ok().map(|slot| (army, slot))
}

/// The entry among the fourteen from `base` of `slot` of `army` ([`army_slot`]'s inverse); none
/// for a slot past [`ARMY_SLOTS`].
fn army_entry(army: TownArmy, slot: u8, base: usize) -> Option<usize> {
    let a = match army {
        TownArmy::Visitor => 0,
        TownArmy::Garrison => ARMY_SLOTS,
    };
    below(usize::from(slot), ARMY_SLOTS, base + a)
}

/// The hero slot of a [`CASTLE_GATE_BASE`] entry (E09 T79b); none for another entry.
fn gate_slot(entry: usize) -> Option<usize> {
    entry
        .checked_sub(CASTLE_GATE_BASE)
        .filter(|&slot| slot < HERO_SLOTS)
}

/// The [`CASTLE_GATE_BASE`] entry of a gate at `town` for `player` (E09 T79b): its visitor's slot
/// ([`hero_slot`]); none for a town without a visitor, a visitor of another player's (an ally's at
/// `player`'s own town, `TWN-QUIRK-29`'s flag on: the command's, not the env's, design note §154)
/// or a hero past the slots.
fn gate_entry(state: &GameState, player: PlayerId, town: TownId) -> Option<usize> {
    let visitor = state.adventure().town_visitor(town);
    visitor
        .and_then(|hero| hero_slot(state, player, hero))
        .map(|slot| CASTLE_GATE_BASE + slot)
}

/// The town `hero` visits (E09 T79b): the town whose entrance it stands on, if it is that town's
/// visitor (TWN-VIS-002: not at a town of another team's); none otherwise.
fn visited_town(state: &GameState, hero: HeroId) -> Option<TownId> {
    let adventure = state.adventure();
    adventure
        .hero(hero)
        .and_then(|on| adventure.map().town_at(on.pos))
        .filter(|&town| adventure.town_visitor(town) == Some(hero))
}

/// The creature the stack in `slot` of `army` at `town` would become by its upgrade (E09 T70,
/// TWN-UPG-001), the army as `apply` names it (the town's visitor's, any player's, or its upper
/// bar's: the garrison hero's, else the town's garrison): since E09 T92d the army's hero's
/// specialty's target where `player`'s treasury holds its price (the original's town screen's
/// offer, HER-ADV-010), else the town's ([`h3_towns::upgrade_targets`]); none without a stack
/// there or an upgrade of it. The mask marks the entry for either target the listing lists, so
/// the one decoded is listed too; a stack whose town's and specialty's targets are both held
/// reaches the specialty's alone (the env's one entry a stack). Whose army it is, and the price,
/// are `apply`'s.
fn upgrade_target(
    state: &GameState,
    rules: &GameRuleset,
    (player, town, army, slot): (PlayerId, TownId, TownArmy, u8),
) -> Option<CreatureTypeId> {
    let adventure = state.adventure();
    let on = match army {
        TownArmy::Visitor => Some(adventure.hero(adventure.town_visitor(town)?)?),
        TownArmy::Garrison => adventure.town_hero(town),
    };
    let stacks = on.map_or_else(|| adventure.upper_bar(town), |on| &on.army[..]);
    let stack = stacks.iter().find(|stack| stack.slot == slot)?;
    let record = state.towns().get(town)?;
    let upgrades = h3_towns::town_upgrades(record, rules.towns());
    let details = on.and_then(|on| state.hero(on.id));
    let [specialty, own] =
        h3_towns::upgrade_targets(&upgrades, details, rules.core(), stack.creature);
    let treasury = state.treasury(player).unwrap_or(&[]);
    let held = |target: &CreatureTypeId| {
        h3_towns::upgrade_price(rules.core(), (stack.creature, *target), stack.count).all(
            |(resource, amount)| {
                treasury
                    .get(usize::from(resource.raw()))
                    .is_some_and(|&have| have >= amount)
            },
        )
    };
    specialty.filter(held).or(own)
}

/// The town and building of `command` when it is the town command of `entry`: [`BUILD`]'s build
/// (E09 T19c1), [`RECRUIT`]'s recruitment (E09 T27).
fn town_command(entry: usize, command: &GameCommand) -> Option<(TownId, BuildingId)> {
    match *command {
        GameCommand::Town(TownCommand::Build { town, building }) if entry == BUILD => {
            Some((town, building))
        }
        GameCommand::Town(TownCommand::Recruit { town, building }) if entry == RECRUIT => {
            Some((town, building))
        }
        _ => None,
    }
}

/// Fills `mask` with the legal entries of the battle phase for `seat` ([`battle_of`]): its
/// battle's ([`battle::legal_mask`]) for its side while that side is to act; none otherwise.
/// `legal` is scratch space.
pub fn battle_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    legal: &mut LegalCommands,
    mask: &mut battle::ActionMask,
) {
    mask.fill(false);
    if let Some((battle, side)) = battle_of(state, seat) {
        battle::legal_mask(battle, rules.battle(), side, legal, mask);
    }
}

/// Fills `mask` with the legal spells of the battle phase for `seat` after `entry`
/// ([`battle::spell_mask`]); none outside a battle.
pub fn spell_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    entry: usize,
    legal: &mut LegalCommands,
    mask: &mut battle::SpellMask,
) {
    mask.fill(false);
    if let Some((battle, side)) = battle_of(state, seat) {
        battle::spell_mask(battle, rules.battle(), side, entry, legal, mask);
    }
}

/// Fills `mask` with the legal targets of the battle phase for `seat` after `entry` and
/// `spell` ([`battle::target_mask`]); none outside a battle.
pub fn target_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    prefix: (usize, u16),
    legal: &mut LegalCommands,
    mask: &mut battle::TargetMask,
) {
    mask.fill(false);
    if let Some((battle, side)) = battle_of(state, seat) {
        battle::target_mask(battle, rules.battle(), side, prefix, legal, mask);
    }
}

/// Fills `mask` with the legal second targets of the battle phase for `seat` after `entry`,
/// `spell` and `target` ([`battle::second_mask`]); none outside a battle.
pub fn second_mask(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    prefix: (usize, u16, u16),
    legal: &mut LegalCommands,
    mask: &mut battle::TargetMask,
) {
    mask.fill(false);
    if let Some((battle, side)) = battle_of(state, seat) {
        battle::second_mask(battle, rules.battle(), side, prefix, legal, mask);
    }
}

/// Whether `entry` takes no tile: `EndTurn`, an answer (a hire dialog's purchase too; since E08
/// T135a the trades' and services'), a revisit (E08 T105b2) or a cast of Summon Boat, Fly or Water
/// Walk (E08 T144a2), or a town's artifact sale (E09 T58b), or a dig (E09 T82b); not
/// [`TOWN_OPEN`] (E09 T49a2), [`SPELL_BOOK`] (E09 T49b), [`TOWN_MARKET`] (E09 T58a2) nor the
/// services' (E09 T59a).
const fn tileless(entry: usize) -> bool {
    entry == END_TURN
        || (entry >= ACCEPT && entry < BUILD_BOAT)
        || (entry >= HIRE_BASE && entry < BUILD)
        || (entry >= MARKET_TRADE && entry < TOWN_OPEN)
        || (entry >= CAST_BASE
            && entry < TOWN_MARKET
            && !AdventureSpell::ALL[(entry - CAST_BASE) % CAST_SPELLS].targets())
        || (entry >= MARKET_SELL_ARTIFACT && entry < WAR_MACHINE)
        || (entry >= DIG_BASE && entry < ENTRY_COUNT)
}

/// The [`MARKET_SELL_ARTIFACT`] entry of an artifact's sale at `place` (E09 T58b): none for a
/// worn position from [`SALE_WORN`] or a backpack index from [`SALE_BACKPACK`].
const fn sale_entry(place: ArtifactPlace) -> Option<usize> {
    match place {
        ArtifactPlace::Worn(at) => below(at.0, SALE_WORN, MARKET_SELL_ARTIFACT),
        ArtifactPlace::Backpack(i) => below(i, SALE_BACKPACK, MARKET_SELL_ARTIFACT + SALE_WORN),
    }
}

/// The place a [`MARKET_SELL_ARTIFACT`] entry names (E09 T58b): the worn position, then the
/// backpack's index; `entry` from [`MARKET_SELL_ARTIFACT`], below [`WAR_MACHINE`].
const fn sale_place(entry: usize) -> ArtifactPlace {
    let at = entry - MARKET_SELL_ARTIFACT;
    if at < SALE_WORN {
        ArtifactPlace::Worn(Position(at))
    } else {
        ArtifactPlace::Backpack(at - SALE_WORN)
    }
}

/// The [`CAST_BASE`] entry of the hero in `slot` casting the adventure spell of behaviour `spell`
/// (E08 T144a2).
fn cast_entry(slot: usize, spell: AdventureSpell) -> usize {
    CAST_BASE + slot * CAST_SPELLS + usize::from(spell.code())
}

/// The hero slot and the behaviour of a cast entry (E08 T144a2, [`cast_entry`]'s inverse); none
/// for another entry.
fn cast_of(entry: usize) -> Option<(usize, AdventureSpell)> {
    let at = entry
        .checked_sub(CAST_BASE)
        .filter(|&at| at < HERO_SLOTS * CAST_SPELLS)?;
    Some((at / CAST_SPELLS, AdventureSpell::ALL[at % CAST_SPELLS]))
}

/// Whether tile 0 is one of the targets of the hero in `slot` casting `spell` now (E09 T78b,
/// [`cast_targets`]): Town Portal's tile 0 names its cast without a target otherwise.
fn targets_tile_0(
    state: &GameState,
    rules: &GameRuleset,
    seat: Seat,
    slot: usize,
    spell: AdventureSpell,
) -> bool {
    let first = tile_pos(state, 0);
    cast_targets(state, rules, seat, (slot, spell))
        .into_iter()
        .any(|pos| Some(pos) == first)
}

/// The [`MARKET_TRADE`] entry of the pair (`give`, `take`) (E08 T135a): `MARKET_TRADE + give ×
/// 6` plus the place of `take` among the other resources, in the core's order; none for a
/// resource past the first [`MARKET_RESOURCES`] or a resource for itself.
pub const fn trade_entry(give: ResourceId, take: ResourceId) -> Option<usize> {
    let (give, take) = (give.index(), take.index());
    if give >= MARKET_RESOURCES || take >= MARKET_RESOURCES || give == take {
        return None;
    }
    let other = if take > give { take - 1 } else { take };
    Some(MARKET_TRADE + give * (MARKET_RESOURCES - 1) + other)
}

/// The pair at `index` among [`MARKET_TRADE`]'s entries (E08 T135a): the given and the wanted
/// resource ([`trade_entry`]'s inverse); none past [`MARKET_PAIRS`].
pub fn market_pair(index: usize) -> Option<(ResourceId, ResourceId)> {
    if index >= MARKET_PAIRS {
        return None;
    }
    let give = index / (MARKET_RESOURCES - 1);
    let other = index % (MARKET_RESOURCES - 1);
    let take = if other >= give { other + 1 } else { other };
    let resource = |at: usize| ResourceId::from_index(at).unwrap_or_default();
    Some((resource(give), resource(take)))
}

/// The entry of `answer` by its role (E08 T63a; the module's table): an offer's acceptance; a
/// declined offer, a closed meeting, army dialog or hire dialog (E08 T95b), a School or a
/// University left; the first or the second of a level-up's, a chest's, the Arena's or a School's
/// answers; a University's purchase of one of its first [`UNIVERSITY_SLOTS`] slots (none for a
/// later one); since version 13 (E09 T39a) a map Tavern's `Close` the closing role, its hire of
/// slot 0 the first, of slot 1 the second (none for another slot); since version 14 (E08 T133b) a
/// market's `Leave` the closing role (none for its other answers until T135a); since version 15
/// (E08 T134a) an Altar's `Leave` the closing role (none for its sacrifices until T135a); since
/// version 16 (E08 T134b1) a Hill Fort's `Leave` the closing role; since version 17 (E08 T135a)
/// a market's trade of one lot by its pair ([`trade_entry`]: none for another lot or a pair past
/// the entries), its sale of one lot by its slot and its purchase by its entry (whatever the
/// resource: the listed one is the cost resource's, [`encode`] names no other), an Altar's
/// sacrifices by their kind (whatever the set: the listed one is the all), a Hill Fort's upgrade
/// by its slot and its `All` (none for a slot or an entry past the entries); since version 23 (E09
/// T58b) a town's artifact sale by its place ([`sale_entry`], whatever the resource, as the
/// sale's: none for a place past the entries). None for a hire
/// dialog's purchase, whose entry is its creature's place in the dialog's source, which the answer
/// does not carry ([`hire_entry`], E08 T95b), and for a market's transfer.
pub const fn answer_entry(answer: Answer) -> Option<usize> {
    match answer {
        Answer::Offer(Consent::Accept) => Some(ACCEPT),
        Answer::Offer(Consent::Decline)
        | Answer::Close
        | Answer::School(SchoolChoice::Leave)
        | Answer::University(UniversityAnswer::Leave)
        | Answer::Hire(HireAnswer::Close)
        | Answer::Tavern(TavernAnswer::Close)
        | Answer::Market(MarketAnswer::Leave)
        | Answer::Altar(AltarAnswer::Leave)
        | Answer::HillFort(HillFortAnswer::Leave) => Some(DECLINE),
        Answer::LevelUp(SkillOffer::First)
        | Answer::Chest(ChestChoice::Gold)
        | Answer::Arena(ArenaChoice::Attack)
        | Answer::School(SchoolChoice::First)
        | Answer::Tavern(TavernAnswer::Hire { slot: 0 }) => Some(FIRST),
        Answer::LevelUp(SkillOffer::Second)
        | Answer::Chest(ChestChoice::Experience)
        | Answer::Arena(ArenaChoice::Defense)
        | Answer::School(SchoolChoice::Second)
        | Answer::Tavern(TavernAnswer::Hire { slot: 1 }) => Some(SECOND),
        Answer::University(UniversityAnswer::Buy(slot)) => {
            let slot = slot as usize;
            if slot < UNIVERSITY_SLOTS {
                Some(BUY_BASE + slot)
            } else {
                None
            }
        }
        Answer::Market(MarketAnswer::Trade {
            give,
            take,
            lots: 1,
        }) => trade_entry(give, take),
        Answer::Market(MarketAnswer::Sell { slot, lots: 1, .. }) => {
            below(slot as usize, ARMY_SLOTS, MARKET_SELL)
        }
        Answer::Market(MarketAnswer::Buy { entry, .. }) => {
            below(entry as usize, MARKET_STOCK, MARKET_BUY)
        }
        Answer::Altar(AltarAnswer::Artifacts(_)) => Some(ALTAR_ARTIFACTS),
        Answer::Altar(AltarAnswer::Creatures(_)) => Some(ALTAR_CREATURES),
        Answer::HillFort(HillFortAnswer::Upgrade(slot)) => {
            below(slot as usize, ARMY_SLOTS, HILL_FORT_UPGRADE)
        }
        Answer::HillFort(HillFortAnswer::All) => Some(HILL_FORT_ALL),
        Answer::Market(MarketAnswer::SellArtifact { place, .. }) => sale_entry(place),
        // F5 (GAM-DEC-014): a walk's stop has no entry; the env moves with `MoveHero` and holds no
        // walk.
        Answer::Hire(HireAnswer::Buy { .. })
        | Answer::Tavern(TavernAnswer::Hire { .. })
        | Answer::Market(_)
        | Answer::Stop => None,
    }
}

/// `base + at` for an `at` below `count`; none past it.
const fn below(at: usize, count: usize, base: usize) -> Option<usize> {
    if at < count { Some(base + at) } else { None }
}

/// Whether `answer`'s entry names one answer of its role among several (E08 T135a: a market's
/// sale or purchase, whose resource the entry leaves to the listing; an Altar's sacrifice, whose
/// set or amounts it does): [`encode`] gives its entry only for the answer [`legal_commands`]
/// lists.
const fn listed_only(answer: &Answer) -> bool {
    matches!(
        answer,
        Answer::Market(
            MarketAnswer::Sell { .. }
                | MarketAnswer::Buy { .. }
                | MarketAnswer::SellArtifact { .. }
        ) | Answer::Altar(AltarAnswer::Artifacts(_) | AltarAnswer::Creatures(_))
    )
}

/// The answer the trade's or service's entry `entry` (from [`MARKET_TRADE`], below
/// [`TOWN_OPEN`]; since E09 T58b from [`MARKET_SELL_ARTIFACT`] too) names when [`legal_commands`]
/// lists none of its role (E08 T135a): the trade of one lot of its pair, the sale of one lot of
/// its slot's stack, the purchase of its entry and the artifact's sale at its place in the market
/// parameters' cost resource (resource 0 without the parameters, where no market opens), the
/// Hill Fort's upgrade of its slot or `All`, which `apply` accepts or rejects with the reason (no
/// decision, the wrong kind, the price, the lot, the stack, the place), or an Altar's empty
/// sacrifice, which it rejects.
fn service_answer(rules: &GameRuleset, entry: usize) -> Answer {
    let cost = rules
        .adventure()
        .params()
        .market()
        .map_or(ResourceId::default(), MarketParams::cost);
    // Each base's entries are fewer than 256.
    let slot = |base: usize| u8::try_from(entry - base).unwrap_or(u8::MAX);
    match entry {
        _ if entry >= MARKET_SELL_ARTIFACT => Answer::Market(MarketAnswer::SellArtifact {
            place: sale_place(entry),
            take: cost,
        }),
        ALTAR_ARTIFACTS => Answer::Altar(AltarAnswer::Artifacts(AltarPlaces::NONE)),
        ALTAR_CREATURES => Answer::Altar(AltarAnswer::Creatures([0; ALTAR_SLOTS])),
        HILL_FORT_ALL => Answer::HillFort(HillFortAnswer::All),
        _ if entry >= HILL_FORT_UPGRADE => {
            Answer::HillFort(HillFortAnswer::Upgrade(slot(HILL_FORT_UPGRADE)))
        }
        _ if entry >= MARKET_BUY => Answer::Market(MarketAnswer::Buy {
            entry: slot(MARKET_BUY),
            pay: cost,
        }),
        _ if entry >= MARKET_SELL => Answer::Market(MarketAnswer::Sell {
            slot: slot(MARKET_SELL),
            take: cost,
            lots: 1,
        }),
        _ => {
            let (give, take) = market_pair(entry - MARKET_TRADE).unwrap_or_default();
            Answer::Market(MarketAnswer::Trade {
                give,
                take,
                lots: 1,
            })
        }
    }
}

/// The creatures of `player`'s open hire dialog in its source's order (E08 T95b): its source's
/// stock (`GameState::hire_dialog`, `GameState::hire_stock`: since E09 T27 a town's too), as its owner's view
/// (`DecisionView::Hire`) lists them; none when its first open decision is no hire dialog. Read
/// only for a hire entry or a listed purchase ([`listed_hire`]).
fn hire_creatures(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<CreatureTypeId> {
    state
        .hire_dialog(player)
        .and_then(|dialog| state.hire_stock(rules, dialog))
        .unwrap_or_default()
        .into_iter()
        .map(|(creature, _)| creature)
        .collect()
}

/// [`hire_creatures`] of `seat`'s player when `listed`, its legal commands, hold a hire dialog's
/// purchase; none otherwise, without reading the view.
fn listed_hire(
    state: &GameState,
    rules: &GameRuleset,
    seat: Seat,
    listed: &[GameCommand],
) -> Vec<CreatureTypeId> {
    let buys = listed.iter().any(|command| {
        matches!(
            command,
            GameCommand::Answer(Answer::Hire(HireAnswer::Buy { .. }))
        )
    });
    match seat.player() {
        Some(player) if buys => hire_creatures(state, rules, player),
        _ => Vec::new(),
    }
}

/// The entry of a hire dialog's purchase of `creature` (E08 T95b): its place among `hire`, the
/// dialog's creatures in its source's order ([`hire_creatures`]); none past [`HIRE_SLOTS`] or for
/// a creature the dialog does not sell.
fn hire_entry(hire: &[CreatureTypeId], creature: CreatureTypeId) -> Option<usize> {
    hire.iter()
        .take(HIRE_SLOTS)
        .position(|&sold| sold == creature)
        .map(|place| HIRE_BASE + place)
}

/// The answer the hire entry of `place` names for `player` (E08 T95b): a `Buy` of the
/// creature in `place` of its open hire dialog, in its source's order, of the most, the amount of
/// the `Buy` [`legal_commands`] lists for it; while none is listed (its most is 0: no count left,
/// no room, the treasury short; or the game waits) a `Buy` of 0 of it, and with no creature in
/// that place (no hire dialog open, or `place` past its source's creatures) a `Buy` of 0 of
/// creature handle 0, a placeholder: each of which `apply` rejects (the amount, no decision, the
/// wrong kind or a creature the source does not sell).
fn hire_answer(state: &GameState, rules: &GameRuleset, player: PlayerId, place: usize) -> Answer {
    let creature = hire_creatures(state, rules, player).get(place).copied();
    let amount = creature.and_then(|creature| {
        legal_commands(state, rules, Actor::Player(player))
            .into_iter()
            .find_map(|command| match command {
                GameCommand::Answer(Answer::Hire(HireAnswer::Buy {
                    creature: listed,
                    amount,
                })) if listed == creature => Some(amount),
                _ => None,
            })
    });
    Answer::Hire(HireAnswer::Buy {
        creature: creature.unwrap_or_default(),
        amount: amount.unwrap_or(0),
    })
}

/// The answer an answer entry names for `player` (E08 T63a): the answer of its role that
/// [`legal_commands`] lists for its open decision, else the entry's answer to an offer or a
/// level-up, or its purchase, which `apply` rejects with the reason (no decision, the wrong
/// kind, the slot or the price), or since E08 T135a a trade's or service's
/// ([`service_answer`]); a hire entry's: [`hire_answer`] (E08 T95b).
fn answer_of(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    entry: usize,
) -> Option<Answer> {
    if let Some(place) = entry
        .checked_sub(HIRE_BASE)
        .filter(|&place| place < HIRE_SLOTS)
    {
        return Some(hire_answer(state, rules, player, place));
    }
    legal_commands(state, rules, Actor::Player(player))
        .into_iter()
        .find_map(|command| match command {
            GameCommand::Answer(answer) if answer_entry(answer) == Some(entry) => Some(answer),
            _ => None,
        })
        .or_else(|| match entry {
            ACCEPT => Some(Answer::Offer(Consent::Accept)),
            DECLINE => Some(Answer::Offer(Consent::Decline)),
            FIRST => Some(Answer::LevelUp(SkillOffer::First)),
            SECOND => Some(Answer::LevelUp(SkillOffer::Second)),
            _ if entry >= MARKET_TRADE => Some(service_answer(rules, entry)),
            _ => u8::try_from(entry - BUY_BASE)
                .ok()
                .map(|slot| Answer::University(UniversityAnswer::Buy(slot))),
        })
}

/// The entry of a command that takes no tile: `EndTurn` or an answer ([`answer_entry`]; a hire
/// dialog's purchase by its creature's place among `hire`, the dialog's creatures, [`hire_entry`]).
fn tileless_entry(command: &GameCommand, hire: &[CreatureTypeId]) -> Option<usize> {
    match command {
        GameCommand::EndTurn => Some(END_TURN),
        GameCommand::Answer(Answer::Hire(HireAnswer::Buy { creature, .. })) => {
            hire_entry(hire, *creature)
        }
        GameCommand::Answer(answer) => answer_entry(*answer),
        // E08 T51a: the management commands have no entry (decision 99: the AI lane's call); a
        // town's build takes a tile ([`command_entry`]'s, E09 T19c1); the system's own commands
        // (E16 M5 T14) are the host's, never listed for a seat. A cast on the map (E08 T142a)
        // takes its hero's slot ([`command_entry`]'s, E08 T144a2), and so does the Castle Gate,
        // its visitor's (E09 T79b), and a hero's dig its own (E09 T82b). A player's Quick Combat
        // (E24 M8 T6c, GAM-BAT-017) is a setting, never listed.
        GameCommand::Adventure(_)
        | GameCommand::Battle(_)
        | GameCommand::Manage(_)
        | GameCommand::Town(_)
        | GameCommand::Cast { .. }
        | GameCommand::System(_)
        | GameCommand::QuickCombat { .. } => None,
    }
}

/// The entry of a command [`legal_commands`] lists outside a battle for `seat`:
/// [`tileless_entry`]'s (with `hire`, the open hire dialog's creatures), [`BUILD_BOAT`] for a
/// `BuildBoat` (E08 T85b2b), a `Revisit`'s by its hero's slot ([`revisit_entry`], E08 T105b2),
/// [`BUILD`] for a town's build (E09 T19c1), [`RECRUIT`] for its recruitment (E09 T27), a
/// [`TOWN_HEROES`] entry for a hero move (E09 T28a), a [`TAVERN_HIRE`] entry for a hire (E09
/// T38a2), [`TOWN_OPEN`] for an opening (E09 T49a2), [`SPELL_BOOK`] for a spell book's
/// purchase (E09 T49b), [`TOWN_MARKET`] for a market window (E09 T58a2), a [`WAR_MACHINE`] entry
/// for a war machine's purchase by its building's place ([`machine_entry`]) and [`TOWN_BOAT`] for
/// a boat (E09 T59a), a [`TOWN_UNIVERSITY`] entry for a University's opening by its student's
/// place ([`student_entry`], E09 T59b1), a [`TOWN_TRANSFORM`] entry for a transformation by its
/// army and slot ([`transform_entry`], E09 T59b2), a [`TOWN_UPGRADE`] entry for an upgrade by its
/// army and slot ([`upgrade_entry`], E09 T70), a [`CASTLE_GATE_BASE`] entry for a gate by its
/// visitor's slot ([`gate_entry`], E09 T79b: none for an ally's visitor), a dig's by its hero's
/// slot ([`dig_entry`], E09 T82b), or a cast's by its hero's slot and its spell's behaviour (E08 T144a2,
/// [`cast_command_entry`]; `legal_commands` lists those without a target).
fn command_entry(
    state: &GameState,
    rules: &GameRuleset,
    seat: Seat,
    command: &GameCommand,
    hire: &[CreatureTypeId],
) -> Option<usize> {
    match command {
        GameCommand::Cast { hero, spell, .. } => seat
            .player()
            .and_then(|player| cast_command_entry(state, rules, player, *hero, *spell)),
        GameCommand::Adventure(AdventureCommand::BuildBoat { .. }) => Some(BUILD_BOAT),
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            revisit_entry(state, seat.player()?, *hero)
        }
        GameCommand::Adventure(AdventureCommand::Dig { hero }) => {
            dig_entry(state, seat.player()?, *hero)
        }
        GameCommand::Town(TownCommand::Build { .. }) => Some(BUILD),
        GameCommand::Town(TownCommand::Recruit { .. }) => Some(RECRUIT),
        GameCommand::Town(TownCommand::Heroes { change, .. }) => {
            Some(TOWN_HEROES + town_hero_index(*change))
        }
        GameCommand::Town(TownCommand::Hire { slot, .. }) => tavern_entry(*slot),
        GameCommand::Town(TownCommand::Open { .. }) => Some(TOWN_OPEN),
        GameCommand::Town(TownCommand::BuySpellBook { .. }) => Some(SPELL_BOOK),
        GameCommand::Town(TownCommand::Market { .. }) => Some(TOWN_MARKET),
        GameCommand::Town(TownCommand::BuyWarMachine { town, building }) => {
            machine_entry(state, rules, *town, *building)
        }
        GameCommand::Town(TownCommand::BuildBoat { .. }) => Some(TOWN_BOAT),
        GameCommand::Town(TownCommand::University { town, hero }) => {
            student_entry(state, *town, *hero)
        }
        GameCommand::Town(TownCommand::Transform { army, slot, .. }) => {
            transform_entry(*army, *slot)
        }
        GameCommand::Town(TownCommand::Upgrade { army, slot, .. }) => upgrade_entry(*army, *slot),
        GameCommand::Town(TownCommand::CastleGate { town, .. }) => {
            gate_entry(state, seat.player()?, *town)
        }
        other => tileless_entry(other, hire),
    }
}

/// The place of `change` among [`TOWN_HERO_MOVES`] (E09 T28a).
const fn town_hero_index(change: TownHeroChange) -> usize {
    match change {
        TownHeroChange::Enter => 0,
        TownHeroChange::Leave => 1,
        TownHeroChange::Swap => 2,
    }
}

/// The hero move of a [`TOWN_HEROES`] entry (E09 T28a); none for another entry.
fn town_hero_move(entry: usize) -> Option<TownHeroChange> {
    entry
        .checked_sub(TOWN_HEROES)
        .and_then(|m| TOWN_HERO_MOVES.get(m).copied())
}

/// The [`TAVERN_HIRE`] entry of a hire of tavern slot `slot` (E09 T38a2); none past the slots.
fn tavern_entry(slot: u8) -> Option<usize> {
    let slot = usize::from(slot);
    (slot < TAVERN_SLOTS).then_some(TAVERN_HIRE + slot)
}

/// The tavern slot of a [`TAVERN_HIRE`] entry (E09 T38a2); none for another entry.
fn tavern_slot(entry: usize) -> Option<u8> {
    entry
        .checked_sub(TAVERN_HIRE)
        .filter(|&s| s < TAVERN_SLOTS)
        .and_then(|s| u8::try_from(s).ok())
}

/// The revisit entry of `player`'s hero `hero` (E08 T105b2): [`REVISIT_BASE`] plus its slot among
/// the player's heroes ([`hero_in_slot`]'s order: since version 19 its place in the player's
/// list, `h3_adventure::HeroOnMap::listed`); none for a hero past the slots, off the map or
/// another player's.
fn revisit_entry(state: &GameState, player: PlayerId, hero: HeroId) -> Option<usize> {
    hero_slot(state, player, hero).map(|slot| REVISIT_BASE + slot)
}

/// The dig entry of `player`'s hero `hero` (E09 T82b): [`DIG_BASE`] plus its slot among the
/// player's heroes, as [`revisit_entry`]'s; none for a hero past the slots, off the map or another
/// player's.
fn dig_entry(state: &GameState, player: PlayerId, hero: HeroId) -> Option<usize> {
    hero_slot(state, player, hero).map(|slot| DIG_BASE + slot)
}

/// The slot of `player`'s hero `hero` ([`hero_in_slot`]'s inverse: its place in the player's list,
/// `h3_adventure::HeroOnMap::listed`); none for a hero past the slots, off the map or another
/// player's.
fn hero_slot(state: &GameState, player: PlayerId, hero: HeroId) -> Option<usize> {
    state
        .adventure()
        .hero(hero)
        .filter(|h| h.owner == player)
        .and_then(|h| usize::try_from(h.listed).ok())
        .filter(|&slot| slot < HERO_SLOTS)
}

/// The cast entry of `player`'s hero `hero` casting `spell` (E08 T144a2): its slot's entry of the
/// behaviour the adventure part binds to the spell; none for a spell the part does not bind or a
/// hero without a slot ([`hero_slot`]).
fn cast_command_entry(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    hero: HeroId,
    spell: SpellId,
) -> Option<usize> {
    (rules.adventure().adventure_spell(spell))
        .zip(hero_slot(state, player, hero))
        .map(|(effect, slot)| cast_entry(slot, effect))
}

/// The `BuildBoat` of `player` at the Shipyard anchored on `anchor` (E08 T85b2b): one the
/// adventure lets it use now (`AdventureState::buildable_shipyards`: its own or an ally's, the
/// boat tile free), the first in object order; the game's own checks (the turn, an open
/// decision, the price) are `apply`'s.
fn build_boat(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    anchor: Pos,
) -> Option<GameCommand> {
    state
        .adventure()
        .buildable_shipyards(rules.adventure(), player)
        .find(|&(_, at, _)| at == anchor)
        .map(|(object_type, anchor, _)| {
            GameCommand::Adventure(AdventureCommand::BuildBoat {
                object_type,
                anchor,
            })
        })
}

/// The command `seat` issues with `action`, if the action names one. In the map phase:
/// `EndTurn` or an answer with tile 0 (a hire entry's: [`hire_answer`], E08 T95b), a `Revisit` of
/// the hero in its entry's slot with tile 0 (E08 T105b2), a `Dig` of the hero in a [`DIG_BASE`]
/// entry's slot with tile 0 (E09 T82b), a move of one of its player's heroes to
/// a tile its reachable-tiles query lists (not its own) along the query's path, a `BuildBoat`
/// at a Shipyard its player may use, anchored on the tile ([`build_boat`], E08 T85b2b), or a
/// town's build of the building at the building head's index in the town whose entrance is the
/// tile (E09 T19c1), or since E09 T27 its recruitment there, or since E09 T28a a hero's move
/// between its bars of a [`TOWN_HEROES`] entry's kind (building 0), or since E09 T38a2 its hire of
/// the hero in the player's tavern slot of a [`TAVERN_HIRE`] entry (building 0), or since E09
/// T49a2 its opening with [`TOWN_OPEN`] (building 0), or since E09 T49b its spell book's purchase
/// with [`SPELL_BOOK`] (building 0), or since E09 T58a2 its market window with [`TOWN_MARKET`]
/// (building 0), or since E09 T59a its war machine's purchase at its record's building of a
/// [`WAR_MACHINE`] entry's place and its boat with [`TOWN_BOAT`] (building 0), or since E09 T59b1
/// its University's opening for its visitor or garrison hero of a [`TOWN_UNIVERSITY`] entry's
/// place (building 0), or since E09 T59b2 its transformation of a [`TOWN_TRANSFORM`] entry's army
/// and slot (building 0), or since E09 T70 its upgrade of a [`TOWN_UPGRADE`] entry's army and slot
/// into the town's upgrade of the stack's creature (building 0; none without a stack the town
/// upgrades), or since E09 T79b the gate of the town the hero in a [`CASTLE_GATE_BASE`] entry's
/// slot visits to the town whose entrance is the tile (building 0; none for a hero visiting no
/// town; the destination, whichever town it is, `apply`'s to check), or since E08 T144a2
/// a cast of its entry's hero and
/// behaviour's bound spell (building 0): Scuttle Boat and Dimension Door at the tile, whichever
/// it is (their target is `apply`'s to check, as the cast's other conditions), the others with
/// tile 0 alone (a building other than 0 with another entry names none), since E09 T78b Town
/// Portal at the tile but at tile 0 without a target unless tile 0 is one of its hero's targets
/// ([`cast_targets`]: below Advanced it has none); none for the neutral
/// seat. In the battle phase: the battle command the battle's encoding decodes the
/// action to ([`battle::decode`]), for the seat's battle ([`battle_of`]). Whether the command may
/// be issued now (whose turn it is, an open decision, the price, the side to act) is `apply`'s.
pub fn decode(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    action: Action,
) -> Option<GameCommand> {
    let seat = seat.into();
    let action = match action {
        Action::Adventure(action) => action,
        Action::Battle(action) => {
            let (battle, _) = battle_of(state, seat)?;
            return battle::decode(battle, rules.battle(), action).map(GameCommand::Battle);
        }
    };
    let player = seat.player()?;
    if let Some(change) = town_hero_move(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        return (action.building == 0)
            .then_some(GameCommand::Town(TownCommand::Heroes { town, change }));
    }
    if let Some(slot) = tavern_slot(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        return (action.building == 0)
            .then_some(GameCommand::Town(TownCommand::Hire { town, slot }));
    }
    if action.entry == TOWN_OPEN
        || action.entry == SPELL_BOOK
        || action.entry == TOWN_MARKET
        || action.entry == TOWN_BOAT
    {
        let town = town_of_tile(state, action.tile)?;
        let command = match action.entry {
            TOWN_OPEN => TownCommand::Open { town },
            SPELL_BOOK => TownCommand::BuySpellBook { town },
            TOWN_MARKET => TownCommand::Market { town },
            _ => TownCommand::BuildBoat { town },
        };
        return (action.building == 0).then_some(GameCommand::Town(command));
    }
    if let Some(k) = machine_slot(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        let building = machine_buildings(state, rules, town).nth(k)?;
        return (action.building == 0).then_some(GameCommand::Town(TownCommand::BuyWarMachine {
            town,
            building,
        }));
    }
    if let Some(k) = student_slot(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        let hero = students(state, town)[k]?;
        return (action.building == 0)
            .then_some(GameCommand::Town(TownCommand::University { town, hero }));
    }
    if let Some((army, slot)) = transform_slot(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        return (action.building == 0).then_some(GameCommand::Town(TownCommand::Transform {
            town,
            army,
            slot,
        }));
    }
    if let Some((army, slot)) = upgrade_slot(action.entry) {
        let town = town_of_tile(state, action.tile)?;
        let target = upgrade_target(state, rules, (player, town, army, slot))?;
        return (action.building == 0).then_some(GameCommand::Town(TownCommand::Upgrade {
            town,
            army,
            slot,
            target,
        }));
    }
    if let Some(slot) = gate_slot(action.entry) {
        let town = visited_town(state, hero_in_slot(state, player, slot)?)?;
        let target = town_of_tile(state, action.tile)?;
        return (action.building == 0)
            .then_some(GameCommand::Town(TownCommand::CastleGate { town, target }));
    }
    if action.entry == BUILD || action.entry == RECRUIT {
        let town = town_of_tile(state, action.tile)?;
        let building = BuildingId::from_index(usize::from(action.building))?;
        return Some(GameCommand::Town(if action.entry == BUILD {
            TownCommand::Build { town, building }
        } else {
            TownCommand::Recruit { town, building }
        }));
    }
    if action.building != 0 {
        return None;
    }
    if let Some((slot, effect)) = cast_of(action.entry) {
        let hero = hero_in_slot(state, player, slot)?;
        let target = match (effect.targets(), action.tile) {
            (true, 0)
                if effect.untargeted() && !targets_tile_0(state, rules, seat, slot, effect) =>
            {
                None
            }
            (true, tile) => Some(tile_pos(state, tile)?),
            (false, 0) => None,
            (false, _) => return None,
        };
        return bound_spell(rules, effect).map(|spell| GameCommand::Cast {
            hero,
            spell,
            target,
        });
    }
    if tileless(action.entry) {
        if action.tile != 0 {
            return None;
        }
        let revisit = action.entry.checked_sub(REVISIT_BASE);
        if let Some(slot) = revisit.filter(|&slot| slot < HERO_SLOTS) {
            let hero = hero_in_slot(state, player, slot)?;
            return Some(GameCommand::Adventure(AdventureCommand::Revisit { hero }));
        }
        if let Some(slot) = action.entry.checked_sub(DIG_BASE) {
            let hero = hero_in_slot(state, player, slot)?;
            return Some(GameCommand::Adventure(AdventureCommand::Dig { hero }));
        }
        if action.entry == END_TURN {
            return Some(GameCommand::EndTurn);
        }
        return answer_of(state, rules, player, action.entry).map(GameCommand::Answer);
    }
    if action.entry == BUILD_BOAT {
        return build_boat(state, rules, player, tile_pos(state, action.tile)?);
    }
    let hero = hero_in_slot(state, player, action.entry.checked_sub(MOVE_BASE)?)?;
    let to = tile_pos(state, action.tile)?;
    let reach = state
        .adventure()
        .reach(rules.core(), rules.adventure(), state.heroes(), hero)?;
    let path = reach.path(to).filter(|path| !path.is_empty())?;
    Some(GameCommand::Adventure(AdventureCommand::MoveHero {
        hero,
        path,
    }))
}

/// The action that names `command` of `seat`, if one does: `EndTurn` and the answers by their
/// entries (tile 0; a hire dialog's purchase by its creature's place when it is the `Buy`
/// [`legal_commands`] lists for it, of the most: an entry buys no other amount, E08 T95b), a move
/// of one of its player's heroes by the hero's slot and the path's last tile, a `BuildBoat` by
/// its Shipyard's anchor (E08 T85b2b), a `Revisit` by its hero's slot (tile 0, E08 T105b2), a
/// `Dig` by its hero's slot (tile 0, E09 T82b), a
/// town's build by its town's entrance and its building's index (E09 T19c1), its recruitment the
/// same way (E09 T27), a hero's move between its bars by its kind's entry and the town's entrance
/// (E09 T28a), a hire by its slot's entry and the town's entrance (E09 T38a2), an opening by
/// [`TOWN_OPEN`] and the town's entrance (E09 T49a2), a spell book's purchase by [`SPELL_BOOK`]
/// and the town's entrance (E09 T49b), a market window by [`TOWN_MARKET`] and the town's entrance
/// (E09 T58a2), a war machine's purchase by its building's [`WAR_MACHINE`] entry and a boat by
/// [`TOWN_BOAT`], each with the town's entrance (E09 T59a), a University's opening by its
/// student's [`TOWN_UNIVERSITY`] entry and the town's entrance (E09 T59b1), a transformation by
/// its army's and slot's [`TOWN_TRANSFORM`] entry and the town's entrance (E09 T59b2), an upgrade
/// by its army's and slot's [`TOWN_UPGRADE`] entry and the town's entrance (E09 T70: its target
/// the town's, which [`decode`] reads back; another target decodes to the town's; since E09 T92d
/// to the army's hero's specialty's where its price is held), a gate by its
/// visitor's [`CASTLE_GATE_BASE`] entry and its destination's entrance (E09 T79b: none for an
/// ally's visitor), a cast by
/// its hero's
/// slot and its
/// spell's behaviour, with
/// its target for Scuttle Boat and Dimension Door and tile 0 for the others (E08 T144a2: none for
/// a target with another spell, or none with these two; none of these for the neutral seat; since
/// E09 T78b Town Portal's with its target or, without one, tile 0), a
/// battle command by the
/// battle's encoding for the seat's battle ([`battle::encode`]). [`decode`] gives the command back
/// when a move's path is the one the hero's query chose (a move along another path decodes to the
/// query's path to the same tile) and a `BuildBoat`'s Shipyard is one the player may use.
pub fn encode(
    state: &GameState,
    rules: &GameRuleset,
    seat: impl Into<Seat>,
    command: &GameCommand,
) -> Option<Action> {
    let seat = seat.into();
    if let GameCommand::Battle(command) = command {
        let (battle, _) = battle_of(state, seat)?;
        return battle::encode(battle, rules.battle(), *command).map(Action::Battle);
    }
    let player = seat.player()?;
    let (hero, path) = match command {
        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }) => (*hero, path),
        GameCommand::Adventure(AdventureCommand::BuildBoat { anchor, .. }) => {
            return tile_index(state, *anchor).map(Action::build_boat);
        }
        GameCommand::Adventure(AdventureCommand::Revisit { hero }) => {
            return revisit_entry(state, player, *hero).map(|entry| Action::map(entry, 0));
        }
        GameCommand::Adventure(AdventureCommand::Dig { hero }) => {
            return dig_entry(state, player, *hero).map(|entry| Action::map(entry, 0));
        }
        GameCommand::Town(TownCommand::Build { town, building }) => {
            return town_tile(state, *town).map(|tile| Action::build(tile, building.raw()));
        }
        GameCommand::Town(TownCommand::Recruit { town, building }) => {
            return town_tile(state, *town).map(|tile| Action::recruit(tile, building.raw()));
        }
        GameCommand::Town(TownCommand::Heroes { town, change }) => {
            return town_tile(state, *town).map(|tile| Action::town_heroes(tile, *change));
        }
        GameCommand::Town(TownCommand::Hire { town, slot }) => {
            tavern_entry(*slot)?;
            return town_tile(state, *town)
                .map(|tile| Action::tavern_hire(tile, usize::from(*slot)));
        }
        GameCommand::Town(TownCommand::Open { town }) => {
            return town_tile(state, *town).map(Action::town_open);
        }
        GameCommand::Town(TownCommand::BuySpellBook { town }) => {
            return town_tile(state, *town).map(Action::spell_book);
        }
        GameCommand::Town(TownCommand::Market { town }) => {
            return town_tile(state, *town).map(Action::town_market);
        }
        GameCommand::Town(TownCommand::BuyWarMachine { town, building }) => {
            let entry = machine_entry(state, rules, *town, *building)?;
            return town_tile(state, *town).map(|tile| Action::map(entry, tile));
        }
        GameCommand::Town(TownCommand::BuildBoat { town }) => {
            return town_tile(state, *town).map(Action::town_boat);
        }
        GameCommand::Town(TownCommand::University { town, hero }) => {
            let entry = student_entry(state, *town, *hero)?;
            return town_tile(state, *town).map(|tile| Action::map(entry, tile));
        }
        GameCommand::Town(TownCommand::Transform { town, army, slot }) => {
            let entry = transform_entry(*army, *slot)?;
            return town_tile(state, *town).map(|tile| Action::map(entry, tile));
        }
        GameCommand::Town(TownCommand::Upgrade {
            town, army, slot, ..
        }) => {
            let entry = upgrade_entry(*army, *slot)?;
            return town_tile(state, *town).map(|tile| Action::map(entry, tile));
        }
        GameCommand::Town(TownCommand::CastleGate { town, target }) => {
            let entry = gate_entry(state, player, *town)?;
            return town_tile(state, *target).map(|tile| Action::map(entry, tile));
        }
        GameCommand::Cast {
            hero,
            spell,
            target,
        } => {
            let effect = rules.adventure().adventure_spell(*spell)?;
            let slot = hero_slot(state, player, *hero)?;
            let tile = match target {
                Some(pos) if effect.targets() => tile_index(state, *pos)?,
                None if effect.untargeted() => 0,
                _ => return None,
            };
            return Some(Action::cast(slot, effect, tile));
        }
        GameCommand::Answer(Answer::Hire(HireAnswer::Buy { .. })) => {
            let listed = legal_commands(state, rules, seat.actor());
            let hire = if listed.contains(command) {
                hire_creatures(state, rules, player)
            } else {
                Vec::new()
            };
            return tileless_entry(command, &hire).map(|entry| Action::map(entry, 0));
        }
        // E08 T135a: a sale's, a purchase's or a sacrifice's entry names the listed one alone.
        GameCommand::Answer(answer) if listed_only(answer) => {
            let listed = legal_commands(state, rules, seat.actor()).contains(command);
            return listed
                .then(|| tileless_entry(command, &[]))
                .flatten()
                .map(|entry| Action::map(entry, 0));
        }
        other => return tileless_entry(other, &[]).map(|entry| Action::map(entry, 0)),
    };
    let slot = (0..HERO_SLOTS).find(|&slot| hero_in_slot(state, player, slot) == Some(hero))?;
    let tile = tile_index(state, *path.last()?)?;
    Some(Action::move_to(slot, tile))
}
