"""Checks of the reads batch TWN-7 added (E09 T64: the marks of the towns and their write, the
Mystic Pond, a disc's explored tiles, the movement table, the messages' numbers and gains, the
creature dialog's buttons and offer, the question's pictures, the town screen's bars and the
Kingdom Overview's stacks, a template's repeated field) on records and memory written here,
without the game: `python3 -m unittest test_h3adv` from clients/capture. Since E09 T75 (batch
TWN-8b) also the obelisks' count and marks, the factions at the setup, the puzzle's shown mask,
a faction's order table, the bonus byte and the puzzle window's read; and batch TWN-8c's (a
tile's draw list and its Hole, a dig step's reads, the hero screen's morale and luck, a building's
line in their windows, a tavern offer by name, the cursor's artifact)."""

import os
import struct
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

import h3adv
import h3drive
import h3mem

GAME, VISION = 0x1000000, 0x2000000


class BytesMem(h3mem.Mem):
    """A game's memory as bytes by address (0 where nothing was written): a game record at GAME
    with a one-level map of `side`, the vision words at VISION."""

    def __init__(self, side=10):
        self.bytes = {}
        self.write_bytes(h3mem.GAME_POINTER, struct.pack("<I", GAME))
        self.write_bytes(h3mem.TILE_VISION_POINTER, struct.pack("<I", VISION))
        self.write_bytes(GAME + h3mem.MAP_SIDE, struct.pack("<i", side))
        self.side = side

    def read(self, address, size):
        return bytes(self.bytes.get(a, 0) for a in range(address, address + size))

    def write_bytes(self, address, data):
        self.bytes.update(zip(range(address, address + len(data)), data))

    def explore(self, x, y, colour):
        at = VISION + 2 * (y * self.side + x)
        word = struct.unpack("<H", self.read(at, 2))[0] | 1 << colour
        self.write_bytes(at, struct.pack("<H", word))


class Records(unittest.TestCase):
    """The decoders: a hero's marks (+0x121, bitset<48>), a town's index and Pond."""

    def test_the_marks_are_48_bits_by_index(self):
        raw = bytearray(h3mem.HERO_SIZE)
        struct.pack_into("<2I", raw, h3mem.VISITED_TOWNS, 1 | 1 << 3 | 1 << 31,
                         1 | 1 << 15 | 1 << 16)  # bit 48 (the second word's 16) is no town's
        self.assertEqual(h3mem.decode_hero(bytes(raw), 0)["visited_towns"], [0, 3, 31, 32, 47])
        self.assertEqual(h3mem.decode_hero(bytes(h3mem.HERO_SIZE), 0)["visited_towns"], [])

    def test_a_town_s_index_and_pond(self):
        raw = bytearray(h3mem.TOWN_SIZE)
        raw[h3mem.TOWN_NUMBER] = 2
        raw[h3mem.TOWN_POND_AMOUNT] = 3
        struct.pack_into("<i", raw, h3mem.TOWN_POND_RESOURCE, 3)
        town = h3mem.town_fields(2, 0, bytes(raw))
        self.assertEqual((town["number"], town["pond"]), (2, [3, 3]))
        struct.pack_into("<i", raw, h3mem.TOWN_POND_RESOURCE, -1)
        raw[h3mem.TOWN_POND_AMOUNT] = 0
        self.assertEqual(h3mem.town_fields(2, 0, bytes(raw))["pond"], [0, -1])

    def test_the_pond_s_text(self):
        self.assertEqual(h3adv.pond_text(0, -1), "none")
        self.assertEqual(h3adv.pond_text(3, 3), "3 sulfur")
        self.assertEqual(h3adv.pond_text(4, 5), "4 gems")
        self.assertEqual(h3adv.pond_text(0, 3), "amount 0, resource 3")
        self.assertEqual(h3adv.pond_text(2, 7), "amount 2, resource 7")

    def test_the_pond_and_index_by_the_entrance(self):
        town = {"number": 4, "pond": [1, 1]}
        mem = SimpleNamespace(town_at=lambda x, y, z: town if (x, y, z) == (7, 7, 0) else None)
        self.assertEqual(h3adv.town_text(mem, 7, 7, 0, "pond"), "1 mercury")
        self.assertEqual(h3adv.town_text(mem, 7, 7, 0, "index"), "4")
        self.assertEqual(h3adv.town_text(mem, 8, 7, 0, "pond"), "no town")

    def test_the_marks_by_the_towns_entrances(self):
        mem = SimpleNamespace(towns=lambda: [{"number": 0, "place": [7, 7, 0]},
                                             {"number": 3, "place": [20, 61, 1]}])
        hero = {"visited_towns": [0, 3, 5]}
        self.assertEqual(h3adv.hero_value(mem, hero, "visited_towns"),
                         "town 0 (7, 7), town 3 (20, 61, 1), town 5 (no such town)")
        self.assertEqual(h3adv.hero_value(mem, {"visited_towns": []}, "visited_towns"), "none")

    def test_the_marks_written(self):
        mem = BytesMem()
        at = GAME + h3mem.HEROES + 2 * h3mem.HERO_SIZE + h3mem.VISITED_TOWNS
        mem.write_bytes(at, struct.pack("<2I", 0xFFFFFFFF, 0xABCDFFFF))
        mem.write_visited_towns(2, [1, 40])
        self.assertEqual(struct.unpack("<2I", mem.read(at, 8)), (0x2, 0xABCD0100))
        self.assertEqual(h3mem.bits48(mem.read(at, 8), 0), [1, 40])
        mem.write_visited_towns(2, [])
        self.assertEqual(struct.unpack("<2I", mem.read(at, 8)), (0, 0xABCD0000))
        with self.assertRaises(ValueError):
            mem.write_visited_towns(2, [48])

    def test_a_step_clears_a_hero_s_marks(self):
        mem = mock.Mock()
        with mock.patch.object(h3adv, "any_hero_named", return_value={"index": 7}) as named:
            h3adv.prepare(mem, {"marks": {"TWN-7-1b": [], "TWN-7-1v": [3]}})
        self.assertEqual([c.args[1] for c in named.call_args_list], ["TWN-7-1b", "TWN-7-1v"])
        self.assertEqual(mem.write_visited_towns.call_args_list,
                         [mock.call(7, []), mock.call(7, [3])])


class Discs(unittest.TestCase):
    """A disc's tiles as hide_disk and reveal_disk take them (dx² + dy² ≤ r² + r)."""

    def test_the_cover_s_edge(self):
        tiles = set(h3mem.disc_tiles(40, 40, 20, 100))
        self.assertIn((60, 44), tiles)  # 400 + 16 = 416 ≤ 420: hidden (TWN-7-7's (20, 4))
        self.assertNotIn((60, 45), tiles)  # 425: kept (its (20, 5))
        self.assertIn((40, 20), tiles)
        self.assertNotIn((40, 19), tiles)
        self.assertEqual(len(tiles), 1313)

    def test_the_map_s_edges_cut_the_disc(self):
        self.assertEqual(h3mem.disc_tiles(0, 0, 1, 5), [(0, 0), (1, 0), (0, 1), (1, 1)])
        self.assertEqual(len(h3mem.disc_tiles(2, 2, 1, 5)), 9)
        self.assertEqual(h3mem.disc_tiles(2, 2, 0, 5), [(2, 2)])

    def test_a_disc_s_explored_tiles(self):
        mem = BytesMem(side=10)
        for x, y in [(5, 5), (6, 5), (5, 7), (9, 9)]:
            mem.explore(x, y, 1)
        mem.explore(4, 5, 2)
        self.assertEqual(mem.explored_disc(5, 5, 2, colour=1), (3, 21))
        self.assertEqual(mem.explored_disc(5, 5, 2, colour=2), (1, 21))
        self.assertEqual(mem.explored_disc(0, 0, 2, colour=1), (0, 8))
        with self.assertRaises(ValueError):
            mem.explored_disc(10, 0, 2, colour=1)
        obs = {"after": {"hero": {"owner": 1}}}
        self.assertEqual(h3adv.value(obs, "explored_disc:5,5,2", mem), "3 of 21")
        self.assertEqual(h3adv.value(obs, "explored_disc:5,5,2,0:tan", mem), "1 of 21")
        with self.assertRaises(ValueError):
            h3adv.value(obs, "explored_disc:5,5,2:mauve", mem)
        with self.assertRaises(ValueError):
            h3adv.value({"before": {}}, "before:explored_disc:5,5,2", mem)


class Tables(unittest.TestCase):
    """MOVEMENT.TXT as the game loaded it."""

    def test_the_movement_table(self):
        mem = BytesMem()
        mem.write_bytes(h3mem.MOVEMENT_LAND, struct.pack("<21i", *range(1000, 2050, 50)))
        mem.write_bytes(h3mem.MOVEMENT_SEA, struct.pack("<4i", 1500, 2250, 3000, 3750))
        for (_, at), points in zip(h3mem.MOVEMENT_BONUSES, (300, 600, 1000, 600, 400, 500)):
            mem.write_bytes(at, struct.pack("<i", points))
        table = mem.movement_table()
        self.assertEqual((table["land"][0], table["land"][20], table["stables"],
                          table["lighthouse"]), (1000, 2000, 400, 500))
        self.assertEqual(h3adv.value({}, "movement_table", mem),
                         "land " + ", ".join(map(str, range(1000, 2050, 50)))
                         + "; sea 1500, 2250, 3000, 3750; gloves 300, boots 600, necklace 1000,"
                         " wings 600, stables 400, lighthouse 500")


class Messages(unittest.TestCase):
    """A message's record keeps the numbers its text showed (`message_numbers`)."""

    def test_the_numbers_go_with_the_record(self):
        mem = SimpleNamespace(dialog_text=lambda: "A visit (+1150 Experience).\n12 of 3")
        with mock.patch.object(h3adv, "message_name", return_value="GENRLTXT:584") as named:
            got = h3adv.message_record(mem)
        named.assert_called_once_with(mem, "A visit (+1150 Experience).\n12 of 3")
        self.assertEqual(got, "GENRLTXT:584")
        self.assertEqual(got.numbers, ("1150", "12", "3"))
        empty = h3adv.MessageRecord("GENRLTXT:678", "Nothing yet.")
        obs = {"messages": [got, empty, "GENRLTXT:5"]}
        self.assertEqual(h3adv.value(obs, "messages", None),
                         "GENRLTXT:584, GENRLTXT:678, GENRLTXT:5")
        self.assertEqual(h3adv.value(obs, "message_numbers", None),
                         "GENRLTXT:584 (1150, 12, 3), GENRLTXT:678 (no numbers), "
                         "GENRLTXT:5 (not kept)")
        self.assertEqual(h3adv.value({}, "message_numbers", None), "none")

    def test_whose_gain_each_message_is(self):
        heroes = {3: {"name": "TWN-7-1b", "primary": [1, 1, 1, 1], "points": 1500,
                      "day_points": 1500},
                  9: {"name": "TWN-7-1v", "primary": [1, 1, 1, 1], "points": 900,
                      "day_points": 1500}}
        for h in heroes.values():
            h["owner"] = 0
        mem = SimpleNamespace(current_player=lambda: 0,
                              all_heroes=lambda: [*heroes.values(), {"name": "Blue's",
                                                                     "owner": 1}])
        h3adv.GAINS.clear()
        h3adv.GAINS.update(h3adv.primaries(mem))
        obs = {"messages": []}
        heroes[3]["primary"] = [1, 1, 1, 2]
        obs["messages"].append("GENRLTXT:582")
        h3adv.note_gains(mem, obs)
        heroes[9]["primary"], heroes[9]["points"] = [1, 1, 1, 2], 1300
        obs["messages"].append("GENRLTXT:582")
        h3adv.note_gains(mem, obs)
        obs["messages"].append("GENRLTXT:5")
        h3adv.note_gains(mem, obs)
        self.assertEqual(h3adv.value(obs, "message_gains", mem),
                         "GENRLTXT:582 (TWN-7-1b knowledge 1 to 2), GENRLTXT:582 (TWN-7-1v "
                         "knowledge 1 to 2, TWN-7-1v points 900 to 1300), GENRLTXT:5 (no gain)")
        heroes[3]["day_points"] = 1900
        heroes[4] = {"name": "Cuthbert", "primary": [1, 0, 2, 3], "points": 2000,
                     "day_points": 2000, "owner": 0}
        self.assertEqual(h3adv.value(obs, "message_gains", mem).rpartition("; ")[2],
                         "after: TWN-7-1b day points 1500 to 1900, Cuthbert new 1/0/2/3")
        h3adv.GAINS.clear()
        self.assertEqual(h3adv.value({}, "message_gains", mem), "none")


class CreatureDialog(unittest.TestCase):
    """The creature dialog's Upgrade (item 300) as `creature:upgrade` reads it."""

    def mem(self, vtable, items):
        return SimpleNamespace(dialog=lambda: {"vtable": vtable, "at": 1},
                               dialog_items=lambda: items)

    def test_the_upgrade_s_state(self):
        creature = 0x643C14
        self.assertEqual(h3adv.SCREEN_KINDS[creature], "creature")
        def read(mem):
            return h3adv.value({}, "creature:upgrade", mem)
        self.assertEqual(read(self.mem(creature, [{"id": 300, "state": 0x6}])),
                         "enabled (state 0x6)")
        self.assertEqual(read(self.mem(creature, [{"id": 300, "state": 0xE}])),
                         "disabled (state 0xe)")
        self.assertEqual(read(self.mem(creature, [{"id": 30722, "state": 0x6}])), "no button")
        self.assertEqual(read(self.mem(0x63DB40, [])), "no creature dialog")
        dismiss = self.mem(creature, [{"id": 30723, "state": 0x6}])
        self.assertEqual(h3adv.value({}, "creature:dismiss", dismiss), "enabled (state 0x6)")
        hero = self.mem(0x63EAE8, [{"id": 129, "state": 0xE}])
        self.assertEqual(h3adv.value({}, "item:129", hero), "disabled (state 0xe)")
        self.assertEqual(h3adv.value({}, "item:130", hero), "no item")

    def test_the_stack_and_its_offer(self):
        mem = BytesMem()
        names = {12: "Angel", 13: "Archangel"}
        mem.creature_name = lambda c, n=1: names[c] + ("s" if n != 1 else "")
        mem.write_bytes(0x5000 + 0x60, struct.pack("<2i", 12, 2))
        mem.write_bytes(0x5000 + 0x90, struct.pack("<iBB", 13, 1, 1))  # +0x96 not the flag
        self.assertEqual(h3adv.creature_dialog_text(mem, 0x5000), "2 Angels; offers Archangel")
        mem.write_bytes(0x5000 + 0x94, bytes([0]))
        self.assertEqual(h3adv.creature_dialog_text(mem, 0x5000), "2 Angels; offers none")

    def test_the_question_s_pictures(self):
        obs = {"questions": [{"record": "GENRLTXT:208", "pictures": "4 gems, 4000 gold"},
                             {"record": "ADVEVENT:86"}]}
        self.assertEqual(h3adv.value(obs, "question_pictures", None),
                         "GENRLTXT:208: 4 gems, 4000 gold")
        self.assertEqual(h3adv.value({}, "question_pictures", None), "none")


class Screens(unittest.TestCase):
    """The town screen's bars and the Kingdom Overview's stacks by name."""

    def test_the_town_screen_s_bars(self):
        self.assertEqual(h3adv.item_id(None, "town", "garrison:0", {}), 101)
        self.assertEqual(h3adv.item_id(None, "town", "visitor:6", {}), 132)
        self.assertEqual(h3adv.SHOWN_COUNTS[("town", "visitor")], 133)

    def test_the_overview_s_stacks_by_the_town(self):
        towns = {(8, 8, 0): {"index": 0}, (18, 8, 0): {"index": 5}, (8, 20, 0): {"index": 2},
                 (40, 40, 0): {"index": 9}}
        mem = SimpleNamespace(town_at=lambda x, y, z: towns.get((x, y, z)),
                              current_player=lambda: 0, town_list=lambda c: [0, 5, 3, 7, 2])
        self.assertEqual(h3adv.SCREEN_KINDS[0x640320], "kingdom")
        self.assertEqual(h3adv.item_id(mem, "kingdom", "garrison:18,8:0", {}), 405)
        self.assertEqual(h3adv.item_id(mem, "kingdom", "visitor:8,8:1", {}), 255)
        self.assertEqual(h3adv.item_id(mem, "kingdom", "towns", {}), 196)
        for wrong in ("visitor:8,20:0", "visitor:40,40:0", "visitor:9,9:0", "visitor:8,8"):
            with self.assertRaises(ValueError, msg=wrong):
                h3adv.item_id(mem, "kingdom", wrong, {})


class Templates(unittest.TestCase):
    """A field whose label an earlier field of its section has is filled by `<label>#<n>`."""

    def test_a_repeated_field(self):
        template = ("# T\n\n## TWN-7-9c — x\n\n- before: \n- after yes: \n- after yes: \n"
                    "- anything odd: \n")
        values = {("TWN-7-9c", "before"): "1", ("TWN-7-9c", "after yes"): "2",
                  ("TWN-7-9c", "after yes#2"): "3"}
        got = h3adv.fill(template, values, {"TWN-7-9c": ["n"]}, None)
        self.assertEqual(got.splitlines()[4:], ["- before: 1", "- after yes: 2",
                                                "- after yes: 3", "- anything odd: n"])
        self.assertEqual(values, {})


class Requirements(unittest.TestCase):
    """E10 T11 (batch GAM-2c): a `[[require]]`'s monster aggression, met within its bounds."""

    def test_the_aggression_s_bounds(self):
        meets = h3adv.aggression_meets
        self.assertTrue(meets({"aggression": 5}, [5, 7]))
        self.assertTrue(meets({"aggression": 7}, [5, 7]))
        self.assertFalse(meets({"aggression": 4}, [5, 7]))
        self.assertFalse(meets({"aggression": 8}, [5, 7]))
        self.assertTrue(meets({"aggression": -4}, [-4, -4]))
        self.assertFalse(meets(None, [1, 10]))

    def test_unmet_names_the_monster(self):
        tiles = {(14, 16, 0): {"aggression": 3}}
        mem = SimpleNamespace(monster=lambda x, y, z=0: tiles.get((x, y, z)))
        need = {"monster": [14, 16], "aggression": [5, 7], "what": "the Peasants 5 to 7"}
        self.assertEqual(h3adv.unmet({"require": [need]}, mem), ["the Peasants 5 to 7"])
        tiles[(14, 16, 0)]["aggression"] = 6
        self.assertEqual(h3adv.unmet({"require": [need]}, mem), [])
        with self.assertRaises(ValueError):
            h3adv.unmet({"require": [{**need, "bank": {}}]}, mem)


class Conditions(unittest.TestCase):
    """E10 T11 (batch GAM-2f to -2k): the conditions, the Grail, the high score's entry, the
    scenario's information's labels, a walk onto a hero and a new game's own players."""

    def test_the_conditions_record(self):
        mem = BytesMem()
        raw = bytearray(h3mem.CONDITIONS_SIZE)
        raw[0:3] = bytes([5, 1, 0])
        struct.pack_into("<i", raw, 0x34, 23)
        raw[0x48], raw[0x49] = 1, 2
        raw[0x4C] = 1
        struct.pack_into("<i", raw, 0x68, 7)
        raw[0x6F] = 0xFF
        mem.write_bytes(GAME + h3mem.CONDITIONS, bytes(raw))
        got = mem.conditions()
        self.assertEqual(got, {"victory": 5, "standard": 1, "computers": 0, "hero": 23, "met": 1,
                               "met_by": 2, "loss": 1, "loss_hero": 7, "loss_met": 0,
                               "loss_met_by": -1})
        names = {23: "GAM-2-3b", 7: "GAM-2-5"}.get
        self.assertEqual(h3adv.conditions_text(got, names),
                         "victory 5 (standard 1, computers 0, hero GAM-2-3b); met by tan; "
                         "loss 1 (hero GAM-2-5); loss met no")
        dropped = {**got, "victory": 255, "met": 0, "loss": 255}
        self.assertEqual(h3adv.conditions_text(dropped, names),
                         "victory 255 (the standard alone); met no; loss 255 (none)")

    def test_the_grail_written_and_read(self):
        mem = BytesMem()
        mem.write_bytes(h3mem.GRAIL_FINDER, struct.pack("<i", -1))
        mem.write_bytes(GAME + h3mem.GRAIL_PLACE, bytes([0xFF] * 5 + [0x7F, 0]))
        self.assertEqual(mem.grail()["exists"], 0)
        mem.write_grail(12, 17)
        self.assertEqual(mem.read(GAME + h3mem.GRAIL_PLACE + 5, 2), b"\x7f\x01")
        self.assertEqual(mem.grail(), {"tile": [12, 17, 0], "exists": 1, "finder": -1,
                                       "conquest": 0})
        self.assertEqual(h3adv.grail_text(mem.grail()),
                         "at 12,17,0 (present 1); finder none; conquest 0")
        mem.write_bytes(h3mem.GRAIL_FINDER, struct.pack("<i", 0))
        mem.write_bytes(h3mem.BY_CONQUEST, b"\x01")
        self.assertEqual(h3adv.grail_text(mem.grail()),
                         "at 12,17,0 (present 1); finder red; conquest 1")

    def test_the_newest_score(self):
        mem = BytesMem()
        manager = 0x3000000
        mem.write_bytes(h3mem.HIGH_SCORES_POINTER, struct.pack("<I", manager))
        mem.write_bytes(h3mem.HIGH_SCORE_NEWEST, struct.pack("<2i", -1, -1))
        self.assertIsNone(mem.newest_score())
        self.assertEqual(h3adv.score_text(None), "none")
        row = bytearray(h3mem.SCORE_SIZE)
        row[0:3], row[0x29:0x2D] = b"Red", b"Land"
        struct.pack_into("<2i", row, 0x54, 285, 22)
        mem.write_bytes(manager + h3mem.SCENARIO_SCORES + 2 * h3mem.SCORE_SIZE, bytes(row))
        mem.write_bytes(h3mem.HIGH_SCORE_NEWEST + 4, struct.pack("<i", 2))
        got = mem.newest_score()
        self.assertEqual(got, {"row": 2, "player": "Red", "land": "Land", "score": 285,
                               "days": 22})
        self.assertEqual(h3adv.score_text(got), "score 285; days 22")

    def test_the_information_s_labels(self):
        victories, losses = ["Defeat All Enemies", "Acquire Artifact", "Defeat Hero"], ["Lose"]
        self.assertEqual(h3adv.info_label("Defeat  Hero", victories, losses, "or"),
                         "[VCDESC:2]")
        self.assertEqual(h3adv.info_label("Defeat Hero or Defeat All Enemies", victories,
                                          losses, "or"), "[VCDESC:2] [GENRLTXT:5] [VCDESC:0]")
        self.assertEqual(h3adv.info_label("Lose", victories, losses, "or"), "[LCDESC:0]")
        self.assertEqual(h3adv.info_label("12", victories, losses, "or"), "12")
        also = "You may also defeat all heroes and towns."
        with mock.patch.object(h3adv.h3lod, "matches", return_value=["16", "230"]):
            self.assertEqual(h3adv.info_label(f"Defeat the hero 'X'.  {also}", victories, losses,
                                              "or", also), "[GENRLTXT:230] [GENRLTXT:234]")

    def test_a_walk_onto_a_hero(self):
        heroes = {"GAM-2-4b": {"tile": (16, 17, 0)}, "Below": {"tile": (3, 4, 1)}}

        def named(name):
            if name not in heroes:
                raise KeyError(name)
            return heroes[name]

        mem = SimpleNamespace(hero_named=named)
        step = {"hero": "GAM-2-4", "walk": "hero:GAM-2-4b"}
        self.assertEqual(h3adv.hero_target(step, mem)["walk"], [16, 17])
        self.assertEqual(h3adv.hero_target({**step, "walk": "hero:Below"}, mem)["walk"],
                         [3, 4, 1])
        gone = {**step, "walk": "hero:Gone"}
        self.assertIs(h3adv.hero_target(gone, mem), gone)
        plain = {"hero": "x", "walk": [1, 2]}
        self.assertIs(h3adv.hero_target(plain, mem), plain)
        self.assertEqual(h3adv.expand(step, mem), [{**step, "walk": [16, 17]}])

    def test_a_new_game_s_own_players(self):
        recipe = {"players": ["Red", "Blue"], "difficulty": "easy", "gold": True, "spec": "s"}
        self.assertEqual(h3adv.new_game_recipe(recipe, {"new_game": True}), recipe)
        self.assertEqual(h3adv.new_game_recipe(recipe, {"new_game": True, "players": ["Red"]}),
                         {**recipe, "players": ["Red"]})


DIALOG, INFO = 0x3000000, 0x4000000


def scenario_dialog(mem, selected=True):
    """E10 T16: the scenario list's dialog at DIALOG (its pointer at 0x69FBE8), every record's
    colour -1 and bonus Random, with a selected record at INFO whose colours red, blue and teal
    play."""
    mem.write_bytes(h3mem.SCENARIO_DIALOG_POINTER, struct.pack("<I", DIALOG))
    for rows in h3mem.SCENARIO_ROWS:
        for i in range(8):
            at = DIALOG + rows + i * h3mem.SCENARIO_ROW_SIZE
            mem.write_bytes(at + h3mem.SCENARIO_BONUS, struct.pack("<i", 3))
            mem.write_bytes(at + h3mem.SCENARIO_COLOUR, struct.pack("<i", -1))
    if selected:
        mem.write_bytes(DIALOG + h3mem.SCENARIO_SELECTED, struct.pack("<I", INFO))
        mem.write_bytes(INFO + h3mem.INFO_NAME, b"Rebellion\0")
        mem.write_bytes(INFO + h3mem.INFO_FILE, b"Rebellion.h3m\0")
        mem.write_bytes(INFO + h3mem.INFO_HANDICAPS, bytes([0, 0, 255, 255, 255, 255, 0, 255]))


def record_at(colour, human=None):
    """A colour's computer record, or the human record `human`."""
    if human is None:
        return DIALOG + h3mem.SCENARIO_ROWS[1] + colour * h3mem.SCENARIO_ROW_SIZE
    return DIALOG + h3mem.SCENARIO_ROWS[0] + human * h3mem.SCENARIO_ROW_SIZE


class StartingOptions(unittest.TestCase):
    """E10 T16 (batch GAM-3): the scenario screen's records, the starts pressed, the game's
    starting records and a shipped part's template."""

    def test_a_colour_s_record_is_the_human_one_holding_it(self):
        mem = BytesMem()
        scenario_dialog(mem)
        mem.write_bytes(record_at(1, human=0) + h3mem.SCENARIO_COLOUR, struct.pack("<i", 1))
        mem.write_bytes(record_at(1, human=0) + h3mem.SCENARIO_BONUS, struct.pack("<i", 0))
        mem.write_bytes(record_at(1, human=0) + h3mem.SCENARIO_HANDICAP, bytes([2]))
        mem.write_bytes(record_at(1) + h3mem.SCENARIO_BONUS, struct.pack("<i", 1))
        mem.write_bytes(record_at(0) + h3mem.SCENARIO_HANDICAP, bytes([1]))
        got = h3mem.scenario_records(mem)
        self.assertEqual(got[1], (0, 2))  # the human's record, not the computer's (Gold)
        self.assertEqual(got[0], (3, 1))
        self.assertEqual(h3drive.starts_text(got, [0, 1]),
                         "red bonus random, handicap mild; blue bonus artifact, handicap severe")

    def test_the_selection_s_names_and_colours(self):
        mem = BytesMem()
        scenario_dialog(mem)
        self.assertEqual(h3mem.scenario_selected(mem), {"name": "Rebellion",
                                                        "file": "Rebellion.h3m",
                                                        "colours": [0, 1, 6]})
        none = BytesMem()
        scenario_dialog(none, selected=False)
        self.assertEqual(h3mem.scenario_selected(none)["colours"], list(range(8)))
        with self.assertRaises(RuntimeError):
            h3mem.scenario_records(BytesMem())  # the dialog not open

    def test_the_starts_parsed(self):
        self.assertEqual(h3drive.parse_starts([{"colour": "Blue", "bonus": "gold",
                                                "handicap": "severe"},
                                               {"colour": "red", "bonus": "artifact"}]),
                         {1: {"bonus": 1, "handicap": 2}, 0: {"bonus": 0}})
        for bad in ([{"colour": "white", "bonus": "gold"}], [{"colour": "red"}],
                    [{"colour": "red", "bonus": "gems"}], [{"colour": "red", "town": 1}],
                    [{"colour": "red", "bonus": "gold"}, {"colour": "red", "handicap": "mild"}]):
            with self.assertRaises(ValueError, msg=bad):
                h3drive.parse_starts(bad)

    def game_pressing(self, mem, disabled=()):
        """A game whose clicks on a row's bonus arrow or handicap button step that row's colour's
        computer record as the original does (the colours red, blue, teal; the artifact skipped
        for teal, without a hero); `disabled` rows change nothing."""
        rows, clicks = [0, 1, 6], []

        def click(x, y, settle=0.0):
            clicks.append((x, y))
            bx, by, step = h3drive.BONUS_RIGHT
            hx, hy, _ = h3drive.HANDICAP_BUTTON
            top = by if x == bx else hy
            row = (y - top) // step
            if (y - top) % step or row in disabled or not 0 <= row < len(rows):
                return
            at = record_at(rows[row])
            if x == bx:
                bonus = (mem.i32(at + h3mem.SCENARIO_BONUS) + 1) % 4
                if bonus == 0 and rows[row] == 6:
                    bonus = 1
                mem.write_bytes(at + h3mem.SCENARIO_BONUS, struct.pack("<i", bonus))
            elif x == hx:
                mem.write_bytes(at + h3mem.SCENARIO_HANDICAP,
                                bytes([(mem.read(at + h3mem.SCENARIO_HANDICAP, 1)[0] + 1) % 3]))
        return SimpleNamespace(click=click), clicks

    def test_the_starts_pressed_and_checked(self):
        mem = BytesMem()
        scenario_dialog(mem)
        game, clicks = self.game_pressing(mem)
        with mock.patch.object(h3mem, "Mem", return_value=mem):
            got = h3drive.choose_starts(game, [{"colour": "blue", "bonus": "gold",
                                                "handicap": "severe"},
                                               {"colour": "teal", "bonus": "resource"}])
        self.assertEqual((got[1], got[6], got[0]), ((1, 2), (2, 0), (3, 0)))
        bx, by, step = h3drive.BONUS_RIGHT
        hx, hy, _ = h3drive.HANDICAP_BUTTON
        self.assertEqual(clicks, [h3drive.ADVANCED_OPTIONS, (bx, by + step), (bx, by + step),
                                  (hx, hy + step), (hx, hy + step),
                                  (bx, by + 2 * step), (bx, by + 2 * step)])
        # Artifact for teal (no hero): the arrows skip it, four clicks never reach it.
        with mock.patch.object(h3mem, "Mem", return_value=mem), \
                self.assertRaises(RuntimeError):
            h3drive.choose_starts(game, [{"colour": "teal", "bonus": "artifact"}], opened=True)

    def test_a_disabled_button_or_a_missing_colour_stops(self):
        mem = BytesMem()
        scenario_dialog(mem)
        game, _ = self.game_pressing(mem, disabled=(0,))
        with mock.patch.object(h3mem, "Mem", return_value=mem):
            with self.assertRaisesRegex(RuntimeError, "changed nothing"):
                h3drive.choose_starts(game, [{"colour": "red", "handicap": "mild"}], opened=True)
            with self.assertRaisesRegex(RuntimeError, "does not play"):
                h3drive.choose_starts(game, [{"colour": "tan", "bonus": "gold"}], opened=True)

    def test_the_game_s_starting_records(self):
        mem = BytesMem()
        mem.write_bytes(GAME + h3mem.GAME_BONUSES, bytes([2, 0]))
        mem.write_bytes(GAME + h3mem.GAME_HANDICAPS, bytes([1, 255]))
        mem.write_bytes(GAME + h3mem.GAME_FACTIONS, struct.pack("<2i", 5, 0))
        mem.write_bytes(GAME + h3mem.FIRST_HEROES, struct.pack("<2i", -1, 16))
        mem.hero = lambda index: {"name": {16: "GAM-3-2"}[index]}
        self.assertEqual(h3adv.start_text(mem, 0), "bonus resource (2); handicap mild (1); "
                         "faction 5; first hero none (-1)")
        self.assertEqual(h3adv.start_text(mem, 1, "first_hero"), "GAM-3-2")
        self.assertEqual(h3adv.start_text(mem, 1, "handicap"), "-1 (-1)")
        self.assertEqual(h3adv.value({}, "start:blue:bonus", mem), "artifact (0)")

    def test_the_handicaps_checked_after_begin(self):
        mem = BytesMem()
        mem.write_bytes(GAME + h3mem.GAME_HANDICAPS, bytes([1, 2]))
        chosen = {"name": "m", "file": "m.h3m", "colours": [0, 1],
                  "records": {0: (1, 1), 1: (1, 2)}}
        with mock.patch.object(h3adv, "CHOSEN", [chosen]):
            h3adv.check_handicaps(mem)
            self.assertEqual(h3adv.value({}, "start:chosen", mem),
                             "m (m.h3m): red bonus gold, handicap mild; blue bonus gold, "
                             "handicap severe")
        with mock.patch.object(h3adv, "CHOSEN", [{**chosen, "records": {0: (1, 0), 1: (1, 2)}}]):
            with self.assertRaises(RuntimeError):
                h3adv.check_handicaps(mem)
        self.assertEqual(h3adv.chosen_text(None), "none")

    def test_a_shipped_part_s_template_filled(self):
        recipe = {"title": "E10 batch GAM-3c", "maps": ["Arrogance.h3m", "Rebellion.h3m"],
                  "difficulty": "normal", "instructions": ["Put them in."],
                  "encounter": [{"id": "GAM-3-3", "title": "Artifact without a hero",
                                 "questions": ["A-66"], "procedure": ["Begin."],
                                 "record": ["day 1, the start"]}],
                  "pick": [{"map": "Arrogance.h3m",
                            "start": [{"colour": "red", "bonus": "artifact"}]},
                           {"map": "Rebellion.h3m"}]}
        template = h3adv.shipped_template(recipe, "x")
        self.assertIn("## GAM-3-3 — Artifact without a hero (A-66)\n\n1. Begin.\n\n**Record**\n\n"
                      "- day 1, the start: \n- anything odd: \n", template)
        self.assertIn("**Difficulty: Normal.**", template)
        filled = h3adv.fill(template, {("GAM-3-3", "day 1, the start"): "bonus artifact (0)"},
                            {"GAM-3-3": ["SoD"]}, "> header")
        self.assertEqual(h3adv.records(filled), {("GAM-3-3", "day 1, the start"):
                                                 "bonus artifact (0)",
                                                 ("GAM-3-3", "anything odd"): "SoD"})
        self.assertEqual(h3adv.starts_note(recipe), "Arrogance.h3m selected with red artifact "
                         "bonus; then Rebellion.h3m selected")
        self.assertEqual(h3adv.new_game_recipe({"players": ["Red"]},
                                               {"start": [{"colour": "red", "bonus": "gold"}]}),
                         {"players": ["Red"], "start": [{"colour": "red", "bonus": "gold"}]})


class OwnTexts(unittest.TestCase):
    def test_a_timed_event_s_message_and_an_event_s_text(self):
        # E10 T11: the map events' field is `text` (`h3-experiment`'s `EventSpec`).
        with tempfile.NamedTemporaryFile("w", suffix=".toml", delete=False) as f:
            f.write('[map]\n[[map.timed_event]]\nmessage = "a"\n[[map.event]]\ntext = "b"\n'
                    '[[map.event]]\nat = [1, 1]\n')
        try:
            self.assertEqual(h3adv.own_texts(f.name), ["a", "b"])
        finally:
            os.unlink(f.name)


class Travel(unittest.TestCase):
    """E09 T75 (batch TWN-8a): the town list of Town Portal and the Castle Gate read from memory,
    its records and rows, every town in the game's order, a hero's travel."""

    PLACES = {"TB": [46, 34], "TR": [54, 26], "U": [12, 24, 1], "I2": [62, 62]}
    PLACE_OF = {0: [46, 34, 0], 1: [54, 26, 0], 3: [50, 50, 0], 4: [62, 62, 0], 7: [66, 6, 0],
                8: [12, 24, 1]}

    def setUp(self):
        self.places = dict(h3adv.PLACES)
        h3adv.PLACES.clear()
        h3adv.PLACES.update(self.PLACES)
        self.mem = SimpleNamespace(town_record=lambda i: {"place": self.PLACE_OF[i]})

    def tearDown(self):
        h3adv.PLACES.clear()
        h3adv.PLACES.update(self.places)

    def test_the_list_read_from_the_dialog(self):
        mem, manager, dialog, vector = BytesMem(), 0x3000000, 0x3100000, 0x3200000
        mem.write_bytes(h3mem.WINDOW_MANAGER_POINTER, struct.pack("<I", manager))
        mem.write_bytes(manager + h3mem.TOP_DIALOG, struct.pack("<I", dialog))
        mem.write_bytes(dialog, struct.pack("<I", h3mem.TOWN_GATE_VTABLE))
        mem.write_bytes(dialog + h3mem.TOWN_GATE_TOWNS, struct.pack("<2I", vector, vector + 12))
        mem.write_bytes(vector, struct.pack("<3i", 1, 4, 8))
        mem.write_bytes(dialog + h3mem.TOWN_GATE_SCROLL, struct.pack("<2i", 0, -1))
        self.assertEqual(mem.town_gate(), {"towns": [1, 4, 8], "scroll": 0, "selected": -1})
        mem.write_bytes(dialog + h3mem.TOWN_GATE_TOWNS, struct.pack("<2I", 0, 0))
        self.assertEqual(mem.town_gate()["towns"], [])  # an empty list still opens (§2.2)
        mem.write_bytes(dialog + h3mem.TOWN_GATE_TOWNS, struct.pack("<2I", vector, vector + 6))
        with self.assertRaises(RuntimeError):
            mem.town_gate()
        mem.write_bytes(dialog, struct.pack("<I", 0x641DCC))  # the spell book on top
        self.assertIsNone(mem.town_gate())

    def test_the_rows_and_buttons(self):
        self.assertEqual(h3adv.SCREEN_KINDS[0x642E30], "gate")
        self.assertEqual(h3adv.item_id(None, "gate", "row:0", {}), 4)
        self.assertEqual(h3adv.item_id(None, "gate", "row:8", {}), 12)
        self.assertEqual(h3adv.item_id(None, "gate", "ok", {}), 0x7802)
        self.assertEqual(h3adv.item_id(None, "gate", "cancel", {}), 0x7801)
        self.assertEqual(h3adv.CLOSE_AFTER[0], ("gate", "cancel"))
        self.assertIn("gate", h3adv.SCREEN_ACTIONS)

    def test_a_town_named(self):
        self.assertEqual(h3adv.gate_tile("U"), [12, 24, 1])
        self.assertEqual(h3adv.gate_tile([62, 62]), [62, 62, 0])
        with self.assertRaises(ValueError):
            h3adv.gate_tile("S")

    def test_the_list_s_record(self):
        mem = self.mem
        chosen = {"opened": "the list", "list": [1, 4, 8], "chosen": 4,
                  "ok": "enabled (state 0x6)", "screen_before": 3, "screen_after": 4}
        self.assertEqual(h3adv.gate_text(mem, chosen, "list"),
                         "TR (town 1), I2 (town 4), U (town 8)")
        self.assertEqual(h3adv.gate_text(mem, chosen, "chosen"), "I2 (town 4)")
        self.assertEqual(h3adv.gate_text(mem, chosen, "screen"), "50,50 (town 3) to I2 (town 4)")
        self.assertEqual(h3adv.gate_text(mem, chosen),
                         "the list: TR (town 1), I2 (town 4), U (town 8); I2 (town 4) chosen "
                         "(OK enabled (state 0x6))")
        cancelled = {"opened": "the list", "list": [], "chosen": "cancel"}
        self.assertEqual(h3adv.gate_text(mem, cancelled), "the list: empty; cancelled")
        self.assertEqual(h3adv.gate_text(mem, {"opened": "a message GENRLTXT:127"}),
                         "a message GENRLTXT:127")
        self.assertEqual(h3adv.gate_text(mem, None, "list"), "no list")
        with self.assertRaises(ValueError):
            h3adv.gate_text(mem, chosen, "entries")

    def test_every_town_in_the_game_s_order(self):
        def town(index, owner, visitor=-1, number=None):
            return {"index": index, "number": index if number is None else number,
                    "place": self.PLACE_OF[index], "owner": owner, "visiting_hero": visitor}
        heroes = {5: {"name": "TWN-8-3b", "tile": [12, 24, 1]},
                  6: {"name": "TWN-8-3", "tile": [46, 34, 0]}}
        mem = SimpleNamespace(towns=lambda: [town(0, 1), town(7, 2, number=9), town(8, 0, 5)],
                              heroes=lambda: list(heroes.values()), hero=lambda i: heroes[i])
        self.assertEqual(h3adv.towns_list_text(mem),
                         "0 TB (46,34) blue, visitor none (TWN-8-3 on the entrance); "
                         "7 (its index 9) 66,6 tan, visitor none; "
                         "8 U (12,24,1) red, visitor TWN-8-3b")

    def test_a_hero_s_travel(self):
        hero = {"tile": [62, 62, 0], "points": 1260, "day_points": 1560, "spell_points": 38}
        self.assertEqual(h3adv.hero_value(None, hero, "travel"),
                         "tile 62,62,0; points 1260, the day's maximum 1560; spell points 38")


class Puzzle(unittest.TestCase):
    """E09 T75 (batch TWN-8b): the obelisks' count and marks, the factions at the setup, the
    puzzle's shown mask, a faction's order table, the bonus byte and the puzzle window's read; and batch TWN-8c's (a
tile's draw list and its Hole, a dig step's reads, the hero screen's morale and luck, a building's
line in their windows, a tavern offer by name, the cursor's artifact)."""

    def obelisk_mem(self):
        mem = BytesMem()
        mem.write_bytes(GAME + h3mem.OBELISK_COUNT, b"\x05")
        mem.write_bytes(GAME + h3mem.OBELISKS_VISITED, bytes([0b01, 0, 0b11, 0, 0b10]))
        tiles = {(8, 10): 0, (11, 10): 1, (14, 10): 2, (17, 10): 3, (20, 10): 4, (5, 5): 9}
        mem.objects = lambda: [{"anchor": [x, y, 0], "class": 4 if (x, y) == (5, 5) else 57}
                               for x, y in tiles]
        # A hero stands on O5's entrance (hero 0): the tile's word is the hero's, the index the
        # word of the object under it.
        mem.object_at = lambda x, y, z=0: (
            {"tile": [x, y, z], "word": 0, "class": h3mem.HERO_OBJECT} if (x, y) == (20, 10)
            else {"tile": [x, y, z], "word": tiles[(x, y)], "class": 57})
        mem.tile_word = lambda x, y, z=0: {"hero": 0, "under_class": 57, "under_word": 4}
        return mem

    def test_the_obelisks_by_index(self):
        mem = self.obelisk_mem()
        held = mem.obelisks()
        self.assertEqual((held["count"], held["marks"][:6]), (5, [1, 0, 3, 0, 2, 0]))
        self.assertEqual([o["index"] for o in held["obelisks"]], [0, 1, 2, 3, 4])
        self.assertEqual(h3adv.obelisks_text(held),
                         "count 5; 0 (8,10): red; 1 (11,10): none; 2 (14,10): red, blue; "
                         "3 (17,10): none; 4 (20,10): blue")
        self.assertEqual(h3adv.obelisks_text(held, "count"), "5")
        mem.current_player = lambda: 1
        self.assertEqual(h3adv.value({}, "obelisks:visited", mem), "2 of 5")
        self.assertEqual(h3adv.value({}, "obelisks:visited:red", mem), "2 of 5")
        # A mark beyond the map's obelisks is listed too.
        held["marks"][7] = 0x80
        self.assertIn("index 7 (no obelisk): pink", h3adv.obelisks_text(held, "marks"))

    def test_the_shown_mask_is_48_bits_by_rank(self):
        mem = BytesMem()
        mem.write_bytes(h3mem.PUZZLE_SHOWN_MASK, struct.pack("<2I", 1 | 1 << 5, 1 << 15))
        self.assertEqual(mem.puzzle_mask(), [0, 5, 47])
        # 48 pieces: every bit, the second u32's high 16 cleared by the game (0x4BB03F).
        mem.write_bytes(h3mem.PUZZLE_SHOWN_MASK, struct.pack("<2I", 0xFFFFFFFF, 0xFFFF))
        self.assertEqual(mem.puzzle_mask(), list(range(48)))
        mem.write_bytes(h3mem.PUZZLE_SHOWN_MASK, bytes(8))
        self.assertEqual(h3adv.value({}, "puzzle_mask", mem), "none")

    def test_a_faction_s_order_and_the_bonus(self):
        raw = bytearray(2 * 48 * 9)
        for faction in range(9):
            struct.pack_into("<48h", raw, 96 * faction,
                             *[(47 - r + faction) % 48 for r in range(48)])
        self.assertEqual(h3mem.decode_piece_order(bytes(raw), 0)[:3], [47, 46, 45])
        self.assertEqual(h3mem.decode_piece_order(bytes(raw), 8)[:3], [7, 6, 5])
        with self.assertRaises(ValueError):
            h3mem.decode_piece_order(bytes(raw), 9)
        mem = BytesMem()
        mem.write_bytes(h3mem.PUZZLE_PIECE_ORDER, bytes(raw))
        self.assertEqual(mem.piece_order(1)[0], 0)
        mem.write_bytes(GAME + h3mem.PLAYERS + h3mem.PLAYER_SIZE + h3mem.PUZZLE_BONUS, b"\x30")
        self.assertEqual((mem.puzzle_bonus(1), mem.puzzle_bonus(0)), (48, 0))
        self.assertEqual(h3mem.mark_colours(0b10000101), [0, 2, 7])

    def test_the_factions_at_the_setup(self):
        mem = BytesMem()
        mem.write_bytes(GAME + h3mem.GAME_FACTIONS, struct.pack("<8i", 0, 0, *[-1] * 6))
        self.assertEqual(h3adv.factions_text(mem), "red castle (0), blue castle (0); the others -1")
        mem.write_bytes(GAME + h3mem.GAME_FACTIONS + 8, struct.pack("<i", 9))
        self.assertEqual(h3adv.factions_text(mem), "red castle (0), blue castle (0), tan 9, "
                         "green -1, orange -1, purple -1, teal -1, pink -1")

    def test_the_window_s_read(self):
        mem = self.obelisk_mem()
        dialog = 0x4000000
        mem.dialog = lambda: {"at": dialog, "vtable": h3mem.PUZZLE_DIALOG, "box": [0, 0, 800, 600]}
        mem.write_bytes(dialog + h3mem.PUZZLE_FACTION, struct.pack("<i", 0))
        order = list(range(47, -1, -1))
        mem.write_bytes(h3mem.PUZZLE_PIECE_ORDER, struct.pack("<48h", *order))
        mem.write_bytes(h3mem.PUZZLE_SHOWN_MASK, struct.pack("<2I", 1 | 1 << 3, 1 << 2))
        mem.current_player = lambda: 0
        state = h3adv.puzzle_state(mem)
        self.assertEqual((state["ranks"], state["pieces"]), ([0, 3, 34], [47, 44, 13]))
        self.assertEqual(h3adv.puzzle_text(state),
                         "red, castle (0): 3 pieces; ranks 0, 3, 34; pieces 47, 44, 13")
        self.assertEqual(h3adv.puzzle_text(state, "visited"), "2 of 5")
        self.assertEqual(h3adv.value({"puzzles": [state]}, "puzzle:bonus", mem), "0")
        self.assertEqual(h3adv.value({"puzzles": [state, state]}, "puzzles", mem),
                         "2 windows: 3 pieces, 3 pieces")
        self.assertEqual(h3adv.value({}, "puzzle", mem), "none")
        self.assertEqual(h3adv.value({}, "puzzles", mem), "none")
        empty = {**state, "ranks": [], "pieces": []}
        self.assertEqual(h3adv.puzzle_text(empty), "red, castle (0): 0 pieces; ranks none; "
                         "pieces none")
        # Another dialog on top: no read.
        mem.dialog = lambda: {"at": dialog, "vtable": 0x63A5E4, "box": [0, 0, 800, 600]}
        self.assertIsNone(mem.puzzle_dialog())
        with self.assertRaises(RuntimeError):
            h3adv.puzzle_state(mem)
        self.assertEqual(h3adv.SCREEN_KINDS[h3mem.PUZZLE_DIALOG], "puzzle")


class Dig(unittest.TestCase):
    """E09 T75 (batch TWN-8c): a tile's draw list and its objects, the Hole, a dig step's reads, the
    hero screen's morale and luck, a building's line in their windows, a tavern offer by name and
    the cursor's artifact."""

    TILES = 0x3000000

    def tile_mem(self, entries):
        mem = BytesMem()
        mem.write_bytes(GAME + h3mem.TILES, struct.pack("<I", self.TILES))
        tile = self.TILES + h3mem.TILE_SIZE * (4 * mem.side + 3)  # (3, 4)
        begin = 0x5000000
        raw = b"".join(struct.pack("<HBB", *e) for e in entries)
        mem.write_bytes(begin, raw)
        mem.write_bytes(tile + h3mem.TILE_DRAW_LIST, struct.pack("<II", begin, begin + len(raw)))
        mem.objects = lambda: [
            {"anchor": [3, 4, 0], "template": 0, "picture": "AVZgrail.def", "class": 36,
             "subclass": 0},
            {"anchor": [4, 5, 0], "template": 1, "picture": "AVLholg0.def", "class": 124,
             "subclass": 0}]
        return mem

    def test_the_draw_list_decoded(self):
        raw = struct.pack("<HBBHBB", 7, 0x12, 3, 300, 0, 0) + b"\x01"
        self.assertEqual(h3mem.decode_draw_list(raw), [
            {"object": 7, "dx": 2, "dy": 1, "layer": 3},
            {"object": 300, "dx": 0, "dy": 0, "layer": 0}])
        self.assertEqual(h3mem.decode_draw_list(b""), [])

    def test_a_tile_s_objects_and_its_hole(self):
        mem = self.tile_mem([(0, 0, 0)])
        self.assertEqual(h3adv.tile_objects_text(mem, 3, 4),
                         "object 0 class 36.0 (AVZgrail.def; anchor 3,4, cell 0,0, layer 0)")
        self.assertEqual(h3adv.hole_text(mem, 3, 4), "no")
        self.assertEqual(h3adv.value({}, "tile_objects:5,5", mem), "none")
        mem = self.tile_mem([(0, 0, 0), (1, 0x11, 1), (9, 0, 2)])
        self.assertEqual(h3adv.value({}, "hole:3,4", mem), "yes (object 1)")
        hero = {"hero": {"tile": [3, 4, 0]}}
        self.assertEqual(h3adv.value({"after": hero}, "hole", mem), "yes (object 1)")
        self.assertIn("object 1 class 124.0 (AVLholg0.def; anchor 4,5, cell 1,1, layer 1); "
                      "object 9 class -1.-1 (?; anchor ?, cell 0,0, layer 2)",
                      h3adv.value({}, "tile_objects:3,4", mem))
        with self.assertRaises(ValueError):
            mem.tile_draw_list(10, 0)
        self.assertIn("hole", h3adv.LIVE_READS)
        with self.assertRaises(ValueError):
            h3adv.value({"before": hero, "after": hero}, "before:hole:3,4", mem)

    def test_a_dig_step_s_reads(self):
        obs = {"dig": "options (Dig state 0x6)", "hole_before": "no"}
        self.assertEqual(h3adv.value(obs, "dig", None), "options (Dig state 0x6)")
        self.assertEqual(h3adv.value(obs, "dig:hole_before", None), "no")
        self.assertEqual(h3adv.value({}, "dig", None), "no dig")
        with self.assertRaises(ValueError):
            h3adv.dig_step(None, None, "x", how="spade")

    def test_the_hero_screen_s_morale_and_luck(self):
        mem = BytesMem()
        mem.dialog = lambda: {"at": 1, "vtable": 0x63EAE8, "box": [0, 0, 800, 600]}
        mem.dialog_items = lambda: [{"id": 116, "frame": 4, "state": 6},
                                    {"id": 117, "frame": 3, "state": 6}]
        self.assertEqual(h3adv.value({}, "shown:morale", mem), "+1 (frame 4)")
        self.assertEqual(h3adv.value({}, "shown:luck", mem), "0 (frame 3)")
        mem.dialog_items = lambda: [{"id": 116, "frame": 0, "state": 6}]
        self.assertEqual(h3adv.mood_text(mem, "morale"), "-3 (frame 0)")
        self.assertEqual(h3adv.mood_text(mem, "luck"), "no item 117")
        mem.dialog = lambda: {"at": 1, "vtable": 0x63A5E4, "box": [0, 0, 800, 600]}
        self.assertEqual(h3adv.mood_text(mem, "luck"), "no hero screen")

    def test_a_building_s_line(self):
        rows = [[f"building {k}"] for k in range(99)]
        rows[9], rows[20] = ["Colossus"], ["Spirit Guardian"]
        with mock.patch.object(h3adv.h3lod, "table", lambda name: rows), \
                mock.patch.object(h3adv.h3lod, "matches", lambda name, line: []):
            self.assertEqual(h3adv.building_line("Colossus +2"), "BLDGSPEC:9 (castle 26) +2")
            self.assertEqual(h3adv.popup_lines("Luck\n\nSpirit Guardian +2\nNot one +1"),
                             ["[other: 4 characters]", "BLDGSPEC:20 (rampart 26) +2",
                              "[other: 10 characters]"])
            self.assertIsNone(h3adv.building_line("Colossus"))

    def test_the_find_s_box_named_by_its_record(self):
        rows = [[f"record {k}"] for k in range(60)]
        rows[59] = ["Well done, you found the "]
        mem = BytesMem()
        mem.artifact_name = lambda a: {2: "The Grail", 1: "Spell Book"}.get(a, "")
        with mock.patch.object(h3adv.h3lod, "table", lambda name: rows):
            self.assertEqual(h3adv.appended_record(mem, "Well done, you found the The Grail\n"
                                                        "Its tale."),
                             "GENRLTXT:59 [then The Grail, 9 more characters]")
            self.assertIsNone(h3adv.appended_record(mem, "Nothing here."))
            mem.messages = lambda: []
            with mock.patch.object(h3adv.h3lod, "identify", lambda text: "GENRLTXT:16"):
                self.assertEqual(h3adv.message_name(mem, "Well done, you found the Nothing"),
                                 "GENRLTXT:59 [then ?, 7 more characters]")
        traits = [["", ""], ["Name", "Description"], ["Spell Book", "{Spell Book}\n\nOpen it."],
                  ["Spell Scroll", ""], ["The Grail", "{The Grail}\n\nCarry it  home."]]
        with mock.patch.object(h3adv.h3lod, "table", lambda name: traits):
            self.assertEqual(h3adv.artifact_description("{The Grail}\n\nCarry it home."),
                             "ARTRAITS:4.1 (The Grail's description)")
            self.assertEqual(h3adv.artifact_description("Open it."),
                             "ARTRAITS:2.1 (Spell Book's description)")
            self.assertIsNone(h3adv.artifact_description("Nothing here."))

    def test_a_tavern_offer_by_name_and_the_cursor(self):
        mem = BytesMem()
        mem.current_player = lambda: 0
        mem.player = lambda colour: {"offers": [5, 41]}
        mem.hero = lambda t: {"name": {5: "Orrin", 41: "TWN-8-6"}[t]}
        self.assertEqual(h3adv.item_id(mem, "tavern", "offer:TWN-8-6", {"": None}), 6)
        self.assertEqual(h3adv.item_id(mem, "tavern", "offer:0", {"": None}), 5)
        with self.assertRaises(ValueError):
            h3adv.item_id(mem, "tavern", "offer:Nobody", {"": None})
        mem.held_artifact = lambda: -1
        self.assertEqual(h3adv.value({}, "held_artifact", mem), "none")
        mem.held_artifact = lambda: 98
        mem.artifact_name = lambda a: {98: "Boots of Speed"}[a]
        self.assertEqual(h3adv.value({}, "held_artifact", mem), "Boots of Speed")


if __name__ == "__main__":
    unittest.main()
