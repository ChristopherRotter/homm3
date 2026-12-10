"""Checks of h3trace.py's log parser and diff (E31 T2k) on a log written as xdd.c section 12
writes it, without the game: `python3 -m unittest test_h3trace` from clients/capture."""

import json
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


def town_raw(built, recruits, garrison_hero=-1):
    """A town record (E31 T3g): its buildings standing (+0x150), its recruits (+0x16), no army."""
    raw = bytearray(h3mem.TOWN_SIZE)
    struct.pack_into("<i", raw, h3mem.TOWN_GARRISON_HERO, garrison_hero)
    struct.pack_into("<i", raw, h3mem.TOWN_GARRISON_HERO + 4, -1)
    struct.pack_into("<7i", raw, h3mem.TOWN_ARMY, *([-1] * 7))
    struct.pack_into("<Q", raw, h3mem.TOWN_STANDING, sum(1 << b for b in built))
    struct.pack_into("<14h", raw, h3mem.TOWN_RECRUITS, *recruits)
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
        kinds = [e["event"] for e in turn["events"]]
        self.assertEqual(kinds, ["hero", "search", "walk", "middle"])
        # The mean weight as the middle reads it (E31 T3g: a payment with trades sets it again).
        self.assertEqual(turn["events"][3]["mean"], 1039)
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

    def test_the_noise_s_draws_belong_to_the_search_they_precede(self):
        lines = LOG.split("\n")
        at = next(i for i, l in enumerate(lines) if l.startswith("search-end"))
        lines[at:at] = [f"noise 42FBE9 7 forced {(7 << 16) | 17:08X}",
                        f"noise 42FBE9 21 real {(9 << 16) | 13:08X}"]
        (turn,) = h3trace.parse("\n".join(lines))
        search = turn["events"][1]
        self.assertEqual((search["draws"], search["forced"]),
                         ([[17, 7, 0, 7], [13, 9, 0, 21]], 1))
        self.assertEqual(h3trace.draw_counts(turn), "2 (1 forced, 1 real)")

    def test_a_forced_noise_bound_search_compares_in_full(self):
        lines = LOG.split("\n")
        at = next(i for i, l in enumerate(lines) if l.startswith("search-end"))
        lines[at:at] = [f"noise 42FBE9 7 forced {(7 << 16) | 17:08X}",
                        f"noise 42FBE9 21 forced {(9 << 16) | 13:08X}"]
        (ours,) = h3trace.parse("\n".join(lines))
        theirs = json.loads(json.dumps(ours))
        search = theirs["events"][1]
        del search["forced"]
        search["scored"] = [[17, 7, 0, 1300], [13, 9, 0, 1000]]
        rows = lambda t: {r[0]: r[4] for r in t.rows}
        table = rows(h3trace.compare_turn(1, ours, theirs, {}))
        self.assertEqual((table["d1.h7.1.s1"], table["d1.h7.1.s1.draws"]),
                         ("equal (forced)", "equal"))
        # The engine scored another candidate: the draws differ, and the forced choice.
        search["draws"].append([4, 9, 0, 3])
        search["chosen"] = [13, 9, 0]
        table = h3trace.compare_turn(1, ours, theirs, {})
        by_key = {r[0]: r for r in table.rows}
        self.assertEqual(rows(table)["d1.h7.1.s1"], "different")
        self.assertEqual(by_key["d1.h7.1.s1.draws"][3:5],
                         ("3 draws; only here: (4, 9)", "different"))
        # The same candidates in another order.
        search["draws"] = search["draws"][1::-1]
        by_key = {r[0]: r for r in h3trace.compare_turn(1, ours, theirs, {}).rows}
        self.assertEqual(by_key["d1.h7.1.s1.draws"][2:5],
                         ("2 draws (2 forced); in another order", "2 draws; in another order",
                          "different"))

    def test_the_towns_compare_by_their_records_and_the_kits_by_their_ids(self):
        # E31 T3g: the towns logged in the player's list order (+0x40) sort by their records'
        # index (the map's, the engine's TownId order); the offers come from the turn's end.
        lines = LOG.split("\n")
        end = next(i for i, l in enumerate(lines) if l.startswith("turn-end"))
        lines[end:end] = [f"town-final 408BD8 1 {town_raw([10, 14], [16] + [0] * 13)}",
                          f"town-final 408BD8 0 {town_raw([5, 10, 30], [14] + [0] * 13)}"]
        player = bytearray.fromhex(player_raw(2000))
        struct.pack_into("<2i", player, h3mem.PLAYER_OFFERS, 113, 58)
        lines[-1] = f"turn-end 408BD8 2 1 {player.hex().upper()} {record_raw(5.0)}"
        (ours,) = h3trace.parse("\n".join(lines))
        self.assertEqual([t["built"] for t in ours["end"]["towns"]], [[5, 10, 30], [10, 14]])
        self.assertEqual(ours["end"]["offers"], [113, 58])
        ours["offers_before"] = [113, 46]
        ours["end"]["kits"] = [{"hero": 7, "spells": [35, 27], "worn": {"16": 3, "17": 0},
                                "backpack": []}]
        theirs = json.loads(json.dumps(ours))
        theirs["end"]["kits"] = [{"hero": 7, "mana": 10, "spells": [27, 35],
                                  "worn": [-1] * 18 + [0], "backpack": []}]
        theirs["end"]["offers"] = [{"hero": 113}, {"hero": 108}]
        theirs["offers_before"] = [113, 46]
        rows = lambda t: {r[0]: (r[2], r[4]) for r in t.rows}
        table = rows(h3trace.compare_turn(1, ours, theirs, {}))
        # The Catapult every original hero wears left out, the book at either position.
        self.assertEqual(table["d1.end.kit7"][1], "equal")
        self.assertEqual(table["d1.end.offers"], ([113, "drawn"], "equal"))
        self.assertEqual(table["d1.end.town1.recruits"], ([16] + [0] * 13, "equal"))
        theirs["end"]["towns"][1]["built"] = [10, 11, 14]
        table = rows(h3trace.compare_turn(1, ours, theirs, {}))
        self.assertEqual(table["d1.end.town1.built"][1], "different")
        self.assertEqual(table["d1.middle.mean"][1], "equal")

    def test_a_hero_hired_in_the_middle_has_no_start_weight(self):
        # E31 T3g: its first turn is in the second pass (0x526194).
        lines = LOG.split("\n")
        middle_end = next(i for i, l in enumerate(lines) if l.startswith("middle-end"))
        lines.insert(middle_end + 1, f"hero 526194 58 {hero_raw(58, (8, 30, 0), 1500)}")
        (turn,) = h3trace.parse("\n".join(lines))
        self.assertEqual([h for h, _ in turn["start"]["experience"]], [7])

    def test_a_search_is_noise_bound_within_100_over_76(self):
        self.assertTrue(h3trace.noise_bound({"scored": [[0, 0, 0, 1300], [1, 0, 0, 1000]]}))
        self.assertFalse(h3trace.noise_bound({"scored": [[0, 0, 0, 1320], [1, 0, 0, 1000]]}))


if __name__ == "__main__":
    unittest.main()


def army_raw(stacks):
    """An army as the game keeps it (E31 T4e2): seven creature ids, then seven counts."""
    types = [t for t, _ in stacks] + [-1] * (7 - len(stacks))
    counts = [c for _, c in stacks] + [0] * (7 - len(stacks))
    return struct.pack("<14i", *types, *counts).hex().upper()


class FightTest(unittest.TestCase):
    """E31 T4e2: a battle without a human side (ai_quick_battle) logged by its hook."""

    def lines(self, won="1", experience=20605):
        lines = LOG.split("\n")
        at = next(i for i, l in enumerate(lines) if l.startswith("walk-end"))
        lines[at:at] = [
            f"battle 4AD5EE 7 -1 {hero_raw(7, (2, 2, 0), 1077)} {army_raw([(140, 3), (140, 2)])}",
            f"battle-end 4AD5EE 7 {won} {hero_raw(7, (2, 2, 0), 1077, experience=experience)} "
            f"{army_raw([])}"]
        return "\n".join(lines)

    def test_a_quick_battle_is_a_fight_of_its_hero_s_turn(self):
        (turn,) = h3trace.parse(self.lines())
        kinds = [e["event"] for e in turn["events"]]
        self.assertEqual(kinds, ["hero", "search", "fight", "walk", "middle"])
        fight = turn["events"][2]
        self.assertEqual((fight["guards"], fight["won"], fight["guards_after"]),
                         ([[140, 5]], True, []))
        self.assertEqual(fight["experience_after"] - fight["experience_before"], 5)
        self.assertEqual(fight["army_after"], [[0, 0, 20]])

    def test_the_fights_compare_by_guards_result_army_and_experience(self):
        (ours,) = h3trace.parse(self.lines())
        (same,) = h3trace.parse(self.lines())
        same["events"][2]["at"] = [1, 1, 0]  # the engine names the tile, the original not
        table = h3trace.compare_turn(1, ours, same, {})
        row = next(r for r in table.rows if r[0] == "d1.h7.1.f1")
        self.assertEqual(row[4], "equal")
        (other,) = h3trace.parse(self.lines(experience=20604))
        table = h3trace.compare_turn(1, ours, other, {})
        row = next(r for r in table.rows if r[0] == "d1.h7.1.f1")
        self.assertEqual(row[4], "different")

    def test_a_beaten_monster_is_taken(self):
        state = {"objects": [{"anchor": [1, 1, 0], "picture": "AvWPeas.def", "class": 54,
                              "now": 0, "owner": None}]}
        self.assertTrue(h3trace.objects_now(state)[0]["removed"])


def grail_raw(x, y, present):
    """The Grail's 7 bytes at game +0x1F690 (column, row, level, a byte, present)."""
    return struct.pack("<2h3B", x, y, 0, 0x7F, present).hex().upper()


class GrailTest(unittest.TestCase):
    """E31 T5h (trace T-B): the turn start's Grail target, its refreshes, the dig and X1."""

    def lines(self):
        lines = LOG.split("\n")
        none, target = "000003FF", f"{(10 << 16) | 3:08X}"
        lines[1:1] = [f"puzzle 4298FE 2 12345 1273687 1273687 {none} 0 2 0 {grail_raw(3, 10, 1)}"]
        at = next(i for i, l in enumerate(lines) if l.startswith("walk-end"))
        lines[at:at] = [
            f"refresh 4A9930 2 1273687 77 1101990 {target} 1 2 0 {grail_raw(3, 10, 1)}",
            f"dig 42FFF2 7 3 10 0 1 {hero_raw(7, (3, 10, 0), 1560)}",
            f"refresh 40F153 0 5 5 1101990 {none} 0 2 0 {grail_raw(3, 10, 0)}",
            f"refresh 40F153 2 5 5 1101990 {none} 1 2 0 {grail_raw(3, 10, 0)}",
            f"dig-end 42FFF2 7 1 1 0 {hero_raw(7, (3, 10, 0), 0)}"]
        return "\n".join(lines)

    def test_the_target_its_refreshes_and_the_dig_are_read(self):
        (turn,) = h3trace.parse(self.lines())
        self.assertEqual(turn["start"]["grail"], {"target": None, "visited": 0})
        grails = [e for e in turn["events"] if e["event"] == "grail"]
        self.assertEqual([(e["after"], e["target"], e["visited"]) for e in grails],
                         [("obelisk", [3, 10, 0], 1), ("dig", None, 1)])
        (dig,) = [e for e in turn["events"] if e["event"] == "dig"]
        self.assertEqual((dig["hero"], dig["at"], dig["found"]), (7, [3, 10, 0], True))
        self.assertEqual([x["event"] for x in turn["x1"]], ["puzzle", "refresh", "refresh"])

    def test_x1_expects_the_colour_s_reseed_or_the_grail_s(self):
        (turn,) = h3trace.parse(self.lines())
        start, obelisk, dug = turn["x1"]
        self.assertEqual(h3trace.expected_seed(start, 3)[1], 2 * 424909 + 423869)
        seed = 10 * 81901 + 3 * 67843 + 79451
        self.assertEqual(h3trace.expected_seed(obelisk, 3)[1],
                         h3trace.crt_rand(h3trace.crt_rand(seed)))
        self.assertEqual(h3trace.expected_seed(dug, 3)[1], 5)  # no Grail present: no reseed
        # Below the difficulty's share (Easy's 1.1): no reseed either.
        self.assertEqual(h3trace.expected_seed(start, 0)[1], 12345)
        self.assertEqual(h3trace.pieces(1, 2, 0), 18)

    def test_the_grail_s_rows_compare_with_the_engine_s(self):
        (ours,) = h3trace.parse(self.lines())
        theirs = json.loads(json.dumps(ours))
        theirs.pop("x1")
        table = h3trace.compare_turn(1, ours, theirs, {}, 3)
        rows = {r[0]: r[4] for r in table.rows}
        self.assertEqual((rows["d1.start.grail"], rows["d1.grail1"], rows["d1.grail2"],
                          rows["d1.dig1"], rows["d1.end.grail_building"]), ("equal",) * 5)
        self.assertEqual((rows["d1.x1"], rows["d1.x1.r2"]), ("equal", "equal"))
        self.assertEqual(rows["d1.x1.r1"], "different")  # 77 logged, not the Grail's reseed


class CreatureTest(unittest.TestCase):
    def test_the_engine_s_creatures_map_to_the_original_s(self):
        creatures = h3trace.original_creatures()
        self.assertEqual((creatures[0], creatures[28], creatures[140]), (0, 28, 139))
        self.assertEqual(len(creatures), 146)
