#!/usr/bin/env python3
"""Reads the running original's state from its memory: the battle's (E17 M2 T3) and the
adventure map's (M2 T6), *provisional*; clients/capture/README.md, "The original's state". Under
Wine the game is a Linux process that maps Heroes3.exe at its image base, so /proc/<pid>/mem
gives its globals and records at their addresses (docs/exe/map.toml, structs.toml). Read only
but for the harness's own timers, a siege's wall states before its first frame (E17 M4 T1b,
`write_walls`), a map still's explored tiles (E24 M1 T3b2, `write_explored`), its heroes' and
boats' facings (E24 M1 T5a, `write_facing`) and its boarded boats' flag colours (E24 M1 T5b2,
`write_boat_colour`), and a map sequence's set-up at its 0 (E24 M2: the speeds in the settings,
`write_u32`; the selected hero's movement points, `write_points`; every object's animation phase,
`write_phases`; the objects' frame steps, `write_frame_steps`; the palette tick's and the
redraw's next times).

  h3mem.py            print the battle's clocks, its stacks' animation state, its log and the
                      hovered dialog item as JSON
  h3mem.py adventure  print the adventure map's state as JSON: the current player, the view,
                      each player's selected hero and resources, every hero on the map

Library use: `Mem` (globals, stacks, battle_heroes, battle_outcome, battlefield; current_player,
player, heroes, all_heroes, hero, hero_named, view, mouse_tile, path, difficulty, tile, explored,
monster, creature_name, artifact_name, dialog_text, dialog_items, level_up_dialog; since E08 T47a
dialog, item_text, spell_name, held_artifact, tactics_phase; since E08 T57 object_at,
universities, dialog_pictures, map_kind, template_bytes; since E17 M4 T3b hovered_item; the map's
stills: write_explored, def_palette, map_due, frame_steps; since E24 M1 T5a boats, standing,
map_heroes, hero_on, write_facing, write_bytes; since E09 T3b towns, town_record, town_at). Needs
a running game (h3drive.py) and the rights to read its memory (root in a sandbox).
"""

import json
import os
import struct
import subprocess
import sys
from pathlib import Path

BATTLE_MANAGER_POINTER = 0x6993D0  # the battle manager while a battle runs
# A siege's walls (E17 M4 T1b; structs.toml, battle_manager): the parts' picture states and hit
# points (i32 by part), the gate's state.
WALL_STATES, WALL_HIT_POINTS, GATE_STATE = 0x13FA8, 0x13F60, 0x53A4
# A siege's fort level (i32 +0x132F4: 0 none, 1 Fort, 2 Citadel, 3 Castle) and its turret records
# (E17 M4 T2b; structs.toml, battle_manager's `turrets`, `siege_turret_records` 0x466C50): the
# keep's, the lower tower's and the upper tower's, 0x24 bytes each, their battle DEF (a pointer
# +0x4, 0: not set up), facing (+0x14), group (+0x18) and frame (+0x1C), i32 each.
FORT, TURRETS, TURRET_SIZE, TURRET_DEF, TURRET_POSE = 0x132F4, 0x13D78, 0x24, 0x4, 0x14
# The adventure map (M2 T6; structs.toml: game, hero, player_record, adventure_manager).
GAME_POINTER = 0x6994E8
ADVENTURE_MANAGER_POINTER = 0x699268
CURRENT_PLAYER = 0x69CCA8  # the colour whose turn runs
# Game: the map's side +0x1FC44, the players +0x20AD0 (0x168 each), the heroes +0x21620 (156,
# 0x492 each, by hero type).
MAP_SIDE, PLAYERS, PLAYER_SIZE, HEROES, HERO_COUNT, HERO_SIZE = (
    0x1FC44, 0x20AD0, 0x168, 0x21620, 156, 0x492)
# Hero: tile x, y, level (i16 at +0x0, +0x2, +0x4), owner (i8 +0x22, -1 none), name (+0x23, 13
# bytes), the day's points (i32 +0x49) and the points left (i32 +0x4D); E17 H1: experience (u32
# +0x51), the hero's level (u16 +0x55), the army (seven creature types i32 +0x91, then seven
# counts), the secondary skills' levels by skill id (u8[28] +0xC9), the primary skills (i8[4]
# +0x476, with the worn artifacts' bonuses).
EXPERIENCE, HERO_LEVEL, ARMY, SECONDARY, PRIMARY = 0x51, 0x55, 0x91, 0xC9, 0x476
# E08 T32b1 (batch E4; structs.toml, hero): the level seed (u8 +0x8F) and the levels a magic
# school (i16 +0x3F) and Wisdom (u8 +0x90) were last offered at; each secondary skill's slot in
# the hero's list (u8[28] +0xE5, 1-8 in the order learned); the worn artifacts by slot (19
# entries +0x12D) and the backpack (64 entries +0x1D4, their number u8 +0x3D4), 8 bytes an entry:
# the artifact's id (i32, -1 none), then its subtype (hero_give_backpack_artifact 0x4E2F90).
SEED, SCHOOL_OFFER, WISDOM_OFFER, SLOTS = 0x8F, 0x3F, 0x90, 0xE5
WORN, WORN_SLOTS, BACKPACK, BACKPACK_SLOTS, BACKPACK_COUNT = 0x12D, 19, 0x1D4, 64, 0x3D4
# The artifact setup table (a pointer at 0x660B68, 0x20 bytes a record, filled from ARTRAITS.TXT
# by 0x44CD50): the name (char* +0x0, H3API's H3ArtifactSetup).
ARTIFACT_TABLE_POINTER, ARTIFACT_SIZE = 0x660B68, 0x20
# The worn slots' names (h3-experiment's SLOT_NAMES: the map's order is the game's).
ARTIFACT_SLOTS = ("head", "shoulders", "neck", "right hand", "left hand", "torso", "right ring",
                  "left ring", "feet", "misc 1", "misc 2", "misc 3", "misc 4", "war machine 1",
                  "war machine 2", "war machine 3", "war machine 4", "spell book", "misc 5")
# The secondary skills by id (SSTRAITS.TXT's order; names as the packs harvest them).
SKILLS = ("Pathfinding", "Archery", "Logistics", "Scouting", "Diplomacy", "Navigation",
          "Leadership", "Wisdom", "Mysticism", "Luck", "Ballistics", "Eagle Eye", "Necromancy",
          "Estates", "Fire Magic", "Air Magic", "Water Magic", "Earth Magic", "Scholar", "Tactics",
          "Artillery", "Learning", "Offense", "Armorer", "Intelligence", "Sorcery", "Resistance",
          "First Aid")
# Game (E17 H1): the difficulty (i8 +0x1F6D8, 0 easy to 4 impossible), the tiles (a pointer
# +0x1FC40, level by level, row by row, 0x26 bytes each), two levels (u8 +0x1FC48).
DIFFICULTY, TILES, TWO_LEVELS, TILE_SIZE = 0x1F6D8, 0x1FC40, 0x1FC48, 0x26
# The game's version (E08 T57; structs.toml game +0x1F698 map_kind: 0 RoE, 1 AB, 2 SoD).
MAP_KIND, MAP_KINDS = 0x1F698, ("RoE", "AB", "SoD")
# The date (E17 H2; H3API's H3Main date): the day of the week, the week and the month, u16 each.
DATE = 0x1F63E
DIFFICULTIES = ("easy", "normal", "hard", "expert", "impossible")
# A tile (map_item): the class's word (u32 +0x0; a monster's count bits 0-11, aggression 12-16
# signed, never flees 17, does not grow 18), class (i32 +0x1E), subclass (i16 +0x22).
MONSTER_CLASS = 54
# The tiles' vision words (E08 T37a; map.toml tile_vision_pointer 0x6989F8, tile_vision_word
# 0x4F79B0): a pointer to a u16 per tile at (level x side + y) x side + x, its low byte one
# explored bit per player (bit n for colour n), its bit 8 the guard flag.
TILE_VISION_POINTER = 0x6989F8
# The adventure pathfinder (pathfinder_run 0x56B440; E24 M3 T6a1): its nodes at +0x24.
PATHFINDER_POINTER = 0x699284
# The adventure manager's DEFs of the view (E24 design §1.3, §1.6; adventure_tick 0x4ED490): a
# DEF's pointer at manager +0x60 + 4 x terrain (water +0x80, lava +0x7C) and +0x88 + 4 x river
# (clear +0x8C, mud +0x94, lava +0x98); a DEF's 16-bit palette (a pointer at +0x20), its 256
# colours from +0x1C (H3API's H3LoadedDef, H3Palette565; palette16_rotate 0x522950). The objects'
# frame steps: manager +0x100 (design §1.6).
TERRAIN_DEFS, RIVER_DEFS, DEF_PALETTE, PALETTE_COLOURS, FRAME_STEPS = 0x60, 0x88, 0x20, 0x1C, 0x100
# The map's objects (E24 M1 T4a; structs.toml adventure_manager +0x5C, map_object): the map at
# manager +0x5C, its object records' vector at map +0x14 (begin, end), 12 bytes each in the map's
# order: +0x4 x, y, level; +0x8 the template (u16); +0xA the animation phase (design §1.6).
MANAGER_MAP, MAP_OBJECTS, OBJECT_RECORD = 0x5C, 0x14, 12
# The map's object templates (E24 M1 T4b; design §2.7): a vector at map +4 of 0x44-byte records,
# the DEF's name a string at +0 (its characters' pointer at +4, its length at +8), the class at
# +0x38, the subclass at +0x3C. A new game appends a copy for each random object it draws
# (0x4C9990) and points the object's record at it.
MAP_TEMPLATES, TEMPLATE_RECORD, TEMPLATE_CLASS = 0x4, 0x44, 0x38
# The heroes and boats on the map (E24 M1 T5a; design §2.8): a tile's word (+0x0) is the index
# of the hero (class 34, among the 156 by type) or boat (class 8) standing there when the tile has
# the entrance bit (+0xD 0x10) and the word is not -1 (view_tile_heroes_boats 0x40FB30). A hero's
# class (i32 +0x30: its map DEF), facing (u8 +0x47) and status (u32 +0x105: bit 18 in a boat);
# its boat is the one in use (u8 +0x18) whose hero (i32 +0x20) is its id (i32 +0x1A) with a hero
# aboard (u8 +0x24; hero_boat 0x4CE900). The boats: a vector at game +0x4E3BC (begin, end), 0x28
# bytes each: tile x, y, level (i16 +0x0, +0x2, +0x4), type (i8 +0x1A), facing (i8 +0x1B), the
# flag's colour (i8 +0x1C).
HERO_CLASS_FIELD, HERO_ID, HERO_FACING, HERO_STATUS, IN_BOAT = 0x30, 0x1A, 0x47, 0x105, 1 << 18
BOATS, BOAT_RECORD, BOAT_FACING, BOAT_COLOUR = 0x4E3BC, 0x28, 0x1B, 0x1C
HERO_OBJECT, BOAT_OBJECT, ENTRANCE = 34, 8, 0x10
# The Whirlpools' list (E08 T100b, batch E11b; structs.toml game +0x4E77C, setup_whirlpools
# 0x4C1F88): the vector's begin and end at +0x4E780, +0x4E784 (its first word, as the gates' at
# +0x4E78C, is not a pointer; observed: begin there 0), packed positions (u32, `unpack`).
WHIRLPOOLS = 0x4E780
# The mines' and Lighthouses' records (E08 T79a, batch E9a; survey E08-economy §2.1, structs.toml
# "mine_record"): a vector at game +0x4E38C (begin, end), 0x40 bytes each: the owner (i8 +0x0, -1
# none), the resource (i8 +0x1: a mine's subclass 0-6, an abandoned mine's drawn one, 100 for a
# Lighthouse), the abandoned flag (u8 +0x2), the guards (creature types i32 +0x4 to +0x1F, counts
# i32 +0x20 to +0x3B), the entrance's column, row and level (u8 +0x3C to +0x3E). A hero's record
# keeps the class and word of the object under it (i32 +0xC, +0x14; hero_hide).
MINES, MINE_RECORD, MINE_GUARDS, MINE_ENTRANCE, LIGHTHOUSE = 0x4E38C, 0x40, 0x4, 0x3C, 100
HERO_UNDER_CLASS, HERO_UNDER_WORD = 0xC, 0x14
# The garrisons' records (E08 T110, batch E12a; survey E08-garrisons-bonuses §2, structs.toml
# "garrison_record", `read`): a vector at game +0x4E3AC (begin, end as the mines'), 0x40 bytes
# each: the owner (i8 +0x0, -1 none), the army (creature types i32 +0x4 to +0x1F, counts i32
# +0x20 to +0x3B), removable (u8 +0x3C), the entrance's column, row and level (u8 +0x3D to +0x3F,
# the level's low 4 bits). A garrison's entrance tile's word is its index (class 33; AB's 219
# loaded as 33).
GARRISONS, GARRISON_RECORD, GARRISON_ARMY, GARRISON_REMOVABLE, GARRISON_ENTRANCE = (
    0x4E3AC, 0x40, 0x4, 0x3C, 0x3D)
# The dwellings' records (E08 T90, batches E10a and E10b; survey E08-dwellings §2.1, structs.toml
# "dwelling_record", all `read`): a vector at game +0x4E39C (begin, end as the mines'), 0x5C bytes
# each: the class (u8 +0x0, 17 or 20), the subclass (u8 +0x1), four creature types (i32 +0x4, -1
# none), their counts (i16 +0x14), the guards' seven types (i32 +0x1C) and counts (i32 +0x38), the
# entrance's column, row and level (u8 +0x54), the owner (i8 +0x57, -1 none). The players' team
# bytes (i8 x 8 at game +0x1F879, by colour). A tile's access byte (+0xD: 0x01 cannot be entered,
# 0x10 an object's entrance: ENTRANCE; structs.toml map_item). The hire dialog (H3RecruitMgr,
# vtable 0x640C70; structs.toml "recruit_dialog"): the ally's flag (u8 +0x4C), the selected type
# (i32 +0x50) and index (+0x58), the four types (i32 +0x5C) and pointers to their counts (+0x6C),
# the gold cost (i32 +0x84), the other resource (+0x88) and its cost (+0x8C), the most (i32 +0xAC),
# the amount (i32 +0xB8); its items Max 532, Recruit 30722 and Close 30721 (a state with bit 8 or
# 0x20 disabled, as `buttons`). The status bar's item 200 in the adventure dialog (map_hint
# 0x40B150 writes the hint into the message buffer 0x6973D8, then into item 200). object_names
# 0x6A79EC (232 pointers, by class) and player_owned_names 0x6A5898 (8 pointers, by colour).
DWELLINGS, DWELLING_RECORD, DWELLING_GUARDS, DWELLING_ENTRANCE, DWELLING_OWNER = (
    0x4E39C, 0x5C, 0x1C, 0x54, 0x57)
TEAMS, ACCESS, BLOCKED = 0x1F879, 0xD, 0x01
# The topmost dialog while a hire dialog shows has the vtable 0x640C4C (observed under Wine, E08
# T90), not the manager's 0x640C70: the manager object (H3RecruitMgr; the fields above) is a
# separate object 0x80 bytes after the dialog in the heap (observed once, a Barracks' dialog), no
# pointer to the dialog in it; `recruit_manager` tries that address and else scans the writable
# memory for the vtable. The hire dialog's slider is an item of vtable 0x641D50, id 559
# (observed), 135 x 16 pixels, a click on its right end adds one to the amount.
RECRUIT_DIALOG, RECRUIT_VTABLE, RECRUIT_NEXT, SLIDER_VTABLE = 0x640C4C, 0x640C70, 0x80, 0x641D50
RECRUIT_AVAILABLE = 521  # E08 T129b: the Available count's text item (observed)
RECRUIT_MAX, RECRUIT_BUTTONS = 0xAC, {"max": 532, "recruit": 30722, "close": 30721}
STATUS_BAR, MESSAGE_BUFFER, OBJECT_NAMES, OWNED_NAMES, DISABLED = 200, 0x6973D8, 0x6A79EC, 0x6A5898, 0x28
# A player's day's income (E08 T79b, batch E9b; survey E08-economy §8.1, structs.toml
# "player_record"): seven i32 at +0x108, wood to gold, computed at each day's start
# (player_daily_income 0x4B8AF0) and kept until the next; its Mystical Gardens' mask (u32 +0xB8,
# a bit per Garden by the index in its word's bits 0-4, §9.3). A wandering monster's word keeps
# the sixteenths of its count in bits 27-30 (§10.1; the count in bits 0-11).
PLAYER_INCOME, PLAYER_GARDENS, SIXTEENTHS_SHIFT = 0x108, 0xB8, 27
# The map hint's visit marks (E24 M3 T6a2a; E24 design §4.11, structs.toml): per class the kind
# whose bit of the viewing player in the game's kinds_visited (u8[28] +0x4E344) shows its bonus
# ("word": the object's word's bit 5 + the shown player, 0x69778C; None no bonus) and its mark's
# rule: ("flags", mask) the selected hero's status +0x105 has a bit of the mask; ("hero", offset)
# the bit (word & 0x1F) of the selected hero's u32 there; ("player", offset, bit) the bit (word &
# 0x1F) of the player's u32 there and, with a bit, that bit of the word clear; ("owner",) the
# word's bit 5 + the selected hero's owner; those with a selected hero only; ("garden",) as
# ("player", 0xB8, 10) without one; ("obelisk",) the viewing player's bit of the game's u8 at
# +0x4E3E9 + the word; ("current",) the word's bit 5 + the current player (always a mark);
# ("left", mask) that bit set, then visited when the word's bits of the mask are clear (none
# without the bit); None no mark.
KINDS_VISITED, OBELISKS_VISITED, SHOWN_PLAYER = 0x4E344, 0x4E3E9, 0x69778C
VISIT_RULES = {
    4: (None, ("hero", 0x73)), 11: (0, ("flags", 1 << 2)), 14: (1, ("flags", 1 << 3)),
    22: (None, ("player", 0xC0, None)), 23: (7, ("hero", 0x5B)), 28: (2, ("flags", 1 << 13)),
    30: ("word", ("flags", 1 << 5 | 1 << 27 | 1 << 28 | 1 << 29)), 31: (13, ("flags", 1 << 14)),
    32: (4, ("hero", 0x5F)), 35: (14, None), 38: (22, ("flags", 1 << 4 | 1 << 25)),
    39: (None, ("player", 0xC4, None)), 41: (6, ("hero", 0x6F)), 47: (9, ("hero", 0x77)),
    48: (15, ("player", 0xBC, 6)), 49: (25, ("flags", 1)), 51: (8, ("hero", 0x63)),
    52: (16, ("flags", 1 << 15)), 55: (None, ("garden",)), 56: (26, ("flags", 1 << 7)),
    57: (None, ("obelisk",)), 61: (11, ("hero", 0x67)), 63: (None, ("owner",)),
    64: (17, ("flags", 1 << 16)), 92: (None, ("flags", 1 << 20)), 94: (None, ("flags", 1 << 1)),
    96: (23, ("flags", 1 << 8 | 1 << 26)), 100: (5, ("hero", 0x57)), 104: (24, None),
    105: (None, ("current",)), 107: (10, ("hero", 0x7B)), 108: (None, ("current",)),
    109: (None, ("left", 0x1F)), 110: (27, ("flags", 1 << 6)), 112: (None, ("left", 0xF << 13)),
}
# The owners' and contents' hints (E24 M3 T6a2b; E24 design §4.12, structs.toml): the game's mines
# and Lighthouses (+0x4E38C, 0x40 bytes: owner i8 +0, resource +1, abandoned +2, the guards' army
# +4), creature banks (+0x4E3DC, 0x6C bytes: the guards' army +0; a bank's tile word: its index
# bits 13-24, looted bit 25, the visitors' bits 5 + colour), the kinds of a Witch Hut (12), a Tree
# (18) and the Shrines (19-21) in kinds_visited; the Keymaster's Tents' visitors by colour (u8[8]
# +0x4E364); a hero's spells (u8[70] +0x430) and Trees visited (u32 +0x6B); a quest: its vtable
# QUEST_VTABLE + 0x3C x its type (1-9, `quest_create` 0x573240), its texts' variant (i32 +0x38),
# its data from +0x40. The classes: a mine 53, the banks, the Shrines 88-90, a Tree 102, a Witch
# Hut 113, a Seer's Hut 83, a Quest Guard 215; a Keymaster's Tent 10 is a visit rule's.
MINES, MINE_SIZE, BANKS, BANK_SIZE, KEYMASTERS = 0x4E38C, 0x40, 0x4E3DC, 0x6C, 0x4E364
# E08 T120 (batch E13; structs.toml creature_bank_record): a bank's record beyond its guards: the
# reward's resources (i32[7] +0x38, wood to gold), creature (i32 +0x54, -1 none) and count (i8
# +0x58), the artifacts' vector (begin +0x60, end +0x64, an i32 id each, relics first). The
# artifact setup record's class (u32 +0xC; H3API's H3ArtifactSetup type: 1 special, 2 treasure,
# 4 minor, 8 major, 16 relic).
BANK_RESOURCES, BANK_CREATURE, BANK_COUNT, BANK_ARTIFACTS = 0x38, 0x54, 0x58, 0x60
ARTIFACT_CLASS = 0xC
ARTIFACT_CLASSES = {1: "special", 2: "treasure", 4: "minor", 8: "major", 16: "relic"}
WITCH_KIND, TREE_KIND, SHRINE_KIND = 12, 18, 19
HERO_SPELLS, HERO_TREES, BANK_LOOTED = 0x430, 0x6B, 1 << 25
QUEST_VTABLE, QUEST_VTABLE_SIZE, QUEST_VARIANT = 0x64174C, 0x3C, 0x38
BANK_CLASSES = (16, 24, 25, 84, 85)
CONTENT_CLASSES = (10, 53, 83, 88, 89, 90, 102, 113, 215) + BANK_CLASSES
# E08 T129a (batch E14's markets; survey docs/rules/surveys/E08-trades.md §3, read live under
# Wine): the trade window runs one dialog a screen (market_window_run 0x5EA130), each known by
# its vtable: 0 resources for resources 0x6439F8, 1 the transfer 0x643A34, 2 artifacts bought
# 0x643A70, 4 creatures sold 0x643AE8 (3, the town's artifacts sold, not seen). Every screen
# keeps its state in the same globals (its procedure, 0x5ECFE0, 0x5ED550, 0x5ED9E0, 0x5EE890,
# read): the inputs market_screen, market_kind, market_count, market_hero (a hero record's
# address, 0 none) and market_artifacts (the seven for sale), and the selection: `given` (screen
# 0 and 1 the resource given, 2 the paying resource, 4 the hero's slot; -1 none), `wanted` (0
# and 4 the resource wanted, 1 the recipient's place in the list, 2 the entry), `rate` and
# `per_unit` (1: one given for `rate` wanted, the slider counting the given; 0: `rate` given for
# one wanted, the slider counting the wanted), the slider's `most` and `amount`, `traded` (1
# after a trade). A trade clears `given` and `wanted` to -1; the other values stay until the next
# selection, closing included (the window's end sets market_screen to 0x7802). The slider is the
# item 6 (SLIDER_VTABLE); the transfer's recipients the items 70-76, each with its flag (49-55,
# its frame the colour) where shown.
MARKET_SCREENS = {0x6439F8: 0, 0x643A34: 1, 0x643A70: 2, 0x643AE8: 4}
MARKET_GLOBALS = {"screen": 0x6AAAA4, "kind": 0x6AAAC4, "count": 0x6AAA98, "hero": 0x6AAA78,
                  "artifacts": 0x6AAA74, "given": 0x6AAA90, "wanted": 0x6AAACC,
                  "rate": 0x6AAAC0, "per_unit": 0x6AAA80, "most": 0x6AAA94, "amount": 0x6AAAB0,
                  "traded": 0x6AAAAC}
MARKET_SLIDER, MARKET_FLAGS, MARKET_RECIPIENTS = 6, 49, 70
# E09 T54 (batch TWN-6; survey docs/rules/surveys/E09-trades.md §2.4): screen 3, the artifacts
# sold (market_sell_artifact_create 0x5E5730; reached at a town's Tower or Dungeon with the
# merchants and a visitor), its dialog's vtable read live under Wine; its backpack offset
# `market_backpack_offset` 0x6AAA70 (u8). Its places: the pictures 84 + p (the frame the artifact
# drawn, p 0 to 17 the worn positions, 18 to 22 the backpack's five) under the frames 107 + p.
MARKET_SCREENS[0x643AAC] = 3
MARKET_OFFSET, MARKET_PICTURES = 0x6AAA70, 84
# E09 T54 (batch TWN-6's TWN-6-2 and TWN-6-8; survey §3): the Artifact Merchants' seven, one stock
# for the game (game +0x1F664, i32[7]: three treasures, three minors, one major; -1 an entry
# bought), drawn at the new game and on the first day of each month from the second.
STOCK = 0x1F664
# E09 T54 (TWN-6-5 to TWN-6-7): the town screen's town, the town manager's +0x38 (a record's
# address; `town_manager_pointer` 0x6994FC).
TOWN_MANAGER, TOWN_MANAGER_TOWN = 0x6994FC, 0x38
# E24 M7 T1b1 (docs/epics/E24-design-m7.md §7.6, §7.12; docs/exe/map.toml): the town manager's
# pieces (u32[44] from +0x5C, their count +0x10C), the faction its pieces are of (+0x110), its
# split mode (+0x1C4) and its dialog (+0x118); a piece's frame count (+0x0), frame counter (+0x4),
# place (+0x8, +0xC), shown flag (+0x18) and building (+0x1C); the dialog's town list top (+0x4C)
# and creature panel's creatures (+0x94, i32[8], -1 an empty cell); the shown town's place in the
# screen player's town list (`town_screen_list_place`) and the hovered building
# (`town_hovered_building`).
TOWN_PIECES, TOWN_PIECE_COUNT, TOWN_PIECES_MAX = 0x5C, 0x10C, 44
TOWN_PIECES_FACTION, TOWN_SPLIT, TOWN_DIALOG = 0x110, 0x1C4, 0x118
TOWN_PIECE_SIZE, TOWN_PIECE_SHOWN = 0x20, 0x18
TOWN_LIST_TOP, TOWN_CELLS = 0x4C, 0x94
TOWN_LIST_PLACE, TOWN_HOVERED = 0x6AAA50, 0x6AA9E8
# The Black Markets' records (black_market_draw 0x4C0E31; game +0x1F680's vector, begin +0x1F684
# and end +0x1F688): seven i32 artifact ids each (-1 a sold entry), a market's object word the
# index of its record (observed: the two of batch E14 0 and 1 in the walk's order).
BLACK_MARKETS, BLACK_MARKET_SIZE, BLACK_MARKET_CLASS = 0x1F684, 28, 7
# E08 T129b (batch E14's services; survey docs/rules/surveys/E08-trades.md §12, §13; the fields
# read in the procedures, the items observed under Wine). The Altar of Sacrifice's dialog
# (altar_dialog_create 0x55FDD0, vtable 0x641620, 0x240 bytes read): its screen +0x74 (1 the
# artifacts', 0 the creatures'), the screens allowed +0x75 (artifacts) and +0x76 (creatures), the
# total +0x78; the altar's 22 places a vector of 16-byte records, begin +0xC0 and end +0xC4 (the
# artifact, -1 an empty place; its second word, a scroll's spell; the worn position it came from,
# 19 the backpack; its experience); each army slot's amount +0x138 (stride 0x20), the slot
# selected +0x214 (-1 none). Its pointers to its items (ALTAR_ITEM_FIELDS): the experience
# lacking's text +0x7C, the total's +0x80, the cursor's artifact +0x90 (a picture: the frame the
# artifact, drawn while one is held), the slider +0x94 (its ticks +0x48: the most and one), the
# buttons +0xA0 to +0xB8.
ALTAR_VTABLE, ALTAR_SIZE, ALTAR_TOTAL, ALTAR_PLACES = 0x641620, 0x240, 0x78, 0xC0
ALTAR_AMOUNTS, ALTAR_SLOT_STRIDE, ALTAR_SELECTED, SLIDER_TICKS = 0x138, 0x20, 0x214, 0x48
ALTAR_ITEM_FIELDS = {"lacking": 0x7C, "total": 0x80, "held": 0x90, "slider": 0x94,
                     "from backpack": 0xA0, "sacrifice": 0xA4, "all": 0xA8, "creatures": 0xAC,
                     "max": 0xB0, "all creatures": 0xB4, "artifacts": 0xB8}
# The Hill Fort's dialog (hill_fort_dialog_create 0x4E75F0, vtable 0x63EB68; hill_fort_rows
# 0x4E7EB0 read): seven rows from +0x4C, 0x50 bytes each: the count's text +0x0, the price's
# text +0xA (the gold, or the level-1 and the empty rows' words), the second resource's amount's
# text +0x14, the price by resource +0x20 (seven i32, wood to gold), the second resource shown
# +0x3C (-1 none), the creature +0x40 (-1 an empty slot), the count +0x44, the level +0x48 (0 to
# 6), the state +0x4C (0 no upgrade, 1 affordable, 2 not); the whole's price +0x27C (seven i32)
# and state +0x298 (1 affordable, 0 nothing upgrades, 2 not).
HILL_FORT_VTABLE, HILL_FORT_SIZE, HILL_FORT_ROWS, HILL_FORT_ROW = 0x63EB68, 0x2A0, 0x4C, 0x50
HILL_FORT_SUM, HILL_FORT_WHOLE = 0x27C, 0x298
# The palette tick's next time (palette_tick_time 0x6989B4: the tick 0x4ED490 rotates once the
# clock reaches it and sets it to now + 200 on the map). The adventure map's idle step redraws
# the view once the clock reaches FRAME_DEADLINE (0x408A88; design §1.6).
PALETTE_TICK_TIME = 0x6989B4
# The creature table (a pointer at 0x6747B0; 0x74 bytes a record): the singular and plural names
# (char* +0x14, +0x18).
CREATURE_TABLE_POINTER, CREATURE_SIZE = 0x6747B0, 0x74
# The dialogs (E17 H1, observed; H3API's layouts, its addresses 0x50 higher in this executable's
# data): the window manager (a pointer at 0x699280) holds the topmost dialog at +0x54; a dialog
# lists its items from +0x2C, each item the next at +0x8, its id an i16 at +0x10; a text item
# holds its text as a string record at +0x30 (the characters' pointer +0x34, the length +0x38).
WINDOW_MANAGER_POINTER, TOP_DIALOG, FIRST_ITEM, NEXT_ITEM, ITEM_ID, ITEM_TEXT = (
    0x699280, 0x54, 0x2C, 0x8, 0x10, 0x34)
# A picture item (H3API's H3DlgDef, 0x48 bytes; its constructor 0x4EA720): the vtable 0x63EC48 at
# +0x0, the loaded DEF (+0x30, its name at +0x4) and the frame shown (i32 +0x34, the same place
# as a text item's characters). The level-up dialog (`level_up_dialog` 0x4F8880, E08 T32b1) shows
# the primary skill raised as item 2009 (pskil42.def, frame 0-3: attack, defense, power,
# knowledge) and the offered skills as items 2010 (left, or the only one) and 2011 (right),
# secskill.def frame 3 x skill + 3 + the hero's level of it before (hero_level_up 0x4DAABD): the
# skill and the level it would reach; an item is missing for a missing offer.
PICTURE_VTABLE, PICTURE_DEF, PICTURE_FRAME, DEF_NAME = 0x63EC48, 0x30, 0x34, 0x4
LEVEL_UP_PRIMARY, LEVEL_UP_LEFT, LEVEL_UP_RIGHT = 2009, 2010, 2011
PRIMARY_SKILLS = ("attack", "defense", "power", "knowledge")
# A dialog's place (E08 T47a, observed; H3API's H3BaseDlg): x, y, width, height (i32 +0x18 to
# +0x24); an item's (H3DlgItem) relative to it (i16 x +0x18, y +0x1A, u16 width +0x1C, height
# +0x1E) and its state (u16 +0x16). So a click finds an item by its id wherever its dialog stands.
DIALOG_BOX, ITEM_STATE, ITEM_BOX = 0x18, 0x16, 0x18
# The artifact held on the cursor in the hero screen and the exchange (map.toml held_artifact
# 0x698A88: its id, -1 none; E08 T47a).
HELD_ARTIFACT = 0x698A88
# The spell table (map.toml spell_table_pointer 0x687F58, 0x88 bytes a record): the name (char*
# +0x10) and the level (i32 +0x18), observed (E08 T47a; H3API's H3Spell).
SPELL_TABLE_POINTER, SPELL_SIZE, SPELL_NAME = 0x687F58, 0x88, 0x10
# Hero (E08 T47a; structs.toml, hero): the flags (u8 +0x48: bit 0 tight, bit 1 the tactics
# formation) and the learned spells (u8[70] +0x3EA, one byte per spell id).
FLAGS, LEARNED_SPELLS, SPELL_COUNT = 0x48, 0x3EA, 70
# The battle manager's tactics phase (i32 +0x13D68, structs.toml battle_manager; E08 T47a).
TACTICS_PHASE = 0x13D68
# Hero (E08 T57, batch E7; structs.toml, hero): the spell points (i16 +0x18), the status flags
# (u32 +0x105: bit 21 a Warrior's Tomb's penalty taken, bit 12 a looted Pyramid's), the morale
# and luck bonuses until the next battle's end (i8 +0x11A, +0x11B).
SPELL_POINTS, STATUS, MORALE_BONUS, LUCK_BONUS = 0x18, 0x105, 0x11A, 0x11B
# E09 T34 (batch TWN-4; survey docs/rules/surveys/E09-tavern.md §2, §4): the status flags' bit 17
# a returning offer (hero_leave_game 0x4D9EC0 sets it after a retreat or a surrender; cleared at
# its owner's turn end and by a hire's hero_place), bit 18 in a boat; a hero's type (i32 +0x1A,
# its record's index) and class (i32 +0x30, hero_class_name 0x4D8F70); a player's two tavern
# offers (i32 +0x28, +0x2C: hero types, -1 empty); the game's hero pool (i8 +0x4DF18 by type: -1
# free, a colour its owner's, 0x40 reserved, 0x41 a prisoner's) and the types' colour masks (u8
# +0x4DFB4); the hero info table (a pointer at 0x67DCE8, 0x5C bytes a type: the small portrait's
# name +0x30, the large one's +0x34) and the classes (a pointer at 0x67DCEC, 0x40 bytes a class:
# the name +0x4).
RETURNING_BIT, BOAT_BIT = 1 << 17, 1 << 18
HERO_TYPE, HERO_CLASS, PLAYER_OFFERS = 0x1A, 0x30, 0x28
POOL, POOL_MASKS, POOL_RESERVED, POOL_PRISONER = 0x4DF18, 0x4DFB4, 0x40, 0x41
HERO_INFO_POINTER, HERO_INFO_SIZE, SMALL_PORTRAIT = 0x67DCE8, 0x5C, 0x30
HERO_CLASSES_POINTER, HERO_CLASS_SIZE, HERO_CLASS_NAME = 0x67DCEC, 0x40, 0x4
# Game (E08 T57; structs.toml, game): the Universities' vector (begin +0x4E3CC, end +0x4E3D0),
# four i32 skills each, indexed by a University's tile word's bits 13-24 (university_skills
# 0x405E10).
UNIVERSITIES, UNIVERSITY_SIZE = 0x4E3CC, 16
# The signs' and Ocean Bottles' messages (E08 T68b; structs.toml, game +0x4E37C): a vector (begin,
# end), 20 bytes a record, indexed by the object's word: a "has text" byte (+0x0), then the text as
# the game's string, its characters' pointer at +0x8 and its length at +0xC (load_message_body
# 0x501270). A tile's terrain (map_item +0x4; 8 water).
MESSAGES, MESSAGE_RECORD, MESSAGE_TEXT, MESSAGE_LENGTH = 0x4E37C, 20, 0x8, 0xC
TILE_TERRAIN, WATER = 0x4, 8
# A message box's pictures (E08 T57, observed under Wine at a Treasure Chest; message_box_build
# 0x4F6990): a picture item (PICTURE_VTABLE) with its caption, a text item whose box starts at the
# picture's bottom; a choice's frames (vtable 0x63FE1C) are items 0x7809 + n (the left 0x7809,
# the right 0x780A), the window's result when chosen. The box's frame pieces are pictures of
# dialgbox.def.
CHOICE_VTABLE, CHOICE_FIRST, TEXT_VTABLE = 0x63FE1C, 0x7809, 0x642DB0
# Such a frame's picture's type and subtype (choice_frame_popup 0x4F0B20; E24 L3).
CHOICE_KIND, CHOICE_SUBTYPE = 0x38, 0x3C
FRAME_DEFS = ("dialgbox.def",)
# Player: the selected hero (i32 +0x4, -1 none), the hero count (i8 +0x1) and the heroes (i32[8]
# +0x8, the hero list's order), the resources (i32[7] +0x9C).
RESOURCES = ("wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold")
# Adventure manager: the arrows of the selected hero's path (a pointer +0x48 to a u16 per tile,
# level by level: the underground's after the surface's, E17 H2), the view's top-left tile (+0xE4)
# and the tile under the mouse (+0xE8), both packed (unpack; the level in bit 26).
PATH, VIEW, MOUSE_TILE = 0x48, 0xE4, 0xE8
# Adventure manager +0x4C: a path shown (not 0: the view's passes 6 and 8 draw the arrows of +0x48,
# adventure_view_draw 0x40F5F2; E24 M1 T5b2, design §2.10).
PATH_SHOWN = 0x4C
# The adventure screen's panels (E24 M3 T2a; design §4.1 of E24): a player's towns (i8 +0x3E their
# number, i8 +0x3F the selected one, -1 none, i8[] +0x40 their indices in the town list's order); a
# hero asleep (u8 +0x11C); the adventure dialog (the manager's +0x44): the lists' first slots (i32
# +0x64 the heroes', +0x68 the towns'); the seer huts' and quest guards' quests (vectors of 19-byte
# and 5-byte records at game +0x1FBD4 and +0x1FBE4: the quest at +0, the visitors' bits at +4;
# quest_log_state 0x4039B0).
PLAYER_TOWNS, PLAYER_TOWN, PLAYER_TOWN_LIST, HERO_ASLEEP = 0x3E, 0x3F, 0x40, 0x11C
# E09 T34: a town's guild spells (i32[30] +0x44, six a level) and the spells each level shows
# (i8[5] +0xBC; structs.toml "town").
TOWN_GUILD_SPELLS, TOWN_GUILD_COUNTS = 0x44, 0xBC
# E09 T44 (batch TWN-5): the guild level (i8 +0x14, 0 none) and the Mana Vortex's week flag (u8
# +0x33; structs.toml "town": town_setup_spells, town_visit_buildings).
TOWN_GUILD_LEVEL, TOWN_WEEK_FLAG = 0x14, 0x33
# E09 T64 (batch TWN-7; survey E09-hero-buildings.md §2.2, §4.2; structs.toml "hero", "town"): a
# hero's marks of the towns (std::bitset<48> at +0x121: u32 for towns 0 to 31, u32 +0x125 for 32
# to 47; a bit by the town's index, town +0x0), a town's index (i8 +0x0) and its Mystic Pond's
# draw of the week (u8 +0x34 the amount, 0 none; i32 +0x38 the resource, -1 none).
VISITED_TOWNS, TOWN_NUMBER, TOWN_POND_AMOUNT, TOWN_POND_RESOURCE = 0x121, 0x0, 0x34, 0x38
# E09 T64 (batch TWN-7's TWN-7-3, TWN-7-6): the movement table as load_movement_table 0x4D7240
# filled it from MOVEMENT.TXT (map.toml): the land points by the slowest speed 0 to 20 (i32[21]
# 0x698A98), the sea points by Navigation's level (i32[4] 0x698AEC) and the bonuses (i32 each).
MOVEMENT_LAND, MOVEMENT_SEA = 0x698A98, 0x698AEC
MOVEMENT_BONUSES = (("gloves", 0x698AFC), ("boots", 0x698B00), ("necklace", 0x698B04),
                    ("wings", 0x698B08), ("stables", 0x698A94), ("lighthouse", 0x698B0C))
ADVENTURE_DIALOG, HERO_TOP, TOWN_TOP = 0x44, 0x64, 0x68
QUEST_VECTORS = ((0x1FBD4, 19), (0x1FBE4, 5))
# The lists' contents (E24 M3 T4a; design §4.5 of E24): a hero's portrait (u8 +0x34, an index into
# hero_info 0x679DD0); the towns (game +0x21614 their vector's first, 0x168 bytes a town): a town's
# day (u8 +0x2, a building built in it today), faction (i8 +0x4), place (u8 +0x5, +0x6, +0x7: its
# entrance, two columns left of its anchor, and level) and every built building (u64 +0x158; the Fort bit 7 kept by a Citadel and a
# Castle).
HERO_PORTRAIT = 0x34
TOWNS, TOWN_SIZE, TOWN_BUILT_TODAY, TOWN_FACTION, TOWN_PLACE, TOWN_EVERY_BUILT = (
    0x21614, 0x168, 0x2, 0x4, 0x5, 0x158)
FORT_BIT = 1 << 7
# The status window (E24 M3 T5b1; design §4.8 of E24): the kind shown (the manager's +0x394, 3 a
# hero's, 4 a town's; status_window_choose 0x415DE0) and its items, ids from 2000, in the
# adventure dialog's list: a hero's morale and luck (DEF items 2008 and 2009, frame the bonus + 3),
# a town's gold income (text 2006) and its silo's resources (DEF items 2007, a frame each). A
# town's garrison hero (i32 +0xC, -1 none), its own army (seven types i32 +0xE0, seven counts),
# its name (char* +0xC8) and its buildings standing (u64 +0x150: an upgrade clears what it
# replaces, unlike the every-built set +0x158).
STATUS_SHOWN, STATUS_ITEMS = 0x394, range(2000, 2100)
STATUS_MORALE, STATUS_LUCK, STATUS_SILO, STATUS_INCOME = 2008, 2009, 2007, 2006
# The status window's name item (a hero's or a town's window; E24 M3 T7b2, F5-4).
STATUS_NAME = 2002
TOWN_GARRISON_HERO, TOWN_ARMY, TOWN_NAME, TOWN_STANDING = 0xC, 0xE0, 0xC8, 0x150
# The hero visiting a town (town_defended 0x5BDFE0's +0x10; E24 M3 T7b2, F5-8).
TOWN_VISITING_HERO = 0x10
# E09 T3b (batch TWN-1): a town's owner (i8 +0x1, -1 neutral; town_change_owner 0x4C63DF, survey
# E09-towns §8.3) and the towns' vector's end (game +0x21618, after its begin +0x21614: the
# game's own loops over its towns run from one to the other, cover_of_darkness_hide 0x4C7BA0).
TOWN_OWNER, TOWNS_END = 0x1, 0x21618
TOWN_SPOT = 0x8  # E09 T54: the boat spot's column and row
# E09 T23 (batch TWN-3; survey E09-growth.md §1, §5): a town's available creatures (i16[14] +0x16
# by the faction's creature index, 0-6 base, 7-13 upgraded), its Portal of Summoning's creature
# (i32 +0x3C, -1 none) and count (i16 +0x40), and its external dwellings' counts (i32[14] +0x118,
# town_dwelling_count_add 0x5BFE50: a flagged dwelling's creature at its index, a base one at the
# upgrade's too).
TOWN_RECRUITS, TOWN_PORTAL_CREATURE, TOWN_PORTAL_COUNT, TOWN_DWELLINGS = 0x16, 0x3C, 0x40, 0x118
# E24 M3 T5b2 (design §4.9): the kind asked (the manager's +0x398) and a timed kind's end (+0x39C,
# a clock time; status_window_set_kind 0x415D60), the kind none (8); the date's window's picture
# (DEF item 2001, its frame the window's step); the kingdom's: the viewer's towns by their halls
# (their every-built sets +0x158: the Capitol 13, the City Hall 12, the Town Hall 11, tested in
# that order, else a village), the players alive (game +0x1F636, a byte each: out of the game)
# by their teams (+0x1F879) against the shown player's (0x69778C).
STATUS_ASKED, STATUS_END, STATUS_NONE, STATUS_DATE_DEF = 0x398, 0x39C, 8, 2001
OUT_OF_GAME, TEAMS, SHOWN_PLAYER, HALL_BITS = 0x1F636, 0x1F879, 0x69778C, (13, 12, 11)
# E10 T5a (batch GAM-1; E27 design §5, docs/exe/map.toml 0x4EF840): the scenario's end flag and
# its result (0 lost, 1 won), each read as a byte.
SCENARIO_ENDED, SCENARIO_RESULT = 0x6972B8, 0x699510
# E10 T11 (batch GAM-2f to -2k; docs/exe/structs.toml, map.toml): the scenario's conditions as the
# game holds them (game +0x1F89C to +0x1F90C: the victory's code, its standard and computers
# flags, the hero's type +0x34 (code 5), met +0x48 and by +0x49; the loss's code +0x4C, its hero's
# type +0x68, met +0x6E and by +0x6F), the Grail's place (+0x1F690 column, +0x1F692 row, i16;
# +0x1F694 level, +0x1F696 the map has one, u8), grail_finder 0x69950C (-1 none),
# victory_by_conquest 0x69951C, the high scores' manager (0x6993CC: the scenarios' table +0x484,
# 11 records of 100 bytes: the player +0, the land +0x29, the score +0x54, the days +0x58) and
# high_score_newest 0x67F1F4 (an i32 per tab: 0 the campaigns, 1 the scenarios).
CONDITIONS, CONDITIONS_SIZE, GRAIL_PLACE = 0x1F89C, 0x70, 0x1F690
GRAIL_FINDER, BY_CONQUEST = 0x69950C, 0x69951C
HIGH_SCORES_POINTER, HIGH_SCORE_NEWEST, SCENARIO_SCORES, SCORE_SIZE = 0x6993CC, 0x67F1F4, 0x484, 100
# E09 T75 (batch TWN-8b; survey E09-travel-grail.md §4, §5; read in the code): the Obelisks and
# the puzzle map. The map's obelisks (game +0x4E3E8, i8, at most 48; setup_obelisk_index 0x4C19A7
# numbers them by entrance, level, row, column, writing the index as the entrance tile's whole
# word) and their marks (OBELISKS_VISITED + index, a u8 each, bit c the colour c; a first visit
# or-s in the visitor's team, visit_obelisk_case 0x4A9872). The puzzle's uncovered ranks
# (puzzle_shown_mask 0x6976E8: std::bitset<48>, two u32, rank r the bit r & 31 of the u32 r >> 5,
# set = uncovered; puzzle_pieces_revealed 0x4BAF00 fills it at each view, puzzle_pieces_draw
# 0x52C6C0 draws a covering piece for each clear rank); a rank's piece (puzzle_piece_order
# 0x681F64: 9 factions x 48 i16, the piece at faction x 48 + rank; puzzle_pieces_draw); the puzzle
# dialog (puzzle_dialog_construct 0x52C1E0: vtable 0x640600, its faction i32 +0x128, from the
# viewing player's chosen faction game +0x1F6B0; its OK 30722, Enter); the player record's bonus
# pieces (i8 +0x38, game +0x20B08 + 0x168 x colour in puzzle_pieces_revealed).
OBELISK_COUNT, OBELISK_CLASS, OBELISK_LIMIT = 0x4E3E8, 57, 48
PUZZLE_SHOWN_MASK, PUZZLE_PIECE_ORDER, PUZZLE_PIECES, PUZZLE_FACTIONS = 0x6976E8, 0x681F64, 48, 9
PUZZLE_DIALOG, PUZZLE_FACTION, PUZZLE_BONUS = 0x640600, 0x128, 0x38
# E09 T75 (batch TWN-8c; survey E09-travel-grail.md §6, §7): a tile's draw list (map_item +0xE,
# structs.toml: its begin +0x12 and end +0x16, as remove_map_object 0x4AABB0 walks them; 4-byte
# entries: the object's index u16, its cell dy x 16 + dx from the object's anchor, the cell's
# layer 0-6) and the Hole's class (124: hero_dig 0x40EC90 places one with each dig that passes,
# tile_diggable 0x4FCCF0 refuses a tile whose list holds one); the Grail object's class 36.
TILE_DRAW_LIST, DRAW_ENTRY, DRAW_LIMIT, HOLE_CLASS, GRAIL_CLASS = 0x12, 4, 64, 124, 36


def decode_conditions(raw):
    """The conditions' record (`CONDITIONS_SIZE` bytes from game +0x1F89C) as a dict: `victory`
    (the code, 255 the standard alone), `standard`, `computers`, `hero` (code 5's type), `met`,
    `met_by`; `loss` (255 none), `loss_hero` (kind 1's type), `loss_met`, `loss_met_by`."""
    return {"victory": raw[0], "standard": raw[1], "computers": raw[2],
            "hero": struct.unpack_from("<i", raw, 0x34)[0], "met": raw[0x48],
            "met_by": struct.unpack_from("<b", raw, 0x49)[0], "loss": raw[0x4C],
            "loss_hero": struct.unpack_from("<i", raw, 0x68)[0], "loss_met": raw[0x6E],
            "loss_met_by": struct.unpack_from("<b", raw, 0x6F)[0]}


def decode_score_row(raw):
    """A high score record (`SCORE_SIZE` bytes): the player, the land, the score and the days."""
    def text(at):
        return raw[at:at + 41].split(b"\0")[0].decode("cp1252")
    score, days = struct.unpack_from("<2i", raw, 0x54)
    return {"player": text(0), "land": text(0x29), "score": score, "days": days}
# The status window of a resource found (kind 6; E24 M4 T2a1, design §5.3): the manager's +0x3A0
# the resource, +0x3A4 the amount, +0x3A8 the text (the game's string: its characters' pointer
# at +0x4, its length at +0x8), as status_resource_set 0x416060 writes them for a pile's visit.
FOUND_RESOURCE, FOUND_TEXT = 0x3A0, 0x3A8
# The hot seat's hand-over (E24 M5 T5, design §5.31): `covered_view` (set only around a covered
# draw, cleared before the cover's box), `begin_humans` (the humans the game was begun or loaded
# with), the game's turn duration (game +0x1F843, 0 to 10: turndur.txt's record, 10 unlimited) and
# the turn timer's record (E16 timer survey §1: the last warning, the turn's start, the limit, the
# time to the next warning, the pause's start; clock times, 0 none).
COVERED_VIEW, BEGIN_HUMANS, TURN_DURATION, TURN_TIMER = 0x699538, 0x699274, 0x1F843, 0x69D630
TURN_TIMER_FIELDS = ("last", "start", "limit", "next", "paused")
# The screen chat (E24 M5 T5 part four, design §5.32; structs.toml screen_chat, chat_entry): its
# capacity's offset (+0x1C, 20) and an entry's size.
SCREEN_CHAT, CHAT_CAPACITY, CHAT_ENTRY_SIZE = 0x69D7B0, 0x1C, 0x88
# The message box's buttons (message_box_build 0x4F6990; E17 design §7.19): 0x7801 to 0x780A.
BOX_BUTTONS = range(0x7801, 0x780B)
# The box's style (message_box_style 0x699520) and, in styles 7 and 10, the picture chosen
# (message_box_chosen 0x6993D4: 0x7809 or 0x780A, -1 none; E24 M4 T2b1, design §5.4).
MESSAGE_BOX_STYLE, MESSAGE_BOX_CHOSEN = 0x699520, 0x6993D4
# The words the map's load draws that a situation's visit may write (E24 M4 T2b1, design §5.4):
# a monster's aggression (class 54, bits 12-16 signed), a chest's gold in 500s (class 101, bits
# 11-14; bit 10 its artifact's flag), a Tree of Knowledge's price (class 102, bits 13-15); since
# E24 M5 T9c2 a Fountain of Fortune's luck (class 30, bits 13-16 signed: E24 design §5.44); since
# E24 L1 the whole `word` of any object's entrance (None: every class; E24-design-last.md §9.13).
WORD_FIELDS = {"aggression": (54, 12, 5), "gold": (101, 11, 4), "price": (102, 13, 3),
               "fortune": (30, 13, 4), "word": (None, 0, 32)}
# What a Shrine and a Witch Hut refuse the selected hero for (E24 L1; `[hover]`'s `refused`): no Spell
# Book worn, a spell above its Wisdom + 2 (`visit_shrine` 0x4A5610), eight secondary skills
# (`visit_witch_hut` 0x4A8080). The spells' records: 0x88 bytes each, the level i32 +0x18; a hero's
# Wisdom the eighth of its secondary skills' levels.
# Since E24 L5b a Cartographer (class 13) whose kind (the template's subclass) the current player
# bought (`visit_object`'s case 13 at 0x4A8A2F: u8[3] game +0x4E372, a bit per player): no hint of the
# map tells it.
REFUSED_BOOK, REFUSED_WISDOM, REFUSED_SKILLS, REFUSED_BOUGHT = 1, 2, 3, 4
CARTOGRAPHER, MAPS_BOUGHT, MAPS_KINDS = 13, 0x4E372, 3
SPELL_TABLE, SPELL_RECORD, SPELL_LEVEL, WISDOM, SKILLS_MOST = 0x687F58, 0x88, 0x18, 7, 8
CHEST_ARTIFACT_BIT = 10
# A hero's Diplomacy level (the secondary skills' levels +0xC9, Diplomacy the fifth).
DIPLOMACY = SECONDARY + 4
# A hero's secondary skills known (E24 M4 T2c, design §5.5; structs.toml `hero`): their count
# (i32 +0x101) beside the levels (SECONDARY) and the slots (SLOTS), a byte for each of 28 skills.
SKILL_COUNT, SKILLS_KNOWN = 28, 0x101
# The level-up dialog (level_up_dialog 0x4F8880; E24 M4 T2c, design §5.5): its vtable, its
# picture items (the background and the portrait: dialog_picture_create's vtable 0x63BA94, the
# PCX at +0x30), the picture arguments it keeps (+0x60 the left, +0x64 the right, -1 none) and
# the offer chosen (+0x68: 0x7DA the left, 0x7DB the right, 0 none), its marks (the frames 0x7DC
# and 0x7DD, the OK 0x7802).
LEVEL_UP_VTABLE, PCX_VTABLE, LEVEL_UP_OFFERS, LEVEL_UP_CHOSEN = 0x63FE60, 0x63BA94, 0x60, 0x68
LEVEL_UP_MARKS = (0x7DC, 0x7DD, 0x7802)
# The spell book's dialog (spell_book_dialog 0x59BDF0, its vtable 0x641DCC; E24 M4 T2d3, design
# §5.8): on the map the cast's opening (adventure_cast_open 0x41C2F0) runs it modal, and its
# answer stays in the window manager's +0x38 (the spell, 0x7801 for none) until the next modal.
SPELL_BOOK_VTABLE, MODAL_ANSWER = 0x641DCC, 0x38
# E24 M6 T9 (design-m6 §6.58): the option Animate SpellBook, which setup.sh's registry has 0.
ANIMATE_SPELLBOOK = 0x698788
# E08 T139a (batch E15; docs/rules/surveys/E08-spells.md §8.2): the places' spells of the book's page
# (spell_book_proc 0x59D040: place k's spell at the dialog's +0x7C + 4k, -1 an empty place;
# observed under Wine). The target dialogs of Dimension Door (door_target_create 0x4916F0, its
# vtable 0x63DB9C) and Scuttle Boat (scuttle_target_create 0x491AF0, 0x63DBD8): a mouse move to
# a new cell of the view writes the cell (the screen point / 32) into the adventure manager's
# +0xEC and +0xF0 (i32 each; view_cell_tile 0x407B10 adds the view's corner) and the accept flag
# into the window manager's +0x38 (MODAL_ANSWER: 1 a target, 0 not). The cast button is the
# adventure dialog's item 8 (cast_button_state 0x403BF0). A hero's day marks of the adventure
# spells (adventure_spell 0x41C490, adventure_spell_cast 0x41D090; structs.toml "hero"): the
# day's Dimension Doors (i8 +0x10D), Fly's level (i32 +0x112, -1 not cast today), Water Walk's
# (i32 +0x116).
BOOK_PLACE_SPELLS, BOOK_PLACES = 0x7C, 12
# E09 T75 (batch TWN-8a; survey docs/rules/surveys/E09-travel-grail.md §2, §3): the town list
# dialog of Town Portal and the Castle Gate (town_gate_dialog_create 0x5C1AB0, its vtable
# 0x642E30, the open one at 0x6AA608): the game towns' indices listed, an i32 vector from +0x64
# to its end +0x68 (town_gate_dialog_add 0x5C2400, in the caller's order), the scroll (i32
# +0x70, 0 at the start) and the selected entry (i32 +0x74, -1 at the start; a row's click sets
# it to the scroll + the row, town_gate_dialog_proc 0x5C2840). Its rows are the items 4 to 12,
# OK 0x7802 (disabled until a row is selected), cancel 0x7801; the choice (the town's index, -1
# cancelled) goes into the window manager's +0x38 (MODAL_ANSWER).
TOWN_GATE_VTABLE, TOWN_GATE_TOWNS, TOWN_GATE_SCROLL, TOWN_GATE_SELECTED = (
    0x642E30, 0x64, 0x70, 0x74)
TOWN_GATE_ROWS, TOWN_GATE_FIRST_ROW, TOWN_GATE_MAX = 9, 4, 256
DOOR_TARGET_VTABLE, SCUTTLE_TARGET_VTABLE, VIEW_CELL, CAST_BUTTON = 0x63DB9C, 0x63DBD8, 0xEC, 8
TARGET_VTABLES = {DOOR_TARGET_VTABLE: "door", SCUTTLE_TARGET_VTABLE: "scuttle"}
# E24 M6 T6a (design-m6 §6.31): a Shipyard's boat dialog (shipyard_dialog_create 0x5D1EF0, its
# vtable 0x643908, the open one at shipyard_dialog_pointer 0x6AA9B0): its boat's frame the DEF
# item's +0x34 (item 6, stepped by its procedure at the frame deadline, dialog_def_set_frame).
SHIPYARD_VTABLE, SHIPYARD_DIALOG, SHIPYARD_BOAT, DEF_FRAME = 0x643908, 0x6AA9B0, 6, 0x34
# E24 M6 T6b (design-m6 §6.32): the University's dialog (university_dialog 0x5EF500, its vtable
# 0x643BD8) and the game's universities' four skills each (university_skills 0x405E10: the array
# at game +0x4E3CC's pointer, 16 bytes a University, its index the entrance tile word's bits 13
# to 24).
UNIVERSITY_DIALOG, UNIVERSITIES, UNIVERSITY_SIZE = 0x643BD8, 0x4E3CC, 16
DOORS_CAST, FLY_LEVEL, WATER_WALK_LEVEL = 0x10D, 0x112, 0x116
# E24 M6 T9 (design-m6 §6.58): the day's Disguise's and Visions' levels (i32 +0x10E, +0x129: -1 not
# cast; hero_visions_level 0x4E5DE0), and the popups a right press on the map holds: a wandering
# monster's (monster_quick_view_create 0x52F8C0, its vtable 0x6406CC: a portrait, a line and under
# Visions its answer's) and a hero's (hero_displayed_army 0x52EAD0, 0x6406A8: at level 2 the attack's
# item 2003, its stacks' pictures cprsmall.def at the creature + 2).
DISGUISE_LEVEL, VISIONS_LEVEL = 0x10E, 0x129
MONSTER_POPUP_VTABLE, HERO_POPUP_VTABLE = 0x6406CC, 0x6406A8
# E24 L3 (design-last §9.31): a town's and a map garrison's (town_quick_view_create 0x530120,
# garrison_quick_view_create 0x5307D0: one vtable, the town's picture the item 2001, its hall the
# item 2003 at the level 3 alone).
QUICK_VIEW_VTABLE, QUICK_PICTURE, QUICK_HALL = 0x6406F4, 2001, 2003
POPUP_VTABLES = {MONSTER_POPUP_VTABLE: "monster", HERO_POPUP_VTABLE: "hero",
                 QUICK_VIEW_VTABLE: "quick"}
# The style of a right press's text (message_box 0x4F6570).
POPUP_STYLE = 4
POPUP_SKILL, POPUP_STACK, POPUP_FIRST_FRAME = 2003, "cprsmall.def", 2
MOVE_HERO, NEXT_HERO, QUEST_LOG = 7, 11, 5
# A path arrow's frame: 0 none, 1 to 25 a move today (green), 26 to 50 a later one (red).
GREEN_FRAMES = range(1, 26)
# The battle animations' next frame time (0x4F82F0 waits for it); on the adventure map the
# view's redraw deadline (adventure_manager_procedure 0x4087B0; `map_due`, E24 M1 T3b2).
FRAME_DEADLINE = 0x698998
IDLE_STEP_TIME = 0x6989B8  # the idle step's next time (0x4960D0)
COMBAT_SPEED = 0x6987EC  # the setting, 0 to 2 (factors 0x63CF7C)
# The adventure map's speeds (E24 M2 T1a2, design §3.4; the registry's "Window Scroll Speed" and
# "Walk Speed", settings_read 0x50B7B0): the scroll's, 0 to 2 (the tiles a step: 1, 2, 3 by
# 0x63A66C), read at each scroll (view_scroll 0x4195C0); the hero's walk, 1 to 4 (M2 T1b). And
# the scroll's last time (0x691674: the edge scroll waits 70 ms from it, 0x419820).
SCROLL_SPEED, WALK_SPEED, SCROLL_TIME = 0x69878C, 0x69875C, 0x691674
# The turn's change (E24 M4 T1a, design §5): Move Reminder's setting (End Turn's question,
# `adventure_command` 0x409D31), the week's and the month's kinds and their names or creatures as
# the new day drew them (`player_turn_start`'s message, 0x4CCB08).
MOVE_REMINDER = 0x698778
# Quick Combat (E24 M8 T6c, design-m8 §8.39: `battle_is_hidden`'s setting, settings_names
# 0x63FF74's, 0 or 1 as the registry holds it): a battle of the human's not shown.
QUICK_COMBAT = 0x69877C
# A computer player's turn (E24 M4 T1b1, design §5.2): Computer Walk Speed (2 to 5, the walk's
# speed for a player not human: hero_walk_animation 0x480421) and Blackout Computer (1: the
# enemy's moves not shown; settings_names 0x63FF7C, 0x63FFA8), each as the registry holds it.
# Kind 5, another player's turn (status_other_turn_create 0x453250; ids from 2190, unlike the
# other kinds' from 2000): its back (2190), its crest (DEF item 2191, its frame the current
# player), its sand (2192) and its glass (2193), their frames its steps.
COMPUTER_WALK_SPEED, BLACKOUT_COMPUTER = 0x698758, 0x698790
# The setting Town Outlines (E24 M7 T1b2a; `option_town_outlines`, 0 or 1 as the registry holds
# it): the town screen draws the hovered building's outline only while it is set (design §7.2).
TOWN_OUTLINES = 0x698784
STATUS_OTHER, STATUS_CREST, STATUS_SAND, STATUS_GLASS = 5, 2191, 2192, 2193
STATUS_OTHER_ITEMS = range(2190, 2194)
# E24 M4 T1b2: the adventure dialog's status panel (+0x98, status_panel_set 0x402C10) and kind 5's
# per-colour values in it (+0x44, i32 each; status_other_turn_create 0x453250).
STATUS_PANEL, OTHER_VALUES = 0x98, 0x44
WEEK_KIND, WEEK_CREATURE, MONTH_KIND, MONTH_CREATURE = 0x697750, 0x6983FC, 0x698834, 0x697748
# The walk (E24 M2 T1b, design §3.5): the manager's view offset (i32 +0xF4, +0xF8: added to every
# tile's place, written by the walk's animation 0x480380 only), the moving hero's group (i32
# +0x1FC: 0 to 4 standing, 5 to 9 walking) and frame (i32 +0x200: stepped by pass 9 after it drew
# it); a hero's movement points (i32 +0x4D of its record) and facing (u8 +0x47, HERO_FACING).
VIEW_OFFSET, WALK_GROUP, WALK_FRAME, HERO_POINTS = 0xF4, 0x1FC, 0x200, 0x4D
# E31 T5h: a hero's day's maximum (i32 +0x49, the points a new day gives) and a player's kind
# (i32 +0x34, `ai_type`: new_game_heroes 0x4C0214 draws a computer's 0 to 2, a human's 3).
HERO_DAY_POINTS, PLAYER_KIND = 0x49, 0x34
# Battle manager: records per side +0x54BC, the stacks from +0x54CC (21 per side, 0x6EE8 apart,
# 0x548 each), the idle step's counter +0x13FFC.
SIDE_COUNTS, STACKS, SIDE_STRIDE, STACK_SIZE, STEP_COUNTER = 0x54BC, 0x54CC, 0x6EE8, 0x548, 0x13FFC
# The battlefield (E08 T32b1; structs.toml, battle_manager): the terrain (i32 +0x5394, set by
# 0x4643B0) and the special field (i32 +0x53C0, -1 none); since E08 T68a the ship flag (u8
# +0x53C6: a hero in a boat, a Shipwreck or a Derelict Ship; the deck picture).
BATTLE_TERRAIN, SPECIAL_FIELD, ON_SHIP = 0x5394, 0x53C0, 0x53C6
# Since E08 T110 (batch E12a's E12-4) the anti-magic garrison's flag (u8 +0x53C4: set by
# battle_setup_battlefield 0x4643B0 for a battle on an anti-magic garrison's entrance; every cast
# of either side refused, side_may_use_magic 0x41F890, hero_book_button 0x59E900).
ANTI_MAGIC = 0x53C4
# A stack's spells (structs.toml battle_stack, `read`): the rounds left per spell id (i32[81]
# +0x198, active while above 0; E08 T110: Bless, 41).
SPELL_DURATIONS, SPELL_IDS = 0x198, 81
# The hex records (structs.toml, hex_record; H3API's H3CombatSquare): 187 from +0x1C4, 0x70 bytes
# each: the flags (u8 +0x10, 0x2 blocked), the stack on it (+0x18: side, record; -1 none), the
# pathfinder's attack mark for the active stack (u8 +0x4A).
HEXES, HEX_COUNT, HEX_SIZE, HEX_FLAGS, HEX_STACK, HEX_ATTACKABLE = (
    0x1C4, 187, 0x70, 0x10, 0x18, 0x4A)
TERRAINS = ("dirt", "sand", "grass", "snow", "swamp", "rough", "subterranean", "lava", "water",
            "rock")
SPECIAL_FIELDS = ("shore", "Magic Plains", "Cursed Ground", "Holy Ground", "Evil Fog",
                  "Clover Field", "Lucid Pools", "Fiery Fields", "Rocklands", "Magic Clouds")
# The heroes (E17 M3 T3a, design §4.5, §7.14): each side's hero (a pointer, 0: none) +0x53CC, its
# DEF group +0x53E4 and frame +0x53EC, its flag's frame +0x5414 (i32 per side).
HERO_POINTERS, HERO_GROUPS, HERO_FRAMES, FLAG_FRAMES = 0x53CC, 0x53E4, 0x53EC, 0x5414
# The active stack (a pointer: outline 0x60) and the mouse's highlight (+0x132CC set: the stack on
# the hex +0x132D0 gets outline 0x70) (M2 T4b-1; structs.toml, design §4.2).
ACTIVE_STACK, MOUSE_HIGHLIGHT, MOUSE_HEX = 0x132C8, 0x132CC, 0x132D0
# The mouse over the battle (E17 M3 T6c-2, design §9.9, §9.10): the hex under it (i32 +0x132D4,
# -1 none) and the cursor's kind there (i32 +0x132E0, `battle_cursor`); the mouse manager (a
# pointer at 0x699260) holds the cursor's type (i32 +0x4C: 2 the combat cursor) and frame (+0x50)
# and the point it is drawn at (i32 +0x6C, +0x70: the mouse's, its x even, read on a 33 ms grid of
# the game's clock, `mouse_poll` 0x50D680; design §9.10).
MOUSE_AT, CURSOR_KIND, MOUSE_MANAGER, CURSOR_TYPE, CURSOR_FRAME, CURSOR_X, CURSOR_Y = (
    0x132D4, 0x132E0, 0x699260, 0x4C, 0x50, 0x6C, 0x70)
MOUSE_POLL_NEXT = 0x69CA18  # the mouse poll's next time (0x50D680, a 33 ms grid)
SPELL_CURSOR_NEXT = 0x69CA1C  # its spell cursor's next frame (0x50D804, a 100 ms grid; E17 M5 T3b)
# The magic animation (E17 M3 T3b, design §7.15): its number in the table 0x641E08 (+0x132EC,
# the last loaded) and the frame drawn (+0x132F0); a stack shows it while its byte +0x20 is set
# (`PlayMagicAnimation` 0x496840, `draw_battle_stack`'s tail 0x43E795).
MAGIC_ANIMATION, MAGIC_FRAME, MAGIC_SHOWN = 0x132EC, 0x132F0, 0x20
# The battle decided (E17 M3 T8, design §8.2: i32 +0x132F8, 0 from the battle's start, 1 once
# `battle_winner` 0x4762F0 finds it over, right before `battle_end` 0x477470 plays the result's
# tune; no clock step between).
DECIDED = 0x132F8
# The battle's outcome (E17 H1; structs.toml, battle_manager): each side retreated (u8 +0x132B0)
# or surrendered (u8 +0x132B2), the winner (i32 +0x13D48: 0 the attacker, 1 the defender).
RETREATED, SURRENDERED, WINNER = 0x132B0, 0x132B2, 0x13D48
# Each side's owner and controller (E08 T79a, batch E9a's E9-2; battle_side_setup 0x4639F0,
# structs.toml): the owner (i32 +0x54A8: the attacking hero's +0x22, the defender's the setup's
# argument, -1 none), whether that player is human (u8 +0x54A4, player_id_is_human 0x4CE940) and
# human on this machine (u8 +0x54A6, player_id_is_human_here 0x4CE970), 0 for a side without one.
SIDE_OWNERS, SIDE_HUMAN, SIDE_HUMAN_HERE = 0x54A8, 0x54A4, 0x54A6
# Auto combat on (i32 +0x132C4; the button, control 2004, toggles it: structs.toml).
AUTO_COMBAT = 0x132C4
# The scenario list's dialog while it is open (E17 M5 T8b2, R7-8; `select_scenario_dialog_pointer`
# 0x69FBE8, map.toml, H3API's H3SelectScenarioDialog): two arrays of eight scenario player rows
# (+0x1064, +0x1444; 0x7C bytes each), each row's starting bonus an i32 at +0x6C, stepped by the
# advanced options' right arrow 3 (Random), 0 (Artifact), 1 (Gold); 2 (Resource) by H3API, not
# seen. Observed in the running game: on a two-player map the human's row 0 is the first array's
# entry 0, the computer's row 1 the second's entry 1; every other entry stays 3.
SCENARIO_DIALOG_POINTER, SCENARIO_ROWS, SCENARIO_ROW_SIZE, SCENARIO_BONUS = (
    0x69FBE8, (0x1064, 0x1444), 0x7C, 0x6C)
BONUS_RANDOM, BONUS_ARTIFACT, BONUS_GOLD, BONUS_RESOURCE = 3, 0, 1, 2
# The battle's log (E17 M3 T6b, design §9.8): the combat dialog (a pointer at the manager's
# +0x132FC) holds the entries (a vector of string pointers: begin +0x58, end +0x5C), the new
# entries' count +0x64, the first shown +0x68 and the time it last showed them +0x6C (the
# game's clock); its panel (+0x70) the log's text item (+0x34), whose string record at +0x30 is
# what the item shows, the status line's text included.
COMBAT_DIALOG, LOG_ENTRIES, LOG_FRESH, LOG_FIRST, LOG_TIME, LOG_PANEL, PANEL_LOG_ITEM = (
    0x132FC, 0x58, 0x64, 0x68, 0x6C, 0x70, 0x34)
# The dialog item the mouse last entered (`hovered_item` 0x6AAC68, map.toml; E17 M4 T2c-2: an
# item writes its hint only on entering, 0x5FE747; forgotten when it is destroyed): read per
# step since M4 T3b, read-only. Its dialog (+0x4) and hint (char* +0x20) by H3API's H3DlgItem
# (`parent`, `hint`), observed in the running game (the item's dialog lists it).
HOVERED_ITEM, ITEM_DIALOG, ITEM_HINT = 0x6AAC68, 0x4, 0x20
# Stack fields (structs.toml, battle_stack): name -> offset (all i32).
# E31 T2k (the computer's trace): the hero's destination (i32 +0x35, +0x39, the level a word at
# +0x3D), the points beyond it (u16 +0x41), the must-go (u8 +0x43), the patrol (+0x44 to +0x46),
# the threat (u8 +0x11D) and the experience weight (f32 +0x109); the computer's records
# (ai_player_records 0x692950, 0x98 bytes a colour; structs.toml "ai_player_record").
AI_DESTINATION, AI_BEYOND, AI_MUST_GO, AI_PATROL, AI_THREAT, AI_EXPERIENCE = (
    0x35, 0x41, 0x43, 0x44, 0x11D, 0x109)
AI_RECORDS, AI_RECORD_SIZE = 0x692950, 0x98
FIELDS = {
    "draw_layer": 0x8,
    "creature": 0x34,
    "hex": 0x38,
    "group": 0x3C,
    "frame": 0x40,
    "facing": 0x44,
    "count": 0x4C,
    "army_slot": 0x5C,  # E08 T57 (batch E7's openings): the army slot the stack came from
    "speed": 0xC4,  # E08 T32b1: a plan's move in reach
    # E08 T120 (batch E13's E13-3, E13-9): the shots left (the creature record's copy +0x74,
    # its shots +0x64; H3API's H3CreatureInformation numberShots), lowered by each shot unless
    # the side's Ammo Cart supplies it.
    "shots": 0xD8,
    # The count the box shows while it is not -1 (E17 M3 T5b, design §4.3): the count before a
    # strike's kills, set by `stack_take_damage` (0x4440DB), -1 again at the end of
    # `strike_animation` (0x46935A).
    "shown": 0x50,
    "y_offset": 0x100,
    "x_offset": 0x104,
    "fidget_clock": 0xFC,
    "fidget_interval": 0x154,
    "walk_time": 0x158,
    "attack_time": 0x15C,
    # The stack's morale and luck (structs.toml; E17 M3 T7b-2b-2a: a scenario's hero effects
    # given by its skills, checked), set at the battle's start and after every action.
    "morale": 0x4E8,
    "luck": 0x4EC,
}


def game_pid():
    """The Wine process that maps Heroes3.exe at its image base, 0x400000, in this instance's
    prefix (E17 M5 T8a: with two instances side by side the first game found was the other's,
    read and written; the runbook's "Two instances")."""
    prefix = os.environ.get("WINEPREFIX", str(Path.home() / ".wine-h3"))
    found = subprocess.run(["pgrep", "-f", "Heroes3.exe"], capture_output=True, text=True)
    for pid in found.stdout.split():
        try:
            with open(f"/proc/{pid}/environ", "rb") as environ:
                if f"WINEPREFIX={prefix}".encode() not in environ.read().split(b"\0"):
                    continue
            with open(f"/proc/{pid}/maps") as maps:
                if any(line.startswith("00400000-") for line in maps):
                    return int(pid)
        except OSError:
            continue
    raise RuntimeError(f"no running Heroes3.exe in the prefix {prefix}")


def starting_bonuses(mem):
    """The starting bonus of every scenario player row of the scenario list's dialog, both arrays
    (16 values; E17 M5 T8b2, R7-8); an error when the dialog is not open."""
    dialog = mem.u32(SCENARIO_DIALOG_POINTER)
    if not dialog:
        raise RuntimeError("the scenario list's dialog is not open: no starting bonus to read")
    return [mem.i32(dialog + rows + i * SCENARIO_ROW_SIZE + SCENARIO_BONUS)
            for rows in SCENARIO_ROWS for i in range(8)]


# E10 T16 (batch GAM-3; docs/exe/structs.toml `select_scenario_dialog`, `scenario_player`,
# `scenario_info`, `game`): a scenario player record's colour (i32 +0x70, -1 none) and handicap
# (i8 +0x78: 0 none, 1 mild, 2 severe); the dialog's selected record (+0x1060), its shown name
# (char[61] +0x58C), its file's name (+0x33D, the block's +0x39) and its players block (+0x304,
# the game's +0x1F6A0 block as read: +0x8 the handicaps, 0 for a colour that plays and -1 for
# another). The game's per-colour starting
# records once begun: the handicaps (i8 +0x1F6A8), the chosen factions (i32 +0x1F6B0), the first
# heroes (i32 +0x1F844, -1 none) and the bonuses (i8 +0x1F864: the drawn one at a new game).
SCENARIO_COLOUR, SCENARIO_HANDICAP, SCENARIO_SELECTED = 0x70, 0x78, 0x1060
INFO_NAME, INFO_FILE, INFO_HANDICAPS = 0x58C, 0x33D, 0x304 + 0x8
GAME_HANDICAPS, GAME_FACTIONS, FIRST_HEROES, GAME_BONUSES = 0x1F6A8, 0x1F6B0, 0x1F844, 0x1F864
BONUS_NAMES = ("artifact", "gold", "resource", "random")  # by code (BONUS_ARTIFACT ...)
HANDICAP_NAMES = ("none", "mild", "severe")


def scenario_records(mem):
    """E10 T16: each colour's starting choices in the scenario list's dialog, {colour: (bonus,
    handicap)} for the eight colours: the human record that plays the colour (+0x70), else the
    colour's computer record (structs.toml: "a colour's record is the one holding it, else its
    computer record"); an error when the dialog is not open."""
    dialog = mem.u32(SCENARIO_DIALOG_POINTER)
    if not dialog:
        raise RuntimeError("the scenario list's dialog is not open: no choice to read")
    human, computer = (dialog + rows for rows in SCENARIO_ROWS)
    held = {}
    for i in range(8):
        colour = mem.i32(human + i * SCENARIO_ROW_SIZE + SCENARIO_COLOUR)
        if 0 <= colour < 8 and colour not in held:
            held[colour] = human + i * SCENARIO_ROW_SIZE
    found = {}
    for colour in range(8):
        record = held.get(colour, computer + colour * SCENARIO_ROW_SIZE)
        found[colour] = (mem.i32(record + SCENARIO_BONUS),
                         struct.unpack("<b", mem.read(record + SCENARIO_HANDICAP, 1))[0])
    return found


def scenario_selected(mem):
    """E10 T16: the scenario list's selected map: its shown name, its file's name and the colours
    that play in it (the players block's handicap 0, in colour order: the advanced options'
    rows); with no selection no names and all eight colours."""
    dialog = mem.u32(SCENARIO_DIALOG_POINTER)
    if not dialog:
        raise RuntimeError("the scenario list's dialog is not open: no selection to read")
    info = mem.u32(dialog + SCENARIO_SELECTED)
    if not info:
        return {"name": None, "file": None, "colours": list(range(8))}

    def text(at, size):
        return mem.read(info + at, size).split(b"\0")[0].decode("latin-1")

    marks = struct.unpack("<8b", mem.read(info + INFO_HANDICAPS, 8))
    return {"name": text(INFO_NAME, 61), "file": text(INFO_FILE, 64),
            "colours": [c for c in range(8) if marks[c] != -1]}


class Mem:
    def __init__(self, pid=None):
        self.pid = pid or game_pid()
        self.file = open(f"/proc/{self.pid}/mem", "rb", buffering=0)

    def read(self, address, size):
        self.file.seek(address)
        return self.file.read(size)

    def write_u32(self, address, value):
        """Writes a u32 into the game's memory: the harness's own timers (M3 T6c-2,
        `align_mouse_poll`; E24 M2 T1a1: the palette tick's and the redraw's next times), the
        game's settings (E24 M2 T1a2: a sequence's speeds) and, through `write_points` and
        `write_frame_steps`, a sequence's set-up at its 0 (E24 M2 T1b; M2 T6a, the reviewer's
        R3-8: game state, before the sequence's 0 only)."""
        with open(f"/proc/{self.pid}/mem", "r+b", buffering=0) as f:
            f.seek(address)
            f.write(struct.pack("<I", value))

    def align_mouse_poll(self, now):
        """The mouse manager reads the mouse on a 33 ms grid of the game's clock (`mouse_poll`
        0x50D680: its next time 0x69CA18), whose phase the menus before a battle leave at random:
        set to `now` (the opening), the grid runs from the opening in every run (M3 T6c-2,
        design §9.10), so the frames a sequence keeps where the cursor moves keep their times."""
        self.write_u32(MOUSE_POLL_NEXT, now)
        # The spell cursor's frames (`crspell.DEF`, the mouse manager's type 3) step on the poll's
        # second grid, 100 ms, from the same phase (E17 M5 T3b, design §7.18): only a type-3
        # cursor reads it.
        self.write_u32(SPELL_CURSOR_NEXT, now)

    def walls(self):
        """A siege's 18 parts' picture states (+0x13FA8, i32 each), their hit points (+0x13F60)
        and the gate's state (+0x53A4: 3 closed, 2 moving, 1 open, 0 destroyed; E17 design
        §10.1)."""
        m = self.manager()
        return (list(struct.unpack("<18i", self.read(m + WALL_STATES, 72))),
                list(struct.unpack("<18i", self.read(m + WALL_HIT_POINTS, 72))),
                self.i32(m + GATE_STATE))

    def siege(self):
        """A siege's moving parts (E17 M4 T2b, design §10.2): its turrets' `[facing, group,
        frame]` (None where the fort sets none up), its parts' picture states and the gate's;
        None outside a siege (no fort)."""
        m = self.manager()
        if not m or self.i32(m + FORT) <= 0:
            return None
        turrets = []
        for k in range(3):
            base = m + TURRETS + k * TURRET_SIZE
            built = self.u32(base + TURRET_DEF) != 0
            turrets.append(list(struct.unpack("<3i", self.read(base + TURRET_POSE, 12)))
                           if built else None)
        states, _, gate = self.walls()
        return {"turrets": turrets, "walls": states, "gate": gate}

    def write_walls(self, states, gate):
        """Writes a siege's wall states (E17 M4 T1b, the wall states as stills): each part's
        picture state and the gate's state, what the redraw reads (E17 design §10.1). Written
        after the siege's setup and before the battle's first redraw (`h3drive.into_battle`),
        the first frame shows them. The hit points stay: a tower's or the keep's written 0 makes
        the original skip its turn (its first frame then the attacker's, the record's the
        keep's)."""
        # A part's picture is read by its state (five each), the gate's by its four (E17 M4 T3a).
        if len(states) != 18 or not all(0 <= s <= 4 for s in states) or not 0 <= gate <= 3:
            raise ValueError(f"wall states {states}, gate {gate}: 18 of 0 to 4, the gate 0 to 3")
        m = self.manager()
        with open(f"/proc/{self.pid}/mem", "r+b", buffering=0) as f:
            f.seek(m + WALL_STATES)
            f.write(struct.pack("<18i", *states))
            f.seek(m + GATE_STATE)
            f.write(struct.pack("<i", gate))

    def u32(self, address):
        return struct.unpack("<I", self.read(address, 4))[0]

    def i32(self, address):
        return struct.unpack("<i", self.read(address, 4))[0]

    def manager(self):
        return self.u32(BATTLE_MANAGER_POINTER)

    def globals(self):
        """The battle's clocks (absolute game times, ms), the combat speed, the idle steps
        taken, the active stack (`[side, record]` or None), the hex the mouse highlights
        (None: none), the hex under the mouse and the cursor's kind there (M3 T6c-2) and the
        cursor's type, frame and the point it is drawn at; whether the battle is decided (M3
        T8)."""
        manager = self.manager()
        found = {
            "decided": None,
            "frame_deadline": self.u32(FRAME_DEADLINE),
            "idle_step_time": self.u32(IDLE_STEP_TIME),
            "idle_steps": None,
            "combat_speed": self.i32(COMBAT_SPEED),
            "active": None,
            "mouse_hex": None,
            "magic": None,
            "mouse": None,
            "kind": None,
            "cursor": None,
            "cursor_at": None,
        }
        pointer = self.u32(MOUSE_MANAGER)
        if pointer:
            found["cursor"] = [self.i32(pointer + CURSOR_TYPE), self.i32(pointer + CURSOR_FRAME)]
            found["cursor_at"] = [self.i32(pointer + CURSOR_X), self.i32(pointer + CURSOR_Y)]
        if manager:
            found["decided"] = self.i32(manager + DECIDED) != 0
            found["idle_steps"] = self.i32(manager + STEP_COUNTER)
            found["active"] = self.stack_at(manager, self.u32(manager + ACTIVE_STACK))
            if self.read(manager + MOUSE_HIGHLIGHT, 1) != b"\0":
                found["mouse_hex"] = self.i32(manager + MOUSE_HEX)
            found["mouse"] = self.i32(manager + MOUSE_AT)
            found["kind"] = self.i32(manager + CURSOR_KIND)
            found["magic"] = [self.i32(manager + MAGIC_ANIMATION),
                              self.i32(manager + MAGIC_FRAME)]
        return found

    @staticmethod
    def stack_at(manager, pointer):
        """The `[side, record]` of a stack record's address, None for none."""
        offset = pointer - manager - STACKS
        if pointer == 0 or not 0 <= offset < 2 * SIDE_STRIDE:
            return None
        side, rest = divmod(offset, SIDE_STRIDE)
        return [side, rest // STACK_SIZE]

    def stacks(self):
        """Every stack record in use: side, record and FIELDS; [] outside a battle."""
        manager, result = self.manager(), []
        if not manager:
            return result
        for side in (0, 1):
            for record in range(self.i32(manager + SIDE_COUNTS + 4 * side)):
                base = manager + STACKS + side * SIDE_STRIDE + record * STACK_SIZE
                raw = self.read(base, STACK_SIZE)
                stack = {"side": side, "record": record}
                stack.update({k: struct.unpack_from("<i", raw, o)[0] for k, o in FIELDS.items()})
                stack["magic"] = raw[MAGIC_SHOWN]
                # E08 T110 (batch E12a's E12-4): the spells on it, {id: rounds left}.
                rounds = struct.unpack_from(f"<{SPELL_IDS}i", raw, SPELL_DURATIONS)
                stack["spells"] = {k: r for k, r in enumerate(rounds) if r > 0}
                result.append(stack)
        return result

    def battle_outcome(self):
        """The battle just fought (E17 H1): the winning side and the side that retreated or
        surrendered (None: none)."""
        manager = self.manager()
        side = lambda raw: raw.index(1) if 1 in raw else None  # noqa: E731
        return {"winner": self.i32(manager + WINNER),
                "retreated": side(self.read(manager + RETREATED, 2)),
                "surrendered": side(self.read(manager + SURRENDERED, 2))}

    def hexes(self):
        """Every hex record (E08 T32b1): its flags (0x2 blocked), the stack on it ([side, record]
        or None) and the attack mark the pathfinder sets for the active stack (+0x4A: the stack
        there can be attacked this turn)."""
        manager = self.manager()
        raw = self.read(manager + HEXES, HEX_COUNT * HEX_SIZE)
        found = []
        for h in range(HEX_COUNT):
            side, record = struct.unpack_from("<2b", raw, h * HEX_SIZE + HEX_STACK)
            found.append({"hex": h, "flags": raw[h * HEX_SIZE + HEX_FLAGS],
                          "stack": [side, record] if side >= 0 else None,
                          "attackable": bool(raw[h * HEX_SIZE + HEX_ATTACKABLE])})
        return found

    def stack_hexes(self, side, record):
        """The hexes a living stack covers (E08 T32b1): the hex records (battle manager +0x1C4,
        0x70 bytes each) whose stack reference (side i8 +0x18, record i8 +0x19) names it; a
        two-hex stack's two, whichever its own hex field holds (a war machine's is its left one)."""
        manager = self.manager()
        raw = self.read(manager + HEXES, HEX_COUNT * HEX_SIZE)
        return [h for h in range(HEX_COUNT)
                if struct.unpack_from("<2b", raw, h * HEX_SIZE + HEX_STACK) == (side, record)]

    def battlefield(self):
        """The battle's terrain and special field by name (E08 T32b1; the special field None for
        none) and since E08 T68a its ship flag (0 or 1); None outside a battle."""
        manager = self.manager()
        if not manager:
            return None
        terrain, special = self.i32(manager + BATTLE_TERRAIN), self.i32(manager + SPECIAL_FIELD)
        return {"terrain": TERRAINS[terrain] if 0 <= terrain < len(TERRAINS) else str(terrain),
                "special": (SPECIAL_FIELDS[special] if 0 <= special < len(SPECIAL_FIELDS)
                            else None if special < 0 else str(special)),
                "ship": self.read(manager + ON_SHIP, 1)[0],
                # E08 T110 (batch E12a's E12-4): the anti-magic garrison's flag (0 or 1).
                "anti_magic": self.read(manager + ANTI_MAGIC, 1)[0]}

    def battle_sides(self):
        """Each side's owner (a colour, -1 none) and whether it is a human player's and a human's
        on this machine (E08 T79a, batch E9a's E9-2: who plays an owned mine's guards); None
        outside a battle."""
        manager = self.manager()
        if not manager:
            return None
        owners = struct.unpack("<2i", self.read(manager + SIDE_OWNERS, 8))
        human, here = self.read(manager + SIDE_HUMAN, 2), self.read(manager + SIDE_HUMAN_HERE, 2)
        return [{"owner": owners[s], "human": human[s], "here": here[s]} for s in (0, 1)]

    def auto_combat_on(self):
        """Whether auto combat is on (E08 T79a; battle manager +0x132C4), False outside a
        battle."""
        manager = self.manager()
        return bool(manager) and self.i32(manager + AUTO_COMBAT) != 0

    def obstacle_hexes(self):
        """The hexes an obstacle blocks (E08 T68a, batch E8's openings): the hex records' blocked
        flag (0x2) on a hex no stack stands on, in the hexes' order."""
        return [h["hex"] for h in self.hexes() if h["flags"] & 0x2 and h["stack"] is None]

    def battle_heroes(self):
        """Each side's hero as drawn (E17 M3 T3a): side, DEF group, frame and the flag's frame;
        a side without a hero is left out; [] outside a battle."""
        manager = self.manager()
        if not manager:
            return []
        return [{"side": side, "group": self.i32(manager + HERO_GROUPS + 4 * side),
                 "frame": self.i32(manager + HERO_FRAMES + 4 * side),
                 "flag": self.i32(manager + FLAG_FRAMES + 4 * side)}
                for side in (0, 1) if self.u32(manager + HERO_POINTERS + 4 * side)]

    def c_string(self, pointer, limit=1024):
        """The characters at `pointer` up to their terminator ("" for none)."""
        if not pointer:
            return ""
        return self.read(pointer, limit).split(b"\0")[0].decode("cp1252")

    def battle_log(self):
        """The battle's log (E17 M3 T6b): the text its item shows (the status line's too), its
        entries, the new entries' count, the first shown and the time it last showed them (the
        game's clock, ms); None before the battle's dialog exists."""
        manager = self.manager()
        dialog = self.u32(manager + COMBAT_DIALOG) if manager else 0
        panel = self.u32(dialog + LOG_PANEL) if dialog else 0
        item = self.u32(panel + PANEL_LOG_ITEM) if panel else 0
        if not item:
            return None
        begin, end = self.u32(dialog + LOG_ENTRIES), self.u32(dialog + LOG_ENTRIES + 4)
        entries = [self.c_string(self.u32(at)) for at in range(begin, end, 4)] if begin else []
        return {"text": self.c_string(self.u32(item + ITEM_TEXT)), "entries": entries,
                "fresh": self.i32(dialog + LOG_FRESH), "first": self.i32(dialog + LOG_FIRST),
                "at": self.u32(dialog + LOG_TIME)}

    def hovered_item(self):
        """The dialog item the mouse last entered (E17 M4 T3b; `hovered_item` 0x6AAC68): its
        address, id, vtable (its kind), its dialog's address and whether that is the battle's
        combat dialog, its box relative to the dialog (x, y, width, height), its state and its
        hint (None for none or unreadable); None while no item is hovered. Read-only."""
        item = self.u32(HOVERED_ITEM)
        if not item:
            return None
        raw = self.read(item, ITEM_TEXT)
        dialog = struct.unpack_from("<I", raw, ITEM_DIALOG)[0]
        manager = self.manager()
        hint = struct.unpack_from("<I", raw, ITEM_HINT)[0]
        try:
            text = self.c_string(hint, 256) if 0x10000 <= hint < 0x80000000 else None
        except (OSError, UnicodeDecodeError):
            text = None
        return {"at": item, "id": struct.unpack_from("<h", raw, ITEM_ID)[0],
                "vtable": struct.unpack_from("<I", raw, 0)[0], "dialog": dialog,
                "combat": bool(manager) and dialog == self.u32(manager + COMBAT_DIALOG),
                "box": list(struct.unpack_from("<2h2H", raw, ITEM_BOX)),
                "state": struct.unpack_from("<H", raw, ITEM_STATE)[0], "hint": text}

    # -- the adventure map ---------------------------------------------------------------------
    def game(self):
        return self.u32(GAME_POINTER)

    def current_player(self):
        return self.i32(CURRENT_PLAYER)

    def player(self, colour):
        """A player's selected hero (-1 none), its heroes in the hero list's order and its
        resources by name."""
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        count = struct.unpack_from("<b", raw, 0x1)[0]
        return {
            "colour": colour,
            "selected": struct.unpack_from("<i", raw, 0x4)[0],
            "heroes": list(struct.unpack_from(f"<{count}i", raw, 0x8)),
            "resources": dict(zip(RESOURCES, struct.unpack_from("<7i", raw, 0x9C))),
            # E08 T79b (batch E9b): the day's income and the Mystical Gardens' mask.
            "income": dict(zip(RESOURCES, struct.unpack_from("<7i", raw, PLAYER_INCOME))),
            "gardens": struct.unpack_from("<I", raw, PLAYER_GARDENS)[0],
            # E09 T34 (batch TWN-4): the two tavern offers (hero types, -1 empty).
            "offers": list(struct.unpack_from("<2i", raw, PLAYER_OFFERS)),
        }

    def start_record(self, colour):
        """A colour's starting records once the game began (E10 T16, batch GAM-3; structs.toml
        `game`): its bonus (+0x1F864, the drawn one: 0 artifact, 1 gold, 2 resource, 3 Random),
        its handicap (+0x1F6A8: 0 none, 1 mild, 2 severe, -1 a colour that does not play), its
        chosen faction (+0x1F6B0) and its first hero (+0x1F844, -1 none)."""
        game = self.game()
        return {"bonus": struct.unpack("<b", self.read(game + GAME_BONUSES + colour, 1))[0],
                "handicap": struct.unpack("<b", self.read(game + GAME_HANDICAPS + colour, 1))[0],
                "faction": self.i32(game + GAME_FACTIONS + 4 * colour),
                "first_hero": self.i32(game + FIRST_HEROES + 4 * colour)}

    def is_human(self, colour):
        """Whether the player of `colour` is a human's (E08 T90; player record +0xE2, structs.toml
        `human`, read): a computer player's turn is the one whose current player this is not."""
        return bool(self.read(self.game() + PLAYERS + PLAYER_SIZE * colour + 0xE2, 1)[0])

    def player_standing(self, colour):
        """A player's standing (E10 T5a, batch GAM-1; structs.toml `player_record`, survey
        E10-teams.md §2): the heroes on the map (i8 +0x1), the towns (i8 +0x3E), the days without
        a town (i8 +0x3D: -1 with a town), out of the game (game +0x1F636 + colour) and the human
        flag (+0xE2)."""
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        return {"heroes": struct.unpack_from("<b", raw, 0x1)[0],
                "towns": struct.unpack_from("<b", raw, 0x3E)[0],
                "days": struct.unpack_from("<b", raw, 0x3D)[0],
                "out": self.read(self.game() + OUT_OF_GAME + colour, 1)[0],
                "human": raw[0xE2]}

    def scenario_end(self):
        """Whether the scenario ended (E10 T5a; `scenario_ended` 0x6972B8) and its result
        (`scenario_result` 0x699510: 0 lost, 1 won; E27 design §5)."""
        return bool(self.read(SCENARIO_ENDED, 1)[0]), self.read(SCENARIO_RESULT, 1)[0]

    def conditions(self):
        """The scenario's conditions as the game holds them (E10 T11; decode_conditions)."""
        return decode_conditions(self.read(self.game() + CONDITIONS, CONDITIONS_SIZE))

    def grail(self):
        """The Grail's place (x, y, level), whether the map has one, the finder (-1 none) and the
        conquest flag (E10 T11)."""
        x, y, level, _, has = struct.unpack("<2h3B", self.read(self.game() + GRAIL_PLACE, 7))
        return {"tile": [x, y, level], "exists": has, "finder": self.i32(GRAIL_FINDER),
                "conquest": self.read(BY_CONQUEST, 1)[0]}

    def write_grail(self, x, y, level=0):
        """The Grail placed on (x, y, level) and marked present (E10 T11, batch GAM-2k: the dig
        compares the dug tile with +0x1F690 to +0x1F694 and needs +0x1F696, hero_dig 0x40EF46; the
        byte +0x1F695 between them is left as it is: 0x7F on a map without a Grail)."""
        self.write_bytes(self.game() + GRAIL_PLACE, struct.pack("<2hB", x, y, level))
        self.write_bytes(self.game() + GRAIL_PLACE + 6, b"\x01")

    def obelisks(self):
        """E09 T75 (batch TWN-8b): the obelisks' count (game +0x4E3E8), the 48 mark bytes (+0x4E3E9)
        and the map's Obelisks (class 57) in the map's order: [{anchor, tile (the entrance), index
        (the entrance tile's word, setup_obelisk_index 0x4C19A7), hero}]. A hero standing on the
        entrance (a visit ends there: observed, run 1) holds the tile: the index is then the word
        of the object under it (tile_word; `hero` its index, else None)."""
        game = self.game()
        count = struct.unpack("<b", self.read(game + OBELISK_COUNT, 1))[0]
        marks = list(self.read(game + OBELISKS_VISITED, OBELISK_LIMIT))
        found = []
        for o in self.objects():
            if o["class"] == OBELISK_CLASS:
                at = self.object_at(*o["anchor"])
                word, hero = at["word"], None
                if at.get("class") == HERO_OBJECT:
                    under = self.tile_word(*at["tile"])
                    word, hero = under["under_word"], under["hero"]
                found.append({"anchor": o["anchor"], "tile": at["tile"], "index": word,
                              "hero": hero})
        return {"count": count, "marks": marks, "obelisks": found}

    def puzzle_mask(self):
        """E09 T75: the puzzle's uncovered ranks as puzzle_shown_mask 0x6976E8 holds them (the last
        view's, of whichever colour; bits48), ascending."""
        return bits48(self.read(PUZZLE_SHOWN_MASK, 8), 0)

    def piece_order(self, faction):
        """E09 T75: a faction's 48 pieces by rank (puzzle_piece_order 0x681F64; decode_piece_order)."""
        return decode_piece_order(self.read(PUZZLE_PIECE_ORDER, 2 * PUZZLE_PIECES * PUZZLE_FACTIONS),
                                  faction)

    def puzzle_bonus(self, colour):
        """E09 T75: the player record's bonus pieces (i8 +0x38; 48 after the typed code)."""
        return struct.unpack("<b", self.read(self.game() + PLAYERS + PLAYER_SIZE * colour
                                             + PUZZLE_BONUS, 1))[0]

    def puzzle_dialog(self):
        """E09 T75: the puzzle dialog when it is the topmost (vtable 0x640600): {at, faction (its
        +0x128)}; None otherwise."""
        shown = self.dialog()
        if not shown or shown["vtable"] != PUZZLE_DIALOG:
            return None
        return {"at": shown["at"], "faction": self.i32(shown["at"] + PUZZLE_FACTION)}

    def newest_score(self):
        """The single scenarios' high score entry made this run (E10 T11): its row (high_score_newest
        +4) and record (decode_score_row), None while none was made (-1)."""
        row = self.i32(HIGH_SCORE_NEWEST + 4)
        if not 0 <= row < 11:
            return None
        base = self.u32(HIGH_SCORES_POINTER) + SCENARIO_SCORES
        return {"row": row, **decode_score_row(self.read(base + SCORE_SIZE * row, SCORE_SIZE))}

    def hero(self, index):
        """The hero `index`'s record decoded (`decode_hero`; E31 T2k: a raw record of xdd.dll's
        H3AI log decodes the same way, without the game)."""
        return decode_hero(self.read(self.game() + HEROES + HERO_SIZE * index, HERO_SIZE), index)

    def ai_record(self, colour):
        """E31 T2k: the computer's record of `colour` (ai_player_records + 0x98 x colour,
        `decode_ai_record`)."""
        return decode_ai_record(self.read(AI_RECORDS + AI_RECORD_SIZE * colour, AI_RECORD_SIZE))

    def player_record(self, colour):
        """E31 T2k: the raw player record of `colour` (0x168 bytes, `decode_player`)."""
        return self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)

    def pool(self):
        """E09 T34 (batch TWN-4): the hero pool's states by type (game +0x4DF18, i8: -1 free, a
        colour its owner's, 0x40 reserved, 0x41 a prisoner's)."""
        return list(struct.unpack(f"<{HERO_COUNT}b", self.read(self.game() + POOL, HERO_COUNT)))

    def write_pool_state(self, hero_type, state):
        """E09 T34 (batch TWN-4's narrowed pool): one type's pool state."""
        self.write_bytes(self.game() + POOL + hero_type, struct.pack("<b", state))

    def class_name(self, hero_class):
        """E09 T34: a hero class's name from the game's class table (0x67DCEC)."""
        record = self.u32(HERO_CLASSES_POINTER) + HERO_CLASS_SIZE * hero_class
        return self.c_string(self.u32(record + HERO_CLASS_NAME), 32)

    def portrait_types(self):
        """E09 T34 (the Thieves' Guild's best hero): each type's small portrait's name (the
        hero info table's +0x30, lower case) and its type."""
        table = self.u32(HERO_INFO_POINTER)
        return {self.c_string(self.u32(table + HERO_INFO_SIZE * t + SMALL_PORTRAIT), 16).lower(): t
                for t in range(HERO_COUNT)}

    def artifact_name(self, artifact):
        """An artifact's name from the game's artifact setup table (E08 T32b1)."""
        record = self.u32(ARTIFACT_TABLE_POINTER) + ARTIFACT_SIZE * artifact
        return self.c_string(self.u32(record), 64)

    def artifact_class(self, artifact):
        """An artifact's class from the artifact setup table (E08 T120, batch E13's rewards):
        `treasure`, `minor`, `major`, `relic` or `special` (the record's +0xC; another value as
        its number)."""
        record = self.u32(ARTIFACT_TABLE_POINTER) + ARTIFACT_SIZE * artifact
        kind = self.u32(record + ARTIFACT_CLASS)
        return ARTIFACT_CLASSES.get(kind, str(kind))

    def bank(self, index):
        """A creature bank's record by its index (E08 T120, batch E13's E13-1; game +0x4E3DC,
        0x6C bytes: structs.toml's creature_bank_record): {index, guards: [[creature, count]] by
        slot (an empty slot [-1, 0]), resources (wood to gold), creature (-1 none), count,
        artifacts (ids in the vector's order)}."""
        record = self.u32(self.game() + BANKS) + BANK_SIZE * index
        raw = self.read(record, BANK_SIZE)
        types, counts = struct.unpack_from("<7i", raw, 0), struct.unpack_from("<7i", raw, 28)
        begin, end = struct.unpack_from("<II", raw, BANK_ARTIFACTS)
        size = end - begin if begin and 0 <= end - begin <= 64 else 0
        return {"index": index, "guards": [[t, c] for t, c in zip(types, counts)],
                "resources": list(struct.unpack_from("<7i", raw, BANK_RESOURCES)),
                "creature": struct.unpack_from("<i", raw, BANK_CREATURE)[0],
                "count": struct.unpack_from("<b", raw, BANK_COUNT)[0],
                "artifacts": list(struct.unpack(f"<{size // 4}i", self.read(begin, size)))
                if size else []}

    def market(self):
        """The trade window when one of its screens is the topmost dialog (E08 T129a; None
        otherwise): MARKET_GLOBALS' values (`hero` the record's index, None for none;
        `artifacts` the seven ids for sale, read through the pointer), `shown` the screen its
        dialog is (MARKET_SCREENS), `recipients` the transfer's colours in their places (the
        flags shown, items 49-55, their frames) and `items` {id: state}."""
        shown = self.dialog()
        if not shown or shown["vtable"] not in MARKET_SCREENS:
            return None
        state = {name: self.i32(address) for name, address in MARKET_GLOBALS.items()}
        hero = self.u32(MARKET_GLOBALS["hero"])
        state["hero"] = (hero - self.game() - HEROES) // HERO_SIZE if hero else None
        pointer = self.u32(MARKET_GLOBALS["artifacts"])
        state["artifacts"] = list(struct.unpack("<7i", self.read(pointer, 28))) if pointer else []
        items = self.dialog_items()
        state["shown"] = MARKET_SCREENS[shown["vtable"]]
        state["offset"] = self.read(MARKET_OFFSET, 1)[0]  # E09 T54: screen 3's backpack offset
        state["items"] = {i["id"]: i["state"] for i in items}
        flags = {i["id"]: i["frame"] for i in items if i["vtable"] == PICTURE_VTABLE
                 and MARKET_FLAGS <= i["id"] < MARKET_FLAGS + 7 and i["state"] & 0x4}
        state["recipients"] = [flags[k] for k in sorted(flags)] if state["shown"] == 1 else []
        return state

    def black_market(self, index):
        """A Black Market's record by its index (E08 T129a; game +0x1F680's vector): its seven
        artifact ids in order (-1 sold), or None past the vector's end."""
        begin, end = struct.unpack("<II", self.read(self.game() + BLACK_MARKETS, 8))
        if not begin or not 0 <= index < (end - begin) // BLACK_MARKET_SIZE:
            return None
        return list(struct.unpack("<7i", self.read(begin + BLACK_MARKET_SIZE * index, 28)))

    def write_black_market(self, index, artifacts):
        """E24 M6 T6d3a: a Black Market's record by its index written with seven artifact ids in
        order (-1 an entry sold): the engine's draw given to the original (`h3map.py market`)."""
        if self.black_market(index) is None or len(artifacts) != 7:
            raise ValueError(f"no Black Market {index}, or not seven artifacts: {artifacts}")
        begin = self.u32(self.game() + BLACK_MARKETS)
        self.write_bytes(begin + BLACK_MARKET_SIZE * index, struct.pack("<7i", *artifacts))

    def stock(self):
        """E09 T54 (batch TWN-6): the Artifact Merchants' seven ids in order (STOCK; -1 bought)."""
        return list(struct.unpack("<7i", self.read(self.game() + STOCK, 28)))

    def write_stock(self, artifacts):
        """E24 M7 T6e3: the Artifact Merchants' seven written, artifact ids in order (-1 an entry
        sold): the engine's draw given to the original (`h3map.py town-frames`)."""
        if len(artifacts) != 7:
            raise ValueError(f"not seven artifacts: {artifacts}")
        self.write_bytes(self.game() + STOCK, struct.pack("<7i", *artifacts))

    def screen_town(self):
        """E09 T54 (batch TWN-6): the index of the town the town manager shows (its +0x38), None
        without one or past the towns' vector."""
        manager = self.u32(TOWN_MANAGER)
        if not manager:
            return None
        at = self.u32(manager + TOWN_MANAGER_TOWN)
        begin, end = self.u32(self.game() + TOWNS), self.u32(self.game() + TOWNS_END)
        if not begin <= at < end or (at - begin) % TOWN_SIZE:
            return None
        return (at - begin) // TOWN_SIZE

    def town_screen(self):
        """E24 M7 T1b1 (docs/epics/E24-design-m7.md §7.12): the town screen as its manager holds
        it, None without its dialog: `town` (screen_town), `faction` (its pieces'), `pieces`
        (town_piece_fields of each, in the drawing order), `hovered` (the hovered building, -1
        none), `place` (the shown town's in the town list, -1 none), `top` (the list's top),
        `cells` (the creature panel's creatures, -1 an empty cell) and `split` (the split mode)."""
        manager = self.u32(TOWN_MANAGER)
        dialog = self.u32(manager + TOWN_DIALOG) if manager else 0
        if not dialog:
            return None
        count = self.i32(manager + TOWN_PIECE_COUNT)
        if not 0 <= count <= TOWN_PIECES_MAX:
            raise RuntimeError(f"the town screen holds {count} pieces")
        pointers = struct.unpack(f"<{count}I", self.read(manager + TOWN_PIECES, 4 * count))
        return {"town": self.screen_town(), "faction": self.i32(manager + TOWN_PIECES_FACTION),
                "pieces": [town_piece_fields(self.read(p, TOWN_PIECE_SIZE)) for p in pointers],
                "hovered": self.i32(TOWN_HOVERED), "place": self.i32(TOWN_LIST_PLACE),
                "top": self.i32(dialog + TOWN_LIST_TOP),
                "cells": list(struct.unpack("<8i", self.read(dialog + TOWN_CELLS, 32))),
                "split": self.i32(manager + TOWN_SPLIT)}

    def army_slots(self, at):
        """An army's seven slots at `at` ([creature, count] each, an empty one [-1, 0] as the
        record holds it; E24 M7 T1b1: the town screen's bars, by slot)."""
        raw = self.read(at, 56)
        return [list(p) for p in zip(struct.unpack_from("<7i", raw, 0),
                                     struct.unpack_from("<7i", raw, 28))]

    def black_market_count(self):
        """How many Black Market records the game holds (E08 T129a)."""
        begin, end = struct.unpack("<II", self.read(self.game() + BLACK_MARKETS, 8))
        return (end - begin) // BLACK_MARKET_SIZE if begin else 0

    def altar(self):
        """The Altar of Sacrifice's dialog when it is the topmost dialog (E08 T129b; None
        otherwise): `screen` (`artifacts` or `creatures`), `allowed` (the screens it offers),
        `total` (+0x78), `lacking` (the experience to the next level, as its text shows it),
        `places` ({place, artifact, word, from, experience} for each taken place), `held` (the
        cursor's artifact, -1 none), `amounts` (by army slot), `selected` (-1 none), `most` (the
        slider's, None without a selected slot) and `buttons` {name: the item's state}."""
        shown = self.dialog()
        if not shown or shown["vtable"] != ALTAR_VTABLE:
            return None
        raw = self.read(shown["at"], ALTAR_SIZE)
        items = {i["at"]: i for i in self.dialog_items()}
        pointed = {name: items.get(struct.unpack_from("<I", raw, offset)[0])
                   for name, offset in ALTAR_ITEM_FIELDS.items()}
        begin, end = struct.unpack_from("<II", raw, ALTAR_PLACES)
        places = []
        for k in range((end - begin) // 16 if begin else 0):
            artifact, word, source, experience = struct.unpack("<4i", self.read(begin + 16 * k, 16))
            if artifact != -1:
                places.append({"place": k, "artifact": artifact, "word": word, "from": source,
                               "experience": experience})
        held = pointed["held"]
        selected = struct.unpack_from("<i", raw, ALTAR_SELECTED)[0]
        slider = pointed["slider"]
        most = (self.i32(slider["at"] + SLIDER_TICKS) - 1
                if slider and selected >= 0 and raw[0x74] == 0 else None)
        lacking = (pointed["lacking"] or {}).get("text") or ""
        return {"screen": "artifacts" if raw[0x74] else "creatures",
                "allowed": [name for name, flag in (("artifacts", raw[0x75]),
                                                    ("creatures", raw[0x76])) if flag],
                "total": struct.unpack_from("<i", raw, ALTAR_TOTAL)[0],
                "lacking": int(lacking.replace(",", "")) if lacking.replace(",", "").isdigit()
                else None,
                "places": places,
                "held": held["frame"] if held and held["state"] & 0x4 else -1,
                "amounts": [struct.unpack_from("<i", raw, ALTAR_AMOUNTS + ALTAR_SLOT_STRIDE * s)[0]
                            for s in range(7)],
                "selected": selected, "most": most,
                "buttons": {name: item["state"] for name, item in pointed.items()
                            if item and name not in ("lacking", "total", "held", "slider")}}

    def hill_fort(self):
        """The Hill Fort's dialog when it is the topmost dialog (E08 T129b; None otherwise):
        `rows` (seven: creature, count, level, price by resource, second resource, state, the
        price's text), `sum` (the whole's price), `whole` (its state) and `buttons` {id: state}
        (the rows' 261 to 267, All 204)."""
        shown = self.dialog()
        if not shown or shown["vtable"] != HILL_FORT_VTABLE:
            return None
        raw = self.read(shown["at"], HILL_FORT_SIZE)
        rows = []
        for r in range(7):
            at = HILL_FORT_ROWS + HILL_FORT_ROW * r
            rows.append({"creature": struct.unpack_from("<i", raw, at + 0x40)[0],
                         "count": struct.unpack_from("<i", raw, at + 0x44)[0],
                         "level": struct.unpack_from("<i", raw, at + 0x48)[0],
                         "price": list(struct.unpack_from("<7i", raw, at + 0x20)),
                         "second": struct.unpack_from("<i", raw, at + 0x3C)[0],
                         "state": struct.unpack_from("<i", raw, at + 0x4C)[0],
                         "text": raw[at + 0xA:at + 0x14].split(b"\0")[0].decode("cp1252")})
        return {"rows": rows, "sum": list(struct.unpack_from("<7i", raw, HILL_FORT_SUM)),
                "whole": struct.unpack_from("<i", raw, HILL_FORT_WHOLE)[0],
                "buttons": {i["id"]: i["state"] for i in self.dialog_items()
                            if 261 <= i["id"] <= 267 or i["id"] == 204}}

    def dialog_under(self):
        """The vtable of the dialog under the topmost one (E08 T129b: H3API's lastDlg, the
        dialog's +0xC; observed: a level-up's over the Altar's), None for none."""
        shown = self.dialog()
        below = self.u32(shown["at"] + 0xC) if shown else 0
        return self.u32(below) if below else None

    def spell_name(self, spell):
        """A spell's name from the game's spell table (E08 T47a)."""
        record = self.u32(SPELL_TABLE_POINTER) + SPELL_SIZE * spell
        return self.c_string(self.u32(record + SPELL_NAME), 64)

    def held_artifact(self):
        """The artifact held on the cursor (E08 T47a): its id, -1 for none."""
        return self.i32(HELD_ARTIFACT)

    def tactics_phase(self):
        """Whether the battle is in its tactics phase (E08 T47a; battle manager +0x13D68)."""
        return self.i32(self.manager() + TACTICS_PHASE) != 0

    def dialog(self):
        """The topmost dialog (E08 T47a): its address, vtable (what kind of screen it is) and box
        (x, y, width, height); None for none."""
        dialog = self.u32(self.u32(WINDOW_MANAGER_POINTER) + TOP_DIALOG)
        if not dialog:
            return None
        return {"at": dialog, "vtable": self.u32(dialog),
                "box": list(struct.unpack("<4i", self.read(dialog + DIALOG_BOX, 16)))}

    def dialog_items(self, shown=None):
        """The topmost dialog's items (E08 T32b1): id, vtable and the i32 at +0x34 (a picture's
        frame); since E08 T47a each item's box on the screen (x, y, width, height), its state
        and its text (None for an item that holds none); [] for none. Since E24 M6 T2b `shown`
        (as `dialog` gave it) another dialog's, one under the topmost."""
        shown = shown or self.dialog()
        dx, dy = shown["box"][:2] if shown else (0, 0)
        items, item = [], self.u32(shown["at"] + FIRST_ITEM) if shown else 0
        seen = set()
        while item and item not in seen and len(seen) < 512:
            seen.add(item)
            raw = self.read(item, ITEM_TEXT + 12)
            x, y, width, height = struct.unpack_from("<2h2H", raw, ITEM_BOX)
            items.append({"at": item, "id": struct.unpack_from("<H", raw, ITEM_ID)[0],
                          "vtable": struct.unpack_from("<I", raw, 0)[0],
                          "def": struct.unpack_from("<I", raw, PICTURE_DEF)[0],
                          "frame": struct.unpack_from("<i", raw, PICTURE_FRAME)[0],
                          "box": [dx + x, dy + y, width, height],
                          "state": struct.unpack_from("<H", raw, ITEM_STATE)[0],
                          "text": self.item_text(raw)})
            item = struct.unpack_from("<I", raw, NEXT_ITEM)[0]
        return items

    def item_text(self, raw):
        """A dialog item's text from its first bytes (`raw`, at least ITEM_TEXT + 12 of them), or
        None: an item is a text item when its string record holds a pointer to exactly that many
        characters (other items hold pictures or numbers there)."""
        chars, length, capacity = struct.unpack_from("<3I", raw, ITEM_TEXT)
        if not (0x10000 <= chars < 0x80000000 and 0 < length <= capacity < 0x10000):
            return None
        try:
            data = self.read(chars, length + 1)
        except OSError:
            return None
        if len(data) == length + 1 and data[length] == 0 and b"\0" not in data[:length]:
            return data[:length].decode("cp1252")
        return None

    def level_up_dialog(self):
        """The level-up dialog on top (E08 T32b1), None if another or none shows: the primary
        skill raised (its name) and the offers left (or the only one) and right, each
        [skill name, the level it would reach (1 basic to 3 expert)] or None."""
        pictures = {i["id"]: i for i in self.dialog_items() if i["vtable"] == PICTURE_VTABLE}
        primary = pictures.get(LEVEL_UP_PRIMARY)
        if primary is None or not primary["def"]:
            return None
        if self.c_string(primary["def"] + DEF_NAME, 13).lower() != "pskil42.def":
            return None

        def offer(item_id):
            item = pictures.get(item_id)
            if item is None or item["frame"] < 3:
                return None
            skill, level = divmod(item["frame"] - 3, 3)
            return [SKILLS[skill], level + 1] if skill < len(SKILLS) else None

        frame = primary["frame"]
        return {"primary": PRIMARY_SKILLS[frame] if 0 <= frame < 4 else str(frame),
                "left": offer(LEVEL_UP_LEFT), "right": offer(LEVEL_UP_RIGHT)}

    def heroes(self):
        """Every hero a player owns."""
        return [h for h in map(self.hero, range(HERO_COUNT)) if h["owner"] >= 0]

    def all_heroes(self):
        """The 156 heroes by type, on the map or not (E3-7: their experience at a new game)."""
        return [self.hero(i) for i in range(HERO_COUNT)]

    def hero_named(self, name):
        found = [h for h in self.heroes() if h["name"] == name]
        if len(found) != 1:
            raise KeyError(f"{len(found)} heroes named {name!r}")
        return found[0]

    def manager_field(self, offset):
        return self.u32(self.u32(ADVENTURE_MANAGER_POINTER) + offset)

    def view(self):
        """The view's top-left tile (x, y): the screen's map area starts there at (8, 8)."""
        return unpack(self.manager_field(VIEW))[:2]

    def view_level(self):
        """The level the view shows: 0 the surface, 1 the underground (E17 H2)."""
        return unpack(self.manager_field(VIEW))[2]

    def mouse_tile(self):
        """The tile under the mouse (x, y, level), as the game sees it."""
        return unpack(self.manager_field(MOUSE_TILE))

    def levels(self):
        return 2 if self.read(self.game() + TWO_LEVELS, 1)[0] else 1

    def path(self):
        """The selected hero's path as the map shows it: {(x, y, level): "green" | "red"}; since
        E08 T68a {} while the manager's +0x4C shows no path (as path_arrows): a click that finds
        no path leaves the last path's arrows in the array (batch E8a's second run read E8-7c's
        path as E8-7d's)."""
        if not self.manager_field(PATH_SHOWN):
            return {}
        side = self.i32(self.game() + MAP_SIDE)
        tiles = side * side * self.levels()
        frames = struct.unpack(f"<{tiles}H", self.read(self.manager_field(PATH), 2 * tiles))
        return {(i % side, i // side % side, i // (side * side)):
                "green" if f in GREEN_FRAMES else "red" for i, f in enumerate(frames) if f}

    def path_arrows(self):
        """The path the view draws (E24 M1 T5b2; design §2.10), as `render --live` takes it:
        [x, y, level, arrow] for each tile with an arrow, level by level and rows then columns;
        none while the manager's +0x4C shows no path."""
        if not self.manager_field(PATH_SHOWN):
            return []
        side = self.i32(self.game() + MAP_SIDE)
        tiles = side * side * self.levels()
        arrows = struct.unpack(f"<{tiles}H", self.read(self.manager_field(PATH), 2 * tiles))
        return [[i % side, i // side % side, i // (side * side), a]
                for i, a in enumerate(arrows) if a]

    def open_tiles(self, colour, z=0, water=None):
        """The tiles of a level a hero of `colour` may walk to without visiting or meeting
        anything (E08 T57, the harness's approach to an unexplored target): explored by that
        player, no object's class (+0x1E 0), not closed (+0xD bit 0x01: rock, or an object
        blocks it) and outside every monster's guard (the vision word's bit 8). Since E08 T68b
        `water = True` keeps only water tiles (+0x4 terrain 8: a hero in a boat sails only
        there), `False` only land."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        count = side * side
        raw = self.read(self.u32(game + TILES) + TILE_SIZE * count * z, TILE_SIZE * count)
        words = struct.unpack(f"<{count}H", self.read(self.u32(TILE_VISION_POINTER) + 2 * count * z,
                                                      2 * count))
        return {(i % side, i // side) for i in range(count)
                if words[i] >> colour & 1 and not words[i] & 0x100
                and struct.unpack_from("<i", raw, TILE_SIZE * i + 0x1E)[0] == 0
                and not raw[TILE_SIZE * i + 0xD] & 1
                and (water is None or (raw[TILE_SIZE * i + TILE_TERRAIN] == WATER) == water)}

    def explored_rows(self, colour):
        """A player's explored bits of every tile (E24 M1 T5b2), as `render --live` takes them: a
        string per row of each level in turn, `1` explored, `0` not (tile_vision_word 0x4F79B0)."""
        side = self.i32(self.game() + MAP_SIDE)
        count = side * side * self.levels()
        words = struct.unpack(f"<{count}H", self.read(self.u32(TILE_VISION_POINTER), 2 * count))
        bits = "".join("1" if w >> colour & 1 else "0" for w in words)
        return [bits[i:i + side] for i in range(0, count, side)]

    def explored_disc(self, x, y, r, z=0, colour=None):
        """E09 T64 (batch TWN-7's TWN-7-7): of the tiles of the disc around (x, y) on level z
        (disc_tiles: hide_disk 0x49D3D0's and reveal_disk 0x49D160's, √(dx² + dy²) ≤ r + 0.5)
        that lie on the map, how many a player (default the current one) has explored: (explored,
        tiles)."""
        side = self.i32(self.game() + MAP_SIDE)
        if not (0 <= x < side and 0 <= y < side and 0 <= z < self.levels()):
            raise ValueError(f"tile {(x, y, z)} is outside the map")
        colour = self.current_player() if colour is None else colour
        rows = self.explored_rows(colour)[z * side:(z + 1) * side]
        tiles = disc_tiles(x, y, r, side)
        return sum(rows[ty][tx] == "1" for tx, ty in tiles), len(tiles)

    def movement_table(self):
        """E09 T64 (batch TWN-7): the movement table as MOVEMENT.TXT filled it at the start
        (load_movement_table 0x4D7240): {"land": the 21 points by the slowest speed, "sea": the
        four by Navigation's level, and each bonus of MOVEMENT_BONUSES by name}."""
        table = {"land": list(struct.unpack("<21i", self.read(MOVEMENT_LAND, 84))),
                 "sea": list(struct.unpack("<4i", self.read(MOVEMENT_SEA, 16)))}
        table.update({name: self.i32(at) for name, at in MOVEMENT_BONUSES})
        return table

    def date(self):
        """(month, week, day of the week), each from 1 (E17 H2)."""
        day, week, month = struct.unpack("<3H", self.read(self.game() + DATE, 6))
        return month, week, day

    def calendar(self):
        """The week's and the month's kinds and names (E24 M4 T1a, design §5): `[kind, name]`
        each, as `player_turn_start`'s message reads them (the week: 0 normal, the name ArrayTxt's
        43 + n; 1 a creature's, the creature; 2 the Deity's; the month: 0 normal, the name 32 + n; 1
        a creature's, the creature; 2 the Plague)."""
        return {"week": [self.i32(WEEK_KIND), self.i32(WEEK_CREATURE)],
                "month": [self.i32(MONTH_KIND), self.i32(MONTH_CREATURE)]}


    def map_kind(self):
        """The game's version as the rules test it (E08 T57; game +0x1F698): RoE, AB or SoD."""
        kind = self.i32(self.game() + MAP_KIND)
        return MAP_KINDS[kind] if 0 <= kind < len(MAP_KINDS) else str(kind)

    def difficulty(self):
        """The game's difficulty by name (E17 H1)."""
        return DIFFICULTIES[struct.unpack("<b", self.read(self.game() + DIFFICULTY, 1))[0]]

    def tile(self, x, y, z=0):
        """A tile's word, class and subclass (map_item)."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        raw = self.read(self.u32(game + TILES) + TILE_SIZE * ((z * side + y) * side + x),
                        TILE_SIZE)
        return {"word": struct.unpack_from("<I", raw, 0)[0],
                "class": struct.unpack_from("<i", raw, 0x1E)[0],
                "subclass": struct.unpack_from("<h", raw, 0x22)[0]}

    def explored(self, x, y, z=0, colour=None):
        """Whether a player (default the current one) has explored tile (x, y) of a level: its
        bit in the tile's vision word (E08 T37a; tile_vision_word 0x4F79B0)."""
        side = self.i32(self.game() + MAP_SIDE)
        if not (0 <= x < side and 0 <= y < side and 0 <= z < self.levels()):
            raise ValueError(f"tile {(x, y, z)} is outside the map")
        colour = self.current_player() if colour is None else colour
        word = struct.unpack("<H", self.read(self.u32(TILE_VISION_POINTER)
                                             + 2 * ((z * side + y) * side + x), 2))[0]
        return bool(word >> colour & 1)

    def write_explored(self, z, explored, colour=0):
        """Writes a player's explored bit of every tile of a level (E24 M1 T3b2, the explored
        tiles as stills): `explored(x, y)` says which; the other players' bits and the guard flag
        stay. The view's next draw shows them (the unexplored pass reads only these bits, design
        §1.5); nothing else of the game's state changes."""
        side = self.i32(self.game() + MAP_SIDE)
        base = self.u32(TILE_VISION_POINTER) + 2 * z * side * side
        words = list(struct.unpack(f"<{side * side}H", self.read(base, 2 * side * side)))
        bit = 1 << colour
        for i, word in enumerate(words):
            words[i] = word | bit if explored(i % side, i // side) else word & ~bit
        with open(f"/proc/{self.pid}/mem", "r+b", buffering=0) as f:
            f.seek(base)
            f.write(struct.pack(f"<{side * side}H", *words))

    def def_palette(self, field):
        """The 256 colours (5-6-5) of the 16-bit palette of the DEF at adventure manager +`field`
        (E24 M1 T3b2: the terrains' and rivers' palettes as the tick has rotated them)."""
        palette = self.u32(self.manager_field(field) + DEF_PALETTE)
        return list(struct.unpack("<256H", self.read(palette + PALETTE_COLOURS, 512)))

    def map_due(self):
        """The adventure map's next palette tick and next redraw (clock times, ms)."""
        return self.u32(PALETTE_TICK_TIME), self.u32(FRAME_DEADLINE)

    def frame_steps(self):
        """The objects' frame steps (adventure manager +0x100, design §1.6)."""
        return self.manager_field(FRAME_STEPS)

    def walk(self):
        """The walk's drawing state (E24 M2 T1b, design §3.5): the moving hero's group and frame
        (the frame pass 9 draws next) and the view's pixel offset x, y."""
        manager = self.u32(ADVENTURE_MANAGER_POINTER)
        return [self.i32(manager + WALK_GROUP), self.i32(manager + WALK_FRAME),
                self.i32(manager + VIEW_OFFSET), self.i32(manager + VIEW_OFFSET + 4)]

    def selected(self):
        """The current player's selected hero (T1b): its index (-1 none), and its tile and facing
        [x, y, level, facing] (empty without one)."""
        index = self.player(self.current_player())["selected"]
        if index < 0:
            return index, []
        record = self.game() + HEROES + HERO_SIZE * index
        x, y, level = struct.unpack("<3h", self.read(record, 6))
        return index, [x, y, level, self.read(record + HERO_FACING, 1)[0]]

    def points(self, index):
        """A hero's movement points left (E24 M3 T4b: a sequence's timeline; i32 +0x4D)."""
        return self.i32(self.game() + HEROES + HERO_SIZE * index + HERO_POINTS)

    def mana(self, index):
        """A hero's mana (E24 M4 T2d3: a cast's cost spent; i16 +0x18)."""
        record = self.game() + HEROES + HERO_SIZE * index
        return struct.unpack("<h", self.read(record + SPELL_POINTS, 2))[0]

    def write_points(self, index, points):
        """A hero's movement points (T1b: a sequence's `points`)."""
        self.write_u32(self.game() + HEROES + HERO_SIZE * index + HERO_POINTS, points)

    def write_mana(self, index, mana):
        """A hero's mana (E24 M3 T4a: a situation's hero's `mana`; i16 +0x18)."""
        record = self.game() + HEROES + HERO_SIZE * index
        self.write_bytes(record + SPELL_POINTS, struct.pack("<h", mana))

    def write_experience(self, index, experience):
        """A hero's experience (E17 M6 T5b2a: a sequence's retreat facts; u32 +0x51), its level
        and skills left: the original levels a hero up for the experience its map gives it as
        the game starts, so a sequence's map gives none and the harness writes it here."""
        record = self.game() + HEROES + HERO_SIZE * index
        self.write_bytes(record + EXPERIENCE, struct.pack("<I", experience))

    def write_skills(self, index, skills):
        """A hero's primary skills (E24 M3 T5b1: a situation's hero's `skills`; i8[4] +0x476)."""
        record = self.game() + HEROES + HERO_SIZE * index
        self.write_bytes(record + PRIMARY, struct.pack("<4b", *skills))

    def write_visited_towns(self, index, marks):
        """E09 T64 (batch TWN-7's TWN-7-1): a hero's marks of the towns (bitset<48> +0x121, by
        the town's index +0x0) set to exactly `marks` ([] clears them: the opening of a Tower
        with the Wall standing for an unmarked garrison hero and visitor, which play cannot set
        up)."""
        at = self.game() + HEROES + HERO_SIZE * index + VISITED_TOWNS
        self.write_bytes(at, with_bits48(self.read(at, 8), marks))

    def write_diplomacy(self, index, level):
        """A hero's Diplomacy level alone (E24 M4 T2b1: a situation's hero's `diplomacy`; u8
        +0xCD, no skill slot: what a monster's answer reads, monster_visit_decision 0x4A7740)."""
        record = self.game() + HEROES + HERO_SIZE * index
        self.write_bytes(record + DIPLOMACY, bytes([level]))

    def write_secondary(self, index, skills):
        """A hero's secondary skills (E24 M4 T2c, design §5.5: a situation's hero's
        `secondary`, [skill, level 1 to 3] in the list's order, at most eight): every level and
        slot cleared, then each skill's level, its slot (1 on) and the count."""
        record = self.game() + HEROES + HERO_SIZE * index
        levels, slots = bytearray(SKILL_COUNT), bytearray(SKILL_COUNT)
        for slot, (skill, level) in enumerate(skills, 1):
            levels[skill], slots[skill] = level, slot
        self.write_bytes(record + SECONDARY, bytes(levels))
        self.write_bytes(record + SLOTS, bytes(slots))
        self.write_bytes(record + SKILLS_KNOWN, struct.pack("<i", len(skills)))

    def write_bonuses(self, index, morale, luck):
        """A hero's morale and luck until its next battle (E24 M3 T5b1: a situation's hero's
        `morale` and `luck`; i8 +0x11A, +0x11B)."""
        record = self.game() + HEROES + HERO_SIZE * index
        self.write_bytes(record + MORALE_BONUS, struct.pack("<2b", morale, luck))

    def write_army(self, at, army):
        """Seven army slots at `at` (E24 M3 T5b1: a situation's hero's `army`, a hero's +0x91, a
        town's `garrison`, its +0xE0): the types (i32, -1 none), then the counts; `army` the
        slots' [type, count] in order, the rest left empty."""
        slots = list(army) + [[-1, 0]] * (7 - len(army))
        self.write_bytes(at, struct.pack("<14i", *[s[0] for s in slots], *[s[1] for s in slots]))

    def hero_record(self, index):
        """The address of the hero `index`'s record."""
        return self.game() + HEROES + HERO_SIZE * index

    def status_items(self):
        """The status window's items in the adventure dialog (E24 M3 T5b1; ids from 2000, kind 5's
        from 2190: E24 M4 T1b1): by id,
        a list of each one's frame (a DEF item's, i32 +0x34) and text (None for an item that holds
        none), in the dialog's list's order."""
        dialog = self.manager_field(ADVENTURE_DIALOG)
        items, item, seen = {}, self.u32(dialog + FIRST_ITEM), set()
        while item and item not in seen and len(seen) < 512:
            seen.add(item)
            raw = self.read(item, ITEM_TEXT + 12)
            ident = struct.unpack_from("<H", raw, ITEM_ID)[0]
            if ident in STATUS_ITEMS or ident in STATUS_OTHER_ITEMS:
                items.setdefault(ident, []).append(
                    (struct.unpack_from("<i", raw, PICTURE_FRAME)[0], self.item_text(raw)))
            item = struct.unpack_from("<I", raw, NEXT_ITEM)[0]
        return items

    def status(self, colour):
        """What the status window shows (E24 M3 T5b1; design §4.8), as `render --live`'s `status`
        takes it once the harness named the town's name: `{"kind": <the manager's +0x394>}`, and
        for a hero's (3) the hero (its record's index), its primary skills as stored, its morale
        and luck (the window's DEF items' frames less 3: the bonuses 0x4E39B0 and 0x4E36C0
        computed) and its army ([type, count] for each of the seven slots, type -1 empty); for a
        town's (4) its name (the record's text), its buildings standing (+0x150's bits), whether
        a hero is in its garrison (+0xC), the army the window shows (the garrison hero's or the
        town's own, 0x5C1460), its silo's resources (the frames of the items 2007, in the
        window's order) and its gold income (the item 2006's text, 0x5BF600 computed); since M3
        T5b2 for the date's (1) its picture's frame, for the kingdom's (2) the towns by their
        halls and the players alive of the shown player's team and the others."""
        kind = self.i32(self.u32(ADVENTURE_MANAGER_POINTER) + STATUS_SHOWN)
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        items = self.status_items()

        def army(at):
            data = self.read(at, 56)
            return [list(s) for s in zip(struct.unpack_from("<7i", data, 0),
                                         struct.unpack_from("<7i", data, 28))]

        if kind == 3:
            index = struct.unpack_from("<i", raw, 0x4)[0]
            record = self.hero_record(index)
            return {"kind": kind, "hero": index,
                    "skills": list(struct.unpack("<4b", self.read(record + PRIMARY, 4))),
                    "morale": items[STATUS_MORALE][0][0] - 3,
                    "luck": items[STATUS_LUCK][0][0] - 3, "army": army(record + ARMY)}
        if kind == 4:
            index = struct.unpack_from("<b", raw, PLAYER_TOWN)[0]
            record = self.u32(self.game() + TOWNS) + TOWN_SIZE * index
            data = self.read(record, TOWN_SIZE)
            standing = struct.unpack_from("<Q", data, TOWN_STANDING)[0]
            hero = struct.unpack_from("<i", data, TOWN_GARRISON_HERO)[0]
            shown = army(self.hero_record(hero) + ARMY if hero >= 0 else record + TOWN_ARMY)
            silo = [frame for frame, _ in reversed(items.get(STATUS_SILO, []))]
            return {"kind": kind,
                    "name": self.c_string(struct.unpack_from("<I", data, TOWN_NAME)[0], 64),
                    "buildings": [b for b in range(64) if standing >> b & 1],
                    "garrison": int(hero >= 0), "army": shown, "silo": silo,
                    "income": int(items[STATUS_INCOME][0][1])}
        if kind == 1:
            # The date's (E24 M3 T5b2): its picture's frame, the window's step; the date and the
            # picture's kind the game's date gives.
            return {"kind": kind, "frame": items[STATUS_DATE_DEF][0][0]}
        if kind == 2:
            return {"kind": kind, **self.realm(colour)}
        if kind == STATUS_OTHER:
            # Another player's turn (E24 M4 T1b1, design §5.2): its crest's, sand's and glass's
            # frames.
            crest, sand, glass = self.other_turn(items)
            # E24 M4 T1b2: the panel's value for the current player (status_other_turn_create
            # 0x453250 fills +0x44 per colour: 1 000 plus the sum of its heroes' maximum
            # movement points, hero_max_movement 0x4E4D90, when built), which the glass steps
            # towards; a computer's steps out of sight before its first seen one leave it there.
            panel = self.u32(self.manager_field(ADVENTURE_DIALOG) + STATUS_PANEL)
            value = self.i32(panel + OTHER_VALUES + 4 * self.current_player())
            return {"kind": kind, "crest": crest, "sand": sand, "glass": glass, "value": value}
        return {"kind": kind}

    def other_turn(self, items=None):
        """Kind 5's state while it is shown (E24 M4 T1b1, design §5.2): the frames of its crest,
        its sand and its glass ([crest, sand, glass]); empty under any other kind."""
        if self.status_shown() != STATUS_OTHER:
            return []
        items = self.status_items() if items is None else items
        return [items[i][0][0] for i in (STATUS_CREST, STATUS_SAND, STATUS_GLASS)]

    def realm(self, colour):
        """The kingdom's status window as the game would build it now (E24 M3 T5b2, since T6b2
        on its own: what a click on the window shows): the towns of `colour` by their halls
        (villages, Town Halls, City Halls, Capitols), the players alive of the shown player's team
        (itself among them) and the others, each by colour."""
        halls = [0, 0, 0, 0]
        for index in self.town_list(colour):
            record = self.u32(self.game() + TOWNS) + TOWN_SIZE * index
            built = struct.unpack("<Q", self.read(record + TOWN_EVERY_BUILT, 8))[0]
            hall = next((3 - i for i, b in enumerate(HALL_BITS) if built >> b & 1), 0)
            halls[hall] += 1
        out = self.read(self.game() + OUT_OF_GAME, 8)
        teams = struct.unpack("<8b", self.read(self.game() + TEAMS, 8))
        shown = self.i32(SHOWN_PLAYER)
        alive = [p for p in range(8) if out[p] == 0]
        allies = [p for p in alive if shown >= 0 and teams[p] == teams[shown]]
        return {"halls": halls, "allies": allies,
                "enemies": [p for p in alive if p not in allies]}

    def ask_status(self, kind, end, rebuild=False):
        """Asks the status window for a kind until the clock time `end` (E24 M3 T5b2; design
        §4.9: the manager's +0x398 and +0x39C, as status_window_set_kind 0x415D60 sets them); with
        `rebuild` the kind shown set to none, so that the next view draw builds the window afresh
        (the date's from its first picture) even when it shows that kind already."""
        manager = self.u32(ADVENTURE_MANAGER_POINTER)
        self.write_bytes(manager + STATUS_ASKED, struct.pack("<iI", kind, end % (1 << 32)))
        if rebuild:
            self.write_bytes(manager + STATUS_SHOWN, struct.pack("<i", STATUS_NONE))

    def status_name(self):
        """The text of the status window's name item, None without one (E24 M3 T7b2, F5-4: a
        fact of the window itself, which names the hero or town it was built for)."""
        shown = self.status_items().get(STATUS_NAME)
        return shown[0][1] if shown else None

    def town_name(self, index):
        """The name of the town `index` of the game's towns (its record's text)."""
        record = self.u32(self.game() + TOWNS) + TOWN_SIZE * index
        return self.c_string(self.u32(record + TOWN_NAME), 64)

    def status_shown(self):
        """The status window's kind shown (the manager's +0x394; E24 M3 T5b2)."""
        return self.i32(self.u32(ADVENTURE_MANAGER_POINTER) + STATUS_SHOWN)

    # -- the hot seat (E24 M5 T5, design §5.31, §5.32) -----------------------------------------
    def shown_player(self):
        """The colour the adventure screen is shown for (`shown_player` 0x69778C: a hot seat's
        current human from its hand-over on; the resource bar's, the buttons' colours)."""
        return self.i32(SHOWN_PLAYER)

    def covered_view(self):
        """1 while the view is drawn covered (`covered_view` 0x699538), else 0."""
        return self.read(COVERED_VIEW, 1)[0]

    def begin_humans(self):
        """The humans the game was begun or loaded with (`begin_humans` 0x699274): the hand-over
        covers the view when above 1."""
        return self.i32(BEGIN_HUMANS)

    def turn_duration(self):
        """The game's turn duration (game +0x1F843): turndur.txt's record 0 to 10, 10 unlimited."""
        return struct.unpack("<b", self.read(self.game() + TURN_DURATION, 1))[0]

    def turn_timer(self):
        """The turn timer's record (0x69D630, E16 timer survey §1) by `TURN_TIMER_FIELDS`."""
        return dict(zip(TURN_TIMER_FIELDS, struct.unpack("<5I", self.read(TURN_TIMER, 20))))

    def write_turn_timer(self, **fields):
        """Writes fields of the turn timer's record by their `TURN_TIMER_FIELDS` names (E24 M5
        T5: the harness's pause through a hot seat's staging, its restart at a sequence's 0)."""
        for name, value in fields.items():
            self.write_u32(TURN_TIMER + 4 * TURN_TIMER_FIELDS.index(name), value)

    def chat(self):
        """The screen chat's lines (`screen_chat` 0x69D7B0, structs.toml; E24 M5 T5 part four,
        design §5.32), oldest first: (text, the clock at its first draw or 0, system 0 or 1)
        each; the text as the entry holds it (a warning's trailing tab kept)."""
        entries, first, count = struct.unpack("<IiI", self.read(SCREEN_CHAT, 12))
        capacity = self.i32(SCREEN_CHAT + CHAT_CAPACITY)
        lines = []
        for k in range(count if 0 < capacity <= 64 else 0):
            raw = self.read(entries + CHAT_ENTRY_SIZE * ((first + k) % capacity), CHAT_ENTRY_SIZE)
            text = raw[:0x80].split(b"\0", 1)[0].decode("latin-1")
            shown_at, system = struct.unpack_from("<IB", raw, 0x80)
            lines.append((text, shown_at, system))
        return lines

    def found(self):
        """What the status window of a resource found shows (kind 6; E24 M4 T2a1, design §5.3):
        {resource, amount, text}, the manager's +0x3A0, +0x3A4 and +0x3A8 (the last pile's)."""
        manager = self.u32(ADVENTURE_MANAGER_POINTER)
        resource, amount = struct.unpack("<ii", self.read(manager + FOUND_RESOURCE, 8))
        chars, length = struct.unpack("<II", self.read(manager + FOUND_TEXT + 4, 8))
        text = self.read(chars, length).decode("cp1252") if chars and 0 < length < 4096 else ""
        return {"resource": resource, "amount": amount, "text": text}

    def message_box(self):
        """The message box on top (E24 M4 T2a1, design §5.3), None when the adventure dialog (or
        nothing) is: its box (x, y, width, height), its text items' texts in item order (the
        text, then the pictures' captions), its pictures (`dialog_pictures`: [def, frame,
        caption]) and its buttons' ids (0x7801 to 0x780A). Since E24 M4 T2c None under the
        level-up dialog too (`level_up_box`), since E24 M4 T2d3 under the spell book
        (`spell_book`), since E24 M6 T5e under a cast's target dialog (TARGET_VTABLES: an 800 x
        600 dialog of one area, no box) and Town Portal's town list (TOWN_GATE_VTABLE: `town_gate`,
        its rows' texts no box's), since E24 M6 T6a under a Shipyard's boat dialog (SHIPYARD_VTABLE:
        `shipyard`), since E24 M6 T9 under a popup held on the map (POPUP_VTABLES: `popup`)."""
        shown = self.dialog()
        if (shown is None or shown["at"] == self.manager_field(ADVENTURE_DIALOG)
                or shown["vtable"] in (LEVEL_UP_VTABLE, SPELL_BOOK_VTABLE, TOWN_GATE_VTABLE,
                                       SHIPYARD_VTABLE, *TARGET_VTABLES, *POPUP_VTABLES)):
            return None
        items = self.dialog_items()
        return {"box": shown["box"],
                "texts": [i["text"] for i in items
                          if i["vtable"] == TEXT_VTABLE and i["text"] is not None],
                "pictures": [[p["def"], p["frame"], p["text"]] for p in self.dialog_pictures()],
                "buttons": [i["id"] for i in items if i["id"] in BOX_BUTTONS],
                # E24 M4 T2b1 (design §5.4): the style, the picture chosen (styles 7 and 10)
                # and each button's and choice frame's place and state, [id, x, y, w, h, state].
                "style": self.i32(MESSAGE_BOX_STYLE),
                "chosen": self.i32(MESSAGE_BOX_CHOSEN),
                "marks": [[i["id"], *i["box"], i["state"]] for i in items
                          if i["id"] in BOX_BUTTONS],
                # Each picture's hidden frame (E24 L3): its place, the picture's type and subtype.
                "frames": [[i["box"], self.i32(i["at"] + CHOICE_KIND),
                            self.i32(i["at"] + CHOICE_SUBTYPE)]
                           for i in items if i["vtable"] == CHOICE_VTABLE]}

    def popup(self):
        """The popup a right press on the map holds (E24 M6 T9, design-m6 §6.58), None for none: whose
        (`of`: `monster` or `hero`), the view's `cell` under the mouse, its box, its texts from the
        top down, its items' ids and the stacks' creatures it shows (a hero's, in order). Since E24
        L3 a town's too, and a garrison's (`town` with its `picture`'s frame, or `garrison`; its
        silo's resources `silo` and its `level`: 3 with its hall or its counts, 2 with its words, 1
        with its creatures, else 0)."""
        shown = self.dialog()
        if shown is None or shown["vtable"] not in POPUP_VTABLES:
            return None
        # The dialog's list has them last added first: from the top down, the stacks' places' order.
        items = sorted(self.dialog_items(shown), key=lambda i: (i["box"][1], i["box"][0]))
        stacks = [i["frame"] - POPUP_FIRST_FRAME for i in items
                  if i["vtable"] == PICTURE_VTABLE and i["def"]
                  and self.c_string(i["def"] + DEF_NAME, 13).lower() == POPUP_STACK]
        of, quick = POPUP_VTABLES[shown["vtable"]], {}
        if of == "quick":
            frames = {i["id"]: i["frame"] for i in items if i["vtable"] == PICTURE_VTABLE}
            of = "town" if QUICK_PICTURE in frames else "garrison"
            counts = [i["text"] for i in items if i["vtable"] == TEXT_VTABLE
                      and i["text"] is not None and i["box"][1] > shown["box"][1] + 100]
            whole = QUICK_HALL in frames or any(c[0].isdigit() for c in counts)
            quick = {"picture": frames.get(QUICK_PICTURE),
                     "silo": [i["frame"] for i in items if i["id"] == STATUS_SILO],
                     "level": 3 if whole else 2 if counts else 1 if stacks else 0}
        return {**quick, "of": of, "cell": list(self.view_cell()),
                "box": shown["box"], "ids": [i["id"] for i in items], "stacks": stacks,
                "labels": [i["text"] for i in items],
                # A hero's morale and luck as drawn (its DEFs' frames less 3).
                "bonuses": [i["frame"] - 3 for i in items
                            if i["id"] in (STATUS_MORALE, STATUS_LUCK)],
                "texts": [i["text"] for i in items
                          if i["vtable"] == TEXT_VTABLE and i["text"] is not None]}

    def spell_book(self):
        """Whether the spell book's dialog is on top (E24 M4 T2d3, design §5.8: a map sequence's
        cast; its screens are M5's, so the frame check keeps none while it shows)."""
        shown = self.dialog()
        return shown is not None and shown["vtable"] == SPELL_BOOK_VTABLE

    def modal_answer(self):
        """The last modal dialog's answer (the window manager's +0x38, E24 M4 T2d3): after the
        spell book, the spell chosen (0 to 69) or 0x7801 (closed)."""
        return self.i32(self.u32(WINDOW_MANAGER_POINTER) + MODAL_ANSWER)

    def book_spells(self):
        """The spells of the open spell book's twelve places (E08 T139a: the dialog's +0x7C + 4k,
        -1 an empty place), None while the book is not on top."""
        shown = self.dialog()
        if shown is None or shown["vtable"] != SPELL_BOOK_VTABLE:
            return None
        return list(struct.unpack(f"<{BOOK_PLACES}i",
                                  self.read(shown["at"] + BOOK_PLACE_SPELLS, 4 * BOOK_PLACES)))

    def town_gate(self):
        """E09 T75 (batch TWN-8a): the town list dialog of Town Portal and the Castle Gate on top
        (TOWN_GATE_VTABLE), None while another or none shows: `towns` (the game towns' indices
        it lists, in order), `scroll` (the list's first row shown) and `selected` (the entry a
        row's click selected, -1 none)."""
        shown = self.dialog()
        if shown is None or shown["vtable"] != TOWN_GATE_VTABLE:
            return None
        begin, end = struct.unpack("<2I", self.read(shown["at"] + TOWN_GATE_TOWNS, 8))
        count = (end - begin) // 4 if begin else 0
        if not 0 <= count <= TOWN_GATE_MAX or (begin and (end - begin) % 4):
            raise RuntimeError(f"the town list's vector {begin:#x} to {end:#x} is no list")
        scroll, selected = struct.unpack("<2i", self.read(shown["at"] + TOWN_GATE_SCROLL, 8))
        return {"towns": list(struct.unpack(f"<{count}i", self.read(begin, 4 * count)))
                if count else [], "scroll": scroll, "selected": selected}

    def target_dialog(self):
        """The kind of the adventure spell's target dialog on top (E08 T139a): `door`,
        `scuttle`, None for none."""
        shown = self.dialog()
        return TARGET_VTABLES.get(shown["vtable"]) if shown else None

    def view_cell(self):
        """The view's cell the mouse was last seen in (E08 T139a; the adventure manager's +0xEC,
        +0xF0: the screen point / 32, written by a target dialog's mouse move): (column, row)."""
        manager = self.u32(ADVENTURE_MANAGER_POINTER)
        return self.i32(manager + VIEW_CELL), self.i32(manager + VIEW_CELL + 4)

    def level_up_box(self):
        """The level-up dialog on top (E24 M4 T2c, design §5.5), None if another or none shows:
        its box (x, y, width, height), its text items' texts in item order, its pictures in item
        order ([name, frame]: the PCX items' names with frame -1, the DEF items' names and
        frames), the picture arguments it keeps ([left, right], -1 none: a skill's secskill.def
        frame), the offer `chosen` (0x7DA, 0x7DB, 0 none) and its `marks`, the frames' and the
        OK's [id, x, y, width, height, state]; the `hero` (the current player's selected hero,
        the visitor: the dialog keeps none) and its `level` (u16 +0x55, already the new one)."""
        shown = self.dialog()
        if shown is None or shown["vtable"] != LEVEL_UP_VTABLE:
            return None
        hero = self.selected()[0]
        level = (struct.unpack("<H", self.read(self.game() + HEROES + HERO_SIZE * hero
                                               + HERO_LEVEL, 2))[0] if hero >= 0 else -1)
        items = self.dialog_items()
        pictures = []
        for i in items:
            if i["vtable"] in (PICTURE_VTABLE, PCX_VTABLE) and i["def"]:
                name = self.c_string(i["def"] + DEF_NAME, 13).lower()
                pictures.append([name, i["frame"] if i["vtable"] == PICTURE_VTABLE else -1])
        return {"box": shown["box"], "hero": hero, "level": level,
                "texts": [i["text"] for i in items
                          if i["vtable"] == TEXT_VTABLE and i["text"] is not None],
                "pictures": pictures,
                "offers": list(struct.unpack("<2i", self.read(shown["at"] + LEVEL_UP_OFFERS, 8))),
                "chosen": self.i32(shown["at"] + LEVEL_UP_CHOSEN),
                "marks": [[i["id"], *i["box"], i["state"]] for i in items
                          if i["id"] in LEVEL_UP_MARKS]}

    def town(self, index):
        """The town `index` of the game's towns (E24 M3 T4a): its record's address, faction,
        whether it has a Fort (its every-built set), whether it built today and its place [x, y,
        level]."""
        record = self.u32(self.game() + TOWNS) + TOWN_SIZE * index
        raw = self.read(record, TOWN_SIZE)
        built = struct.unpack_from("<Q", raw, TOWN_EVERY_BUILT)[0]
        return {"at": record, "faction": struct.unpack_from("<b", raw, TOWN_FACTION)[0],
                "fort": int(built & FORT_BIT != 0), "built": int(raw[TOWN_BUILT_TODAY] != 0),
                "place": list(raw[TOWN_PLACE:TOWN_PLACE + 3])}

    def hero_list(self, colour):
        """A player's heroes by their indices in the game's heroes, in the hero list's order (E24
        L3: a list row's popup)."""
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        count = struct.unpack_from("<b", raw, 0x1)[0]
        return list(struct.unpack_from(f"<{count}i", raw, 0x8))

    def town_list(self, colour):
        """A player's towns by their indices in the game's towns, in the town list's order."""
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        towns = struct.unpack_from("<b", raw, PLAYER_TOWNS)[0]
        return list(struct.unpack_from(f"<{towns}b", raw, PLAYER_TOWN_LIST))

    def town_record(self, index):
        """E09 T3b (batch TWN-1): the town `index` of the game's towns as its record holds it
        (docs/exe/structs.toml "town"; town_fields): owner, faction, place (its entrance), the
        garrison and visiting heroes, its army, the buildings standing and every built."""
        at = self.u32(self.game() + TOWNS) + TOWN_SIZE * index
        return town_fields(index, at, self.read(at, TOWN_SIZE))

    def towns(self):
        """E09 T3b (batch TWN-1): every town's record (town_fields) in the game's order: the
        vector from its begin (game +0x21614) to its end (+0x21618), as the game's own loops over
        its towns run (cover_of_darkness_hide 0x4C7BA0) and `hover` reads them."""
        begin, end = self.u32(self.game() + TOWNS), self.u32(self.game() + TOWNS_END)
        if not 0 <= end - begin <= TOWN_SIZE * 256 or (end - begin) % TOWN_SIZE:
            raise RuntimeError(f"the towns' vector {begin:#x} to {end:#x} is no array of towns")
        raw = self.read(begin, end - begin) if end > begin else b""
        return [town_fields(i, begin + TOWN_SIZE * i, raw[TOWN_SIZE * i:TOWN_SIZE * (i + 1)])
                for i in range(len(raw) // TOWN_SIZE)]

    def town_at(self, x, y, z=0):
        """E09 T3b (batch TWN-1): the record of the town whose entrance is (x, y, z) (towns), None
        for none."""
        return next((t for t in self.towns() if t["place"] == [x, y, z]), None)

    def write_resources(self, colour, amounts):
        """A player's seven resources in the original's order (E24 M3 T5a: a situation's
        `resources`; i32[7] at the player's +0x9C)."""
        record = self.game() + PLAYERS + PLAYER_SIZE * colour
        self.write_bytes(record + 0x9C, struct.pack("<7i", *amounts))

    def write_date(self, month, week, day):
        """The game's date (E24 M3 T5a: a situation's `date`; the day of the week, the week and
        the month, u16 each from +0x1F63E)."""
        self.write_bytes(self.game() + DATE, struct.pack("<3H", day, week, month))

    def write_town_built(self, index, built=1):
        """A town's day (E24 M3 T4a: a situation's town's `built`; u8 +0x2)."""
        self.write_bytes(self.town(index)["at"] + TOWN_BUILT_TODAY, bytes([built]))

    def kingdom(self, colour):
        """What the adventure screen's panels show of a player's kingdom (E24 M3 T2a; design
        §4.1), as `render --live`'s `kingdom` takes it: its heroes in the hero list's order, each
        [asleep, movable, portrait, points, mana] (movable: points left; a step leaves 0 or at least
        the cheapest step from the new tile, hero_move_step 0x481182, so a hero with points left can
        move: *provisional*; the rest since M3 T4a, §4.5), its towns in the town list's order, each
        [faction, fort, built today] (T4a), the one selected ([1, the hero's place in the list],
        [2, the town's] or [0, 0]), the lists' first slots and whether a quest it visited is in
        its log (0x4039B0; the quest's text, which every quest has, not checked); since M3 T5a its
        seven resources in the original's order and the game's date [month, week, day] (design
        §4.7: the resource bar)."""
        raw = self.read(self.game() + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        count = struct.unpack_from("<b", raw, 0x1)[0]
        heroes = list(struct.unpack_from(f"<{count}i", raw, 0x8))
        selected = struct.unpack_from("<i", raw, 0x4)[0]
        towns = struct.unpack_from("<b", raw, PLAYER_TOWNS)[0]
        town_list = list(struct.unpack_from(f"<{towns}b", raw, PLAYER_TOWN_LIST))
        town = struct.unpack_from("<b", raw, PLAYER_TOWN)[0]
        rows = []
        for index in heroes:
            record = self.game() + HEROES + HERO_SIZE * index
            asleep = self.read(record + HERO_ASLEEP, 1)[0]
            points = self.i32(record + HERO_POINTS)
            portrait = self.read(record + HERO_PORTRAIT, 1)[0]
            mana = struct.unpack("<h", self.read(record + SPELL_POINTS, 2))[0]
            rows.append([int(asleep != 0), int(points > 0), portrait, points, mana])
        town_rows = [[t["faction"], t["fort"], t["built"]] for t in map(self.town, town_list)]
        if selected in heroes:
            chosen = [1, heroes.index(selected)]
        elif town in town_list:
            chosen = [2, town_list.index(town)]
        else:
            chosen = [0, 0]
        dialog = self.manager_field(ADVENTURE_DIALOG)
        tops = [self.i32(dialog + HERO_TOP), self.i32(dialog + TOWN_TOP)]
        # The Quest Log's state as shown (E24 M3 T6a2b): `quest_log_state` 0x4039B0 sets it at the
        # map's start and after a visit, not when the harness writes a quest's visitors.
        quests = self.quest_log_lit()
        resources = list(struct.unpack_from("<7i", raw, 0x9C))
        return {"heroes": rows, "towns": town_rows, "selected": chosen, "tops": tops,
                "quests": quests, "resources": resources, "date": list(self.date())}

    def buttons(self):
        """Move hero's and next hero's states on the adventure screen (E24 M3 T2a; design §4.1),
        `[move, next]`, 1 enabled: the items 7 and 11 of the adventure dialog (the manager's
        +0x44), a state with bit 8 or 0x20 disabled."""
        states = self.item_states([MOVE_HERO, NEXT_HERO])
        return [int(not states[i] & 0x28) for i in (MOVE_HERO, NEXT_HERO)]

    def quest_log_lit(self):
        """Whether the Quest Log's button is enabled as shown, 0 or 1 (its item's bit 0x20 clear)."""
        return int(self.item_states([QUEST_LOG])[QUEST_LOG] & 0x20 == 0)

    def item_states(self, ids):
        """The states (u16 +0x16) of the adventure dialog's items `ids` (the manager's +0x44),
        by id (E24 M3 T2a; since T6a2b the Quest Log's)."""
        dialog = self.manager_field(ADVENTURE_DIALOG)
        states, item, seen = {}, self.u32(dialog + FIRST_ITEM), set()
        while item and item not in seen and len(seen) < 512 and len(states) < len(ids):
            seen.add(item)
            raw = self.read(item, ITEM_STATE + 2)
            ident = struct.unpack_from("<H", raw, ITEM_ID)[0]
            if ident in ids:
                states[ident] = struct.unpack_from("<H", raw, ITEM_STATE)[0]
            item = struct.unpack_from("<I", raw, NEXT_ITEM)[0]
        return states

    def cursor(self):
        """The cursor (E24 M2 T1a2): its type (0 `crdeflt.DEF`, 1 `cradvntr.DEF`, ...), its
        frame (the edge scroll's 32 to 39 on the map, design §3.4) and the point it is drawn at
        (the mouse's at the last poll, its x even: design §9.10 of E17)."""
        pointer = self.u32(MOUSE_MANAGER)
        return [self.i32(pointer + CURSOR_TYPE), self.i32(pointer + CURSOR_FRAME),
                self.i32(pointer + CURSOR_X), self.i32(pointer + CURSOR_Y)]

    def map_objects(self):
        """The map's objects in its order (E24 M1 T4a): [(x, y, level, template, phase)] from
        their 12-byte records (the anchor, the template's index, the animation phase)."""
        begin, end = struct.unpack("<II", self.read(self.manager_field(MANAGER_MAP) + MAP_OBJECTS, 8))
        count = (end - begin) // OBJECT_RECORD
        raw = self.read(begin, OBJECT_RECORD * count) if count else b""
        return [(raw[i + 4], raw[i + 5], raw[i + 6]) + struct.unpack_from("<HB", raw, i + 8)
                for i in range(0, len(raw), OBJECT_RECORD)]

    def write_frame_steps(self, steps=0):
        """The objects' frame steps (adventure manager +0x100; E24 M2 T1b: `frames` sets them at
        a sequence's 0, the load's count depends on its real time)."""
        self.write_u32(self.u32(ADVENTURE_MANAGER_POINTER) + FRAME_STEPS, steps)

    def write_phases(self, phase=0):
        """Every map object's animation phase (its record's u8 +0xA; E24 M2 T1b: `frames` fixes
        them, the load's are random, design §1.6)."""
        begin, end = struct.unpack("<II", self.read(self.manager_field(MANAGER_MAP) + MAP_OBJECTS, 8))
        for record in range(begin, end, OBJECT_RECORD):
            self.write_bytes(record + 0xA, bytes([phase]))

    def map_templates(self):
        """The map's object templates in memory (E24 M1 T4b): [(DEF, class, subclass)] in order,
        the map's own and then the copies a new game made for its random objects."""
        begin, end = struct.unpack("<II", self.read(self.manager_field(MANAGER_MAP) + MAP_TEMPLATES, 8))
        out = []
        for record in range(begin, end, TEMPLATE_RECORD):
            chars, length = struct.unpack("<II", self.read(record + 4, 8))
            name = self.read(chars, length).decode("cp1252") if length else ""
            out.append((name,) + struct.unpack("<II", self.read(record + TEMPLATE_CLASS, 8)))
        return out

    def template_bytes(self):
        """The map's object templates' records as one byte string (E24 M1 T5b1; E08 T57)."""
        begin, end = struct.unpack("<II", self.read(self.manager_field(MANAGER_MAP)
                                                    + MAP_TEMPLATES, 8))
        return self.read(begin, end - begin) if end > begin else b""

    def object_at(self, x, y, z=0):
        """The object anchored at (x, y, z), read on its entrance tile (E08 T57, batch E7: an
        object's word lives on the tile it is visited from, object_entrance_tile 0x4FEC30, the
        anchor's for a one-tile object, a University's one left of it): its class, subclass,
        word and that tile; without an object anchored there, the tile's own. A class of 0 is
        none (a pickup taken, an emptied event: the tile's object cleared)."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        at = (x, y)
        for ox, oy, oz, template, _ in self.map_objects():
            if (ox, oy, oz) == (x, y, z):
                at = entrance_cell(self.template_bytes(), side, x, y, template) or at
                break
        found = self.tile(*at, z)
        found["tile"] = [at[0], at[1], z]
        return found

    def messages(self):
        """The signs' and Ocean Bottles' message records (E08 T68b; game +0x4E37C): [(has text,
        text)] by the object's word, the text as the map gave it (cp1252)."""
        begin, end = struct.unpack("<II", self.read(self.game() + MESSAGES, 8))
        out = []
        for at in range(begin, end - MESSAGE_RECORD + 1, MESSAGE_RECORD):
            raw = self.read(at, MESSAGE_RECORD)
            pointer, length = struct.unpack_from("<Ii", raw, MESSAGE_TEXT)
            text = self.read(pointer, length).decode("cp1252", errors="replace") \
                if pointer and 0 < length < 4096 else ""
            out.append((bool(raw[0]), text))
        return out

    def whirlpools(self):
        """The Whirlpools' list in its order (E08 T100b, batch E11b; WHIRLPOOLS): [(x, y,
        level)], every Whirlpool's visitable tiles but one whose class is a boat's (survey
        E08-teleporters.md §3.1)."""
        begin, end = struct.unpack("<II", self.read(self.game() + WHIRLPOOLS, 8))
        if not 0 <= end - begin <= 4 * 4096 or (end - begin) % 4:
            raise RuntimeError(f"the Whirlpools' list: begin {begin:#x}, end {end:#x}")
        raw = self.read(begin, end - begin) if end > begin else b""
        return [unpack(w) for w in struct.unpack(f"<{len(raw) // 4}I", raw)]

    def universities(self):
        """The game's Universities (E08 T57; game +0x4E3CC): each one's four skill ids, in the
        order a new game set them up (university_setup 0x4C06F0)."""
        begin, end = struct.unpack("<II", self.read(self.game() + UNIVERSITIES, 8))
        count = (end - begin) // UNIVERSITY_SIZE
        raw = self.read(begin, UNIVERSITY_SIZE * count) if count > 0 else b""
        return [list(struct.unpack_from("<4i", raw, UNIVERSITY_SIZE * i)) for i in range(count)]

    def dialog_pictures(self):
        """The topmost dialog's pictures with their captions (E08 T57: a message box's rewards, a
        choice's two sides): [{def, frame, text, box, choice}] in item order, the box's frame
        pieces left out; `choice` the id of the choice frame around the picture (0x7809 the
        left, 0x780A the right), None outside one."""
        items = self.dialog_items()
        frames = [i for i in items if i["vtable"] == CHOICE_VTABLE and i["id"] >= CHOICE_FIRST]
        texts = [i for i in items if i["vtable"] == TEXT_VTABLE and i["text"] is not None]
        out = []
        for item in items:
            if item["vtable"] != PICTURE_VTABLE or not item["def"]:
                continue
            name = self.c_string(item["def"] + DEF_NAME, 13).lower()
            if name in FRAME_DEFS:
                continue
            x, y, width, height = item["box"]
            caption = next((t["text"] for t in texts if abs(t["box"][1] - (y + height)) <= 4
                            and t["box"][0] < x + width and x < t["box"][0] + t["box"][2]), "")
            choice = next((f["id"] for f in frames if f["box"][0] <= x + width // 2
                           < f["box"][0] + f["box"][2] and f["box"][1] <= y + height // 2
                           < f["box"][1] + f["box"][3]), None)
            out.append({"def": name, "frame": item["frame"], "text": caption, "box": item["box"],
                        "choice": choice, "at": item["at"]})
        return out

    def map_owners(self):
        """Every map object's owner as the view passes find it (E24 M1 T5b1, design §2.9), in the
        map's order: -1 none. tile_object_owner 0x40FD20 of the tile object_entrance_tile
        0x4FEC30 gives (the template's first visitable cell on the map, by row from the anchor's
        upwards, each row from the anchor's column leftwards; tile (0, 0) of the surface without
        one): its class and word, a hero's the object under it (the hero record's +0xC, +0x14),
        then the owner of the dwellings 17 and 20 (game +0x4E39C, 0x5C bytes, +0x57), a garrison
        33 (+0x4E3AC, 0x40 bytes), a lighthouse 42 or a mine 53 (+0x4E38C, 0x40 bytes), a town 77
        or 98 (+0x21614, 0x168 bytes, +0x1), a shipyard 87 (the word's low byte); -1 for every
        other class."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        tiles = self.u32(game + TILES)
        templates = self.template_bytes()

        def entrance(x, y, template):
            return entrance_cell(templates, side, x, y, template)

        def vector(offset, size, index, field, signed=True):
            first = self.u32(game + offset)
            value = self.read(first + size * index + field, 1)[0]
            return value - 256 * (signed and value > 127)

        out = []
        for x, y, z, template, _ in self.map_objects():
            at = entrance(x, y, template)
            tx, ty, tz = (at[0], at[1], z) if at else (0, 0, 0)
            raw = self.read(tiles + TILE_SIZE * ((tz * side + ty) * side + tx), TILE_SIZE)
            word, = struct.unpack_from("<i", raw, 0)
            kind, = struct.unpack_from("<i", raw, 0x1E)
            if kind == HERO_OBJECT:
                hero = self.read(game + HEROES + HERO_SIZE * word, HERO_SIZE)
                kind, word = struct.unpack_from("<i", hero, 0xC)[0], struct.unpack_from("<i", hero, 0x14)[0]
            if kind in (17, 20):
                owner = vector(0x4E39C, 0x5C, word, 0x57)
            elif kind == 33:
                owner = vector(0x4E3AC, 0x40, word, 0)
            elif kind in (42, 53):
                owner = vector(0x4E38C, 0x40, word, 0)
            elif kind in (77, 98):
                owner = vector(0x21614, 0x168, word, 1)
            elif kind == 87:
                owner = (word & 0xFF) - 256 * (word & 0x80 != 0)
            else:
                owner = -1
            out.append(owner)
        return out

    def node_cost(self, x, y, z=0):
        """The adventure pathfinder's kind-0 node of a tile (0x699284 +0x24, 30 bytes at ((y +
        2 z h) w + x); E24 M3 T6a1): the movement points the path there costs (+0x18), None when
        not reached (+4 bit 0)."""
        side = self.i32(self.game() + MAP_SIDE)
        nodes = self.u32(self.u32(PATHFINDER_POINTER) + 0x24)
        if not nodes:
            # No run yet (the pathfinder allocates its nodes at its first).
            return None
        raw = self.read(nodes + 30 * ((y + 2 * z * side) * side + x), 30)
        return struct.unpack_from("<H", raw, 0x18)[0] if raw[4] & 1 else None

    def hover(self, colour, hotraits, town_names, z=0, reach=None):
        """The game's facts the mouse-over reads (E24 M3 T6a1; design §4.10), as `render
        --live`'s `[hover]` takes them, for the viewing player `colour` and the view's level `z`:
        per map object the word of its entrance tile (with a hero or boat standing there, the word
        under it: their records' +0x14; -1 without an entrance on the map) and whether it holds
        an army that defends it (a town 98: `town_defended` 0x5BDFE0, a garrison 33: its army);
        the game's towns by index [name record of TownName.txt, type]; per hero of `map_heroes(z)`
        its record index and whether its name is its own (not its type's); the player's heroes in
        its list's order [index, class, own name] and its towns' indices; the teams; the tiles a
        monster guards (the vision words' bit 8, rows per level); `reach`, the selected hero's
        costs of the tiles the pointer looked at ({(x, y): cost}: the pathfinder stops once its
        destination is reached, so each tile's cost is the run's for it, `h3map.look_over_view`),
        and its day points (+0x49), since E24 M5 T9c1 its `standing` (the Library's test: its
        level plus twice its Diplomacy's; left out without a hero). `hotraits` and `town_names`:
        the hero types' names and TownName.txt's, in order (the harness keeps the records'
        numbers, never the text)."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        tiles = self.u32(game + TILES)
        templates = self.template_bytes()
        classes = self.map_templates()

        def tile(x, y, level):
            return self.read(tiles + TILE_SIZE * ((level * side + y) * side + x), TILE_SIZE)

        def has_creatures(address):
            return any(t != -1 for t in struct.unpack("<7i", self.read(address, 28)))

        def hero_record(index):
            return game + HEROES + HERO_SIZE * index

        def own_name(index):
            name = self.read(hero_record(index) + 0x23, 13).split(b"\0")[0].decode("latin-1")
            return int(index >= len(hotraits) or hotraits[index] != name)

        begin, end = struct.unpack("<II", self.read(game + TOWNS, 8))
        town_records = [begin + TOWN_SIZE * i for i in range((end - begin) // TOWN_SIZE)]
        words, armed, marks, subclasses = [], [], {}, {}
        for x, y, level, template, _ in self.map_objects():
            at = entrance_cell(templates, side, x, y, template)
            if at is None:
                words.append(-1)
                armed.append(0)
                continue
            raw = tile(at[0], at[1], level)
            word, = struct.unpack_from("<I", raw, 0)
            kind, = struct.unpack_from("<i", raw, 0x1E)
            if kind == HERO_OBJECT:
                word, = struct.unpack("<I", self.read(hero_record(word) + 0x14, 4))
            elif kind == BOAT_OBJECT:
                first = self.u32(game + BOATS)
                word, = struct.unpack("<I", self.read(first + BOAT_RECORD * word + 0x14, 4))
            words.append(word if word != 0xFFFFFFFF else -1)
            cls = classes[template][1]
            marks[len(words) - 1] = (cls, word)
            subclasses[len(words) - 1] = classes[template][2]
            defended = False
            if cls == 98 and word < len(town_records):
                town = town_records[word]
                # town_defended 0x5BDFE0: a visiting hero defends it, else the garrison hero's
                # army, else the town's own (F5-8: the names were swapped).
                visiting = self.i32(town + TOWN_VISITING_HERO)
                garrison = self.i32(town + TOWN_GARRISON_HERO)
                defended = (visiting >= 0 or (has_creatures(hero_record(garrison) + ARMY)
                                              if garrison >= 0
                                              else has_creatures(town + TOWN_ARMY)))
            elif cls == 33:
                first = self.u32(game + 0x4E3AC)
                defended = has_creatures(first + 0x40 * word + 4)
            armed.append(int(defended))
        towns = []
        for record in town_records:
            name = self.c_string(self.u32(record + TOWN_NAME), 64)
            # A town named by its map (`shipped-good-witch`'s) has no record of TownName.txt: 65535,
            # no record (E24 M3 T7a, *provisional*); since E24 M4 T3b2 the viewer reads that name
            # from the map (the game's towns are the map's in its order).
            towns.append([town_names.index(name) if name in town_names else 0xFFFF,
                          struct.unpack("<b", self.read(record + TOWN_FACTION, 1))[0]])
        hero_ids = [[index, own_name(index)]
                    for (_, _), (kind, index) in sorted(self.standing(z).items(),
                                                        key=lambda t: t[0][::-1])
                    if kind == "hero"]
        player = self.read(game + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        count = struct.unpack_from("<b", player, 0x1)[0]
        listed = struct.unpack_from(f"<{count}i", player, 0x8)
        hero_list = [[i, self.i32(hero_record(i) + HERO_CLASS_FIELD), own_name(i)] for i in listed]
        towns_count = struct.unpack_from("<b", player, PLAYER_TOWNS)[0]
        town_list = list(struct.unpack_from(f"<{towns_count}b", player, PLAYER_TOWN_LIST))
        teams = list(struct.unpack("<8b", self.read(game + TEAMS, 8)))
        levels = 1 + (self.read(game + TWO_LEVELS, 1)[0] != 0)
        words_all = struct.unpack(f"<{side * side * levels}H",
                                  self.read(self.u32(TILE_VISION_POINTER), 2 * side * side * levels))
        guarded = ["".join("1" if words_all[(lv * side + y) * side + x] & 0x100 else "0"
                           for x in range(side))
                   for lv in range(levels) for y in range(side)]
        selected = struct.unpack_from("<i", player, 0x4)[0]
        day_points = self.i32(hero_record(selected) + 0x49) if selected >= 0 else 0
        # The Library of Enlightenment's test (E24 M5 T9c1, `visit_library_of_enlightenment`
        # 0x4A32D7): the selected hero's level (u16 +0x55) plus twice its Diplomacy's (+0xCD).
        standing = ({"standing": struct.unpack("<H", self.read(hero_record(selected) + HERO_LEVEL,
                                                              2))[0]
                     + 2 * self.read(hero_record(selected) + DIPLOMACY, 1)[0]}
                    if selected >= 0 else {})
        reach = [[x, y, cost] for (x, y), cost in sorted((reach or {}).items())]
        state = self.visit_state(colour)
        visits = [self.visit(*marks[i], state) if i in marks else [0, -1]
                  for i in range(len(words))]
        # A Keymaster's Tent's mark (E24 M3 T6a2b): the viewer's bit of its colour's.
        for i, (cls, _) in marks.items():
            if cls == 10:
                colour_bits = self.read(game + KEYMASTERS + subclasses[i] % 8, 1)[0]
                visits[i] = [0, int(0 <= colour < 8 and colour_bits >> colour & 1)]
        refused = self.refused(marks, state["hero"], subclasses, state["current"])
        return {"words": words, "armed": armed, "towns": towns, "hero_ids": hero_ids,
                "hero_list": hero_list, "town_list": town_list, "teams": teams,
                "guarded": guarded, "reach": reach, "day_points": day_points, "visits": visits,
                **standing, **({"refused": refused} if refused else {}),
                **({"full_backpack": 1} if state["hero"] is not None
                   and state["hero"][BACKPACK_COUNT] >= BACKPACK_SLOTS else {}),
                **self.contents(marks, state, own_name)}

    def refused(self, marks, hero, subclasses, current):
        """The Shrines and Witch Huts of `marks` ({object: (class, word)}) that refuse the selected
        hero (its record `hero`, none without one) for more than knowing what they teach, and the
        Cartographers whose kind (`subclasses`' by object) the player `current` bought, as
        `[[object, reason], ...]` (E24 L1, `REFUSED_BOOK` and the others): the original's tests in
        its order, after the known one."""
        refused = []
        if hero is None:
            return refused
        worn = [struct.unpack_from("<i", hero, WORN + 8 * k)[0] for k in range(WORN_SLOTS)]
        for i, (cls, word) in sorted(marks.items()):
            if cls in (88, 89, 90):
                spell = word >> 13 & 0x3FF
                if spell >= SPELL_COUNT or hero[LEARNED_SPELLS + spell]:
                    continue
                level = self.i32(self.u32(SPELL_TABLE) + SPELL_RECORD * spell + SPELL_LEVEL)
                if 0 not in worn:
                    refused.append([i, REFUSED_BOOK])
                elif level > struct.unpack_from("<b", hero, SECONDARY + WISDOM)[0] + 2:
                    refused.append([i, REFUSED_WISDOM])
            elif cls == 113 and struct.unpack_from("<i", hero, SKILLS_KNOWN)[0] >= SKILLS_MOST:
                refused.append([i, REFUSED_SKILLS])
            elif (cls == CARTOGRAPHER and subclasses[i] in range(MAPS_KINDS) and 0 <= current < 8
                  and self.read(self.game() + MAPS_BOUGHT + subclasses[i], 1)[0] >> current & 1):
                refused.append([i, REFUSED_BOUGHT])
        return refused

    def visit_state(self, colour):
        """What the visit marks read for the viewing player `colour` (E24 M3 T6a2a; design
        §4.11): {"viewer", "shown", "current", "kinds", "player", "hero"} (the shown and the
        current player as their low 16 bits read signed, the player's record and the selected
        hero's, None without one)."""
        game = self.game()
        player = self.read(game + PLAYERS + PLAYER_SIZE * colour, PLAYER_SIZE)
        selected = struct.unpack_from("<i", player, 0x4)[0]
        return {"viewer": colour,
                "shown": struct.unpack("<h", self.read(SHOWN_PLAYER, 2))[0],
                "current": struct.unpack("<h", self.read(CURRENT_PLAYER, 2))[0],
                "kinds": self.read(game + KINDS_VISITED, 28), "player": player,
                "hero": (self.read(game + HEROES + HERO_SIZE * selected, HERO_SIZE)
                         if selected >= 0 else None)}

    def visit(self, cls, word, state):
        """[known, mark] of an object of class `cls` whose entrance tile's word is `word` (E24 M3
        T6a2a; design §4.11, `VISIT_RULES`): known 0 or 1, the mark -1 none, 0 not visited, 1
        visited; [0, -1] for a class without visit marks."""
        if cls not in VISIT_RULES:
            return [0, -1]
        kind, rule = VISIT_RULES[cls]

        def bit(n):
            return 0 <= n < 8 and (word >> 5 & 0xFF) >> n & 1

        def u32(raw, offset):
            return struct.unpack_from("<I", raw, offset)[0]

        viewer, hero, player = state["viewer"], state["hero"], state["player"]
        if kind == "word":
            known = bit(state["shown"])
        else:
            known = kind is not None and 0 <= viewer < 8 and state["kinds"][kind] >> viewer & 1
        mark = None
        if rule is None:
            pass
        elif rule[0] in ("flags", "hero", "player", "owner"):
            if hero is not None:
                if rule[0] == "flags":
                    mark = u32(hero, HERO_STATUS) & rule[1] != 0
                elif rule[0] == "hero":
                    mark = u32(hero, rule[1]) >> (word & 0x1F) & 1
                elif rule[0] == "player":
                    mark = (u32(player, rule[1]) >> (word & 0x1F) & 1
                            and (rule[2] is None or not word >> rule[2] & 1))
                else:
                    mark = bit(struct.unpack_from("<b", hero, 0x22)[0])
        elif rule[0] == "garden":
            mark = u32(player, 0xB8) >> (word & 0x1F) & 1 and not word >> 10 & 1
        elif rule[0] == "obelisk":
            raw = struct.unpack("<b", self.read(self.game() + OBELISKS_VISITED + word, 1))[0]
            mark = 0 <= viewer < 8 and raw >> viewer & 1
        elif rule[0] == "current":
            mark = bit(state["current"])
        elif bit(state["current"]):
            mark = word & rule[1] == 0
        return [int(bool(known)), -1 if mark is None else int(bool(mark))]

    def contents(self, marks, state, own_name):
        """The contents' lists of `[hover]` (E24 M3 T6a2b; design §4.12, the viewer's
        `hover::contents::Written`) of the objects `marks` gives ({object: (class, word)} of
        their entrance tiles), for the players of `state` (`visit_state`): the viewing one a Seer's
        Hut's visit reads, the shown one a bank's and a Quest Guard's, the current one a
        Shrine's, a Tree's and a Witch Hut's; the selected hero's spells, skills and Trees.
        `own_name(index)`: 1 when a hero's name is the map's own."""
        game = self.game()
        hero = state["hero"]
        out = {"mines": [], "banks": [], "shrines": [], "trees": [], "witch_huts": [],
               "quests": []}

        def bit(word, player):
            return int(0 <= player < 8 and word >> 5 + player & 1)

        def army(at):
            raw = struct.unpack("<14i", self.read(at, 56))
            return [[t, c] for t, c in zip(raw[:7], raw[7:]) if t != -1]

        def known(kind):
            current = state["current"]
            return int(0 <= current < 8 and state["kinds"][kind] >> current & 1)

        current = state["current"]
        for i, (cls, word) in sorted(marks.items()):
            if cls == 53:
                record = self.u32(game + MINES) + MINE_SIZE * word
                out["mines"].append([i, self.read(record + 1, 1)[0], army(record + 4)])
            elif cls in BANK_CLASSES:
                record = self.u32(game + BANKS) + BANK_SIZE * (word >> 13 & 0xFFF)
                out["banks"].append([i, bit(word, state["shown"]),
                                     [] if word & BANK_LOOTED else army(record)])
            elif cls in (88, 89, 90):
                spell = signed(word, 13, 10) if bit(word, current) else -1
                learned = int(hero is not None and 0 <= spell < 70
                              and hero[HERO_SPELLS + spell] != 0)
                out["shrines"].append([i, known(SHRINE_KIND + cls - 88), spell, learned])
            elif cls == 102:
                price = signed(word, 13, 3) if bit(word, current) else -1
                mark = (-1 if hero is None
                        else struct.unpack_from("<I", hero, HERO_TREES)[0] >> (word & 0x1F) & 1)
                out["trees"].append([i, known(TREE_KIND), price, mark])
            elif cls == 113:
                if word & 0xFE000 == 0xFE000:
                    out["witch_huts"].append([i, 0, -1, 0])
                    continue
                skill = signed(word, 13, 7) if bit(word, current) else -1
                learned = int(hero is not None and 0 <= skill < 28
                              and hero[SECONDARY + skill] != 0)
                out["witch_huts"].append([i, known(WITCH_KIND), skill, learned])
            elif cls in (83, 215):
                vector, size = QUEST_VECTORS[0 if cls == 83 else 1]
                record = self.read(self.u32(game + vector) + size * word, size)
                quest, visitors = struct.unpack_from("<IB", record, 0)
                player = state["viewer"] if cls == 83 else state["shown"]
                row = [i, int(0 <= player < 8 and visitors >> player & 1),
                       record[0x11] if cls == 83 else 0]
                out["quests"].append(row + (self.quest(quest, own_name) if quest
                                            else [0, 0, [], []]))
        return out

    def quest(self, address, own_name):
        """[type, variant, values, pairs] of the quest at `address` (E24 M3 T6a2b; design §4.12,
        the viewer's quest row): its type by its vtable, its texts' variant, and what its hint
        names: a level, the four primary skills, a hero [index, own name], a monster's creature,
        the artifacts, a creature quest's [type, count] pairs, the seven resources, a hero to
        be, a colour."""
        raw = self.read(address, 0x60)
        vtable, = struct.unpack_from("<I", raw, 0)
        kind, rest = divmod(vtable - QUEST_VTABLE, QUEST_VTABLE_SIZE)
        if rest or not 1 <= kind <= 9:
            raise RuntimeError(f"a quest at {address:#x} of vtable {vtable:#x}")
        variant, = struct.unpack_from("<i", raw, QUEST_VARIANT)

        def field(offset):
            return struct.unpack_from("<i", raw, offset)[0]

        def vector(offset):
            begin, end = struct.unpack_from("<II", raw, offset)
            count = (end - begin) // 4 if begin and end > begin else 0
            return list(struct.unpack(f"<{count}i", self.read(begin, 4 * count))) if count else []

        values, pairs = [], []
        if kind in (1, 4, 9):
            values = [field(0x48 if kind == 4 else 0x40)]
        elif kind == 2:
            values = list(struct.unpack_from("<4b", raw, 0x40))
        elif kind in (3, 8):
            index = field(0x44 if kind == 3 else 0x40)
            values = [index, own_name(index)]
        elif kind == 5:
            values = vector(0x44)
        elif kind == 6:
            pairs = [list(p) for p in zip(vector(0x54), vector(0x44))]
        else:
            values = list(struct.unpack_from("<7i", raw, 0x40))
        return [kind, variant, values, pairs]

    def quest_checks(self, colour, words):
        """What the selected hero of player `colour` meets of each Seer's Hut's and Quest Guard's
        quest (E24 L9b; E24-design-last.md §9.97), `[[object, met, missing], ...]` for the
        viewer's recordings (play's are the engine's), `words` the objects' entrances' (`hover`'s):
        `met` the type's check (vtable +8) by its reading; `missing` a bit an entry of its list (the lowest the first) that its
        progress text names, 0 without a list."""
        game = self.game()
        hero = self.visit_state(colour)["hero"]
        if hero is None:
            return []
        rows = []
        worn = [struct.unpack_from("<i", hero, WORN + 8 * k)[0] for k in range(WORN_SLOTS)]
        held = worn + [struct.unpack_from("<i", hero, BACKPACK + 8 * k)[0]
                       for k in range(BACKPACK_SLOTS)]
        army = struct.unpack_from("<14i", hero, ARMY)
        money = struct.unpack("<7i", self.read(game + PLAYERS + PLAYER_SIZE * colour + 0x9C, 28))
        templates = self.map_templates()
        for i, (o, word) in enumerate(zip(self.map_objects(), words)):
            cls = templates[o[3]][1]
            if cls not in (83, 215):
                continue
            vector, size = QUEST_VECTORS[0 if cls == 83 else 1]
            address = self.u32(self.u32(game + vector) + size * word)
            if not address:
                continue
            kind, _, values, pairs = self.quest(address, lambda _: 0)
            if kind == 1:
                met = [struct.unpack_from("<H", hero, HERO_LEVEL)[0] >= values[0]]
            elif kind == 2:
                skills = struct.unpack_from("<4b", hero, PRIMARY)
                met = [v <= 0 or s >= v for s, v in zip(skills, values)]
            elif kind == 3:
                met = [self.u32(address + 0x48) >> colour & 1 == 1]
            elif kind == 4:
                met = [self.i32(address + 0x4C) == colour]
            elif kind == 5:
                met = [a in held for a in values]
            elif kind == 6:
                met = [sum(n for t, n in zip(army[:7], army[7:]) if t == c) >= count
                       for c, count in pairs]
            elif kind == 7:
                met = [money[k] >= n for k, n in enumerate(values) if n > 0]
            elif kind == 8:
                met = [struct.unpack_from("<i", hero, HERO_ID)[0] == values[0]]
            else:
                met = [values[0] == colour]
            missing = sum(1 << k for k, m in enumerate(met) if not m) if kind in (2, 5, 6, 7) else 0
            rows.append([i, int(all(met)), missing])
        return rows

    def write_content(self, cls, tile, word, subclass, colour, known, visited, hero, guards,
                      resource=None):
        """Writes a situation's visit of an object of the owners' and contents' hints (E24 M3
        T6a2b; design §4.12) whose entrance word `word` lies at `tile` (the tile's, or the record's
        of a hero or boat standing there: `write_visit`) with `subclass`, for the
        viewing player `colour`, by what `contents` reads inverted: its kind known (a Shrine's, a
        Tree's, a Witch Hut's), visited or not (a Tent's colour bit, a bank's or a Shrine's, Tree's
        or Witch Hut's word bit, a Seer's Hut's or Quest Guard's visitor bit), the selected
        hero's own (`hero`: a Shrine's spell known, a Tree visited, a Witch Hut's skill at basic),
        the guards of a mine or a bank (`guards`, [creature, count] stacks; a bank's not looted);
        since E24 L5 the resource an abandoned mine drew (`resource`: the mine record's +0x1)."""
        game = self.game()
        state = self.visit_state(colour)
        player = game + PLAYERS + PLAYER_SIZE * colour
        selected = self.i32(player + 0x4)
        hero_at = game + HEROES + HERO_SIZE * selected

        def set_bit(address, n, on=True):
            value = self.u32(address)
            self.write_u32(address, value | 1 << n if on else value & ~(1 << n))

        def word_bit(value, p, on):
            return value | 1 << 5 + p if on else value & ~(1 << 5 + p)

        kinds = {102: TREE_KIND, 113: WITCH_KIND, 88: SHRINE_KIND, 89: SHRINE_KIND + 1,
                 90: SHRINE_KIND + 2}
        if known and cls not in kinds:
            raise RuntimeError(f"class {cls} shows no bonus")
        if hero is not None and (cls not in kinds or selected < 0):
            raise RuntimeError(f"class {cls}: no hero's own, or no hero selected")
        if guards is not None and cls != 53 and cls not in BANK_CLASSES:
            raise RuntimeError(f"class {cls} has no guards")
        if resource is not None and cls != 53:
            raise RuntimeError(f"class {cls} gives no resource")
        if known:
            set_bit(game + KINDS_VISITED + kinds[cls], state["current"])
        if cls == 10 and visited is not None:
            set_bit(game + KEYMASTERS + subclass % 8, colour, visited)
        elif cls in BANK_CLASSES:
            if visited is not None:
                word = word_bit(word, state["shown"], visited)
            if guards is not None:
                self.write_army(self.u32(game + BANKS) + BANK_SIZE * (word >> 13 & 0xFFF), guards)
                word &= ~BANK_LOOTED
        elif cls == 53:
            record = self.u32(game + MINES) + MINE_SIZE * word
            if guards is not None:
                self.write_army(record + 4, guards)
            if resource is not None:
                self.write_bytes(record + 1, bytes([resource]))
        elif cls in kinds:
            if visited is not None:
                word = word_bit(word, state["current"], visited)
            if hero is not None and cls == 102:
                set_bit(hero_at + HERO_TREES, word & 0x1F, hero)
            elif hero is not None:
                # In the range `contents` reads (E24 M3 T7b2, F5-3): a Witch Hut's word without
                # its skill (-1) would land on the byte before the hero's skills.
                field = signed(word, 13, 10) if cls != 113 else signed(word, 13, 7)
                if not 0 <= field < (70 if cls != 113 else 28):
                    raise RuntimeError(f"class {cls}: the word names no spell or skill ({field})")
                at = HERO_SPELLS + field if cls != 113 else SECONDARY + field
                self.write_bytes(hero_at + at, bytes([int(hero)]))
        elif cls in (83, 215) and visited is not None:
            vector, size = QUEST_VECTORS[0 if cls == 83 else 1]
            at = self.u32(game + vector) + size * word + 4
            p = state["viewer"] if cls == 83 else state["shown"]
            bits = self.read(at, 1)[0]
            self.write_bytes(at, bytes([bits | 1 << p if visited else bits & ~(1 << p) & 0xFF]))
        self.write_u32(tile, word)

    def write_fields(self, x, y, fields):
        """Writes the fields of `WORD_FIELDS` that `fields` names into the word of the object
        anchored on (x, y) of the surface (E24 M4 T2b1, design §5.4): what the map's load drew,
        a monster's aggression, a chest's gold (its artifact's flag cleared: gold, not an
        artifact), a Tree's price or (E24 M5 T9c2) a Fountain of Fortune's luck, on its first
        entrance tile; refused on another class; since E24 L1 any object's whole `word`."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        templates = self.template_bytes()
        classes = self.map_templates()
        # A hero's and a boat's object is anchored a column right of its tile (34, 8: E24 L1).
        found = [(t, level) for ox, oy, level, t, _ in self.map_objects()
                 if (ox, oy, level) == (x, y, 0) and classes[t][1] not in (8, 34)]
        if len(found) != 1:
            raise RuntimeError(f"no single object anchored on {(x, y)}")
        template, level = found[0]
        cls = classes[template][1]
        at = entrance_cell(templates, side, x, y, template)
        tile = self.u32(game + TILES) + TILE_SIZE * ((level * side + at[1]) * side + at[0])
        word = self.u32(tile)
        for name, value in fields.items():
            want, low, bits = WORD_FIELDS[name]
            if want is not None and cls != want:
                raise RuntimeError(f"`{name}` on the object at {(x, y)} of class {cls}, not {want}")
            if name == "gold":
                value //= 500
                word &= ~(1 << CHEST_ARTIFACT_BIT)
            mask = (1 << bits) - 1
            word = word & ~(mask << low) | (value & mask) << low
        self.write_u32(tile, word)

    def write_visit(self, colour, x, y, known, visited, hero=None, guards=None, resource=None):
        """Writes into the game that the viewing player `colour` knows the bonus of the object
        anchored on (x, y) of the surface (`known`) and that it was visited or not (`visited`,
        None leaves it), by `VISIT_RULES` inverted (E24 M3 T6a2a; design §4.11): its kind's bit
        or its word's, the selected hero's or the player's field, the word's bits (on its first
        entrance tile, the one the hint reads). A visited Water Wheel or Windmill has nothing
        left, one not visited 1 of the mask's lowest bits."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        templates = self.template_bytes()
        classes = self.map_templates()
        found = [(t, level) for ox, oy, level, t, _ in self.map_objects()
                 if (ox, oy, level) == (x, y, 0)]
        if len(found) != 1:
            raise RuntimeError(f"no single object anchored on {(x, y)}")
        template, level = found[0]
        cls = classes[template][1]
        at = entrance_cell(templates, side, x, y, template)
        tile = self.u32(game + TILES) + TILE_SIZE * ((level * side + at[1]) * side + at[0])
        # A hero or boat on the entrance keeps the object's word in its record (+0x14), which
        # `hover` reads; the tile's own word is its index (E24 M3 T7b2, F5-2).
        kind, = struct.unpack("<i", self.read(tile + 0x1E, 4))
        if kind == HERO_OBJECT:
            tile = self.hero_record(self.u32(tile)) + HERO_UNDER_WORD
        elif kind == BOAT_OBJECT:
            tile = self.u32(game + BOATS) + BOAT_RECORD * self.u32(tile) + 0x14
        word = self.u32(tile)
        if cls in CONTENT_CLASSES:
            return self.write_content(cls, tile, word, classes[template][2], colour, known,
                                      visited, hero, guards, resource)
        if cls == CARTOGRAPHER:  # its kind bought by the player (E24 L5b)
            kind = classes[template][2]
            if known or visited is None or kind not in range(MAPS_KINDS):
                raise RuntimeError(f"a Cartographer of kind {kind}: `visited` alone")
            bits = self.read(game + MAPS_BOUGHT + kind, 1)[0]
            bits = bits | 1 << colour if visited else bits & ~(1 << colour)
            return self.write_bytes(game + MAPS_BOUGHT + kind, bytes([bits]))
        if cls not in VISIT_RULES:
            raise RuntimeError(f"the object on {(x, y)} (class {cls}) has no visit marks")
        if hero is not None or guards is not None or resource is not None:
            raise RuntimeError(f"class {cls}: no hero's own, guards or resource")
        kind, rule = VISIT_RULES[cls]
        state = self.visit_state(colour)

        def set_bit(address, n, on=True):
            value = self.u32(address)
            value = value | 1 << n if on else value & ~(1 << n)
            self.write_u32(address, value)

        player = game + PLAYERS + PLAYER_SIZE * colour
        selected = self.i32(player + 0x4)
        hero = game + HEROES + HERO_SIZE * selected
        if known and kind == "word":
            word |= 1 << 5 + state["shown"]
        elif known and kind is not None:
            set_bit(game + KINDS_VISITED + kind, colour)
        elif known:
            raise RuntimeError(f"class {cls} shows no bonus")
        if visited is not None:
            if rule is None:
                raise RuntimeError(f"class {cls} shows no mark")
            if rule[0] in ("flags", "hero", "player", "owner") and selected < 0:
                raise RuntimeError(f"class {cls}'s mark needs a selected hero")
            if rule[0] == "flags":
                status = self.u32(hero + HERO_STATUS)
                low = rule[1] & -rule[1]
                self.write_u32(hero + HERO_STATUS,
                               status | low if visited else status & ~rule[1])
            elif rule[0] == "hero":
                set_bit(hero + rule[1], word & 0x1F, visited)
            elif rule[0] in ("player", "garden"):
                offset, clear = (rule[1], rule[2]) if rule[0] == "player" else (0xB8, 10)
                set_bit(player + offset, word & 0x1F, visited)
                if clear is not None:
                    word &= ~(1 << clear)
            elif rule[0] == "owner":
                owner = struct.unpack("<b", self.read(hero + 0x22, 1))[0]
                word = word | 1 << 5 + owner if visited else word & ~(1 << 5 + owner)
            elif rule[0] == "obelisk":
                set_bit(game + OBELISKS_VISITED + word, colour, visited)
            elif rule[0] == "current":
                n = 5 + state["current"]
                word = word | 1 << n if visited else word & ~(1 << n)
            else:
                word |= 1 << 5 + state["current"]
                low = rule[1] & -rule[1]
                word = word & ~rule[1] if visited else (word & ~rule[1]) | low
        self.write_u32(tile, word)

    def write_bytes(self, address, data):
        """Writes `data` into the game (E24 M1 T5a: a hero's or boat's facing before a still)."""
        with open(f"/proc/{self.pid}/mem", "r+b", buffering=0) as f:
            f.seek(address)
            f.write(data)

    def boats(self):
        """Every boat record's address and fields (E24 M1 T5a): [{address, tile, used, type,
        facing, colour, hero, aboard}]; since E24 M4 T2d3 its `index` too (a boat created moves
        the records, so a cast's boats are matched by index)."""
        begin, end = struct.unpack("<II", self.read(self.game() + BOATS, 8))
        raw = self.read(begin, end - begin) if end > begin else b""
        out = []
        for i in range(0, len(raw) - BOAT_RECORD + 1, BOAT_RECORD):
            x, y, z = struct.unpack_from("<3h", raw, i)
            kind, facing, colour = struct.unpack_from("<3b", raw, i + 0x1A)
            out.append({"address": begin + i, "index": i // BOAT_RECORD, "tile": [x, y, z],
                        "used": raw[i + 0x18],
                        "type": kind, "facing": facing, "colour": colour,
                        "hero": struct.unpack_from("<i", raw, i + 0x20)[0],
                        "aboard": raw[i + 0x24]})
        return out

    def mines(self):
        """The mines' and Lighthouses' records in the game's order (E08 T79a, batch E9a): [{index,
        owner, resource, abandoned, guards: [[creature, count]] by slot (an empty slot [-1, 0]),
        entrance: [x, y, level]}]."""
        begin, end = struct.unpack("<II", self.read(self.game() + MINES, 8))
        raw = self.read(begin, end - begin) if end > begin else b""
        out = []
        for i in range(0, len(raw) - MINE_RECORD + 1, MINE_RECORD):
            types = struct.unpack_from("<7i", raw, i + MINE_GUARDS)
            counts = struct.unpack_from("<7i", raw, i + MINE_GUARDS + 28)
            owner, resource = struct.unpack_from("<2b", raw, i)
            out.append({"index": i // MINE_RECORD, "owner": owner, "resource": resource,
                        "abandoned": raw[i + 2], "guards": [[t, c] for t, c in zip(types, counts)],
                        "entrance": list(raw[i + MINE_ENTRANCE:i + MINE_ENTRANCE + 3])})
        return out

    def garrisons(self):
        """The garrisons' records in the game's order (E08 T110, batch E12a; game +0x4E3AC):
        [{index, owner, army: [[creature, count]] by slot (an empty slot [-1, 0]), removable,
        entrance: [x, y, level]}]."""
        begin, end = struct.unpack("<II", self.read(self.game() + GARRISONS, 8))
        raw = self.read(begin, end - begin) if end > begin else b""
        out = []
        for i in range(0, len(raw) - GARRISON_RECORD + 1, GARRISON_RECORD):
            types = struct.unpack_from("<7i", raw, i + GARRISON_ARMY)
            counts = struct.unpack_from("<7i", raw, i + GARRISON_ARMY + 28)
            x, y, z = raw[i + GARRISON_ENTRANCE:i + GARRISON_ENTRANCE + 3]
            out.append({"index": i // GARRISON_RECORD, "owner": struct.unpack_from("<b", raw, i)[0],
                        "army": [[t, c] for t, c in zip(types, counts)],
                        "removable": raw[i + GARRISON_REMOVABLE], "entrance": [x, y, z & 0xF]})
        return out

    def battle_hero(self, side):
        """A battle side's hero (E08 T110): its index in the game's heroes, None for none."""
        manager = self.manager()
        pointer = self.u32(manager + HERO_POINTERS + 4 * side) if manager else 0
        if not pointer:
            return None
        return (pointer - self.game() - HEROES) // HERO_SIZE

    def dwellings(self):
        """The dwellings' records in the game's order (E08 T90, batches E10a, E10b; game +0x4E39C):
        [{index, class, subclass, creatures: [4 types], counts: [4], guards: [[creature, count]] by
        slot (an empty slot [-1, 0]), entrance: [x, y, level], owner (-1 none)}]."""
        begin, end = struct.unpack("<II", self.read(self.game() + DWELLINGS, 8))
        raw = self.read(begin, end - begin) if end > begin else b""
        out = []
        for i in range(0, len(raw) - DWELLING_RECORD + 1, DWELLING_RECORD):
            guards = i + DWELLING_GUARDS
            types = struct.unpack_from("<7i", raw, guards)
            counts = struct.unpack_from("<7i", raw, guards + 28)
            out.append({"index": i // DWELLING_RECORD, "class": raw[i], "subclass": raw[i + 1],
                        "creatures": list(struct.unpack_from("<4i", raw, i + 4)),
                        "counts": list(struct.unpack_from("<4h", raw, i + 0x14)),
                        "guards": [[t, c] for t, c in zip(types, counts)],
                        "entrance": list(raw[i + DWELLING_ENTRANCE:i + DWELLING_ENTRANCE + 3]),
                        "owner": struct.unpack_from("<b", raw, i + DWELLING_OWNER)[0]})
        return out

    def dwelling_at(self, x, y, z=0):
        """The dwelling record whose entrance is (x, y, z) (found by the entrance, never by the
        tile's word: a hero standing there hides it), None for none."""
        found = [d for d in self.dwellings() if d["entrance"] == [x, y, z]]
        return found[0] if found else None

    def teams(self):
        """The players' team bytes by colour (E08 T90; game +0x1F879, eight i8)."""
        return list(struct.unpack("<8b", self.read(self.game() + TEAMS, 8)))

    def access(self, x, y, z=0):
        """A tile's access byte and the two bits batch E10a reads (E08 T90, E10-7; tile +0xD):
        {byte, blocked (0x01: cannot be entered), visitable (0x10: an object's entrance)}."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        byte = self.read(self.u32(game + TILES) + TILE_SIZE * ((z * side + y) * side + x)
                         + ACCESS, 1)[0]
        return {"byte": byte, "blocked": bool(byte & BLOCKED), "visitable": bool(byte & ENTRANCE)}

    def objects(self):
        """The map's objects with their template's class and subclass (E08 T90, E10-7; the object
        records `map_objects` gives, the templates `map_templates`, which also hold the copies a
        new game made for its random objects): [{anchor: [x, y, z], template, picture, class,
        subclass}] in the map's order."""
        templates = self.map_templates()
        out = []
        for x, y, z, template, _ in self.map_objects():
            picture, kind, sub = templates[template] if template < len(templates) else ("", -1, -1)
            out.append({"anchor": [x, y, z], "template": template, "picture": picture,
                        "class": kind, "subclass": sub})
        return out

    def tile_draw_list(self, x, y, z=0):
        """E09 T75 (batch TWN-8c): a tile's draw list (map_item +0x12 to +0x16; decode_draw_list),
        bottom to top; at most DRAW_LIMIT entries read (a list longer than that is not a tile's)."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        if not (0 <= x < side and 0 <= y < side and 0 <= z < self.levels()):
            raise ValueError(f"tile {(x, y, z)} is outside the map")
        tile = self.u32(game + TILES) + TILE_SIZE * ((z * side + y) * side + x)
        begin, end = struct.unpack("<II", self.read(tile + TILE_DRAW_LIST, 8))
        if end < begin or (end - begin) > DRAW_ENTRY * DRAW_LIMIT:
            raise RuntimeError(f"tile {(x, y, z)}: a draw list from {begin:#x} to {end:#x}")
        return decode_draw_list(self.read(begin, end - begin) if end > begin else b"")

    def tile_objects(self, x, y, z=0):
        """E09 T75 (batch TWN-8c): the objects a tile's draw list holds, bottom to top (the Hole a
        dig places, class 124; the Grail object, 36): [{object, anchor, cell (dx, dy), layer,
        picture (the template's DEF), class, subclass}] (`objects`' fields by the entry's index)."""
        objects = self.objects()
        out = []
        for entry in self.tile_draw_list(x, y, z):
            found = objects[entry["object"]] if entry["object"] < len(objects) else {
                "anchor": None, "picture": "", "class": -1, "subclass": -1}
            out.append({"object": entry["object"], "anchor": found["anchor"],
                        "cell": (entry["dx"], entry["dy"]), "layer": entry["layer"],
                        "picture": found["picture"], "class": found["class"],
                        "subclass": found["subclass"]})
        return out

    def camp(self, x, y, z=0):
        """A Refugee Camp's two words on its entrance tile (E08 T90, E10-9; visit_refugee_camp
        0x4A4600: the tile's word +0x0 the count, its subclass +0x22 the creature): {tile, word,
        creature}. The tile is the entrance (`object_at` of the anchor), the tile itself when no
        object is anchored there."""
        found = self.object_at(x, y, z)
        return {"tile": found["tile"], "word": found["word"], "creature": found["subclass"]}

    def write_camp(self, x, y, z=0, creature=0, count=0):
        """Writes a Refugee Camp's creature and count (E24 M6 T2b: the engine's, drawn at the
        map's start) on the entrance tile of the object anchored at (x, y, z), as `camp` reads
        them: the tile's word (the count) and its subclass (+0x22, the creature)."""
        tile = self.object_at(x, y, z)["tile"]
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        at = self.u32(game + TILES) + TILE_SIZE * ((tile[2] * side + tile[1]) * side + tile[0])
        self.write_u32(at, count)
        self.write_bytes(at + 0x22, struct.pack("<h", creature))

    def write_university(self, x, y, z=0, skills=()):
        """Writes a University's four skills (E24 M6 T6b: the engine's, drawn at the map's start)
        for the object anchored at (x, y, z): its entrance tile's word's bits 13 to 24 index the
        game's universities (UNIVERSITIES, UNIVERSITY_SIZE bytes each), as `university_skills`
        0x405E10 reads them."""
        tile = self.object_at(x, y, z)["tile"]
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        at = self.u32(game + TILES) + TILE_SIZE * ((tile[2] * side + tile[1]) * side + tile[0])
        index = (self.u32(at) >> 13) & 0xFFF
        self.write_bytes(self.u32(game + UNIVERSITIES) + UNIVERSITY_SIZE * index,
                         struct.pack("<4i", *skills))

    def recruit_manager(self, dialog):
        """The hire dialog's manager object (the vtable 0x640C70) for the topmost dialog at
        `dialog` (E08 T90): the address 0x80 after it when that holds the vtable (observed),
        else the one hit of a scan of the writable memory below 2 GB for the vtable whose
        selected type (+0x50) is one of its four types (+0x5C); None if none."""
        guess = dialog + RECRUIT_NEXT
        if self.u32(guess) == RECRUIT_VTABLE:
            return guess
        needle = struct.pack("<I", RECRUIT_VTABLE)
        for line in open(f"/proc/{self.pid}/maps"):
            parts = line.split()
            if len(parts) < 2 or not parts[1].startswith("rw"):
                continue
            begin, end = (int(x, 16) for x in parts[0].split("-"))
            if end > 0x80000000 or end - begin > 0x20000000:
                continue
            try:
                raw = self.read(begin, end - begin)
            except OSError:
                continue
            at = raw.find(needle)
            while at >= 0:
                if at % 4 == 0 and begin + at + 0xC0 <= end:
                    kind, = struct.unpack_from("<i", raw, at + 0x50)
                    if kind in struct.unpack_from("<4i", raw, at + 0x5C):
                        return begin + at
                at = raw.find(needle, at + 1)
        return None

    def recruit_dialog(self):
        """The hire dialog when it is the topmost dialog (E08 T90; None otherwise): {at, manager,
        ally (+0x4C), type (+0x50), index (+0x58), types (+0x5C), counts (read through the
        pointers at +0x6C), gold_cost, resource (-1 none), resource_cost, most (+0xAC), amount
        (+0xB8), enabled: {max, recruit, close, slider: whether the item exists and its state has neither
        bit 8 nor 0x20; the Max and Recruit of an amount of 0 read disabled}, slider: its item's
        id (None), items: [{id, vtable, state, box}] (every item), available (since E08 T129b:
        the Available count the dialog shows, item 521)}."""
        shown = self.dialog()
        if not shown or shown["vtable"] != RECRUIT_DIALOG:
            return None
        manager = self.recruit_manager(shown["at"])
        if manager is None:
            return None
        raw = self.read(manager, RECRUIT_MAX + 0x10)
        pointers = struct.unpack_from("<4I", raw, 0x6C)
        counts = [struct.unpack("<h", self.read(p, 2))[0] if p else 0 for p in pointers]
        shown_items = self.dialog_items()
        items = [{"id": i["id"], "vtable": i["vtable"], "state": i["state"], "box": i["box"]}
                 for i in shown_items]
        # E08 T129b (batch E14's War Machine Factory): the Available count the dialog shows for
        # the creature selected (text item 521, observed), None without it.
        available = next((i["text"] for i in shown_items if i["id"] == RECRUIT_AVAILABLE), None)
        enabled = {name: any(i["id"] == k for i in items)
                   and not any(i["id"] == k and i["state"] & DISABLED for i in items)
                   for name, k in RECRUIT_BUTTONS.items()}
        slider = [i for i in items if i["vtable"] == SLIDER_VTABLE]
        enabled["slider"] = bool(slider) and not slider[0]["state"] & DISABLED
        return {"at": shown["at"], "manager": manager, "ally": raw[0x4C],
                "type": struct.unpack_from("<i", raw, 0x50)[0],
                "index": struct.unpack_from("<i", raw, 0x58)[0],
                "types": list(struct.unpack_from("<4i", raw, 0x5C)), "counts": counts,
                "gold_cost": struct.unpack_from("<i", raw, 0x84)[0],
                "resource": struct.unpack_from("<i", raw, 0x88)[0],
                "resource_cost": struct.unpack_from("<i", raw, 0x8C)[0],
                "most": struct.unpack_from("<i", raw, RECRUIT_MAX)[0],
                "amount": struct.unpack_from("<i", raw, 0xB8)[0],
                "enabled": enabled, "slider": slider[0]["id"] if slider else None,
                "slider_state": slider[0]["state"] if slider else None, "items": items,
                "available": int(available) if available and available.isdigit() else None}

    def status_bar(self):
        """The adventure screen's status bar text (E08 T90, E10-10): the text of the adventure
        dialog's item 200 when it holds one, else None; and the message buffer's (0x6973D8, a
        pointer to the characters the hint was formatted into): {bar, buffer}."""
        dialog = self.manager_field(ADVENTURE_DIALOG)
        bar, item, seen = None, self.u32(dialog + FIRST_ITEM), set()
        while item and item not in seen and len(seen) < 512:
            seen.add(item)
            raw = self.read(item, ITEM_TEXT + 12)
            if struct.unpack_from("<H", raw, ITEM_ID)[0] == STATUS_BAR:
                bar = self.item_text(raw)
                break
            item = struct.unpack_from("<I", raw, NEXT_ITEM)[0]
        try:
            buffer = self.c_string(MESSAGE_BUFFER, 256)
        except OSError:
            buffer = None
        return {"bar": bar, "buffer": buffer}

    def object_name(self, kind):
        """The name of an object class (object_names 0x6A79EC), "" for none or above 231."""
        return self.c_string(self.u32(OBJECT_NAMES + 4 * kind), 128) if 0 <= kind < 232 else ""

    def owned_name(self, colour):
        """A colour's "Owned by" text (player_owned_names 0x6A5898), "" for none."""
        return self.c_string(self.u32(OWNED_NAMES + 4 * colour), 128) if 0 <= colour < 8 else ""

    def tile_word(self, x, y, z=0):
        """A tile's own word, class and subclass (E08 T79a, batch E9a's Shipyard: each of its
        three tiles' words, which `object_at` would read on the entrance) and, when a hero stands
        there (class 34), the hero's index and the class and word of the object under it (its
        record's +0xC, +0x14)."""
        found = self.tile(x, y, z)
        if found["class"] == HERO_OBJECT:
            index = found["word"]
            raw = self.read(self.game() + HEROES + HERO_SIZE * index + HERO_UNDER_CLASS, 12)
            found["hero"] = index
            found["under_class"], = struct.unpack_from("<i", raw, 0)
            found["under_word"], = struct.unpack_from("<I", raw, HERO_UNDER_WORD - HERO_UNDER_CLASS)
        return found

    def standing(self, z=0):
        """The heroes and boats the view draws on a level (E24 M1 T5a; view_tile_heroes_boats
        0x40FB30): {(x, y): ("hero", index) | ("boat", index)} for each tile of class 34 or 8
        with the entrance bit and a word other than -1."""
        game = self.game()
        side = self.i32(game + MAP_SIDE)
        raw = self.read(self.u32(game + TILES) + TILE_SIZE * z * side * side,
                        TILE_SIZE * side * side)
        out = {}
        for i in range(side * side):
            at = TILE_SIZE * i
            word, = struct.unpack_from("<I", raw, at)
            kind, = struct.unpack_from("<i", raw, at + 0x1E)
            if kind in (HERO_OBJECT, BOAT_OBJECT) and raw[at + 0xD] & ENTRANCE and word != 0xFFFFFFFF:
                out[(i % side, i // side)] = ("hero" if kind == HERO_OBJECT else "boat", word)
        # A hot seat's start (E24 M5 T5 part three, `h3map.stage_start`): the current player's
        # selected hero, lifted off its tile under the cover, on its record's tile.
        if getattr(self, "lifted_standing", False):
            index = self.player(self.current_player())["selected"]
            if index >= 0:
                x, y, level = self.hero(index)["tile"]
                if level == z:
                    out.setdefault((x, y), ("hero", index))
        return out

    def map_heroes(self, z=0):
        """The heroes and boats the view draws on a level (E24 M1 T5a), as `render --live` takes
        them: heroes [x, y, z, class, facing, owner, boat type, boat colour] (the boat's -1 -1 on
        land) and boats [x, y, z, type, facing], each by its tile, rows then columns."""
        boats = self.boats()
        heroes, empty = [], []
        for (x, y), (kind, index) in sorted(self.standing(z).items(), key=lambda t: t[0][::-1]):
            if kind == "boat":
                b = boats[index]
                empty.append([x, y, z, b["type"], b["facing"]])
                continue
            raw = self.read(self.game() + HEROES + HERO_SIZE * index, HERO_SIZE)
            hero_id, = struct.unpack_from("<i", raw, HERO_ID)
            status, = struct.unpack_from("<I", raw, HERO_STATUS)
            boat = [-1, -1]
            if status & IN_BOAT:
                sailed = [b for b in boats if b["used"] and b["hero"] == hero_id and b["aboard"] == 1]
                boat = [sailed[0]["type"], sailed[0]["colour"]] if sailed else [-1, -1]
            heroes.append([x, y, z, struct.unpack_from("<i", raw, HERO_CLASS_FIELD)[0],
                           raw[HERO_FACING], struct.unpack_from("<b", raw, 0x22)[0]] + boat)
        return heroes, empty

    def hero_on(self, x, y, z=0):
        """The index of the hero a player owns whose record stands on (x, y, z), None for none
        (E24 M1 T5a). By the records, not the tiles: at a human player's turn start the original
        lifts its selected hero off its tile (adventure manager +0x1EC set) until the view moves."""
        found = [h["index"] for h in self.heroes() if h["tile"] == [x, y, z]]
        return found[0] if found else None

    def write_facing(self, x, y, z, facing):
        """Turns the hero, or else the empty boat, on (x, y, z) to `facing` (0-7; E24 M1 T5a):
        the hero record's +0x47 or the boat record's +0x1B. The view's next draw shows it."""
        index = self.hero_on(x, y, z)
        if index is not None:
            address = self.game() + HEROES + HERO_SIZE * index + HERO_FACING
        else:
            boats = [b for b in self.boats() if b["used"] and b["tile"] == [x, y, z]]
            if not boats:
                raise KeyError(f"no hero or boat on {(x, y, z)}")
            address = boats[0]["address"] + BOAT_FACING
        self.write_bytes(address, bytes([facing]))

    def write_boat_colour(self, x, y, z, colour):
        """Gives the boat of the hero on (x, y, z) the flag colour `colour` (0-7; E24 M1 T5b2):
        the boat record's +0x1C, which boarding sets to the hero's owner (design §2.8). A still's
        staging, as the facings: the view's next draw shows the boat's flag of that colour."""
        index = self.hero_on(x, y, z)
        hero_id = None if index is None else struct.unpack(
            "<i", self.read(self.game() + HEROES + HERO_SIZE * index + HERO_ID, 4))[0]
        boats = [b for b in self.boats() if b["used"] and b["aboard"] == 1 and b["hero"] == hero_id]
        if not boats:
            raise KeyError(f"no hero in a boat on {(x, y, z)}")
        self.write_bytes(boats[0]["address"] + BOAT_COLOUR, struct.pack("<b", colour))

    def monster(self, x, y, z=0):
        """The wandering monster on a tile from its word (E17 H1; E3-3), None for none: its
        creature, count, aggression (-4 to 10, signed 5 bits), never flees and does not grow;
        since E08 T79b the sixteenths of its count (bits 27-30, batch E9b's growth) and the word."""
        t = self.tile(x, y, z)
        if t["class"] != MONSTER_CLASS:
            return None
        word = t["word"]
        aggression = (word >> 12) & 0x1F
        return {"creature": t["subclass"], "count": word & 0xFFF,
                "aggression": aggression - 32 * (aggression >= 16),
                "never_flees": bool(word >> 17 & 1), "fixed_count": bool(word >> 18 & 1),
                "sixteenths": word >> SIXTEENTHS_SHIFT & 0xF, "word": word}

    def creature_name(self, creature, count=1):
        """A creature's name from the game's creature table, plural unless count is 1."""
        record = self.u32(CREATURE_TABLE_POINTER) + CREATURE_SIZE * creature
        name = self.u32(record + (0x14 if count == 1 else 0x18))
        return self.read(name, 64).split(b"\0")[0].decode("cp1252")

    def dialog_text(self):
        """The topmost dialog's text: its text items' strings in item order, joined by a line
        break ("" for none). An item is a text item when its string record holds a pointer to
        exactly that many characters (other items hold pictures or numbers there)."""
        dialog = self.u32(self.u32(WINDOW_MANAGER_POINTER) + TOP_DIALOG)
        texts, item, seen = [], self.u32(dialog + FIRST_ITEM) if dialog else 0, set()
        while item and item not in seen and len(seen) < 256:
            seen.add(item)
            raw = self.read(item, ITEM_TEXT + 12)
            text = self.item_text(raw)
            if text is not None:
                texts.append(text)
            item = struct.unpack_from("<I", raw, NEXT_ITEM)[0]
        return "\n".join(texts)


def decode_hero(raw, index):
    """A hero's record (`HERO_SIZE` bytes `raw`, the hero `index`) as a dict (`Mem.hero`; E31 T2k:
    the H3AI log's raw records too); since E31 T2k also the computer's fields (structs.toml
    "hero"): the destination (`destination`: [x, y, level], i32 +0x35 and +0x39, the level a word
    at +0x3D; x -1 none), the points beyond it (`beyond`, u16 +0x41), the must-go (`must_go`, u8
    +0x43), the patrol (`patrol`: u8 +0x44, +0x45, i8 +0x46), the done mark (`asleep`, u8 +0x11C),
    the threat (`threat`, u8 +0x11D) and the experience weight (`ai_experience`, the f32 +0x109's
    bit pattern)."""
    x, y, level = struct.unpack_from("<3h", raw, 0)
    types = struct.unpack_from("<7i", raw, ARMY)
    counts = struct.unpack_from("<7i", raw, ARMY + 28)
    levels, slots = raw[SECONDARY:SECONDARY + 28], raw[SLOTS:SLOTS + 28]
    pairs = struct.unpack_from(f"<{2 * WORN_SLOTS}i", raw, WORN)
    worn = pairs[::2]
    packed = struct.unpack_from(f"<{2 * BACKPACK_SLOTS}i", raw, BACKPACK)[::2]
    return {
        "index": index,
        "name": raw[0x23:0x30].split(b"\0")[0].decode("latin-1"),
        "owner": struct.unpack_from("<b", raw, 0x22)[0],
        "tile": [x, y, level],
        "day_points": struct.unpack_from("<i", raw, 0x49)[0],
        "points": struct.unpack_from("<i", raw, 0x4D)[0],
        "experience": struct.unpack_from("<I", raw, EXPERIENCE)[0],
        "hero_level": struct.unpack_from("<H", raw, HERO_LEVEL)[0],
        "army": [[t, c] for t, c in zip(types, counts) if t >= 0],
        "skills": {SKILLS[i]: v for i, v in enumerate(levels) if v},
        # E08 T32b1: the skills in the hero's list (by slot), the seed and offer counters, the
        # artifacts (worn: {slot name: id}; the backpack's ids in its order).
        "skill_order": [[SKILLS[i], levels[i]]
                        for i in sorted((i for i in range(28) if levels[i]),
                                        key=lambda i: (slots[i], i))],
        "seed": raw[SEED],
        "wisdom_offer": raw[WISDOM_OFFER],
        "school_offer": struct.unpack_from("<h", raw, SCHOOL_OFFER)[0],
        "worn": {ARTIFACT_SLOTS[s]: a for s, a in enumerate(worn) if a >= 0},
        "backpack": [a for a in packed if a >= 0],
        "backpack_count": raw[BACKPACK_COUNT],
        "primary": list(struct.unpack_from("<4b", raw, PRIMARY)),
        # E08 T47a (batch E6): the seven army slots as they stand ([creature, count], the
        # count signed: a 16-bit wrap shows as -25 536; an empty slot [-1, 0]), the worn
        # artifacts by position number (0-18), the flags and the learned spells' ids.
        "slots": [[t, c] for t, c in zip(types, counts)],
        "positions": {s: a for s, a in enumerate(worn) if a >= 0},
        "flags": raw[FLAGS],
        "spells": [s for s in range(SPELL_COUNT) if raw[LEARNED_SPELLS + s]],
        # E08 T57 (batch E7): the spell points, the status flags, the morale and luck bonuses.
        "spell_points": struct.unpack_from("<h", raw, SPELL_POINTS)[0],
        "status": struct.unpack_from("<I", raw, STATUS)[0],
        "morale_bonus": struct.unpack_from("<b", raw, MORALE_BONUS)[0],
        "luck_bonus": struct.unpack_from("<b", raw, LUCK_BONUS)[0],
        # E09 T34 (batch TWN-4): the type and the class.
        "type": struct.unpack_from("<i", raw, HERO_TYPE)[0],
        "class": struct.unpack_from("<i", raw, HERO_CLASS)[0],
        # E08 T139a (batch E15): the facing (u8 +0x47), the adventure spells' day marks and
        # the worn Spell Scrolls' spells (artifact 1: the slot's second word).
        "facing": raw[HERO_FACING],
        "scrolls": {ARTIFACT_SLOTS[s]: pairs[2 * s + 1] for s in range(WORN_SLOTS)
                    if pairs[2 * s] == 1},
        "doors": struct.unpack_from("<b", raw, DOORS_CAST)[0],
        "fly": struct.unpack_from("<i", raw, FLY_LEVEL)[0],
        "water_walk": struct.unpack_from("<i", raw, WATER_WALK_LEVEL)[0],
        "destination": [struct.unpack_from("<i", raw, AI_DESTINATION)[0],
                        struct.unpack_from("<i", raw, AI_DESTINATION + 4)[0],
                        struct.unpack_from("<h", raw, AI_DESTINATION + 8)[0]],
        "beyond": struct.unpack_from("<H", raw, AI_BEYOND)[0],
        "must_go": raw[AI_MUST_GO],
        "patrol": [raw[AI_PATROL], raw[AI_PATROL + 1],
                   struct.unpack_from("<b", raw, AI_PATROL + 2)[0]],
        "asleep": raw[HERO_ASLEEP],
        "threat": raw[AI_THREAT],
        "ai_experience": struct.unpack_from("<I", raw, AI_EXPERIENCE)[0],
        # E09 T64 (batch TWN-7): the towns the hero holds the mark of (+0x121, bitset<48>), by
        # the town's index ascending.
        "visited_towns": bits48(raw, VISITED_TOWNS),
    }


def disc_tiles(x, y, r, side):
    """E09 T64: the tiles (tx, ty) of a side × side level within √(dx² + dy²) ≤ r + 0.5 of (x, y),
    as hide_disk 0x49D3D0 and reveal_disk 0x49D160 take them (survey E09-hero-buildings.md §6:
    dx² + dy² ≤ r² + r in integers, 420 for 20), row by row."""
    return [(tx, ty) for ty in range(max(0, y - r), min(side, y + r + 1))
            for tx in range(max(0, x - r), min(side, x + r + 1))
            if (tx - x) ** 2 + (ty - y) ** 2 <= r * r + r]


def bits48(raw, at):
    """E09 T64: the bits set of a std::bitset<48> at `at` (two u32, the second's low 16 bits for
    32 to 47), ascending."""
    low, high = struct.unpack_from("<2I", raw, at)
    word = low | (high & 0xFFFF) << 32
    return [b for b in range(48) if word >> b & 1]


def decode_piece_order(raw, faction):
    """E09 T75: the pieces of `faction` (0 to 8) by rank from puzzle_piece_order's bytes (`raw`: 9
    factions x 48 i16, the piece at faction x 48 + rank: puzzle_pieces_draw 0x52C6C0)."""
    if not 0 <= faction < PUZZLE_FACTIONS:
        raise ValueError(f"faction {faction}: the puzzle's are 0 to {PUZZLE_FACTIONS - 1}")
    return list(struct.unpack_from(f"<{PUZZLE_PIECES}h", raw, 2 * PUZZLE_PIECES * faction))


def mark_colours(mark):
    """E09 T75: the colours (0 to 7) whose bit an obelisk's mark byte holds, ascending."""
    return [c for c in range(8) if mark >> c & 1]


def decode_draw_list(raw):
    """E09 T75 (batch TWN-8c): a tile's draw-list entries from their bytes (DRAW_ENTRY each, a
    trailing part ignored), bottom to top: [{object (the map object's index), dx, dy (the cell
    from the object's anchor: the byte's low and high nibble), layer}]."""
    out = []
    for at in range(0, len(raw) - len(raw) % DRAW_ENTRY, DRAW_ENTRY):
        index, cell, layer = struct.unpack_from("<HBB", raw, at)
        out.append({"object": index, "dx": cell & 0xF, "dy": cell >> 4, "layer": layer})
    return out


def with_bits48(raw, marks):
    """E09 T64: the eight bytes of a std::bitset<48> (`raw`, as bits48 reads them) with exactly
    the bits `marks` (0 to 47) set; the second u32's high 16 bits (no bits) kept."""
    if any(not 0 <= b < 48 for b in marks):
        raise ValueError(f"a bitset<48>'s bits are 0 to 47, not {sorted(marks)}")
    word = sum(1 << b for b in set(marks))
    high = struct.unpack_from("<2I", raw, 0)[1] & 0xFFFF0000
    return struct.pack("<2I", word & 0xFFFFFFFF, high | word >> 32)


def decode_ai_record(raw):
    """E31 T2k: a computer's record (`ai_player_record`, 0x98 bytes; structs.toml, survey
    E31-computer-player.md §1.6) as a dict: colour (i16 +0x0), eyes (i32 +0x4), reserve (i32[7]
    +0x8), means (i32[7] +0x24), demand (i32[7] +0x40) and the resource weights (f64[7] +0x60,
    `weights` as floats and `weight_bits` as their bit patterns), wood to gold."""
    return {"colour": struct.unpack_from("<h", raw, 0)[0],
            "eyes": struct.unpack_from("<i", raw, 0x4)[0],
            "reserve": list(struct.unpack_from("<7i", raw, 0x8)),
            "means": list(struct.unpack_from("<7i", raw, 0x24)),
            "demand": list(struct.unpack_from("<7i", raw, 0x40)),
            "weights": list(struct.unpack_from("<7d", raw, 0x60)),
            "weight_bits": list(struct.unpack_from("<7Q", raw, 0x60))}


def decode_player(raw, colour):
    """E31 T2k: a player's record (0x168 bytes `raw`) as `Mem.player` reads it, and the
    computer's fields: the weights (f64[7] +0x128, bit patterns), the mean weight (i32 +0x160)
    and the artifacts' mean (the f32 +0x164's bit pattern)."""
    count = struct.unpack_from("<b", raw, 0x1)[0]
    towns = struct.unpack_from("<b", raw, PLAYER_TOWNS)[0]
    return {
        "colour": colour,
        "selected": struct.unpack_from("<i", raw, 0x4)[0],
        "heroes": list(struct.unpack_from(f"<{max(count, 0)}i", raw, 0x8)),
        "towns": list(struct.unpack_from(f"<{max(towns, 0)}b", raw, PLAYER_TOWN_LIST)),
        "resources": dict(zip(RESOURCES, struct.unpack_from("<7i", raw, 0x9C))),
        "income": dict(zip(RESOURCES, struct.unpack_from("<7i", raw, PLAYER_INCOME))),
        "weight_bits": list(struct.unpack_from("<7Q", raw, 0x128)),
        "mean": struct.unpack_from("<i", raw, 0x160)[0],
        "artifacts": struct.unpack_from("<I", raw, 0x164)[0],
    }


def signed(word, low, bits):
    """The signed field of `bits` bits from bit `low` of `word` (the hint's `shl`, `sar` pairs)."""
    value = word >> low & (1 << bits) - 1
    return value - (1 << bits) if value >> bits - 1 & 1 else value


def entrance_cell(templates, side, x, y, template):
    """An object's entrance tile (x, y) from its anchor and template (object_entrance_tile
    0x4FEC30): the template's first visitable cell, by row from the anchor's upwards, each row
    from the anchor's column leftwards; None without one (E24 M1 T5b1)."""
    t = TEMPLATE_RECORD * template
    width, height = templates[t + 0x10], templates[t + 0x11]
    mask = int.from_bytes(templates[t + 0x2C:t + 0x32], "little")
    for dy in range(height):
        for dx in range(width):
            tx, ty = x - dx, y - dy
            if 0 <= tx < side and 0 <= ty < side and mask >> (47 - 8 * dy - dx) & 1:
                return tx, ty
    return None


def unpack(packed):
    """A packed tile (x in bits 0-9, y in bits 16-25, each signed, the level in bit 26): (x, y,
    level). The bits between belong to something else."""
    x, y = packed & 0x3FF, (packed >> 16) & 0x3FF
    return x - 1024 * (x >= 512), y - 1024 * (y >= 512), (packed >> 26) & 1


def town_piece_fields(raw):
    """A town screen piece's fields from its first TOWN_PIECE_SIZE bytes `raw` (E24 M7 T1b1;
    `town_screen_piece_create`, `town_screen_piece_draw`): [building, shown, frames, counter, x,
    y], the counter the frame the piece's next draw shows (that draw steps it)."""
    frames, counter, x, y = struct.unpack_from("<4i", raw, 0)
    shown, building = struct.unpack_from("<2i", raw, TOWN_PIECE_SHOWN)
    return [building, shown, frames, counter, x, y]


def town_fields(index, at, raw):
    """E09 T3b (batch TWN-1): a town's record (0x168 bytes `raw` read at `at`, docs/exe/
    structs.toml "town") as a dict: index, at, owner (i8 +0x1, -1 neutral), faction (i8 +0x4),
    place ([x, y, level] of its entrance, u8 +0x5 to +0x7), garrison_hero (i32 +0xC) and
    visiting_hero (i32 +0x10; -1 none), army (+0xE0: [creature, count] for the seven slots, an
    empty one [-1, 0]), built (the buildings standing, u64 +0x150) and every_built (u64 +0x158;
    with what each built one supersedes), each as the building ids ascending; since E09 T14b
    (batch TWN-2) mark, the day's mark (u8 +0x2: 0 none, 1 a building built today, 2 a
    computer-only team's on Easy or Normal; survey E09-construction §3); since E09 T23 (batch
    TWN-3) recruits (i16[14] +0x16, the available creatures by the faction's index), portal
    ([creature, count]: i32 +0x3C, -1 none; i16 +0x40) and dwellings (i32[14] +0x118, the external
    dwellings' counts by index); since E09 T64 (batch TWN-7) number (i8 +0x0, the index a hero's
    mark is by) and pond ([amount, resource]: u8 +0x34, i32 +0x38)."""
    types = struct.unpack_from("<7i", raw, TOWN_ARMY)
    counts = struct.unpack_from("<7i", raw, TOWN_ARMY + 28)
    built = struct.unpack_from("<Q", raw, TOWN_STANDING)[0]
    every = struct.unpack_from("<Q", raw, TOWN_EVERY_BUILT)[0]
    return {"index": index, "at": at, "owner": struct.unpack_from("<b", raw, TOWN_OWNER)[0],
            "faction": struct.unpack_from("<b", raw, TOWN_FACTION)[0],
            "place": list(raw[TOWN_PLACE:TOWN_PLACE + 3]),
            "garrison_hero": struct.unpack_from("<i", raw, TOWN_GARRISON_HERO)[0],
            "visiting_hero": struct.unpack_from("<i", raw, TOWN_VISITING_HERO)[0],
            "army": [[t, c] for t, c in zip(types, counts)],
            "built": [b for b in range(64) if built >> b & 1],
            "every_built": [b for b in range(64) if every >> b & 1],
            "mark": raw[TOWN_BUILT_TODAY],
            # E09 T54 (batch TWN-6's TWN-6-6): the boat spot (u8 +0x8, +0x9; 0xFF none), fixed
            # at the new game (survey E09-trades.md §5.1).
            "spot": list(raw[TOWN_SPOT:TOWN_SPOT + 2]),
            "recruits": list(struct.unpack_from("<14h", raw, TOWN_RECRUITS)),
            "portal": [struct.unpack_from("<i", raw, TOWN_PORTAL_CREATURE)[0],
                       struct.unpack_from("<h", raw, TOWN_PORTAL_COUNT)[0]],
            "dwellings": list(struct.unpack_from("<14i", raw, TOWN_DWELLINGS)),
            # E09 T34 (batch TWN-4): the spells its guild shows (+0x44, six slots a level; the
            # first +0xBC[level] of each level's built ones).
            "guild_spells": [sp for level in range(5)
                             for sp in struct.unpack_from("<6i", raw, TOWN_GUILD_SPELLS + 24 * level)
                             [:raw[TOWN_GUILD_COUNTS + level]] if sp >= 0],
            # E09 T44 (batch TWN-5): every slot of each level as drawn (-1 empty), each level's
            # count, the guild level and the Mana Vortex's week flag.
            "guild_slots": [list(struct.unpack_from("<6i", raw, TOWN_GUILD_SPELLS + 24 * level))
                            for level in range(5)],
            "guild_counts": list(raw[TOWN_GUILD_COUNTS:TOWN_GUILD_COUNTS + 5]),
            "guild_level": struct.unpack_from("<b", raw, TOWN_GUILD_LEVEL)[0],
            "week_flag": raw[TOWN_WEEK_FLAG],
            # E09 T64 (batch TWN-7): the index a hero's mark is by (i8 +0x0) and the Mystic
            # Pond's draw of the week ([amount u8 +0x34, resource i32 +0x38]; 0 and -1 none).
            "number": struct.unpack_from("<b", raw, TOWN_NUMBER)[0],
            "pond": [raw[TOWN_POND_AMOUNT],
                     struct.unpack_from("<i", raw, TOWN_POND_RESOURCE)[0]]}


def adventure_state(mem):
    return {
        "current_player": mem.current_player(),
        "view": mem.view(),
        "players": [mem.player(colour) for colour in range(8)
                    if mem.player(colour)["heroes"]],
        "heroes": mem.heroes(),
    }


if __name__ == "__main__":
    mem = Mem()
    if sys.argv[1:] == ["adventure"]:
        print(json.dumps(adventure_state(mem), indent=1))
    elif len(sys.argv) > 1:
        sys.exit(__doc__)
    else:
        print(json.dumps({"globals": mem.globals(), "stacks": mem.stacks(),
                          "log": mem.battle_log(), "hovered": mem.hovered_item()}, indent=1))
