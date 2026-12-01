"""Checks of the reads batch TWN-7 added (E09 T64: the marks of the towns, the Mystic Pond, a
disc's explored tiles, the movement table, the messages' numbers, the creature dialog's Upgrade)
on records and memory written here, without the game: `python3 -m unittest test_h3adv` from
clients/capture."""

import struct
import unittest
from types import SimpleNamespace
from unittest import mock

import h3adv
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


if __name__ == "__main__":
    unittest.main()
