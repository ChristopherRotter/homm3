//! Adapter: parses the packs' `adventure.toml` files (one pack file per context, ADR-0006's E08
//! amendment) into the adventure context's definitions, which `h3-adventure` compiles into its
//! ruleset part (ADR-0015 point 2). The files are hand-written source the harvester never touches
//! (E08 decision 10); parsing is strict like `h3-pack`'s (unknown fields are errors, numbers must
//! fit their types), and the compiler validates everything again.
//!
//! # Format (E08 T4)
//!
//! ```toml
//! [params]                         # exactly one enabled pack provides them
//! native_cost = 100                # a step on terrain native to the whole army (ADV-MOV-004)
//! land_points = [1300, 1360, 1430] # a day's points on land by the slowest speed, from speed 0;
//!                                  # faster armies take the last entry (ADV-MOV-001)
//! scouting_radius = 5              # without bonuses (ADV-FOG-001)
//! max_map_size = 144               # setup bounds (E08 T5a): the widest and highest map,
//! max_levels = 2                   # its levels and the players of a game
//! max_players = 8
//! army_slots = 7                   # the slots of a hero's army
//! max_stack_count = 1000000        # E08 T50: a stack's most creatures (ADV-ARM-007), at least
//!                                  # MAX_MONSTER_COUNT
//! starting_stack_chances = [88, 25] # percent for the 2nd, 3rd... starting slot of a hero's
//!                                  # starting army; the 1st always (GAM-SET-001, E08 T6b)
//! fly_cost = [140, 140, 120, 100]  # E08 T40: a flying hero's straight step by its flying level
//!                                  # 0 to 3 (ADV-MOV-009)
//! water_walk_cost = [140, 140, 120, 100] # a water walker's step from water by its level
//!                                  # (ADV-MOV-010)
//! sea_points = [1500, 2250, 3000, 3750] # E08 T72: a day's points at sea by Navigation level
//!                                  # 0 to 3 (HER-ADV-009), none 0
//! sea_ground = [2, 3]              # a boat's step price from a tile a ground of the sea tops,
//!                                  # times 2 / 3 truncated (ADV-SEA-004); 1 <= first <= second
//! flag_radius = 3                  # E08 T83b1: the tiles within it of an owned object's
//!                                  # entrance revealed to its owner (ADR-0016 point 5)
//! obelisks = 48                    # E09 T77b (TWN-OBL-001): the most Obelisks a new game
//!                                  # numbers (1 to 255); required when the part has an
//!                                  # `obelisk` type
//!
//! [params.battle]                  # optional (E08 T19a, GAM-BAT-001): a battle on the map is
//! underground = "subterranean"     # fought on this terrain underground, else on a coast tile
//! coast = "desert"                 # on this one with this battlefield (a key of the battle
//! coast_battlefield = "shore"      # part), else on the tile's terrain; E08 T72: with a hero
//! sea = "water"                    # in a boat on this terrain, on the deck with one, on the
//! deck = "deck"                    # boats with both (battle part keys)
//! boats = "boats"
//!
//! [params.monsters]                # optional (E08 T20a2a): without it a map holds no monster
//! aggression = [[-4, -4], [1, 7]]  # bounds by disposition code, from 0 (ADV-MON-002)
//! count_words = [5, 10, 20]        # where each word of a count after the first begins
//!                                  # (ADV-FOG-006)
//! price_resource = "gold"          # a group's price to join: its creature's cost in this
//!                                  # resource times its count (ADV-MON-008, E08 T20b1)
//! growth_bp = 1000                 # E08 T83a (ADV-MON-013): a week adds this share of a
//! growth_unit = 16                 # monster's value in these parts of a creature (1 to 256),
//! growth_cap = 4000                # truncated, the result at most this count (<= 4095)
//!
//! [params.calendar]                # E08 T83a (GAM-CAL-002): required
//! week_days = 7
//! month_weeks = 4
//!
//! [params.months]                  # optional (E08 T83a; GAM-CAL-003, ADV-MON-014): without it
//! odds = [5, 4, 1]                 # every month is normal; the weights of a normal month, a
//!                                  # creature's and the Plague, their sum from 1
//! creatures = ["griffin"]          # a creature's month's, drawn with equal chances
//! monster = "monster"              # the object type of its monsters (a `monster = {}` kind)
//! spawn_one_in = 200               # a free land tile's chance of a monster, one in this many
//! spawn_factor = 2                 # its count: this times a draw of its creature's
//!                                  # adventure count
//! spawn_aggression = [1, 10]       # its aggression's bounds
//!
//! [params.dwellings]               # E08 T93a (ADV-DWL-001): required when the part has a
//! guard_level = 5                  # `dwelling` type, needs [params.monsters]; a creature of this
//! guard_factor = 3                 # level or more (1 to 7) guards its dwelling, this times its
//! free_level = 1                   # growth (from 1); one of this level or less (0 to 7) joins
//!                                  # its owner's visitor free
//!
//! [params.market]                  # E08 T132a2 (ADV-MKT-002): required when the part has a
//! cost = "gold"                    # `market` type; the core resource a creature's and an
//!                                  # artifact's cost is read in (E08 T133b, ADV-Q60 (a))
//! values = { wood = 250, gold = 1 } # each core resource once (1 to 65535) for a
//! artifact_values = { wood = 125, gold = 1 } # trade and a creature sale, and for an
//!                                  # artifact's price
//! resources = [10, 15, 20]         # the factors in hundredths by the count of Marketplaces
//! artifacts = [20, 25, 30]         # from 1 (as binary32), one length (1 to 255), none 0
//! creatures = [30, 45, 50]
//!
//! [params.start]                   # E10 T15a (GAM-BON-001 to -004, GAM-HCP-001; increment 3's
//! gold = "gold"                    # design note §45): optional, none gives no bonus and cuts
//! gold_unit = 100                  # nothing; the bonus Gold's resource (which a computer's gold
//! gold_range = [5, 10]             # factor scales), its unit (from 1) times a draw within the
//! artifact = "treasure"            # bounds; the bonus Artifact's class (not special); the percent
//! handicaps = [85, 70]             # a handicap keeps, Mild's then Severe's, each 1 to 100
//!
//! [params.rumours]                 # E24 M6 T6c1a (GAM-RUM-001 to -004; design-m6 §6.33):
//! texts = 256                      # optional, none: no rumour; the text rumours' rows (from 1),
//! odds = [32, 33, 35]              # the weights of a text, a map's and a special rumour (their
//! leader = 79                      # sum from 1), a special rumour's chance in percent of a
//! leader_tries = 200               # leader's tries (from 1) from day 2, a Grail's rumour's of
//! direction = 50                   # its direction (else its terrain), the regions' bounds in
//! regions = [33, 66]               # hundredths of the width and height (first <= second <= 100)
//!
//! [params.spells]                  # E08 T142a (increment 15's design note §3): required when
//! door_points = [300, 300, 300, 200] # the part binds summon_boat, scuttle_boat,
//! portal_points = [300, 300, 300, 200] # dimension_door, town_portal or visions; the door's
//! target_range = [9, 8]            # movement points by mastery (ADV-SPL-009), Town Portal's
//! boats_most = 64                  # (E09 T77b, TWN-TPT-001), the window of the door's and
//! visions_min_radius = 3           # Scuttle Boat's targets (dx, dy from 1; ADV-SPL-004, -008),
//!                                  # the most boats in use at which Summon Boat makes one
//!                                  # (ADV-SPL-003), Visions' least radius (E12 T28a, ADV-INF-005)
//!
//! [adventure_visions]              # optional, in any pack (E12 T28a, increment 3's design note
//! creatures = ["rogue"]            # §43): creatures whose stack gives a hero Visions' top
//!                                  # level, each named by one pack at most; needs a binding of
//!                                  # visions
//!
//! [adventure_flat]                 # optional, in any pack (E12 T34a, decision 74, ADV-INF-010):
//! types = ["cursed_ground"]        # object types whose pictures lie flat on the ground, which
//!                                  # Expert View Earth shows on unexplored tiles, each named by
//!                                  # one pack at most
//!
//! not_random_monsters = ["azure_dragon"] # top-level, before any table (E08 T20a2a): creatures
//!                                  # no random monster becomes (ADV-MON-003)
//! scenery = [[114, 161]]           # top-level (E12 T9, ADV-OBJ-012): object classes, ranges
//!                                  # from low to high inclusive, that a map's object may have
//!                                  # without a type (a blocker); each pack's added, a class
//!                                  # named twice in the enabled packs an error
//! largest_map = 252                # top-level (E34 M2 T2c3c, HT-31): the widest and highest map,
//!                                  # in a pack with larger ones than [params]' max_map_size; the
//!                                  # largest of the enabled packs' is the bound
//!
//! [[terrain]]                      # every core terrain needs one entry, from any pack of
//! terrain = "grass"                # its closure; `name` means `<own pack>:name`
//! cost = 100                       # a straight step (ADV-MOV-003)
//! # passage = "land"               # land (default) or water need a cost; impassable has none
//! # pathfinding = [125, 100, 100]  # E08 T29, land only: the cost with Pathfinding at Basic,
//!                                  # Advanced and Expert, none above the one below; left out:
//!                                  # the cost at every level
//!
//! [[road]]
//! id = "dirt_road"
//! name = "Dirt road"
//! cost = 75                        # a straight step along it (ADV-MOV-003)
//!
//! [[river]]                        # appearance only
//! id = "clear_river"
//! name = "Clear river"
//!
//! [[spell]]                        # E08 T142a (ADV-SPL-001): a core spell of the adventure
//! spell = "fly"                    # category acts on the map as one of the ten effects
//! effect = "fly"                   # (summon_boat, scuttle_boat, fly, water_walk,
//!                                  # dimension_door, town_portal: bound since E09 T77b, cast
//!                                  # from E09 T78; visions, view_earth, disguise, view_air:
//!                                  # bound since E12 T28a, cast from E12 T28b and T34); each
//!                                  # spell and each effect once
//!
//! [[terrain_walker]]               # E08 T40 (ADV-MOV-003): an army with a stack of the creature
//! creature = "nomad"               # counts the terrain as the other for every price of a step
//! terrain = "base:desert"          # from it; both land terrains, one walker per terrain
//! counts_as = "base:dirt"
//!
//! [[object_type]]                  # E08 T12a; ADR-0016 point 4, ADV-OBJ-002
//! id = "pile_gold"
//! name = "Gold"
//! visit = "neighbour"              # or "enter"
//! from_above = true                # visitable from the three tiles above
//! # exactly one kind table; resources, terrains and types: `name` means `<own pack>:name`
//! pickup = { resource = "gold", amount = [5, 10], multiplier = 100 } # multiplier: 1 if left out
//! # pickup_one_of = ["pile_wood", "pile_ore"]                       # a type drawn at setup
//! # pickup_paired = { amount = [4, 6], resources = ["wood"], paired = "gold", multiplier = 100 }
//! # reveal_terrain = { terrains = ["water"], price = { gold = 1000 } }
//! # reveal_area = { radius = 20 }
//! # key_tent = { key = 0 }         # also key_guard, key_gate (from_above = true); keys 0-7
//! # monster = {}                   # E08 T20a2a, visit = "neighbour": the map names the creature,
//! # monster = { levels = [1, 7] } # or a random monster's levels (ADV-MON-001, ADV-MON-003)
//! # ground = { battlefield = "cursed_ground" } # a special ground (ADV-GRD-001); with
//! #                                # `no_native = true` (E08 T40) a step from a tile it tops
//! #                                # costs no army the native price (ADV-MOV-004)
//! # E08 T61a, increment 7's kinds (classes: "treasure", "minor", "major", "relic", "special";
//! # primary skills: "attack", "defense", "power", "knowledge"; prices and gifts as `price`):
//! # chest = { resource = "gold", gold = [[32, 1000]], artifact = ["treasure"],
//! #           full_backpack = 1000, experience_offset = 500 } # [chance, amount] pairs
//! # artifact = {}                  # the map names it; or artifact = { classes = ["relic"] }
//! # scroll = {}                    # also scholar, pandora_box, event: no parameters
//! # gift = { gives = { primary = [0, 1, 0, 0] } } # or { choice = { skills = ["attack",
//! #                                # "defense"], amount = 2 } }, { experience = 1000 }, "level";
//! #                                # prices = [{}, { gold = 2000 }] (one drawn), admits = 10,
//! #                                # leave = true
//! # shrine = { level = 1 }
//! # witch_hut = { roe = ["archery"], roe_fixed = ["archery", "first_aid"] } # skills
//! # university = { offers = 4, price = { gold = 2000 } }
//! # find = { draws = [{ chance = 20, holds = { artifact = ["minor"] } },
//! #          { chance = 80, holds = "nothing" }], full_backpack = { give = { gold = 1000 } } }
//! #                                # holds: "nothing", { artifact = [...] }, { resources =
//! #                                # { amount = [1, 5], resources = ["wood"] } }, E08 T72
//! #                                # { fixed = { resources = { gold = 1000 }, artifact =
//! #                                # ["treasure"] } } (the artifact optional); full_backpack:
//! #                                # { give = {...} }, "drawn", "stays", "lost"; question = true;
//! #                                # bonus = { morale = -3, luck = 0, mark = 0 }; leaves = true
//! # message = { leaves = true }    # E08 T72: the Ocean Bottle (leaves: false if left out)
//! # sea_ground = {}                # E08 T72: also hole = {}, no parameters; E09 T77b:
//!                                  # obelisk = {} (entered; needs [params]' obelisks); E12
//!                                  # T8a: sanctuary = {} (entered, not from above); E12
//!                                  # T14a: seer_hut = {} (entered, not from above),
//!                                  # quest_guard = {} (a neighbour's, from above); E12
//!                                  # T24a: eye_of_the_magi = {}, hut_of_the_magi =
//!                                  # { radius = 10 }, cover_of_darkness = { radius = 20 }
//!                                  # (each entered, not from above; a radius at least 1)
//! # E08 T83a, increment 9's kinds; the ownable four need visit = "enter":
//! # mine = { resource = "gold", daily = 1000, battle_terrain = "subterranean" } # terrain
//! #                                # optional: a battle on the entrance is fought on it
//! # abandoned_mine = { guards = "troglodyte", count = [100, 200], battle_terrain = "dirt" }
//! # lighthouse = { sea_points = 500 }
//! # shipyard = { price = { gold = 1000 }, boat_type = 1, offsets = [[-2, 0], [2, 0]] }
//! #                                # (column, row) from the entrance, tried in order
//! # windmill = { resources = ["mercury", "gems"], amount = [3, 6] }
//! # water_wheel = { resource = "gold", first = 500, later = 1000 }
//! # garden = { gifts = [{ resource = "gems", amount = 5 }, { resource = "gold", amount = 500 }] }
//! # pyramid = { split = { creature = "gold_golem", count = 40 }, fixed = { creature =
//! #             "diamond_golem", stacks = [10, 10] }, level = 5, looted = { luck = -2, mark = 1 } }
//! # E08 T93a, increment 10's kinds, all visit = "enter" (ADV-DWL-001, -005, ADV-RFG-001):
//! # dwelling = { creatures = ["pikeman"], blocked = [[0, 0], [1, 0], [1, 1]],
//! #              visitable = [[0, 0]] }
//! #                                # 1 to 4 distinct creatures in slot order, no war machine;
//! #                                # cells [columns left, rows up] of the anchor (0-7, 0-5), each
//! #                                # list distinct, at least one visitable: the import's masks of
//! #                                # a template (the entrance blocked too); guards derived
//! # random_dwelling = {}           # ownable as a dwelling; becomes one by the tables below
//! # refugee_camp = { levels = [1, 7] } # not ownable; 1 <= low <= high <= 7
//! # town = { boat_offsets = [[-1, 2], [1, 2]] } # E09 T8a1: a town, ownable, visit = "enter";
//! #                                # its record is the town part's (`h3-towns`); E09 T18a: its
//! #                                # Shipyard's spot, (column, row) from the entrance tried in
//! #                                # order, optional (none: no spot, `town = {}`)
//! # E08 T103a, increment 11's teleporters, all visit = "enter" (ADV-TEL-001):
//! # monolith = { channel = 0, way = "entrance" } # or "exit", "two_way"; a channel 0-255
//! # subterranean_gate = {}         # no parameters
//! # whirlpool = { divisor = 2 }    # from 2: the weakest stack's count divided by it
//! # E08 T113a, increment 12's kinds (ADV-GAR-001, ADV-BON-001):
//! # garrison = { anti_magic = true } # ownable, visit = "enter"; anti_magic false if left out
//! # bonus = { mark = 2, morale = 1 } # a once-mark (any number; kinds of one mark share it), the
//! #                                # morale and luck of every day (0 if left out), or seven
//! #                                # [morale, luck] pairs by the day: days = [[0, 1], [1, 0], …]
//! #                                # (day 1 first); points = 400 added to the points left and the
//! #                                # day's maximum, or drain = true (the points left 0), not both
//! # fountain_of_fortune = { mark = 5, values = [-1, 1, 2, 3] } # the luck drawn among them:
//! #                                # distinct, none 0
//! # magic_well = {}                # also magic_spring = {}: no parameters
//! # stables = { points = 400, from = "cavalier", to = "champion" } # points from 1; two
//! #                                # distinct core creatures, neither a war machine
//! # sirens = { mark = 13, keep = [7, 10] } # the part of a count kept, numerator <= denominator
//! # E08 T123a, increment 13's creature banks (ADV-BNK-001), as a sub-table after the type's keys:
//! # [object_type.bank]
//! # question = "attack"            # or "search" (the question first, the team's mark after)
//! # levels = [                     # one to four, each an inline table on one line, the chances
//! #     { chance = 100, guards = [{ creature = "imp", count = 10 }], resources = { gold = 500 } },
//! # ]                              # (percent, each from 1) adding up to 100; guards: one to
//! #                                # four distinct creatures, no war machine, counts from 1,
//! #                                # unsplit; optional: upgrade = 50 (percent, 0 to 100),
//! #                                # resources (none if left out), creature = { creature =
//! #                                # "angel", count = 1 } (count 1 to 127), artifacts =
//! #                                # { treasure = 1, minor = 0, major = 0, relic = 2 } (by
//! #                                # class, each 0 to 255, 0 if left out)
//! # looted = { morale = -1, mark = 14 } # a search's only: a looted one's once-bonus
//! # deck = true                    # its battle on the sea terrain's deck (false if left out)
//! # coast = true                   # visit = "neighbour" only: its water entrance visited from the
//! #                                # coast (false if left out)
//! # kind_mark = true               # on the type, beside `from_above` (false if left out): its
//! #                                # visit sets the visitor's team's kind mark (ADV-BON-009)
//! # E09 T39a, the map's Tavern and the Den of Thieves (ADV-VIS-007, -008), no parameters:
//! # tavern = {}                    # visit = "neighbour"; its visit opens the tavern decision
//! # den_of_thieves = {}            # visit = "enter"; its visit shows the Thieves' Guild
//! # E08 T141a, increment 15's Prison and Market of Time (ADV-PRI-001, ADV-OBJ-008), no parameters:
//! # prison = {}                    # visit = "neighbour"; holds its prisoner, the game frees it
//! # empty = {}                     # nothing happens (the Market of Time, entered)
//! # E08 T132a2, increment 14's trades and services, each visit = "enter":
//! # market = { screens = ["trade", "transfer"], count = 5 } # ADV-MKT-001: screens from "trade",
//! #                                # "transfer", "sell", "buy" (distinct, one at least); count
//! #                                # from 1 to [params.market]'s rows; with "buy" exactly, stock =
//! #                                # ["treasure", "minor", "major"] (classes, none "special", at
//! #                                # most 8 since E08 T133a1)
//! # [object_type.altar]            # ADV-ALT-001 to -003
//! # experience = { treasure = 1000, minor = 1500, major = 3000, relic = 6000 } # by class
//! #                                # (special too), 0 if left out
//! # keeps = ["spell_book"]         # core artifacts never sacrificed, distinct (none if left out)
//! # places = 23                    # the most artifacts a sacrifice takes, from 1
//! # creature_factor = 5            # a creature's experience: factor x (AI value / divisor),
//! # creature_divisor = 40          # truncated; divisor from 1
//! # hill_fort = { gold = [0, 25, 50, 75, 100, 100, 100] } # ADV-HFT-002: the percent of an
//! #                                # upgrade's gold by creature level 1 to 7, each 0 to 100 by 25
//! # war_machine_factory = { machines = ["ballista"] } # ADV-WMF-001: war machine creatures, each
//! #                                # with one artifact in the core, distinct, one at least
//!
//! [[altar_faction]]                # E08 T132a2 (ADV-ALT-001): what a faction's heroes sacrifice
//! faction = "castle"               # at an Altar (once per faction in the part; with an altar
//! artifacts = true                 # type every core faction has one); artifacts, creatures or
//! creatures = false                # both (false if left out), one at least
//!
//! [[object_type_override]]         # E34 M2 T2d3: a type of the closure (the pack's own too), a
//! target = "base:naga_bank"        # full key, gets a new `name`, or a new kind, whole, as an
//! name = "Naga Vault"              # `[[object_type]]` has one; how it is visited stays
//! bank = { question = "attack", levels = [{ chance = 100, guards = [
//!     { creature = "base:naga", count = 10 }] }] }
//!
//! [[random_dwelling]]              # E08 T93a (ADV-DWL-005): one table per faction in the part;
//! faction = "castle"               # a core faction; the `dwelling` types a random dwelling of
//! dwellings = ["guardhouse", "archers_tower", "griffin_tower", "barracks", "monastery",
//!              "training_grounds", "portal_of_glory"] # level 1 to 7 becomes, exactly seven,
//!                                  # each with a creature of the faction and level that is no
//!                                  # creature's upgrade
//!
//! [[difficulty]]                   # E08 T13a, GAM-RES-002: the starting resources by the game's
//!                                  # difficulty, from 0 (easy); exactly one enabled pack gives
//!                                  # them; resources as above, a resource left out starts at 0
//! human = { wood = 30, gold = 30000 }
//! computer = { wood = 5, gold = 5000 }
//! computer_gold = [3, 4]           # E10 T15a (GAM-DIF-002): a computer's day's gold factor as
//!                                  # numerator and denominator (from 1); left out [1, 1]
//! computer_quarter = ["wood"]      # GAM-DIF-001: resources a computer's day raises by a quarter
//! computer_sevenths = 1            # spread over the week (distinct); the sevenths of a day's
//!                                  # income it gains on each resource but the start's gold (0 to
//!                                  # 7); left out none
//! computer_movement = [75, 75, 125, 75] # E31 T5h (ADV-MOV-014): a computer's day's movement
//!                                  # bonus by its kind 0 to 3 (3 a human's at the build), at
//!                                  # most four entries; a kind past the list, or left out, none
//!
//! [[bonus_resource]]               # E10 T15a (GAM-BON-003): the starting bonus Resource of a
//! faction = "castle"               # core faction (once in the part): one draw within the bounds
//! resources = ["wood", "ore"]      # (1 <= lower <= upper) added to each resource (distinct,
//! range = [5, 10]                  # one at least)
//!
//! [class_aggression]               # E31 T7d (CPU-SIM-014): a core hero class's aggression in
//! knight = 100                     # hundredths (once in the part, 1 to 1000), read by the
//! cleric = 80                      # computer player's fight estimate alone; a class left out 100
//! ```
//!
//! Costs are at least 1. A pack without the file has an empty adventure part; every enabled pack
//! has one, so the part shares the core's load order and dependency closures.

use std::fmt;
use std::num::{NonZeroU8, NonZeroU16};

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use h3_adventure::{
    AdventureCompileError, AdventurePack, AdventureParamsDef, AdventureRuleset, AdventureSpell,
    AdventureSpellDef, AltarDef, AltarFactionDef, BankDef, BankLevelDef, BankQuestion,
    BattleTerrainsDef, BonusResourceDef, CalendarParams, ChestDef, ClassAggressionDef,
    DWELLING_LEVELS, DwellingParams, FindContentDef, FindDef, GiftDef, Gives, HillFort, Market,
    MarketParamsDef, MarketScreen, MonolithWay, MonsterParamsDef, MonthParamsDef, ObjectKindDef,
    ObjectTypeDef, ObjectTypeOverride, OnceBonus, Passage, PickupDef, PrimarySkill, PyramidDef,
    RandomDwellingDef, RiverDef, RoadDef, RumourParams, SpellParams, StartParamsDef,
    StartingResourcesDef, TerrainMovementDef, TerrainWalkerDef, TurnDef, Visit,
    WarMachineFactoryDef,
};
use h3_content::{ArtifactClass, ContentKey, KeyError, PackManifest, Ruleset};
use h3_pack::PackError;
use serde::Deserialize;

/// The synthetic pack's adventure file (tests).
pub const SYNTHETIC_ADVENTURE: &str = include_str!("../../../packs/synthetic/adventure.toml");
/// The synthetic expansion's adventure file (tests).
pub const SYNTHETIC_EXT_ADVENTURE: &str =
    include_str!("../../../packs/synthetic-ext/adventure.toml");
/// The Restoration of Erathia's adventure file.
pub const BASE_ADVENTURE: &str = include_str!("../../../packs/base/adventure.toml");
/// Armageddon's Blade's adventure file.
pub const AB_ADVENTURE: &str = include_str!("../../../packs/ab/adventure.toml");
/// The Shadow of Death's adventure file.
pub const SOD_ADVENTURE: &str = include_str!("../../../packs/sod/adventure.toml");

/// Errors of this adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdventurePackError {
    /// The text is not valid TOML for the expected schema.
    Syntax(String),
    /// A key or id is malformed.
    Key(KeyError),
    /// A terrain entry's cost does not fit its passage (land and water need one, impassable
    /// has none); the payload is the terrain as written.
    TerrainCost(String),
    /// An object type does not have exactly one kind table; the payload is its id as written.
    ObjectKind(String),
    /// A core pack does not parse, or the core packs do not compile.
    Core(PackError),
    /// The adventure packs do not compile into the adventure part.
    Compile(AdventureCompileError),
}

impl fmt::Display for AdventurePackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(e) => write!(f, "syntax: {e}"),
            Self::Key(e) => write!(f, "{e}"),
            Self::TerrainCost(t) => write!(
                f,
                "terrain `{t}`: land and water need a cost, an impassable terrain has none"
            ),
            Self::ObjectKind(id) => {
                write!(f, "object type `{id}` needs exactly one kind table")
            }
            Self::Core(e) => write!(f, "core packs: {e}"),
            Self::Compile(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AdventurePackError {}

impl From<KeyError> for AdventurePackError {
    fn from(e: KeyError) -> Self {
        Self::Key(e)
    }
}

impl From<PackError> for AdventurePackError {
    fn from(e: PackError) -> Self {
        Self::Core(e)
    }
}

impl From<AdventureCompileError> for AdventurePackError {
    fn from(e: AdventureCompileError) -> Self {
        Self::Compile(e)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdventureFile {
    #[serde(default)]
    not_random_monsters: Vec<String>,
    #[serde(default)]
    scenery: Vec<ClassRange>,
    largest_map: Option<NonZeroU16>,
    params: Option<ParamsDto>,
    #[serde(default)]
    terrain: Vec<TerrainDto>,
    #[serde(default)]
    road: Vec<RoadDto>,
    #[serde(default)]
    river: Vec<RiverDto>,
    #[serde(default)]
    object_type: Vec<ObjectTypeDto>,
    #[serde(default)]
    object_type_override: Vec<toml::Table>,
    #[serde(default)]
    difficulty: Vec<DifficultyDto>,
    #[serde(default)]
    terrain_walker: Vec<TerrainWalkerDto>,
    #[serde(default)]
    random_dwelling: Vec<RandomDwellingDto>,
    #[serde(default)]
    altar_faction: Vec<AltarFactionDto>,
    #[serde(default)]
    spell: Vec<SpellDto>,
    #[serde(default)]
    bonus_resource: Vec<BonusResourceDto>,
    #[serde(default)]
    class_aggression: BTreeMap<String, u16>,
    adventure_visions: Option<VisionsDto>,
    adventure_flat: Option<FlatDto>,
}

/// The pack's `[adventure_flat]` (E12 T34a).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlatDto {
    types: Vec<String>,
}

/// The pack's `[adventure_visions]` (E12 T28a).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VisionsDto {
    creatures: Vec<String>,
}

/// A scenery range in the file (E12 T9): exactly two classes, the first and the last (a `[u32; 2]`
/// field would take a longer array's first two silently).
#[derive(Deserialize)]
#[serde(try_from = "Vec<u32>")]
struct ClassRange([u32; 2]);

impl TryFrom<Vec<u32>> for ClassRange {
    type Error = &'static str;

    fn try_from(classes: Vec<u32>) -> Result<Self, Self::Error> {
        <[u32; 2]>::try_from(classes)
            .map(Self)
            .map_err(|_| "a scenery range is two classes, the first and the last")
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BonusResourceDto {
    faction: String,
    resources: Vec<String>,
    range: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartParamsDto {
    gold: String,
    gold_unit: u32,
    gold_range: [u32; 2],
    artifact: ClassDto,
    handicaps: [u8; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpellDto {
    spell: String,
    effect: EffectDto,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum EffectDto {
    SummonBoat,
    ScuttleBoat,
    Fly,
    WaterWalk,
    DimensionDoor,
    TownPortal,
    Visions,
    ViewEarth,
    Disguise,
    ViewAir,
}

impl From<EffectDto> for AdventureSpell {
    fn from(effect: EffectDto) -> Self {
        match effect {
            EffectDto::SummonBoat => Self::SummonBoat,
            EffectDto::ScuttleBoat => Self::ScuttleBoat,
            EffectDto::Fly => Self::Fly,
            EffectDto::WaterWalk => Self::WaterWalk,
            EffectDto::DimensionDoor => Self::DimensionDoor,
            EffectDto::TownPortal => Self::TownPortal,
            EffectDto::Visions => Self::Visions,
            EffectDto::ViewEarth => Self::ViewEarth,
            EffectDto::Disguise => Self::Disguise,
            EffectDto::ViewAir => Self::ViewAir,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpellParamsDto {
    door_points: [u32; 4],
    portal_points: [u32; 4],
    target_range: [u8; 2],
    boats_most: NonZeroU16,
    visions_min_radius: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AltarFactionDto {
    faction: String,
    #[serde(default)]
    artifacts: bool,
    #[serde(default)]
    creatures: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RandomDwellingDto {
    faction: String,
    dwellings: [String; DWELLING_LEVELS],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TerrainWalkerDto {
    creature: String,
    terrain: String,
    counts_as: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DifficultyDto {
    human: BTreeMap<String, u32>,
    computer: BTreeMap<String, u32>,
    #[serde(default = "one_to_one")]
    computer_gold: [u16; 2],
    #[serde(default)]
    computer_quarter: Vec<String>,
    #[serde(default)]
    computer_sevenths: u8,
    #[serde(default)]
    computer_movement: Vec<u16>,
}

/// A difficulty row's computer gold factor when the file leaves it out (E10 T15a): none.
const fn one_to_one() -> [u16; 2] {
    [1, 1]
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ParamsDto {
    native_cost: NonZeroU16,
    land_points: Vec<u32>,
    scouting_radius: u8,
    max_map_size: NonZeroU16,
    max_levels: NonZeroU8,
    max_players: NonZeroU8,
    army_slots: NonZeroU8,
    max_stack_count: NonZeroU32,
    starting_stack_chances: Vec<u8>,
    #[serde(default)]
    battle: Option<BattleDto>,
    #[serde(default)]
    monsters: Option<MonstersDto>,
    fly_cost: [NonZeroU16; 4],
    water_walk_cost: [NonZeroU16; 4],
    sea_points: [u32; 4],
    sea_ground: [u16; 2],
    flag_radius: u8,
    calendar: CalendarDto,
    #[serde(default)]
    months: Option<MonthsDto>,
    #[serde(default)]
    dwellings: Option<DwellingsDto>,
    #[serde(default)]
    market: Option<MarketParamsDto>,
    #[serde(default)]
    spells: Option<SpellParamsDto>,
    #[serde(default)]
    start: Option<StartParamsDto>,
    #[serde(default)]
    obelisks: Option<NonZeroU8>,
    #[serde(default)]
    rumours: Option<RumoursDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RumoursDto {
    texts: NonZeroU16,
    odds: [u8; 3],
    leader: u8,
    leader_tries: NonZeroU8,
    direction: u8,
    regions: [u8; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarketParamsDto {
    cost: String,
    values: BTreeMap<String, u16>,
    artifact_values: BTreeMap<String, u16>,
    resources: Vec<u16>,
    artifacts: Vec<u16>,
    creatures: Vec<u16>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DwellingsDto {
    guard_level: u8,
    guard_factor: NonZeroU16,
    free_level: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MonstersDto {
    aggression: Vec<[i8; 2]>,
    count_words: Vec<u32>,
    price_resource: String,
    growth_bp: u16,
    growth_unit: NonZeroU16,
    growth_cap: NonZeroU32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarDto {
    week_days: NonZeroU8,
    month_weeks: NonZeroU8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MonthsDto {
    odds: [u8; 3],
    creatures: Vec<String>,
    monster: String,
    spawn_one_in: NonZeroU16,
    spawn_factor: NonZeroU8,
    spawn_aggression: [i8; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BattleDto {
    underground: String,
    coast: String,
    coast_battlefield: String,
    sea: String,
    deck: String,
    boats: String,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum PassageDto {
    #[default]
    Land,
    Water,
    Impassable,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TerrainDto {
    terrain: String,
    #[serde(default)]
    passage: PassageDto,
    cost: Option<NonZeroU16>,
    pathfinding: Option<[NonZeroU16; 3]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoadDto {
    id: String,
    name: String,
    cost: NonZeroU16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RiverDto {
    id: String,
    name: String,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum VisitDto {
    Enter,
    Neighbour,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ObjectTypeDto {
    id: String,
    name: String,
    visit: VisitDto,
    from_above: bool,
    #[serde(default)]
    kind_mark: bool,
    pickup: Option<PickupDto>,
    pickup_one_of: Option<Vec<String>>,
    pickup_paired: Option<PairedDto>,
    reveal_terrain: Option<RevealTerrainDto>,
    reveal_area: Option<RevealAreaDto>,
    key_tent: Option<KeyDto>,
    key_guard: Option<KeyDto>,
    key_gate: Option<KeyDto>,
    monster: Option<MonsterDto>,
    ground: Option<GroundDto>,
    chest: Option<ChestDto>,
    artifact: Option<ArtifactDto>,
    scroll: Option<EmptyDto>,
    gift: Option<GiftDto>,
    shrine: Option<ShrineDto>,
    witch_hut: Option<WitchHutDto>,
    scholar: Option<EmptyDto>,
    university: Option<UniversityDto>,
    find: Option<FindDto>,
    pandora_box: Option<EmptyDto>,
    event: Option<EmptyDto>,
    pyramid: Option<PyramidDto>,
    message: Option<MessageDto>,
    sea_ground: Option<EmptyDto>,
    hole: Option<EmptyDto>,
    mine: Option<MineDto>,
    abandoned_mine: Option<AbandonedMineDto>,
    lighthouse: Option<LighthouseDto>,
    shipyard: Option<ShipyardDto>,
    windmill: Option<WindmillDto>,
    water_wheel: Option<WaterWheelDto>,
    garden: Option<GardenDto>,
    dwelling: Option<DwellingDto>,
    random_dwelling: Option<EmptyDto>,
    refugee_camp: Option<RefugeeCampDto>,
    town: Option<TownDto>,
    monolith: Option<MonolithDto>,
    subterranean_gate: Option<EmptyDto>,
    whirlpool: Option<WhirlpoolDto>,
    garrison: Option<GarrisonDto>,
    bonus: Option<BonusKindDto>,
    fountain_of_fortune: Option<FountainDto>,
    magic_well: Option<EmptyDto>,
    magic_spring: Option<EmptyDto>,
    stables: Option<StablesDto>,
    sirens: Option<SirensDto>,
    bank: Option<BankDto>,
    tavern: Option<EmptyDto>,
    den_of_thieves: Option<EmptyDto>,
    prison: Option<EmptyDto>,
    empty: Option<EmptyDto>,
    obelisk: Option<EmptyDto>,
    sanctuary: Option<EmptyDto>,
    seer_hut: Option<EmptyDto>,
    quest_guard: Option<EmptyDto>,
    eye_of_the_magi: Option<EmptyDto>,
    hut_of_the_magi: Option<RevealAreaDto>,
    cover_of_darkness: Option<RevealAreaDto>,
    market: Option<MarketDto>,
    altar: Option<AltarDto>,
    hill_fort: Option<HillFortDto>,
    war_machine_factory: Option<FactoryDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarketDto {
    screens: Vec<ScreenDto>,
    count: u8,
    #[serde(default)]
    stock: Vec<ClassDto>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum ScreenDto {
    Trade,
    Transfer,
    Sell,
    Buy,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AltarDto {
    experience: AltarExperienceDto,
    #[serde(default)]
    keeps: Vec<String>,
    places: u8,
    creature_factor: u32,
    creature_divisor: u32,
}

/// An Altar's experience by artifact class, each 0 if left out.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AltarExperienceDto {
    #[serde(default)]
    treasure: u32,
    #[serde(default)]
    minor: u32,
    #[serde(default)]
    major: u32,
    #[serde(default)]
    relic: u32,
    #[serde(default)]
    special: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HillFortDto {
    gold: [u8; DWELLING_LEVELS],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FactoryDto {
    machines: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GarrisonDto {
    #[serde(default)]
    anti_magic: bool,
}

/// A bonus's table: one (morale, luck) pair for every day, or seven pairs by the day.
#[derive(Deserialize)]
#[serde(untagged)]
enum BonusKindDto {
    Week(WeekBonusDto),
    Constant(ConstantBonusDto),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeekBonusDto {
    mark: u8,
    days: [[i8; 2]; 7],
    #[serde(default)]
    points: u32,
    #[serde(default)]
    drain: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConstantBonusDto {
    mark: u8,
    #[serde(default)]
    morale: i8,
    #[serde(default)]
    luck: i8,
    #[serde(default)]
    points: u32,
    #[serde(default)]
    drain: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FountainDto {
    mark: u8,
    values: Vec<i8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StablesDto {
    points: u32,
    from: String,
    to: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SirensDto {
    mark: u8,
    keep: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BankDto {
    question: QuestionDto,
    levels: Vec<BankLevelDto>,
    looted: Option<BonusDto>,
    #[serde(default)]
    deck: bool,
    #[serde(default)]
    coast: bool,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum QuestionDto {
    Attack,
    Search,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BankLevelDto {
    chance: u8,
    guards: Vec<GuardDto>,
    #[serde(default)]
    upgrade: u8,
    #[serde(default)]
    resources: BTreeMap<String, u32>,
    creature: Option<GuardDto>,
    #[serde(default)]
    artifacts: BankArtifactsDto,
}

/// A bank level's artifacts by class, each 0 if left out.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct BankArtifactsDto {
    #[serde(default)]
    treasure: u8,
    #[serde(default)]
    minor: u8,
    #[serde(default)]
    major: u8,
    #[serde(default)]
    relic: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MonolithDto {
    channel: u8,
    way: WayDto,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum WayDto {
    Entrance,
    Exit,
    TwoWay,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WhirlpoolDto {
    divisor: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DwellingDto {
    creatures: Vec<String>,
    blocked: Vec<[u8; 2]>,
    visitable: Vec<[u8; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefugeeCampDto {
    levels: [u8; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MineDto {
    resource: String,
    daily: u32,
    battle_terrain: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AbandonedMineDto {
    guards: String,
    count: [u32; 2],
    battle_terrain: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LighthouseDto {
    sea_points: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShipyardDto {
    price: BTreeMap<String, u32>,
    boat_type: u8,
    offsets: Vec<[i8; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TownDto {
    #[serde(default)]
    boat_offsets: Vec<[i8; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WindmillDto {
    resources: Vec<String>,
    amount: [u32; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WaterWheelDto {
    resource: String,
    first: u32,
    later: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GardenDto {
    gifts: Vec<GiftAmountDto>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GiftAmountDto {
    resource: String,
    amount: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageDto {
    #[serde(default)]
    leaves: bool,
}

/// A kind table without parameters (`scroll = {}`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyDto {}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum ClassDto {
    Treasure,
    Minor,
    Major,
    Relic,
    Special,
}

impl From<ClassDto> for ArtifactClass {
    fn from(class: ClassDto) -> Self {
        match class {
            ClassDto::Treasure => Self::Treasure,
            ClassDto::Minor => Self::Minor,
            ClassDto::Major => Self::Major,
            ClassDto::Relic => Self::Relic,
            ClassDto::Special => Self::Special,
        }
    }
}

fn classes(list: Vec<ClassDto>) -> Vec<ArtifactClass> {
    list.into_iter().map(ArtifactClass::from).collect()
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum PrimaryDto {
    Attack,
    Defense,
    Power,
    Knowledge,
}

impl From<PrimaryDto> for PrimarySkill {
    fn from(skill: PrimaryDto) -> Self {
        match skill {
            PrimaryDto::Attack => Self::Attack,
            PrimaryDto::Defense => Self::Defense,
            PrimaryDto::Power => Self::Power,
            PrimaryDto::Knowledge => Self::Knowledge,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChestDto {
    resource: String,
    gold: Vec<(u8, u32)>,
    #[serde(default)]
    artifact: Vec<ClassDto>,
    full_backpack: u32,
    experience_offset: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArtifactDto {
    classes: Option<Vec<ClassDto>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum GivesDto {
    Primary([u8; 4]),
    Choice { skills: [PrimaryDto; 2], amount: u8 },
    Experience(u32),
    Level,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GiftDto {
    gives: GivesDto,
    #[serde(default)]
    prices: Vec<BTreeMap<String, u32>>,
    admits: Option<u8>,
    #[serde(default)]
    leave: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShrineDto {
    level: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WitchHutDto {
    roe: Vec<String>,
    roe_fixed: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UniversityDto {
    offers: u8,
    price: BTreeMap<String, u32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum HoldsDto {
    Nothing,
    Artifact(Vec<ClassDto>),
    Resources {
        amount: [u32; 2],
        resources: Vec<String>,
    },
    Fixed {
        resources: BTreeMap<String, u32>,
        artifact: Option<Vec<ClassDto>>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DrawDto {
    chance: u8,
    holds: HoldsDto,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum TurnDto {
    Give(BTreeMap<String, u32>),
    Drawn,
    Stays,
    Lost,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BonusDto {
    #[serde(default)]
    morale: i8,
    #[serde(default)]
    luck: i8,
    mark: u8,
}

impl From<BonusDto> for OnceBonus {
    fn from(b: BonusDto) -> Self {
        Self {
            morale: b.morale,
            luck: b.luck,
            mark: b.mark,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FindDto {
    draws: Vec<DrawDto>,
    full_backpack: Option<TurnDto>,
    #[serde(default)]
    question: bool,
    bonus: Option<BonusDto>,
    #[serde(default)]
    leaves: bool,
    #[serde(default)]
    team: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GuardDto {
    creature: String,
    count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StacksDto {
    creature: String,
    stacks: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PyramidDto {
    split: GuardDto,
    fixed: StacksDto,
    level: u8,
    looted: BonusDto,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MonsterDto {
    levels: Option<[u8; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroundDto {
    battlefield: String,
    #[serde(default)]
    no_native: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PickupDto {
    resource: String,
    amount: [u32; 2],
    multiplier: Option<NonZeroU32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PairedDto {
    amount: [u32; 2],
    resources: Vec<String>,
    paired: String,
    multiplier: Option<NonZeroU32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RevealTerrainDto {
    terrains: Vec<String>,
    #[serde(default)]
    price: BTreeMap<String, u32>,
}

/// A radius: an observatory's (`reveal_area`), a Hut of the Magi's, a Cover of Darkness's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RevealAreaDto {
    radius: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyDto {
    key: u8,
}

/// An object type's definition: its one kind table with its references resolved.
/// An object type's change: its `target`, and optionally a `name` and one kind as an
/// `[[object_type]]` has it (E34 M2 T2d3).
fn object_type_override(
    pack: &str,
    mut fields: toml::Table,
) -> Result<ObjectTypeOverride, AdventurePackError> {
    let syntax = |e: toml::de::Error| AdventurePackError::Syntax(e.to_string());
    let mut text = |field: &str| {
        let value = fields.remove(field);
        value.map(toml::Value::try_into::<String>).transpose()
    };
    let (target, name) = (
        text("target").map_err(syntax)?,
        text("name").map_err(syntax)?,
    );
    let target = target.ok_or_else(|| {
        AdventurePackError::Syntax("object_type_override: missing field `target`".to_owned())
    })?;
    let kind = if fields.is_empty() {
        None
    } else {
        // The kind is read as a type's; what the type has beside it is not an override's.
        for (field, value) in [
            ("id", toml::Value::from("kind")),
            ("name", toml::Value::from("")),
            ("visit", toml::Value::from("enter")),
            ("from_above", toml::Value::from(false)),
            ("kind_mark", toml::Value::from(false)),
        ] {
            if fields.insert(field.to_owned(), value).is_some() {
                return Err(AdventurePackError::Syntax(format!(
                    "object_type_override: `{field}` cannot change"
                )));
            }
        }
        let ty = toml::Value::Table(fields).try_into().map_err(syntax)?;
        Some(object_type(pack, ty)?.kind)
    };
    Ok(ObjectTypeOverride {
        target: ContentKey::parse(&target)?,
        name,
        kind,
    })
}

fn object_type(pack: &str, t: ObjectTypeDto) -> Result<ObjectTypeDef, AdventurePackError> {
    let refs = |list: Vec<String>| {
        list.iter()
            .map(|r| reference(pack, r))
            .collect::<Result<Vec<_>, _>>()
    };
    let one = NonZeroU32::MIN;
    let mut kinds = Vec::new();
    if let Some(p) = t.pickup {
        kinds.push(ObjectKindDef::Pickup(PickupDef::Resource {
            resource: reference(pack, &p.resource)?,
            amount: p.amount,
            multiplier: p.multiplier.unwrap_or(one),
        }));
    }
    if let Some(list) = t.pickup_one_of {
        kinds.push(ObjectKindDef::Pickup(PickupDef::OneOf(refs(list)?)));
    }
    if let Some(p) = t.pickup_paired {
        kinds.push(ObjectKindDef::Pickup(PickupDef::Paired {
            amount: p.amount,
            resources: refs(p.resources)?,
            paired: reference(pack, &p.paired)?,
            multiplier: p.multiplier.unwrap_or(one),
        }));
    }
    if let Some(r) = t.reveal_terrain {
        kinds.push(ObjectKindDef::RevealTerrain {
            terrains: refs(r.terrains)?,
            price: r
                .price
                .iter()
                .map(|(k, &a)| Ok((reference(pack, k)?, a)))
                .collect::<Result<_, KeyError>>()?,
        });
    }
    kinds.extend(
        t.reveal_area
            .map(|r| ObjectKindDef::RevealArea { radius: r.radius }),
    );
    kinds.extend(t.key_tent.map(|k| ObjectKindDef::KeyTent { key: k.key }));
    kinds.extend(t.key_guard.map(|k| ObjectKindDef::KeyGuard { key: k.key }));
    kinds.extend(t.key_gate.map(|k| ObjectKindDef::KeyGate { key: k.key }));
    kinds.extend(
        t.monster
            .map(|m| ObjectKindDef::Monster { levels: m.levels }),
    );
    if let Some(g) = t.ground {
        kinds.push(ObjectKindDef::Ground {
            battlefield: reference(pack, &g.battlefield)?,
            no_native: g.no_native,
        });
    }
    let amounts = |map: BTreeMap<String, u32>| {
        map.iter()
            .map(|(k, &a)| Ok((reference(pack, k)?, a)))
            .collect::<Result<Vec<_>, KeyError>>()
    };
    if let Some(c) = t.chest {
        kinds.push(ObjectKindDef::Chest(ChestDef {
            resource: reference(pack, &c.resource)?,
            gold: c.gold,
            artifact: classes(c.artifact),
            full_backpack: c.full_backpack,
            experience_offset: c.experience_offset,
        }));
    }
    kinds.extend(t.artifact.map(|a| ObjectKindDef::Artifact {
        classes: a.classes.map(classes),
    }));
    kinds.extend(t.scroll.map(|_| ObjectKindDef::Scroll));
    if let Some(g) = t.gift {
        kinds.push(ObjectKindDef::Gift(GiftDef {
            gives: match g.gives {
                GivesDto::Primary(gains) => Gives::Primary(gains),
                GivesDto::Choice { skills, amount } => Gives::Choice {
                    skills: skills.map(PrimarySkill::from),
                    amount,
                },
                GivesDto::Experience(amount) => Gives::Experience(amount),
                GivesDto::Level => Gives::Level,
            },
            prices: g
                .prices
                .into_iter()
                .map(amounts)
                .collect::<Result<_, _>>()?,
            admits: g.admits,
            leave: g.leave,
        }));
    }
    kinds.extend(t.shrine.map(|s| ObjectKindDef::Shrine { level: s.level }));
    if let Some(w) = t.witch_hut {
        kinds.push(ObjectKindDef::WitchHut {
            roe: refs(w.roe)?,
            roe_fixed: refs(w.roe_fixed)?,
        });
    }
    kinds.extend(t.scholar.map(|_| ObjectKindDef::Scholar));
    if let Some(u) = t.university {
        kinds.push(ObjectKindDef::University {
            offers: u.offers,
            price: amounts(u.price)?,
        });
    }
    if let Some(f) = t.find {
        let mut draws = Vec::with_capacity(f.draws.len());
        for draw in f.draws {
            draws.push((
                draw.chance,
                match draw.holds {
                    HoldsDto::Nothing => FindContentDef::Nothing,
                    HoldsDto::Artifact(list) => FindContentDef::Artifact(classes(list)),
                    HoldsDto::Resources { amount, resources } => FindContentDef::Resources {
                        amount,
                        resources: refs(resources)?,
                    },
                    HoldsDto::Fixed {
                        resources,
                        artifact,
                    } => FindContentDef::Fixed {
                        resources: amounts(resources)?,
                        artifact: artifact.map(classes),
                    },
                },
            ));
        }
        kinds.push(ObjectKindDef::Find(FindDef {
            draws,
            full_backpack: match f.full_backpack {
                None => None,
                Some(TurnDto::Give(map)) => Some(TurnDef::Give(amounts(map)?)),
                Some(TurnDto::Drawn) => Some(TurnDef::Drawn),
                Some(TurnDto::Stays) => Some(TurnDef::Stays),
                Some(TurnDto::Lost) => Some(TurnDef::Lost),
            },
            question: f.question,
            bonus: f.bonus.map(OnceBonus::from),
            leaves: f.leaves,
            team: f.team,
        }));
    }
    kinds.extend(t.pandora_box.map(|_| ObjectKindDef::PandoraBox));
    kinds.extend(t.event.map(|_| ObjectKindDef::Event));
    if let Some(p) = t.pyramid {
        kinds.push(ObjectKindDef::Pyramid(PyramidDef {
            split: (reference(pack, &p.split.creature)?, p.split.count),
            fixed: (reference(pack, &p.fixed.creature)?, p.fixed.stacks),
            level: p.level,
            looted: OnceBonus::from(p.looted),
        }));
    }
    kinds.extend(
        t.message
            .map(|m| ObjectKindDef::Message { leaves: m.leaves }),
    );
    kinds.extend(t.sea_ground.map(|_| ObjectKindDef::SeaGround));
    kinds.extend(t.hole.map(|_| ObjectKindDef::Hole));
    kinds.extend(t.obelisk.map(|_| ObjectKindDef::Obelisk));
    kinds.extend(t.sanctuary.map(|_| ObjectKindDef::Sanctuary));
    kinds.extend(t.seer_hut.map(|_| ObjectKindDef::SeerHut));
    kinds.extend(t.quest_guard.map(|_| ObjectKindDef::QuestGuard));
    kinds.extend(t.eye_of_the_magi.map(|_| ObjectKindDef::EyeOfTheMagi));
    kinds.extend(
        t.hut_of_the_magi
            .map(|r| ObjectKindDef::HutOfTheMagi { radius: r.radius }),
    );
    kinds.extend(
        t.cover_of_darkness
            .map(|r| ObjectKindDef::CoverOfDarkness { radius: r.radius }),
    );
    let terrain = |t: Option<String>| t.map(|t| reference(pack, &t)).transpose();
    if let Some(m) = t.mine {
        kinds.push(ObjectKindDef::Mine {
            resource: reference(pack, &m.resource)?,
            daily: m.daily,
            battle_terrain: terrain(m.battle_terrain)?,
        });
    }
    if let Some(m) = t.abandoned_mine {
        kinds.push(ObjectKindDef::AbandonedMine {
            guards: reference(pack, &m.guards)?,
            count: m.count,
            battle_terrain: terrain(m.battle_terrain)?,
        });
    }
    kinds.extend(t.lighthouse.map(|l| ObjectKindDef::Lighthouse {
        sea_points: l.sea_points,
    }));
    if let Some(y) = t.shipyard {
        kinds.push(ObjectKindDef::Shipyard {
            price: amounts(y.price)?,
            boat_type: y.boat_type,
            offsets: y.offsets.iter().map(|&[c, r]| (c, r)).collect(),
        });
    }
    if let Some(w) = t.windmill {
        kinds.push(ObjectKindDef::Windmill {
            resources: refs(w.resources)?,
            amount: w.amount,
        });
    }
    if let Some(w) = t.water_wheel {
        kinds.push(ObjectKindDef::WaterWheel {
            resource: reference(pack, &w.resource)?,
            first: w.first,
            later: w.later,
        });
    }
    if let Some(g) = t.garden {
        kinds.push(ObjectKindDef::Garden {
            gifts: g
                .gifts
                .iter()
                .map(|gift| Ok((reference(pack, &gift.resource)?, gift.amount)))
                .collect::<Result<_, KeyError>>()?,
        });
    }
    if let Some(d) = t.dwelling {
        let cells = |list: Vec<[u8; 2]>| list.into_iter().map(|[c, r]| (c, r)).collect();
        kinds.push(ObjectKindDef::Dwelling {
            creatures: refs(d.creatures)?,
            blocked: cells(d.blocked),
            visitable: cells(d.visitable),
        });
    }
    kinds.extend(t.random_dwelling.map(|_| ObjectKindDef::RandomDwelling));
    kinds.extend(
        t.refugee_camp
            .map(|c| ObjectKindDef::RefugeeCamp { levels: c.levels }),
    );
    kinds.extend(t.town.map(|t| ObjectKindDef::Town {
        boat_offsets: t.boat_offsets.iter().map(|&[c, r]| (c, r)).collect(),
    }));
    kinds.extend(t.monolith.map(|m| ObjectKindDef::Monolith {
        channel: m.channel,
        way: match m.way {
            WayDto::Entrance => MonolithWay::Entrance,
            WayDto::Exit => MonolithWay::Exit,
            WayDto::TwoWay => MonolithWay::TwoWay,
        },
    }));
    kinds.extend(t.subterranean_gate.map(|_| ObjectKindDef::SubterraneanGate));
    kinds.extend(
        t.whirlpool
            .map(|w| ObjectKindDef::Whirlpool { divisor: w.divisor }),
    );
    kinds.extend(t.garrison.map(|g| ObjectKindDef::Garrison {
        anti_magic: g.anti_magic,
    }));
    kinds.extend(t.bonus.map(|b| match b {
        BonusKindDto::Week(w) => ObjectKindDef::Bonus {
            mark: w.mark,
            days: w.days.map(|[morale, luck]| (morale, luck)),
            points: w.points,
            drain: w.drain,
        },
        BonusKindDto::Constant(c) => ObjectKindDef::Bonus {
            mark: c.mark,
            days: [(c.morale, c.luck); 7],
            points: c.points,
            drain: c.drain,
        },
    }));
    kinds.extend(
        t.fountain_of_fortune
            .map(|f| ObjectKindDef::FountainOfFortune {
                mark: f.mark,
                values: f.values,
            }),
    );
    kinds.extend(t.magic_well.map(|_| ObjectKindDef::MagicWell));
    kinds.extend(t.magic_spring.map(|_| ObjectKindDef::MagicSpring));
    kinds.extend(t.tavern.map(|_| ObjectKindDef::Tavern));
    kinds.extend(t.den_of_thieves.map(|_| ObjectKindDef::DenOfThieves));
    kinds.extend(t.prison.map(|_| ObjectKindDef::Prison));
    kinds.extend(t.empty.map(|_| ObjectKindDef::Empty));
    if let Some(st) = t.stables {
        kinds.push(ObjectKindDef::Stables {
            points: st.points,
            from: reference(pack, &st.from)?,
            to: reference(pack, &st.to)?,
        });
    }
    kinds.extend(t.sirens.map(|s| ObjectKindDef::Sirens {
        mark: s.mark,
        keep: (s.keep[0], s.keep[1]),
    }));
    if let Some(b) = t.bank {
        let mut levels = Vec::with_capacity(b.levels.len());
        for l in b.levels {
            let a = l.artifacts;
            levels.push(BankLevelDef {
                chance: l.chance,
                guards: l
                    .guards
                    .iter()
                    .map(|g| Ok((reference(pack, &g.creature)?, g.count)))
                    .collect::<Result<_, KeyError>>()?,
                upgrade: l.upgrade,
                resources: amounts(l.resources)?,
                creature: l
                    .creature
                    .map(|c| Ok::<_, KeyError>((reference(pack, &c.creature)?, c.count)))
                    .transpose()?,
                artifacts: [a.treasure, a.minor, a.major, a.relic],
            });
        }
        kinds.push(ObjectKindDef::Bank(BankDef {
            question: match b.question {
                QuestionDto::Attack => BankQuestion::Attack,
                QuestionDto::Search => BankQuestion::Search,
            },
            levels,
            looted: b.looted.map(OnceBonus::from),
            deck: b.deck,
            coast: b.coast,
        }));
    }
    if let Some(m) = t.market {
        kinds.push(ObjectKindDef::Market(Market {
            screens: m
                .screens
                .into_iter()
                .map(|screen| match screen {
                    ScreenDto::Trade => MarketScreen::Trade,
                    ScreenDto::Transfer => MarketScreen::Transfer,
                    ScreenDto::Sell => MarketScreen::Sell,
                    ScreenDto::Buy => MarketScreen::Buy,
                })
                .collect(),
            count: m.count,
            stock: classes(m.stock),
        }));
    }
    if let Some(a) = t.altar {
        let e = a.experience;
        kinds.push(ObjectKindDef::Altar(AltarDef {
            experience: [e.treasure, e.minor, e.major, e.relic, e.special],
            keeps: refs(a.keeps)?,
            places: a.places,
            creature_factor: a.creature_factor,
            creature_divisor: a.creature_divisor,
        }));
    }
    kinds.extend(
        t.hill_fort
            .map(|h| ObjectKindDef::HillFort(HillFort { gold: h.gold })),
    );
    if let Some(f) = t.war_machine_factory {
        kinds.push(ObjectKindDef::WarMachineFactory(WarMachineFactoryDef {
            machines: refs(f.machines)?,
        }));
    }
    let [kind] = <[ObjectKindDef; 1]>::try_from(kinds)
        .map_err(|_| AdventurePackError::ObjectKind(t.id.clone()))?;
    Ok(ObjectTypeDef {
        key: ContentKey::new(pack, &t.id)?,
        name: t.name,
        visit: match t.visit {
            VisitDto::Enter => Visit::Enter,
            VisitDto::Neighbour => Visit::Neighbour,
        },
        from_above: t.from_above,
        kind_mark: t.kind_mark,
        kind,
    })
}

/// Resolves a reference: `name` means `<own pack>:name`, `pack:name` is taken as written.
fn reference(pack: &str, text: &str) -> Result<ContentKey, KeyError> {
    if text.contains(':') {
        ContentKey::parse(text)
    } else {
        ContentKey::new(pack, text)
    }
}

/// Parses the `adventure.toml` of the core pack with this manifest (`""` for a pack without the
/// file).
pub fn parse_adventure(
    manifest: &PackManifest,
    text: &str,
) -> Result<AdventurePack, AdventurePackError> {
    let file: AdventureFile =
        toml::from_str(text).map_err(|e| AdventurePackError::Syntax(e.to_string()))?;
    let pack = manifest.id.as_str();
    let terrains = file
        .terrain
        .into_iter()
        .map(|t| {
            let passage = match (t.passage, t.cost) {
                (PassageDto::Land, Some(cost)) => Passage::Land(cost),
                (PassageDto::Water, Some(cost)) => Passage::Water(cost),
                (PassageDto::Impassable, None) => Passage::Impassable,
                _ => return Err(AdventurePackError::TerrainCost(t.terrain)),
            };
            Ok(TerrainMovementDef {
                terrain: reference(pack, &t.terrain)?,
                passage,
                pathfinding: t.pathfinding,
            })
        })
        .collect::<Result<_, AdventurePackError>>()?;
    let roads = file
        .road
        .into_iter()
        .map(|r| {
            Ok(RoadDef {
                key: ContentKey::new(pack, &r.id)?,
                name: r.name,
                cost: r.cost,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let rivers = file
        .river
        .into_iter()
        .map(|r| {
            Ok(RiverDef {
                key: ContentKey::new(pack, &r.id)?,
                name: r.name,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let object_types = file
        .object_type
        .into_iter()
        .map(|t| object_type(pack, t))
        .collect::<Result<_, _>>()?;
    let object_type_overrides = file
        .object_type_override
        .into_iter()
        .map(|t| object_type_override(pack, t))
        .collect::<Result<_, _>>()?;
    let amounts = |row: &BTreeMap<String, u32>| {
        row.iter()
            .map(|(k, &a)| Ok((reference(pack, k)?, a)))
            .collect::<Result<Vec<_>, KeyError>>()
    };
    let starting_resources = file
        .difficulty
        .iter()
        .map(|d| {
            Ok(StartingResourcesDef {
                human: amounts(&d.human)?,
                computer: amounts(&d.computer)?,
                computer_gold: d.computer_gold,
                computer_quarter: d
                    .computer_quarter
                    .iter()
                    .map(|k| reference(pack, k))
                    .collect::<Result<_, KeyError>>()?,
                computer_sevenths: d.computer_sevenths,
                computer_movement: d.computer_movement.clone(),
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let not_random_monsters = file
        .not_random_monsters
        .iter()
        .map(|k| reference(pack, k))
        .collect::<Result<_, KeyError>>()?;
    let terrain_walkers = file
        .terrain_walker
        .iter()
        .map(|w| {
            Ok(TerrainWalkerDef {
                creature: reference(pack, &w.creature)?,
                terrain: reference(pack, &w.terrain)?,
                counts_as: reference(pack, &w.counts_as)?,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let random_dwellings = file
        .random_dwelling
        .iter()
        .map(|r| {
            let [a, b, c, d, e, f, g] = r.dwellings.each_ref().map(|k| reference(pack, k));
            Ok(RandomDwellingDef {
                faction: reference(pack, &r.faction)?,
                dwellings: [a?, b?, c?, d?, e?, f?, g?],
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let spells = file
        .spell
        .iter()
        .map(|s| {
            Ok(AdventureSpellDef {
                spell: reference(pack, &s.spell)?,
                effect: s.effect.into(),
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let visions = file
        .adventure_visions
        .iter()
        .flat_map(|v| &v.creatures)
        .map(|k| reference(pack, k))
        .collect::<Result<_, KeyError>>()?;
    let flat = file
        .adventure_flat
        .iter()
        .flat_map(|f| &f.types)
        .map(|k| reference(pack, k))
        .collect::<Result<_, KeyError>>()?;
    let altar_factions = file
        .altar_faction
        .iter()
        .map(|a| {
            Ok(AltarFactionDef {
                faction: reference(pack, &a.faction)?,
                artifacts: a.artifacts,
                creatures: a.creatures,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let bonus_resources = file
        .bonus_resource
        .iter()
        .map(|b| {
            Ok(BonusResourceDef {
                faction: reference(pack, &b.faction)?,
                resources: b
                    .resources
                    .iter()
                    .map(|k| reference(pack, k))
                    .collect::<Result<_, KeyError>>()?,
                range: b.range,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    let class_aggression = file
        .class_aggression
        .iter()
        .map(|(class, &hundredths)| {
            Ok(ClassAggressionDef {
                class: reference(pack, class)?,
                hundredths,
            })
        })
        .collect::<Result<_, KeyError>>()?;
    Ok(AdventurePack {
        terrains,
        random_dwellings,
        altar_factions,
        bonus_resources,
        class_aggression,
        roads,
        rivers,
        object_types,
        object_type_overrides,
        starting_resources,
        not_random_monsters,
        terrain_walkers,
        scenery: file.scenery.into_iter().map(|range| range.0).collect(),
        flat,
        largest_map: file.largest_map,
        params: file
            .params
            .map(|p| {
                let battle = p
                    .battle
                    .map(|b| {
                        Ok::<_, KeyError>(BattleTerrainsDef {
                            underground: reference(pack, &b.underground)?,
                            coast: reference(pack, &b.coast)?,
                            coast_battlefield: reference(pack, &b.coast_battlefield)?,
                            sea: reference(pack, &b.sea)?,
                            deck: reference(pack, &b.deck)?,
                            boats: reference(pack, &b.boats)?,
                        })
                    })
                    .transpose()?;
                let monsters = p
                    .monsters
                    .map(|m| {
                        Ok::<_, KeyError>(MonsterParamsDef {
                            aggression: m.aggression,
                            count_words: m.count_words,
                            price_resource: reference(pack, &m.price_resource)?,
                            growth_bp: m.growth_bp,
                            growth_unit: m.growth_unit,
                            growth_cap: m.growth_cap,
                        })
                    })
                    .transpose()?;
                let months = p
                    .months
                    .map(|m| {
                        Ok::<_, KeyError>(MonthParamsDef {
                            odds: m.odds,
                            creatures: m
                                .creatures
                                .iter()
                                .map(|c| reference(pack, c))
                                .collect::<Result<_, _>>()?,
                            monster: reference(pack, &m.monster)?,
                            spawn_one_in: m.spawn_one_in,
                            spawn_factor: m.spawn_factor,
                            spawn_aggression: m.spawn_aggression,
                        })
                    })
                    .transpose()?;
                let market = p
                    .market
                    .map(|m| {
                        let table = |row: BTreeMap<String, u16>| {
                            row.iter()
                                .map(|(k, &v)| Ok((reference(pack, k)?, v)))
                                .collect::<Result<Vec<_>, KeyError>>()
                        };
                        Ok::<_, KeyError>(MarketParamsDef {
                            cost: reference(pack, &m.cost)?,
                            values: table(m.values)?,
                            artifact_values: table(m.artifact_values)?,
                            resources: m.resources,
                            artifacts: m.artifacts,
                            creatures: m.creatures,
                        })
                    })
                    .transpose()?;
                let start = p
                    .start
                    .map(|s| {
                        Ok::<_, KeyError>(StartParamsDef {
                            gold: reference(pack, &s.gold)?,
                            gold_unit: s.gold_unit,
                            gold_range: s.gold_range,
                            artifact: s.artifact.into(),
                            handicaps: s.handicaps,
                        })
                    })
                    .transpose()?;
                Ok::<_, KeyError>(AdventureParamsDef {
                    native_cost: p.native_cost,
                    land_points: p.land_points,
                    scouting_radius: p.scouting_radius,
                    max_map_size: p.max_map_size,
                    max_levels: p.max_levels,
                    max_players: p.max_players,
                    army_slots: p.army_slots,
                    max_stack_count: p.max_stack_count,
                    starting_stack_chances: p.starting_stack_chances,
                    battle,
                    monsters,
                    fly_cost: p.fly_cost,
                    water_walk_cost: p.water_walk_cost,
                    sea_points: p.sea_points,
                    sea_ground: p.sea_ground,
                    flag_radius: p.flag_radius,
                    calendar: CalendarParams {
                        week_days: p.calendar.week_days,
                        month_weeks: p.calendar.month_weeks,
                    },
                    months,
                    dwellings: p.dwellings.map(|d| DwellingParams {
                        guard_level: d.guard_level,
                        guard_factor: d.guard_factor,
                        free_level: d.free_level,
                    }),
                    market,
                    spells: p.spells.map(|s| SpellParams {
                        door_points: s.door_points,
                        portal_points: s.portal_points,
                        target_range: s.target_range,
                        boats_most: s.boats_most,
                        visions_min_radius: s.visions_min_radius,
                    }),
                    start,
                    obelisks: p.obelisks,
                    rumours: p.rumours.map(|r| RumourParams {
                        texts: r.texts,
                        odds: r.odds,
                        leader: r.leader,
                        leader_tries: r.leader_tries,
                        direction: r.direction,
                        regions: r.regions,
                    }),
                })
            })
            .transpose()?,
        spells,
        visions,
        ..AdventurePack::new(manifest.clone())
    })
}

/// Parses and compiles packs given as `(core.toml, adventure.toml)` texts (`""` for a pack
/// without an adventure file) with the profile `profile`: the core ruleset and its adventure part.
pub fn compile(
    packs: &[(&str, &str)],
    profile: &str,
) -> Result<(Ruleset, AdventureRuleset), AdventurePackError> {
    let core_packs = packs
        .iter()
        .map(|(core, _)| h3_pack::parse_pack(core))
        .collect::<Result<Vec<_>, _>>()?;
    let core = Ruleset::compile(&core_packs, profile).map_err(PackError::from)?;
    let adventure = core_packs
        .iter()
        .zip(packs)
        .map(|(core_pack, (_, text))| parse_adventure(&core_pack.manifest, text))
        .collect::<Result<Vec<_>, _>>()?;
    let part = AdventureRuleset::compile(&core, &adventure)?;
    Ok((core, part))
}

/// The three original packs, RoE to SoD, as `(core.toml, adventure.toml)` texts.
pub const ORIGINAL_PACKS: [(&str, &str); 3] = [
    (h3_pack::BASE_CORE, BASE_ADVENTURE),
    (h3_pack::AB_CORE, AB_ADVENTURE),
    (h3_pack::SOD_CORE, SOD_ADVENTURE),
];

#[cfg(test)]
mod tests;
