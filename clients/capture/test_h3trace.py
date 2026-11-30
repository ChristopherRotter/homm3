"""Checks of h3trace.py's log parser and diff (E31 T2k) on a log written as xdd.c section 12
writes it, without the game: `python3 -m unittest test_h3trace` from clients/capture."""

import struct
import unittest

import h3mem
import h3trace


def hero_raw(index, tile, points, destination=(-1, -1, -1), experience=20600, owner=2):
    raw = bytearray(h3mem.HERO_SIZE)
    struct.pack_into("<3h", raw, 0, *tile)
    raw[0x22] = owner
    struct.pack_into("<i", raw, 0x4D, points)
    struct.pack_into("<I", raw, h3mem.EXPERIENCE, experience)
    struct.pack_into("<2i", raw, h3mem.AI_DESTINATION, destination[0], destination[1])
    struct.pack_into("<h", raw, h3mem.AI_DESTINATION + 8, destination[2])
    struct.pack_into("<7i", raw, h3mem.ARMY, 0, -1, -1, -1, -1, -1, -1)
    struct.pack_into("<7i", raw, h3mem.ARMY + 28, 20, 0, 0, 0, 0, 0, 0)
    return raw.hex().upper()


def player_raw(gold):
    raw = bytearray(0x168)
    struct.pack_into("<7i", raw, 0x9C, 0, 0, 0, 0, 0, 0, gold)
    struct.pack_into("<i", raw, 0x160, 1039)
    return raw.hex().upper()


def record_raw(weight):
    raw = bytearray(0x98)
    struct.pack_into("<h", raw, 0, 2)
    struct.pack_into("<7i", raw, 0x40, 20, 0, 20, 0, 0, 0, 5000)
    struct.pack_into("<7d", raw, 0x60, *([weight] * 7))
    return raw.hex().upper()


def candidate_raw(x, y, value, cost):
    raw = struct.pack("<Iii", (y << 16) | x, value, cost) + bytes([0, 0, 0, 0])
    return raw.hex().upper()


LOG = "\n".join([
    f"turn 408BD8 2 1 1 1 {player_raw(0)}",
    f"start 525F01 2 {record_raw(5.0)}",
    f"hero 525F9F 7 {hero_raw(7, (10, 12, 0), 1560)}",
    f"search-end 526878 7 1000 11577 104776 {candidate_raw(17, 7, 100000, 905)} "
    + (struct.pack("<iih", 17, 7, 0) + bytes(6)).hex().upper(),
    f"walk 5269D0 7 {hero_raw(7, (10, 12, 0), 1560)} {player_raw(0)}",
    f"walk-end 5269D0 7 {hero_raw(7, (13, 13, 0), 1077)} {player_raw(2000)}",
    f"hero-end 525F9F 7 {hero_raw(7, (13, 13, 0), 1077)}",
    f"middle 525FCA 2 {player_raw(2000)}",
    f"middle-end 525FCA 2 {player_raw(2000)}",
    f"hero-final 408BD8 7 {hero_raw(7, (13, 13, 0), 0)}",
    f"turn-end 408BD8 2 1 {player_raw(2000)} {record_raw(5.0)}",
])


class ParseTest(unittest.TestCase):
    def test_a_turn_s_events_are_read_in_the_engine_s_structure(self):
        (turn,) = h3trace.parse(LOG)
        self.assertEqual((turn["day"], turn["player"]), (1, 2))
        self.assertEqual(turn["start"]["demand"], [20, 0, 20, 0, 0, 0, 5000])
        self.assertEqual(turn["start"]["weight_bits"], [0x4014000000000000] * 7)
        self.assertEqual(turn["start"]["mean"], 1039)
        kinds = [e["event"] for e in turn["events"]]
        self.assertEqual(kinds, ["hero", "search", "walk", "middle"])
        search = turn["events"][1]
        self.assertEqual((search["chosen"], search["rate"], search["budget"], search["replan"]),
                         ([17, 7, 0], 11577, 1000, False))
        self.assertEqual(search["plan"]["destination"], [17, 7, 0])
        walk = turn["events"][2]
        self.assertEqual((walk["to"], walk["points_after"], walk["resources_after"][6]),
                         ([13, 13, 0], 1077, 2000))
        self.assertEqual(turn["end"]["heroes"][0]["at"], [13, 13, 0])
        self.assertEqual(turn["end"]["resources"][6], 2000)

    def test_the_diff_finds_equal_turns_equal(self):
        (turn,) = h3trace.parse(LOG)
        table = h3trace.compare_turn(1, turn, turn, {})
        self.assertEqual(table.counts()["different"], 0)

    def test_a_search_is_noise_bound_within_100_over_76(self):
        self.assertTrue(h3trace.noise_bound({"scored": [[0, 0, 0, 1300], [1, 0, 0, 1000]]}))
        self.assertFalse(h3trace.noise_bound({"scored": [[0, 0, 0, 1320], [1, 0, 0, 1000]]}))


if __name__ == "__main__":
    unittest.main()
