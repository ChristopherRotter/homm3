"""Checks of the reads batch TWN-7 added (E09 T64: the marks of the towns and their write, the
Mystic Pond, a disc's explored tiles, the movement table, the messages' numbers and gains, the
creature dialog's buttons and offer, the question's pictures, the town screen's bars and the
Kingdom Overview's stacks, a template's repeated field) on records and memory written here,
without the game: `python3 -m unittest test_h3adv` from clients/capture."""

import os
import struct
import tempfile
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

if __name__ == "__main__":
    unittest.main()
